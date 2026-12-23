# Reproducibility Validation Checklist

Quick reference for operators and release engineers to verify that WASM reproducibility is working correctly.

## Pre-Release Checklist

Run these checks before tagging a release.

### Code Quality

- [ ] All tests pass: `cargo test`
- [ ] Lint clean: `cargo clippy -- -D warnings`
- [ ] Format correct: `cargo fmt -- --check`
- [ ] Code coverage ≥ 95%: `cargo llvm-cov --fail-under-lines 95`

### Version Constants

- [ ] `SCHEMA_VERSION` in `escrow/src/lib.rs` is updated if storage changed
- [ ] `CONTRACT_INTERFACE_VERSION` in `escrow/src/lib.rs` is updated if API changed
- [ ] Both constants are documented with changelog comments
- [ ] Version constants are integers (u32)

### Dependencies

- [ ] `Cargo.lock` is up-to-date and committed
- [ ] No git dependencies (use registry versions only)
- [ ] No path dependencies pointing outside the repo
- [ ] `cargo audit` passes (no security issues)

### Build Metadata

- [ ] Run CI metadata validation locally:
  ```bash
  cargo build --target wasm32-unknown-unknown --release -p karis_ky_escrow
  python3 scripts/validate_build_metadata.py
  ```
- [ ] Output shows all constants match (OK for SCHEMA_VERSION and INTERFACE_VERSION)
- [ ] No warnings about missing git metadata

## Release Tag Process

### 1. Create Tag

```bash
git tag -s v1.2.3 -m "Release v1.2.3: Add feature X"
git push origin v1.2.3
```

### 2. Wait for CI

GitHub Actions automatically triggers:
- `fmt-build-test` (standard checks)
- `verify-wasm-reproducibility` (new reproducibility verification)

Both workflows must pass before proceeding to deployment.

### 3. Check Reproducibility Results

**In GitHub Actions UI**:

1. Navigate to the `verify-wasm-reproducibility` job for your tag
2. Expand the "Compare build artifacts (SHA256 equality)" step
3. Verify output shows:
   ```
   ✓ PASS: Both builds produced identical SHA256 hashes
   ```

**If failed** (SHA256 mismatch):

1. Download the `wasm-reproducibility-diagnosis` artifact
2. Review `report.txt`:
   - **BINARY SIZE COMPARISON**: Are sizes identical? (They should be.)
   - **FIRST DIVERGENCE**: Where do files differ? (Early = header, late = data section.)
   - **BUILD METADATA**: Are commits and versions the same?
3. File an issue with the diagnosis attached if nondeterminism cannot be explained

### 4. Download Artifacts

**From GitHub Actions**:

1. Go to the `verify-wasm-reproducibility` job for your tag
2. Download `wasm-reproducibility-report`
3. Save the JSON for release notes or audit trail

**From GitHub Release** (after publishing):

1. Go to the release page (e.g., `https://github.com/liquifact/karis-ky/releases/tag/v1.2.3`)
2. The artifacts should be attached (manual step if implemented)

## Post-Release Validation

After deploying a new contract, verify the on-chain interface version matches expectations.

### On Testnet

```bash
# Call the contract directly
soroban contract invoke \
  --id <contract-id> \
  --source <keypair> \
  -- get_interface_version

# Should output: 1 (or your current interface version)
```

### On Mainnet

Same as testnet, but use mainnet credentials and network.

## Nightly Verification

The workflow also runs nightly (02:00 UTC) to catch regressions in trunk builds.

**Check nightly results**:

1. Go to GitHub Actions → `verify-wasm-reproducibility` workflow
2. Click the latest nightly run
3. Verify it passed (green status)
4. If failed, investigate and file an issue

**Expected frequency**:
- ✓ PASS: Every nightly (nearly 100% of the time)
- ✗ FAIL: If compile/environment changes, file an issue immediately

## Troubleshooting

### "Build 1" Fails to Compile

**Symptom**: First build step exits with compile error.

**Causes**:
- Code has syntax errors
- Dependencies are mismatched

**Fix**:
- Run `cargo build --target wasm32-unknown-unknown --release` locally
- Fix any errors
- Re-tag and re-push

### "Build 2" Fails to Clone

**Symptom**: "failed to spawn git: ...(REQUIRE_GIT_METADATA=1)" during Build 2.

**Causes**:
- Repository visibility issue
- SSH keys not configured for GitHub Actions

**Fix**:
- Verify repository is public (or Actions runner has access)
- Check workflow permissions: Actions must have read access to repo
- Contact ops if SSH key needs rotation

### SHA256 Mismatch

**Symptom**: "✗ FAIL: SHA256 mismatch detected" despite both builds compiling.

**Root causes** (in order of likelihood):
1. **Rust version drift** — compiler version changed between builds
2. **Dependency cache side-effects** — cargo registry served different version on second build
3. **Incremental artifacts** — build cache not fully cleared
4. **Path embedding** — file paths differ and normalization missed them

**Investigation**:
1. Download `wasm-reproducibility-diagnosis` artifact
2. Compare binary sizes in `BINARY SIZE COMPARISON` section
3. Check `FIRST DIVERGENCE` offset:
   - Offset < 10KB: likely compiler metadata (debug info, build paths)
   - Offset > 500KB: likely core code (compiler nondeterminism, rare)
4. Compare `BUILD METADATA` sections:
   - Commit, version, Rust version should be identical
   - Timestamps differ (expected and acceptable)

**Common fixes**:
- Regenerate `Cargo.lock`: `cargo update --locked`
- Verify no git submodules: `git config --file=.gitmodules --get-regexp`
- Regenerate LTO metadata: `cargo clean && cargo build --locked --release`
- File an issue with diagnosis attached

### Path Normalization Fails

**Symptom**: Workflow step "Normalize Build X artifact paths" fails.

**Causes**:
- WASM file is corrupted
- Artifact path is wrong

**Fix**:
- Verify artifact exists: `ls -lh target/wasm32-unknown-unknown/release/karis_ky_escrow.wasm`
- Verify WASM magic bytes: `hexdump -C target/wasm32-unknown-unknown/release/karis_ky_escrow.wasm | head -1`
  - Expected: `00 00 00 00 | 00 61 73 6d | 01 00 00 00 | ...` (magic = `0x00 0x61 0x73 0x6d`)
- Recompile and retry

## Sign-Off Template

**Before deploying a release to mainnet**:

- [ ] Release tag passes `fmt-build-test` ✓
- [ ] Release tag passes `verify-wasm-reproducibility` ✓ (SHA256 equality)
- [ ] `wasm-reproducibility-report` reviewed and archived
- [ ] On-chain interface version matches source constant (manual verification)
- [ ] No unresolved issues in diagnosis artifacts
- [ ] Security review completed (if applicable)
- [ ] Approval from release lead

**Example sign-off**:
```
✓ v1.2.3 cleared for mainnet deployment
  - Both builds: 90a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9
  - Interface: 1 (stable API)
  - Schema: 7 (no migration required)
  - Reviewed by: Alice, Bob
  - Date: 2024-12-18
```

## References

- **Reproducibility details**: `docs/WASM_REPRODUCIBILITY.md`
- **Release recipe**: `docs/RELEASE_BUILD_RECIPE.md`
- **Implementation notes**: `docs/REPRODUCIBILITY_IMPLEMENTATION.md`
- **Workflow**: `.github/workflows/verify-wasm-reproducibility.yml`
- **Path normalization**: `scripts/normalize_wasm_paths.py`
- **Build validation**: `scripts/validate_build_metadata.py`
