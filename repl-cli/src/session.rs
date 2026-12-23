//! Session state for the escrow REPL.
//!
//! A session holds one or more named contract instances. The active instance
//! is the target of all read commands. Operators switch the active instance
//! with the `switch` command without restarting the process.
//!
//! # Cache semantics
//!
//! Each instance has an in-memory read cache keyed by command name. Cache
//! entries are written on the first successful read and evicted explicitly
//! via `cache clear`. There is no time-based expiry: entries reflect the
//! state at the moment of the last read and may be stale if the on-chain
//! state has changed since then. Callers should use `cache clear` after any
//! operation that mutates escrow state, or when staleness is a concern.
//!
//! # Loading instances
//!
//! Instances are loaded from, in priority order:
//!   1. `--contracts alias1:ID1,alias2:ID2` CLI flag
//!   2. `ESCROW_CONTRACTS=alias1:ID1,alias2:ID2` environment variable
//!   3. `--contract ID` CLI flag (registered as alias `default`)
//!
//! If none of the above are provided the session starts with a single
//! `default` instance in mock mode (no contract ID).

use std::collections::{BTreeMap, HashMap};

/// A single contract instance within the session.
#[derive(Debug, Clone)]
pub struct ContractInstance {
    /// Alias used to reference this instance in commands.
    pub alias: String,
    /// Soroban contract address, or empty string for mock mode.
    pub contract_id: String,
    /// Whether this instance has a real contract ID.
    pub mock_mode: bool,
    /// Per-command read cache.  Key is command name; value is the last
    /// successful JSON response string for that command.
    pub cache: HashMap<String, String>,
}

impl ContractInstance {
    /// Create an instance with a real contract ID.
    pub fn new(alias: impl Into<String>, contract_id: impl Into<String>) -> Self {
        let contract_id = contract_id.into();
        let mock_mode = contract_id.is_empty();
        Self {
            alias: alias.into(),
            contract_id,
            mock_mode,
            cache: HashMap::new(),
        }
    }

    /// Create a mock instance (no real contract).
    pub fn mock(alias: impl Into<String>) -> Self {
        Self {
            alias: alias.into(),
            contract_id: String::new(),
            mock_mode: true,
            cache: HashMap::new(),
        }
    }

    /// Store a successful read result in the cache.
    pub fn cache_put(&mut self, command: impl Into<String>, value: impl Into<String>) {
        self.cache.insert(command.into(), value.into());
    }

    /// Retrieve a cached read result, if present.
    pub fn cache_get(&self, command: &str) -> Option<&str> {
        self.cache.get(command).map(|s| s.as_str())
    }

    /// Remove all cached entries for this instance.
    pub fn cache_clear(&mut self) {
        self.cache.clear();
    }

    /// Remove a specific command from the cache.
    pub fn cache_clear_command(&mut self, command: &str) {
        self.cache.remove(command);
    }

    /// A short summary string for the `instances` command.
    pub fn summary(&self) -> String {
        if self.mock_mode {
            format!("{} [mock]", self.alias)
        } else {
            format!("{} → {}", self.alias, self.contract_id)
        }
    }
}

/// Session holds all loaded instances and tracks the active one.
///
/// Instances are stored in insertion order (via `BTreeMap` on alias for
/// deterministic display) and are referenced by their string alias.
#[derive(Debug)]
pub struct Session {
    /// Registered instances, keyed by alias.
    instances: BTreeMap<String, ContractInstance>,
    /// Alias of the currently active instance.
    active: String,
}

/// Errors that session operations can return.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum SessionError {
    /// No instance with this alias is registered.
    UnknownAlias(String),
    /// The active instance has no contract ID (mock mode), and a live-only
    /// operation was requested.
    MockModeOnly,
    /// The session was constructed with zero instances, which is not allowed.
    EmptySession,
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SessionError::UnknownAlias(alias) => write!(
                f,
                "No instance with alias '{}'. Use 'instances' to list registered contracts.",
                alias
            ),
            SessionError::MockModeOnly => {
                write!(f, "No contract ID loaded. Supply --contract <ID> to connect to a live contract.")
            }
            SessionError::EmptySession => {
                write!(f, "Session has no instances. Supply at least one contract ID via --contract or ESCROW_CONTRACTS.")
            }
        }
    }
}

