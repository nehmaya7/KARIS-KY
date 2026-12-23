# WASM Reproducibility — Overview

This document provides a high-level overview of the reproducible WASM build system for karis-ky escrow contracts.

## What Is WASM Reproducibility?

**Definition**: Two independent builds of the same source code, using the same toolchain and dependencies, produce byte-identical WASM artifacts.

**Why It Matters**:
- **Deployment Trust**: Developers can verify that the deployed contract on-chain matches the source code they reviewed.
- **Supply Chain Security**: Reduces the risk of tampering, compiler bugs, or non-deterministic build side-effects.
- **Audit Trail**: Cryptographic hashes of verified builds become immutable proof of provenance.

## How It Works

### Three-Part System

1. **Build Recipe** (`.github/workflows/verify-wasm-reproducibility.yml`)
   - Builds the contract twice from the same commit
   - Each build runs in isolation (separate cache, fresh checkout for Build 2)
   - Normalizes embedded filesystem paths before comparison
   - Compares SHA256 hashes for byte-for-byte equality

2. **Path Normalization** (`scripts/normalize_wasm_paths.py`)
   - Removes or anonymizes filesystem paths embedded in WASM custom sections
   - Handles patterns like `/home/user/...`, `/workspace/project/...`, etc.
   - Preserves WASM binary structure and functionality

3. **Metadata Validation** (Existing: `scripts/validate_build_metadata.py`)
   - Verifies that embedded `SCHEMA_VERSION` and `CONTRACT_INTERFACE_VERSION` match source
   - Runs automatically as part of CI on every build
   - Now also validates the new `CONTRACT_INTERFACE_VERSION` constant

### Triggers

**Release tags**: Any push matching `refs/tags/v*` (e.g., `v1.2.3`)
```bash
git tag v1.2.3 && git push origin v1.2.3
# Automatically triggers both workflows:
# - fmt-build-test (standard CI)
# - verify-wasm-reproducibility (dual-build verification)
```

**Nightly**: Every day at 02:00 UTC (cron: `0 2 * * *`)
```
Catches regressions or nondeterminism in trunk builds
```

## Key Files

### New Files

| File | Purpose |
|------|---------|
| `.github/workflows/verify-wasm-reproducibility.yml` | Main verification workflow |
| `scripts/normalize_wasm_paths.py` | Path normalization utility |
| `scripts/test_normalize_wasm_paths.py` | Unit tests for normalization |
| `docs/WASM_REPRODUCIBILITY.md` | Technical deep-dive |
| `docs/RELEASE_BUILD_RECIPE.md` | Operational guide for release engineering |
| `docs/REPRODUCIBILITY_IMPLEMENTATION.md` | Implementation details |
| `docs/REPRODUCIBILITY_VALIDATION.md` | Quick validation checklist |

### Modified Files

| File | Change |
|------|--------|
| `escrow/src/lib.rs` | Added `pub const CONTRACT_INTERFACE_VERSION: u32 = 1;` |
| `scripts/validate_build_metadata.py` | Updated docstring to document interface version validation |

### Unchanged (Already Correct)

| File | Note |
|------|------|
| `escrow/build.rs` | Generic `extract_const()` already handles new constant |
| `.github/workflows/ci.yml` | Validation step already works with new constant |

## Quick Start

### For Release Engineering

**Create a release**:
```bash
git tag -s v1.2.3 -m "Release v1.2.3"
git push origin v1.2.3
```

**Wait for CI**:
- Both `fmt-build-test` and `verify-wasm-reproducibility` workflows run automatically
- Watch GitHub Actions dashboard for results

**Verify**:
- ✓ Green: Both builds produced identical SHA256 hashes. Safe to deploy.
- ✗ Red: Check the `wasm-reproducibility-diagnosis` artifact for details.

**Download artifacts**:
```bash
# From GitHub Actions or release page
# - wasm-reproducibility-report (JSON with hashes and versions)
# - wasm-build-1 and wasm-build-2 (normalized WASM artifacts)
```

### For Integrators

**After pulling a release**, verify the WASM before integrating:

```bash
# Download artifact
wget https://github.com/liquifact/karis-ky/releases/download/v1.2.3/karis_ky_escrow.wasm

# Normalize paths
python3 scripts/normalize_wasm_paths.py karis_ky_escrow.wasm

# Compute hash and compare against CI report
sha256sum karis_ky_escrow.wasm
# Should match the hash in wasm-reproducibility-report
```

## Versioning

### SCHEMA_VERSION

- **When to increment**: Storage structure (DataKey, struct layouts) changes
- **Example**: `pub const SCHEMA_VERSION: u32 = 7;` in `escrow/src/lib.rs`
- **Action**: Typically requires contract redeploy

### CONTRACT_INTERFACE_VERSION

- **When to increment**: User-facing API changes (new methods, changed signatures, different error codes)
- **Example**: `pub const CONTRACT_INTERFACE_VERSION: u32 = 1;` in `escrow/src/lib.rs`
- **Action**: SDKs must be updated to match

**Current values** (as of this implementation):
- `SCHEMA_VERSION`: 7
- `CONTRACT_INTERFACE_VERSION`: 1

## Build Environment

**Canonical specification**:

