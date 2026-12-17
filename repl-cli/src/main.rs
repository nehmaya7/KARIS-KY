//! Interactive REPL CLI for karis-ky escrow contract inspection
//!
//! # Multi-instance session
//!
//! The REPL supports a session with one or more named contract instances.
//! Commands always target the **active** instance.  Operators switch the
//! active instance with `switch <alias>` without restarting the process.
//!
//! # Loading instances
//!
//! Instances are resolved in priority order:
//!   1. `--contracts alias1:ID1,alias2:ID2` CLI flag
//!   2. `ESCROW_CONTRACTS=alias1:ID1,alias2:ID2` environment variable
//!   3. `--contract ID` CLI flag (registered as alias `default`)
//!   4. No argument → single `default` instance in mock/demo mode
//!
//! # Cache semantics
//!
//! Each instance caches its last successful read result per command.  Cache
//! entries remain until cleared with `cache clear`.  They may be stale after
//! on-chain state changes; use `cache clear` after any mutating operation.
//!
//! # Prompt
//!
//! The prompt always shows the active instance and network:
//! ```text
//! escrow[alias@network]>
//! ```
//!
//! # JSON output
//!
//! Every response is a JSON object with two keys:
//! ```json
//! {
//!   "_meta": { "instance": "alias", "contract": "CXYZ...", "network": "testnet", "cached": false },
//!   "data": { ... }
//! }
//! ```
//!
//! # Commands
//!
//! Read commands (get_escrow, get_version, is_dispute_paused,
//! get_attestation_log, export_state) operate on the active instance.
//!
//! Session management:
//!   instances          — list all registered contract instances
//!   switch <alias>     — make <alias> the active instance
//!   cache status       — show which commands are cached per instance
//!   cache clear        — clear cache for the active instance
//!   cache clear all    — clear cache for every instance
//!   cache clear <alias> — clear cache for a named instance
//!
//! General:
//!   help [command]     — show help for a command or all commands
//!   quit / exit        — exit the REPL
//!
//! # Usage
//!
//! ```bash
//! escrow-repl --network testnet --contract CBXYZ...
//! escrow-repl --network testnet --contracts inv1:CABC,inv2:CDEF
//! ESCROW_CONTRACTS=inv1:CABC,inv2:CDEF escrow-repl --network testnet
//! escrow-repl                              # demo/mock mode
//! ```

mod session;
#[cfg(test)]
mod tests;

use clap::Parser;
use rustyline::DefaultEditor;
use serde_json::{json, Value};

use session::{ContractInstance, Session, SessionError};

// ── Network ───────────────────────────────────────────────────────────────────

/// Built-in network presets mapping to their default Soroban RPC endpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Network {
    Local,
    Testnet,
    Mainnet,
}

impl Network {
    fn parse(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "local" => Ok(Network::Local),
            "testnet" => Ok(Network::Testnet),
            "mainnet" => Ok(Network::Mainnet),
            other => Err(format!(
                "Unknown network '{}'. Valid networks are: testnet, mainnet, local.\n\
                 Use --rpc-url <URL> to target a custom RPC endpoint.",
                other
            )),
        }
    }

    fn rpc_url(&self) -> &'static str {
        match self {
            Network::Local => "http://localhost:8000",
            Network::Testnet => "https://soroban-testnet.stellar.org",
            Network::Mainnet => "https://soroban-mainnet.stellar.org",
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Network::Local => "local",
            Network::Testnet => "testnet",
            Network::Mainnet => "mainnet",
        }
    }
}

// ── CLI arguments ─────────────────────────────────────────────────────────────

#[derive(Parser)]
#[command(name = "escrow-repl")]
#[command(about = "Interactive REPL for karis-ky escrow contract inspection", long_about = None)]
struct Args {
    /// Network preset (testnet, mainnet, or local)
    #[arg(long, default_value = "testnet")]
    network: String,

    /// Single contract ID registered as alias 'default'.
    /// Ignored when --contracts or ESCROW_CONTRACTS is supplied.
    #[arg(long)]
    contract: Option<String>,

    /// Comma-separated alias:CONTRACT_ID pairs for multi-instance sessions.
    /// Overrides --contract.  Also read from ESCROW_CONTRACTS env var.
    /// Example: --contracts inv1:CABC123,inv2:CDEF456
    #[arg(long)]
    contracts: Option<String>,

    /// Optional RPC endpoint (overrides the network preset)
    #[arg(long)]
    rpc_url: Option<String>,
}

// ── Command parsing ───────────────────────────────────────────────────────────

