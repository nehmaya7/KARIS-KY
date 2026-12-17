## Summary

What does this change do, and why? Reference the driving issue where applicable.

## Commit shape

The PR title and every commit subject must follow the conventional-commit grammar
enforced by the `Commit lint` job:

```
<type>(<area>)!: <subject>
```

- type: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`
- area (optional scope): `contract` (or the historic `escrow`), `sdk`, `backend`, `frontend`, `repl`, `ci`, `docs`
- append `!` when the commit changes contract-facing ABI, error codes, event layouts, or the SDK surface
- subject: imperative, lowercase start, no trailing period, 72 characters or fewer

CHANGELOG.md release sections are generated from these subjects at release time;
malformed subjects cannot be classified and fail the lint job.

## Contract surface checklist

- [ ] No new `EscrowError` variants or `#[contractevent]` structs.
- [ ] New typed error codes appended after the highest code in their range group, and
      mirrored in `sdk-ts/src/types.ts` (`EscrowErrorCode` + `ESCROW_ERROR_LABELS`) and
      `docs/generated/error-notes.json`.
- [ ] Ran `python3 scripts/generate_contract_surface.py` and committed the regenerated
      `docs/EVENT_SCHEMA.md`, `docs/escrow-error-messages.md`, and
      `docs/generated/contract-surface.json` (the `Contract surface docs` CI job verifies this).

## Verification

How the change was tested (commands run, coverage, manual REPL/backend checks).
