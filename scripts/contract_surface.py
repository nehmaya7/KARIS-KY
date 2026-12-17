#!/usr/bin/env python3
"""Extract the contract-facing surface (typed error codes, event types) from escrow/src/lib.rs.

This module is the single source used by:
  * scripts/generate_contract_surface.py  (regenerates docs + snapshot, CI check)
  * scripts/release_appendix.py           (diffs surface between two revisions)

It intentionally parses source text only: it never compiles the crate, so it can
run in CI jobs without a Rust toolchain and against arbitrary git revisions.
"""

from __future__ import annotations

import hashlib
import re
from dataclasses import dataclass, field
from pathlib import Path
from typing import Iterable

LIB_RS = "escrow/src/lib.rs"

ERROR_ENUM_START = re.compile(r"^pub enum EscrowError \{")
VARIANT_RE = re.compile(r"^\s+([A-Z][A-Za-z0-9_]*)\s*=\s*(\d+)\s*,")
DOC_COMMENT_RE = re.compile(r"^\s*///\s?(.*)$")
CONTRACT_EVENT_ATTR = "#[contractevent]"
STRUCT_RE = re.compile(r"^pub struct ([A-Z][A-Za-z0-9_]*) \{")
FIELD_RE = re.compile(r"^\s*pub ([a-z_][a-z0-9_]*)\s*:\s*([^,]+),?\s*$")
PUBLISH_RE = re.compile(
    r"([A-Z][A-Za-z0-9_]*)\s*\{\s*\n\s*name:\s*symbol_short!\(\"([^\"]+)\"\)"
)
FN_RE = re.compile(r"^    (?:pub )?fn ([a-z0-9_]+)\(", re.M)


def _doc_summary(lines: Iterable[str]) -> str:
    """Join rustdoc lines preceding a declaration into one summary sentence."""
    parts = []
    for line in lines:
        m = DOC_COMMENT_RE.match(line)
        if m:
            parts.append(m.group(1).strip())
    return _clean_rustdoc(" ".join(p for p in parts if p))


def _clean_rustdoc(text: str) -> str:
    text = re.sub(r"\[([^\]]+)\]\([^)]*\)", r"\1", text)  # md links
    text = re.sub(r"\[([^\]]+)\]\[[^\]]*\]", r"\1", text)  # reference links
    text = text.replace("[`", "`").replace("()`]", "()").replace("`]", "`")
    text = re.sub(r"\s+", " ", text).strip()
    return text


def _first_sentence(text: str) -> str:
    if not text:
        return ""
    cut = len(text)
    for i, ch in enumerate(text):
        if ch == "." and (i + 1 >= len(text) or text[i + 1] == " "):
            cut = i + 1
            break
    return text[:cut].strip()


@dataclass
class ErrorVariant:
    code: int
    name: str
    description: str


@dataclass
class EventField:
    name: str
    type_: str
    topic: bool


@dataclass
class EventStruct:
    name: str
    description: str
    fields: list[EventField] = field(default_factory=list)
    # Populated from publish sites: short routing symbol and emitting entrypoints.
    name_symbol: str = ""
    entrypoints: list[str] = field(default_factory=list)


@dataclass
class Surface:
    lib_rs_sha256: str
    errors: list[ErrorVariant]
    events: list[EventStruct]

    def error_codes(self) -> set[int]:
        return {e.code for e in self.errors}

    def errors_by_code(self) -> dict[int, list[ErrorVariant]]:
        out: dict[int, list[ErrorVariant]] = {}
        for e in self.errors:
            out.setdefault(e.code, []).append(e)
        return out

    def duplicate_error_codes(self) -> dict[int, list[str]]:
        return {c: [v.name for v in vs] for c, vs in self.errors_by_code().items() if len(vs) > 1}

    def event_names(self) -> set[str]:
        return {e.name for e in self.events}

    def to_json(self) -> dict:
        return {
            "source": LIB_RS,
            "lib_rs_sha256": self.lib_rs_sha256,
            "error_count": len(self.errors),
            "event_count": len(self.events),
            "errors": [
                {"code": e.code, "variant": e.name, "description": e.description}
                for e in self.errors
            ],
            "events": [
                {
                    "rust_event": ev.name,
                    "name_symbol": ev.name_symbol or None,
                    "fixed_topic": snake_case(ev.name),
                    "entrypoints": ev.entrypoints,
                    "description": ev.description,
                    "topics": [f.name for f in ev.fields if f.topic],
                    "data": [
                        {"field": f.name, "type": f.type_} for f in ev.fields if not f.topic
                    ],
                }
                for ev in self.events
            ],
        }