#[derive(Debug, PartialEq)]
pub enum ReplCommand {
    // Read commands
    GetEscrow,
    GetVersion,
    IsDisputePaused,
    GetAttestationLog,
    ExportState,
    // Session management
    Instances,
    Switch(String),
    CacheStatus,
    CacheClear(CacheClearTarget),
    // General
    Help { topic: Option<String> },
    Quit,
    // Unknown (not an error at parse time)
    Unknown(String),
}

#[derive(Debug, PartialEq)]
pub enum CacheClearTarget {
    /// Clear the active instance's cache
    Active,
    /// Clear every instance's cache
    All,
    /// Clear the named instance's cache
    Alias(String),
}

impl ReplCommand {
    pub fn parse(input: &str) -> Self {
        let trimmed = input.trim();
        let parts: Vec<&str> = trimmed.splitn(3, char::is_whitespace).collect();
        let parts: Vec<&str> = parts.iter().map(|s| s.trim()).filter(|s| !s.is_empty()).collect();

        match parts.first().copied() {
            Some("get_escrow") | Some("get-escrow") => ReplCommand::GetEscrow,
            Some("get_version") | Some("get-version") => ReplCommand::GetVersion,
            Some("is_dispute_paused") | Some("is-dispute-paused") => ReplCommand::IsDisputePaused,
            Some("get_attestation_log") | Some("get-attestation-log") => {
                ReplCommand::GetAttestationLog
            }
            Some("export_state") | Some("export-state") => ReplCommand::ExportState,

            Some("instances") | Some("list") => ReplCommand::Instances,

            Some("switch") => {
                match parts.get(1) {
                    Some(alias) if !alias.is_empty() => ReplCommand::Switch(alias.to_string()),
                    _ => ReplCommand::Unknown("switch requires an alias argument".to_string()),
                }
            }

            Some("cache") => {
                match parts.get(1).copied() {
                    Some("status") => ReplCommand::CacheStatus,
                    Some("clear") => {
                        match parts.get(2).copied() {
                            None | Some("") => ReplCommand::CacheClear(CacheClearTarget::Active),
                            Some("all") => ReplCommand::CacheClear(CacheClearTarget::All),
                            Some(alias) => ReplCommand::CacheClear(CacheClearTarget::Alias(alias.to_string())),
                        }
                    }
                    _ => ReplCommand::Unknown(
                        "cache requires a subcommand: status, clear, clear all, clear <alias>"
                            .to_string(),
                    ),
                }
            }

            Some("help") => {
                let topic = parts.get(1).map(|s| s.to_string());
                ReplCommand::Help { topic }
            }
            Some("quit") | Some("exit") => ReplCommand::Quit,
            Some(cmd) if !cmd.is_empty() => ReplCommand::Unknown(cmd.to_string()),
            _ => ReplCommand::Unknown(String::new()),
        }
    }
}

// ── REPL context ──────────────────────────────────────────────────────────────

/// Top-level REPL context holding the session and network settings.
pub struct ReplContext {
    pub network: String,
    pub rpc_url: String,
    pub session: Session,
}

impl ReplContext {
    pub(crate) fn new(args: &Args) -> Result<Self, String> {
        let network = Network::parse(&args.network)?;
        let rpc_url = args
            .rpc_url
            .clone()
            .unwrap_or_else(|| network.rpc_url().to_string());

        let session = Self::build_session(args)?;

        Ok(Self {
            network: network.as_str().to_string(),
            rpc_url,
            session,
        })
    }

    fn build_session(args: &Args) -> Result<Session, String> {
        // Priority 1: --contracts flag
        if let Some(spec) = &args.contracts {
            let instances = Session::parse_contracts_spec(spec)?;
            return Session::new(instances).map_err(|e| e.to_string());
        }

        // Priority 2: ESCROW_CONTRACTS env var
        if let Ok(spec) = std::env::var("ESCROW_CONTRACTS") {
            if !spec.trim().is_empty() {
                let instances = Session::parse_contracts_spec(&spec)?;
                return Session::new(instances).map_err(|e| e.to_string());
            }
        }

        // Priority 3: --contract flag
        if let Some(id) = &args.contract {
            let inst = ContractInstance::new("default", id.as_str());
            return Session::new(vec![inst]).map_err(|e| e.to_string());
        }

        // Fallback: mock mode
        Ok(Session::mock())
    }

