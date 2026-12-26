//! P64 scope/container contract.
//!
//! This is the shared contract writers can cite before placing modifiers,
//! resources, GUI assets, localisation, history, MIO, technology, or equipment
//! into a container.

use crate::*;

pub struct ScopeContainerRow {
    pub container: &'static str,
    pub allowed_families: Vec<&'static str>,
    pub exclusive: bool,
    pub rule: &'static str,
}

pub fn scope_container_rows() -> Vec<ScopeContainerRow> {
    vec![
        ScopeContainerRow {
            container: "country",
            allowed_families: vec!["country", "shared"],
            exclusive: false,
            rule: "country/tag-wide modifiers only; no state, MIO, equipment-only, GUI, GFX, or localisation payloads",
        },
        ScopeContainerRow {
            container: "national_spirit",
            allowed_families: vec!["country", "shared"],
            exclusive: false,
            rule: "national spirits are country idea containers; they may reference registered idea pictures but not MIO/state-only modifiers",
        },
        ScopeContainerRow {
            container: "dynamic_modifier",
            allowed_families: vec!["country", "state", "shared"],
            exclusive: false,
            rule: "dynamic modifiers must use the matching country or state application helper and explicit variable parameters",
        },
        ScopeContainerRow {
            container: "state",
            allowed_families: vec!["state", "shared"],
            exclusive: true,
            rule: "state/province/local modifiers and resources stay in state/history/map scoped writers",
        },
        ScopeContainerRow {
            container: "mio",
            allowed_families: vec!["mio", "equipment", "shared"],
            exclusive: true,
            rule: "MIO modifiers, policies, traits, equipment groups, and design bonuses stay in MIO containers",
        },
        ScopeContainerRow {
            container: "character",
            allowed_families: vec!["character", "country", "shared"],
            exclusive: true,
            rule: "leader/advisor/commander fields must not be mixed; usage still needs character-scope-audit",
        },
        ScopeContainerRow {
            container: "technology",
            allowed_families: vec!["technology", "equipment", "shared"],
            exclusive: true,
            rule: "technology effects reference indexed technology/equipment and stay out of national-spirit modifier blocks",
        },
        ScopeContainerRow {
            container: "equipment_unit",
            allowed_families: vec!["equipment", "unit", "shared"],
            exclusive: true,
            rule: "equipment and unit IDs are not country-wide modifiers; route them to equipment, template, stockpile, or OOB writers",
        },
        ScopeContainerRow {
            container: "focus_field",
            allowed_families: vec!["trigger", "effect", "field"],
            exclusive: true,
            rule: "available/bypass/prerequisite consume triggers; completion_reward consumes effects",
        },
        ScopeContainerRow {
            container: "decision_field",
            allowed_families: vec!["trigger", "effect", "field"],
            exclusive: true,
            rule: "visible/available consume triggers; complete_effect/remove_effect consume effects",
        },
        ScopeContainerRow {
            container: "event_field",
            allowed_families: vec!["trigger", "effect", "field"],
            exclusive: true,
            rule: "trigger consumes triggers; immediate/option/hidden_effect consume effects and must preserve event scope",
        },
        ScopeContainerRow {
            container: "gui_gfx_localisation",
            allowed_families: vec!["resource", "scripted_gui", "localisation"],
            exclusive: true,
            rule: "GUI, GFX, and localisation are resources/text; never assemble them inside gameplay effect containers",
        },
        ScopeContainerRow {
            container: "map_history",
            allowed_families: vec!["state", "province", "map", "history"],
            exclusive: true,
            rule: "owner/controller/resources/buildings/VP/province topology require map/history evidence and changed-only writers",
        },
    ]
}

fn scope_contract_modifier_family(modifier: &str) -> &'static str {
    let lower = modifier.to_ascii_lowercase();
    if lower.contains("mio") || lower.contains("industrial_organization") {
        "mio"
    } else if lower.contains("state") || lower.contains("local") || lower.contains("resource") {
        "state"
    } else if lower.contains("equipment") || lower.contains("production") {
        "equipment"
    } else if lower.contains("research") || lower.contains("technology") {
        "technology"
    } else if lower.contains("leader") || lower.contains("advisor") || lower.contains("commander") {
        "character"
    } else if lower.contains("political")
        || lower.contains("stability")
        || lower.contains("war_support")
    {
        "country"
    } else {
        "shared"
    }
}

