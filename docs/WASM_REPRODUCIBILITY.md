# WASM Reproducibility Guide

## Overview

Deployment trust requires that two clean builds of the same commit produce byte-identical WASM artifacts. This document describes the build recipe, verification process, and nondeterminism diagnosis.

## Build Recipe

### Canonical Build Environment

The reproducible build is performed under these constraints:

| Component | Requirement | Rationale |
|-----------|-------------|-----------|
| **Rust toolchain** | Pinned in `.github/workflows/verify-wasm-reproducibility.yml` via `dtolnay/rust-toolchain@stable` | Deterministic compiler version across runs |
| **Target** | `wasm32-unknown-unknown` | Standard WASM target, no host system dependencies |
| **Cargo.lock** | **Committed to repo** (`Cargo.lock` present and tracked) | Frozen dependency versions, offline builds with `--locked` |
| **Build flags** | `--locked --release` | Prevents Cargo from discovering newer deps; release optimization deterministic |
| **Environment** | `REQUIRE_GIT_METADATA=1` | Fail build if git commit cannot be captured (see below) |
| **Networking** | `CARGO_HTTP_MULTIPLEXING=false` | Disable HTTP/2 pipelining (some registries cache differently with pipelining) |
| **Cache strategy** | Fresh downloads before each build; no incremental reuse | Eliminates incremental cache artifacts |

### Build Metadata Embedding

The `escrow/build.rs` script captures and embeds metadata at compile time:

- **Git commit** (`BUILD_GIT_COMMIT`, `BUILD_GIT_FULL_COMMIT`): From `git rev-parse --short HEAD` and `git rev-parse HEAD`
- **Build timestamp** (`BUILD_TIMESTAMP`): From `date -u +%Y-%m-%dT%H:%M:%SZ`
- **Package version** (`BUILD_PKG_VERSION`): From `Cargo.toml` (always the same for a given commit)
- **Rust version** (`BUILD_RUST_VERSION`): From `rustc --version`
- **Schema and interface versions** (`BUILD_SCHEMA_VERSION`, `BUILD_INTERFACE_VERSION`): Extracted from source constants

The timestamp is not held constant; each build captures the wall-clock time of compilation. **This is intentional** — timestamps aid forensics and do not need to be byte-identical across builds (they are normalized out during hash comparison).

### Path Normalization

Rust/Cargo toolchains can embed filesystem paths in debug info and custom sections:

- Build directory paths (`/workspace/PROJECT/target/...`)
- Home directory paths (`/home/builder/...`)
- Absolute paths from the CI runner's filesystem

The `scripts/normalize_wasm_paths.py` script anonymizes these before hashing:

```bash
python3 scripts/normalize_wasm_paths.py target/wasm32-unknown-unknown/release/karis_ky_escrow.wasm
```

Patterns normalized:
| Pattern | Replacement | Example |
|---------|-------------|---------|
| `/home/*/` | `/home/USER/` | `/home/runner/work/...` → `/home/USER/...` |
| `/workspace/*/` | `/workspace/PROJECT/` | `/workspace/karis/...` → `/workspace/PROJECT/...` |
| `/tmp/*/` | `/tmp/BUILD/` | `/tmp/xyz/...` → `/tmp/BUILD/...` |
| `.../target/` | `/TARGET/` | `/home/user/project/target/...` → `/TARGET/...` |
| `.../.cargo/` | `/.cargo/` | `/home/user/.cargo/...` → `/.cargo/...` |

The normalization preserves the WASM binary format and only modifies embedded string content.

## Verification Workflow

### Trigger Points

The `.github/workflows/verify-wasm-reproducibility.yml` runs:

1. **On release tags**: Any push matching `refs/tags/v*` (e.g., `v1.2.3`)
2. **Nightly**: Every day at 02:00 UTC (cron: `0 2 * * *`) to catch trunk drift

### Build Process

**Build 1**: Original working directory
- Clear `~/.cargo/registry/cache`, `~/.cargo/registry/index`, and `target/`
- Compile with `cargo build --locked --release ...`
- Normalize paths
- Compute SHA256

**Build 2**: Isolated checkout in `/tmp/karis-ky-build2`
- Clone repository to fresh directory
- Checkout the same commit (`${{ github.sha }}`)
- Clear `~/.cargo/registry/cache`, `~/.cargo/registry/index`
- Compile with `cargo build --locked --release ...`
- Normalize paths
- Compute SHA256

### Success Criteria

✓ **PASS**: Both builds produce identical SHA256 hashes after path normalization.

✗ **FAIL**: Hashes differ → workflow fails and artifacts are retained for diagnosis.

### Artifacts Retained

