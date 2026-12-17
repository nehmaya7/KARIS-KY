#!/usr/bin/env python3
"""Emit the release-notes appendix listing contract-facing surface changes.

Diffs the typed error codes and `#[contractevent]` types between two revisions
of escrow/src/lib.rs, using the same extractor that generates
docs/escrow-error-messages.md and docs/EVENT_SCHEMA.md.

New error codes and new event types are listed for release notes; removed codes
or events fail the run, because the contract surface is append-only.

Usage:
  python3 scripts/release_appendix.py --previous-ref v0.1.0 --out appendix.md
  python3 scripts/release_appendix.py                    # no previous release
"""

from __future__ import annotations

import argparse
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import contract_surface as cs  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]


def surface_for_ref(ref: str | None) -> cs.Surface | None:
    if not ref:
        return None
    proc = subprocess.run(
        ["git", "-C", str(ROOT), "show", f"{ref}:{cs.LIB_RS}"],
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        raise SystemExit(f"error: cannot read {cs.LIB_RS} at revision {ref!r}: {proc.stderr.strip()}")
    return cs.parse_text(proc.stdout)


def render(previous: cs.Surface | None, current: cs.Surface, previous_label: str) -> tuple[str, list[str]]:
    warnings: list[str] = []
    prev_errors = previous.errors_by_code() if previous else {}
    prev_events = previous.event_names() if previous else set()

    cur_errors = current.errors_by_code()
    cur_events = current.event_names()

    removed_codes = sorted(set(prev_errors) - set(cur_errors))
    removed_events = sorted(prev_events - cur_events)
    new_codes = sorted(set(cur_errors) - set(prev_errors))
    new_events = sorted(cur_events - prev_events)

    for code, names in sorted(current.duplicate_error_codes().items()):
        warnings.append(
            f"error code {code} is assigned to multiple variants ({', '.join(names)}); "
            "append-only policy requires unique codes"
        )

    lines = ["### Contract surface changes", ""]
    lines.append(f"Derived from `{cs.LIB_RS}` at this release versus {previous_label}.")
    lines.append("Extraction source: `scripts/contract_surface.py` (same generator backing "
                 "`docs/escrow-error-messages.md` and `docs/EVENT_SCHEMA.md`).")

    lines += ["", "#### New typed error codes", ""]
    if new_codes:
        lines += ["| Code | Variant | Description |", "| ---: | --- | --- |"]
        for code in new_codes:
            for v in cur_errors[code]:
                lines.append(f"| {code} | `{v.name}` | {v.description or '—'} |")
    else:
        lines.append("None.")

    lines += ["", "#### New event types", ""]
    if new_events:
        lines += ["| Rust event | `name` symbol | Entrypoint(s) |", "| --- | --- | --- |"]
        by_name = {e.name: e for e in current.events}
        for name in new_events:
            ev = by_name[name]
            sym = ev.name_symbol or "—"
            eps = ", ".join(f"`{e}`" for e in ev.entrypoints) or "—"
            lines.append(f"| `{ev.name}` | `{sym}` | {eps} |")
    else:
        lines.append("None.")

    if removed_codes or removed_events:
        detail = ", ".join(
            [f"error codes {c}" for c in removed_codes] + [f"event {e}" for e in removed_events]
        )
        lines += ["", "#### Append-only violations", "", f"Removed surface: {detail}."]
    lines.append("")
    return "\n".join(lines), warnings


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--previous-ref", default="", help="previous release tag or revision (omit for first release)")
    ap.add_argument("--previous-label", default="", help="label used in the appendix header")
    ap.add_argument("--current-ref", default="HEAD", help="revision of the release (used only for the label)")
    ap.add_argument("--out", help="write appendix to this path instead of stdout")
    args = ap.parse_args()

    previous = surface_for_ref(args.previous_ref)
    current = cs.parse_lib_rs(ROOT / cs.LIB_RS)

    label = args.previous_label or (args.previous_ref or "repository inception")
    body, warnings = render(previous, current, f"`{label}`")

    for w in warnings:
        print(f"warning: {w}", file=sys.stderr)

    hard_fail = False
    if previous is not None:
        removed_codes = sorted(set(previous.errors_by_code()) - set(current.errors_by_code()))
        removed_events = sorted(previous.event_names() - current.event_names())
        if removed_codes or removed_events:
            hard_fail = True
            print(
                "error: append-only policy violated; removed error codes "
                f"{removed_codes} and/or events {removed_events}; restore them before releasing",
                file=sys.stderr,
            )

    if args.out:
        Path(args.out).write_text(body, encoding="utf-8")
        print(f"appendix written to {args.out}")
    else:
        sys.stdout.write(body)

    return 1 if hard_fail else 0


if __name__ == "__main__":
    raise SystemExit(main())