pub fn scope_container_contract_json(
    ok: bool,
    game_root: &Path,
    mod_paths: &[PathBuf],
    index: &GameIndex,
    rows: &[ScopeContainerRow],
    typo_samples: &[String],
    blockers: &[String],
) -> String {
    let mut family_counts: BTreeMap<String, i64> = BTreeMap::new();
    for modifier in &index.modifiers {
        *family_counts
            .entry(scope_contract_modifier_family(modifier).to_string())
            .or_default() += 1;
    }
    json::report_object! {
        "blocker_count" => blockers.len(),
        "blockers" => blockers,
        "conditional_effect_contract" => json::embedded(&conditional_effect_contract_json()),
        "containers" => json::embedded(&scope_container_rows_json(rows)),
        "dependency_mod_roots" => mod_paths.iter().map(|path| path.to_string_lossy()).collect::<Vec<_>>(),
        "effect_count" => index.effects.len(),
        "game_root" => game_root.to_string_lossy(),
        "modifier_count" => index.modifiers.len(),
        "modifier_family_counts" => json::entries(&family_counts),
        "ok" => ok,
        "rules" => [
            "unknown families are not writable; ask the user or extend the local index",
            "unregistered modifiers, effects, triggers, sprites, tags, states, provinces, and technologies are hard errors",
            "iterator effects must declare iterator, limit scope, effect scope, and ROOT/PREV/FROM meaning before apply",
            "shared modifiers need local evidence before broad use",
            "scope-compat-audit and symbol-registration-audit remain final gates",
        ],
        "schema" => "hoi4skill.scope_container_contract.v1",
        "scope_stack_model" => json::embedded(&scope_stack_model_json()),
        "status" => if ok { "scope_container_contract_ready" } else { "blocked" },
        "trigger_count" => index.triggers.len(),
        "typo_samples" => typo_samples,
        "unregistered_typo_samples" => typo_samples.iter().filter(|sample| !index.modifiers.contains(*sample)).cloned().collect::<Vec<_>>(),
        "wrong_container_samples" => json::embedded(&wrong_container_samples_json()),
    }
}

fn scope_stack_model_json() -> String {
    let rows = [
        (
            "ROOT",
            "original caller scope; usually the country, state, or event target that started the block",
        ),
        (
            "THIS",
            "current block scope; changes as iterators and nested scopes enter child blocks",
        ),
        (
            "PREV",
            "previous iterator or parent scope; commonly the iterated country/state selected by every_*",
        ),
        (
            "FROM",
            "event/source scope passed by trigger or event caller; may chain as FROM.FROM only when explicitly validated",
        ),
    ];
    json::report_json(
        &rows
            .iter()
            .map(|(token, rule)| {
                json::record!({
                    "rule": rule,
                    "token": token,
                })
            })
            .collect::<Vec<_>>(),
    )
}

fn conditional_effect_contract_json() -> String {
    json::report_object! {
        "example" => "every_other_country + limit + ROOT/PREV effect block",
        "forbidden_shortcuts" => [
            "tag = XXX direct grant when user requested conditional execution",
            "unknown trigger names inside limit",
            "unknown effect names inside iterator body",
            "unexplained ROOT/PREV/FROM usage",
        ],
        "pattern" => "iterator = { limit = { triggers } scoped_effects }",
        "required_fields" => [
            "iterator",
            "limit_triggers",
            "effect_scope",
            "root_scope",
            "prev_scope",
            "registered_effects",
        ],
    }
}

fn wrong_container_samples_json() -> String {
    let rows = [
        (
            "national_spirit",
            "mio_cost_reduction",
            "wrong_container",
            "MIO modifier belongs to MIO, not national spirit",
        ),
        (
            "national_spirit",
            "state_resource_oil",
            "wrong_scope",
            "state/province/resource modifier belongs to state/map scope",
        ),
        (
            "mio",
            "political_power_gain",
            "wrong_container",
            "country political modifier belongs to country/idea scope unless local evidence says shared",
        ),
        (
            "focus_completion_reward",
            "political_p_gain",
            "unknown_modifier",
            "unregistered typo must fail instead of silently doing nothing",
        ),
    ];
    json::report_json(
        &rows
            .iter()
            .map(|(container, symbol, error, reason)| {
                json::record!({
                    "container": container,
                    "error": error,
                    "reason": reason,
                    "symbol": symbol,
                })
            })
            .collect::<Vec<_>>(),
    )
}

fn scope_container_rows_json(rows: &[ScopeContainerRow]) -> String {
    json::report_json(&rows.iter()
            .map(|row| {
                json::record!({
                    "allowed_families": row.allowed_families.iter().map(|value| (*value).to_string()).collect::<Vec<_>>(),
                    "container": row.container,
                    "exclusive": row.exclusive,
                    "rule": row.rule,
                })
            })
            .collect::<Vec<_>>())
}