    /// Execute a parsed REPL command against the current session state.
    ///
    /// Returns `Ok(json_string)` on success or `Err(message)` on failure.
    /// The sentinel error `"QUIT"` signals the main loop to exit.
    pub async fn execute(&mut self, cmd: ReplCommand) -> Result<String, String> {
        match cmd {
            ReplCommand::GetEscrow => self.exec_read("get_escrow", Self::mock_get_escrow).await,
            ReplCommand::GetVersion => self.exec_read("get_version", Self::mock_get_version).await,
            ReplCommand::IsDisputePaused => {
                self.exec_read("is_dispute_paused", Self::mock_is_dispute_paused).await
            }
            ReplCommand::GetAttestationLog => {
                self.exec_read("get_attestation_log", Self::mock_get_attestation_log).await
            }
            ReplCommand::ExportState => {
                self.exec_read("export_state", Self::mock_export_state).await
            }

            ReplCommand::Instances => Ok(self.cmd_instances()),
            ReplCommand::Switch(alias) => self.cmd_switch(&alias),
            ReplCommand::CacheStatus => Ok(self.cmd_cache_status()),
            ReplCommand::CacheClear(target) => self.cmd_cache_clear(target),

            ReplCommand::Help { topic } => Ok(Self::cmd_help(topic)),
            ReplCommand::Quit => Err("QUIT".to_string()),
            ReplCommand::Unknown(msg) if msg.is_empty() => Ok(String::new()),
            ReplCommand::Unknown(msg) => Err(format!(
                "Unknown command: '{}'. Type 'help' for available commands.",
                msg
            )),
        }
    }

    // ── Generic read-command executor ──────────────────────────────────────

    /// Execute a read command, consulting and populating the per-instance cache.
    ///
    /// `mock_fn` produces the mock payload when in mock mode.  When a live
    /// contract is configured the function falls through to the not-yet-
    /// integrated RPC path.
    async fn exec_read(
        &mut self,
        command: &str,
        mock_fn: fn() -> Value,
    ) -> Result<String, String> {
        // Check cache first
        let cached_value = self.session.active_instance().cache_get(command).map(|s| s.to_string());
        if let Some(cached) = cached_value {
            let inst = self.session.active_instance();
            let envelope = Self::wrap_response(
                serde_json::from_str(&cached).unwrap_or(json!(null)),
                inst,
                &self.network,
                true,
            );
            return Ok(serde_json::to_string_pretty(&envelope).unwrap());
        }

        // Produce a fresh result
        let inst = self.session.active_instance();
        if inst.mock_mode {
            let data = mock_fn();
            let envelope = Self::wrap_response(data.clone(), inst, &self.network, false);
            let json_str = serde_json::to_string_pretty(&envelope).unwrap();
            // Store just the data portion in cache (re-wrap on retrieval)
            let data_str = serde_json::to_string(&data).unwrap();
            self.session.active_instance_mut().cache_put(command, data_str);
            Ok(json_str)
        } else {
            Err(format!(
                "{} not connected to live RPC yet. Use --rpc-url to override.",
                command
            ))
        }
    }

    // ── Response envelope ──────────────────────────────────────────────────

    /// Wrap a command result in the standard metadata envelope.
    ///
    /// ```json
    /// {
    ///   "_meta": { "instance": "...", "contract": "...", "network": "...", "cached": false },
    ///   "data": { ... }
    /// }
    /// ```
    fn wrap_response(
        data: Value,
        inst: &ContractInstance,
        network: &str,
        cached: bool,
    ) -> Value {
        json!({
            "_meta": {
                "instance": inst.alias,
                "contract": if inst.mock_mode { serde_json::Value::Null } else { json!(inst.contract_id) },
                "network": network,
                "cached": cached,
            },
            "data": data,
        })
    }

    // ── Session management commands ────────────────────────────────────────

    fn cmd_instances(&self) -> String {
        let list = self.session.list_instances();
        let entries: Vec<Value> = list
            .iter()
            .map(|(active, inst)| {
                json!({
                    "alias": inst.alias,
                    "contract": if inst.mock_mode { serde_json::Value::Null } else { json!(inst.contract_id) },
                    "mock_mode": inst.mock_mode,
                    "active": active,
                    "cached_commands": inst.cache.keys().collect::<Vec<_>>(),
                })
            })
            .collect();
        let out = json!({
            "_meta": { "network": self.network },
            "instances": entries,
        });
        serde_json::to_string_pretty(&out).unwrap()
    }

