//! P62 one-shot/document author compiler.
//!
//! This command is deliberately plan-only. It turns text/docx/xlsx/csv input
//! into lane-scoped operations that later transaction/apply commands can review.

use crate::*;

#[derive(Clone, serde::Serialize)]
pub struct AuthorCompilerLane {
    pub lane: &'static str,
    pub reason: &'static str,
    pub changed_file: &'static str,
    pub writer: &'static str,
    pub text: String,
}

pub struct AuthorCompilerInput {
    pub source_kind: String,
    pub source_ref: String,
    pub text: String,
    pub source_items: Vec<AuthorCompilerSourceItem>,
}

#[derive(serde::Serialize)]
pub struct AuthorCompilerSourceItem {
    pub kind: String,
    pub reference: String,
    pub locator: String,
    pub lane_hint: String,
}

pub fn author_compiler_source_kind(path: &Path) -> String {
    match path
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "docx" => "docx_word".to_string(),
        "xlsx" | "xls" | "xlsm" | "xlsb" | "ods" => "xlsx_excel".to_string(),
        "csv" | "tsv" => "csv_table".to_string(),
        "md" | "markdown" => "markdown".to_string(),
        _ => "plain_text_file".to_string(),
    }
}

pub fn author_compiler_source_locator(path: &Path) -> String {
    match author_compiler_source_kind(path).as_str() {
        "xlsx_excel" => "workbook/sheet/cell extraction".to_string(),
        "csv_table" => "table row/column extraction".to_string(),
        "docx_word" => "word paragraph extraction".to_string(),
        "markdown" => "markdown line extraction".to_string(),
        _ => "text line extraction".to_string(),
    }
}

/// Plan an in-memory author request. File availability checks belong to the caller.
pub struct AuthorPlan {
    pub lanes: Vec<AuthorCompilerLane>,
    pub changed_files: Vec<String>,
    pub blockers: Vec<String>,
    pub questions: Vec<String>,
}

pub fn plan_author_input(input: &AuthorCompilerInput) -> AuthorPlan {
    let lanes = author_compiler_lanes(&input.text);
    let changed_files = lanes
        .iter()
        .map(|lane| lane.changed_file.to_string())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if input.text.trim().is_empty() {
        blockers.push("author compiler input is empty".to_string());
    }
    if author_compiler_raw_clausewitz(&input.text) {
        blockers.push(
            "raw Clausewitz block detected; submit structured intent, not final code".to_string(),
        );
    }
    if lanes.is_empty() {
        questions.push(
            "No lane was confidently detected; specify focus/event/idea/decision/gui/history/oob/map/asset/localisation."
                .to_string(),
        );
    }
    if input.text.contains('【') || input.text.contains('】') {
        questions.push(
            "Resolve bracket placeholders such as icons, flags, cosmetic tags, leaders, and colour spans before apply."
                .to_string(),
        );
    }

    AuthorPlan {
        lanes,
        changed_files,
        blockers,
        questions,
    }
}

pub fn author_compiler_lanes(text: &str) -> Vec<AuthorCompilerLane> {
    let mut lanes = Vec::new();
    for (lane, reason, changed_file, writer, keywords) in author_compiler_lane_specs() {
        let mut snippets = Vec::new();
        for (idx, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let lower = trimmed.to_ascii_lowercase();
            if keywords.iter().any(|keyword| {
                trimmed.contains(keyword) || lower.contains(&keyword.to_ascii_lowercase())
            }) {
                snippets.push(format!("line {}: {}", idx + 1, trimmed));
            }
        }
        if !snippets.is_empty() {
            lanes.push(AuthorCompilerLane {
                lane,
                reason,
                changed_file,
                writer,
                text: snippets.join("\n"),
            });
        }
    }
    lanes
}

