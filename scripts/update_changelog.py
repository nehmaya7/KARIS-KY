#!/usr/bin/env python3
"""Splice git-cliff output into CHANGELOG.md, preserving the hand-maintained intro.

CHANGELOG.md layout:

    <curated intro — maintained by hand, never touched by this script>
    <!-- changelog:generated:start -->
    <generated release sections, newest first>
    <!-- changelog:generated:end -->

The generated region is replaced wholesale on each release, so regeneration is
deterministic: same history + same cliff.toml => same bytes.
"""

from __future__ import annotations

import argparse
from pathlib import Path

MARK_START = "<!-- changelog:generated:start -->"
MARK_END = "<!-- changelog:generated:end -->"


def splice(changelog: str, body: str, appendix: str) -> str:
    if MARK_START not in changelog or MARK_END not in changelog:
        raise SystemExit(f"CHANGELOG.md is missing the {MARK_START} / {MARK_END} markers")
    head, rest = changelog.split(MARK_START, 1)
    _, tail = rest.split(MARK_END, 1)
    generated = body.rstrip("\n")
    if appendix.strip():
        generated += "\n\n" + appendix.rstrip("\n")
    generated += "\n"
    return f"{head}{MARK_START}\n{generated}{MARK_END}{tail}"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--changelog", default="CHANGELOG.md")
    ap.add_argument("--body", required=True, help="git-cliff output file for the release")
    ap.add_argument("--appendix", default="", help="release appendix file (contract surface changes)")
    args = ap.parse_args()

    changelog_path = Path(args.changelog)
    changelog = changelog_path.read_text(encoding="utf-8")
    body = Path(args.body).read_text(encoding="utf-8")
    appendix = Path(args.appendix).read_text(encoding="utf-8") if args.appendix else ""

    changelog_path.write_text(splice(changelog, body, appendix), encoding="utf-8")
    print(f"updated {changelog_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
