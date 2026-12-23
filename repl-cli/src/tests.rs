//! Integration-level tests for the REPL session, command parsing, and
//! command execution semantics.
//!
//! Tests in `session.rs` cover the `Session` / `ContractInstance` unit
//! behaviour.  This file tests the `ReplContext` layer: how commands reach
//! the session, how the JSON output is shaped, and how errors surface.

use crate::{
    CacheClearTarget, ReplCommand, ReplContext,
    session::{ContractInstance, Session},
};
use serde_json::Value;

// ── Helpers ───────────────────────────────────────────────────────────────────

fn ctx_mock() -> ReplContext {
    ReplContext {
        network: "testnet".to_string(),
        rpc_url: "https://soroban-testnet.stellar.org".to_string(),
        session: Session::mock(),
    }
}

fn ctx_two_instances(alias_a: &str, id_a: &str, alias_b: &str, id_b: &str) -> ReplContext {
    let instances = vec![
        ContractInstance::new(alias_a, id_a),
        ContractInstance::new(alias_b, id_b),
    ];
    ReplContext {
        network: "testnet".to_string(),
        rpc_url: "https://soroban-testnet.stellar.org".to_string(),
        session: Session::new(instances).unwrap(),
    }
}

fn json_output(output: &str) -> Value {
    serde_json::from_str(output).expect("output must be valid JSON")
}

// ── Command parsing ───────────────────────────────────────────────────────────

#[test]
fn parse_switch_with_alias() {
    assert_eq!(
        ReplCommand::parse("switch inv2"),
        ReplCommand::Switch("inv2".to_string())
    );
}

#[test]
fn parse_switch_no_alias_is_unknown() {
    match ReplCommand::parse("switch") {
        ReplCommand::Unknown(_) => {}
        other => panic!("expected Unknown, got {:?}", other),
    }
}

#[test]
fn parse_instances() {
    assert_eq!(ReplCommand::parse("instances"), ReplCommand::Instances);
    assert_eq!(ReplCommand::parse("list"), ReplCommand::Instances);
}

#[test]
fn parse_cache_status() {
    assert_eq!(ReplCommand::parse("cache status"), ReplCommand::CacheStatus);
}

#[test]
fn parse_cache_clear_active() {
    assert_eq!(
        ReplCommand::parse("cache clear"),
        ReplCommand::CacheClear(CacheClearTarget::Active)
    );
}

#[test]
fn parse_cache_clear_all() {
    assert_eq!(
        ReplCommand::parse("cache clear all"),
        ReplCommand::CacheClear(CacheClearTarget::All)
    );
}

#[test]
fn parse_cache_clear_named_alias() {
    assert_eq!(
        ReplCommand::parse("cache clear inv1"),
        ReplCommand::CacheClear(CacheClearTarget::Alias("inv1".to_string()))
    );
}

#[test]
fn parse_cache_no_subcommand_is_unknown() {
    match ReplCommand::parse("cache") {
        ReplCommand::Unknown(_) => {}
        other => panic!("expected Unknown, got {:?}", other),
    }
}

#[test]
fn parse_empty_line_is_silent() {
    assert_eq!(ReplCommand::parse("   "), ReplCommand::Unknown(String::new()));
}

#[test]
fn parse_quit() {
    assert_eq!(ReplCommand::parse("quit"), ReplCommand::Quit);
    assert_eq!(ReplCommand::parse("exit"), ReplCommand::Quit);
}

#[test]
fn parse_all_read_commands() {
    assert_eq!(ReplCommand::parse("get_escrow"), ReplCommand::GetEscrow);
    assert_eq!(ReplCommand::parse("get-escrow"), ReplCommand::GetEscrow);
    assert_eq!(ReplCommand::parse("get_version"), ReplCommand::GetVersion);
    assert_eq!(ReplCommand::parse("is_dispute_paused"), ReplCommand::IsDisputePaused);
    assert_eq!(ReplCommand::parse("get_attestation_log"), ReplCommand::GetAttestationLog);
    assert_eq!(ReplCommand::parse("export_state"), ReplCommand::ExportState);
}

// ── Switching semantics ───────────────────────────────────────────────────────