fn author_compiler_lane_specs() -> Vec<(
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Vec<&'static str>,
)> {
    vec![
        (
            "focus",
            "focus_keyword",
            "common/national_focus/generated_focus.txt",
            "focus writer",
            vec!["国策", "focus", "completion_reward"],
        ),
        (
            "event",
            "event_keyword",
            "events/generated_events.txt",
            "event writer",
            vec!["事件", "event", "option", "新闻"],
        ),
        (
            "idea",
            "idea_keyword",
            "common/ideas/generated_ideas.txt",
            "idea writer",
            vec!["民族精神", "national spirit", "idea", "顾问", "替换为"],
        ),
        (
            "dynamic_modifier",
            "dynamic_modifier_keyword",
            "common/dynamic_modifiers/generated_dynamic_modifiers.txt",
            "dynamic modifier writer",
            vec![
                "动态修正",
                "dynamic modifier",
                "set_temp_variable",
                "change_",
            ],
        ),
        (
            "decision",
            "decision_keyword",
            "common/decisions/generated_decisions.txt",
            "decision writer",
            vec!["决议", "decision", "任务", "mission"],
        ),
        (
            "gui",
            "gui_keyword",
            "common/scripted_guis/generated_gui.txt",
            "gui workflow",
            vec!["gui", "界面", "按钮", "scripted_gui", "挂载"],
        ),
        (
            "history",
            "history_keyword",
            "history/countries/generated_history.txt",
            "history transaction",
            vec!["开局", "history", "领导人", "执政党", "科技", "首都"],
        ),
        (
            "oob",
            "oob_keyword",
            "history/units/generated_oob.txt",
            "oob transaction",
            vec!["oob", "部署", "师", "联队", "舰队", "location"],
        ),
        (
            "map",
            "map_keyword",
            "history/states/generated_state_changes.txt",
            "map/state transaction",
            vec![
                "地图",
                "州",
                "省份",
                "铁路",
                "补给",
                "胜利点",
                "资源",
                "人口",
            ],
        ),
        (
            "asset",
            "asset_keyword",
            "interface/generated_assets.gfx",
            "asset registry",
            vec![
                "图标",
                "国旗",
                "旗子",
                "头像",
                "图片",
                "icon",
                "flag",
                "sprite",
                "gfx",
                "图片素材",
            ],
        ),
        (
            "localisation",
            "localisation_keyword",
            "localisation/simp_chinese/generated_l_simp_chinese.yml",
            "localisation writer",
            vec![
                "本地化",
                "文案",
                "翻译",
                "【",
                "】",
                "§",
                "$",
                "[ROOT",
                "[Root",
            ],
        ),
        (
            "gameplay_guide",
            "guide_keyword",
            ".hoi4skill/gameplay_route_guide.md",
            "route guide",
            vec!["攻略", "路线", "怎么玩", "控制台", "research all"],
        ),
    ]
}

pub fn author_compiler_raw_clausewitz(text: &str) -> bool {
    [
        "completion_reward = {",
        "option = {",
        "modifier = {",
        "immediate = {",
        "hidden_effect = {",
        "set_temp_variable = {",
    ]
    .iter()
    .any(|needle| text.contains(needle))
}

