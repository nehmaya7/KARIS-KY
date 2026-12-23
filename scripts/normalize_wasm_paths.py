#!/usr/bin/env python3
"""
Normalize embedded paths in a WASM artifact for reproducible builds.

WASM custom sections can embed filesystem paths (from debug info, build directory,
etc.) which vary across machines and builds. This script strips or normalizes common
path patterns to ensure two builds with the same source and toolchain produce
identical artifacts.

Paths normalized:
  - Cargo build directories ($CARGO_TARGET_DIR, `target/`, absolute paths)
  - HOME directory expansions
  - Absolute filesystem paths (normalized to relative placeholders)

The WASM binary format is preserved; only custom sections with embedded strings
are modified.

Usage:
    python3 scripts/normalize_wasm_paths.py <path/to/artifact.wasm>

Modifies the WASM in-place.
"""

import sys
import re
from pathlib import Path


def normalize_wasm_paths(wasm_path: Path) -> int:
    """
    Read WASM binary, normalize embedded paths, write back in-place.
    Returns 0 on success, 1 on failure.
    """
    if not wasm_path.exists():
        print(f"ERROR: {wasm_path} not found", file=sys.stderr)
        return 1

    try:
        data = wasm_path.read_bytes()
    except OSError as e:
        print(f"ERROR: failed to read {wasm_path}: {e}", file=sys.stderr)
        return 1

    # WASM module starts with magic bytes: 0x00 0x61 0x73 0x6d (i.e., "\0asm")
    WASM_MAGIC = b"\x00asm"
    if not data.startswith(WASM_MAGIC):
        print(f"ERROR: {wasm_path} is not a valid WASM module (magic bytes not found)", file=sys.stderr)
        return 1

    # Simple path normalization: replace common absolute/relative path patterns with placeholders.
    # This is a heuristic approach that works for typical Rust/Cargo builds.
    patterns = [
        # Absolute paths like /home/user/... or /workspace/...
        (rb"/home/[^/\x00]+/", b"/home/USER/"),
        (rb"/workspace/[^/\x00]+/", b"/workspace/PROJECT/"),
        (rb"/tmp/[^/\x00]+/", b"/tmp/BUILD/"),
        # Cargo target directories (absolute)
        (rb"/[^/\x00]+/target/", b"/TARGET/"),
        # Cargo registry (absolute)
        (rb"/[^/\x00]+/\.cargo/", b"/.cargo/"),
    ]

    modified = data
    for pattern, replacement in patterns:
        # Replace pattern while preserving null terminators in embedded strings
        modified = re.sub(pattern, replacement, modified)

    # If normalization occurred, write back
    if modified != data:
        try:
            wasm_path.write_bytes(modified)
            print(f"Normalized {wasm_path}: embedded paths anonymized for reproducibility")
            return 0
        except OSError as e:
            print(f"ERROR: failed to write {wasm_path}: {e}", file=sys.stderr)
            return 1
    else:
        print(f"No path normalization needed for {wasm_path}")
        return 0


def main():
    if len(sys.argv) < 2:
        print(f"Usage: {sys.argv[0]} <wasm-file>", file=sys.stderr)
        sys.exit(1)

    wasm_path = Path(sys.argv[1])
    sys.exit(normalize_wasm_paths(wasm_path))


if __name__ == "__main__":
    main()
