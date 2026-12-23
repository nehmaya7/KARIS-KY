# Escrow mutation-testing baseline

`cargo-mutants` runs nightly against only the five production modules listed
below. `test_` functions and generated code are excluded. The initial scores
are intentionally marked pending: the current Windows environment has no
MSVC linker, so it cannot produce a valid baseline. Do not treat line coverage
as a substitute for these scores. Replace the pending cells after a successful
full run and record each missed mutant with its owner's disposition.

The workflow reports score deltas against this table but never gates merges.
Score is `caught / (caught + missed + timeout + succeeded)`; unviable mutants
are excluded, and timeouts conservatively count as not caught. The workflow
artifact retains `outcomes.json`, mutation diffs, logs, and per-module missed
mutant lists for triage.

| Module | Baseline score | Caught | Missed | Timeouts | Unviable | Survivor owner disposition |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `funding.rs` | Pending first run | — | — | — | — | Escrow maintainers: pending first run |
| `settlement.rs` | Pending first run | — | — | — | — | Escrow maintainers: pending first run |
| `validation.rs` | Pending first run | — | — | — | — | Escrow maintainers: pending first run |
| `admin.rs` | Pending first run | — | — | — | — | Escrow maintainers: pending first run |
| `sharding.rs` | Pending first run | — | — | — | — | Escrow maintainers: pending first run |

## Initial assertion-strengthening disposition

- **Bounds:** Existing batch-size tests cover the exact maximum and one over;
  validation helper assertions now require the exact result at empty,
  at-capacity, and over-capacity inputs.
- **Error selection:** Validation helper and public initialization tests assert
  the specific `EscrowError`, rather than merely asserting that an error
  occurred.
- **Comparison flips and any remaining survivors:** Pending the first complete
  mutation run; inspect its `missed.txt` and diff artifacts, then either add a
  behavior-level assertion or record an owner-approved disposition above.

## Running locally

From `escrow/`, install `cargo-mutants` 27.1.0 and run one module at a time:

```bash
cargo install --locked --version 27.1.0 cargo-mutants
cargo mutants --package karis_ky_escrow --file src/funding.rs --exclude-re test_ --timeout 120 --jobs 2
```

Use the corresponding source filename for the other four modules. A nightly
run and its detailed reports are available from the `Nightly mutation testing`
workflow artifacts.