    fn cmd_switch(&mut self, alias: &str) -> Result<String, String> {
        // Collect the error info before the mutable borrow so the immutable
        // read of `list_instances` doesn't overlap with the `switch` call.
        let known_aliases: Vec<String> = self
            .session
            .list_instances()
            .into_iter()
            .map(|(_, i)| i.alias.clone())
            .collect();

        self.session.switch(alias).map_err(|e| match e {
            SessionError::UnknownAlias(ref bad) => format!(
                "Unknown instance alias '{}'. Registered aliases: {}. Use 'instances' to list all.",
                bad,
                known_aliases.join(", ")
            ),
            other => other.to_string(),
        })?;

        let inst = self.session.active_instance();
        let out = json!({
            "_meta": {
                "instance": inst.alias,
                "contract": if inst.mock_mode { serde_json::Value::Null } else { json!(inst.contract_id) },
                "network": self.network,
            },
            "switched_to": inst.alias,
        });
        Ok(serde_json::to_string_pretty(&out).unwrap())
    }

    fn cmd_cache_status(&self) -> String {
        let entries: Vec<Value> = self
            .session
            .cache_status()
            .into_iter()
            .map(|e| {
                json!({
                    "alias": e.alias,
                    "active": e.active,
                    "cached_commands": e.cached_commands,
                })
            })
            .collect();
        let out = json!({ "cache": entries });
        serde_json::to_string_pretty(&out).unwrap()
    }

    fn cmd_cache_clear(&mut self, target: CacheClearTarget) -> Result<String, String> {
        match target {
            CacheClearTarget::Active => {
                let alias = self.session.active_alias().to_string();
                self.session.active_instance_mut().cache_clear();
                let out = json!({ "cache_cleared": alias });
                Ok(serde_json::to_string_pretty(&out).unwrap())
            }
            CacheClearTarget::All => {
                self.session.cache_clear_all();
                let out = json!({ "cache_cleared": "all" });
                Ok(serde_json::to_string_pretty(&out).unwrap())
            }
            CacheClearTarget::Alias(alias) => {
                let known_aliases: Vec<String> = self
                    .session
                    .list_instances()
                    .into_iter()
                    .map(|(_, i)| i.alias.clone())
                    .collect();
                self.session
                    .cache_clear_alias(&alias)
                    .map_err(|e| Self::format_session_error_alias(e, &known_aliases))?;
                let out = json!({ "cache_cleared": alias });
                Ok(serde_json::to_string_pretty(&out).unwrap())
            }
        }
    }

    // ── Error formatting ───────────────────────────────────────────────────

    fn format_session_error_alias(err: SessionError, known_aliases: &[String]) -> String {
        match &err {
            SessionError::UnknownAlias(alias) => format!(
                "Unknown instance alias '{}'. Registered aliases: {}. Use 'instances' to list all.",
                alias,
                known_aliases.join(", ")
            ),
            other => other.to_string(),
        }
    }

    // ── Mock data producers ────────────────────────────────────────────────

    fn mock_get_escrow() -> Value {
        json!({
            "invoice_id": "INV_DEMO_001",
            "admin": "GADMIN...",
            "sme_address": "GASME...",
            "amount": 100_000_000i64,
            "funded_amount": 95_000_000i64,
            "yield_bps": 500i64,
            "status": 1,
            "status_label": "funded",
            "maturity": 1700000000u64,
            "created_at": 1690000000u64,
            "updated_at": 1690001000u64,
        })
    }

    fn mock_get_version() -> Value {
        json!({
            "schema_version": 7u32,
            "contract_version": "0.1.0",
            "build_timestamp": "2026-08-29T09:15:05Z",
        })
    }

    fn mock_is_dispute_paused() -> Value {
        json!({
            "is_paused": false,
            "pause_reason": null,
            "pause_ticket_id": null,
            "paused_at": null,
            "resumes_at": null,
        })
    }

    fn mock_get_attestation_log() -> Value {
        json!([])
    }

    fn mock_export_state() -> Value {
        json!({
            "schema_version": 7u32,
            "escrow": {
                "invoice_id": "INV_DEMO_001",
                "admin": "GADMIN...",
                "sme_address": "GASME...",
                "amount": 100_000_000i64,
                "funded_amount": 95_000_000i64,
                "yield_bps": 500i64,
                "status": 1,
            },
            "funding_token": "TOKEN...",
            "treasury": "GTREASURY...",
            "legal_hold": false,
            "unique_funder_count": 42u32,
            "funding_close_snapshot": {
                "total_principal": 95_000_000i64,
                "target": 100_000_000i64,
                "closed_at": 1690001000u64,
                "closed_ledger": 12345u32,
            },
        })
    }

    // ── Help text ──────────────────────────────────────────────────────────

