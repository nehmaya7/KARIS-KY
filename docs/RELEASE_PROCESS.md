# Release process

Releases are auditable by construction: commit subjects follow a conventional
grammar, CHANGELOG.md sections are generated from history, and contract-facing
additions (typed error codes, event types) are derived mechanically rather than
remembered by hand.

## Commit grammar

Every authored commit subject and every PR title must match:

```
<type>(<area>)!: <subject>
```

- type: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`,
  `ci`, `chore`, `revert`
- area (optional scope): `contract` (historic alias `escrow`), `sdk`,
  `backend`, `frontend`, `repl`, `ci`, `docs`
- `!` marks contract-facing breakage (ABI, error codes, event layouts, SDK surface)
- subject: imperative, lowercase start, no trailing period, at most 72 characters

The `Commit lint` workflow (`.github/workflows/commit-lint.yml`) lints the PR
title plus every non-merge commit in the PR range with
`scripts/check_commit_messages.py` and fails on the first offense with
remediation guidance (amend or `rebase -i` to reword).

## Changelog generation

`CHANGELOG.md` keeps a hand-maintained intro above the
`changelog:generated` markers. Everything between the markers is regenerated at
release time:

1. `git-cliff` (version pinned in `.github/workflows/release.yml`; config in
   `cliff.toml`) renders the release section from conventional commits, grouped
   into Contract / SDK / Backend / Frontend / REPL / CI / Docs / Other changes.
2. `scripts/update_changelog.py` splices that body plus the surface appendix
   into the generated region, leaving the intro untouched.

Regeneration is deterministic: the same history plus the same committed
`cliff.toml` produce identical bytes. Legacy commits predating the grammar carry
no classifiable header, so they are not enumerated in bullets; they remain
available in git history and in the surface snapshot.

## Contract-surface appendix

`scripts/release_appendix.py` compares `escrow/src/lib.rs` between the previous
release tag and the release being cut, using `scripts/contract_surface.py`, the
same extractor behind `docs/escrow-error-messages.md` and `docs/EVENT_SCHEMA.md`.
The appendix lists new typed error codes (code, variant, description) and new
`#[contractevent]` types (Rust event, `name` symbol, entrypoints). Removal of a
code or event fails the release, enforcing the append-only policy. Duplicate
error codes are reported as warnings in CI and during releases.

## Continuous checks

- `Contract surface docs` job in `.github/workflows/ci.yml` runs
  `scripts/generate_contract_surface.py --check`, failing when the generated doc
  regions, `docs/generated/contract-surface.json`, or the mirrored SDK error map
  (`sdk-ts/src/types.ts`) drift from the contract source.

## Adding an error code or event

1. Append the variant with a fresh code after the highest code in its range
   group (never reuse or renumber).
2. Mirror the code in `sdk-ts/src/types.ts` (`EscrowErrorCode` and
   `ESCROW_ERROR_LABELS`).
3. Add curated notes (entrypoints, trigger, recommended client action) to
   `docs/generated/error-notes.json`.
4. Run `python3 scripts/generate_contract_surface.py` and commit the regenerated
   docs; the appendix for the next release will pick the addition up
   automatically.

## Cutting a release

1. Ensure `main` is green, including the surface-docs check.
2. Tag: `git tag v0.2.0 && git push origin v0.2.0`. The `Release` workflow
   regenerates the changelog and docs, commits them to the default branch,
   and publishes a GitHub Release with the notes and appendix attached.
3. The release can be re-run for an existing tag via `workflow_dispatch`.