| Name | Contents | Retention |
|------|----------|-----------|
| `wasm-build-1` | Normalized artifact from Build 1 | 90 days |
| `wasm-build-2` | Normalized artifact from Build 2 | 90 days |
| `wasm-reproducibility-report` | JSON report (hashes, timestamp, Rust version) | 90 days |
| `wasm-reproducibility-diagnosis` (on failure) | Detailed diff, metadata comparison, first divergence offset | 90 days |

## Diagnosing Nondeterminism

If the workflow fails (hashes differ), the diagnosis artifact contains:

### Binary Size Comparison

```
ls -lh /tmp/build1/karis_ky_escrow.wasm
ls -lh /tmp/build2/karis_ky_escrow.wasm
```

Identical sizes strongly suggest the nondeterminism is in a custom section (debug info, metadata) rather than the core code.

### First Divergence Offset

```bash
cmp -l build1.wasm build2.wasm | head -5
```

Outputs the first few byte offsets and values where the files differ, e.g.:

```
 28493 177 322
 28494 162 041
```

Shows the nondeterminism starts at offset 28493.

### Build Metadata Comparison

```json
// Build 1
{
  "git_commit": "abc1234",
  "build_timestamp": "2024-12-18T15:30:45Z",
  "rust_version": "rustc 1.75.0 (stable)",
  ...
}

// Build 2
{
  "git_commit": "abc1234",
  "build_timestamp": "2024-12-18T15:30:50Z",
  "rust_version": "rustc 1.75.0 (stable)",
  ...
}
```

Compare embedded metadata; timestamp differences are expected and acceptable.

## Common Nondeterminism Sources

| Source | Symptom | Fix |
|--------|---------|-----|
| **git metadata missing** | Build fails with `REQUIRE_GIT_METADATA=1` | Ensure build runs inside a git repository with valid `.git/HEAD` |
| **Timestamp embedding** | Bytes differ but metadata identical | Normalize timestamps before comparison (workflow does this) |
| **Absolute paths in debug info** | Offset varies, path patterns visible in diff | Use `normalize_wasm_paths.py` (workflow does this) |
| **Incremental artifacts** | Hashes differ if cache is reused | Clear `~/.cargo/registry/cache` and `target/` (workflow does this) |
| **Rustc version drift** | Different optimization codegen | Pin Rust version in CI (use `dtolnay/rust-toolchain` with explicit version if needed) |
| **Dependency source changes** | Registry served different version despite `Cargo.lock` | Regenerate lock file, verify no git deps or path substitutions |

## Release Process Integration

### Pre-Release Checklist

Before tagging a release:

1. Run the full CI suite (`fmt-build-test.yml`) on the release branch to ensure no blockers.
2. Push the tag: `git tag -s v1.2.3 && git push origin v1.2.3`
3. The `verify-wasm-reproducibility.yml` workflow automatically triggers.
4. Wait for both builds to complete and verify SHA256 equality in the job summary.
5. If builds succeed, the release is safe to deploy; metadata hashes are posted to the release notes.

### Deployment Validation

Downstream integrations should:

1. Download the release WASM artifact.
2. Normalize paths locally: `python3 normalize_wasm_paths.py <artifact.wasm>`
3. Compute SHA256 and compare against the published report from the CI workflow.
4. If hashes match, the artifact is verified as built from the expected commit.

## Implementation Notes

### Why Two Builds?

Building the same source twice in the same CI run can still leverage cached artifacts. Building in separate checkouts ensures:
- No shared Docker layer caches
- No reused incremental compiler state
- Identical environment (same runner, same network, same time skew) but independent artifact lineages

### Why Normalize Paths?

Soroban WASM targets compile with LLVM, which can embed debug information and build paths. These are benign but make byte-for-byte comparison fragile. Normalization removes them while preserving the binary structure and functionality.

### Why Not Pin Build Timestamp?

Build timestamps are fundamentally non-deterministic (they reflect wall-clock time). Rather than trying to freeze them, we:
1. Accept that timestamps differ between builds.
2. Normalize them before computing the final hash.
3. Store the original timestamps in metadata for audit trails.

If frozen timestamps become a requirement, set `BUILD_TIMESTAMP` as an env var in CI and pass it via `--env` to the build.rs script.

## Related Documentation

- **Build metadata validation**: `scripts/validate_build_metadata.py` and CI step "Validate embedded build metadata"
- **Escrow contract versioning**: `escrow/src/lib.rs` (`SCHEMA_VERSION`, `CONTRACT_INTERFACE_VERSION`)
- **Build script internals**: `escrow/build.rs`
- **WASM size tracking**: `scripts/check_wasm_size.py` and `docs/WASM_SIZE_TRACKING.md`