#[tokio::test]
async fn switch_changes_active_instance() {
    let mut ctx = ctx_two_instances("inv1", "CABC", "inv2", "CDEF");
    assert_eq!(ctx.session.active_alias(), "inv1");

    let out = ctx.execute(ReplCommand::Switch("inv2".to_string())).await.unwrap();
    let v = json_output(&out);
    assert_eq!(v["switched_to"], "inv2");
    assert_eq!(ctx.session.active_alias(), "inv2");
}

#[tokio::test]
async fn switch_to_unknown_alias_returns_actionable_error() {
    let mut ctx = ctx_two_instances("inv1", "CABC", "inv2", "CDEF");
    let err = ctx
        .execute(ReplCommand::Switch("ghost".to_string()))
        .await
        .unwrap_err();
    // Error must name the bad alias and list known aliases
    assert!(err.contains("ghost"), "error should name the bad alias: {}", err);
    assert!(err.contains("inv1") || err.contains("inv2"),
        "error should list known aliases: {}", err);
}

#[tokio::test]
async fn switch_updates_prompt() {
    let mut ctx = ctx_two_instances("inv1", "CABC", "inv2", "CDEF");
    ctx.execute(ReplCommand::Switch("inv2".to_string())).await.unwrap();
    assert_eq!(ctx.session.prompt("testnet"), "escrow[inv2@testnet]> ");
}

#[tokio::test]
async fn instances_command_lists_all_with_active_marker() {
    let mut ctx = ctx_two_instances("inv1", "CABC", "inv2", "CDEF");
    ctx.execute(ReplCommand::Switch("inv2".to_string())).await.unwrap();

    let out = ctx.execute(ReplCommand::Instances).await.unwrap();
    let v = json_output(&out);
    let list = v["instances"].as_array().unwrap();
    assert_eq!(list.len(), 2);

    let active_entries: Vec<_> = list.iter().filter(|i| i["active"].as_bool().unwrap_or(false)).collect();
    assert_eq!(active_entries.len(), 1);
    assert_eq!(active_entries[0]["alias"], "inv2");
}

// ── Cache invalidation ────────────────────────────────────────────────────────

#[tokio::test]
async fn read_command_stores_result_in_cache() {
    let mut ctx = ctx_mock();
    // First call populates cache
    ctx.execute(ReplCommand::GetEscrow).await.unwrap();
    assert!(
        ctx.session.active_instance().cache_get("get_escrow").is_some(),
        "cache should hold get_escrow result after first call"
    );
}

#[tokio::test]
async fn cached_response_carries_cached_true_in_meta() {
    let mut ctx = ctx_mock();
    ctx.execute(ReplCommand::GetEscrow).await.unwrap(); // populate
    let second = ctx.execute(ReplCommand::GetEscrow).await.unwrap();
    let v = json_output(&second);
    assert_eq!(v["_meta"]["cached"], true);
}

#[tokio::test]
async fn first_response_carries_cached_false_in_meta() {
    let mut ctx = ctx_mock();
    let first = ctx.execute(ReplCommand::GetEscrow).await.unwrap();
    let v = json_output(&first);
    assert_eq!(v["_meta"]["cached"], false);
}

#[tokio::test]
async fn cache_clear_active_invalidates_cache() {
    let mut ctx = ctx_mock();
    ctx.execute(ReplCommand::GetEscrow).await.unwrap();
    ctx.execute(ReplCommand::CacheClear(CacheClearTarget::Active)).await.unwrap();
    assert!(ctx.session.active_instance().cache_get("get_escrow").is_none());
    // Next call should be a fresh read (cached: false)
    let out = ctx.execute(ReplCommand::GetEscrow).await.unwrap();
    let v = json_output(&out);
    assert_eq!(v["_meta"]["cached"], false);
}

