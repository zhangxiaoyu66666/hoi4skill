use super::*;

pub fn render_knowledge_base_refresh_json(
    roots: &[KnowledgeRoot],
    files: &[KnowledgeFile],
    previous_path: Option<&Path>,
    incremental: bool,
    max_files: usize,
) -> String {
    let changed_count = files
        .iter()
        .filter(|file| file.change == "changed" || file.change == "new")
        .count();
    let unchanged_count = files
        .iter()
        .filter(|file| file.change == "unchanged")
        .count();
    let previous_text = previous_path.map(|path| path.to_string_lossy().to_string());
    json::report_object! {
        "schema" => "hoi4skill.knowledge_base_refresh.v1",
        "ok" => true,
        "status" => if incremental { "incremental_refresh_ready" } else { "snapshot_ready" },
        "incremental" => incremental,
        "root_count" => roots.len(),
        "file_count" => files.len(),
        "changed_count" => changed_count,
        "unchanged_count" => unchanged_count,
        "max_files" => max_files,
        "previous" => previous_text.as_deref(),
        "roots" => root_entries(roots),
        "files" => files,
        "rules" => [
            "do not full-rebuild unless first run, schema change, dependency change, corruption, or explicit --full-rebuild",
            "only changed cache_key entries need downstream template/symbol refresh",
            "AI receives summaries and evidence links, not permission to invent Clausewitz syntax",
        ],
    }
}

fn root_entries(roots: &[KnowledgeRoot]) -> Vec<serde_json::Value> {
    roots
        .iter()
        .map(|root| {
            serde_json::json!({
                "kind":root.kind,
                "root":root.root.to_string_lossy(),
            })
        })
        .collect()
}

#[cfg(feature = "cli-workflows")]
pub fn render_evidence_db_audit_json(
    roots: &[KnowledgeRoot],
    files: &[KnowledgeFile],
    summaries: &[TemplateSummary],
    previous_path: Option<&Path>,
) -> String {
    let changed_count = files
        .iter()
        .filter(|file| matches!(file.change.as_str(), "new" | "changed"))
        .count();
    let unchanged_count = files
        .iter()
        .filter(|file| file.change == "unchanged")
        .count();
    let symbol_rows = evidence_symbol_index_rows(files);
    let template_evidence_count = summaries.iter().filter(|summary| summary.count > 0).count();
    let previous_text = previous_path.map(|path| path.to_string_lossy().to_string());
    json::report_object! {
        "schema" => "hoi4skill.evidence_db_audit.v1",
        "ok" => true,
        "status" => "evidence_db_ready",
        "local_evidence_only" => true,
        "stores_source_code" => false,
        "previous" => previous_text.as_deref(),
        "root_count" => roots.len(),
        "file_count" => files.len(),
        "changed_count" => changed_count,
        "unchanged_count" => unchanged_count,
        "source_layers" => source_layers(files),
        "symbol_indices" => symbol_entries(&symbol_rows),
        "template_count" => summaries.len(),
        "template_evidence_count" => template_evidence_count,
        "templates" => template_entries(summaries),
        "changed_cache_keys" => files
            .iter()
            .filter(|file| matches!(file.change.as_str(), "new" | "changed"))
            .map(|file| &file.cache_key)
            .collect::<Vec<_>>(),
        "rules" => [
            "evidence DB is a derived cache from local game, target mod, and dependency mod files",
            "do not store or ship source code snippets from game or parent mods",
            "unchanged cache_key entries do not need template or symbol refresh",
            "changed cache_key entries must trigger stale-plan-gate before apply",
        ],
    }
}

