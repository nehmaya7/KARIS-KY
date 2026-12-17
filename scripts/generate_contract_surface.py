#!/usr/bin/env python3
"""Regenerate contract-surface documentation from escrow/src/lib.rs.

Deterministically produces:
  * docs/generated/contract-surface.json  (machine-readable snapshot)
  * the generated region of docs/escrow-error-messages.md
  * the generated region of docs/EVENT_SCHEMA.md

Curated prose outside the marker-delimited regions is preserved untouched.
Per-code curated notes (entrypoints, trigger, recommended client action,
emission) live in docs/generated/error-notes.json and are merged into the
generated reference table, so new typed error codes surface automatically even
before their curated notes are filled in.

Usage:
  python3 scripts/generate_contract_surface.py            # regenerate files
  python3 scripts/generate_contract_surface.py --check    # fail on drift (CI)
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import contract_surface as cs  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
LIB = ROOT / cs.LIB_RS
ERROR_DOC = ROOT / "docs" / "escrow-error-messages.md"
EVENT_DOC = ROOT / "docs" / "EVENT_SCHEMA.md"
SNAPSHOT = ROOT / "docs" / "generated" / "contract-surface.json"
NOTES = ROOT / "docs" / "generated" / "error-notes.json"
SDK_TYPES = ROOT / "sdk-ts" / "src" / "types.ts"

ERROR_MARK_START = "<!-- generated:error-reference:start -->"
ERROR_MARK_END = "<!-- generated:error-reference:end -->"
EVENT_MARK_START = "<!-- generated:events:start -->"
EVENT_MARK_END = "<!-- generated:events:end -->"

# Codes are grouped by domain so SDKs can map coarse categories.
# Codes are grouped by domain so SDKs can map coarse categories; the curated
# range-group table in docs/escrow-error-messages.md lists the same spans.


def load_notes() -> dict[str, dict[str, str]]:
    if NOTES.exists():
        return json.loads(NOTES.read_text(encoding="utf-8"))
    return {}


def variant_cell(variants: list[cs.ErrorVariant]) -> str:
    return " / ".join(f"`{v.name}`" for v in variants)


def error_table(surface: cs.Surface, notes: dict[str, dict[str, str]]) -> str:
    lines = [
        "Rows below are generated from the `EscrowError` enum in `escrow/src/lib.rs`",
        f"(SHA-256 `{surface.lib_rs_sha256[:12]}`). Curated per-code notes come from",
        "`docs/generated/error-notes.json`; regenerate with",
        "`python3 scripts/generate_contract_surface.py`.",
        "",
        "| Code | Variant | Description | Entrypoint(s) | Trigger | Recommended client action | Emission |",
        "| ---: | --- | --- | --- | --- | --- | --- |",
    ]
    for code in sorted(surface.errors_by_code()):
        variants = surface.errors_by_code()[code]
        n = notes.get(str(code), {})
        lines.append(
            "| {} | {} | {} | {} | {} | {} | {} |".format(
                code,
                variant_cell(variants),
                variants[0].description or "—",
                n.get("entrypoints", "—"),
                n.get("trigger", "—"),
                n.get("action", "—"),
                n.get("emission", "typed"),
            )
        )
    return "\n".join(lines)


def topics_table(ev: cs.EventStruct) -> str:
    rows = ["| Index | Field | Type | Value |", "| ---: | --- | --- | --- |"]
    rows.append(f"| 0 | fixed event topic | `Symbol` | `{cs.snake_case(ev.name)}` |")
    rows.append(f"| 1 | `name` | `Symbol` | `{ev.name_symbol or '—'}` |")
    idx = 2
    for f in ev.fields:
        if not f.topic or f.name == "name":
            continue
        value = "Escrow invoice id" if f.name == "invoice_id" else "—"
        rows.append(f"| {idx} | `{f.name}` | `{f.type_}` | {value} |")
        idx += 1
    return "\n".join(rows)


# Internal contract helpers that publish shared events; mapped to the public
# entrypoints integrators actually call.
ENTRYPOINT_ALIASES = {"fund_impl": ["fund", "fund_with_commitment"]}


def event_region(surface: cs.Surface) -> str:
    out: list[str] = ["## Event Catalog", ""]
    out.append(
        f"The current contract defines {len(surface.events)} event structs. "
        "This catalog and the layout sections below are generated from the "
        "`#[contractevent]` structs and their publish sites in `escrow/src/lib.rs` "
        "(SHA-256 `" + surface.lib_rs_sha256[:12] + "`) by "
        "`python3 scripts/generate_contract_surface.py`."
    )
    out += [
        "",
        "| Rust event | `name` symbol | Entrypoint(s) |",
        "|---|---:|---|",
    ]
    for ev in surface.events:
        sym = f"`{ev.name_symbol}`" if ev.name_symbol else "— (no publish site found)"
        eps: list[str] = []
        for e in ev.entrypoints:
            eps.extend(ENTRYPOINT_ALIASES.get(e, [e]))
        eps_text = ", ".join(f"`{e}`" for e in sorted(set(eps))) or "—"
        out.append(f"| `{ev.name}` | {sym} | {eps_text} |")

    out += ["", "## Complete Topic And Data Layout", ""]
    for ev in surface.events:
        out += [f"### `{ev.name}`", ""]
        if ev.description:
            out += [ev.description, ""]
        if ev.entrypoints:
            eps: list[str] = []
            for e in ev.entrypoints:
                eps.extend(ENTRYPOINT_ALIASES.get(e, [e]))
            out += [
                "Emitted by " + ", ".join(f"`{e}`" for e in sorted(set(eps))) + ".",
                "",
            ]
        out += ["Topics:", "", topics_table(ev), ""]
        data_fields = [f for f in ev.fields if not f.topic]
        out += ["Data:", "", "| Field | Type |", "|---|---|"]
        for f in data_fields:
            out.append(f"| `{f.name}` | `{f.type_}` |")
        out += [""]
    return "\n".join(out).rstrip() + "\n"


def splice_region(text: str, start_marker: str, end_marker: str, content: str) -> str:
    if start_marker not in text or end_marker not in text:
        raise SystemExit(
            f"markers missing: expected {start_marker} / {end_marker}. "
            "Insert them around the generated region before running."
        )
    head, rest = text.split(start_marker, 1)
    _, tail = rest.split(end_marker, 1)
    body = content.rstrip("\n") + "\n"
    return f"{head}{start_marker}\n{body}{end_marker}{tail}"


def sdk_code_sets() -> tuple[set[int], set[int]]:
    """Return (enum discriminants, documented labels) parsed from sdk-ts types."""
    text = SDK_TYPES.read_text(encoding="utf-8")
    enum_codes: set[int] = set()
    labels_codes: set[int] = set()

    for m in re.finditer(r"export enum ([A-Za-z0-9_]+) \{", text):
        block_start = m.end()
        depth = 1
        i = block_start
        while i < len(text) and depth > 0:
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
            i += 1
        block = text[block_start:i]
        enum_codes |= {int(c) for c in re.findall(r"=\s*(\d+)\s*,", block)}

    labels_m = re.search(r"ESCROW_ERROR_LABELS[^=]*= \{", text)
    if labels_m:
        depth = 1
        i = labels_m.end()
        while i < len(text) and depth > 0:
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
            i += 1
        labels_codes |= {int(c) for c in re.findall(r"^\s{2}(\d+):", text[labels_m.end():i], re.M)}
    return enum_codes, labels_codes


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true", help="verify committed files match regeneration")
    args = ap.parse_args()

    surface = cs.parse_lib_rs(LIB)
    notes = load_notes()

    for code, names in sorted(surface.duplicate_error_codes().items()):
        print(
            f"warning: error code {code} is assigned to multiple variants: {', '.join(names)} "
            "(append-only policy requires unique codes; renumber the newest variant)",
            file=sys.stderr,
        )

    contract_codes = surface.error_codes()
    enum_codes, label_codes = sdk_code_sets()
    problems: list[str] = []
    for missing in sorted(contract_codes - enum_codes):
        problems.append(
            f"sdk-ts/src/types.ts error enum is missing contract code {missing} "
            "(append the variant to the enum in sdk-ts/src/types.ts)"
        )
    for missing in sorted(contract_codes - label_codes):
        problems.append(
            f"sdk-ts/src/types.ts ESCROW_ERROR_LABELS is missing code {missing} "
            "(append a label so SDK consumers can render the typed error)"
        )
    stale_notes = sorted(set(notes) - {str(c) for c in contract_codes})
    for code in stale_notes:
        problems.append(
            f"docs/generated/error-notes.json references unknown error code {code}; remove the stale entry"
        )

    expected_error_doc = splice_region(
        ERROR_DOC.read_text(encoding="utf-8"),
        ERROR_MARK_START,
        ERROR_MARK_END,
        error_table(surface, notes),
    )
    expected_event_doc = splice_region(
        EVENT_DOC.read_text(encoding="utf-8"),
        EVENT_MARK_START,
        EVENT_MARK_END,
        event_region(surface),
    )
    expected_snapshot = json.dumps(surface.to_json(), indent=2, sort_keys=True) + "\n"

    drift = []
    current_error_doc = ERROR_DOC.read_text(encoding="utf-8")
    current_event_doc = EVENT_DOC.read_text(encoding="utf-8")
    current_snapshot = SNAPSHOT.read_text(encoding="utf-8") if SNAPSHOT.exists() else None
    if expected_error_doc != current_error_doc:
        drift.append("docs/escrow-error-messages.md")
    if expected_event_doc != current_event_doc:
        drift.append("docs/EVENT_SCHEMA.md")
    if expected_snapshot != current_snapshot:
        drift.append("docs/generated/contract-surface.json")

    if args.check:
        for path in drift:
            print(f"error: {path} is stale; run scripts/generate_contract_surface.py and commit the result")
        for p in problems:
            print(f"error: {p}")
        if drift or problems:
            print(
                "\nRemediation:\n"
                "  python3 scripts/generate_contract_surface.py\n"
                "  git add docs/escrow-error-messages.md docs/EVENT_SCHEMA.md docs/generated/\n"
                "  git commit -m \"docs(contract): regenerate contract surface reference\""
            )
            return 1
        print(
            f"contract surface OK: {len(surface.errors)} error variants "
            f"({len(contract_codes)} distinct codes), {len(surface.events)} event structs"
        )
        return 0

    ERROR_DOC.write_text(expected_error_doc, encoding="utf-8")
    EVENT_DOC.write_text(expected_event_doc, encoding="utf-8")
    SNAPSHOT.parent.mkdir(parents=True, exist_ok=True)
    SNAPSHOT.write_text(expected_snapshot, encoding="utf-8")
    for p in problems:
        print(f"warning: {p}")
    print(f"regenerated: {len(surface.errors)} error variants, {len(surface.events)} event structs")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
