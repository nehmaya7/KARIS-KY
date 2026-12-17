# karis-ky Escrow REPL CLI Tool

Interactive REPL (read-eval-print loop) CLI for inspecting karis-ky escrow contract state without writing test code.

## Features

**MVP supported commands:**
- `get_escrow` — Fetch current escrow state
- `get_version` — Fetch contract schema version  
- `is_dispute_paused` — Check if dispute pause is active
- `get_legal_hold` — Check if legal hold is active
- `export_state` — Export complete state snapshot for backup or migration

**Session management:**
- `instances` — List all registered contract instances with active marker
- `switch <alias>` — Switch the active instance without restarting the REPL
- `cache status` — Show which commands are cached per instance
- `cache clear` — Evict the active instance's cache
- `cache clear all` — Evict every instance's cache
- `cache clear <alias>` — Evict a specific instance's cache

**Output format:** Every response is a JSON object with `_meta` (instance, contract, network, cached) and `data` fields.

**Prompt format:** `escrow[alias@network]>` — always identifies the active instance.

## Installation

```bash
cd repl-cli
cargo build --release
```

Binary: `target/release/escrow-repl`

## Usage

### Demo mode (no contract required)

```bash
escrow-repl
```

Runs in **demo mode** with mock data. The prompt shows `escrow[default@testnet]>`.

### Single instance

```bash
escrow-repl --network testnet --contract CABC123...
```

### Multiple instances

Pass a comma-separated `alias:CONTRACT_ID` list:

```bash
escrow-repl \
  --network testnet \
  --contracts "inv1:CABC123...,inv2:CDEF456..."
```

Or set the environment variable (useful in scripts and CI):

```bash
export ESCROW_CONTRACTS="inv1:CABC123...,inv2:CDEF456..."
escrow-repl --network testnet
```

### Network presets

The `--network` flag selects a predefined RPC endpoint. Supported values:

| Network   | RPC URL                                        |
|-----------|------------------------------------------------|
| `testnet` | `https://soroban-testnet.stellar.org`          |
| `mainnet` | `https://soroban-mainnet.stellar.org`          |
| `local`   | `http://localhost:8000`                        |

Unknown values print a helpful error listing the valid presets.

### Connect to testnet

```bash
escrow-repl --network testnet --contract CBXYZ123...
```

### Connect to mainnet

```bash
escrow-repl --network mainnet --contract CBXYZ123...
```

### Connect to local validator

```bash
escrow-repl --network local --contract CBXYZ123...
```

### Custom RPC endpoint

`--rpc-url` overrides the endpoint selected by `--network`:

```bash
escrow-repl --network testnet --rpc-url https://custom-rpc.example.com --contract CBXYZ123...
```

## Commands

### Read commands (target: active instance)

**All read command responses** include a `_meta` envelope:

```json
{
  "_meta": {
    "instance": "inv1",
    "contract": "CABC123...",
    "network": "testnet",
    "cached": false
  },
  "data": { ... }
}
```

`"cached": true` means the result came from the session cache (not a fresh read).
Use `cache clear` before re-reading after any on-chain mutation.

### `instances`

List all registered contract instances.

```
escrow[inv1@testnet]> instances
```

**Output:**
```json
{
  "_meta": { "network": "testnet" },
  "instances": [
    { "alias": "inv1", "contract": "CABC...", "active": true, "cached_commands": ["get_escrow"] },
    { "alias": "inv2", "contract": "CDEF...", "active": false, "cached_commands": [] }
  ]
}
```

### `switch <alias>`

Make a named instance the active target. All subsequent read commands
operate on that instance. The prompt updates immediately.

```
escrow[inv1@testnet]> switch inv2
```

**Output:**
```json
{
  "_meta": { "instance": "inv2", "contract": "CDEF...", "network": "testnet" },
  "switched_to": "inv2"
}
```

If the alias is unknown, the error lists all registered aliases:
```
Error: Unknown instance alias 'typo'. Registered aliases: inv1, inv2. Use 'instances' to list all.
```

### Cache commands

```
escrow[inv1@testnet]> cache status          # show cached commands per instance
escrow[inv1@testnet]> cache clear           # clear active instance's cache
escrow[inv1@testnet]> cache clear all       # clear every instance's cache
escrow[inv1@testnet]> cache clear inv2      # clear a named instance's cache
```

**Staleness:** cache entries reflect on-chain state at the time of the last
read. They are not automatically invalidated. Always run `cache clear` after
any mutating operation (fund, settle, set_legal_hold, pause_dispute, etc.)
before re-reading.

---

### `get_escrow`

Fetch the current escrow state.

```
escrow> get_escrow
```

