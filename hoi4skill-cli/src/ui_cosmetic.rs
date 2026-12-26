use crate::*;

pub(crate) fn cmd_ui_cosmetic_common_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let common_dir = require_value(&map, "common-dir")
        .or_else(|_| require_value(&map, "kind"))?
        .replace('\\', "/");
    if !UI_COSMETIC_COMMON_DIRS.contains(&common_dir.as_str()) {
        return Err(EngineError::Analysis(format!(
            "--common-dir {common_dir} is not in the P21 UI/cosmetic whitelist"
        )));
    }
    let id = value(&map, "id").unwrap_or("generated_ui_cosmetic");
    let asset = value(&map, "asset").map(str::to_string);
    let sprite = value(&map, "sprite").map(str::to_string);
    let parent_roots = repeated_values(&map, "mod-path")
        .into_iter()
        .map(|path| resolve_mod_root(&normalize_path(path)?).map(|resolved| resolved.root))
        .collect::<hoi4skill_core::EngineResult<Vec<_>>>()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let roots = ui_cosmetic_roots(&target_root, &parent_roots, game_root.as_deref());
    let template_evidence = ui_cosmetic_template_evidence(&roots, &common_dir)?;

    let mut blockers = Vec::new();
    let mut todos = Vec::new();
    if template_evidence
        .iter()
        .all(|entry| entry.starts_with("none:"))
    {
        todos.push(format!(
            "no parent/game template found for common/{common_dir}; output TODO only and do not execute"
        ));
    }
    let asset_status = asset
        .as_deref()
        .map(|asset| ui_cosmetic_asset_status(&roots, asset))
        .transpose()?;
    if let Some(status) = asset_status.as_ref() {
        if !status.exists {
            blockers.push(format!("asset `{}` does not exist", status.requested));
        }
        if !matches!(
            status.extension.as_deref(),
            Some("dds" | "tga" | "png" | "jpg" | "jpeg" | "webp")
        ) {
            blockers.push(format!(
                "asset `{}` has unsupported extension",
                status.requested
            ));
        }
    }
    let sprite_registered = if let Some(sprite) = sprite.as_deref() {
        if let Some(game_root) = game_root.as_ref() {
            let mut mod_paths = parent_roots.clone();
            mod_paths.push(target_root.clone());
            let index = build_game_index_with_mod_paths(game_root, &mod_paths)?;
            let found = index.sprites.contains(sprite);
            if !found {
                blockers.push(format!(
                    "sprite `{sprite}` is not registered in indexed roots"
                ));
            }
            Some(found)
        } else {
            todos.push("sprite registration check needs --game-root".to_string());
            None
        }
    } else {
        todos.push("no --sprite provided; resource registration remains TODO".to_string());
        None
    };

    let ok = blockers.is_empty();
    let json = ui_cosmetic_plan_json(UiCosmeticReport {
        ok,
        target_root: &target_root,
        common_dir: &common_dir,
        id,
        asset_status: asset_status.as_ref(),
        sprite: sprite.as_deref(),
        sprite_registered,
        template_evidence: &template_evidence,
        todos: &todos,
        blockers: &blockers,
    });
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_ui_cosmetic_common_apply(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let evidence: CosmeticInput = report_input::fields(&try_read_utf8_lossy(&input)?);
    let mut blockers = Vec::new();
    if !map.flags.contains("execute") {
        blockers.push("ui-cosmetic-common-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("ui-cosmetic-common-apply requires --final-check".to_string());
    }
    if evidence.schema.as_deref() != Some("hoi4skill.ui_cosmetic_common_plan.v1") {
        blockers.push("input is not a ui-cosmetic-common-plan report".to_string());
    }
    if evidence.ok != Some(true) {
        blockers.push("input UI/cosmetic plan is not ok".to_string());
    }
    let todos = evidence.todos;
    if !todos.is_empty() {
        blockers.push(format!(
            "input plan still has TODOs and must not execute: {}",
            todos.join("; ")
        ));
    }
    if evidence.sprite_registered != Some(true) {
        blockers.push("input plan must prove sprite_registered=true before apply".to_string());
    }
    let target_root = evidence
        .target_root
        .map(|path| normalize_path(&path))
        .transpose()?;
    let common_dir = evidence.common_dir.unwrap_or_default();
    if !UI_COSMETIC_COMMON_DIRS.contains(&common_dir.as_str()) {
        blockers.push(format!(
            "common_dir `{common_dir}` is not in the P21 UI/cosmetic whitelist"
        ));
    }
    let id = evidence
        .id
        .unwrap_or_else(|| "generated_ui_cosmetic".to_string());
    let sprite = evidence.sprite.unwrap_or_default();
    let asset = evidence.requested.unwrap_or_default();
    if target_root.is_none() {
        blockers.push("input plan is missing target_root".to_string());
    }
    let mut write_plan = Vec::new();
    if let Some(target_root) = target_root.as_ref() {
        let relative = format!(
            "common/{}/hoi4skill_{}_{}.txt",
            common_dir,
            sanitize_ui_cosmetic_file_stem(&id),
            common_dir
        );
        let path = target_root.join(Path::new(&relative));
        if path.exists() {
            blockers.push(format!(
                "transaction target already exists and will not be overwritten: {}",
                path.display()
            ));
        }
        write_plan.push((
            relative,
            path,
            ui_cosmetic_skeleton(&common_dir, &id, &sprite, &asset),
        ));
    }

    let mut changed_files = Vec::new();
    let mut rollback_blockers = Vec::new();
    if blockers.is_empty() {
        match write_ui_cosmetic_transaction(&write_plan) {
            Ok(changed) => changed_files = changed,
            Err((err, changed)) => {
                rollback_blockers.push(err);
                rollback_blockers.extend(rollback_ui_cosmetic_files(&changed));
                blockers
                    .push("UI/cosmetic transaction failed and rollback was attempted".to_string());
                changed_files = changed
                    .into_iter()
                    .map(|path| path.display().to_string())
                    .collect();
            }
        }
    }

    let ok = blockers.is_empty();
    let report = ui_cosmetic_apply_json(
        &input,
        ok,
        &common_dir,
        &id,
        &changed_files,
        &blockers,
        &rollback_blockers,
    );
    write_or_print(&report, value(&map, "output"))?;
    if (map.flags.contains("require-passed") || !blockers.is_empty()) && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct CosmeticInput {
    schema: Option<String>,
    ok: Option<bool>,
    target_root: Option<String>,
    sprite_registered: Option<bool>,
    todos: Vec<String>,
    common_dir: Option<String>,
    id: Option<String>,
    sprite: Option<String>,
    requested: Option<String>,
}