#[tokio::test]
async fn cache_clear_all_invalidates_across_instances() {
    let mut ctx = ctx_two_instances("inv1", "CABC", "inv2", "CDEF");
    // Both instances in mock mode; populate caches
    // inv1 (mock) — populate
    // Note: instances with real contract IDs won't produce mock data,
    // so for this test we use a mock session and manually inject cache entries.
    ctx.session.active_instance_mut().cache_put("get_escrow", r#"{"x":1}"#);
    ctx.session.switch("inv2").unwrap();
    ctx.session.active_instance_mut().cache_put("get_version", r#"{"y":2}"#);

    ctx.execute(ReplCommand::CacheClear(CacheClearTarget::All)).await.unwrap();

    ctx.session.switch("inv1").unwrap();
    assert!(ctx.session.active_instance().cache_get("get_escrow").is_none());
    ctx.session.switch("inv2").unwrap();
    assert!(ctx.session.active_instance().cache_get("get_version").is_none());
}

#[tokio::test]
async fn cache_clear_named_alias_clears_only_that_instance() {
    let mut ctx = ctx_two_instances("inv1", "CABC", "inv2", "CDEF");
    ctx.session.active_instance_mut().cache_put("get_escrow", r#"{"x":1}"#);
    ctx.session.switch("inv2").unwrap();
    ctx.session.active_instance_mut().cache_put("get_escrow", r#"{"y":2}"#);
    // Switch back to inv1 as active
    ctx.session.switch("inv1").unwrap();

    // Clear only inv2 by alias
    ctx.execute(ReplCommand::CacheClear(CacheClearTarget::Alias("inv2".to_string())))
        .await
        .unwrap();

    // inv1 cache untouched
    assert!(ctx.session.active_instance().cache_get("get_escrow").is_some());
    // inv2 cache cleared
    ctx.session.switch("inv2").unwrap();
    assert!(ctx.session.active_instance().cache_get("get_escrow").is_none());
}

#[tokio::test]
async fn cache_clear_unknown_alias_errors() {
    let mut ctx = ctx_mock();
    let err = ctx
        .execute(ReplCommand::CacheClear(CacheClearTarget::Alias("ghost".to_string())))
        .await
        .unwrap_err();
    assert!(err.contains("ghost"), "error must name the bad alias: {}", err);
}

// ── Cache isolation between instances ────────────────────────────────────────

#[tokio::test]
async fn switch_reads_independent_caches() {
    let mut ctx = ctx_two_instances("inv1", "CABC", "inv2", "CDEF");

    // Manually populate caches with distinct values
    ctx.session.active_instance_mut().cache_put("get_version", r#"{"schema_version":7}"#);
    ctx.session.switch("inv2").unwrap();
    ctx.session.active_instance_mut().cache_put("get_version", r#"{"schema_version":99}"#);

    // Reading from inv2 should return inv2's cached value
    let raw = ctx.session.active_instance().cache_get("get_version").unwrap().to_string();
    let v: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(v["schema_version"], 99);

    // Switching back to inv1 returns its own cache
    ctx.session.switch("inv1").unwrap();
    let raw = ctx.session.active_instance().cache_get("get_version").unwrap().to_string();
    let v: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(v["schema_version"], 7);
}

// ── JSON metadata envelope ────────────────────────────────────────────────────

#[tokio::test]
async fn read_response_includes_meta_instance_and_network() {
    let mut ctx = ctx_mock();
    let out = ctx.execute(ReplCommand::GetEscrow).await.unwrap();
    let v = json_output(&out);
    assert!(v["_meta"]["instance"].is_string(), "_meta.instance must be a string");
    assert_eq!(v["_meta"]["network"], "testnet");
    assert!(v["data"].is_object(), "data must be an object");
}

#[tokio::test]
async fn mock_instance_has_null_contract_in_meta() {
    let mut ctx = ctx_mock();
    let out = ctx.execute(ReplCommand::GetEscrow).await.unwrap();
    let v = json_output(&out);
    assert!(v["_meta"]["contract"].is_null(), "_meta.contract should be null in mock mode");
}

#[tokio::test]
async fn live_instance_has_contract_id_in_meta() {
    // We can't call live RPC in tests, but we can verify the instances command
    // exposes the contract ID.
    let ctx = ctx_two_instances("inv1", "CABC123", "inv2", "CDEF456");
    // The instances listing should include the contract ID
    let mut ctx = ctx;
    let out = ctx.execute(ReplCommand::Instances).await.unwrap();
    let v = json_output(&out);
    let list = v["instances"].as_array().unwrap();
    let inv1 = list.iter().find(|i| i["alias"] == "inv1").unwrap();
    assert_eq!(inv1["contract"], "CABC123");
}

// ── Invalid / rotated contract IDs ───────────────────────────────────────────

#[tokio::test]
async fn live_instance_read_returns_actionable_error() {
    // A live (non-mock) instance cannot call real RPC in tests; the error
    // must include the command name and a hint to use --rpc-url.
    let inst = ContractInstance::new("live", "CABC123");
    let mut ctx = ReplContext {
        network: "testnet".to_string(),
        rpc_url: "https://soroban-testnet.stellar.org".to_string(),
        session: Session::new(vec![inst]).unwrap(),
    };
    let err = ctx.execute(ReplCommand::GetEscrow).await.unwrap_err();
    assert!(
        err.contains("get_escrow"),
        "error should name the command: {}",
        err
    );
    assert!(
        err.contains("--rpc-url") || err.contains("rpc"),
        "error should hint at RPC connection: {}",
        err
    );
}

// ── Multi-instance workflow smoke test ────────────────────────────────────────

/// Demonstrates the fund-compare workflow: read health from two escrows,
/// switch between them, compare results.
#[tokio::test]
async fn multi_instance_workflow_fund_and_compare() {
    // Both instances are mock in this demo — a real test would need live RPC.
    let instances = vec![
        ContractInstance::mock("escrow_a"),
        ContractInstance::mock("escrow_b"),
    ];
    let mut ctx = ReplContext {
        network: "local".to_string(),
        rpc_url: "http://localhost:8000".to_string(),
        session: Session::new(instances).unwrap(),
    };

    // Read health from escrow_a
    let a_out = ctx.execute(ReplCommand::GetEscrow).await.unwrap();
    let a: Value = serde_json::from_str(&a_out).unwrap();
    assert_eq!(a["_meta"]["instance"], "escrow_a");
    assert_eq!(a["_meta"]["network"], "local");

    // Switch to escrow_b and read health
    ctx.execute(ReplCommand::Switch("escrow_b".to_string())).await.unwrap();
    let b_out = ctx.execute(ReplCommand::GetEscrow).await.unwrap();
    let b: Value = serde_json::from_str(&b_out).unwrap();
    assert_eq!(b["_meta"]["instance"], "escrow_b");

    // Both should have the same mock status (funded)
    assert_eq!(a["data"]["status"], b["data"]["status"]);

    // Clear only escrow_a's cache; escrow_b's cache should remain
    ctx.execute(ReplCommand::CacheClear(CacheClearTarget::Alias("escrow_a".to_string())))
        .await
        .unwrap();
    // escrow_b is active and its cache should still be warm
    assert!(ctx.session.active_instance().cache_get("get_escrow").is_some());

    // Switch to escrow_a and confirm cache was cleared
    ctx.execute(ReplCommand::Switch("escrow_a".to_string())).await.unwrap();
    assert!(ctx.session.active_instance().cache_get("get_escrow").is_none());
}

// ── Build session from spec ───────────────────────────────────────────────────

#[test]
fn build_session_from_contracts_spec_env_fallback() {
    // Directly test parse_contracts_spec since we cannot set env in async tests
    // reliably without risk of test parallelism issues.
    let instances = Session::parse_contracts_spec("a:CAAA,b:CBBB").unwrap();
    assert_eq!(instances.len(), 2);
    assert_eq!(instances[0].alias, "a");
    assert_eq!(instances[1].alias, "b");
}

// ── Prompt format ─────────────────────────────────────────────────────────────

#[test]
fn prompt_reflects_active_alias_and_network() {
    let s = Session::new(vec![ContractInstance::new("myescrow", "CXYZ")]).unwrap();
    assert_eq!(s.prompt("mainnet"), "escrow[myescrow@mainnet]> ");
}

#[test]
fn prompt_reflects_switch() {
    let mut ctx = ctx_two_instances("alpha", "CABC", "beta", "CDEF");
    assert!(ctx.session.prompt("testnet").contains("alpha"));
    ctx.session.switch("beta").unwrap();
    assert!(ctx.session.prompt("testnet").contains("beta"));
}
