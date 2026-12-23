# karis-ky Escrow Event Schema Reference

Authoritative event reference for indexers, analytics jobs, read API
projections, and audit tooling that consume events emitted by
`escrow/src/lib.rs`.

Related docs:

- `docs/escrow-events.md` provides the shorter consumer-facing overview.
- `docs/escrow-indexer.md` describes subscription, cursoring, and
  reconciliation.
- `docs/openapi.yaml` does not expose raw Soroban events; decoded events should
  feed the API projections for escrow status, funding, settlement, claims,
  holds, attestations, allowlist state, and refunds.

## Soroban Layout

Each event is defined with `#[contractevent]`. Per the
[Soroban SDK `contractevent` model](https://docs.rs/soroban-sdk/latest/soroban_sdk/attr.contractevent.html),
the emitted topic list contains:

1. A fixed topic generated from the Rust event struct name in snake case.
2. Every field marked with `#[topic]`, in struct field order.

Fields not marked with `#[topic]` are encoded in the event data payload. The
default `#[contractevent]` data format is a map keyed by field name. Indexers
should treat field order in this document as the canonical struct order from
`escrow/src/lib.rs`.

The `name` field is a `#[topic] Symbol` in every karis-ky event. It carries the
short routing symbol passed with `symbol_short!(...)`, such as `funded` or
`escrow_sd`.

<!-- generated:events:start -->
## Event Catalog

The current contract defines 27 event structs. This catalog and the layout sections below are generated from the `#[contractevent]` structs and their publish sites in `escrow/src/lib.rs` (SHA-256 `36592ac6e006`) by `python3 scripts/generate_contract_surface.py`.

| Rust event | `name` symbol | Entrypoint(s) |
|---|---:|---|
| `AdminProposedEvent` | `adm_prop` | `propose_admin` |
| `AdminTransferredEvent` | `admin` | `accept_admin` |
| `AllowlistEnabledChanged` | `al_ena` | `set_allowlist_active` |
| `AssetCustodyVerified` | `cust_ver` | `verify_asset_custody` |
| `AttestationDigestAppended` | `att_app` | `append_attestation_digest` |
| `AttestationDigestRevoked` | `att_rev` | `revoke_attestation_digest` |
| `BeneficiaryRotated` | `ben_rot` | `rotate_beneficiary` |
| `CollateralRecordedEvt` | `coll_rec` | `record_sme_collateral_commitment` |
| `ContractUpgraded` | `upgrade` | `upgrade` |
| `EscrowFunded` | `funded` | `fund`, `fund_with_commitment` |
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
| `TokenTransferFailedEvt` | — (no publish site found) | — |
| `TreasuryDustSwept` | `dust_sw` | `sweep_terminal_dust` |
| `YieldSlippageWarning` | `yield_slip` | `detect_yield_slippage` |

## Complete Topic And Data Layout

### `AdminProposedEvent`

Emitted by `propose_admin`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `admin_proposed_event` |
| 1 | `name` | `Symbol` | `adm_prop` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `current_admin` | `Address` |
| `pending_admin` | `Address` |

### `AdminTransferredEvent`

Emitted by `accept_admin`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `admin_transferred_event` |
| 1 | `name` | `Symbol` | `admin` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `new_admin` | `Address` |

### `AllowlistEnabledChanged`

Emitted by `set_allowlist_active`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `allowlist_enabled_changed` |
| 1 | `name` | `Symbol` | `al_ena` |

Data:

| Field | Type |
|---|---|
| `invoice_id` | `Symbol` |
| `active` | `u32` |

### `AssetCustodyVerified`

Emitted by `verify_asset_custody`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `asset_custody_verified` |
| 1 | `name` | `Symbol` | `cust_ver` |

Data:

| Field | Type |
|---|---|
| `invoice_id` | `Symbol` |
| `recorded_funded_amount` | `i128` |
| `contract_balance` | `i128` |
| `discrepancy` | `i128` |

### `AttestationDigestAppended`

Emitted by `append_attestation_digest`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `attestation_digest_appended` |
| 1 | `name` | `Symbol` | `att_app` |

Data:

| Field | Type |
|---|---|
| `invoice_id` | `Symbol` |
| `index` | `u32` |
| `digest` | `BytesN<32>` |

### `AttestationDigestRevoked`

Emitted by `revoke_attestation_digest`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `attestation_digest_revoked` |
| 1 | `name` | `Symbol` | `att_rev` |

Data:

| Field | Type |
|---|---|
| `invoice_id` | `Symbol` |
| `index` | `u32` |

### `BeneficiaryRotated`

Emitted by `LiquifactEscrow::rotate_beneficiary` when the SME (beneficiary) address is changed, carrying both the prior and new addresses for auditing.

Emitted by `rotate_beneficiary`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `beneficiary_rotated` |
| 1 | `name` | `Symbol` | `ben_rot` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `prior_sme` | `Address` |
| `new_sme` | `Address` |

### `CollateralRecordedEvt`

SME collateral commitment metadata recorded.

Emitted by `record_sme_collateral_commitment`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `collateral_recorded_evt` |
| 1 | `name` | `Symbol` | `coll_rec` |

Data:

| Field | Type |
|---|---|
| `invoice_id` | `Symbol` |
| `amount` | `i128` |
| `prior_amount` | `i128` |

### `ContractUpgraded`

Emitted by `upgrade`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `contract_upgraded` |
| 1 | `name` | `Symbol` | `upgrade` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `new_wasm_hash` | `BytesN<32>` |

### `EscrowFunded`

Emitted by `fund`, `fund_with_commitment`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `escrow_funded` |
| 1 | `name` | `Symbol` | `funded` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |
| 3 | `investor` | `Address` | — |

Data:

| Field | Type |
|---|---|
| `amount` | `i128` |
| `funded_amount` | `i128` |
| `status` | `u32` |
| `investor_effective_yield_bps` | `i64` |
| `tier_lock_secs` | `u64` |

### `EscrowInitialized`

Emitted by `init`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `escrow_initialized` |
| 1 | `name` | `Symbol` | `escrow_ii` |

Data:

| Field | Type |
|---|---|
| `escrow` | `InvoiceEscrow` |
| `funding_token` | `Address` |
| `treasury` | `Address` |
| `registry` | `Option<Address>` |
| `has_maturity_lock` | `bool` |

### `EscrowPartialSettle`

Emitted by `partial_settle`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `escrow_partial_settle` |
| 1 | `name` | `Symbol` | `part_set` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `funded_amount` | `i128` |

### `EscrowSettled`

Emitted by `settle`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `escrow_settled` |
| 1 | `name` | `Symbol` | `escrow_sd` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `funded_amount` | `i128` |
| `yield_bps` | `i64` |
| `maturity` | `u64` |
| `settled_at_ledger_timestamp` | `u64` |

### `FundingCancelled`

Emitted by `cancel_funding`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `funding_cancelled` |
| 1 | `name` | `Symbol` | `fund_can` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `funded_amount` | `i128` |

### `FundingTargetUpdated`

Emitted by `update_funding_target`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `funding_target_updated` |
| 1 | `name` | `Symbol` | `fund_tgt` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `old_target` | `i128` |
| `new_target` | `i128` |

### `InvestorAllowlistChanged`

Emitted by `set_investor_allowlisted`, `set_investors_allowlisted`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `investor_allowlist_changed` |
| 1 | `name` | `Symbol` | `al_set` |

Data:

| Field | Type |
|---|---|
| `invoice_id` | `Symbol` |
| `investor` | `Address` |
| `allowed` | `u32` |

### `InvestorPayoutClaimed`

Emitted by `claim_investor_payout`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `investor_payout_claimed` |
| 1 | `name` | `Symbol` | `inv_claim` |
| 2 | `investor` | `Address` | — |
| 3 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|

### `InvestorRefundedEvt`

Emitted by `refund`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `investor_refunded_evt` |
| 1 | `name` | `Symbol` | `refunded` |
| 2 | `investor` | `Address` | — |
| 3 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `amount` | `i128` |
| `recipient` | `Address` |

### `LegalHoldChanged`

Emitted by `set_legal_hold`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `legal_hold_changed` |
| 1 | `name` | `Symbol` | `legalhld` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `active` | `u32` |

### `LegalHoldClearRequested`

Emitted by `request_clear_legal_hold`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `legal_hold_clear_requested` |
| 1 | `name` | `Symbol` | `lh_req` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `clearable_at` | `u64` |

### `MaturityUpdatedEvent`

Emitted by `update_maturity`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `maturity_updated_event` |
| 1 | `name` | `Symbol` | `maturity` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `old_maturity` | `u64` |
| `new_maturity` | `u64` |

### `MaxUniqueInvestorsCapLowered`

Emitted by `lower_max_unique_investors`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `max_unique_investors_cap_lowered` |
| 1 | `name` | `Symbol` | `inv_cap` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `old_cap` | `u32` |
| `new_cap` | `u32` |

### `PrimaryAttestationBound`

Emitted by `bind_primary_attestation_hash`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `primary_attestation_bound` |
| 1 | `name` | `Symbol` | `att_bind` |

Data:

| Field | Type |
|---|---|
| `invoice_id` | `Symbol` |
| `digest` | `BytesN<32>` |

### `SmeWithdrew`

Emitted by `withdraw`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `sme_withdrew` |
| 1 | `name` | `Symbol` | `sme_wd` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `amount` | `i128` |
| `recipient` | `Address` |

### `TokenTransferFailedEvt`

Emitted when a token transfer call fails with a typed `EscrowError` (codes 36–41).

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `token_transfer_failed_evt` |
| 1 | `name` | `Symbol` | `—` |
| 2 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `token` | `Address` |
| `error_code` | `u32` |

### `TreasuryDustSwept`

Emitted by `sweep_terminal_dust`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `treasury_dust_swept` |
| 1 | `name` | `Symbol` | `dust_sw` |

Data:

| Field | Type |
|---|---|
| `invoice_id` | `Symbol` |
| `token` | `Address` |
| `amount` | `i128` |

### `YieldSlippageWarning`

Emitted by `detect_yield_slippage`.

Topics:

| Index | Field | Type | Value |
| ---: | --- | --- | --- |
| 0 | fixed event topic | `Symbol` | `yield_slippage_warning` |
| 1 | `name` | `Symbol` | `yield_slip` |
| 2 | `investor` | `Address` | — |
| 3 | `invoice_id` | `Symbol` | Escrow invoice id |

Data:

| Field | Type |
|---|---|
| `expected_yield_bps` | `i64` |
| `actual_yield_bps` | `i64` |
| `slippage_threshold_bps` | `i64` |
| `deviation_bps` | `i64` |
<!-- generated:events:end -->

## Nested Types

### `DisputeResumedBy`

| Variant | Meaning |
|---|---|
| `Manual` | Resume initiated through `resume_dispute` |
| `AutoExpiry` | Expired pause observed by a mutating operation |

### `InvoiceEscrow`

Used in `EscrowInitialized.escrow`.

| Field | Type |
|---|---|
| `invoice_id` | `Symbol` |
| `admin` | `Address` |
| `sme_address` | `Address` |
| `amount` | `i128` |
| `funding_target` | `i128` |
| `funded_amount` | `i128` |
| `yield_bps` | `i64` |
| `maturity` | `u64` |
| `status` | `u32` |

Status values:

| Value | Meaning |
|---:|---|
| 0 | Open |
| 1 | Funded |
| 2 | Settled |
| 3 | Withdrawn |
| 4 | Cancelled |

## Frontend Eventstream Contract

This section documents the contract between the backend event stream
(`backend/server.py`) and the frontend subscription module
(`frontend/app.js`, typed by `sdk-ts/src/events.ts`). It is the source of truth
for the live funding-progress feature (issue #1114). The transport is a
server-sent / chunked HTTP event stream; the WebSocket protocol is out of scope
and unchanged.

### Stream envelope

Every frame on the stream is a JSON object with the following shape:

| Field | Type | Description |
|---|---|---|
| `type` | `string` | Event type discriminator: `fund_received`, `escrow_funded`, `batch_fund_completed`, or `heartbeat` |
| `escrowId` | `string` | Escrow identifier the event applies to (absent on `heartbeat`) |
| `cursor` | `string` | Opaque monotonic cursor for this frame, formatted as `"<ledger>:<txHash>:<eventIndex>"` |
| `ledger` | `number` | Ledger sequence number the event was emitted in |
| `ledgerTimestamp` | `number` | Ledger close timestamp in Unix seconds |
| `payload` | `object` | Type-specific payload, described below |

`heartbeat` frames carry only `type` and `cursor` and exist to keep idle
connections alive; consumers must ignore them for state purposes.

### Event shapes

#### `fund_received`

Emitted when a single contribution is observed for an escrow. Maps to the
`FundReceived` SDK event.

| Payload field | Type | Description |
|---|---|---|
| `investor` | `string` | Investor address |
| `amount` | `string` | Contribution amount as a decimal string of `i128` base units |
| `fundedAmount` | `string` | Running funded total after this contribution, decimal string |
| `fundingTarget` | `string` | Escrow funding target, decimal string |

#### `escrow_funded`

Emitted when an escrow reaches its funding target. Maps to the contract's
`EscrowFunded` event (`name` symbol `funded`).

| Payload field | Type | Description |
|---|---|---|
| `investor` | `string` | Final funding investor address |
| `amount` | `string` | Final contribution amount, decimal string |
| `fundedAmount` | `string` | Authoritative funded total at funding completion |
| `status` | `number` | Escrow status code (`1` = Funded) |
| `investorEffectiveYieldBps` | `number` | Effective yield in basis points |

#### `batch_fund_completed`

Emitted once per batch funding call after all contributions in the batch have
been applied. Maps to the contract's `BatchFundCompleted` event.

| Payload field | Type | Description |
|---|---|---|
| `escrowId` | `string` | Escrow identifier (also present at envelope level) |
| `contributorCount` | `number` | Number of contributions applied in the batch |
| `totalAmount` | `string` | Sum of contributions in the batch, decimal string |
| `fundedAmount` | `string` | Running funded total after the batch, decimal string |

### Ordering guarantees

- Frames are delivered in non-decreasing `(ledger, txHash, eventIndex)` order
  as emitted by the chain. The backend does not reorder frames within a single
  connection.
- Delivery is **at-least-once**. Duplicate frames with an identical `cursor`
  may be delivered, especially after a reconnect. Consumers must deduplicate by
  `cursor` and treat re-delivery as a no-op.
- Cross-escrow ordering is not guaranteed to be meaningful; consumers must key
  optimistic state by `escrowId`.
- Out-of-order delivery can still occur across reconnects (a resumed stream may
  replay frames the client already applied, or a client may observe a newer
  authoritative read before a buffered event). Consumers must reconcile rather
  than assume monotonic arrival.
- `batch_fund_completed` is always emitted after the individual
  `fund_received` frames for the same batch on the same connection.

### Cursor and paging semantics

- Clients pass the last applied `cursor` as the `cursor` query parameter when
  opening or resuming a stream. The backend resumes strictly after that cursor.
- Omitting `cursor` starts from the current head (no historical replay).
- The cursor is opaque; clients must not parse or compare it lexicographically
  beyond equality checks for deduplication.
- The backend may cap replay depth; if the requested cursor is older than the
  retained window, the backend responds with `409` and the client must fall
  back to an authoritative aggregate read before resuming from the new head.

### Reconnect expectations

- The frontend subscription module reconnects with exponential backoff
  (base delay, jitter, and a maximum delay), resetting the backoff only after a
  connection has been healthy for a minimum interval.
- On reconnect, the client resumes from its last applied `cursor`. If the
  backend cannot honor the cursor (see above), the client performs an
  authoritative aggregate read and reconciles before resuming.
- Reconnect storms (repeated immediate disconnects) must not cause unbounded
  retries; the backoff schedule is tested with fake clocks.
- Periodic authoritative aggregate reads (bucket totals keyed by escrow id) are
  reconciled against optimistic state. Any divergence is logged and corrected
  to the authoritative value rather than silently accepted.

## Indexer Notes

- Prefer filtering by `contractId` plus `topic[1] == name` when routing by the
  karis-ky short event symbol. `topic[0]` is the generated Rust event-struct
  symbol.
- Use `(ledger, txHash, eventIndex)` as the idempotency cursor, as described in
  `docs/escrow-indexer.md`.
- Some useful correlation fields are data fields rather than topics:
  `CollateralRecordedEvt.invoice_id`, `TreasuryDustSwept.invoice_id`,
  `PrimaryAttestationBound.invoice_id`, `AttestationDigestAppended.invoice_id`,
  `AllowlistEnabledChanged.invoice_id`, and
  `InvestorAllowlistChanged.invoice_id`.
- Do not treat collateral or attestation events as proof of off-chain custody,
  KYC status, or legal enforceability. They are metadata/audit records emitted
  after the corresponding authenticated write succeeds.

## Security And State Invariants

- Events are emitted only after the entrypoint guard checks and storage writes
  in the successful path.
- Unauthorized calls, invalid zero/negative amounts, overflow paths,
  double-spend paths, legal-hold blocks, and invalid state-machine transitions
  fail before event emission.
- Investor claim and refund events are deduplicated by persistent markers or
  contribution zeroing before emission.
- Event emission is O(1) for all entrypoints except
  `set_investors_allowlisted`, which emits O(n) `InvestorAllowlistChanged`
  events for `n <= MAX_INVESTOR_ALLOWLIST_BATCH`.

## Changelog

| Date | Version | Change |
|---|---|---|
| 2026-03-23 | v0.1 | Initial event schema reference |
| 2026-05-27 | v0.2 | Added initialization references and investor-cap event notes |
| 2026-05-31 | v0.3 | Issue #272: replaced drifted reference with complete `#[contractevent]` topic and data layout from `escrow/src/lib.rs` |
| 2026-06-24 | v0.4 | Added `settled_at_ledger_timestamp` field to `EscrowSettled` event; added `is_settleable` view |
| 2026-12-17 | v0.5 | Catalog and layouts regenerated from `#[contractevent]` structs via `scripts/generate_contract_surface.py`; machine snapshot at `docs/generated/contract-surface.json` |
