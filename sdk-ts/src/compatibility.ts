/**
 * Upgrade Compatibility Report Parser
 *
 * Provides typed, machine-consumable parsing of UpgradeCompatibilityReport
 * emitted by check_upgrade_compatibility and published as event logs.
 *
 * Used by canary smoke tests and off-chain tooling to make go/no-go decisions
 * on staged contract rollouts.
 *
 * Report version: 1
 * See: docs/CANARY_DEPLOYMENT_STRATEGY.md
 */

import { UpgradeCompatibilityReport } from "./types";

/**
 * Decision result from a compatibility check.
 *
 * Canary scripts use this to determine whether to proceed with an upgrade.
 */
export interface CompatibilityCheckResult {
  /** Whether the upgrade can proceed (safe to continue). */
  canProceed: boolean;
  /** The parsed report from the contract. */
  report: UpgradeCompatibilityReport;
  /** Human-readable explanation of the decision. */
  explanation: string;
  /** Detailed findings (may include warnings even if canProceed is true). */
  findings: string[];
}

/**
 * Validates that an UpgradeCompatibilityReport has all required fields.
 *
 * **Frozen fields** (contractually stable):
 * - `compatible` (boolean)
 * - `reason` (string)
 * - `current_schema` (number)
 * - `current_interface` (number)
 *
 * @param report - The report to validate
 * @returns Validation result with any missing or invalid fields
 *
 * @throws Error if report is null or undefined
 */
export function validateCompatibilityReportFields(
  report: UpgradeCompatibilityReport
): {
  valid: boolean;
  errors: string[];
} {
  const errors: string[] = [];

  if (!report) {
    errors.push("Report is null or undefined");
    return { valid: false, errors };
  }

  // Field 1: compatible (boolean)
  if (typeof report.compatible !== "boolean") {
    errors.push(
      `Field 'compatible' must be boolean, got: ${typeof report.compatible}`
    );
  }

  // Field 2: reason (string)
  if (typeof report.reason !== "string") {
    errors.push(`Field 'reason' must be string, got: ${typeof report.reason}`);
  } else if (report.reason.length === 0) {
    errors.push("Field 'reason' must not be empty");
  }

  // Field 3: current_schema (number)
  if (typeof report.current_schema !== "number") {
    errors.push(
      `Field 'current_schema' must be number, got: ${typeof report.current_schema}`
    );
  } else if (!Number.isInteger(report.current_schema) || report.current_schema < 0) {
    errors.push(
      `Field 'current_schema' must be non-negative integer, got: ${report.current_schema}`
    );
  }

  // Field 4: current_interface (number)
  // This is the new critical field for compatibility checking.
  if (typeof report.current_interface !== "number") {
    errors.push(
      `Field 'current_interface' must be number, got: ${typeof report.current_interface}`
    );
  } else if (!Number.isInteger(report.current_interface) || report.current_interface < 0) {
    errors.push(
      `Field 'current_interface' must be non-negative integer, got: ${report.current_interface}`
    );
  }

  return {
    valid: errors.length === 0,
    errors,
  };
}

/**
 * Parse and analyze a compatibility report from the contract.
 *
 * Makes a go/no-go decision based on the report fields. Fails closed if
 * any critical field is missing or if compatibility is not confirmed.
 *
 * @param report - The UpgradeCompatibilityReport from check_upgrade_compatibility
 * @param expectedSchemaVersion - Expected schema version (optional, for advisory check)
 * @param expectedInterfaceVersion - Expected interface version (optional, for advisory check)
 * @returns Decision result with detailed explanation
 */