impl Session {
    /// Create a session from a list of instances.  The first instance becomes
    /// the active one.  Returns `Err(SessionError::EmptySession)` if the list
    /// is empty.
    pub fn new(instances: Vec<ContractInstance>) -> Result<Self, SessionError> {
        if instances.is_empty() {
            return Err(SessionError::EmptySession);
        }
        let active = instances[0].alias.clone();
        let map: BTreeMap<String, ContractInstance> = instances
            .into_iter()
            .map(|i| (i.alias.clone(), i))
            .collect();
        Ok(Self {
            instances: map,
            active,
        })
    }

    /// Create a session with a single mock instance (demo mode).
    pub fn mock() -> Self {
        let inst = ContractInstance::mock("default");
        let active = inst.alias.clone();
        let mut instances = BTreeMap::new();
        instances.insert(active.clone(), inst);
        Self { instances, active }
    }

    /// Parse instance definitions from a comma-separated `alias:CONTRACT_ID`
    /// string.  Returns an error message if any entry is malformed.
    ///
    /// # Format
    /// ```text
    /// alias1:CCONTRACT_ID_1,alias2:CCONTRACT_ID_2
    /// ```
    pub fn parse_contracts_spec(spec: &str) -> Result<Vec<ContractInstance>, String> {
        let mut instances = Vec::new();
        for entry in spec.split(',') {
            let entry = entry.trim();
            if entry.is_empty() {
                continue;
            }
            // Allow exactly one colon separating alias from contract ID.
            let colon = entry.find(':').ok_or_else(|| {
                format!(
                    "Malformed entry '{}' in contracts spec. Expected format: alias:CONTRACT_ID",
                    entry
                )
            })?;
            let alias = entry[..colon].trim().to_string();
            let contract_id = entry[colon + 1..].trim().to_string();
            if alias.is_empty() {
                return Err(format!("Empty alias in contracts spec entry '{}'", entry));
            }
            if contract_id.is_empty() {
                return Err(format!(
                    "Empty contract ID for alias '{}' in contracts spec",
                    alias
                ));
            }
            instances.push(ContractInstance::new(alias, contract_id));
        }
        if instances.is_empty() {
            return Err("Contracts spec produced no instances after parsing".to_string());
        }
        Ok(instances)
    }

    // ── Active instance access ─────────────────────────────────────────────

    /// Alias of the currently active instance.
    pub fn active_alias(&self) -> &str {
        &self.active
    }

    /// Read-only reference to the active instance.
    pub fn active_instance(&self) -> &ContractInstance {
        // Safety: `active` is always kept in sync with `instances`.
        self.instances.get(&self.active).expect("active alias always present")
    }

    /// Mutable reference to the active instance.
    pub fn active_instance_mut(&mut self) -> &mut ContractInstance {
        self.instances.get_mut(&self.active).expect("active alias always present")
    }

    // ── Switching ─────────────────────────────────────────────────────────

    /// Switch the active instance to `alias`.  Returns the new active alias
    /// on success, or `SessionError::UnknownAlias` if the alias is not found.
    pub fn switch(&mut self, alias: &str) -> Result<&str, SessionError> {
        if !self.instances.contains_key(alias) {
            return Err(SessionError::UnknownAlias(alias.to_string()));
        }
        self.active = alias.to_string();
        Ok(&self.active)
    }

    // ── Listing ───────────────────────────────────────────────────────────

    /// All registered instances in alias order, with the active one marked.
    pub fn list_instances(&self) -> Vec<(bool, &ContractInstance)> {
        self.instances
            .values()
            .map(|inst| (inst.alias == self.active, inst))
            .collect()
    }

    // ── Cache operations ──────────────────────────────────────────────────

    /// Clear the cache for a specific alias.
    pub fn cache_clear_alias(&mut self, alias: &str) -> Result<(), SessionError> {
        self.instances
            .get_mut(alias)
            .ok_or_else(|| SessionError::UnknownAlias(alias.to_string()))
            .map(|inst| inst.cache_clear())
    }

    /// Clear the cache for all instances.
    pub fn cache_clear_all(&mut self) {
        for inst in self.instances.values_mut() {
            inst.cache_clear();
        }
    }

    /// Return a snapshot of cache keys and entry count per instance for display.
    pub fn cache_status(&self) -> Vec<CacheStatusEntry> {
        self.instances
            .values()
            .map(|inst| CacheStatusEntry {
                alias: inst.alias.clone(),
                active: inst.alias == self.active,
                cached_commands: inst.cache.keys().cloned().collect(),
            })
            .collect()
    }

