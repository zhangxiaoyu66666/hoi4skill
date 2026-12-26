use crate::*;

pub(crate) fn cmd_country_setup_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let tag = require_value(&map, "tag")?.to_ascii_uppercase();
    let create_new = map.flags.contains("create-new-tag")
        || map.flags.contains("new-country")
        || map.flags.contains("new-start-country");
    let reuse_existing = map.flags.contains("reuse-existing");
    let parent_roots = repeated_values(&map, "mod-path")
        .into_iter()
        .map(|path| resolve_mod_root(&normalize_path(path)?).map(|resolved| resolved.root))
        .collect::<hoi4skill_core::EngineResult<Vec<_>>>()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let roots = country_setup_roots(&target_root, &parent_roots, game_root.as_deref());

    let tag_matches = find_tag_matches(&roots, &tag)?;
    let country_file_matches = find_country_file_matches(&roots, &tag)?;
    let history_matches = find_history_country_matches(&roots, &tag)?;
    let flag_status = flag_triplet_status(&target_root, &tag);
    let mut blockers = Vec::new();
    let mut operations = Vec::new();
    if !create_new && !reuse_existing {
        blockers.push(
            "country setup needs explicit --create-new-tag or --reuse-existing authorization"
                .to_string(),
        );
    }
    if create_new && reuse_existing {
        blockers.push("--create-new-tag and --reuse-existing are mutually exclusive".to_string());
    }
    if create_new {
        if !tag_matches.is_empty() {
            blockers.push(format!("tag `{tag}` already exists in indexed roots"));
        }
        if !country_file_matches.is_empty() {
            blockers.push(format!(
                "country definition file for `{tag}` already exists"
            ));
        }
        if !history_matches.is_empty() {
            blockers.push(format!("history country file for `{tag}` already exists"));
        }
        if !flag_status.iter().all(|(_, exists)| *exists) {
            blockers.push(format!("flag triplet for `{tag}` is incomplete"));
        }
        operations.extend([
            format!("reserve new country tag `{tag}`"),
            format!("create common/country_tags entry for `{tag}`"),
            format!("create common/countries definition for `{tag}`"),
            format!("create history/countries file for `{tag}`"),
            "produce state ownership/controller impact list before any state write".to_string(),
            "choose character system from parent-mod style before leader write".to_string(),
        ]);
    }
    if reuse_existing {
        if tag_matches.is_empty() {
            blockers.push(format!(
                "cannot reuse `{tag}` because no indexed tag definition exists"
            ));
        }
        operations.push(format!(
            "reuse existing `{tag}`; forbid writes to common/country_tags, common/countries, history/countries unless user separately authorizes new country setup"
        ));
    }
    let ok = blockers.is_empty();
    let json = country_setup_plan_json(CountrySetupReport {
        ok,
        target_root: &target_root,
        tag: &tag,
        create_new,
        reuse_existing,
        tag_matches: &tag_matches,
        country_file_matches: &country_file_matches,
        history_matches: &history_matches,
        flag_status: &flag_status,
        operations: &operations,
        blockers: &blockers,
    });
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_country_setup_apply(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let evidence: CountrySetupInput = report_input::fields(&try_read_utf8_lossy(&input)?);
    let mut blockers = Vec::new();
    if !map.flags.contains("execute") {
        blockers.push("country-setup-apply requires --execute".to_string());
    }
    if !map.flags.contains("final-check") {
        blockers.push("country-setup-apply requires --final-check".to_string());
    }
    if evidence.schema.as_deref() != Some("hoi4skill.country_setup_plan.v1") {
        blockers.push("input is not a country-setup-plan report".to_string());
    }
    if evidence.ok != Some(true) {
        blockers.push("input country setup plan is not ok".to_string());
    }
    if !evidence.create_new_tag {
        blockers.push(
            "country-setup-apply only writes explicitly authorized new TAG plans".to_string(),
        );
    }
    if evidence.reuse_existing {
        blockers.push("reuse-existing plans must not write common/country_tags, common/countries, or history/countries".to_string());
    }
    let target_root = evidence
        .target_root
        .map(|path| normalize_path(&path))
        .transpose()?;
    let tag = evidence.tag.unwrap_or_default().to_ascii_uppercase();
    if target_root.is_none() {
        blockers.push("input plan is missing target_root".to_string());
    }
    if tag.len() != 3 || !tag.chars().all(|ch| ch.is_ascii_uppercase()) {
        blockers.push(format!(
            "invalid country tag `{tag}`; expected three uppercase ASCII letters"
        ));
    }
    let capital = value(&map, "capital").unwrap_or("1");
    if !capital.chars().all(|ch| ch.is_ascii_digit()) {
        blockers.push(format!(
            "invalid --capital `{capital}`; expected numeric state id"
        ));
    }
    let mut write_plan = Vec::new();
    if let Some(target_root) = target_root.as_ref() {
        let flag_status = flag_triplet_status(target_root, &tag);
        if !flag_status.iter().all(|(_, exists)| *exists) {
            blockers.push(format!("flag triplet for `{tag}` is incomplete"));
        }
        for (relative, content) in country_setup_skeleton_files(&tag, capital) {
            let path = target_root.join(Path::new(&relative));
            if path.exists() {
                blockers.push(format!(
                    "transaction target already exists and will not be overwritten: {}",
                    path.display()
                ));
            }
            write_plan.push((relative, path, content));
        }
    }

    let mut changed_files = Vec::new();
    let mut rollback_blockers = Vec::new();
    if blockers.is_empty() {
        match write_country_setup_transaction(&write_plan) {
            Ok(changed) => changed_files = changed,
            Err((err, changed)) => {
                rollback_blockers.push(err);
                rollback_blockers.extend(rollback_country_setup_files(&changed));
                blockers.push(
                    "country setup transaction failed and rollback was attempted".to_string(),
                );
                changed_files = changed
                    .into_iter()
                    .map(|path| path.display().to_string())
                    .collect();
            }
        }
    }

    let ok = blockers.is_empty();
    let report = country_setup_apply_json(
        &input,
        ok,
        &tag,
        capital,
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
struct CountrySetupInput {
    schema: Option<String>,
    ok: Option<bool>,
    target_root: Option<String>,
    create_new_tag: bool,
    reuse_existing: bool,
    tag: Option<String>,
}