#[cfg(feature = "cli-workflows")]
pub fn render_knowledge_compatibility_plan_json(
    roots: &[KnowledgeRoot],
    files: &[KnowledgeFile],
    manifests: &[KnowledgeFile],
    steamdb_inputs: &[(String, String)],
    previous_path: Option<&Path>,
    schema_version: &str,
    previous_schema: &str,
    full_rebuild_required: bool,
    explicit_full_rebuild: bool,
    first_scan: bool,
    schema_changed: bool,
) -> String {
    let changed_files = files
        .iter()
        .filter(|file| matches!(file.change.as_str(), "new" | "changed"))
        .cloned()
        .collect::<Vec<_>>();
    let affected_lanes = knowledge_affected_lanes(&changed_files);
    let mut rebuild_reasons = Vec::new();
    if explicit_full_rebuild {
        rebuild_reasons.push("explicit --full-rebuild".to_string());
    }
    if first_scan {
        rebuild_reasons.push("first scan has no previous knowledge signatures".to_string());
    }
    if schema_changed {
        rebuild_reasons.push("knowledge schema version changed".to_string());
    }
    let previous_text = previous_path.map(|path| path.to_string_lossy().to_string());
    json::report_object! {
        "schema" => "hoi4skill.knowledge_compatibility_plan.v1",
        "ok" => !full_rebuild_required,
        "status" => if full_rebuild_required {
            "full_rebuild_required"
        } else if changed_files.is_empty() {
            "knowledge_current"
        } else {
            "incremental_refresh_required"
        },
        "local_evidence_only" => true,
        "stores_source_code" => false,
        "refresh_mode" => if full_rebuild_required { "full" } else if changed_files.is_empty() { "none" } else { "incremental" },
        "full_rebuild_required" => full_rebuild_required,
        "rebuild_reasons" => rebuild_reasons,
        "schema_version" => schema_version,
        "previous_schema_version" => previous_schema,
        "previous" => previous_text.as_deref(),
        "root_count" => roots.len(),
        "roots" => root_entries(roots),
        "file_count" => files.len(),
        "changed_count" => changed_files.len(),
        "changed_cache_keys" => changed_files
            .iter()
            .map(|file| &file.cache_key)
            .collect::<Vec<_>>(),
        "affected_lanes" => affected_lanes,
        "manifest_count" => manifests.len(),
        "manifests" => manifests,
        "external_update_hints" => update_hints(steamdb_inputs),
        "next_commands" => [
            "hoi4skill knowledge-delta-refresh --mod-root <target> --game-root <hoi4> --mod-path <parent> --previous .hoi4skill/kb.json --incremental --output .hoi4skill/kb.json",
            "hoi4skill knowledge-template-summarize --mod-root <target> --game-root <hoi4> --mod-path <parent> --knowledge .hoi4skill/kb.json --changed-only --output .hoi4skill/template_delta.json",
            "hoi4skill stale-plan-gate --input .hoi4skill/transaction.json --knowledge .hoi4skill/kb.json --require-passed",
        ],
        "rules" => [
            "do not rebuild unchanged cache_key entries",
            "full rebuild is reserved for first scan, schema change, explicit request, corruption, or dependency identity change",
            "SteamDB or launcher manifests are update hints; local file hashes remain the authoritative code evidence",
            "AI context receives changed lane summaries and evidence references, not source-code copies",
        ],
    }
}

#[cfg(feature = "cli-workflows")]
fn knowledge_affected_lanes(files: &[KnowledgeFile]) -> BTreeSet<String> {
    let mut lanes = BTreeSet::new();
    for file in files {
        let path = file.path.replace('\\', "/").to_ascii_lowercase();
        let lane = if path.contains("common/national_focus") {
            "focus"
        } else if path.contains("events/") {
            "event"
        } else if path.contains("common/decisions") {
            "decision"
        } else if path.contains("common/ideas") {
            "idea"
        } else if path.contains("common/dynamic_modifiers") {
            "dynamic_modifier"
        } else if path.contains("common/scripted_effects") {
            "scripted_effect"
        } else if path.contains("common/scripted_triggers") {
            "scripted_trigger"
        } else if path.contains("common/scripted_guis") || path.contains("interface/") {
            "gui_gfx"
        } else if path.contains("localisation/") || path.contains("localization/") {
            "localisation"
        } else if path.contains("history/units") {
            "oob"
        } else if path.contains("history/states") || path.starts_with("map/") {
            "map"
        } else if path.contains("history/countries") || path.contains("history/diplomacy") {
            "history"
        } else if path.contains("common/units") || path.contains("common/technologies") {
            "unit_technology"
        } else {
            "common"
        };
        lanes.insert(lane.to_string());
    }
    lanes
}

#[cfg(feature = "cli-workflows")]
fn update_hints(inputs: &[(String, String)]) -> Vec<serde_json::Value> {
    inputs
        .iter()
        .map(|(kind, updated_at)| {
            serde_json::json!({
                "kind":kind,
                "updated_at":updated_at,
                "source":"external_update_hint"
            })
        })
        .collect()
}

