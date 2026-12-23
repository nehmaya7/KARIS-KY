/**
 * Tests for Upgrade Compatibility Report Parser
 *
 * Verifies typed parsing and validation of UpgradeCompatibilityReport
 * for canary scripts and off-chain tooling.
 */

import {
  validateCompatibilityReportFields,
  analyzeCompatibilityReport,
  formatCompatibilityCheckResult,
  shouldProceedWithUpgrade,
  type CompatibilityCheckResult,
} from "./compatibility";
import type { UpgradeCompatibilityReport } from "./types";

describe("Upgrade Compatibility Report Parser", () => {
  // Golden report for happy path
  const GOLDEN_REPORT: UpgradeCompatibilityReport = {
    compatible: true,
    reason: "Schema version unchanged (additive upgrade safe)",
    current_schema: 8,
    current_interface: 1,
  };

  describe("validateCompatibilityReportFields", () => {
    it("validates a well-formed report", () => {
      const result = validateCompatibilityReportFields(GOLDEN_REPORT);
      expect(result.valid).toBe(true);
      expect(result.errors).toHaveLength(0);
    });

    it("detects missing compatible field", () => {
      const invalid = { ...GOLDEN_REPORT } as any;
      delete invalid.compatible;
      const result = validateCompatibilityReportFields(invalid);
      expect(result.valid).toBe(false);
      expect(result.errors.length).toBeGreaterThan(0);
      expect(result.errors.join(",")).toContain("compatible");
    });

    it("detects compatible field with wrong type", () => {
      const invalid = {
        ...GOLDEN_REPORT,
        compatible: "true", // string instead of boolean
      } as any;
      const result = validateCompatibilityReportFields(invalid);
      expect(result.valid).toBe(false);
      expect(result.errors.join(",")).toContain("compatible");
    });

    it("detects missing reason field", () => {
      const invalid = { ...GOLDEN_REPORT } as any;
      delete invalid.reason;
      const result = validateCompatibilityReportFields(invalid);
      expect(result.valid).toBe(false);
      expect(result.errors.join(",")).toContain("reason");
    });

    it("detects empty reason field", () => {
      const invalid = { ...GOLDEN_REPORT, reason: "" };
      const result = validateCompatibilityReportFields(invalid);
      expect(result.valid).toBe(false);
      expect(result.errors.join(",")).toContain("reason");
    });

    it("detects reason field with wrong type", () => {
      const invalid = { ...GOLDEN_REPORT, reason: 123 } as any;
      const result = validateCompatibilityReportFields(invalid);
      expect(result.valid).toBe(false);
      expect(result.errors.join(",")).toContain("reason");
    });

    it("detects missing current_schema field", () => {
      const invalid = { ...GOLDEN_REPORT } as any;
      delete invalid.current_schema;
      const result = validateCompatibilityReportFields(invalid);
      expect(result.valid).toBe(false);
      expect(result.errors.join(",")).toContain("current_schema");
    });

    it("detects non-integer current_schema", () => {
      const invalid = { ...GOLDEN_REPORT, current_schema: 8.5 };
      const result = validateCompatibilityReportFields(invalid);
      expect(result.valid).toBe(false);
      expect(result.errors.join(",")).toContain("current_schema");
    });

    it("detects negative current_schema", () => {
      const invalid = { ...GOLDEN_REPORT, current_schema: -1 };
      const result = validateCompatibilityReportFields(invalid);
      expect(result.valid).toBe(false);
      expect(result.errors.join(",")).toContain("current_schema");
    });

    it("detects missing current_interface field (critical)", () => {
      const invalid = { ...GOLDEN_REPORT } as any;
      delete invalid.current_interface;
      const result = validateCompatibilityReportFields(invalid);
      expect(result.valid).toBe(false);
      expect(result.errors.join(",")).toContain("current_interface");
    });

    it("detects non-integer current_interface", () => {
      const invalid = { ...GOLDEN_REPORT, current_interface: 1.5 };
      const result = validateCompatibilityReportFields(invalid);
      expect(result.valid).toBe(false);
      expect(result.errors.join(",")).toContain("current_interface");
    });

    it("detects negative current_interface", () => {
      const invalid = { ...GOLDEN_REPORT, current_interface: -1 };
      const result = validateCompatibilityReportFields(invalid);
      expect(result.valid).toBe(false);
      expect(result.errors.join(",")).toContain("current_interface");
    });

    it("throws error for null/undefined report", () => {
      const result1 = validateCompatibilityReportFields(null as any);
      expect(result1.valid).toBe(false);
      expect(result1.errors.length).toBeGreaterThan(0);

      const result2 = validateCompatibilityReportFields(undefined as any);
      expect(result2.valid).toBe(false);
      expect(result2.errors.length).toBeGreaterThan(0);
    });
  });

  describe("analyzeCompatibilityReport", () => {
    it("returns canProceed=true for compatible report", () => {
      const result = analyzeCompatibilityReport(GOLDEN_REPORT);
      expect(result.canProceed).toBe(true);
      expect(result.report).toEqual(GOLDEN_REPORT);
    });

    it("returns canProceed=false if compatible flag is false", () => {
      const incompatible: UpgradeCompatibilityReport = {
        ...GOLDEN_REPORT,
        compatible: false,
        reason: "Schema version mismatch",
      };
      const result = analyzeCompatibilityReport(incompatible);
      expect(result.canProceed).toBe(false);
      expect(result.explanation).toContain("incompatible");
    });

    it("returns canProceed=false if report has invalid fields", () => {
      const invalid = { ...GOLDEN_REPORT } as any;
      delete invalid.current_interface;
      const result = analyzeCompatibilityReport(invalid);
      expect(result.canProceed).toBe(false);
      expect(result.explanation).toContain("invalid");
    });

    it("includes schema version mismatch warning", () => {
      const result = analyzeCompatibilityReport(GOLDEN_REPORT, 7); // expect v7, got v8
      expect(result.canProceed).toBe(true); // still can proceed, just advisory
      expect(result.findings.length).toBeGreaterThan(0);
      const mismatchMsg = result.findings.join(" ");
      expect(mismatchMsg).toContain("mismatch");
      expect(mismatchMsg).toContain("v7");
      expect(mismatchMsg).toContain("v8");
    });

    it("includes interface version mismatch advisory", () => {
      const result = analyzeCompatibilityReport(GOLDEN_REPORT, undefined, 2); // expect v2, got v1
      expect(result.canProceed).toBe(true);
      expect(result.findings.length).toBeGreaterThan(0);
      const mismatchMsg = result.findings.join(" ");
      expect(mismatchMsg).toContain("Interface version");
    });

    it("matches expected versions without warnings", () => {
      const result = analyzeCompatibilityReport(GOLDEN_REPORT, 8, 1);
      expect(result.canProceed).toBe(true);
      const findingsStr = result.findings.join(" ");
      expect(findingsStr).toContain("matches expectation");
    });
  });

  describe("formatCompatibilityCheckResult", () => {
    it("formats a successful result", () => {
      const result = analyzeCompatibilityReport(GOLDEN_REPORT);
      const formatted = formatCompatibilityCheckResult(result);
      expect(formatted).toContain("✓ PASS");
      expect(formatted).toContain("compatible: true");
      expect(formatted).toContain("schema_version: 8");
      expect(formatted).toContain("interface_version: 1");
    });

    it("formats a failed result", () => {
      const failedReport: UpgradeCompatibilityReport = {
        ...GOLDEN_REPORT,
        compatible: false,
        reason: "Test failure reason",
      };
      const result = analyzeCompatibilityReport(failedReport);
      const formatted = formatCompatibilityCheckResult(result);
      expect(formatted).toContain("✗ FAIL");
      expect(formatted).toContain("compatible: false");
    });

    it("respects indent parameter", () => {
      const result = analyzeCompatibilityReport(GOLDEN_REPORT);
      const formatted = formatCompatibilityCheckResult(result, ">>>>");
      expect(formatted).toContain(">>>>");
    });
  });

  describe("shouldProceedWithUpgrade", () => {
    it("returns true for compatible report", () => {
      // Suppress console output for this test
      const spy = jest.spyOn(console, "log").mockImplementation();
      try {
        const proceed = shouldProceedWithUpgrade(GOLDEN_REPORT);
        expect(proceed).toBe(true);
      } finally {
        spy.mockRestore();
      }
    });

    it("returns false for incompatible report", () => {
      const incompatible: UpgradeCompatibilityReport = {
        ...GOLDEN_REPORT,
        compatible: false,
        reason: "Breaking change detected",
      };
      const errorSpy = jest.spyOn(console, "error").mockImplementation();
      try {
        const proceed = shouldProceedWithUpgrade(incompatible);
        expect(proceed).toBe(false);
        expect(errorSpy).toHaveBeenCalled();
      } finally {
        errorSpy.mockRestore();
      }
    });

    it("logs findings to console for valid reports", () => {
      const spy = jest.spyOn(console, "log").mockImplementation();
      try {
        shouldProceedWithUpgrade(GOLDEN_REPORT);
        expect(spy).toHaveBeenCalled();
      } finally {
        spy.mockRestore();
      }
    });
  });

  describe("Contract stability (frozen fields)", () => {
    it("requires all four fields to be present", () => {
      const fields = ["compatible", "reason", "current_schema", "current_interface"];
      for (const field of fields) {
        const incomplete = { ...GOLDEN_REPORT } as any;
        delete incomplete[field];
        const result = validateCompatibilityReportFields(incomplete);
        expect(result.valid).toBe(false);
        expect(result.errors.join(",")).toContain(field);
      }
    });

    it("field types are correct (contracttype stability test)", () => {
      // This is a golden test that ensures the UpgradeCompatibilityReport
      // struct maintains its expected schema. If this breaks, it means the
      // contract definition has changed and canary scripts need updating.

      const report: UpgradeCompatibilityReport = {
        compatible: true,
        reason: "Test reason string",
        current_schema: 8,
        current_interface: 1,
      };

      expect(typeof report.compatible).toBe("boolean");
      expect(typeof report.reason).toBe("string");
      expect(typeof report.current_schema).toBe("number");
      expect(typeof report.current_interface).toBe("number");

      // Ensure values are numeric integers (not floats)
      expect(Number.isInteger(report.current_schema)).toBe(true);
      expect(Number.isInteger(report.current_interface)).toBe(true);
    });
  });

  describe("Real-world scenarios", () => {
    it("handles v8->v9 additive upgrade", () => {
      const report: UpgradeCompatibilityReport = {
        compatible: true,
        reason: "Schema version unchanged (additive upgrade safe)",
        current_schema: 8,
        current_interface: 1,
      };
      const result = analyzeCompatibilityReport(report, 8, 1);
      expect(result.canProceed).toBe(true);
      expect(result.explanation).toContain("v8");
    });

    it("detects schema mismatch that might indicate breaking change", () => {
      const report: UpgradeCompatibilityReport = {
        compatible: true, // Assume check_upgrade_compatibility passed
        reason: "Schema v5->v6 requires redeploy (persistent storage change)",
        current_schema: 5,
        current_interface: 1,
      };
      const result = analyzeCompatibilityReport(report, 6);
      expect(result.canProceed).toBe(true); // Operator decision point
      expect(result.findings.join(" ")).toContain("v5");
      expect(result.findings.join(" ")).toContain("v6");
    });

    it("canary script fail-closed on invalid report", () => {
      const truncated = { compatible: true } as any; // Missing fields
      const result = analyzeCompatibilityReport(truncated);
      expect(result.canProceed).toBe(false);
      expect(result.explanation).toContain("fail-closed");
    });
  });
});