export function analyzeCompatibilityReport(
  report: UpgradeCompatibilityReport,
  expectedSchemaVersion?: number,
  expectedInterfaceVersion?: number
): CompatibilityCheckResult {
  const findings: string[] = [];

  // Step 1: Validate all required fields are present
  const validation = validateCompatibilityReportFields(report);
  if (!validation.valid) {
    return {
      canProceed: false,
      report,
      explanation: "FAIL: Compatibility report has invalid or missing fields (fail-closed policy)",
      findings: [
        "Invalid report fields detected:",
        ...validation.errors,
        "",
        "This indicates a contract/SDK version mismatch or data corruption.",
        "Recommendation: Verify contract is at expected version and retry.",
      ],
    };
  }

  // Step 2: Check compatibility flag
  if (!report.compatible) {
    findings.push(`⚠️  Contract compatibility flag is false`);
    findings.push(`   Reason: ${report.reason}`);
    return {
      canProceed: false,
      report,
      explanation: `FAIL: Contract reports incompatibility. Reason: ${report.reason}`,
      findings,
    };
  }

  // Step 3: Validate schema version (advisory, not blocking)
  if (expectedSchemaVersion !== undefined) {
    if (report.current_schema !== expectedSchemaVersion) {
      findings.push(
        `⚠️  Schema version mismatch: expected v${expectedSchemaVersion}, got v${report.current_schema}`
      );
      findings.push(
        `   This may be expected if instances are at different versions. Verify this is intentional.`
      );
    } else {
      findings.push(`✓ Schema version matches expectation: v${report.current_schema}`);
    }
  }

  // Step 4: Validate interface version (advisory, not blocking)
  if (expectedInterfaceVersion !== undefined) {
    if (report.current_interface !== expectedInterfaceVersion) {
      findings.push(
        `⚠️  Interface version mismatch: expected v${expectedInterfaceVersion}, got v${report.current_interface}`
      );
      findings.push(
        `   SDK may need update if interface has changed. See contract changelog.`
      );
    } else {
      findings.push(`✓ Interface version matches expectation: v${report.current_interface}`);
    }
  }

  findings.push(`✓ Compatibility check passed. Contract reports it is safe to proceed.`);

  return {
    canProceed: true,
    report,
    explanation: `OK: Upgrade can proceed (schema v${report.current_schema}, interface v${report.current_interface})`,
    findings,
  };
}

/**
 * Format a compatibility check result as human-readable output for CI/CD logs.
 *
 * @param result - The result from analyzeCompatibilityReport
 * @param indent - Indentation string (default: "  ")
 * @returns Formatted output for logging
 */
export function formatCompatibilityCheckResult(
  result: CompatibilityCheckResult,
  indent: string = "  "
): string {
  const lines: string[] = [];

  // Status line
  const status = result.canProceed ? "✓ PASS" : "✗ FAIL";
  lines.push(`${status}: ${result.explanation}`);

  // Report details
  lines.push(`${indent}Report:`);
  lines.push(`${indent}  compatible: ${result.report.compatible}`);
  lines.push(`${indent}  schema_version: ${result.report.current_schema}`);
  lines.push(`${indent}  interface_version: ${result.report.current_interface}`);
  lines.push(`${indent}  reason: ${result.report.reason}`);

  // Findings
  if (result.findings.length > 0) {
    lines.push(`${indent}Findings:`);
    for (const finding of result.findings) {
      lines.push(`${indent}  ${finding}`);
    }
  }

  return lines.join("\n");
}

/**
 * Quick go/no-go check for canary smoke tests.
 *
 * Returns true if and only if:
 * 1. Report has all required fields
 * 2. `compatible` flag is true
 *
 * Logs findings to console if any warnings are detected.
 *
 * @param report - The compatibility report from the contract
 * @returns Whether the upgrade can safely proceed
 */
export function shouldProceedWithUpgrade(report: UpgradeCompatibilityReport): boolean {
  const result = analyzeCompatibilityReport(report);

  if (!result.canProceed) {
    console.error("Upgrade blocked:");
    console.error(formatCompatibilityCheckResult(result));
    return false;
  }

  if (result.findings.length > 0) {
    console.log("Upgrade check:");
    console.log(formatCompatibilityCheckResult(result));
  }

  return true;
}
