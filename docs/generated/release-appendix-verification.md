# Release appendix verification (branch-only artifact)

Branch: `verify/release-appendix-surface`. Planted additions on top of `main`:
a new typed error code (`PaginationCursorInvalid = 168`) and a new event struct
(`ReleaseAuditProbeEmitted`). Nothing here merges to `main`; the branch exists to
demonstrate once that the appendix and drift gates behave as specified.

## Appendix output (scripts/release_appendix.py --previous-ref main)

```markdown
### Contract surface changes

Derived from `escrow/src/lib.rs` at this release versus `main (pre-release)`.
Extraction source: `scripts/contract_surface.py` (same generator backing `docs/escrow-error-messages.md` and `docs/EVENT_SCHEMA.md`).

#### New typed error codes

| Code | Variant | Description |
| ---: | --- | --- |
| 168 | `PaginationCursorInvalid` | Branch-only verification probe: `LiquifactEscrow::list_investors` cursor key missing. |

#### New event types

| Rust event | `name` symbol | Entrypoint(s) |
| --- | --- | --- |
| `ReleaseAuditProbeEmitted` | `—` | — |
```

## Surface-docs gate before remediation (expected failure)

```
warning: error code 162 is assigned to multiple variants: NewSmeSameAsCurrent, YieldSlippageDetected (append-only policy requires unique codes; renumber the newest variant)
warning: error code 163 is assigned to multiple variants: NoPendingAdmin, YieldSlippageThresholdOutOfRange (append-only policy requires unique codes; renumber the newest variant)
error: docs/escrow-error-messages.md is stale; run scripts/generate_contract_surface.py and commit the result
error: docs/EVENT_SCHEMA.md is stale; run scripts/generate_contract_surface.py and commit the result
error: docs/generated/contract-surface.json is stale; run scripts/generate_contract_surface.py and commit the result
error: sdk-ts/src/types.ts error enum is missing contract code 168 (append the variant to the enum in sdk-ts/src/types.ts)
error: sdk-ts/src/types.ts ESCROW_ERROR_LABELS is missing code 168 (append a label so SDK consumers can render the typed error)

exit status: 1
```

## Remediation on this branch

Mirrored code 168 in `sdk-ts/src/types.ts`, added curated notes to
`docs/generated/error-notes.json`, and regenerated the surface docs; the gate then
passes (see CI `Contract surface docs` job on this branch head).