    // ── Prompt string ─────────────────────────────────────────────────────

    /// Build the prompt string for the given network name.
    ///
    /// Format: `escrow[alias@network]> `
    pub fn prompt(&self, network: &str) -> String {
        format!("escrow[{}@{}]> ", self.active, network)
    }
}

/// One row in the cache status output.
#[derive(Debug)]
pub struct CacheStatusEntry {
    pub alias: String,
    pub active: bool,
    pub cached_commands: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_instance(alias: &str, contract_id: &str) -> ContractInstance {
        ContractInstance::new(alias, contract_id)
    }

    // ── Construction ──────────────────────────────────────────────────────

    #[test]
    fn empty_session_is_rejected() {
        let err = Session::new(vec![]).unwrap_err();
        assert_eq!(err, SessionError::EmptySession);
    }

    #[test]
    fn single_instance_session_active_is_first() {
        let s = Session::new(vec![make_instance("alpha", "CABC")]).unwrap();
        assert_eq!(s.active_alias(), "alpha");
    }

    #[test]
    fn first_instance_becomes_active() {
        let s = Session::new(vec![
            make_instance("alpha", "CABC"),
            make_instance("beta", "CDEF"),
        ])
        .unwrap();
        assert_eq!(s.active_alias(), "alpha");
    }

    // ── Switching ─────────────────────────────────────────────────────────

    #[test]
    fn switch_to_valid_alias_succeeds() {
        let mut s = Session::new(vec![
            make_instance("alpha", "CABC"),
            make_instance("beta", "CDEF"),
        ])
        .unwrap();
        s.switch("beta").unwrap();
        assert_eq!(s.active_alias(), "beta");
    }

    #[test]
    fn switch_to_unknown_alias_returns_error() {
        let mut s = Session::new(vec![make_instance("alpha", "CABC")]).unwrap();
        let err = s.switch("nonexistent").unwrap_err();
        assert_eq!(err, SessionError::UnknownAlias("nonexistent".to_string()));
    }

    #[test]
    fn switch_to_same_alias_is_idempotent() {
        let mut s = Session::new(vec![make_instance("alpha", "CABC")]).unwrap();
        s.switch("alpha").unwrap();
        assert_eq!(s.active_alias(), "alpha");
    }