    fn cmd_help(topic: Option<String>) -> String {
        match topic.as_deref() {
            Some("get_escrow") => "\
get_escrow — Fetch the current escrow state
  Returns: InvoiceEscrow fields (invoice_id, admin, sme_address, amount, \
funded_amount, yield_bps, status, maturity, timestamps)
  Cached:  yes — use 'cache clear' after on-chain state changes
  Example: get_escrow"
                .to_string(),
            Some("get_version") => "\
get_version — Fetch the contract schema version
  Returns: schema_version, contract_version, build_timestamp
  Cached:  yes
  Example: get_version"
                .to_string(),
            Some("is_dispute_paused") => "\
is_dispute_paused — Check if a dispute pause is active
  Returns: is_paused, pause_reason, pause_ticket_id, paused_at, resumes_at
  Cached:  yes — use 'cache clear' after pause/resume operations
  Example: is_dispute_paused"
                .to_string(),
            Some("get_attestation_log") => "\
get_attestation_log — Fetch attestation digests in insertion order
  Returns: JSON array of 32-byte digests encoded as hex
  Cached:  yes
  Example: get_attestation_log"
                .to_string(),
            Some("export_state") => "\
export_state — Export the complete state snapshot
  Returns: schema_version, escrow, funding_token, treasury, legal_hold, \
unique_funder_count, funding_close_snapshot
  Cached:  yes
  Example: export_state"
                .to_string(),
            Some("instances") | Some("list") => "\
instances — List all registered contract instances
  Shows each alias, contract ID, mock mode flag, active marker, \
and which commands are cached.
  Example: instances"
                .to_string(),
            Some("switch") => "\
switch <alias> — Make a named instance the active target
  All subsequent read commands operate on that instance.
  The prompt updates to reflect the new active alias.
  Example: switch inv2"
                .to_string(),
            Some("cache") => "\
cache status         — Show cached commands for every instance
cache clear          — Clear the active instance's cache
cache clear all      — Clear every instance's cache
cache clear <alias>  — Clear a named instance's cache

Cache entries reflect the state at the time of the last read.
They are not automatically invalidated when on-chain state changes.
Always run 'cache clear' after any mutating operation (fund, settle,
set_legal_hold, pause_dispute, etc.) before re-reading."
                .to_string(),
            Some(t) => format!("No help available for '{}'", t),
            None => "\
Available commands:

  Read (target: active instance)
    get_escrow          — Current escrow state
    get_version         — Schema version
    is_dispute_paused   — Dispute pause status
    get_attestation_log — Attestation digest list
    export_state        — Full state snapshot

  Session management
    instances           — List all registered instances
    switch <alias>      — Switch the active instance
    cache status        — Show per-instance cache state
    cache clear         — Clear active instance cache
    cache clear all     — Clear all instance caches
    cache clear <alias> — Clear a specific instance cache

  General
    help [command]      — Detailed help for a command
    quit / exit         — Exit the REPL

  Prompt format: escrow[alias@network]>
  JSON output includes _meta.instance, _meta.contract, _meta.cached"
                .to_string(),
        }
    }
}

// ── Entry point ───────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() {
    let args = Args::parse();

    let mut ctx = match ReplContext::new(&args) {
        Ok(ctx) => ctx,
        Err(err) => {
            eprintln!("Error: {}", err);
            std::process::exit(2);
        }
    };

    // Print startup banner
    println!("escrow-repl — network: {}", ctx.network);
    println!("RPC endpoint: {}", ctx.rpc_url);
    {
        let inst = ctx.session.active_instance();
        if inst.mock_mode {
            println!("Active instance: {} (mock/demo mode — no --contract supplied)", inst.alias);
        } else {
            println!("Active instance: {} → {}", inst.alias, inst.contract_id);
        }
    }
    let instance_count = ctx.session.list_instances().len();
    if instance_count > 1 {
        println!(
            "{} instances loaded. Use 'instances' to list, 'switch <alias>' to change.",
            instance_count
        );
    }
    println!("Type 'help' for available commands, 'quit' to exit.\n");

    let mut rl = match DefaultEditor::new() {
        Ok(rl) => rl,
        Err(err) => {
            eprintln!("Failed to initialize REPL: {}", err);
            std::process::exit(1);
        }
    };

    loop {
        let prompt = ctx.session.prompt(&ctx.network);
        match rl.readline(&prompt) {
            Ok(line) => {
                let _ = rl.add_history_entry(line.as_str());
                let cmd = ReplCommand::parse(&line);
                match ctx.execute(cmd).await {
                    Ok(output) if output.is_empty() => {}
                    Ok(output) => println!("{}", output),
                    Err(err) if err == "QUIT" => break,
                    Err(err) => eprintln!("Error: {}", err),
                }
            }
            Err(_) => break,
        }
    }
}
