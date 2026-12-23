#!/usr/bin/env python3
"""Append per-module cargo-mutants scores and surviving mutants to the CI summary."""

import argparse
import json
import os
import re
import sys
from pathlib import Path


MODULES = ("funding", "settlement", "validation", "admin", "sharding")


def baseline_scores(path):
    scores = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        module_cell = cells[0].strip("`") if cells else ""
        if len(cells) >= 2 and module_cell in {f"{module}.rs" for module in MODULES}:
            match = re.fullmatch(r"([0-9]+(?:\.[0-9]+)?)%", cells[1])
            scores[module_cell[:-3]] = float(match.group(1)) if match else None
    return scores


def read_counts(outcomes_path):
    data = json.loads(outcomes_path.read_text(encoding="utf-8"))
    counts = {
        name: int(data.get(name, 0))
        for name in ("caught", "missed", "timeout", "unviable", "success")
    }
    viable = sum(counts[name] for name in ("caught", "missed", "timeout", "success"))
    counts["score"] = counts["caught"] / viable * 100 if viable else None
    return counts


def format_score(score):
    return f"{score:.2f}%" if score is not None else "n/a"


def summarize(results, baseline_path):
    baselines = baseline_scores(baseline_path)
    lines = [
        "## Escrow mutation testing",
        "",
        "Informational only; missed mutants and timeouts do not gate merges.",
        "",
        "| Module | Current score | Baseline | Delta | Caught | Missed | Timeouts | Unviable |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    survivors = []

    for module in MODULES:
        output_dir = results / module / "mutants.out"
        counts = read_counts(output_dir / "outcomes.json")
        previous = baselines.get(module)
        current = counts["score"]
        delta = (
            f"{current - previous:+.2f} pp"
            if current is not None and previous is not None
            else "n/a"
        )
        lines.append(
            f"| `{module}.rs` | {format_score(current)} | {format_score(previous)} "
            f"| {delta} | {counts['caught']} | {counts['missed']} "
            f"| {counts['timeout']} | {counts['unviable']} |"
        )

        missed_path = output_dir / "missed.txt"
        if missed_path.exists():
            mutants = [
                line.strip()
                for line in missed_path.read_text(encoding="utf-8").splitlines()
                if line.strip()
            ]
            if mutants:
                survivors.append(f"### `{module}.rs` survivors")
                survivors.extend(
                    f"- `{mutant}` - disposition pending maintainer triage."
                    for mutant in mutants
                )

    lines.extend(
        [
            "",
            "Score = caught / (caught + missed + timeout + succeeded); unviable mutants are "
            "excluded and timeouts are conservatively counted as not caught.",
            "",
            "Surviving mutants are listed below; review and record owner dispositions in "
            "`docs/mutation-baseline.md`.",
            "",
        ]
    )
    lines.extend(survivors or ["No missed mutants were reported.", ""])

    report = "\n".join(lines) + "\n"
    summary_path = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary_path:
        with open(summary_path, "a", encoding="utf-8") as summary_file:
            summary_file.write(report)
    else:
        sys.stdout.write(report)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--results", type=Path, required=True)
    parser.add_argument("--baseline", type=Path, required=True)
    args = parser.parse_args()
    summarize(args.results, args.baseline)


if __name__ == "__main__":
    main()