    #[test]
    fn switch_round_trip_preserves_cache() {
        let mut s = Session::new(vec![
            make_instance("alpha", "CABC"),
            make_instance("beta", "CDEF"),
        ])
        .unwrap();
        // Populate alpha cache
        s.active_instance_mut().cache_put("get_escrow", r#"{"data":"alpha"}"#);
        // Switch to beta, write different cache entry
        s.switch("beta").unwrap();
        s.active_instance_mut().cache_put("get_escrow", r#"{"data":"beta"}"#);
        // Switch back to alpha — cache must still hold alpha's value
        s.switch("alpha").unwrap();
        let cached = s.active_instance().cache_get("get_escrow").unwrap();
        assert_eq!(cached, r#"{"data":"alpha"}"#);
    }

    // ── Cache invalidation ────────────────────────────────────────────────

    #[test]
    fn cache_clear_active_instance_removes_entries() {
        let mut s = Session::new(vec![make_instance("alpha", "CABC")]).unwrap();
        s.active_instance_mut().cache_put("get_escrow", "{}");
        s.active_instance_mut().cache_clear();
        assert!(s.active_instance().cache_get("get_escrow").is_none());
    }

    #[test]
    fn cache_clear_all_removes_all_instance_caches() {
        let mut s = Session::new(vec![
            make_instance("alpha", "CABC"),
            make_instance("beta", "CDEF"),
        ])
        .unwrap();
        s.active_instance_mut().cache_put("get_escrow", "{}");
        s.switch("beta").unwrap();
        s.active_instance_mut().cache_put("get_version", "{}");

        s.cache_clear_all();

        s.switch("alpha").unwrap();
        assert!(s.active_instance().cache_get("get_escrow").is_none());
        s.switch("beta").unwrap();
        assert!(s.active_instance().cache_get("get_version").is_none());
    }

    #[test]
    fn cache_clear_alias_clears_named_instance_only() {
        let mut s = Session::new(vec![
            make_instance("alpha", "CABC"),
            make_instance("beta", "CDEF"),
        ])
        .unwrap();
        s.active_instance_mut().cache_put("get_escrow", "{}");
        s.switch("beta").unwrap();
        s.active_instance_mut().cache_put("get_escrow", "{}");

        // Clear only alpha
        s.cache_clear_alias("alpha").unwrap();

        // Beta cache untouched
        assert!(s.active_instance().cache_get("get_escrow").is_some());
        // Alpha cache cleared
        s.switch("alpha").unwrap();
        assert!(s.active_instance().cache_get("get_escrow").is_none());
    }

    #[test]
    fn cache_clear_unknown_alias_returns_error() {
        let mut s = Session::new(vec![make_instance("alpha", "CABC")]).unwrap();
        let err = s.cache_clear_alias("ghost").unwrap_err();
        assert_eq!(err, SessionError::UnknownAlias("ghost".to_string()));
    }

    // ── Invalid contract IDs ──────────────────────────────────────────────

    #[test]
    fn instance_with_empty_contract_id_is_mock_mode() {
        let inst = ContractInstance::new("x", "");
        assert!(inst.mock_mode);
    }

    #[test]
    fn instance_with_nonempty_contract_id_is_not_mock() {
        let inst = ContractInstance::new("x", "CABC");
        assert!(!inst.mock_mode);
    }

    // ── Parse contracts spec ──────────────────────────────────────────────

    #[test]
    fn parse_valid_spec_produces_instances() {
        let instances = Session::parse_contracts_spec("inv1:CABC,inv2:CDEF").unwrap();
        assert_eq!(instances.len(), 2);
        assert_eq!(instances[0].alias, "inv1");
        assert_eq!(instances[0].contract_id, "CABC");
        assert_eq!(instances[1].alias, "inv2");
        assert_eq!(instances[1].contract_id, "CDEF");
    }

    #[test]
    fn parse_spec_with_spaces_is_trimmed() {
        let instances = Session::parse_contracts_spec("  inv1 : CABC , inv2 : CDEF  ").unwrap();
        assert_eq!(instances[0].alias, "inv1");
        assert_eq!(instances[0].contract_id, "CABC");
    }

    #[test]
    fn parse_spec_missing_colon_errors() {
        let err = Session::parse_contracts_spec("nocoalonhere").unwrap_err();
        assert!(err.contains("Malformed entry"), "got: {}", err);
    }

    #[test]
    fn parse_spec_empty_alias_errors() {
        let err = Session::parse_contracts_spec(":CDEF").unwrap_err();
        assert!(err.contains("Empty alias"), "got: {}", err);
    }

    #[test]
    fn parse_spec_empty_contract_id_errors() {
        let err = Session::parse_contracts_spec("inv1:").unwrap_err();
        assert!(err.contains("Empty contract ID"), "got: {}", err);
    }

    #[test]
    fn parse_empty_spec_errors() {
        let err = Session::parse_contracts_spec("   ").unwrap_err();
        assert!(err.contains("no instances"), "got: {}", err);
    }

    #[test]
    fn parse_single_entry_spec() {
        let instances = Session::parse_contracts_spec("only:CXYZ").unwrap();
        assert_eq!(instances.len(), 1);
        assert_eq!(instances[0].alias, "only");
    }

    // ── Prompt ───────────────────────────────────────────────────────────

    #[test]
    fn prompt_includes_alias_and_network() {
        let s = Session::new(vec![make_instance("alpha", "CABC")]).unwrap();
        assert_eq!(s.prompt("testnet"), "escrow[alpha@testnet]> ");
    }

    #[test]
    fn prompt_updates_after_switch() {
        let mut s = Session::new(vec![
            make_instance("alpha", "CABC"),
            make_instance("beta", "CDEF"),
        ])
        .unwrap();
        s.switch("beta").unwrap();
        assert_eq!(s.prompt("local"), "escrow[beta@local]> ");
    }

    // ── List instances ────────────────────────────────────────────────────

    #[test]
    fn list_instances_marks_active() {
        let mut s = Session::new(vec![
            make_instance("alpha", "CABC"),
            make_instance("beta", "CDEF"),
        ])
        .unwrap();
        s.switch("beta").unwrap();
        let list = s.list_instances();
        let active: Vec<_> = list.iter().filter(|(active, _)| *active).collect();
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].1.alias, "beta");
    }

    #[test]
    fn list_instances_always_contains_all() {
        let s = Session::new(vec![
            make_instance("a", "C1"),
            make_instance("b", "C2"),
            make_instance("c", "C3"),
        ])
        .unwrap();
        assert_eq!(s.list_instances().len(), 3);
    }
}