pub fn author_compiler_json(
    ok: bool,
    mod_root: &Path,
    game_root: &Path,
    parent_roots: &[PathBuf],
    input: &AuthorCompilerInput,
    lanes: &[AuthorCompilerLane],
    changed_files: &[String],
    questions: &[String],
    blockers: &[String],
) -> String {
    let modes: BTreeSet<_> = input.source_items.iter().map(|item| &item.kind).collect();
    let operations: Vec<_> = lanes
        .iter()
        .map(|lane| {
            serde_json::json!({
                "system": lane.lane,
                "operation": "plan_lane_transaction",
                "writer": lane.writer,
                "changed_file": lane.changed_file,
                "source": "author_compiler_lane_text",
                "risk": author_compiler_lane_risk(lane.lane),
                "evidence_required": author_compiler_lane_evidence(lane.lane),
            })
        })
        .collect();
    let nodes: Vec<_> = lanes
        .iter()
        .map(|lane| {
            serde_json::json!({
                "id": lane.lane,
                "writer": lane.writer,
                "changed_file": lane.changed_file,
            })
        })
        .collect();
    let edges: Vec<_> = author_compiler_transaction_edges(lanes)
        .into_iter()
        .map(|(from, to, reason)| serde_json::json!({"from": from, "to": to, "reason": reason}))
        .collect();
    let parents: Vec<_> = parent_roots
        .iter()
        .map(|root| root.to_string_lossy())
        .collect();
    json::report_json(&serde_json::json!({
        "schema": "hoi4skill.author_compiler_plan.v1",
        "ok": ok,
        "status": if ok { "author_compiler_plan_ready" } else { "author_compiler_blocked" },
        "direct_write": false,
        "p101_contract": "unified_author_compiler_entry",
        "mod_root": mod_root.to_string_lossy(),
        "game_root": game_root.to_string_lossy(),
        "parent_mod_roots": parents,
        "source_kind": input.source_kind,
        "source_ref": input.source_ref,
        "source_items": input.source_items,
        "input_modes": modes,
        "input_preview": text_preview(&input.text),
        "lane_count": lanes.len(),
        "lanes": lanes,
        "changed_files": changed_files,
        "operations": operations,
        "transaction_graph": {
            "nodes": nodes,
            "edges": edges,
            "gate": "mod-transaction-plan must verify dependencies before apply",
        },
        "questions": questions,
        "blocker_count": blockers.len(),
        "blockers": blockers,
        "rules": [
            "author-compiler-plan is plan-only and never writes Clausewitz files",
            "AI may only provide structured intent, candidates, questions, and repair suggestions",
            "Rust writers assemble final HOI4 files from local indexed evidence",
            "each downstream writer must consume only its own lane text",
            "all symbols, scopes, placeholders, and assets must pass local index gates before apply",
        ],
        "next_commands": [
            "hoi4skill mod-transaction-plan --mod-root <target> --game-root <hoi4> --plan author_compiler_plan.json --require-passed --output .hoi4skill/transaction.json",
            "hoi4skill stale-plan-gate --input .hoi4skill/transaction.json --knowledge .hoi4skill/kb.json --require-passed",
            "hoi4skill mod-transaction-apply --input .hoi4skill/transaction.json --execute --final-check --atomic --require-passed",
        ],
    }))
}

fn author_compiler_transaction_edges(
    lanes: &[AuthorCompilerLane],
) -> Vec<(&'static str, &'static str, &'static str)> {
    let lane_set = lanes.iter().map(|lane| lane.lane).collect::<BTreeSet<_>>();
    let mut edges = Vec::new();
    for lane in &["focus", "event", "decision", "idea", "gui"] {
        if lane_set.contains(lane) && lane_set.contains("localisation") {
            edges.push((
                *lane,
                "localisation",
                "visible text must align with user source",
            ));
        }
        if lane_set.contains(lane) && lane_set.contains("asset") {
            edges.push((*lane, "asset", "referenced sprites and pictures must exist"));
        }
    }
    if lane_set.contains("history") && lane_set.contains("oob") {
        edges.push((
            "history",
            "oob",
            "OOB locations depend on start-date state ownership",
        ));
    }
    if lane_set.contains("map") && lane_set.contains("oob") {
        edges.push((
            "map",
            "oob",
            "OOB province selection depends on map/state evidence",
        ));
    }
    edges
}

fn author_compiler_lane_risk(lane: &str) -> &'static str {
    match lane {
        "map" | "history" | "oob" | "gui" => "high",
        "asset" | "dynamic_modifier" | "common_high_value" => "medium",
        _ => "normal",
    }
}

fn author_compiler_lane_evidence(lane: &str) -> &'static str {
    match lane {
        "focus" => "focus id, reward effects, prerequisites, icon, localisation",
        "event" => "namespace/id, trigger source, options, follow-up events, localisation",
        "idea" => "idea id, modifier registry, picture/sprite, localisation, container type",
        "dynamic_modifier" => "dynamic modifier id, scripted_effect helper, variable parameters",
        "decision" => "decision category, visible/available/complete/remove effects",
        "gui" => "scripted_gui, interface gui/gfx, mount point, scripted effects/triggers",
        "history" => "tag, character, politics, technology, state/province, diplomacy evidence",
        "oob" => "unit taxonomy, division/air/naval kind, province/base evidence",
        "map" => "state/province ids, resources/buildings/vp/network/topology evidence",
        "asset" => "source image, target format, sprite id, path, size",
        "localisation" => "key, language, token preservation, placeholder resolution",
        "gameplay_guide" => "real focus/event/decision ids and route graph evidence",
        _ => "local game/parent/target index evidence",
    }
}

fn text_preview(text: &str) -> String {
    let mut out = text.lines().take(8).collect::<Vec<_>>().join("\n");
    if out.chars().count() > 500 {
        out = out.chars().take(500).collect::<String>();
        out.push_str("...");
    }
    out
}
