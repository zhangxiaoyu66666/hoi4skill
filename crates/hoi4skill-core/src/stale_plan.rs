//! P63 stale plan gate.
//!
//! Apply commands should not consume old plans after the local game, parent mod,
//! or target mod knowledge report shows changed evidence.

use crate::*;

pub fn stale_knowledge_changed_cache_keys(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for object in text.split('{').skip(1) {
        let Some(end) = object.find('}') else {
            continue;
        };
        let item = &object[..end];
        if !item.contains("\"change\": \"changed\"") && !item.contains("\"stale\": true") {
            continue;
        }
        if let Some(cache_key) = stale_json_string_field(item, "cache_key") {
            out.push(cache_key);
        }
    }
    out.sort();
    out.dedup();
    out
}

pub fn stale_plan_json_string_array(text: &str, key: &str) -> Vec<String> {
    let marker = format!("\"{key}\": [");
    let Some(start) = text.find(&marker) else {
        return Vec::new();
    };
    let rest = &text[start + marker.len()..];
    let Some(end) = rest.find(']') else {
        return Vec::new();
    };
    rest[..end]
        .split(',')
        .filter_map(|raw| {
            let trimmed = raw.trim().trim_matches('"');
            (!trimmed.is_empty()).then(|| trimmed.replace("\\\"", "\"").replace("\\\\", "\\"))
        })
        .collect()
}

fn stale_json_string_field(text: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\"");
    let start = text.find(&marker)? + marker.len();
    let rest = &text[start..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut escaped = false;
    for ch in rest.chars() {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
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