def snake_case(name: str) -> str:
    out = re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()
    return out


def parse_lib_rs(path: Path) -> Surface:
    text = path.read_text(encoding="utf-8")
    return parse_text(text)


def parse_text(text: str) -> Surface:
    lines = text.splitlines()
    sha = hashlib.sha256(text.encode("utf-8")).hexdigest()

    errors: list[ErrorVariant] = []
    in_enum = False
    pending_doc: list[str] = []
    for line in lines:
        if in_enum:
            if line.startswith("}"):
                in_enum = False
                continue
            m = VARIANT_RE.match(line)
            if m:
                errors.append(
                    ErrorVariant(
                        code=int(m.group(2)),
                        name=m.group(1),
                        description=_first_sentence(_doc_summary(pending_doc)),
                    )
                )
                pending_doc = []
                continue
            if DOC_COMMENT_RE.match(line) or line.strip() == "":
                pending_doc.append(line)
            continue
        if ERROR_ENUM_START.match(line):
            in_enum = True
            pending_doc = []

    events: list[EventStruct] = []
    i = 0
    pending_doc: list[str] = []
    saw_event_attr = False
    while i < len(lines):
        line = lines[i]
        if line.strip() == CONTRACT_EVENT_ATTR:
            saw_event_attr = True
        elif STRUCT_RE.match(line) and saw_event_attr:
            m = STRUCT_RE.match(line)
            ev = EventStruct(name=m.group(1), description=_first_sentence(_doc_summary(pending_doc)))
            depth = 1
            j = i + 1
            next_topic = False
            ev_doc: list[str] = []
            while j < len(lines) and depth > 0:
                inner = lines[j]
                depth += inner.count("{") - inner.count("}")
                if depth <= 0:
                    break
                if inner.strip() == "#[topic]":
                    next_topic = True
                else:
                    fm = FIELD_RE.match(inner)
                    if fm:
                        ev.fields.append(
                            EventField(
                                name=fm.group(1),
                                type_=fm.group(2).strip(),
                                topic=next_topic or fm.group(1) == "name",
                            )
                        )
                        next_topic = False
                    elif DOC_COMMENT_RE.match(inner) or inner.strip() == "":
                        ev_doc.append(inner)
                    else:
                        ev_doc = []
                j += 1
            # Attach field-level doc comments to the last parsed field where they belong.
            events.append(ev)
            saw_event_attr = False
            pending_doc = []
            i = j
            continue
        elif DOC_COMMENT_RE.match(line) or line.strip() == "" or line.strip() == CONTRACT_EVENT_ATTR:
            if DOC_COMMENT_RE.match(line) or line.strip() == "":
                pending_doc.append(line)
        else:
            pending_doc = []
        i += 1

    _attach_emissions(text, events)
    errors.sort(key=lambda e: (e.code, e.name))
    events.sort(key=lambda e: e.name)
    return Surface(lib_rs_sha256=sha, errors=errors, events=events)


def _attach_emissions(text: str, events: EventStruct | list[EventStruct]) -> None:
    """Map publish sites (`Struct { name: symbol_short!("x"), ... }`) to entrypoints."""
    by_name = {e.name: e for e in events}

    fn_spans: list[tuple[str, int, int]] = []
    starts = [(m.group(1), m.start()) for m in FN_RE.finditer(text)]
    for idx, (fname, start) in enumerate(starts):
        end = starts[idx + 1][1] if idx + 1 < len(starts) else len(text)
        fn_spans.append((fname, start, end))

    def enclosing_fn(offset: int) -> str | None:
        for fname, start, end in fn_spans:
            if start <= offset < end:
                return fname
        return None

    for m in PUBLISH_RE.finditer(text):
        ev = by_name.get(m.group(1))
        if ev is None:
            continue
        if not ev.name_symbol:
            ev.name_symbol = m.group(2)
        fn = enclosing_fn(m.start())
        if fn and fn not in ev.entrypoints:
            ev.entrypoints.append(fn)
