# Upgrade Compatibility Report - Quick Reference

## For Operators

### Check Compatibility Before Canary Deployment
```bash
# Step 1: Build new WASM and get hash
cargo build --target wasm32-unknown-unknown --release
NEW_HASH=$(sha256sum target/wasm32-unknown-unknown/release/karis_ky_escrow.wasm | cut -d' ' -f1)

# Step 2: Run compatibility check on existing instance
soroban contract invoke \
  --id CAAAA...EXISTING_CANARY \
  --rpc-url https://soroban-testnet.stellar.org \
  --network testnet \
  -- check_upgrade_compatibility --new_wasm_hash "$NEW_HASH"

# Step 3: Canary smoke test (validates report fields)
bash scripts/canary-smoke-test.sh CAAAA...CANARY_CONTRACT escrow-id "$NEW_HASH"
```

### Report Fields to Check
- **compatible**: `true` (safe to proceed) | `false` (blocked)
- **reason**: Explanation (e.g., "Schema version unchanged (additive upgrade safe)")
- **current_schema**: Current version (e.g., `8`)
- **current_interface**: Interface version (e.g., `1`)

### Fail-Closed Policy
If `check_upgrade_compatibility` or canary-smoke-test returns any of:
- Missing fields → ❌ **BLOCK DEPLOYMENT**
- Invalid field types → ❌ **BLOCK DEPLOYMENT**
- `compatible: false` → ❌ **BLOCK DEPLOYMENT**

---

## For SDK Users

### TypeScript/JavaScript

```typescript
import { EscrowClient, analyzeCompatibilityReport } from "@karis-ky/escrow-sdk";

// Initialize client
const client = new EscrowClient(contractId, rpcUrl);

// Get compatibility report
const report = await client.checkUpgradeCompatibility(newWasmHash);

// Analyze report
const result = analyzeCompatibilityReport(
  report,
  expectedSchemaVersion,  // optional
  expectedInterfaceVersion // optional
);

// Make go/no-go decision
if (!result.canProceed) {
  console.error("Upgrade blocked:", result.explanation);
  console.error("Errors:", result.findings);
  process.exit(1);
}

// Log findings
console.log("Upgrade can proceed:");
result.findings.forEach(f => console.log("  -", f));
```

### Quick Boolean Check
```typescript
import { shouldProceedWithUpgrade } from "@karis-ky/escrow-sdk";

const report = await client.checkUpgradeCompatibility(newWasmHash);
if (!shouldProceedWithUpgrade(report)) {
  process.exit(1);
}
```

### Parse and Validate Fields
```typescript
import { validateCompatibilityReportFields } from "@karis-ky/escrow-sdk";

const validation = validateCompatibilityReportFields(report);
if (!validation.valid) {
  console.error("Invalid report fields:", validation.errors);
}
```

### Format for CI/CD Logs
```typescript
import { formatCompatibilityCheckResult } from "@karis-ky/escrow-sdk";

const result = analyzeCompatibilityReport(report);
console.log(formatCompatibilityCheckResult(result));
// Output:
// ✓ PASS: OK: Upgrade can proceed (schema v8, interface v1)
//   Report:
//     compatible: true
//     schema_version: 8
//     interface_version: 1
//     reason: Schema version unchanged (additive upgrade safe)
//   Findings:
//     ✓ Schema version matches expectation: v8
//     ✓ Interface version matches expectation: v1
//     ✓ Compatibility check passed. Contract reports it is safe to proceed.
```

---

## For Contract Developers

### New Contract Upgrade

If you modify the contract and need to bump schema version:

1. **Update constant in `escrow/src/lib.rs`**
   ```rust
   pub const SCHEMA_VERSION: u32 = 9;  // was 8
   ```

2. **Implement migration in `migrate` entrypoint** (if data structure changed)
   ```rust
   pub(crate) fn migrate_impl(env: Env, from_version: u32) -> u32 {
       match from_version {
           8 => {
               // Migrate from v8 to v9
               // Update storage, etc.
           }
           _ => fail(&env, EscrowError::NoMigrationPath),
       }
   }
   ```

3. **Update documentation** in `MULTI_INSTANCE_UPGRADE_GUIDE.md`
   - Add row to version transition matrix
   - Document breaking vs. additive changes
   - Provide migration instructions if needed

4. **Run upgrade compatibility tests**
   ```bash
   cargo test upgrade_compat --lib
   cargo test test_upgrade_compatibility_report_field_set_is_frozen --lib
   ```

### If Modifying UpgradeCompatibilityReport

