//! Strongly typed JSON Authoring IR (`hoi4skill.authoring_ir.v1`),
//! strict `GameIndex` semantic validator, and deterministic Clausewitz emitter.
//!
//! Models author structured JSON IR (or inspect `hoi4skill schema`), while Rust
//! validates every symbol, scope, and sprite against `GameIndex` and emits
//! formatted Clausewitz `.txt` and UTF-8 BOM `.yml` localisation files.

use crate::patch::Draft;
use crate::*;
use serde::{Deserialize, Serialize};

pub const AUTHORING_IR_SCHEMA: &str = "hoi4skill.authoring_ir.v1";

fn default_op_eq() -> String {
    "=".to_string()
}

fn default_focus_cost() -> f64 {
    10.0
}

fn default_true() -> bool {
    true
}

fn default_event_kind() -> String {
    "country_event".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthoringIr {
    #[serde(default = "default_schema_string")]
    pub schema: String,
    pub tag: String,
    pub prefix: String,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub preserve_idea_ids: bool,
    #[serde(default)]
    pub asset_renames: BTreeMap<String, String>,
    #[serde(default)]
    pub focus_tree: Option<FocusTreeIr>,
    #[serde(default)]
    pub ideas: Vec<IdeaIr>,
    #[serde(default)]
    pub decisions: Vec<DecisionCategoryIr>,
    #[serde(default)]
    pub events: Vec<EventIr>,
    #[serde(default)]
    pub scripted_effects: Vec<ScriptedBlockIr>,
    #[serde(default)]
    pub scripted_triggers: Vec<ScriptedBlockIr>,
}

fn default_schema_string() -> String {
    AUTHORING_IR_SCHEMA.to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ClausewitzStmt {
    Assign {
        key: String,
        #[serde(default = "default_op_eq")]
        cmp: String,
        value: serde_json::Value,
    },
    Block {
        key: String,
        #[serde(default)]
        body: Vec<ClausewitzStmt>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FocusTreeIr {
    #[serde(default)]
    pub tree_id: Option<String>,
    pub focuses: Vec<FocusIr>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FocusIr {
    pub id: String,
    pub title: String,
    pub description: String,
    pub icon: String,
    pub x: i32,
    pub y: i32,
    #[serde(default)]
    pub relative_position_id: Option<String>,
    #[serde(default = "default_focus_cost")]
    pub cost: f64,
    /// Outer list = AND; each inner list = OR (`prerequisite = { focus = A focus = B }`).
    #[serde(default)]
    pub prerequisites: Vec<Vec<String>>,
    #[serde(default)]
    pub mutually_exclusive: Vec<String>,
    #[serde(default)]
    pub allow_branch: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub available: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub bypass: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub select_effect: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub completion_reward: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub ai_factor: Option<f64>,
    #[serde(default = "default_true")]
    pub cancel_if_invalid: bool,
    #[serde(default)]
    pub continue_if_invalid: bool,
    #[serde(default)]
    pub available_if_capitulated: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IdeaIr {
    pub id: String,
    pub name: String,
    pub description: String,
    pub picture: String,
    #[serde(default)]
    pub removal_cost: Option<i32>,
    #[serde(default)]
    pub allowed: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub allowed_civil_war: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub cancel: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub modifier: BTreeMap<String, f64>,
    #[serde(default)]
    pub targeted_modifier: Vec<TargetedModifierIr>,
    #[serde(default)]
    pub on_add: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub on_remove: Vec<ClausewitzStmt>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TargetedModifierIr {
    pub tag: String,
    #[serde(default)]
    pub modifiers: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DecisionCategoryIr {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub picture: Option<String>,
    #[serde(default)]
    pub priority: Option<i32>,
    #[serde(default)]
    pub allowed: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub visible: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub decisions: Vec<DecisionIr>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DecisionIr {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub cost: Option<i32>,
    #[serde(default)]
    pub days_remove: Option<i32>,
    #[serde(default)]
    pub days_re_enable: Option<i32>,
    #[serde(default)]
    pub fire_only_once: Option<bool>,
    #[serde(default)]
    pub allowed: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub visible: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub available: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub complete_effect: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub remove_effect: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub modifier: BTreeMap<String, f64>,
    #[serde(default)]
    pub ai_factor: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EventIr {
    pub namespace: String,
    pub id: String,
    #[serde(default = "default_event_kind")]
    pub kind: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub picture: Option<String>,
    #[serde(default = "default_true")]
    pub is_triggered_only: bool,
    #[serde(default)]
    pub fire_only_once: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub major: bool,
    #[serde(default)]
    pub trigger: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub immediate: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub options: Vec<EventOptionIr>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EventOptionIr {
    pub name: String,
    #[serde(default)]
    pub trigger: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub effects: Vec<ClausewitzStmt>,
    #[serde(default)]
    pub ai_chance_factor: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScriptedBlockIr {
    pub id: String,
    #[serde(default)]
    pub body: Vec<ClausewitzStmt>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthoringIrApplyReport {
    pub schema: String,
    pub ok: bool,
    pub dry_run: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_diff: Option<String>,
    pub mod_root: String,
    pub tag: String,
    pub prefix: String,
    pub localisation_file: String,
    pub changed_files: Vec<String>,
    pub generated_focus_ids: Vec<String>,
    pub generated_idea_ids: Vec<String>,
    pub generated_decision_ids: Vec<String>,
    pub generated_event_ids: Vec<String>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn authoring_ir_schema_json() -> String {
    let payload = serde_json::json!({
        "schema": AUTHORING_IR_SCHEMA,
        "description": "Typed JSON Authoring IR for hoi4skill. AI models author structured IR; Rust validates every symbol/scope/sprite against GameIndex and emits formatted Clausewitz scripts and UTF-8 BOM localisation.",
        "rules": {
            "focus_prerequisites": "Vec<Vec<String>>: outer array = AND, inner array = OR (renders `prerequisite = { focus = A focus = B }`).",
            "idea_picture": "Provide `GFX_idea_<name>` or `<name>`; validated against indexed `GFX_idea_*` sprites and emitted as bare `picture = <name>`.",
            "dynamic_modifier_safety": "Never pass a `dynamic_modifiers` ID to `add_ideas`, `remove_ideas`, `has_idea`, or `swap_ideas`; use `add_dynamic_modifier` / scripted effects.",
            "consumer_goods_1_13": "In HOI4 1.13+ AAT, `consumer_goods_factor` is multiplicative and `consumer_goods_expected_value` is additive percentage points.",
            "localisation_vfs": "Submods / layered mods emit `<prefix>_<TAG>_l_<lang>.yml` to avoid overwriting parent `<TAG>_l_<lang>.yml`."
        },
        "example": {
            "schema": AUTHORING_IR_SCHEMA,
            "tag": "SOV",
            "prefix": "sov_demo",
            "language": "simp_chinese",
            "preserve_idea_ids": false,
            "asset_renames": {
                "工业振兴": "industrial_revival"
            },
            "focus_tree": {
                "tree_id": "sov_demo_focus_tree",
                "focuses": [
                    {
                        "id": "SOV_demo_opening",
                        "title": "重组工业委员会",
                        "description": "混乱的物资调度必须结束，中央工业委员会将重新统筹全盘计划。",
                        "icon": "GFX_goal_generic_construct_civ_factory",
                        "x": 0,
                        "y": 0,
                        "cost": 10,
                        "prerequisites": [],
                        "completion_reward": [
                            { "op": "assign", "key": "add_political_power", "value": 50 },
                            {
                                "op": "block",
                                "key": "random_owned_controlled_state",
                                "body": [
                                    {
                                        "op": "block",
                                        "key": "add_building_construction",
                                        "body": [
                                            { "op": "assign", "key": "type", "value": "arms_factory" },
                                            { "op": "assign", "key": "level", "value": 1 },
                                            { "op": "assign", "key": "instant_build", "value": true }
                                        ]
                                    }
                                ]
                            }
                        ]
                    }
                ]
            },
            "ideas": [
                {
                    "id": "SOV_planned_coordination_idea",
                    "name": "计划统筹体制",
                    "description": "各级工业部门已被纳入统一调度网络，资源分配效率明显提升。",
                    "picture": "generic_production_bonus",
                    "removal_cost": -1,
                    "modifier": {
                        "production_speed_buildings_factor": 0.05
                    }
                }
            ]
        }
    });
    serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string()) + "\n"
}

pub fn apply_authoring_ir_to_mod(
    mod_root: &Path,
    ir: &AuthoringIr,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    dry_run: bool,
    allow_new_tag: bool,
) -> Result<AuthoringIrApplyReport, String> {
    let mut draft = Draft::disk(mod_root);
    let mut report = plan_ir_in(
        &mut draft,
        mod_root,
        ir,
        game_index,
        options,
        dry_run,
        allow_new_tag,
    )?;
    if !report.ok {
        report.changed_files.clear();
        return Ok(report);
    }
    let patch = draft.finish().map_err(|e| e.to_string())?;
    if dry_run {
        report.changed_files.clear();
        report.preview_diff = Some(patch.unified_diff().map_err(|e| e.to_string())?);
        return Ok(report);
    }
    let committed = patch.commit_checked(mod_root, &NeverCancel, || {
        let post = validate_mod_with_options(mod_root, game_index, options)?;
        report.errors.extend(post.errors);
        report.warnings.extend(post.warnings);
        report.ok = report.errors.is_empty();
        Ok(report.ok)
    });
    report.changed_files = committed
        .map_err(|e| e.to_string())?
        .iter()
        .map(|p| slash_path(p))
        .collect();
    Ok(report)
}

pub fn plan_authoring_ir(
    source: &dyn SourceOverlay,
    ir: &AuthoringIr,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    allow_new_tag: bool,
    cancel: &dyn CancelProbe,
) -> EngineResult<PatchSet> {
    let mut draft = Draft::memory(source, cancel)?;
    let result = plan_ir_in(
        &mut draft,
        Path::new(""),
        ir,
        game_index,
        options,
        false,
        allow_new_tag,
    );
    cancel.check()?;
    let report = result?;
    if !report.ok {
        return Err(EngineError::Analysis(report.errors.join("\n")));
    }
    draft.finish()
}

fn plan_ir_in(
    draft: &mut Draft<'_>,
    mod_root: &Path,
    ir: &AuthoringIr,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    dry_run: bool,
    allow_new_tag: bool,
) -> Result<AuthoringIrApplyReport, String> {
    let prefix = sanitize_identifier_part(&ir.prefix, "mod");
    let tag = sanitize_identifier_part(&ir.tag, "TAG").to_ascii_uppercase();
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut changed_files = Vec::new();

    validate_ir_schema(ir, &mut errors);

    if !ir.asset_renames.is_empty() {
        let cats = BTreeSet::from([
            GfxRegistrationCategory::Focus,
            GfxRegistrationCategory::Idea,
            GfxRegistrationCategory::Event,
            GfxRegistrationCategory::Decision,
        ]);
        let gfx_report =
            register_gfx_icons_with_renames_in(draft, mod_root, &prefix, &cats, &ir.asset_renames)?;
        for path in gfx_report.changed_files {
            changed_files.push(slash_path(path.strip_prefix(mod_root).unwrap_or(&path)));
        }
    }

    validate_authoring_ir_in(
        draft,
        mod_root,
        ir,
        &tag,
        game_index,
        options,
        allow_new_tag,
        &mut errors,
        &mut warnings,
    )?;

    let loc_path = if let Some(lang) = ir.language.as_deref().filter(|l| !l.trim().is_empty()) {
        let base =
            resolve_safe_localisation_path_in(draft, mod_root, &tag, Some(&prefix), game_index);
        let file_name = base
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or("generated_l_simp_chinese.yml")
            .replace("l_simp_chinese", &format!("l_{lang}"))
            .replace("l_english", &format!("l_{lang}"));
        mod_root.join("localisation").join(lang).join(file_name)
    } else {
        resolve_safe_localisation_path_in(draft, mod_root, &tag, Some(&prefix), game_index)
    };
    let loc_rel = slash_path(loc_path.strip_prefix(mod_root).unwrap_or(&loc_path));

    let generated_focus_ids = ir
        .focus_tree
        .as_ref()
        .map(|tree| tree.focuses.iter().map(|f| f.id.clone()).collect())
        .unwrap_or_default();
    let generated_idea_ids: Vec<String> = ir
        .ideas
        .iter()
        .map(|idea| normalize_ir_idea_id(&idea.id, ir.preserve_idea_ids))
        .collect();
    let generated_decision_ids: Vec<String> = ir
        .decisions
        .iter()
        .flat_map(|cat| cat.decisions.iter().map(|d| d.id.clone()))
        .collect();
    let generated_event_ids: Vec<String> = ir.events.iter().map(|ev| ev.id.clone()).collect();

    if !errors.is_empty() {
        return Ok(AuthoringIrApplyReport {
            schema: "hoi4skill.authoring_ir_apply.v1".to_string(),
            ok: errors.is_empty(),
            dry_run,
            preview_diff: None,
            mod_root: slash_path(mod_root),
            tag,
            prefix,
            localisation_file: loc_rel,
            changed_files,
            generated_focus_ids,
            generated_idea_ids,
            generated_decision_ids,
            generated_event_ids,
            errors,
            warnings,
        });
    }

    let mut loc_entries: BTreeMap<String, String> = BTreeMap::new();

    if let Some(tree) = &ir.focus_tree {
        if !tree.focuses.is_empty() {
            let tree_id = tree
                .tree_id
                .clone()
                .unwrap_or_else(|| format!("{prefix}_{tag}_focus_tree"));
            let rendered = render_ir_focus_tree(&tree_id, &tag, &tree.focuses);
            let focus_path = mod_root
                .join("common")
                .join("national_focus")
                .join(format!("{prefix}_{tag}_focus.txt"));
            if append_unique_blocks_in(
                draft,
                &focus_path,
                "# Generated national focus tree by hoi4skill apply-ir\n",
                &[(tree_id, rendered)],
            )? {
                changed_files.push(slash_path(
                    focus_path.strip_prefix(mod_root).unwrap_or(&focus_path),
                ));
            }
            for f in &tree.focuses {
                loc_entries.insert(f.id.clone(), f.title.clone());
                loc_entries.insert(format!("{}_desc", f.id), f.description.clone());
            }
        }
    }

    if !ir.ideas.is_empty() {
        let mut idea_blocks = Vec::new();
        for idea in &ir.ideas {
            let id = normalize_ir_idea_id(&idea.id, ir.preserve_idea_ids);
            idea_blocks.push((id.clone(), render_ir_idea_inner(idea, &id)));
            loc_entries.insert(id.clone(), idea.name.clone());
            loc_entries.insert(format!("{id}_desc"), idea.description.clone());
        }
        let idea_path = mod_root
            .join("common")
            .join("ideas")
            .join(format!("{prefix}_ideas.txt"));
        if append_ideas_to_country_wrapper_in(draft, &idea_path, &idea_blocks)? {
            changed_files.push(slash_path(
                idea_path.strip_prefix(mod_root).unwrap_or(&idea_path),
            ));
        }
    }

    if !ir.decisions.is_empty() {
        let cat_path = mod_root
            .join("common")
            .join("decisions")
            .join("categories")
            .join(format!("{prefix}_categories.txt"));
        let dec_path = mod_root
            .join("common")
            .join("decisions")
            .join(format!("{prefix}_decisions.txt"));
        let mut cat_blocks = Vec::new();
        let mut dec_blocks = Vec::new();
        for cat in &ir.decisions {
            cat_blocks.push((cat.id.clone(), render_ir_decision_category(cat)));
            loc_entries.insert(cat.id.clone(), cat.name.clone());
            if let Some(desc) = &cat.description {
                loc_entries.insert(format!("{}_desc", cat.id), desc.clone());
            }
            if !cat.decisions.is_empty() {
                dec_blocks.push((cat.id.clone(), render_ir_decision_category_decisions(cat)));
                for dec in &cat.decisions {
                    loc_entries.insert(dec.id.clone(), dec.name.clone());
                    if let Some(desc) = &dec.description {
                        loc_entries.insert(format!("{}_desc", dec.id), desc.clone());
                    }
                }
            }
        }
        if append_unique_blocks_in(
            draft,
            &cat_path,
            "# Generated decision categories by hoi4skill apply-ir\n",
            &cat_blocks,
        )? {
            changed_files.push(slash_path(
                cat_path.strip_prefix(mod_root).unwrap_or(&cat_path),
            ));
        }
        if !dec_blocks.is_empty()
            && append_unique_blocks_in(
                draft,
                &dec_path,
                "# Generated decisions by hoi4skill apply-ir\n",
                &dec_blocks,
            )?
        {
            changed_files.push(slash_path(
                dec_path.strip_prefix(mod_root).unwrap_or(&dec_path),
            ));
        }
    }

    if !ir.events.is_empty() {
        let event_path = mod_root.join("events").join(format!("{prefix}_events.txt"));
        let mut namespaces = BTreeSet::new();
        let mut blocks = Vec::new();
        for ev in &ir.events {
            namespaces.insert(ev.namespace.clone());
            blocks.push((ev.id.clone(), render_ir_event(ev)));
            let title_key = format!("{}.t", ev.id);
            let desc_key = format!("{}.d", ev.id);
            loc_entries.insert(title_key, ev.title.clone());
            loc_entries.insert(desc_key, ev.description.clone());
            for (opt_idx, opt) in ev.options.iter().enumerate() {
                let opt_key = event_ir_option_key(&ev.id, opt_idx);
                loc_entries.insert(opt_key, opt.name.clone());
            }
        }
        let mut header = String::from("# Generated events by hoi4skill apply-ir\n");
        for ns in &namespaces {
            header.push_str(&format!("add_namespace = {ns}\n"));
        }
        if append_unique_blocks_in(draft, &event_path, &header, &blocks)? {
            changed_files.push(slash_path(
                event_path.strip_prefix(mod_root).unwrap_or(&event_path),
            ));
        }
    }

    if !ir.scripted_effects.is_empty() {
        let path = mod_root
            .join("common")
            .join("scripted_effects")
            .join(format!("{prefix}_scripted_effects.txt"));
        let blocks = ir
            .scripted_effects
            .iter()
            .map(|item| {
                (
                    item.id.clone(),
                    format!(
                        "{} = {{\n{}}}\n",
                        item.id,
                        render_clausewitz_stmts(&item.body, "\t")
                    ),
                )
            })
            .collect::<Vec<_>>();
        if append_unique_blocks_in(
            draft,
            &path,
            "# Generated scripted effects by hoi4skill apply-ir\n",
            &blocks,
        )? {
            changed_files.push(slash_path(path.strip_prefix(mod_root).unwrap_or(&path)));
        }
    }

    if !ir.scripted_triggers.is_empty() {
        let path = mod_root
            .join("common")
            .join("scripted_triggers")
            .join(format!("{prefix}_scripted_triggers.txt"));
        let blocks = ir
            .scripted_triggers
            .iter()
            .map(|item| {
                (
                    item.id.clone(),
                    format!(
                        "{} = {{\n{}}}\n",
                        item.id,
                        render_clausewitz_stmts(&item.body, "\t")
                    ),
                )
            })
            .collect::<Vec<_>>();
        if append_unique_blocks_in(
            draft,
            &path,
            "# Generated scripted triggers by hoi4skill apply-ir\n",
            &blocks,
        )? {
            changed_files.push(slash_path(path.strip_prefix(mod_root).unwrap_or(&path)));
        }
    }

    if !loc_entries.is_empty() && append_localisation_entries_in(draft, &loc_path, &loc_entries)? {
        changed_files.push(loc_rel.clone());
    }

    Ok(AuthoringIrApplyReport {
        schema: "hoi4skill.authoring_ir_apply.v1".to_string(),
        ok: errors.is_empty(),
        dry_run,
        preview_diff: None,
        mod_root: slash_path(mod_root),
        tag,
        prefix,
        localisation_file: loc_rel,
        changed_files,
        generated_focus_ids,
        generated_idea_ids,
        generated_decision_ids,
        generated_event_ids,
        errors,
        warnings,
    })
}

fn normalize_ir_idea_id(raw: &str, preserve: bool) -> String {
    let trimmed = raw.trim();
    if preserve || trimmed.ends_with("_idea") {
        trimmed.to_string()
    } else {
        format!("{trimmed}_idea")
    }
}

pub(crate) fn append_ideas_to_country_wrapper_in(
    draft: &mut Draft<'_>,
    path: &Path,
    blocks: &[(String, String)],
) -> Result<bool, String> {
    let inner: String = blocks.iter().map(|(_, block)| block.as_str()).collect();
    if !draft.exists(path) {
        let content = format!(
            "# Generated ideas by hoi4skill apply-ir\nideas = {{\n\tcountry = {{\n{inner}\t}}\n}}\n"
        );
        draft.write(path, content)?;
        return Ok(true);
    }
    let text = draft.text(path)?;
    let mut to_add = String::new();
    for (id, block) in blocks {
        if !text.contains(&format!("{id} =")) {
            to_add.push_str(block);
        }
    }
    if to_add.is_empty() {
        return Ok(false);
    }
    if let Some(close) = text.rfind('}') {
        if let Some(inner_close) = text[..close].rfind('}') {
            let mut updated = String::new();
            updated.push_str(&text[..inner_close]);
            if !updated.ends_with('\n') {
                updated.push('\n');
            }
            updated.push_str(&to_add);
            updated.push_str(&text[inner_close..]);
            draft.write(path, updated)?;
            return Ok(true);
        }
    }
    let updated = format!("{text}\nideas = {{\n\tcountry = {{\n{to_add}\t}}\n}}\n");
    draft.write(path, updated)?;
    Ok(true)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn validate_authoring_ir_in(
    draft: &mut Draft<'_>,
    mod_root: &Path,
    ir: &AuthoringIr,
    tag: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    allow_new_tag: bool,
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> Result<(), String> {
    if options.strict_code_index && game_index.is_none() {
        errors.push("strict AuthoringIr validation requires --game-root".to_string());
        return Ok(());
    }
    let local_sprites = scan_sprites_in(draft, mod_root)?
        .into_iter()
        .map(|s| s.name)
        .collect::<BTreeSet<_>>();

    validate_ir_content(
        mod_root,
        ir,
        tag,
        game_index,
        options,
        allow_new_tag,
        &local_sprites,
        errors,
        warnings,
        draft.cancel(),
    )
    .map_err(|e| e.to_string())
}

fn validate_ir_schema(ir: &AuthoringIr, errors: &mut Vec<String>) {
    if ir.schema != AUTHORING_IR_SCHEMA {
        errors.push(format!(
            "unsupported AuthoringIr schema `{}`; expected `{AUTHORING_IR_SCHEMA}`",
            ir.schema
        ));
    }
}

/// Validate the request against the effective index, without scanning a mod directory.
pub fn validate_authoring_ir_in_memory(
    ir: &AuthoringIr,
    index: &GameIndex,
    options: ValidationOptions,
    allow_new_tag: bool,
    cancel: &dyn CancelProbe,
) -> EngineResult<Reporter> {
    cancel.check()?;
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    validate_ir_schema(ir, &mut errors);
    let tag = sanitize_identifier_part(&ir.tag, "TAG").to_ascii_uppercase();
    validate_ir_content(
        Path::new("."),
        ir,
        &tag,
        Some(index),
        options,
        allow_new_tag,
        &BTreeSet::new(),
        &mut errors,
        &mut warnings,
        cancel,
    )?;
    let mut report = Reporter::default();
    for msg in errors {
        report.error(msg)
    }
    for msg in warnings {
        report.warn(msg)
    }
    Ok(report)
}

fn validate_ir_content(
    mod_root: &Path,
    ir: &AuthoringIr,
    tag: &str,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
    allow_new_tag: bool,
    local_sprites: &BTreeSet<String>,
    errors: &mut Vec<String>,
    warnings: &mut Vec<String>,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    if let Some(index) = game_index {
        if !allow_new_tag
            && !index.country_tags.is_empty()
            && !index.country_tags.contains(tag)
            && !is_dynamic_tag_ref(tag)
        {
            errors.push(format!(
                "country tag `{tag}` is not in GameIndex; pass --allow-new-tag only if explicitly creating a new country"
            ));
        }

        let mut reporter = Reporter::default();
        let virtual_path = mod_root.join("author_ir.json");

        if let Some(tree) = &ir.focus_tree {
            for focus in &tree.focuses {
                cancel.check()?;
                if !is_reference_identifier(&focus.id) {
                    errors.push(format!(
                        "focus id `{}` is not a valid ASCII identifier",
                        focus.id
                    ));
                }
                let icon_known = index.focus_goal_sprites.contains(&focus.icon)
                    || index.sprites.contains(&focus.icon)
                    || local_sprites.contains(&focus.icon);
                if options.strict_code_index && !icon_known {
                    errors.push(format!(
                        "focus `{}` references unindexed icon `{}`{}",
                        focus.id,
                        focus.icon,
                        related_code_symbols_text(index, &focus.icon, Some("sprite"))
                    ));
                }
                check_ir_stmts_effect(
                    &virtual_path,
                    &focus.id,
                    &focus.completion_reward,
                    index,
                    options,
                    &mut reporter,
                );
                check_ir_stmts_effect(
                    &virtual_path,
                    &focus.id,
                    &focus.select_effect,
                    index,
                    options,
                    &mut reporter,
                );
                check_ir_stmts_trigger(
                    &virtual_path,
                    &focus.id,
                    &focus.available,
                    index,
                    options,
                    &mut reporter,
                );
                check_ir_stmts_trigger(
                    &virtual_path,
                    &focus.id,
                    &focus.bypass,
                    index,
                    options,
                    &mut reporter,
                );
                check_ir_stmts_trigger(
                    &virtual_path,
                    &focus.id,
                    &focus.allow_branch,
                    index,
                    options,
                    &mut reporter,
                );
            }
        }

        for idea in &ir.ideas {
            cancel.check()?;
            let bare_pic = idea
                .picture
                .strip_prefix("GFX_idea_")
                .unwrap_or(&idea.picture);
            let full_sprite = format!("GFX_idea_{bare_pic}");
            let pic_known = index.idea_pictures.contains(bare_pic)
                || index.sprites.contains(&full_sprite)
                || local_sprites.contains(&full_sprite);
            if options.strict_code_index && !pic_known {
                errors.push(format!(
                    "idea `{}` references unindexed picture `{}` (expected sprite `{full_sprite}`){}",
                    idea.id,
                    idea.picture,
                    related_code_symbols_text(index, &full_sprite, Some("sprite"))
                ));
            }
            for key in idea.modifier.keys() {
                cancel.check()?;
                check_ir_modifier_key(&idea.id, key, index, options, errors);
            }
            for tm in &idea.targeted_modifier {
                cancel.check()?;
                if !index.country_tags.is_empty() && !index.country_tags.contains(&tm.tag) {
                    errors.push(format!(
                        "idea `{}` targeted_modifier references unknown tag `{}`",
                        idea.id, tm.tag
                    ));
                }
                for key in tm.modifiers.keys() {
                    cancel.check()?;
                    check_ir_modifier_key(&idea.id, key, index, options, errors);
                }
            }
            check_ir_stmts_trigger(
                &virtual_path,
                &idea.id,
                &idea.allowed,
                index,
                options,
                &mut reporter,
            );
            check_ir_stmts_trigger(
                &virtual_path,
                &idea.id,
                &idea.allowed_civil_war,
                index,
                options,
                &mut reporter,
            );
            check_ir_stmts_trigger(
                &virtual_path,
                &idea.id,
                &idea.cancel,
                index,
                options,
                &mut reporter,
            );
            check_ir_stmts_effect(
                &virtual_path,
                &idea.id,
                &idea.on_add,
                index,
                options,
                &mut reporter,
            );
            check_ir_stmts_effect(
                &virtual_path,
                &idea.id,
                &idea.on_remove,
                index,
                options,
                &mut reporter,
            );
        }

        for cat in &ir.decisions {
            cancel.check()?;
            check_ir_stmts_trigger(
                &virtual_path,
                &cat.id,
                &cat.allowed,
                index,
                options,
                &mut reporter,
            );
            check_ir_stmts_trigger(
                &virtual_path,
                &cat.id,
                &cat.visible,
                index,
                options,
                &mut reporter,
            );
            for dec in &cat.decisions {
                cancel.check()?;
                for key in dec.modifier.keys() {
                    cancel.check()?;
                    check_ir_modifier_key(&dec.id, key, index, options, errors);
                }
                check_ir_stmts_trigger(
                    &virtual_path,
                    &dec.id,
                    &dec.allowed,
                    index,
                    options,
                    &mut reporter,
                );
                check_ir_stmts_trigger(
                    &virtual_path,
                    &dec.id,
                    &dec.visible,
                    index,
                    options,
                    &mut reporter,
                );
                check_ir_stmts_trigger(
                    &virtual_path,
                    &dec.id,
                    &dec.available,
                    index,
                    options,
                    &mut reporter,
                );
                check_ir_stmts_effect(
                    &virtual_path,
                    &dec.id,
                    &dec.complete_effect,
                    index,
                    options,
                    &mut reporter,
                );
                check_ir_stmts_effect(
                    &virtual_path,
                    &dec.id,
                    &dec.remove_effect,
                    index,
                    options,
                    &mut reporter,
                );
            }
        }

        for ev in &ir.events {
            cancel.check()?;
            if let Some(pic) = &ev.picture {
                let pic_known = index.event_pictures.contains(pic)
                    || index.sprites.contains(pic)
                    || local_sprites.contains(pic);
                if options.strict_code_index && !pic_known {
                    errors.push(format!(
                        "event `{}` references unindexed picture `{pic}`{}",
                        ev.id,
                        related_code_symbols_text(index, pic, Some("sprite"))
                    ));
                }
            }
            check_ir_stmts_trigger(
                &virtual_path,
                &ev.id,
                &ev.trigger,
                index,
                options,
                &mut reporter,
            );
            check_ir_stmts_effect(
                &virtual_path,
                &ev.id,
                &ev.immediate,
                index,
                options,
                &mut reporter,
            );
            for opt in &ev.options {
                cancel.check()?;
                check_ir_stmts_trigger(
                    &virtual_path,
                    &ev.id,
                    &opt.trigger,
                    index,
                    options,
                    &mut reporter,
                );
                check_ir_stmts_effect(
                    &virtual_path,
                    &ev.id,
                    &opt.effects,
                    index,
                    options,
                    &mut reporter,
                );
            }
        }

        for eff in &ir.scripted_effects {
            cancel.check()?;
            check_ir_stmts_effect(
                &virtual_path,
                &eff.id,
                &eff.body,
                index,
                options,
                &mut reporter,
            );
        }
        for trig in &ir.scripted_triggers {
            cancel.check()?;
            check_ir_stmts_trigger(
                &virtual_path,
                &trig.id,
                &trig.body,
                index,
                options,
                &mut reporter,
            );
        }

        errors.extend(reporter.errors);
        warnings.extend(reporter.warnings);
    }

    cancel.check()
}

fn check_ir_modifier_key(
    context: &str,
    key: &str,
    index: &GameIndex,
    options: ValidationOptions,
    errors: &mut Vec<String>,
) {
    if !options.strict_code_index {
        return;
    }
    let lower = key.to_ascii_lowercase();
    if index.modifiers.is_empty() && index.observed_modifiers.is_empty() {
        errors.push(format!(
            "modifier context `{context}` uses `{key}`, but GameIndex has no indexed modifiers"
        ));
    } else if !index.modifiers.contains(key)
        && !index.modifiers.contains(&lower)
        && !index.observed_modifiers.contains(key)
        && !index.observed_modifiers.contains(&lower)
    {
        errors.push(format!(
            "modifier context `{context}` uses unindexed modifier `{key}`{}",
            related_code_symbols_text(index, key, Some("modifier"))
        ));
    }
}

fn check_ir_stmts_effect(
    path: &Path,
    context: &str,
    stmts: &[ClausewitzStmt],
    index: &GameIndex,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    if stmts.is_empty() {
        return;
    }
    let rendered = render_clausewitz_stmts(stmts, "");
    check_unknown_effect_keys(path, context, &rendered, Some(index), options, reporter);
    check_ir_stmt_semantic_refs(context, stmts, index, options, reporter);
}

fn check_ir_stmts_trigger(
    path: &Path,
    context: &str,
    stmts: &[ClausewitzStmt],
    index: &GameIndex,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    if stmts.is_empty() {
        return;
    }
    let rendered = render_clausewitz_stmts(stmts, "");
    check_unknown_trigger_keys(path, context, &rendered, Some(index), options, reporter);
    check_ir_stmt_semantic_refs(context, stmts, index, options, reporter);
}

fn check_ir_stmt_semantic_refs(
    context: &str,
    stmts: &[ClausewitzStmt],
    index: &GameIndex,
    options: ValidationOptions,
    reporter: &mut Reporter,
) {
    for stmt in stmts {
        match stmt {
            ClausewitzStmt::Assign { key, value, .. } => {
                let val_str = value.as_str().unwrap_or("");
                if matches!(key.as_str(), "add_ideas" | "remove_ideas" | "has_idea")
                    && index.dynamic_modifiers.contains(val_str)
                {
                    reporter.error(format!(
                        "`{context}` passes dynamic modifier `{val_str}` to `{key}`; use `add_dynamic_modifier`/`remove_dynamic_modifier` or the scripted-effect protocol instead"
                    ));
                }
                if options.strict_code_index
                    && key == "add_technology"
                    && !index.technologies.is_empty()
                    && !index.technologies.contains(val_str)
                {
                    reporter.error(format!(
                        "`{context}` references unindexed technology `{val_str}`"
                    ));
                }
            }
            ClausewitzStmt::Block { key, body } => {
                if options.strict_code_index {
                    if let Ok(state_id) = key.parse::<i64>() {
                        if !index.state_ids.is_empty() && !index.state_ids.contains(&state_id) {
                            reporter.error(format!(
                                "`{context}` opens scope for non-existent state_id `{state_id}`"
                            ));
                        }
                    } else if key == "swap_ideas" {
                        for child in body {
                            if let ClausewitzStmt::Assign {
                                key: ck, value: cv, ..
                            } = child
                            {
                                let s = cv.as_str().unwrap_or("");
                                if matches!(ck.as_str(), "remove_idea" | "add_idea")
                                    && index.dynamic_modifiers.contains(s)
                                {
                                    reporter.error(format!(
                                        "`{context}` passes dynamic modifier `{s}` inside `swap_ideas`; use `add_dynamic_modifier`/`remove_dynamic_modifier`"
                                    ));
                                }
                            }
                        }
                    } else if key == "add_building_construction" {
                        for child in body {
                            if let ClausewitzStmt::Assign {
                                key: ck, value: cv, ..
                            } = child
                            {
                                if ck == "type" {
                                    let b = cv.as_str().unwrap_or("");
                                    if !index.buildings.is_empty() && !index.buildings.contains(b) {
                                        reporter.error(format!(
                                            "`{context}` references unindexed building `{b}`"
                                        ));
                                    }
                                }
                            }
                        }
                    } else if key == "add_resource" {
                        for child in body {
                            if let ClausewitzStmt::Assign {
                                key: ck, value: cv, ..
                            } = child
                            {
                                if ck == "type" {
                                    let r = cv.as_str().unwrap_or("");
                                    if !index.resources.is_empty() && !index.resources.contains(r) {
                                        reporter.error(format!(
                                            "`{context}` references unindexed resource `{r}`"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
                check_ir_stmt_semantic_refs(context, body, index, options, reporter);
            }
        }
    }
}

pub fn render_clausewitz_stmts(stmts: &[ClausewitzStmt], indent: &str) -> String {
    let mut out = String::new();
    for stmt in stmts {
        match stmt {
            ClausewitzStmt::Assign { key, cmp, value } => {
                let op = if cmp.trim().is_empty() {
                    "="
                } else {
                    cmp.trim()
                };
                out.push_str(&format!(
                    "{indent}{key} {op} {}\n",
                    render_clausewitz_json_value(value, indent)
                ));
            }
            ClausewitzStmt::Block { key, body } => {
                out.push_str(&format!("{indent}{key} = {{\n"));
                let child_indent = format!("{indent}\t");
                out.push_str(&render_clausewitz_stmts(body, &child_indent));
                out.push_str(&format!("{indent}}}\n"));
            }
        }
    }
    out
}

fn render_clausewitz_json_value(value: &serde_json::Value, indent: &str) -> String {
    match value {
        serde_json::Value::Null => "no".to_string(),
        serde_json::Value::Bool(b) => {
            if *b {
                "yes".to_string()
            } else {
                "no".to_string()
            }
        }
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() || trimmed.contains(char::is_whitespace) || trimmed.contains('"')
            {
                format!("\"{}\"", trimmed.replace('"', "\\\""))
            } else {
                trimmed.to_string()
            }
        }
        serde_json::Value::Array(items) => {
            let rendered: Vec<String> = items
                .iter()
                .map(|item| render_clausewitz_json_value(item, indent))
                .collect();
            format!("{{ {} }}", rendered.join(" "))
        }
        serde_json::Value::Object(map) => {
            let mut out = String::from("{\n");
            let child = format!("{indent}\t");
            for (k, v) in map {
                out.push_str(&format!(
                    "{child}{k} = {}\n",
                    render_clausewitz_json_value(v, &child)
                ));
            }
            out.push_str(&format!("{indent}}}"));
            out
        }
    }
}

fn render_ir_focus_tree(tree_id: &str, tag: &str, focuses: &[FocusIr]) -> String {
    let max_y = focuses.iter().map(|f| f.y).max().unwrap_or(0);
    let continuous_y = ((max_y + 3).max(7) * 140).max(1200);
    let mut out = String::new();
    out.push_str("focus_tree = {\n");
    out.push_str(&format!("\tid = {tree_id}\n"));
    out.push_str("\tcountry = {\n\t\tfactor = 0\n\t\tmodifier = {\n\t\t\tadd = 10\n");
    out.push_str(&format!("\t\t\ttag = {tag}\n"));
    out.push_str("\t\t}\n\t}\n");
    out.push_str("\tdefault = no\n");
    out.push_str(&format!(
        "\tcontinuous_focus_position = {{ x = 50 y = {continuous_y} }}\n"
    ));
    for f in focuses {
        out.push('\n');
        out.push_str("\tfocus = {\n");
        out.push_str(&format!("\t\tid = {}\n", f.id));
        out.push_str(&format!("\t\ticon = {}\n", f.icon));
        out.push_str(&format!("\t\tx = {}\n", f.x));
        out.push_str(&format!("\t\ty = {}\n", f.y));
        if let Some(rel) = &f.relative_position_id {
            out.push_str(&format!("\t\trelative_position_id = {rel}\n"));
        }
        for group in &f.prerequisites {
            if group.is_empty() {
                continue;
            }
            let inner = group
                .iter()
                .map(|p| format!("focus = {p}"))
                .collect::<Vec<_>>()
                .join(" ");
            out.push_str(&format!("\t\tprerequisite = {{ {inner} }}\n"));
        }
        for m in &f.mutually_exclusive {
            out.push_str(&format!("\t\tmutually_exclusive = {{ focus = {m} }}\n"));
        }
        out.push_str(&format!("\t\tcost = {}\n", fmt_float(f.cost)));
        let factor = f.ai_factor.unwrap_or(1.0);
        out.push_str(&format!(
            "\t\tai_will_do = {{\n\t\t\tfactor = {}\n\t\t}}\n",
            fmt_float(factor)
        ));
        if !f.allow_branch.is_empty() {
            out.push_str("\t\tallow_branch = {\n");
            out.push_str(&render_clausewitz_stmts(&f.allow_branch, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !f.available.is_empty() {
            out.push_str("\t\tavailable = {\n");
            out.push_str(&render_clausewitz_stmts(&f.available, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !f.bypass.is_empty() {
            out.push_str("\t\tbypass = {\n");
            out.push_str(&render_clausewitz_stmts(&f.bypass, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        out.push_str(&format!(
            "\t\tcancel_if_invalid = {}\n",
            if f.cancel_if_invalid { "yes" } else { "no" }
        ));
        out.push_str(&format!(
            "\t\tcontinue_if_invalid = {}\n",
            if f.continue_if_invalid { "yes" } else { "no" }
        ));
        out.push_str(&format!(
            "\t\tavailable_if_capitulated = {}\n",
            if f.available_if_capitulated {
                "yes"
            } else {
                "no"
            }
        ));
        if !f.select_effect.is_empty() {
            out.push_str("\t\tselect_effect = {\n");
            out.push_str(&render_clausewitz_stmts(&f.select_effect, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        out.push_str("\t\tcompletion_reward = {\n");
        out.push_str(&render_clausewitz_stmts(&f.completion_reward, "\t\t\t"));
        out.push_str("\t\t}\n");
        out.push_str("\t}\n");
    }
    out.push_str("}\n");
    out
}

fn render_ir_idea_inner(idea: &IdeaIr, id: &str) -> String {
    let bare_picture = idea
        .picture
        .strip_prefix("GFX_idea_")
        .unwrap_or(&idea.picture);
    let mut out = String::new();
    out.push_str(&format!("\t\t{id} = {{\n"));
    out.push_str(&format!("\t\t\tpicture = {bare_picture}\n"));
    if let Some(rc) = idea.removal_cost {
        out.push_str(&format!("\t\t\tremoval_cost = {rc}\n"));
    }
    if !idea.allowed.is_empty() {
        out.push_str("\t\t\tallowed = {\n");
        out.push_str(&render_clausewitz_stmts(&idea.allowed, "\t\t\t\t"));
        out.push_str("\t\t\t}\n");
    }
    if !idea.allowed_civil_war.is_empty() {
        out.push_str("\t\t\tallowed_civil_war = {\n");
        out.push_str(&render_clausewitz_stmts(
            &idea.allowed_civil_war,
            "\t\t\t\t",
        ));
        out.push_str("\t\t\t}\n");
    }
    if !idea.cancel.is_empty() {
        out.push_str("\t\t\tcancel = {\n");
        out.push_str(&render_clausewitz_stmts(&idea.cancel, "\t\t\t\t"));
        out.push_str("\t\t\t}\n");
    }
    if !idea.modifier.is_empty() {
        out.push_str("\t\t\tmodifier = {\n");
        for (k, v) in &idea.modifier {
            out.push_str(&format!("\t\t\t\t{k} = {}\n", fmt_float(*v)));
        }
        out.push_str("\t\t\t}\n");
    }
    for tm in &idea.targeted_modifier {
        out.push_str("\t\t\ttargeted_modifier = {\n");
        out.push_str(&format!("\t\t\t\ttag = {}\n", tm.tag));
        for (k, v) in &tm.modifiers {
            out.push_str(&format!("\t\t\t\t{k} = {}\n", fmt_float(*v)));
        }
        out.push_str("\t\t\t}\n");
    }
    if !idea.on_add.is_empty() {
        out.push_str("\t\t\ton_add = {\n");
        out.push_str(&render_clausewitz_stmts(&idea.on_add, "\t\t\t\t"));
        out.push_str("\t\t\t}\n");
    }
    if !idea.on_remove.is_empty() {
        out.push_str("\t\t\ton_remove = {\n");
        out.push_str(&render_clausewitz_stmts(&idea.on_remove, "\t\t\t\t"));
        out.push_str("\t\t\t}\n");
    }
    out.push_str("\t\t}\n");
    out
}

fn render_ir_decision_category(cat: &DecisionCategoryIr) -> String {
    let mut out = String::new();
    out.push_str(&format!("{} = {{\n", cat.id));
    if let Some(icon) = &cat.icon {
        out.push_str(&format!("\ticon = {icon}\n"));
    }
    if let Some(pic) = &cat.picture {
        out.push_str(&format!("\tpicture = {pic}\n"));
    }
    if let Some(priority) = cat.priority {
        out.push_str(&format!("\tpriority = {priority}\n"));
    }
    if !cat.allowed.is_empty() {
        out.push_str("\tallowed = {\n");
        out.push_str(&render_clausewitz_stmts(&cat.allowed, "\t\t"));
        out.push_str("\t}\n");
    }
    if !cat.visible.is_empty() {
        out.push_str("\tvisible = {\n");
        out.push_str(&render_clausewitz_stmts(&cat.visible, "\t\t"));
        out.push_str("\t}\n");
    }
    out.push_str("}\n");
    out
}

fn render_ir_decision_category_decisions(cat: &DecisionCategoryIr) -> String {
    let mut out = String::new();
    out.push_str(&format!("{} = {{\n", cat.id));
    for dec in &cat.decisions {
        out.push_str(&format!("\t{} = {{\n", dec.id));
        if let Some(icon) = &dec.icon {
            out.push_str(&format!("\t\ticon = {icon}\n"));
        }
        if let Some(cost) = dec.cost {
            out.push_str(&format!("\t\tcost = {cost}\n"));
        }
        if let Some(days) = dec.days_remove {
            out.push_str(&format!("\t\tdays_remove = {days}\n"));
        }
        if let Some(days) = dec.days_re_enable {
            out.push_str(&format!("\t\tdays_re_enable = {days}\n"));
        }
        if let Some(once) = dec.fire_only_once {
            out.push_str(&format!(
                "\t\tfire_only_once = {}\n",
                if once { "yes" } else { "no" }
            ));
        }
        if !dec.allowed.is_empty() {
            out.push_str("\t\tallowed = {\n");
            out.push_str(&render_clausewitz_stmts(&dec.allowed, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !dec.visible.is_empty() {
            out.push_str("\t\tvisible = {\n");
            out.push_str(&render_clausewitz_stmts(&dec.visible, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !dec.available.is_empty() {
            out.push_str("\t\tavailable = {\n");
            out.push_str(&render_clausewitz_stmts(&dec.available, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !dec.modifier.is_empty() {
            out.push_str("\t\tmodifier = {\n");
            for (k, v) in &dec.modifier {
                out.push_str(&format!("\t\t\t{k} = {}\n", fmt_float(*v)));
            }
            out.push_str("\t\t}\n");
        }
        if !dec.complete_effect.is_empty() {
            out.push_str("\t\tcomplete_effect = {\n");
            out.push_str(&render_clausewitz_stmts(&dec.complete_effect, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !dec.remove_effect.is_empty() {
            out.push_str("\t\tremove_effect = {\n");
            out.push_str(&render_clausewitz_stmts(&dec.remove_effect, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        let factor = dec.ai_factor.unwrap_or(1.0);
        out.push_str(&format!(
            "\t\tai_will_do = {{\n\t\t\tfactor = {}\n\t\t}}\n",
            fmt_float(factor)
        ));
        out.push_str("\t}\n");
    }
    out.push_str("}\n");
    out
}

fn event_ir_option_key(event_id: &str, idx: usize) -> String {
    let letter = (b'a' + (idx.min(25) as u8)) as char;
    if idx < 26 {
        format!("{event_id}.{letter}")
    } else {
        format!("{event_id}.opt_{}", idx + 1)
    }
}

fn render_ir_event(ev: &EventIr) -> String {
    let mut out = String::new();
    out.push_str(&format!("{} = {{\n", ev.kind));
    out.push_str(&format!("\tid = {}\n", ev.id));
    out.push_str(&format!("\ttitle = {}.t\n", ev.id));
    out.push_str(&format!("\tdesc = {}.d\n", ev.id));
    if let Some(pic) = &ev.picture {
        out.push_str(&format!("\tpicture = {pic}\n"));
    }
    out.push_str(&format!(
        "\tis_triggered_only = {}\n",
        if ev.is_triggered_only { "yes" } else { "no" }
    ));
    if ev.fire_only_once {
        out.push_str("\tfire_only_once = yes\n");
    }
    if ev.hidden {
        out.push_str("\thidden = yes\n");
    }
    if ev.major {
        out.push_str("\tmajor = yes\n");
    }
    if !ev.trigger.is_empty() {
        out.push_str("\ttrigger = {\n");
        out.push_str(&render_clausewitz_stmts(&ev.trigger, "\t\t"));
        out.push_str("\t}\n");
    }
    if !ev.immediate.is_empty() {
        out.push_str("\timmediate = {\n");
        out.push_str(&render_clausewitz_stmts(&ev.immediate, "\t\t"));
        out.push_str("\t}\n");
    }
    for (opt_idx, opt) in ev.options.iter().enumerate() {
        let opt_key = event_ir_option_key(&ev.id, opt_idx);
        out.push_str("\toption = {\n");
        out.push_str(&format!("\t\tname = {opt_key}\n"));
        if !opt.trigger.is_empty() {
            out.push_str("\t\ttrigger = {\n");
            out.push_str(&render_clausewitz_stmts(&opt.trigger, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !opt.effects.is_empty() {
            out.push_str(&render_clausewitz_stmts(&opt.effects, "\t\t"));
        }
        if let Some(factor) = opt.ai_chance_factor {
            out.push_str(&format!(
                "\t\tai_chance = {{\n\t\t\tfactor = {}\n\t\t}}\n",
                fmt_float(factor)
            ));
        }
        out.push_str("\t}\n");
    }
    out.push_str("}\n");
    out
}
