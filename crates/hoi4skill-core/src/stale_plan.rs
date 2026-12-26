//! P63 stale plan gate.
//!
//! Apply commands should not consume old plans after the local game, parent mod,
//! or target mod knowledge report shows changed evidence.

use crate::*;

pub fn knowledge_evidence_is_stale(text: &str) -> bool {
    text.contains("parent_hash_changed")
        || json::has_value(text, "change", "changed")
        || json::has_value(text, "stale", true)
}

pub fn stale_knowledge_changed_cache_keys(text: &str) -> Vec<String> {
    #[derive(serde::Deserialize)]
    struct Evidence {
        cache_key: String,
        change: Option<String>,
        stale: Option<bool>,
    }
    json::fields(text, "cache_key")
        .filter_map(|item| serde_json::from_str::<Evidence>(item.object).ok())
        .filter(|item| item.change.as_deref() == Some("changed") || item.stale == Some(true))
        .map(|item| item.cache_key)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub fn stale_plan_json_string_array(text: &str, key: &str) -> Vec<String> {
    json::nonempty_strings(text, key)
}

pub fn stale_plan_gate_json(
    ok: bool,
    input: &Path,
    knowledge: &Path,
    changed_files: &[String],
    changed_cache_keys: &[String],
    blockers: &[String],
) -> String {
    json::report_object! {
        "blocker_count" => blockers.len(),
        "blockers" => blockers,
        "changed_cache_keys" => changed_cache_keys,
        "changed_files" => changed_files,
        "input" => input.to_string_lossy(),
        "knowledge" => knowledge.to_string_lossy(),
        "ok" => ok,
        "rules" => [
            "apply must run after stale-plan-gate".to_string(), "knowledge changed/stale evidence requires regenerating the transaction plan".to_string(), "new first-scan knowledge is not stale by itself; changed hashes are stale".to_string(),
        ],
        "schema" => "hoi4skill.stale_plan_gate.v1",
        "stale_detected" => !changed_cache_keys.is_empty() || blockers.iter().any(|b| b.contains("stale")),
        "status" => if ok { "plan_fresh" } else { "stale_plan_blocked" },
    }
}