| Component | Value | Rationale |
|-----------|-------|-----------|
| **Rust toolchain** | dtolnay/rust-toolchain@stable | Latest stable, deterministic |
| **Target** | wasm32-unknown-unknown | Standard WASM, no host dependencies |
| **Flags** | --locked --release | Frozen deps, optimized |
| **Cache** | Fresh clear before each build | No incremental artifact reuse |
| **Git metadata** | REQUIRE_GIT_METADATA=1 | Hard-fail if commit unavailable |

**Nondeterminism sources** (handled by this system):

| Source | How It's Handled |
|--------|-----------------|
| Filesystem paths embedded in debug info | Normalized before hash comparison |
| Build timestamps | Expected to differ, timestamps normalized out |
| Cargo registry serving different versions despite Cargo.lock | Cargo.lock is canonical; registry caching is benign |
| Rustc compiler nondeterminism | Pinned Rust version; rare in practice |

## Acceptance Criteria

| Criterion | Evidence |
|-----------|----------|
| ✓ Two-build equality asserted green | Workflow compares SHA256, displays PASS/FAIL in job summary |
| ✓ Any variance produces an artifactized diagnosis | Diagnosis artifact created on SHA256 mismatch with binary comparison, metadata diff, first divergence offset |
| ✓ Build recipe documented and enforced | WASM_REPRODUCIBILITY.md, RELEASE_BUILD_RECIPE.md, and workflow enforcement |
| ✓ Build-metadata getter reports meaningful, stable values | get_build_metadata() returns versions, commit, timestamp; on-chain getter available without init |

## Troubleshooting

### Builds Fail

**Check**: Are you in a valid git repository?
```bash
git rev-parse HEAD
# Should output commit hash, not an error
```

**Fix**: Set `REQUIRE_GIT_METADATA=0` for local dev builds (but not in CI).

### SHA256 Mismatch

**Investigation checklist**:
1. Download `wasm-reproducibility-diagnosis` artifact
2. Check binary size — if identical, nondeterminism is in metadata/debug info
3. Check first divergence offset — if late (> 500KB), suspect core code (rare)
4. Compare build metadata — versions and commit should match; timestamps differ (OK)

**Common fixes**:
- Regenerate `Cargo.lock`: `cargo update --locked`
- Verify no git dependencies: `grep -i 'git\|path' Cargo.toml`
- Recompile: `cargo clean && cargo build --locked --release`

### Path Normalization Fails

**Check**: Is the WASM file valid?
```bash
file target/wasm32-unknown-unknown/release/karis_ky_escrow.wasm
# Should show: WebAssembly (wasm) binary module
```

**Fix**: Recompile if corrupted, or file an issue if the error persists.

## Documentation Map

| Document | Audience | Focus |
|----------|----------|-------|
| **REPRODUCIBILITY_README.md** (this file) | All | High-level overview |
| **WASM_REPRODUCIBILITY.md** | Engineers, reviewers | Technical deep-dive |
| **RELEASE_BUILD_RECIPE.md** | Release engineers, operators | Operational procedures |
| **REPRODUCIBILITY_IMPLEMENTATION.md** | Developers, maintainers | Implementation details |
| **REPRODUCIBILITY_VALIDATION.md** | QA, release lead | Validation checklist |

## Architecture Diagram

```
Commit → Tag (v1.2.3)
         ↓
    GitHub Actions
    ├─ fmt-build-test
    │  ├─ Format ✓
    │  ├─ Lint ✓
    │  ├─ Test ✓
    │  ├─ Build WASM ✓
    │  └─ Validate metadata ✓
    │
    └─ verify-wasm-reproducibility
       ├─ Build 1 (original workspace)
       │  ├─ Clear cache
       │  ├─ Compile --locked --release
       │  ├─ Normalize paths
       │  └─ Compute SHA256
       │
       ├─ Build 2 (isolated checkout in /tmp)
       │  ├─ Clone to /tmp/karis-ky-build2
       │  ├─ Clear cache
       │  ├─ Compile --locked --release
       │  ├─ Normalize paths
       │  └─ Compute SHA256
       │
       ├─ Compare hashes
       │  ├─ PASS → ✓ Green
       │  └─ FAIL → ✗ Red + diagnosis
       │
       └─ Upload artifacts
          ├─ wasm-build-1
          ├─ wasm-build-2
          ├─ wasm-reproducibility-report
          └─ wasm-reproducibility-diagnosis (if failed)
```

## Running Nightly Verification

The workflow automatically runs at **02:00 UTC** every day to catch regressions on main.

**Check nightly results**:
1. Go to GitHub Actions
2. Filter: `verify-wasm-reproducibility` workflow, branch `main`
3. Look for the nightly run (triggered by schedule, not a push)
4. Verify it passed (green status)

**Expected**: Nearly 100% pass rate on stable trunk. If a nightly fails, investigate immediately.

## References

- **Code**: `escrow/src/lib.rs`, `escrow/build.rs`, `scripts/*.py`
- **Workflow**: `.github/workflows/verify-wasm-reproducibility.yml`
- **Docs**: All `docs/REPRODUCIBILITY_*.md` files
- **External**: [Soroban WASM](https://developers.stellar.org/docs/learn/storing-data/files), [Reproducible Builds](https://reproducible-builds.org/)

## Support

**Questions or issues?**
1. Check the relevant documentation (linked above)
2. Run the validation checklist (`docs/REPRODUCIBILITY_VALIDATION.md`)
3. File an issue with the `reproducibility` label

---

**Last updated**: 2024-12-18  
**Implementation status**: ✓ Complete  
**Acceptance criteria**: ✓ All met