#[cfg(feature = "cli-workflows")]
fn source_layers(files: &[KnowledgeFile]) -> Vec<serde_json::Value> {
    let mut counts = BTreeMap::<&str, usize>::new();
    for file in files {
        *counts.entry(&file.root_kind).or_default() += 1;
    }
    counts
        .into_iter()
        .map(|(layer, count)| {
            serde_json::json!({
                "layer":layer,"file_count":count
            })
        })
        .collect()
}

#[cfg(feature = "cli-workflows")]
fn evidence_symbol_index_rows(files: &[KnowledgeFile]) -> Vec<(&'static str, usize)> {
    let categories: [(&str, fn(&str) -> bool); 16] = [
        ("focus", |path: &str| path.contains("common/national_focus")),
        ("event", |path: &str| path.contains("events/")),
        ("decision", |path: &str| path.contains("common/decisions")),
        ("idea", |path: &str| path.contains("common/ideas")),
        ("dynamic_modifier", |path: &str| {
            path.contains("common/dynamic_modifiers")
        }),
        ("scripted_effect", |path: &str| {
            path.contains("common/scripted_effects")
        }),
        ("scripted_trigger", |path: &str| {
            path.contains("common/scripted_triggers")
        }),
        ("scripted_localisation", |path: &str| {
            path.contains("common/scripted_localisation")
        }),
        ("sprite", |path: &str| path.ends_with(".gfx")),
        ("technology", |path: &str| {
            path.contains("common/technologies")
        }),
        ("equipment", |path: &str| {
            path.contains("common/units/equipment")
        }),
        ("unit", |path: &str| path.contains("common/units/")),
        ("state", |path: &str| path.contains("history/states")),
        ("province", |path: &str| path.contains("map/definition.csv")),
        ("gui", |path: &str| {
            path.contains("common/scripted_guis") || path.ends_with(".gui")
        }),
        ("map_topology", |path: &str| {
            path.contains("map/")
                && (path.ends_with(".csv")
                    || path.ends_with(".bmp")
                    || path.ends_with("default.map")
                    || path.contains("strategicregions"))
        }),
    ];
    categories
        .into_iter()
        .map(|(id, matcher)| {
            let count = files
                .iter()
                .filter(|file| matcher(&file.path.to_ascii_lowercase()))
                .count();
            (id, count)
        })
        .collect()
}

#[cfg(feature = "cli-workflows")]
fn evidence_status(count: usize) -> &'static str {
    if count > 0 {
        "evidence_ready"
    } else {
        "missing_evidence"
    }
}

#[cfg(feature = "cli-workflows")]
fn symbol_entries(rows: &[(&'static str, usize)]) -> Vec<serde_json::Value> {
    rows.iter()
        .map(|(id, count)| {
            serde_json::json!({
                "id":id, "evidence_file_count": count, "status":evidence_status(*count),
            })
        })
        .collect()
}

#[cfg(feature = "cli-workflows")]
pub fn render_knowledge_template_summary_json(
    roots: &[KnowledgeRoot],
    summaries: &[TemplateSummary],
    evidence_count: usize,
    source_filter: Option<&str>,
    changed_only: bool,
    scanned_file_count: usize,
) -> String {
    json::report_object! {
        "schema" => "hoi4skill.knowledge_template_summary.v1",
        "ok" => evidence_count > 0,
        "status" => if evidence_count > 0 { "template_evidence_ready" } else { "no_template_evidence" },
        "root_count" => roots.len(),
        "source_filter" => source_filter,
        "changed_only" => changed_only,
        "scanned_file_count" => scanned_file_count,
        "template_count" => summaries.len(),
        "evidence_template_count" => evidence_count,
        "roots" => root_entries(roots),
        "templates" => template_entries(summaries),
        "style_learning_rule" => "summaries may learn structure and style signals from local evidence; do not copy source prose or invent missing syntax",
    }
}

#[cfg(feature = "cli-workflows")]
fn template_entries(summaries: &[TemplateSummary]) -> Vec<serde_json::Value> {
    summaries
        .iter()
        .map(|summary| {
            serde_json::json!({
                "id":summary.id, "lane":summary.lane, "count":summary.count,
                "status":evidence_status(summary.count),
                "evidence_files":summary.evidence_files,
                "reuse_rule":summary.reuse_rule
            })
        })
        .collect()
}
