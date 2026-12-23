# Release Build Recipe

This document prescribes the canonical process for building and verifying reproducible WASM artifacts for releases.

## Quick Start

### For Release Engineering

1. **Merge to main**: All changes intended for release must be on the main branch.
2. **Tag the release**: 
   ```bash
   git tag -s v1.2.3 -m "Release v1.2.3"
   git push origin v1.2.3
   ```
3. **Wait for CI**:
   - `fmt-build-test` runs first (format, lint, test).
   - `verify-wasm-reproducibility` triggers automatically on the tag.
4. **Verify reproducibility**: Watch the GitHub Actions dashboard for the reproducibility job.
   - ✓ Green: Both builds passed and produced identical SHA256 hashes. Safe to deploy.
   - ✗ Red: Check the diagnosis artifact for the source of nondeterminism.
5. **Deploy**: Once verified, download the WASM from the release and deploy per your operations guide.

### For Integrators

After pulling a release, verify the artifact before integrating:

```bash
# Download the WASM from the GitHub release
wget https://github.com/liquifact/karis-ky/releases/download/v1.2.3/karis_ky_escrow.wasm

# Normalize paths (same script as CI)
python3 scripts/normalize_wasm_paths.py karis_ky_escrow.wasm

# Compute hash
sha256sum karis_ky_escrow.wasm

# Compare against the reproducibility report artifact from GitHub Actions
# (available on the release page or CI workflow details)
```

## Build Environment Specification

### Operating System & Runtime

- **OS**: Linux (Ubuntu 22.04 or later, standard GitHub Actions runner)
- **Docker**: Not used; builds run directly on the runner filesystem
- **Network**: Standard GitHub Actions network access (crates.io registry)

### Rust & Cargo Toolchain

- **Installation**: `dtolnay/rust-toolchain@stable` GitHub Action
  - Installs the latest stable Rust release
  - Includes components: `rustfmt`, `clippy`, `llvm-tools-preview`
- **Target**: `wasm32-unknown-unknown` (added via `rustup target add`)
- **Version lock**: `Cargo.lock` committed to the repository (never use `-u` or `--update-lockfile` in CI)

### Cargo Build Configuration

```bash
cargo build \
  --target wasm32-unknown-unknown \
  --release \
  -p karis_ky_escrow \
  --locked
```

| Flag | Purpose |
|------|---------|
| `--target wasm32-unknown-unknown` | Compile to pure WASM (no libc, no sysroot) |
| `--release` | Optimize for size and performance; enable LTO |
| `-p karis_ky_escrow` | Build only the contract, not test utils |
| `--locked` | Use exact versions from `Cargo.lock`; fail if lock file is missing |

### Environment Variables

```bash
export REQUIRE_GIT_METADATA=1          # Fail build if git commit unavailable
export CARGO_HTTP_MULTIPLEXING=false   # Disable HTTP/2 pipelining for consistency
```

### Artifact Locations

- **WASM binary**: `target/wasm32-unknown-unknown/release/karis_ky_escrow.wasm`
- **Build metadata JSON**: `target/build_metadata.json`
- **Source of truth (versions)**: `escrow/src/lib.rs` (`SCHEMA_VERSION`, `CONTRACT_INTERFACE_VERSION`)

## Versioning Model

### Schema Version (`SCHEMA_VERSION`)

- **Location**: `escrow/src/lib.rs`
- **Current**: 7
- **Incremented when**: Storage structure (Soroban `DataKey` enum or entry struct) changes in an incompatible way
- **Redeploy required**: Yes (operator must run migration or redeploy)
- **Embedded in**: WASM binary via `build.rs`, validated by `scripts/validate_build_metadata.py`

### Interface Version (`CONTRACT_INTERFACE_VERSION`)

- **Location**: `escrow/src/lib.rs`
- **Current**: 1
- **Incremented when**: User-facing contract behavior changes (new methods, changed signatures, different return types, changed error codes)
- **Redeploy required**: No (can be deployed as a contract upgrade if Soroban supports it)
- **Embedded in**: WASM binary via `build.rs`, surfaced via `LiquifactEscrow::get_interface_version` on-chain

### Semver Alignment

| Component | Semver | Example |
|-----------|--------|---------|
| Major release | Major version bump + possible schema migration | v1.0.0 → v2.0.0 (schema 7 → 8) |
| Feature release | Minor version bump + interface version bump | v1.2.3 → v1.3.0 (interface 1 → 2) |
| Bug fix release | Patch version bump; versions unchanged | v1.2.3 → v1.2.4 (schema 7, interface 1) |

## Build Metadata Validation

### Automatic CI Validation

The CI workflow step **"Validate embedded build metadata"** runs after every WASM build:

```bash
python3 scripts/validate_build_metadata.py \
  --json target/build_metadata.json \
  --lib escrow/src/lib.rs
```

This script:
1. Reads the JSON sidecar written by `escrow/build.rs`
2. Extracts `SCHEMA_VERSION` and `CONTRACT_INTERFACE_VERSION` from source
3. Asserts that embedded values match the source of truth
4. Fails the build if mismatches are detected

### Manual Verification

To verify build metadata locally:

```bash
# After running `cargo build --target wasm32-unknown-unknown --release -p karis_ky_escrow`
python3 scripts/validate_build_metadata.py
```

Expected output:
```
────────────────────────────────────────────────────────────
Build metadata validation
────────────────────────────────────────────────────────────
  Source  SCHEMA_VERSION       : 7
  Artifact SCHEMA_VERSION      : 7
  Source  INTERFACE_VERSION    : 1
  Artifact INTERFACE_VERSION   : 1
  Git commit (short)           : abc1234f
  Build timestamp (UTC)        : 2024-12-18T15:30:45Z
  Cargo package version        : 0.1.0
  Rust compiler version        : rustc 1.75.0 (stable)
────────────────────────────────────────────────────────────
OK    SCHEMA_VERSION matches (7)
OK    INTERFACE_VERSION matches (1)
────────────────────────────────────────────────────────────
RESULT: PASSED
```

## Reproducibility Verification

### Workflow: `verify-wasm-reproducibility.yml`

Runs on:
- **Release tags**: Any push to `refs/tags/v*` (e.g., `v1.2.3`)
- **Nightly**: 02:00 UTC daily (cron: `0 2 * * *`)

### Two-Build Process

| Step | Build 1 | Build 2 |
|------|---------|---------|
| **Checkout** | Current workspace | Fresh clone in `/tmp/karis-ky-build2` |
| **Cache clear** | `~/.cargo/registry/{cache,index}` and `target/` | `~/.cargo/registry/{cache,index}` only |
| **Build** | `cargo build --locked --release ...` | `cargo build --locked --release ...` |
| **Normalize** | `scripts/normalize_wasm_paths.py` | `scripts/normalize_wasm_paths.py` |
| **Hash** | `sha256sum` | `sha256sum` |
| **Compare** | Byte-for-byte equality | PASS ✓ or FAIL ✗ |

### Artifacts Retained

| Name | Contents | Use |
|------|----------|-----|
| `wasm-build-1` | Normalized WASM from Build 1 | Archive / audit |
| `wasm-build-2` | Normalized WASM from Build 2 | Archive / audit |
| `wasm-reproducibility-report` | JSON (hashes, Rust version, timestamp) | CI dashboard / release notes |
| `wasm-reproducibility-diagnosis` (on failure) | Detailed diff, metadata, divergence offset | Nondeterminism investigation |

## Troubleshooting

### Build Fails: `REQUIRE_GIT_METADATA=1`

**Symptom**: Build error "git rev-parse --short HEAD exited non-zero (REQUIRE_GIT_METADATA=1)"

**Cause**: Build is not running inside a git repository.

**Fix**:
- Ensure `.git/` directory exists and is valid.
- Run `git status` to verify the repo is healthy.
- If building from a tarball, extract from the GitHub release (which includes `.git`).

### Reproducibility Check Fails: SHA256 Mismatch

**Symptom**: Two builds produce different SHA256 hashes.

**Investigation**:
1. Download the `wasm-reproducibility-diagnosis` artifact.
2. Check binary size comparison — if sizes differ significantly, the nondeterminism is in code, not metadata.
3. Check "First divergence" offset — if it's early (< 10KB), suspect Mach-O headers or debug sections.
4. Compare build metadata — timestamp and Rust version should match (or be acceptable differences).

**Common fixes**:
- Regenerate `Cargo.lock`: `cargo update --locked` (commit to repo if versions changed)
- Verify no git submodules or path dependencies are involved.
- Check for `codegen-units = 1` or other LTO settings that might interact with parallelism.
- File an issue if the nondeterminism persists.

### Path Normalization Fails

**Symptom**: `python3 scripts/normalize_wasm_paths.py` exits with non-zero status.

**Causes**:
- File not found: Check the WASM path and permissions.
- Invalid WASM magic bytes: Artifact may be corrupted or not a WASM module.
- Write permission denied: Ensure the script can write to the artifact location.

**Fix**:
```bash
# Verify WASM magic bytes (should start with "0asm" = 0x00 0x61 0x73 0x6d)
file target/wasm32-unknown-unknown/release/karis_ky_escrow.wasm

# Try normalization with verbose output
python3 -u scripts/normalize_wasm_paths.py target/wasm32-unknown-unknown/release/karis_ky_escrow.wasm
```

## Implementation Checklist

- [x] Add `CONTRACT_INTERFACE_VERSION` constant to `escrow/src/lib.rs`
- [x] Update `build.rs` to extract interface version (uses generic `extract_const`, already works)
- [x] Update `validate_build_metadata.py` to validate interface version (uses generic extraction, already works)
- [x] Create `verify-wasm-reproducibility.yml` workflow
- [x] Create `normalize_wasm_paths.py` script
- [x] Document build recipe and versioning model
- [x] Add reproducibility guide

## References

- **Build script**: `escrow/build.rs`
- **Metadata validation**: `scripts/validate_build_metadata.py`
- **Path normalization**: `scripts/normalize_wasm_paths.py`
- **Reproducibility details**: `docs/WASM_REPRODUCIBILITY.md`
- **WASM size tracking**: `docs/WASM_SIZE_TRACKING.md` (related)
