# Changelog

<!-- Intro section (hand-maintained). Edit above the generated markers only. -->

karis-ky is a Stellar Soroban invoice-escrow platform: the `escrow` crate holds the
on-chain contract, `sdk-ts` the TypeScript client, `backend` the read-API server, and
`frontend` the operator console. This changelog records user- and integrator-visible
changes per release.

Release sections below the generated markers are produced by git-cliff from the
conventional-commit history (`type(area): subject`, areas: contract, sdk, backend,
frontend, repl, ci, docs) plus a generated appendix listing new typed error codes and
event types since the previous release. Regeneration is deterministic; see
`docs/RELEASE_PROCESS.md`.

Commits made before the conventional-commit grammar was adopted do not carry a
classifiable header, so they are not enumerated in section bullets; they remain in git
history and in the contract-surface snapshot at `docs/generated/contract-surface.json`.

<!-- changelog:generated:start -->

## Pre-tag history

### CI
- add GitHub Actions for fmt, build and test ([91c2eb8](https://github.com/nehmaya7/KARIS-KY/commit/91c2eb8ebbadd4582c89fb7272ba7d1903908204))
- enforce minimum contract test coverage in pipeline ([b84578b](https://github.com/nehmaya7/KARIS-KY/commit/b84578bb331ad9db6147b785d7d647fee2c04077))
- run clippy with deny warnings in pipeline ([cd6077d](https://github.com/nehmaya7/KARIS-KY/commit/cd6077d4cb44ff39a7ec8fd7c467519e155f9b4c))
- lint PR titles and head commits against conventional grammar ([a3973bd](https://github.com/nehmaya7/KARIS-KY/commit/a3973bdd09153277f4c2bdc29d6320000d4b6799))

### Docs
- add README with repo info and contributor onboarding ([6dfc922](https://github.com/nehmaya7/KARIS-KY/commit/6dfc922fd0dbbd142c7cdfc77bb4fb098f7a653c))
- add OpenAPI spec for current endpoint surface ([587edc1](https://github.com/nehmaya7/KARIS-KY/commit/587edc14cead283ef82d547f943c62229397edc1))
- document authorization model, security assumptions, and updated function signatures in README ([6eb3dca](https://github.com/nehmaya7/KARIS-KY/commit/6eb3dca73f1982d1a50672f1f764f8394b74f663))
- document cost baseline methodology, recorded numbers, and update guide in README ([bd267a8](https://github.com/nehmaya7/KARIS-KY/commit/bd267a8054241d746847a5a2e9c033d2c42b3cca))
- document per-investor ledger, new API, and security notes ([7934c79](https://github.com/nehmaya7/KARIS-KY/commit/7934c7904b874ea73d8f12f900bcf0448d80b769))
- add threat model and security assumptions ([5d65d4d](https://github.com/nehmaya7/KARIS-KY/commit/5d65d4db264021321a0a9f01cbc7107a46f8036f))
- define formal interface and failure semantics ([1a1fd1a](https://github.com/nehmaya7/KARIS-KY/commit/1a1fd1a6f55282dc5c8c290ee9702d614290ffdb))
- define indexer-friendly event schema reference ([2099e6d](https://github.com/nehmaya7/KARIS-KY/commit/2099e6d013c5e30377cc9d4fa069dba35fb9b7a2))
- define migration strategy for versioned upgrades ([88ec9d0](https://github.com/nehmaya7/KARIS-KY/commit/88ec9d0ce82929a88b6a367063b9fbba07a57342))
- add storage schema and compatibility guidance ([e507d84](https://github.com/nehmaya7/KARIS-KY/commit/e507d845d4d9f61dfea35112c801e855aee3be6a))
- document maturity gate in README ([6520276](https://github.com/nehmaya7/KARIS-KY/commit/65202762b93eb78096304bb17a7618842805365b))
- add Rust doc comments for maturity field and time gate ([da91dad](https://github.com/nehmaya7/KARIS-KY/commit/da91dad1abc3d8c1b61ce714f7ea76eb8f0c84e2))
- additive-key policy, DataKey reference, and ADR-007 ([8e22a1b](https://github.com/nehmaya7/KARIS-KY/commit/8e22a1bca22906e038e1ce20025d6ad476a102a7))
- add comprehensive test summary for yield tier validation ([e897652](https://github.com/nehmaya7/KARIS-KY/commit/e89765290b459f13c32eb6688e05b0964a83bf2a))
- state machine implementation summary for issue #271 ([9032835](https://github.com/nehmaya7/KARIS-KY/commit/90328355c3fa4fe12058a6e336f6b2b32c68f246))
- authoritative DataKey storage reference ([4ddce81](https://github.com/nehmaya7/KARIS-KY/commit/4ddce817b600b60fa1c8414fcf81b7da3d099074))
- authoritative event schema reference ([4dfe148](https://github.com/nehmaya7/KARIS-KY/commit/4dfe14805be598085996881e690d99fb0970a34f))
- migrate panic policy and redeploy runbook ([310fdb1](https://github.com/nehmaya7/KARIS-KY/commit/310fdb1bca0e20625eff4504f816da3747b3e27f))
- expand record_sme_collateral_commitment semantics and limitations ([dfd0fb2](https://github.com/nehmaya7/KARIS-KY/commit/dfd0fb27efdc0bf47fb83e5a83f7be13048d7937))
- clarify record_sme_collateral_commitment semantics in rustdocs ([7f27175](https://github.com/nehmaya7/KARIS-KY/commit/7f271758e51942042a03986b8dc9bd0b42880d3c))
- update event schema and error docs for settled_at_ledger_timestamp ([990eb40](https://github.com/nehmaya7/KARIS-KY/commit/990eb4054f6eeba23e6d9b0ac2d6cf1ae8100a66))
- complete EscrowError code reference ([4269075](https://github.com/nehmaya7/KARIS-KY/commit/42690751c2a0aff896198443ec85d2d43025a414))
- add demo video series for escrow lifecycle (schema v6) ([c4751ca](https://github.com/nehmaya7/KARIS-KY/commit/c4751ca0c0814eca21916850107a148fe579057a))
- reject on-chain backup/restore; add off-chain snapshot script ([351eda7](https://github.com/nehmaya7/KARIS-KY/commit/351eda7b67efa108480274ec1f1ca92c411e0fae))
- Add implementation summary for #243-246 ([3ef6e50](https://github.com/nehmaya7/KARIS-KY/commit/3ef6e509e4c09a0805bb0512927041c03bef47f0))
- add init parameter reference guide with examples and recommendations ([7963146](https://github.com/nehmaya7/KARIS-KY/commit/7963146530739cee0a0bf4cd165e2f179009bc4c))
- add compliance officer monitoring guide ([5cd8ca8](https://github.com/nehmaya7/KARIS-KY/commit/5cd8ca8a1783d0935d04ffc7e6c5ace3dc18d383))
- Add comprehensive operator framework for contract upgrades, canary deployments, and feature flags ([b4fb3f6](https://github.com/nehmaya7/KARIS-KY/commit/b4fb3f64a46d5a143d9e2ca81509ebca97bf4aae))
- generate error and event reference from lib.rs ([4c6fcd9](https://github.com/nehmaya7/KARIS-KY/commit/4c6fcd99b2ca8e373b31b6a03c6aa599898b07fb))

### Contract surface changes

Derived from `escrow/src/lib.rs` at this release versus `repository inception`.
Extraction source: `scripts/contract_surface.py` (same generator backing `docs/escrow-error-messages.md` and `docs/EVENT_SCHEMA.md`).

#### New typed error codes

| Code | Variant | Description |
| ---: | --- | --- |
| 1 | `AmountMustBePositive` | `LiquifactEscrow::init` rejected a non-positive invoice amount. |
| 2 | `YieldBpsOutOfRange` | `LiquifactEscrow::init` rejected `yield_bps` outside `0..=10_000`. |
| 3 | `EscrowAlreadyInitialized` | `LiquifactEscrow::init` called when escrow storage already exists. |
| 4 | `InvoiceIdInvalidLength` | `LiquifactEscrow::init` rejected an `invoice_id` outside the allowed length range. |
| 5 | `InvoiceIdInvalidCharset` | `LiquifactEscrow::init` rejected an `invoice_id` with disallowed characters. |
| 6 | `MinContributionNotPositive` | `LiquifactEscrow::init` configured `min_contribution` but it is not positive. |
| 7 | `MinContributionExceedsAmount` | `LiquifactEscrow::init` configured `min_contribution` above the target hint. |
| 8 | `MaxUniqueInvestorsNotPositive` | `LiquifactEscrow::init` configured `max_unique_investors` but it is not positive. |
| 9 | `MaxPerInvestorNotPositive` | `LiquifactEscrow::init` configured `max_per_investor` but it is not positive. |
| 10 | `TierYieldOutOfRange` | `LiquifactEscrow::init` rejected a tier with `yield_bps` outside `0..=10_000`. |
| 11 | `TierYieldBelowBase` | `LiquifactEscrow::init` rejected a tier yield below the base `yield_bps`. |
| 12 | `TierLockNotIncreasing` | `LiquifactEscrow::init` rejected tiers whose `min_lock_secs` are not strictly increasing. |
| 13 | `TierYieldNotNonDecreasing` | `LiquifactEscrow::init` rejected tiers whose `yield_bps` decrease across tiers. |
| 20 | `EscrowNotInitialized` | Escrow storage is missing; entrypoint requires prior `LiquifactEscrow::init`. |
| 21 | `FundingTokenNotSet` | `DataKey::FundingToken` is unset (escrow not fully initialized). |
| 22 | `TreasuryNotSet` | `DataKey::Treasury` is unset (escrow not fully initialized). |
| 30 | `LegalHoldBlocksTreasuryDustSweep` | `LiquifactEscrow::sweep_terminal_dust` blocked while a legal hold is active. |
| 31 | `SweepAmountNotPositive` | `LiquifactEscrow::sweep_terminal_dust` received a non-positive sweep amount. |
| 32 | `SweepAmountExceedsMax` | `LiquifactEscrow::sweep_terminal_dust` exceeded `MAX_DUST_SWEEP_AMOUNT`. |
| 33 | `DustSweepNotTerminal` | `LiquifactEscrow::sweep_terminal_dust` called before a terminal escrow status. |
| 34 | `NoFundingTokenBalanceToSweep` | `LiquifactEscrow::sweep_terminal_dust` found no funding-token balance to sweep. |
| 35 | `EffectiveSweepAmountZero` | `LiquifactEscrow::sweep_terminal_dust` computed an effective sweep amount of zero. |
| 36 | `TransferAmountNotPositive` | Token transfer wrapper received a non-positive amount (see `external_calls`). |
| 37 | `InsufficientTokenBalanceBeforeTransfer` | Token transfer wrapper found insufficient sender balance before transfer. |
| 38 | `SenderBalanceUnderflow` | Token transfer wrapper detected sender balance delta underflow. |
| 39 | `RecipientBalanceUnderflow` | Token transfer wrapper detected recipient balance delta underflow. |
| 40 | `SenderBalanceDeltaMismatch` | Token transfer wrapper detected sender spent amount differs from requested transfer. |
| 41 | `RecipientBalanceDeltaMismatch` | Token transfer wrapper detected recipient received amount differs from requested transfer. |
| 42 | `SweepExceedsLiabilityFloor` | Sweep would reduce the contract balance below outstanding investor liabilities. |
| 50 | `PrimaryAttestationAlreadyBound` | `LiquifactEscrow::bind_primary_attestation_hash` called when a primary hash exists. |
| 51 | `AttestationAppendLogCapacityReached` | `LiquifactEscrow::append_attestation_digest` exceeded `MAX_ATTESTATION_APPEND_ENTRIES`. |
| 60 | `CollateralAmountNotPositive` | `LiquifactEscrow::record_sme_collateral_commitment` received a non-positive amount. |
| 61 | `CollateralAssetEmpty` | `LiquifactEscrow::record_sme_collateral_commitment` received an empty asset symbol. |
| 62 | `CollateralTimestampBackwards` | `LiquifactEscrow::record_sme_collateral_commitment` received a timestamp before the stored record. |
| 70 | `InvestorBatchEmpty` | `LiquifactEscrow::set_investors_allowlisted` received an empty batch. |
| 71 | `InvestorBatchTooLarge` | `LiquifactEscrow::set_investors_allowlisted` exceeded `MAX_INVESTOR_ALLOWLIST_BATCH`. |
| 72 | `TargetNotPositive` | `LiquifactEscrow::update_funding_target` received a non-positive target. |
| 73 | `TargetUpdateNotOpen` | `LiquifactEscrow::update_funding_target` called while escrow is not open. |
| 74 | `TargetBelowFundedAmount` | `LiquifactEscrow::update_funding_target` set target below already-funded principal. |
| 75 | `CapLowerNotOpen` | `LiquifactEscrow::lower_max_unique_investors` called while escrow is not open. |
| 76 | `NoInvestorCapConfigured` | `LiquifactEscrow::lower_max_unique_investors` called with no investor cap configured. |
| 77 | `NewCapNotLower` | `LiquifactEscrow::lower_max_unique_investors` did not strictly lower the cap. |
| 78 | `NewCapBelowCurrentFunderCount` | `LiquifactEscrow::lower_max_unique_investors` set cap below current unique funder count. |
| 79 | `MaturityUpdateNotOpen` | `LiquifactEscrow::update_maturity` called while escrow is not open. |
| 80 | `NewAdminSameAsCurrent` | `LiquifactEscrow::propose_admin` nominated the current admin address. |
| 82 | `FundingBatchEmpty` | `LiquifactEscrow::fund_batch` received an empty entries vector. |
| 83 | `FundingBatchTooLarge` | `LiquifactEscrow::fund_batch` exceeded `MAX_FUND_BATCH`. |
| 90 | `MigrationVersionMismatch` | `LiquifactEscrow::migrate` `from_version` does not match stored version. |
| 91 | `AlreadyCurrentSchemaVersion` | `LiquifactEscrow::migrate` called at or above `SCHEMA_VERSION`. |
| 92 | `NoMigrationPath` | `LiquifactEscrow::migrate` has no implemented path from the requested version. |
| 100 | `FundingAmountNotPositive` | `LiquifactEscrow::fund` / `LiquifactEscrow::fund_with_commitment` received non-positive amount. |
| 101 | `FundingBelowMinContribution` | Funding amount is below configured `min_contribution`. |
| 102 | `LegalHoldBlocksFunding` | Funding blocked while a legal hold is active. |
| 103 | `EscrowNotOpenForFunding` | Funding attempted while escrow is not in open status. |
| 104 | `InvestorNotAllowlisted` | Allowlist gate active and investor address is not allowlisted. |
| 105 | `InvestorContributionOverflow` | Adding funding would overflow the investor's stored contribution. |
| 106 | `InvestorContributionExceedsCap` | Funding would exceed configured `max_per_investor`. |
| 107 | `UniqueInvestorCapReached` | A new investor would exceed configured `max_unique_investors`. |
| 108 | `TieredSecondDeposit` | `LiquifactEscrow::fund_with_commitment` called after investor already has principal. |
| 109 | `InvestorClaimTimeOverflow` | Computing investor claim-not-before timestamp would overflow. |
| 110 | `FundedAmountOverflow` | Adding funding would overflow escrow `funded_amount`. |
| 111 | `CommitmentLockExceedsMaturity` | Commitment lock would push `now + committed_lock_secs` past the escrow maturity. |
| 120 | `LegalHoldBlocksSettlement` | `LiquifactEscrow::settle` blocked while a legal hold is active. |
| 121 | `SettlementNotFunded` | `LiquifactEscrow::settle` called before escrow reached funded status. |
| 122 | `MaturityNotReached` | `LiquifactEscrow::settle` called before configured maturity timestamp. |
| 123 | `LegalHoldBlocksWithdrawal` | `LiquifactEscrow::withdraw` blocked while a legal hold is active. |
| 124 | `WithdrawalNotFunded` | `LiquifactEscrow::withdraw` called before escrow reached funded status. |
| 125 | `LegalHoldBlocksInvestorClaims` | `LiquifactEscrow::claim_investor_payout` blocked while a legal hold is active. |
| 126 | `NoContributionToClaim` | `LiquifactEscrow::claim_investor_payout` for an address with zero contribution. |
| 127 | `InvestorClaimNotSettled` | `LiquifactEscrow::claim_investor_payout` before escrow is settled. |
| 128 | `InvestorCommitmentLockNotExpired` | `LiquifactEscrow::claim_investor_payout` before tier commitment lock expires. |
| 129 | `ComputePayoutArithmeticOverflow` | Checked arithmetic overflow in `LiquifactEscrow::compute_investor_payout`. |
| 140 | `LegalHoldBlocksCancelFunding` | `LiquifactEscrow::cancel_funding` blocked while a legal hold is active. |
| 141 | `CancelFundingNotOpen` | `LiquifactEscrow::cancel_funding` called while escrow is not open. |
| 142 | `RefundNotCancelled` | `LiquifactEscrow::refund` called while escrow is not cancelled. |
| 143 | `NoContributionToRefund` | `LiquifactEscrow::refund` for an address with zero contribution. |
| 150 | `LegalHoldClearRequestMissing` | `clear_legal_hold` was called without a prior `request_legal_hold_clear`. |
| 151 | `LegalHoldClearNotReady` | The two-phase legal-hold clear delay has not elapsed yet. |
| 152 | `LegalHoldClearDelayOverflow` | Computing the legal-hold clear ready-at timestamp would overflow. |
| 160 | `LegalHoldBlocksBeneficiaryRotation` | A legal hold blocks rotating the beneficiary (SME) address. |
| 161 | `RotationNotOpen` | Beneficiary rotation was attempted while the escrow was not in a pre-settlement state (`status` must be 0 = open or 1 = funded). |
| 162 | `NewSmeSameAsCurrent` | The proposed new SME address is identical to the current beneficiary. |
| 162 | `YieldSlippageDetected` | `LiquifactEscrow::claim_investor_payout` detected yield slippage exceeding configured threshold. |
| 163 | `NoPendingAdmin` | Attempted to accept admin role when no pending admin exists. |
| 163 | `YieldSlippageThresholdOutOfRange` | Yield slippage threshold is out of valid range (0..=10_000 bps). |
| 164 | `FundingDeadlinePassed` | Funding deadline has passed, new deposits are rejected. |
| 165 | `PaginationLimitZero` | `LiquifactEscrow::list_investors` received a `limit` of zero. |
| 166 | `PaginationLimitExceedsMax` | `LiquifactEscrow::list_investors` `limit` exceeds `MAX_INVESTOR_PAGE_SIZE`. |
| 167 | `InsufficientContractBalance` | The contract's funding-token balance is less than `funded_amount` at withdraw time. |

#### New event types

| Rust event | `name` symbol | Entrypoint(s) |
| --- | --- | --- |
| `AdminProposedEvent` | `adm_prop` | `propose_admin` |
| `AdminTransferredEvent` | `admin` | `accept_admin` |
| `AllowlistEnabledChanged` | `al_ena` | `set_allowlist_active` |
| `AssetCustodyVerified` | `cust_ver` | `verify_asset_custody` |
| `AttestationDigestAppended` | `att_app` | `append_attestation_digest` |
| `AttestationDigestRevoked` | `att_rev` | `revoke_attestation_digest` |
| `BeneficiaryRotated` | `ben_rot` | `rotate_beneficiary` |
| `CollateralRecordedEvt` | `coll_rec` | `record_sme_collateral_commitment` |
| `ContractUpgraded` | `upgrade` | `upgrade` |
| `EscrowFunded` | `funded` | `fund_impl` |
| `EscrowInitialized` | `escrow_ii` | `init` |
| `EscrowPartialSettle` | `part_set` | `partial_settle` |
| `EscrowSettled` | `escrow_sd` | `settle` |
| `FundingCancelled` | `fund_can` | `cancel_funding` |
| `FundingTargetUpdated` | `fund_tgt` | `update_funding_target` |
| `InvestorAllowlistChanged` | `al_set` | `set_investor_allowlisted`, `set_investors_allowlisted` |
| `InvestorPayoutClaimed` | `inv_claim` | `claim_investor_payout` |
| `InvestorRefundedEvt` | `refunded` | `refund` |
| `LegalHoldChanged` | `legalhld` | `set_legal_hold` |
| `LegalHoldClearRequested` | `lh_req` | `request_clear_legal_hold` |
| `MaturityUpdatedEvent` | `maturity` | `update_maturity` |
| `MaxUniqueInvestorsCapLowered` | `inv_cap` | `lower_max_unique_investors` |
| `PrimaryAttestationBound` | `att_bind` | `bind_primary_attestation_hash` |
| `SmeWithdrew` | `sme_wd` | `withdraw` |
| `TokenTransferFailedEvt` | `—` | — |
| `TreasuryDustSwept` | `dust_sw` | `sweep_terminal_dust` |
| `YieldSlippageWarning` | `yield_slip` | `detect_yield_slippage` |
<!-- changelog:generated:end -->
