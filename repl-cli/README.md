# KARIS-KY Escrow REPL

A minimal interactive command-line interface for read-only escrow diagnostics.
It delegates contract invocation to the [Stellar CLI](https://developers.stellar.org/docs/tools/stellar-cli).

## Requirements

- Node.js 18 or newer
- The `stellar` CLI installed and configured for the target network
- A deployed escrow contract ID

**Session management:**
- `instances` — List all registered contract instances with active marker
- `switch <alias>` — Switch the active instance without restarting the REPL
- `cache status` — Show which commands are cached per instance
- `cache clear` — Evict the active instance's cache
- `cache clear all` — Evict every instance's cache
- `cache clear <alias>` — Evict a specific instance's cache

**Output format:** Every response is a JSON object with `_meta` (instance, contract, network, cached) and `data` fields.

**Prompt format:** `escrow[alias@network]>` — always identifies the active instance.

Set `CONTRACT_ID` and optionally `NETWORK` and `SOURCE`, then start the REPL:

```sh
CONTRACT_ID=C... NETWORK=testnet npm start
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

The diagnostic is read-only with respect to contract storage; it does not repair
inconsistencies. The contract may emit its diagnostic event when any inconsistency
is found.

## Tests

═══════════════════════════════════════════════════════
```

### `help [command]`

**Purpose**: Display help information for available commands.

**Usage**:
```
repl-cli> help
repl-cli> help check_health
repl-cli> help get_health
```

### `fund_with_commitment`

**Purpose**: Test and simulate first-time investor contribution with commitment lock and view selected yield tier.

**Arguments**:
- `<investor>` - The investor address (Stellar format)
- `<amount>` - Principal contribution in stroops
- `<lock_secs>` - Lock duration in seconds

**Usage**:
```
repl-cli> fund_with_commitment GDPM3QMXN3APYMYBNPIBMVJHD3FQJSCAEBFHDZZS3MSVVUAOTBMVYF2 50000000 86400
{
  "status": "success",
  "investor": "GDPM3QMXN3APYMYBNPIBMVJHD3FQJSCAEBFHDZZS3MSVVUAOTBMVYF2",
  "amount": 50000000,
  "lock_secs": 86400,
  "yield_tier_selected": {
    "tier_index": 1,
    "effective_yield_bps": 650
  },
  "claim_not_before": 1700086400
}
```

### `fund-batch`

**Purpose**: Fund multiple investors in a single `fund_batch` contract call from a CSV file. This speeds up batch funding for operators.

**Arguments**:
- `<path-to-csv>` - Path to a CSV file containing `(address, amount)` pairs

**CSV Format**:
- One `address,amount` pair per line
- `amount` is in stroops (integer)
- Blank lines are ignored
- Lines starting with `#` are treated as comments and ignored
- At most 50 entries per call (matching the contract's `MAX_FUND_BATCH`)

Example CSV (`investors.csv`):
```
# address,amount (stroops)
GDPM3QMXN3APYMYBNPIBMVJHD3FQJSCAEBFHDZZS3MSVVUAOTBMVYF2,50000000
GABCDEFGHIJKLMNOPQRSTUVWXYZ234567ABCDEFGHIJKLMNOPQRSTUV,25000000
```

**Usage**:
```
repl-cli> fund-batch investors.csv
{
  "status": "success",
  "entries": 2,
  "total_amount": 75000000
}
```

### Entrypoint help (`help <entrypoint>`)

Every contract entrypoint has help text generated from `sdk-ts/spec.json`
(description, required auth, arguments with types, and return type).
`help` with no argument lists all entrypoint names.

```
$ repl-cli help settle
$ repl-cli help          # list every entrypoint
```

### Tab completion (`complete <prefix>`)

Entrypoint names complete from the contract spec. `complete <prefix>` prints
all matching entrypoints (sorted), suitable for wiring into shell completion:

```
$ repl-cli complete fund
fund
fund_batch
fund_with_commitment
```

### JSON output (`--json`)

Pass `--json` anywhere on the command line to emit the parsed command as a
single JSON object instead of human-readable text, for consumption by scripts:

```
$ repl-cli --json fund GABC 100
{"args":["GABC","100"],"command":"fund","known_entrypoint":true}
```

### RPC retry policy

Read-only RPC calls are wrapped in `retry_read`: transient failures
(timeouts, connection resets, 5xx) are retried up to **3 attempts total** with
exponential backoff starting at **100ms** (100ms, 200ms). Fatal errors are
returned immediately. Mutating calls are **never** retried, to avoid
applying a write twice.

### `quit` / `exit`

**Purpose**: Exit the REPL CLI.

**Usage**:
```
repl-cli> quit
repl-cli> exit
```