**Output:**
```json
{
  "invoice_id": "INV_DEMO_001",
  "admin": "GADMIN...",
  "sme_address": "GASME...",
  "amount": 100000000,
  "funded_amount": 95000000,
  "yield_bps": 500,
  "status": 1,
  "status_label": "funded",
  "maturity": 1700000000,
  "created_at": 1690000000,
  "updated_at": 1690001000
}
```

### `get_version`

Fetch contract schema version and build metadata.

```
escrow> get_version
```

**Output:**
```json
{
  "schema_version": 7,
  "contract_version": "0.1.0",
  "build_timestamp": "2026-08-29T09:15:05Z"
}
```

### `is_dispute_paused`

Check if a dispute pause is currently active (separate from legal hold).

```
escrow> is_dispute_paused
```

**Output:**
```json
{
  "is_paused": false,
  "pause_reason": null,
  "pause_ticket_id": null,
  "paused_at": null,
  "resumes_at": null
}
```

### `get_legal_hold`

Check whether a compliance/legal hold is active using the read-only `get_legal_hold_status`
contract entrypoint.

```
escrow> get_legal_hold
```

**Output:**
```json
{
  "legal_hold_status": false
}
```

### `export_state`

Export complete escrow state snapshot (includes escrow, legal hold, funding snapshots, attestations, etc.).

Useful for backup, migration, or audit.

```
escrow> export_state
escrow> export_state | jq . | less
```

**Output:**
```json
{
  "schema_version": 7,
  "escrow": {
    "invoice_id": "INV_DEMO_001",
    "admin": "GADMIN...",
    "sme_address": "GASME...",
    "amount": 100000000,
    "funded_amount": 95000000,
    "yield_bps": 500,
    "status": 1
  },
  "funding_token": "TOKEN...",
  "treasury": "GTREASURY...",
  "legal_hold": false,
  "unique_funder_count": 42,
  "funding_close_snapshot": {
    "total_principal": 95000000,
    "target": 100000000,
    "closed_at": 1690001000,
    "closed_ledger": 12345
  }
}
```

## Examples

### Basic inspection

```bash
$ escrow-repl --network testnet --contract CBXYZ123...

karis-ky Escrow REPL v1.0
Type 'help' for command list

escrow> get_escrow
{
  "invoice_id": "INV_001",
  "status": 1,
  "status_label": "funded",
  ...
}

escrow> get_version
{
  "schema_version": 7,
  ...
}
```

### Export and process with jq

```bash
$ escrow-repl --network testnet --contract CBXYZ123...

escrow> export_state | jq '.escrow | {status, funded_amount, funding_target}'
{
  "status": 1,
  "funded_amount": 95000000,
  "funding_target": 100000000
}
```

### Save snapshot to file

```bash
escrow> export_state > escrow_snapshot.json
```

### Check pause status

```bash
escrow> is_dispute_paused
{
  "is_paused": true,
  "pause_ticket_id": "DISPUTE_123",
  "paused_at": 1690000000,
  "resumes_at": 1690003600
}
```

## Help

```
escrow> help
```

Show all available commands and usage examples.

```
escrow> help export_state
```

Show detailed help for a specific command.

## Architecture

- `main.rs` — REPL loop, command parser, network abstraction
- MVP implementation with demo mode (mock data)
- Future: Real Soroban RPC integration via stellar-sdk

## Status

**Current:** MVP with demo mode and command parsing  
**Next:** Real Soroban RPC integration for live contract inspection

## Limitations

- **Demo mode only:** Commands return mock data until Soroban RPC integration is added
- **Read-only:** Inspection only; no write operations (state mutations require `soroban contract invoke`)
- **Single network:** Use `--network` to switch (no persistent profile storage yet)

## Testing

```bash
cargo test --lib
```

Run unit tests for command parsing and help text generation.

## Future Enhancements

1. **Real RPC integration:** Call live contract via Soroban RPC
2. **Transaction support:** Invoke state-mutating entrypoints (fund, settle, etc.)
3. **Network profiles:** Persistent network configuration (.escrow-repl.toml)
4. **Snapshots:** Save and restore local snapshots for debugging
5. **Event history:** Query recent contract events
6. **Batch operations:** Multi-command scripts
7. **Interactive help:** Command completion and context-sensitive tips

## See Also

- [FEATURE_220_REPL_DESIGN.md](../FEATURE_220_REPL_DESIGN.md) — Full design specification
- [docs/escrow-sim-stellar-cli.md](../docs/escrow-sim-stellar-cli.md) — Stellar CLI recipes (reference)
- [escrow contract](../escrow) — Main contract implementation