**⚠️ WARNING**: The report structure is frozen!

**Allowed**: Add new fields (backward compatible)
```rust
pub struct UpgradeCompatibilityReport {
    pub compatible: bool,
    pub reason: String,
    pub current_schema: u32,
    pub current_interface: u32,
    // NEW: Add here (at end)
    pub migration_recommended: bool,  // ✓ OK
}
```

**Not Allowed**: Remove, rename, or change type of existing fields
```rust
// ❌ BREAKING - will cause golden test to fail and canary to block
pub struct UpgradeCompatibilityReport {
    pub compatible: bool,  // ✓ keep as is
    pub reason: String,    // ✓ keep as is
    pub current_schema: u32, // ✓ keep as is
    // pub current_interface: u32,  // ❌ Removed - BREAKS CONTRACT
}
```

### Golden Test Failure

If `test_upgrade_compatibility_report_field_set_is_frozen` fails:

1. **Did you modify the report structure?** ✗ Don't do that (see section above)
2. **Is this intentional?** Then:
   - Create new event struct `UpgradeCompatibilityCheckedV2`
   - Update canary scripts
   - Bump SDK version
   - Document breaking change

---

## Field Definitions

| Field | Type | Purpose | Example |
|-------|------|---------|---------|
| `compatible` | bool | Upgrade safe? | `true` or `false` |
| `reason` | String | Why/why not | `"Schema v8→v9 additive (safe)"` |
| `current_schema` | u32 | Storage version | `8` |
| `current_interface` | u32 | SDK interface | `1` |

---

## Real-World Scenarios

### Scenario 1: Additive Upgrade (v8 → v9)
```
Input: check_upgrade_compatibility(new_wasm_hash)
Output: {
  compatible: true,
  reason: "Schema version unchanged (additive upgrade safe)",
  current_schema: 8,
  current_interface: 1
}
Decision: ✅ PROCEED (all fields valid, compatible=true)
```

### Scenario 2: Schema Mismatch (potential breaking change)
```
Input: check_upgrade_compatibility(new_wasm_hash)
Output: {
  compatible: true,  // But advisory from operator
  reason: "Schema v8→v9 requires review for breaking changes",
  current_schema: 8,
  current_interface: 1
}
Analysis: analyzeCompatibilityReport(report, 9, 1)
Decision: ⚠️ WARNING (schema mismatch detected - operator must review)
```

### Scenario 3: Invalid Report (fail-closed)
```
Input: check_upgrade_compatibility(new_wasm_hash)
Output: { compatible: true, reason: "...", current_schema: 8 }
        (missing current_interface field)

Canary Script Validation: ❌ FAIL
SDK Validation: ❌ FAIL
Decision: ❌ BLOCK DEPLOYMENT (fail-closed policy)
```

---

## Troubleshooting

### "Report field 'current_interface' must be number"
- **Cause**: Contract returned invalid type (should be u32)
- **Action**: Check contract version, re-run, contact dev team

### "Canary smoke test failed: check_upgrade_compatibility report"
- **Cause**: Report missing required fields
- **Action**: 
  1. Verify contract is at correct version
  2. Check RPC endpoint connectivity
  3. Run test again with verbose flag

### Golden Test Failed in CI
- **Cause**: Someone modified UpgradeCompatibilityReport structure
- **Action**: 
  1. If accidental: Revert change
  2. If intentional: Create new event struct, update tooling
  3. Contact team lead

### Operator Sees Different Versions
- **Cause**: Instances not upgraded to same version yet
- **Action**: This is expected during canary phase - check individual instances

---

## References

- **Specification**: `docs/MULTI_INSTANCE_UPGRADE_GUIDE.md` - "End-to-End Upgrade Flow"
- **Implementation**: `escrow/src/lib.rs` - `UpgradeCompatibilityReport` struct
- **SDK Parser**: `sdk-ts/src/compatibility.ts` - Validation functions
- **Canary Script**: `scripts/canary-smoke-test.sh` - Report field validation
- **Tests**: 
  - Rust: `escrow/src/tests/upgrade_compat.rs`
  - TypeScript: `sdk-ts/src/compatibility.test.ts`

---

## Support

For questions about upgrade compatibility:

1. **Quick check**: Review this quick reference
2. **Detailed**: See `UPGRADE_COMPATIBILITY_REPORT_IMPLEMENTATION.md`
3. **Full guide**: See `docs/MULTI_INSTANCE_UPGRADE_GUIDE.md`
4. **Code**: Check test examples in `escrow/src/tests/upgrade_compat.rs`
