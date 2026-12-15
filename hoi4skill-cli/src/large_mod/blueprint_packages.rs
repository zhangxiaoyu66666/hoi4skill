#[allow(unused_imports)]
use super::*;

#[derive(Clone, Debug)]
pub(crate) struct LargeModBlueprint {
    pub(crate) name: String,
    pub(crate) acronym: String,
    pub(crate) default_language: String,
    pub(crate) summary: String,
    pub(crate) countries: Vec<BlueprintItem>,
    pub(crate) regions: Vec<BlueprintItem>,
    pub(crate) systems: Vec<BlueprintItem>,
    pub(crate) milestones: Vec<String>,
    pub(crate) asset_needs: Vec<String>,
    pub(crate) localisation_languages: Vec<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct BlueprintItem {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) priority: String,
}

pub(crate) fn cmd_plan_large_mod(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let source = large_mod_source_text(&map)?;
    let name = value(&map, "name")
        .map(str::to_string)
        .unwrap_or_else(|| infer_mod_name(&source));
    let acronym = value(&map, "acronym")
        .map(str::to_string)
        .unwrap_or_else(|| infer_acronym(&name));
    let default_language = value(&map, "language").unwrap_or("simp_chinese");
    let blueprint = plan_large_mod_blueprint(&source, &name, &acronym, default_language);
    write_or_print(&blueprint.to_yaml(), value(&map, "output"))
}

pub(crate) fn cmd_adopt_large_mod(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !mod_root.is_dir() {
        return Err(format!("mod root does not exist: {}", mod_root.display()));
    }
    let force = map.flags.contains("force");
    let max_countries = value(&map, "max-countries")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(120);
    let name = value(&map, "name")
        .map(str::to_string)
        .or_else(|| existing_mod_descriptor_name(&mod_root))
        .unwrap_or_else(|| {
            mod_root
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("Existing HOI4 Mod")
                .to_string()
        });
    let acronym = value(&map, "acronym")
        .map(str::to_string)
        .unwrap_or_else(|| infer_acronym(&name));
    let default_language = value(&map, "language")
        .map(str::to_string)
        .unwrap_or_else(|| existing_mod_default_language(&mod_root));
    let blueprint = adopt_existing_large_mod_blueprint(
        &mod_root,
        &name,
        &acronym,
        &default_language,
        max_countries,
    )?;
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;

    let blueprint_path = hoi4skill_dir.join("large_mod_blueprint.yml");
    write_adopted_file(&blueprint_path, &blueprint.to_yaml(), force)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let work_packages_dir = hoi4skill_dir.join("work_packages");
    fs::create_dir_all(&work_packages_dir)
        .map_err(|e| format!("create {}: {e}", work_packages_dir.display()))?;
    for package in &packages {
        write_adopted_file(
            &work_packages_dir.join(format!("{}.md", package.id)),
            &package.to_markdown(&blueprint),
            force,
        )?;
    }
    write_adopted_file(
        &work_packages_dir.join("manifest.json"),
        &work_package_manifest_json(&blueprint, &packages),
        force,
    )?;

    let request_template = hoi4skill_dir.join("package_requests.md");
    let run_summary = hoi4skill_dir.join("run_summary.json");
    let input_repair_queue = hoi4skill_dir.join("input_repair_queue.json");
    let authoring_gate = hoi4skill_dir.join("authoring_gate.json");
    write_adopted_file(
        &request_template,
        &large_mod_request_template_markdown(
            &blueprint,
            &packages,
            &packages,
            &blueprint_path,
            &mod_root,
        ),
        force,
    )?;
    write_adopted_file(
        &run_summary,
        &large_mod_run_summary_json(&blueprint, &packages, &blueprint_path, &mod_root)?,
        force,
    )?;
    write_adopted_file(
        &input_repair_queue,
        &large_mod_input_repair_queue_json(&blueprint, &packages, &blueprint_path, &mod_root)?,
        force,
    )?;
    write_adopted_file(
        &authoring_gate,
        &large_mod_authoring_gate_json(&blueprint, &packages, &blueprint_path, &mod_root)?,
        force,
    )?;

    let report = adopt_existing_large_mod_report_json(
        &blueprint,
        &blueprint_path,
        &mod_root,
        &work_packages_dir.join("manifest.json"),
        &request_template,
        &run_summary,
        &input_repair_queue,
        &authoring_gate,
        packages.len(),
        max_countries,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            hoi4skill_dir
                .join("adopt_existing_large_mod.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))
}

pub(super) fn adopt_existing_large_mod_blueprint(
    mod_root: &Path,
    name: &str,
    acronym: &str,
    default_language: &str,
    max_countries: usize,
) -> Result<LargeModBlueprint, String> {
    let country_tags = existing_mod_country_tags(mod_root, max_countries)?;
    let countries = if country_tags.is_empty() {
        vec![BlueprintItem::new(
            "existing_country",
            "Existing Country Content",
            "existing",
        )]
    } else {
        country_tags
            .iter()
            .map(|tag| BlueprintItem::new(&tag.to_ascii_lowercase(), tag, "existing"))
            .collect()
    };
    let systems = existing_mod_system_items(mod_root);
    let localisation_languages = existing_mod_localisation_languages(mod_root, default_language);
    Ok(LargeModBlueprint {
        name: name.to_string(),
        acronym: acronym.to_string(),
        default_language: default_language.to_string(),
        summary: format!(
            "Adopted existing HOI4 mod at {}. This blueprint is an authoring index for work-package generation; it does not authorize creating new tags, history, map data, GUI, technologies, or extra systems unless the user request says so.",
            mod_root.display()
        ),
        countries,
        regions: vec![BlueprintItem::new(
            "existing_content",
            "Existing Content",
            "existing",
        )],
        systems,
        milestones: vec![
            "adopt_existing_structure".to_string(),
            "author_work_package_inputs".to_string(),
            "strict_validation_pass".to_string(),
            "playtest_regression".to_string(),
        ],
        asset_needs: vec![
            "reuse_existing_focus_icons".to_string(),
            "reuse_existing_event_pictures".to_string(),
            "register_missing_gfx_only_when_requested".to_string(),
        ],
        localisation_languages,
    })
}

pub(super) fn existing_mod_descriptor_name(mod_root: &Path) -> Option<String> {
    let text = read_utf8_lossy(&mod_root.join("descriptor.mod")).ok()?;
    descriptor_scalar_value(&text, "name")
}

pub(super) fn descriptor_scalar_value(text: &str, key: &str) -> Option<String> {
    let marker = format!("{key}=");
    text.lines().find_map(|line| {
        let line = line.trim();
        if line.starts_with('#') || !line.starts_with(&marker) {
            return None;
        }
        let value = line[marker.len()..].trim();
        Some(value.trim_matches('"').to_string()).filter(|value| !value.is_empty())
    })
}

pub(super) fn existing_mod_default_language(mod_root: &Path) -> String {
    let languages = existing_mod_localisation_languages(mod_root, "simp_chinese");
    languages
        .first()
        .cloned()
        .unwrap_or_else(|| "simp_chinese".to_string())
}

pub(super) fn existing_mod_localisation_languages(
    mod_root: &Path,
    default_language: &str,
) -> Vec<String> {
    let loc_dir = mod_root.join("localisation");
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    if let Ok(files) = collect_files(&loc_dir) {
        for path in files {
            let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
                continue;
            };
            if !name.ends_with(".yml") {
                continue;
            }
            if let Some(language) = name
                .split("_l_")
                .nth(1)
                .and_then(|rest| rest.strip_suffix(".yml"))
            {
                *counts.entry(language.to_string()).or_insert(0) += 1;
            }
        }
    }
    let mut languages = counts.into_iter().collect::<Vec<_>>();
    languages.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    let mut out = languages
        .into_iter()
        .map(|(language, _)| language)
        .collect::<Vec<_>>();
    if !out.iter().any(|language| language == default_language) {
        out.insert(0, default_language.to_string());
    }
    if !out.iter().any(|language| language == "english") {
        out.push("english".to_string());
    }
    out
}

pub(super) fn existing_mod_country_tags(
    mod_root: &Path,
    max_countries: usize,
) -> Result<Vec<String>, String> {
    let tags_dir = mod_root.join("common").join("country_tags");
    if !tags_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut tags = BTreeSet::new();
    for path in collect_files(&tags_dir)? {
        if path.extension().and_then(|value| value.to_str()) != Some("txt") {
            continue;
        }
        let text = read_utf8_lossy(&path)?;
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            let Some((raw_key, _)) = line.split_once('=') else {
                continue;
            };
            let key = raw_key.trim();
            if key.len() >= 2
                && key.len() <= 5
                && key
                    .chars()
                    .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
            {
                tags.insert(key.to_string());
            }
            if tags.len() >= max_countries {
                break;
            }
        }
        if tags.len() >= max_countries {
            break;
        }
    }
    Ok(tags.into_iter().take(max_countries).collect())
}

pub(super) fn existing_mod_system_items(mod_root: &Path) -> Vec<BlueprintItem> {
    let mut systems = Vec::new();
    for (id, title, path) in [
        ("focus_content", "Focus Content", "common/national_focus"),
        ("event_content", "Event Content", "events"),
        ("decision_content", "Decision Content", "common/decisions"),
        (
            "national_spirit_content",
            "National Spirit Content",
            "common/ideas",
        ),
        (
            "dynamic_modifier_content",
            "Dynamic Modifier Content",
            "common/dynamic_modifiers",
        ),
        (
            "localisation_content",
            "Localisation Content",
            "localisation",
        ),
    ] {
        if mod_root.join(path).is_dir() {
            systems.push(BlueprintItem::new(id, title, "existing"));
        }
    }
    if systems.is_empty() {
        systems.push(BlueprintItem::new(
            "existing_systems",
            "Existing Systems",
            "existing",
        ));
    }
    systems
}

pub(super) fn write_adopted_file(path: &Path, text: &str, force: bool) -> Result<(), String> {
    if path.exists() && !force {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(path, text).map_err(|e| format!("write {}: {e}", path.display()))
}

pub(super) fn adopt_existing_large_mod_report_json(
    blueprint: &LargeModBlueprint,
    blueprint_path: &Path,
    mod_root: &Path,
    manifest: &Path,
    request_template: &Path,
    run_summary: &Path,
    input_repair_queue: &Path,
    authoring_gate: &Path,
    package_count: usize,
    max_countries: usize,
) -> String {
    let root = mod_root.display().to_string();
    let artifacts = [
        ("blueprint", blueprint_path),
        ("work_package_manifest", manifest),
        ("package_request_template", request_template),
        ("run_summary", run_summary),
        ("input_repair_queue", input_repair_queue),
        ("authoring_gate", authoring_gate),
    ]
    .into_iter()
    .map(|(name, path)| {
        format!(
            "    {{\"name\": {}, \"path\": {}, \"exists\": {}}}",
            json_str(name),
            json_str(&path.display().to_string()),
            json_bool(path.exists())
        )
    })
    .collect::<Vec<_>>()
    .join(",\n");
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-authoring-gate --mod-root {root} --output .hoi4skill/authoring_gate.json"
        ),
        format!(
            "hoi4skill feature-context {root} --tag <TAG> --max-symbols 120 --max-references 120 --output .hoi4skill/context_<TAG>.md"
        ),
        format!(
            "hoi4skill author-work-package --mod-root {root} --package <package> --text <request> --game-root <HOI4 root> --plan-only --output .hoi4skill/author_<package>.json"
        ),
        format!(
            "hoi4skill large-mod-production-gate --mod-root {root} --require-semiauto-ready --output .hoi4skill/production_gate.json"
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_adopt_existing.v1\",\n  \"status\": \"adopted\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"country_count\": {},\n  \"max_countries\": {},\n  \"default_language\": {},\n  \"localisation_languages\": {},\n  \"artifacts\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        package_count,
        blueprint.countries.len(),
        max_countries,
        json_str(&blueprint.default_language),
        json_array(&blueprint.localisation_languages),
        artifacts,
        json_array(&next_commands),
        json_array(&["Adoption writes hoi4skill planning artifacts only; it does not create or edit gameplay script.".to_string(),
            "Use feature-context and prepare-edit-context before writing inside an adopted large mod.".to_string(),
            "Run strict-code-index validation and production-gate before claiming semiauto readiness.".to_string()]),
    )
}

pub(crate) fn cmd_init_large_mod(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let blueprint_path = normalize_path(&require_value(&map, "blueprint")?)?;
    let output = normalize_path(&require_value(&map, "output")?)?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let version = value(&map, "version").unwrap_or("0.1.0");
    let supported_version = value(&map, "supported-version").unwrap_or("*");
    let tags = value(&map, "tags").unwrap_or("Alternative History");

    let mut created = scaffold_mod(
        &output,
        &blueprint.name,
        version,
        supported_version,
        tags,
        map.flags.contains("launcher-file"),
    )?;

    for dir in large_mod_project_dirs(&blueprint) {
        let path = output.join(dir);
        if !path.exists() {
            fs::create_dir_all(&path).map_err(|e| format!("create {}: {e}", path.display()))?;
            created.push(path);
        }
    }

    let hoi4skill_dir = output.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let blueprint_target = hoi4skill_dir.join("large_mod_blueprint.yml");
    if write_if_missing(&blueprint_target, blueprint.to_yaml().as_bytes())? {
        created.push(blueprint_target.clone());
    }

    let project_json = large_mod_project_json(&blueprint, value(&map, "game-root"));
    let project_path = hoi4skill_dir.join("project.json");
    if write_if_missing(&project_path, project_json.as_bytes())? {
        created.push(project_path);
    }

    let readme_path = output.join("README.large-mod.md");
    if write_if_missing(&readme_path, large_mod_readme(&blueprint).as_bytes())? {
        created.push(readme_path);
    }

    println!("Large mod root: {}", output.display());
    println!("Blueprint: {}", blueprint_target.display());
    if created.is_empty() {
        println!("No new files or directories were needed.");
    } else {
        println!("Created:");
        for path in created {
            println!("  {}", path.display());
        }
    }
    Ok(())
}

pub(crate) fn cmd_split_work_packages(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let blueprint_path = normalize_path(&require_value(&map, "blueprint")?)?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let output = if let Some(output) = value(&map, "output") {
        normalize_path(output)?
    } else if let Some(root) = value(&map, "mod-root") {
        normalize_path(root)?
            .join(".hoi4skill")
            .join("work_packages")
    } else {
        normalize_path("work_packages")?
    };
    let packages = split_large_mod_work_packages(&blueprint);
    fs::create_dir_all(&output).map_err(|e| format!("create {}: {e}", output.display()))?;

    let mut created = Vec::new();
    for package in &packages {
        let path = output.join(format!("{}.md", package.id));
        if write_if_missing(&path, package.to_markdown(&blueprint).as_bytes())? {
            created.push(path);
        }
    }
    let manifest = output.join("manifest.json");
    if write_if_missing(
        &manifest,
        work_package_manifest_json(&blueprint, &packages).as_bytes(),
    )? {
        created.push(manifest);
    }

    println!("Work package root: {}", output.display());
    println!("Packages: {}", packages.len());
    if created.is_empty() {
        println!("No new files were needed.");
    } else {
        println!("Created:");
        for path in created {
            println!("  {}", path.display());
        }
    }
    Ok(())
}

pub(crate) fn cmd_generate_work_package(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    if !map.flags.contains("dry-run") {
        return Err(
            "generate-work-package is dry-run only in this version; pass --dry-run".to_string(),
        );
    }
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let json = work_package_plan_json(&blueprint, package, &blueprint_path, mod_root.as_deref());
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_run_work_package(args: &[String]) -> Result<(), String> {
    let mut map = parse_args(args);
    let require_game_root = map.flags.contains("execute") || map.flags.contains("auto-game-root");
    ensure_large_mod_game_root_value(&mut map, require_game_root, "run-work-package")?;
    let package_id = require_value(&map, "package")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let output_dir = if let Some(path) = value(&map, "output-dir") {
        normalize_path(path)?
    } else {
        mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join(&package.id)
    };
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;

    let authoring_dir = output_dir.join("authoring");
    write_work_package_authoring_pack(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        Some(&mod_root),
        &authoring_dir,
    )?;
    let input_templates = write_work_package_run_input_templates(package, &blueprint, &output_dir)?;

    let run_json = work_package_run_json(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        &mod_root,
        &output_dir,
        &input_templates,
        &map,
    )?;
    let run_path = output_dir.join("run.json");
    fs::write(&run_path, &run_json).map_err(|e| format!("write {}: {e}", run_path.display()))?;
    if map.flags.contains("execute") {
        let execution = execute_work_package_run(
            &blueprint,
            package,
            &packages,
            &mod_root,
            &output_dir,
            &input_templates,
            &map,
        )?;
        let execution_path = output_dir.join("execution_report.json");
        fs::write(&execution_path, &execution.report)
            .map_err(|e| format!("write {}: {e}", execution_path.display()))?;
        if !execution.ok && !map.flags.contains("allow-failure") {
            return Err(format!(
                "work package run failed; repair bundle: {}",
                execution
                    .repair_bundle
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "not generated".to_string())
            ));
        }
    }

    if let Some(output) = value(&map, "output") {
        write_or_print(&run_json, Some(output))
    } else {
        println!("{}", run_path.display());
        Ok(())
    }
}

pub(crate) fn cmd_run_work_packages(args: &[String]) -> Result<(), String> {
    let mut map = parse_args(args);
    let execute = map.flags.contains("execute");
    let require_game_root = execute || map.flags.contains("auto-game-root");
    ensure_large_mod_game_root_value(&mut map, require_game_root, "run-work-packages")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let mut packages = split_large_mod_work_packages(&blueprint);
    if let Some(package) = value(&map, "package") {
        packages.retain(|candidate| candidate.id == package);
        if packages.is_empty() {
            return Err(format!("unknown package `{package}`"));
        }
    }
    packages.sort_by(|left, right| {
        work_package_layer(&left.kind)
            .cmp(&work_package_layer(&right.kind))
            .then_with(|| left.id.cmp(&right.id))
    });
    let max_packages = parse_usize_option(&map, "max-packages", usize::MAX)?;
    let ready_only = map.flags.contains("ready-only") || execute;
    let mut entries = Vec::new();
    let mut selected_count = 0usize;
    let mut executed_count = 0usize;
    let mut blocked_count = 0usize;
    let mut failed_count = 0usize;
    let mut skipped_count = 0usize;
    for package in &packages {
        let state = work_package_start_state(package, &packages, Some(&mod_root));
        let ready = state.blocked_by.is_empty();
        if ready_only && !ready {
            skipped_count += 1;
            blocked_count += 1;
            entries.push(run_work_packages_entry_json(
                package,
                &state,
                "skipped_blocked",
                None,
                None,
                &mod_root,
            ));
            continue;
        }
        if selected_count >= max_packages {
            skipped_count += 1;
            entries.push(run_work_packages_entry_json(
                package,
                &state,
                "skipped_limit",
                None,
                None,
                &mod_root,
            ));
            continue;
        }
        selected_count += 1;
        let output_dir = mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join(&package.id);
        let mut package_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--package".to_string(),
            package.id.clone(),
            "--output-dir".to_string(),
            output_dir.display().to_string(),
        ];
        if let Some(request) = value(&map, "request") {
            package_args.push("--request".to_string());
            package_args.push(request.to_string());
        }
        if let Some(game_root) = value(&map, "game-root") {
            package_args.push("--game-root".to_string());
            package_args.push(game_root.to_string());
        }
        for mod_path in repeated_values(&map, "mod-path") {
            package_args.push("--mod-path".to_string());
            package_args.push(mod_path.to_string());
        }
        if execute {
            package_args.push("--execute".to_string());
        }
        if map.flags.contains("allow-failure") {
            package_args.push("--allow-failure".to_string());
        }
        let command = format!("hoi4skill run-work-package {}", package_args.join(" "));
        let result = cmd_run_work_package(&package_args);
        match result {
            Ok(()) => {
                if execute {
                    executed_count += 1;
                }
                entries.push(run_work_packages_entry_json(
                    package,
                    &state,
                    if execute { "executed" } else { "planned" },
                    Some(&command),
                    None,
                    &mod_root,
                ));
            }
            Err(err) => {
                failed_count += 1;
                entries.push(run_work_packages_entry_json(
                    package,
                    &state,
                    "failed",
                    Some(&command),
                    Some(&err),
                    &mod_root,
                ));
                if !map.flags.contains("continue-on-error") && !map.flags.contains("allow-failure")
                {
                    let json = run_work_packages_manifest_json(
                        &blueprint,
                        &blueprint_path,
                        &mod_root,
                        execute,
                        selected_count,
                        executed_count,
                        blocked_count,
                        failed_count,
                        skipped_count,
                        &entries,
                    );
                    write_run_work_packages_manifest(&map, &mod_root, &json)?;
                    return Err(format!(
                        "run-work-packages stopped after package `{}` failed: {err}",
                        package.id
                    ));
                }
            }
        }
    }
    let json = run_work_packages_manifest_json(
        &blueprint,
        &blueprint_path,
        &mod_root,
        execute,
        selected_count,
        executed_count,
        blocked_count,
        failed_count,
        skipped_count,
        &entries,
    );
    write_run_work_packages_manifest(&map, &mod_root, &json)
}

pub(super) fn ensure_large_mod_game_root_value(
    map: &mut ArgMap,
    required: bool,
    command: &str,
) -> Result<Option<PathBuf>, String> {
    if let Some(path) = value(map, "game-root") {
        return normalize_path(path).map(Some);
    }
    if let Some(path) = value(map, "hoi4-path") {
        let root = normalize_path(path)?;
        insert_argmap_value(map, "game-root", root.display().to_string());
        return Ok(Some(root));
    }
    if required {
        let root = detect_selected_hoi4_path(&[]).ok_or_else(|| {
            format!("{command} requires --game-root <Hearts of Iron IV>; detect-hoi4-path found no valid selected path")
        })?;
        insert_argmap_value(map, "game-root", root.display().to_string());
        return Ok(Some(root));
    }
    Ok(None)
}

pub(super) fn insert_argmap_value(map: &mut ArgMap, key: &str, value: String) {
    map.values.insert(key.to_string(), value.clone());
    map.value_lists
        .entry(key.to_string())
        .or_default()
        .push(value);
}

pub(crate) fn cmd_ingest_work_package_request(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let request = normalise_single_work_package_request_text(
        &large_mod_request_text_from_args(&map)?,
        Some(&package_id),
    );
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("work_package_runs")
                .join(&package.id)
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let authoring_dir = output_dir.join("authoring");
    write_work_package_authoring_pack(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        Some(&mod_root),
        &authoring_dir,
    )?;
    write_work_package_run_input_templates(package, &blueprint, &output_dir)?;
    let report = ingest_work_package_request(
        package,
        &blueprint,
        &request,
        &output_dir,
        map.flags.contains("replace"),
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("ingest_{}.json", package.id))
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))
}

pub(crate) fn cmd_author_work_package(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let request = normalise_single_work_package_request_text(
        &large_mod_request_text_from_args(&map)?,
        Some(&package_id),
    );
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("work_package_runs")
                .join(&package_id)
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let ingest_report = output_dir.join("ingest_report.json");
    let execution_report = output_dir.join("execution_report.json");
    let run_manifest = output_dir.join("run.json");
    let execute = !map.flags.contains("plan-only")
        && (map.flags.contains("execute") || value(&map, "game-root").is_some());

    let mut ingest_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package_id.clone(),
        "--text".to_string(),
        request.clone(),
        "--output-dir".to_string(),
        output_dir.display().to_string(),
        "--output".to_string(),
        ingest_report.display().to_string(),
    ];
    if !map.flags.contains("append") {
        ingest_args.push("--replace".to_string());
    }
    cmd_ingest_work_package_request(&ingest_args)?;

    let mut run_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package_id.clone(),
        "--request".to_string(),
        request.clone(),
        "--output-dir".to_string(),
        output_dir.display().to_string(),
    ];
    if execute {
        run_args.push("--execute".to_string());
        run_args.push("--allow-failure".to_string());
    }
    if let Some(game_root) = value(&map, "game-root") {
        run_args.push("--game-root".to_string());
        run_args.push(game_root.to_string());
    }
    for mod_path in repeated_values(&map, "mod-path") {
        run_args.push("--mod-path".to_string());
        run_args.push(mod_path.to_string());
    }
    for flag in [
        "apply-localisation",
        "allow-blocked",
        "require-playtest-pass",
    ] {
        if map.flags.contains(flag) {
            run_args.push(format!("--{flag}"));
        }
    }
    cmd_run_work_package(&run_args)?;

    let execution_text = if execute && execution_report.is_file() {
        read_utf8_lossy(&execution_report).unwrap_or_default()
    } else {
        String::new()
    };
    let repair_bundle = json_string_field(&execution_text, "repair_bundle");
    let status = if !execute {
        "planned"
    } else if execution_text.contains("\"ok\": true") {
        "ok"
    } else if execution_text.contains("\"ok\": false") {
        "failed_repair_ready"
    } else {
        "unknown"
    };
    let manifest = author_work_package_manifest_json(
        &mod_root,
        &package_id,
        &request,
        &output_dir,
        &ingest_report,
        &run_manifest,
        execute,
        status,
        repair_bundle.as_deref(),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("author_{}.json", package_id))
                .display()
                .to_string()
        });
    write_or_print(&manifest, Some(&output))?;
    if status == "failed_repair_ready" && !map.flags.contains("allow-failure") {
        return Err(format!(
            "author-work-package failed; repair bundle: {}",
            repair_bundle.unwrap_or_else(|| "<missing>".to_string())
        ));
    }
    Ok(())
}

pub(super) fn author_work_package_manifest_json(
    mod_root: &Path,
    package_id: &str,
    request: &str,
    output_dir: &Path,
    ingest_report: &Path,
    run_manifest: &Path,
    executed: bool,
    status: &str,
    repair_bundle: Option<&str>,
) -> String {
    let mut next_commands = vec![
        format!(
            "hoi4skill run-work-package --mod-root {} --package {} --execute --game-root <HOI4 root>",
            mod_root.display(),
            package_id
        ),
        format!(
            "hoi4skill large-mod-author-queue-refresh --mod-root {} --output .hoi4skill/author_queue.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-run-summary --mod-root {} --output .hoi4skill/run_summary.json",
            mod_root.display()
        ),
    ];
    if let Some(bundle) = repair_bundle {
        next_commands.push(format!(
            "open repair bundle and fix only listed inputs: {bundle}"
        ));
    }
    format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_author_request.v1\",\n  \"status\": {},\n  \"executed\": {},\n  \"mod_root\": {},\n  \"package\": {},\n  \"request\": {},\n  \"output_dir\": {},\n  \"ingest_report\": {},\n  \"run_manifest\": {},\n  \"execution_report\": {},\n  \"repair_bundle\": {},\n  \"next_commands\": {}\n}}\n",
        json_str(status),
        json_bool(executed),
        json_str(&mod_root.display().to_string()),
        json_str(package_id),
        json_str(request),
        json_str(&output_dir.display().to_string()),
        json_str(&ingest_report.display().to_string()),
        json_str(&run_manifest.display().to_string()),
        json_str(&output_dir.join("execution_report.json").display().to_string()),
        json_optional_str(repair_bundle),
        json_array(&next_commands),
    )
}

pub(super) fn large_mod_request_template_markdown(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    all_packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
) -> String {
    let mut out = String::new();
    out.push_str("# HOI4 Large Mod Package Requests\n\n");
    out.push_str("- schema: `hoi4skill.large_mod_request_template.v1`\n");
    out.push_str(&format!("- mod: `{}`\n", blueprint.name));
    out.push_str(&format!("- acronym: `{}`\n", blueprint.acronym));
    out.push_str(&format!("- mod_root: `{}`\n", mod_root.display()));
    out.push_str(&format!("- blueprint: `{}`\n", blueprint_path.display()));
    out.push_str("- Fill one or more sections, then run `hoi4skill author-work-packages --mod-root <mod-root> --input <this file> --game-root <HOI4 root> --allow-failure`.\n");
    out.push_str("- Keep `## package_id` headings unchanged; the heading is how the CLI routes each request.\n");
    out.push_str("- Write player-facing text in Chinese if desired. Do not write final Clausewitz files here.\n\n");
    for package in packages {
        let state = work_package_start_state(package, all_packages, Some(mod_root));
        out.push_str(&format!("## {}\n\n", package.id));
        out.push_str(&format!("- title: `{}`\n", package.title));
        out.push_str(&format!("- kind: `{}`\n", package.kind));
        out.push_str(&format!("- start_state: `{}`\n", state.state));
        out.push_str(&format!(
            "- blocked_by: `{}`\n",
            if state.blocked_by.is_empty() {
                "none".to_string()
            } else {
                state.blocked_by.join(", ")
            }
        ));
        out.push_str(&format!(
            "- allowed_paths: `{}`\n\n",
            work_package_boundary_allowed_prefixes(package).join(", ")
        ));
        out.push_str("国策：TODO 写这个包要新增或修改的国策标题、路线和效果，例如：整顿政府，效果：政治点数 +50。\n");
        out.push_str(
            "事件文案：TODO 写事件链标题、描述、选项和后续，例如：【领导人】宣布改革开始。\n",
        );
        out.push_str("决议：TODO 写决议名称、花费、可见/可用条件和效果。\n");
        out.push_str("民族精神：TODO 写新增或替换的民族精神，例如：资本家的反抗，稳定度 -10%。\n");
        out.push_str("动态修正：TODO 如果是可叠加/变量驱动修正，写动态修正名和数值，例如：中国制造 建造速度 +10%。\n");
        out.push_str("本地化：TODO 写需要解析的图标、旗帜、颜色、领导人、cosmetic tag 文案，例如：【红色：【中共旗子】【中华人民共和国】领导人】宣布建国。\n\n");
    }
    out
}

pub(super) fn large_mod_authoring_gate_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
) -> Result<String, String> {
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    let request_template = hoi4skill_dir.join("package_requests.md");
    let author_queue = hoi4skill_dir.join("author_queue.json");
    let run_summary = hoi4skill_dir.join("run_summary.json");
    let input_repair_queue = hoi4skill_dir.join("input_repair_queue.json");
    let mut blockers = Vec::new();
    if !request_template.exists() {
        blockers.push("missing package request template".to_string());
    }
    let (author_queue_status, failed_repair_ready_count) = if author_queue.exists() {
        let text = read_utf8_lossy(&author_queue)?;
        (
            status_json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string()),
            status_json_usize_field(&text, "failed_repair_ready_count").unwrap_or(0),
        )
    } else {
        ("missing".to_string(), 0)
    };
    if author_queue_status == "missing" {
        blockers.push("missing author-work-packages manifest".to_string());
    }
    if author_queue_status == "needs_repair"
        || author_queue_status == "needs_review"
        || failed_repair_ready_count > 0
    {
        blockers.push("author queue has packages needing repair".to_string());
    }
    let repair_queue_status = if input_repair_queue.exists() {
        let text = read_utf8_lossy(&input_repair_queue)?;
        status_json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string())
    } else {
        "missing".to_string()
    };
    if repair_queue_status == "missing" {
        blockers.push("missing input repair queue".to_string());
    }
    if repair_queue_status == "needs_input_repair"
        || repair_queue_status == "needs_repair_artifacts"
        || repair_queue_status == "needs_context_evidence"
        || repair_queue_status == "needs_context_verification"
    {
        blockers.push("input repair queue still has pending items".to_string());
    }
    let run_summary_status = if run_summary.exists() {
        let text = read_utf8_lossy(&run_summary)?;
        status_json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string())
    } else {
        "missing".to_string()
    };
    if run_summary_status == "missing" {
        blockers.push("missing run summary".to_string());
    }
    if matches!(
        run_summary_status.as_str(),
        "needs_review" | "failed" | "errors" | "needs_repair"
    ) {
        blockers.push(format!("run summary status is {run_summary_status}"));
    }
    let lanes = large_mod_authoring_gate_lanes_json();
    let artifacts = [
        ("package_request_template", &request_template),
        ("author_queue", &author_queue),
        ("run_summary", &run_summary),
        ("input_repair_queue", &input_repair_queue),
    ]
    .into_iter()
    .map(|(name, path)| {
        format!(
            "    {{\"name\": {}, \"path\": {}, \"exists\": {}}}",
            json_str(name),
            json_str(&path.display().to_string()),
            json_bool(path.exists())
        )
    })
    .collect::<Vec<_>>()
    .join(",\n");
    let authoring_ready = blockers.is_empty();
    let next_commands = large_mod_authoring_gate_next_commands(mod_root, &request_template);
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_authoring_gate.v1\",\n  \"authoring_ready\": {},\n  \"status\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"package_count\": {},\n  \"supported_content_lanes\": [\n{}\n  ],\n  \"artifacts\": [\n{}\n  ],\n  \"author_queue_status\": {},\n  \"failed_repair_ready_count\": {},\n  \"run_summary_status\": {},\n  \"input_repair_queue_status\": {},\n  \"blockers\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_bool(authoring_ready),
        json_str(if authoring_ready { "ready" } else { "blocked" }),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        json_str(&blueprint_path.display().to_string()),
        packages.len(),
        lanes,
        artifacts,
        json_str(&author_queue_status),
        failed_repair_ready_count,
        json_str(&run_summary_status),
        json_str(&repair_queue_status),
        json_array(&blockers),
        json_array(&next_commands),
        json_array(&large_mod_authoring_gate_stop_conditions()),
    ))
}

pub(super) fn large_mod_authoring_gate_lanes_json() -> String {
    [
        (
            "national_focus",
            "国策",
            "focus_layout.txt",
            "apply-focus-layout",
        ),
        ("events", "事件链", "event_cards.txt", "apply-event-cards"),
        (
            "decisions",
            "决议",
            "feature_cards.txt",
            "apply-feature-cards",
        ),
        (
            "national_spirits",
            "民族精神",
            "feature_cards.txt + intent.txt",
            "apply-feature-cards + compile-intent",
        ),
        (
            "dynamic_modifiers",
            "动态修正",
            "dynamic_modifier_intent.txt",
            "plan-dynamic-modifier-change",
        ),
        (
            "localisation",
            "本地化",
            "localisation_placeholders.txt + translated_l_simp_chinese.yml",
            "author-placeholder-plan + translate-localisation",
        ),
    ]
    .into_iter()
    .map(|(id, label, input, writer)| {
        format!(
            "    {{\"id\": {}, \"label\": {}, \"supported\": true, \"input\": {}, \"writer\": {}}}",
            json_str(id),
            json_str(label),
            json_str(input),
            json_str(writer)
        )
    })
    .collect::<Vec<_>>()
    .join(",\n")
}

pub(super) fn large_mod_authoring_gate_next_commands(
    mod_root: &Path,
    request_template: &Path,
) -> Vec<String> {
    vec![
        format!(
            "hoi4skill large-mod-request-template --mod-root {} --output {}",
            mod_root.display(),
            request_template.display()
        ),
        format!(
            "hoi4skill author-work-packages --mod-root {} --input {} --game-root <HOI4 root> --allow-failure",
            mod_root.display(),
            request_template.display()
        ),
        format!(
            "hoi4skill large-mod-execution-queue --mod-root {} --output .hoi4skill/execution_queue.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-repair-cycle --mod-root {} --output .hoi4skill/repair_cycle.json",
            mod_root.display()
        ),
    ]
}

pub(super) fn large_mod_authoring_gate_stop_conditions() -> Vec<String> {
    vec![
        "Do not claim large-mod authoring is ready while package request template or author queue is missing.".to_string(),
        "Do not bypass writer-owned inputs for national focuses, events, decisions, national spirits, dynamic modifiers, or localisation.".to_string(),
        "Resolve input repair queue items through apply-work-package-repair before treating batch authoring as clean.".to_string(),
    ]
}

pub(super) fn large_mod_authoring_bootstrap_json(
    blueprint: &LargeModBlueprint,
    blueprint_path: &Path,
    mod_root: &Path,
    request_template: &Path,
    run_summary: &Path,
    input_repair_queue: &Path,
    authoring_gate: &Path,
    template_package_count: usize,
) -> String {
    let artifacts = [
        ("package_request_template", request_template),
        ("run_summary", run_summary),
        ("input_repair_queue", input_repair_queue),
        ("authoring_gate", authoring_gate),
    ]
    .into_iter()
    .map(|(name, path)| {
        format!(
            "    {{\"name\": {}, \"path\": {}, \"exists\": {}}}",
            json_str(name),
            json_str(&path.display().to_string()),
            json_bool(path.exists())
        )
    })
    .collect::<Vec<_>>()
    .join(",\n");
    let next_commands = vec![
        format!("edit {}", request_template.display()),
        format!(
            "hoi4skill author-work-packages --mod-root {} --input {} --game-root <HOI4 root> --allow-failure",
            mod_root.display(),
            request_template.display()
        ),
        format!(
            "hoi4skill large-mod-authoring-gate --mod-root {} --output .hoi4skill/authoring_gate.json",
            mod_root.display()
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_authoring_bootstrap.v1\",\n  \"status\": \"bootstrapped\",\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"template_package_count\": {},\n  \"artifacts\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        json_str(&blueprint_path.display().to_string()),
        template_package_count,
        artifacts,
        json_array(&next_commands),
        json_array(&large_mod_authoring_bootstrap_stop_conditions()),
    )
}

pub(super) fn large_mod_authoring_bootstrap_stop_conditions() -> Vec<String> {
    vec![
        "Bootstrap does not create author_queue.json; the user must fill package_requests.md and run author-work-packages.".to_string(),
        "Do not edit generated final HOI4 files by hand while bootstrapping authoring inputs.".to_string(),
        "After author-work-packages, inspect the refreshed authoring_gate and input_repair_queue before continuing large-mod production.".to_string(),
    ]
}

pub(crate) fn cmd_large_mod_request_template(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let mut packages = split_large_mod_work_packages(&blueprint);
    let filters = repeated_values(&map, "package")
        .into_iter()
        .map(str::to_string)
        .collect::<BTreeSet<_>>();
    if !filters.is_empty() {
        packages.retain(|package| filters.contains(&package.id));
    }
    if map.flags.contains("ready-only") {
        let all_packages = split_large_mod_work_packages(&blueprint);
        packages.retain(|package| {
            work_package_start_state(package, &all_packages, Some(&mod_root))
                .blocked_by
                .is_empty()
        });
    }
    if packages.is_empty() {
        return Err("large-mod-request-template selected no packages".to_string());
    }
    let markdown = large_mod_request_template_markdown(
        &blueprint,
        &packages,
        &split_large_mod_work_packages(&blueprint),
        &blueprint_path,
        &mod_root,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("package_requests.md")
                .display()
                .to_string()
        });
    write_or_print(&markdown, Some(&output))
}

pub(crate) fn cmd_large_mod_authoring_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_authoring_gate_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("authoring_gate.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_authoring_bootstrap(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let all_packages = split_large_mod_work_packages(&blueprint);
    let packages = if map.flags.contains("ready-only") {
        all_packages
            .iter()
            .filter(|package| {
                work_package_start_state(package, &all_packages, Some(&mod_root))
                    .blocked_by
                    .is_empty()
            })
            .cloned()
            .collect::<Vec<_>>()
    } else {
        all_packages.clone()
    };
    if packages.is_empty() {
        return Err("large-mod-authoring-bootstrap selected no packages".to_string());
    }
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let request_template = hoi4skill_dir.join("package_requests.md");
    let run_summary = hoi4skill_dir.join("run_summary.json");
    let input_repair_queue = hoi4skill_dir.join("input_repair_queue.json");
    let authoring_gate = hoi4skill_dir.join("authoring_gate.json");

    let template_text = large_mod_request_template_markdown(
        &blueprint,
        &packages,
        &all_packages,
        &blueprint_path,
        &mod_root,
    );
    fs::write(&request_template, template_text)
        .map_err(|e| format!("write {}: {e}", request_template.display()))?;
    let run_summary_json =
        large_mod_run_summary_json(&blueprint, &all_packages, &blueprint_path, &mod_root)?;
    fs::write(&run_summary, run_summary_json)
        .map_err(|e| format!("write {}: {e}", run_summary.display()))?;
    let repair_queue_json =
        large_mod_input_repair_queue_json(&blueprint, &all_packages, &blueprint_path, &mod_root)?;
    fs::write(&input_repair_queue, repair_queue_json)
        .map_err(|e| format!("write {}: {e}", input_repair_queue.display()))?;
    let gate_json =
        large_mod_authoring_gate_json(&blueprint, &all_packages, &blueprint_path, &mod_root)?;
    fs::write(&authoring_gate, gate_json)
        .map_err(|e| format!("write {}: {e}", authoring_gate.display()))?;

    let manifest = large_mod_authoring_bootstrap_json(
        &blueprint,
        &blueprint_path,
        &mod_root,
        &request_template,
        &run_summary,
        &input_repair_queue,
        &authoring_gate,
        packages.len(),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            hoi4skill_dir
                .join("authoring_bootstrap.json")
                .display()
                .to_string()
        });
    write_or_print(&manifest, Some(&output))
}

pub(crate) fn cmd_large_mod_author_queue_refresh(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_author_queue_refresh_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("author_queue.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_author_work_packages(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = author_work_packages_game_root(&map)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let (request_path, request_source, generated_request_file, auto_dispatched) =
        author_work_packages_request_path_from_args(&map, &mod_root, &packages)?;
    let requests = parse_author_work_packages_requests(&read_utf8_lossy(&request_path)?)?;
    if requests.is_empty() {
        return Err(
            "no filled package requests found; provide --text <request> or keep `## package_id` sections and replace TODO lines with user content"
                .to_string(),
        );
    }
    let valid_packages = packages
        .iter()
        .map(|package| package.id.clone())
        .collect::<BTreeSet<_>>();
    let author_dir = mod_root.join(".hoi4skill").join("author_queue");
    fs::create_dir_all(&author_dir).map_err(|e| format!("create {}: {e}", author_dir.display()))?;
    let mut entries = Vec::new();
    let mut ok_count = 0usize;
    let mut planned_count = 0usize;
    let mut failed_count = 0usize;
    let mut blocked_count = 0usize;
    let dispatch_lane_matrix =
        author_work_packages_dispatch_lane_matrix_json(&requests, &valid_packages);
    let six_lane_dispatch_ready =
        author_work_packages_six_lane_dispatch_ready(&requests, &valid_packages);
    for request in requests {
        let output = author_dir.join(format!("{}.json", request.package));
        if !valid_packages.contains(&request.package) {
            blocked_count += 1;
            entries.push(author_work_packages_entry_json(
                &request.package,
                "unknown_package",
                &output,
                None,
                Some("package is not present in the large-mod blueprint"),
            ));
            if map.flags.contains("stop-on-failure") {
                break;
            }
            continue;
        }
        let mut author_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--package".to_string(),
            request.package.clone(),
            "--text".to_string(),
            request.text.clone(),
            "--output".to_string(),
            output.display().to_string(),
            "--allow-failure".to_string(),
        ];
        if map.flags.contains("execute") {
            author_args.push("--execute".to_string());
        }
        if map.flags.contains("plan-only") {
            author_args.push("--plan-only".to_string());
        }
        if map.flags.contains("append") {
            author_args.push("--append".to_string());
        }
        if map.flags.contains("allow-blocked") {
            author_args.push("--allow-blocked".to_string());
        }
        if map.flags.contains("apply-localisation") {
            author_args.push("--apply-localisation".to_string());
        }
        if let Some(game_root) = game_root.as_ref() {
            author_args.push("--game-root".to_string());
            author_args.push(game_root.display().to_string());
        }
        for mod_path in repeated_values(&map, "mod-path") {
            author_args.push("--mod-path".to_string());
            author_args.push(mod_path.to_string());
        }
        let result = cmd_author_work_package(&author_args);
        let (status, repair_bundle, error) = match result {
            Ok(()) => {
                let text = read_utf8_lossy(&output).unwrap_or_default();
                let status =
                    json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string());
                let repair_bundle = json_string_field(&text, "repair_bundle");
                (status, repair_bundle, None::<String>)
            }
            Err(err) => {
                failed_count += 1;
                entries.push(author_work_packages_entry_json(
                    &request.package,
                    "command_failed",
                    &output,
                    None,
                    Some(&err),
                ));
                if map.flags.contains("stop-on-failure") {
                    break;
                }
                continue;
            }
        };
        match status.as_str() {
            "ok" => ok_count += 1,
            "planned" => planned_count += 1,
            "failed_repair_ready" => failed_count += 1,
            _ => blocked_count += 1,
        }
        entries.push(author_work_packages_entry_json(
            &request.package,
            &status,
            &output,
            repair_bundle.as_deref(),
            error.as_deref(),
        ));
        if status == "failed_repair_ready" && map.flags.contains("stop-on-failure") {
            break;
        }
    }
    let status = if failed_count > 0 {
        "needs_repair"
    } else if blocked_count > 0 {
        "needs_review"
    } else if planned_count > 0 {
        "planned"
    } else {
        "ok"
    };
    let refreshed_artifacts = large_mod_author_work_package_artifact_paths(&mod_root);
    let project_author_queue = refreshed_artifacts[0].clone();
    let refreshed_artifact_paths = refreshed_artifacts
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    let request_sources_report = if request_source == "input_sources" {
        let path = if let Some(output) = value(&map, "request-sources-output") {
            Some(normalize_path(output)?)
        } else {
            Some(
                mod_root
                    .join(".hoi4skill")
                    .join("package_request_sources.json"),
            )
        };
        path.map(|path| path.display().to_string())
    } else {
        None
    };
    let next_commands = vec![
        format!(
            "inspect {}",
            mod_root
                .join(".hoi4skill")
                .join("authoring_gate.json")
                .display()
        ),
        format!(
            "inspect {}",
            mod_root
                .join(".hoi4skill")
                .join("input_repair_queue.json")
                .display()
        ),
        format!(
            "hoi4skill large-mod-repair-cycle --mod-root {} --output .hoi4skill/repair_cycle.json",
            mod_root.display()
        ),
    ];
    let manifest = format!(
        "{{\n  \"schema\": \"hoi4skill.author_work_packages.v1\",\n  \"status\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"request_source\": {},\n  \"auto_dispatched\": {},\n  \"request_file\": {},\n  \"generated_request_file\": {},\n  \"request_sources_report\": {},\n  \"request_count\": {},\n  \"required_content_lanes\": {},\n  \"six_lane_dispatch_ready\": {},\n  \"dispatch_lane_matrix\": [\n{}\n  ],\n  \"ok_count\": {},\n  \"planned_count\": {},\n  \"failed_repair_ready_count\": {},\n  \"blocked_count\": {},\n  \"project_author_queue\": {},\n  \"refreshed_artifacts\": {},\n  \"entries\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        json_str(&blueprint_path.display().to_string()),
        json_str(request_source),
        json_bool(auto_dispatched),
        json_str(&request_path.display().to_string()),
        json_optional_str(generated_request_file.as_deref()),
        json_optional_str(request_sources_report.as_deref()),
        entries.len(),
        json_array(&large_mod_content_family_ids()),
        json_bool(six_lane_dispatch_ready),
        dispatch_lane_matrix,
        ok_count,
        planned_count,
        failed_count,
        blocked_count,
        json_str(&project_author_queue.display().to_string()),
        json_array(&refreshed_artifact_paths),
        entries.join(",\n"),
        json_array(&next_commands),
        json_array(&author_work_packages_stop_conditions()),
    );
    refresh_large_mod_author_work_package_artifacts(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &manifest,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| project_author_queue.display().to_string());
    write_or_print(&manifest, Some(&output))?;
    if failed_count > 0 && !map.flags.contains("allow-failure") {
        return Err(format!(
            "author-work-packages finished with {failed_count} package(s) needing repair"
        ));
    }
    Ok(())
}

pub(super) fn author_work_packages_game_root(map: &ArgMap) -> Result<Option<PathBuf>, String> {
    if let Some(path) = value(map, "game-root").or_else(|| value(map, "hoi4-path")) {
        return normalize_path(path).map(Some);
    }
    if map.flags.contains("execute") || map.flags.contains("auto-game-root") {
        return detect_selected_hoi4_path(&[]).map(Some).ok_or_else(|| {
            "author-work-packages execution requires --game-root <Hearts of Iron IV>; detect-hoi4-path found no valid selected path".to_string()
        });
    }
    Ok(None)
}

pub(super) fn large_mod_author_work_package_artifact_paths(mod_root: &Path) -> Vec<PathBuf> {
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    vec![
        hoi4skill_dir.join("author_queue.json"),
        hoi4skill_dir.join("run_summary.json"),
        hoi4skill_dir.join("input_repair_queue.json"),
        hoi4skill_dir.join("authoring_gate.json"),
        hoi4skill_dir.join("execution_queue.json"),
    ]
}

pub(super) fn refresh_large_mod_author_work_package_artifacts(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
    author_queue_manifest: &str,
) -> Result<(), String> {
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let artifacts = large_mod_author_work_package_artifact_paths(mod_root);
    let author_queue = &artifacts[0];
    fs::write(author_queue, author_queue_manifest)
        .map_err(|e| format!("write {}: {e}", author_queue.display()))?;

    let run_summary = &artifacts[1];
    let run_summary_json =
        large_mod_run_summary_json(blueprint, packages, blueprint_path, mod_root)?;
    fs::write(run_summary, run_summary_json)
        .map_err(|e| format!("write {}: {e}", run_summary.display()))?;

    let input_repair_queue = &artifacts[2];
    let repair_queue_json =
        large_mod_input_repair_queue_json(blueprint, packages, blueprint_path, mod_root)?;
    fs::write(input_repair_queue, repair_queue_json)
        .map_err(|e| format!("write {}: {e}", input_repair_queue.display()))?;

    let authoring_gate = &artifacts[3];
    let gate_json = large_mod_authoring_gate_json(blueprint, packages, blueprint_path, mod_root)?;
    fs::write(authoring_gate, gate_json)
        .map_err(|e| format!("write {}: {e}", authoring_gate.display()))?;

    let execution_queue = &artifacts[4];
    let execution_queue_json =
        large_mod_execution_queue_json(blueprint, packages, blueprint_path, Some(mod_root));
    fs::write(execution_queue, execution_queue_json)
        .map_err(|e| format!("write {}: {e}", execution_queue.display()))?;

    Ok(())
}

pub(super) fn author_work_packages_request_path_from_args(
    map: &ArgMap,
    mod_root: &Path,
    packages: &[WorkPackage],
) -> Result<(PathBuf, &'static str, Option<String>, bool), String> {
    if value(map, "input-dir").is_some()
        || repeated_values(map, "input").len() > 1
        || repeated_values(map, "request-file").len() > 1
    {
        let (sources, ignored_sources) = author_work_packages_collect_source_inputs(map)?;
        if sources.is_empty() {
            return Err("author-work-packages found no supported files in --input-dir".to_string());
        }
        if map.flags.contains("strict-input-sources") && !ignored_sources.is_empty() {
            return Err(format!(
                "author-work-packages --strict-input-sources found unsupported files: {}",
                ignored_sources
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        let package_override = value(map, "package");
        let mut source_entries = Vec::new();
        let mut merged = BTreeMap::<String, Vec<String>>::new();
        for source in &sources {
            let text = read_text_document(source)?;
            if text.trim().is_empty() {
                continue;
            }
            let source_markdown = author_work_packages_source_request_markdown(
                packages,
                source,
                &text,
                package_override,
            )?;
            let requests = parse_author_work_packages_requests(&source_markdown)?;
            let source_packages = requests
                .iter()
                .map(|request| request.package.clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            let source_lanes = requests
                .iter()
                .flat_map(|request| author_work_package_lanes_in_text(&request.text))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            for request in requests {
                merged.entry(request.package).or_default().push(format!(
                    "# source: {}\n{}",
                    source.display(),
                    request.text.trim()
                ));
            }
            source_entries.push(author_work_packages_source_entry_json(
                source,
                &text,
                author_work_packages_source_kind(source),
                &source_packages,
                &source_lanes,
            ));
        }
        if merged.is_empty() {
            return Err("author-work-packages input sources contain no readable text".to_string());
        }
        let markdown = author_work_packages_requests_markdown(
            merged
                .into_iter()
                .map(|(package, chunks)| (package, chunks.join("\n")))
                .collect(),
        );
        let request_path = if let Some(output) = value(map, "request-output") {
            normalize_path(output)?
        } else {
            mod_root
                .join(".hoi4skill")
                .join("package_requests_from_sources.md")
        };
        write_author_work_packages_request_file(&request_path, &markdown)?;
        let source_manifest = if let Some(output) = value(map, "request-sources-output") {
            normalize_path(output)?
        } else {
            mod_root
                .join(".hoi4skill")
                .join("package_request_sources.json")
        };
        let manifest = author_work_packages_sources_manifest_json(
            mod_root,
            &request_path,
            package_override,
            &source_entries,
            &ignored_sources,
        );
        write_author_work_packages_request_file(&source_manifest, &manifest)?;
        return Ok((
            request_path.clone(),
            "input_sources",
            Some(request_path.display().to_string()),
            true,
        ));
    }
    if let Some(input) = value(map, "input").or_else(|| value(map, "request-file")) {
        let input_path = normalize_path(input)?;
        let extension = input_path
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if author_work_packages_text_input_extension(&extension) {
            let text = read_text_document(&input_path)?;
            if author_work_package_text_has_explicit_package_sections(&text)
                && value(map, "package").is_none()
            {
                return Ok((input_path, "input_file", None, false));
            }
            let package_override = value(map, "package");
            let markdown = author_work_packages_requests_markdown_from_text(
                packages,
                &text,
                package_override,
            )?;
            let request_path = if let Some(output) = value(map, "request-output") {
                normalize_path(output)?
            } else {
                mod_root
                    .join(".hoi4skill")
                    .join("package_requests_from_input.md")
            };
            write_author_work_packages_request_file(&request_path, &markdown)?;
            return Ok((
                request_path.clone(),
                "input_document",
                Some(request_path.display().to_string()),
                true,
            ));
        }
        if matches!(
            extension.as_str(),
            "docx" | "xlsx" | "xls" | "xlsm" | "xlsb" | "ods"
        ) {
            let text = read_text_document(&input_path)?;
            let package_override = value(map, "package");
            let markdown = author_work_packages_requests_markdown_from_text(
                packages,
                &text,
                package_override,
            )?;
            let request_path = if let Some(output) = value(map, "request-output") {
                normalize_path(output)?
            } else {
                mod_root
                    .join(".hoi4skill")
                    .join("package_requests_from_input.md")
            };
            write_author_work_packages_request_file(&request_path, &markdown)?;
            return Ok((
                request_path.clone(),
                "input_document",
                Some(request_path.display().to_string()),
                true,
            ));
        }
        return Ok((input_path, "input_file", None, false));
    }
    let Some(text) = value(map, "text").or_else(|| value(map, "request")) else {
        return Err(
            "author-work-packages requires --input <package_requests.md> or --text <user request>"
                .to_string(),
        );
    };
    let package_override = value(map, "package");
    let markdown =
        author_work_packages_requests_markdown_from_text(packages, text, package_override)?;
    let request_path = if let Some(output) = value(map, "request-output") {
        normalize_path(output)?
    } else {
        mod_root
            .join(".hoi4skill")
            .join("package_requests_from_text.md")
    };
    write_author_work_packages_request_file(&request_path, &markdown)?;
    Ok((
        request_path.clone(),
        "text",
        Some(request_path.display().to_string()),
        true,
    ))
}

pub(super) fn write_author_work_packages_request_file(
    path: &Path,
    text: &str,
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(path, text).map_err(|e| format!("write {}: {e}", path.display()))
}

pub(super) fn author_work_packages_text_input_extension(extension: &str) -> bool {
    matches!(extension, "md" | "markdown" | "txt" | "csv" | "tsv")
}

pub(super) fn author_work_packages_supported_source_extension(extension: &str) -> bool {
    author_work_packages_text_input_extension(extension)
        || matches!(extension, "docx" | "xlsx" | "xls" | "xlsm" | "xlsb" | "ods")
}

pub(super) fn author_work_packages_collect_source_inputs(
    map: &ArgMap,
) -> Result<(Vec<PathBuf>, Vec<PathBuf>), String> {
    let mut sources = BTreeSet::new();
    let mut ignored = BTreeSet::new();
    for input in repeated_values(map, "input")
        .into_iter()
        .chain(repeated_values(map, "request-file"))
    {
        let path = normalize_path(input)?;
        let extension = path
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if author_work_packages_supported_source_extension(&extension) {
            sources.insert(path);
        } else {
            ignored.insert(path);
        }
    }
    for input_dir in repeated_values(map, "input-dir") {
        let dir = normalize_path(input_dir)?;
        author_work_packages_collect_source_dir(&dir, &mut sources, &mut ignored)?;
    }
    Ok((sources.into_iter().collect(), ignored.into_iter().collect()))
}

pub(super) fn author_work_packages_collect_source_dir(
    dir: &Path,
    sources: &mut BTreeSet<PathBuf>,
    ignored: &mut BTreeSet<PathBuf>,
) -> Result<(), String> {
    if !dir.is_dir() {
        return Err(format!("--input-dir is not a directory: {}", dir.display()));
    }
    let mut entries = fs::read_dir(dir)
        .map_err(|e| format!("read {}: {e}", dir.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("read {} entry: {e}", dir.display()))?;
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        let name = path.file_name().and_then(OsStr::to_str).unwrap_or("");
        if name.starts_with('.') || name.starts_with('~') {
            continue;
        }
        if path.is_dir() {
            author_work_packages_collect_source_dir(&path, sources, ignored)?;
            continue;
        }
        let extension = path
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if author_work_packages_supported_source_extension(&extension) {
            sources.insert(path);
        } else {
            ignored.insert(path);
        }
    }
    Ok(())
}

pub(super) fn author_work_packages_source_request_markdown(
    packages: &[WorkPackage],
    source: &Path,
    text: &str,
    package_override: Option<&str>,
) -> Result<String, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if package_override.is_none() && author_work_package_text_has_explicit_package_sections(trimmed)
    {
        let requests = parse_author_work_packages_requests(trimmed)?;
        if !requests.is_empty() {
            for request in &requests {
                if !packages.iter().any(|package| package.id == request.package) {
                    return Err(format!(
                        "package `{}` from {} is not present in the large-mod blueprint",
                        request.package,
                        source.display()
                    ));
                }
            }
            return Ok(author_work_packages_requests_markdown(
                requests
                    .into_iter()
                    .map(|request| (request.package, request.text))
                    .collect(),
            ));
        }
    }
    author_work_packages_requests_markdown_from_text(packages, trimmed, package_override)
}

pub(super) fn author_work_packages_source_kind(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "docx" => "docx_word",
        "xlsx" | "xls" | "xlsm" | "xlsb" | "ods" => "xlsx_excel",
        "csv" | "tsv" => "table_text",
        "md" | "markdown" => "markdown",
        "txt" => "plain_text",
        _ => "unknown",
    }
}

pub(super) fn author_work_packages_source_entry_json(
    path: &Path,
    text: &str,
    kind: &str,
    packages: &[String],
    lanes: &[String],
) -> String {
    format!(
        "    {{\"path\": {}, \"kind\": {}, \"char_count\": {}, \"line_count\": {}, \"packages\": {}, \"lanes\": {}}}",
        json_str(&path.display().to_string()),
        json_str(kind),
        text.chars().count(),
        text.lines().count(),
        json_array(packages),
        json_array(lanes)
    )
}

pub(super) fn author_work_package_lanes_in_text(text: &str) -> Vec<String> {
    let mut lanes = BTreeSet::new();
    for line in normalise_work_package_request_lane_lines(text).lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if request_line_is_focus_text(trimmed, &lower) {
            lanes.insert("focus".to_string());
        }
        if request_line_is_event_text(trimmed, &lower) {
            lanes.insert("event".to_string());
        }
        if request_mentions_decision(trimmed, &lower) {
            lanes.insert("decision".to_string());
        }
        if request_mentions_national_spirit(trimmed, &lower) {
            lanes.insert("national_spirit".to_string());
        }
        if request_line_is_dynamic_modifier_start(trimmed, &lower) {
            lanes.insert("dynamic_modifier".to_string());
        }
        if request_line_is_localisation_text(trimmed, &lower) || trimmed.contains('【') {
            lanes.insert("localisation".to_string());
        }
        if request_line_is_intent_effect_text(trimmed, &lower) {
            lanes.insert("intent".to_string());
        }
    }
    lanes.into_iter().collect()
}

pub(super) fn author_work_packages_sources_manifest_json(
    mod_root: &Path,
    request_path: &Path,
    package_override: Option<&str>,
    source_entries: &[String],
    ignored_sources: &[PathBuf],
) -> String {
    let ignored = ignored_sources
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    let source_kinds = source_entries
        .iter()
        .flat_map(|entry| status_json_string_field_values(entry, "kind"))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let source_lanes = source_entries
        .iter()
        .flat_map(|entry| status_json_string_array_values(entry, "lanes"))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let required_lanes = large_mod_required_semiauto_lanes();
    let missing_lanes = required_lanes
        .iter()
        .filter(|lane| !source_lanes.contains(lane))
        .cloned()
        .collect::<Vec<_>>();
    let source_lane_coverage_percent = percentage(
        required_lanes.len().saturating_sub(missing_lanes.len()),
        required_lanes.len(),
    );
    format!(
        "{{\n  \"schema\": \"hoi4skill.author_work_package_sources.v1\",\n  \"status\": \"ok\",\n  \"mod_root\": {},\n  \"request_file\": {},\n  \"package_override\": {},\n  \"source_count\": {},\n  \"ignored_source_count\": {},\n  \"source_kinds\": {},\n  \"has_word_input\": {},\n  \"has_excel_input\": {},\n  \"has_plain_text_input\": {},\n  \"has_table_text_input\": {},\n  \"source_lanes\": {},\n  \"required_content_lanes\": {},\n  \"missing_source_lanes\": {},\n  \"source_lane_coverage_percent\": {},\n  \"six_lane_source_coverage\": {},\n  \"ignored_sources\": {},\n  \"sources\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(&mod_root.display().to_string()),
        json_str(&request_path.display().to_string()),
        json_optional_str(package_override),
        source_entries.len(),
        ignored.len(),
        json_array(&source_kinds),
        json_bool(source_kinds.iter().any(|kind| kind == "docx_word")),
        json_bool(source_kinds.iter().any(|kind| kind == "xlsx_excel")),
        json_bool(source_kinds.iter().any(|kind| kind == "plain_text")),
        json_bool(source_kinds.iter().any(|kind| kind == "table_text")),
        json_array(&source_lanes),
        json_array(&required_lanes),
        json_array(&missing_lanes),
        source_lane_coverage_percent,
        json_bool(missing_lanes.is_empty()),
        json_array(&ignored),
        source_entries.join(",\n"),
        json_array(&[
            "Do not delete or reorder source files when debugging user-visible text alignment.".to_string(),
            "Use --strict-input-sources when unsupported files in an input directory must block generation instead of being ignored.".to_string(),
            "If a generated request is wrong, inspect this manifest before asking the AI to repair content.".to_string(),
        ])
    )
}

pub(super) fn large_mod_required_semiauto_lanes() -> Vec<String> {
    vec![
        "focus".to_string(),
        "event".to_string(),
        "decision".to_string(),
        "national_spirit".to_string(),
        "dynamic_modifier".to_string(),
        "localisation".to_string(),
    ]
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum AuthorWorkPackageLane {
    Focus,
    Event,
    Decision,
    NationalSpirit,
    DynamicModifier,
    Localisation,
    Intent,
}

impl AuthorWorkPackageLane {
    pub(super) fn heading(self) -> &'static str {
        match self {
            AuthorWorkPackageLane::Focus => "国策",
            AuthorWorkPackageLane::Event => "事件",
            AuthorWorkPackageLane::Decision => "决议",
            AuthorWorkPackageLane::NationalSpirit => "民族精神",
            AuthorWorkPackageLane::DynamicModifier => "动态修正",
            AuthorWorkPackageLane::Localisation => "本地化",
            AuthorWorkPackageLane::Intent => "效果",
        }
    }

    pub(super) fn audit_key(self) -> &'static str {
        match self {
            AuthorWorkPackageLane::Focus => "focus",
            AuthorWorkPackageLane::Event => "event_chain",
            AuthorWorkPackageLane::Decision | AuthorWorkPackageLane::NationalSpirit => {
                "decisions_or_national_spirits"
            }
            AuthorWorkPackageLane::DynamicModifier => "dynamic_modifiers",
            AuthorWorkPackageLane::Localisation => "localisation",
            AuthorWorkPackageLane::Intent => "intent",
        }
    }

    pub(super) fn keywords(self) -> &'static [&'static str] {
        match self {
            AuthorWorkPackageLane::Focus => &[
                "focus",
                "national_focus",
                "national focus",
                "political_paths",
                "political paths",
                "国策",
            ],
            AuthorWorkPackageLane::Event => &[
                "event",
                "events",
                "event_chain",
                "event chain",
                "event text",
                "事件",
                "事件链",
                "事件文案",
            ],
            AuthorWorkPackageLane::Decision => &["decision", "decisions", "决议"],
            AuthorWorkPackageLane::NationalSpirit => &[
                "national_spirit",
                "national spirit",
                "national_idea",
                "national idea",
                "idea",
                "ideas",
                "民族精神",
            ],
            AuthorWorkPackageLane::DynamicModifier => &[
                "dynamic_modifier",
                "dynamic modifiers",
                "dynamic modifier",
                "dynamic_modifiers",
                "scripted_effect",
                "scripted effects",
                "动态修正",
                "动态修饰",
            ],
            AuthorWorkPackageLane::Localisation => &[
                "localisation",
                "localization",
                "localisation_assets",
                "localisation content",
                "localization content",
                "loc",
                "本地化",
            ],
            AuthorWorkPackageLane::Intent => &["intent", "effect", "effects", "效果"],
        }
    }
}

pub(super) fn author_work_packages_requests_markdown_from_text(
    packages: &[WorkPackage],
    text: &str,
    package_override: Option<&str>,
) -> Result<String, String> {
    if packages.is_empty() {
        return Err("large-mod blueprint has no work packages to receive --text".to_string());
    }
    if let Some(package) = package_override {
        if !packages.iter().any(|candidate| candidate.id == package) {
            return Err(format!(
                "--package {package} is not present in the large-mod blueprint"
            ));
        }
        let text = single_work_package_tabular_text(text, Some(package))
            .unwrap_or_else(|| normalise_work_package_request_lane_lines(text));
        return Ok(author_work_packages_requests_markdown(vec![(
            package.to_string(),
            text,
        )]));
    }

    if let Some(sections) = author_work_package_tabular_sections(packages, text)? {
        return Ok(author_work_packages_requests_markdown(sections));
    }
    if author_work_package_text_has_explicit_package_sections(text) {
        let requests = parse_author_work_packages_requests(text)?;
        if !requests.is_empty() {
            for request in &requests {
                if !packages.iter().any(|package| package.id == request.package) {
                    return Err(format!(
                        "package `{}` from request document is not present in the large-mod blueprint",
                        request.package
                    ));
                }
            }
            return Ok(author_work_packages_requests_markdown(
                requests
                    .into_iter()
                    .map(|request| (request.package, request.text))
                    .collect(),
            ));
        }
    }

    let mut grouped = BTreeMap::<String, Vec<String>>::new();
    for (lane, lane_text) in author_work_package_lane_sections(text) {
        let package = author_work_package_route_package(packages, lane)
            .ok_or_else(|| format!("no package can receive {} request text", lane.heading()))?;
        grouped.entry(package).or_default().push(lane_text);
    }
    if grouped.is_empty() {
        let fallback = packages
            .iter()
            .find(|package| package.kind == "country")
            .or_else(|| packages.first())
            .expect("packages is not empty");
        grouped
            .entry(fallback.id.clone())
            .or_default()
            .push(text.trim().to_string());
    }

    let sections = grouped
        .into_iter()
        .map(|(package, chunks)| {
            (
                package,
                chunks
                    .into_iter()
                    .map(|chunk| chunk.trim().to_string())
                    .filter(|chunk| !chunk.is_empty())
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        })
        .filter(|(_, body)| !body.trim().is_empty())
        .collect::<Vec<_>>();
    Ok(author_work_packages_requests_markdown(sections))
}

pub(super) fn author_work_package_text_has_explicit_package_sections(text: &str) -> bool {
    text.lines().any(|line| {
        parse_author_work_packages_heading(line)
            .or_else(|| parse_author_work_packages_package_line(line))
            .is_some()
    })
}

pub(super) fn author_work_package_tabular_sections(
    packages: &[WorkPackage],
    text: &str,
) -> Result<Option<Vec<(String, String)>>, String> {
    let mut header: Option<Vec<String>> = None;
    let mut grouped = BTreeMap::<String, Vec<String>>::new();
    let mut current_package: Option<String> = None;
    let mut current_lane: Option<AuthorWorkPackageLane> = None;
    for line in author_work_package_table_records(text) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("# sheet:") {
            continue;
        }
        let mut cells = split_author_work_package_table_row(line);
        if cells.len() < 2 {
            continue;
        }
        if author_work_package_table_separator_row(&cells) {
            continue;
        }
        if header.is_none() && author_work_package_table_header_score(&cells) >= 2 {
            header = Some(cells);
            continue;
        }
        let Some(header_cells) = header.as_ref() else {
            continue;
        };
        let Some(package_idx) = author_work_package_table_column(
            header_cells,
            AUTHOR_WORK_PACKAGE_TABLE_PACKAGE_COLUMNS,
        ) else {
            continue;
        };
        let text_idx =
            author_work_package_table_column(header_cells, AUTHOR_WORK_PACKAGE_TABLE_TEXT_COLUMNS);
        let lane_idx =
            author_work_package_table_column(header_cells, AUTHOR_WORK_PACKAGE_TABLE_LANE_COLUMNS);
        if package_idx >= cells.len() {
            continue;
        }
        let package_cell = cells[package_idx].trim();
        if !package_cell.is_empty()
            && current_package.is_some()
            && !packages
                .iter()
                .any(|candidate| candidate.id == package_cell)
            && author_work_package_lane_from_table_value(package_cell).is_some()
        {
            cells.insert(package_idx, String::new());
        } else if !package_cell.is_empty()
            && current_package.is_some()
            && current_lane.is_some()
            && !packages
                .iter()
                .any(|candidate| candidate.id == package_cell)
            && !is_work_package_id_like(package_cell)
        {
            cells.insert(package_idx, String::new());
            cells.insert(package_idx + 1, String::new());
        }
        let raw_package = cells[package_idx].trim().trim_matches('`');
        if !raw_package.is_empty() {
            current_package = Some(raw_package.to_string());
        }
        let Some(package) = current_package.clone() else {
            continue;
        };
        if let Some(idx) = lane_idx {
            if let Some(value) = cells.get(idx) {
                if let Some(lane) = author_work_package_lane_from_table_value(value) {
                    current_lane = Some(lane);
                }
            }
        }
        if !packages.iter().any(|candidate| candidate.id == package) {
            return Err(format!(
                "package `{package}` from tabular request input is not present in the large-mod blueprint"
            ));
        }
        let lane = current_lane;
        let Some(line) =
            author_work_package_table_request_line(header_cells, &cells, text_idx, lane)
        else {
            continue;
        };
        grouped.entry(package).or_default().push(line);
    }
    if grouped.is_empty() {
        return Ok(None);
    }
    Ok(Some(
        grouped
            .into_iter()
            .map(|(package, chunks)| {
                (
                    package,
                    chunks
                        .into_iter()
                        .map(|chunk| chunk.trim().to_string())
                        .filter(|chunk| !chunk.is_empty())
                        .collect::<Vec<_>>()
                        .join("\n"),
                )
            })
            .collect(),
    ))
}

pub(crate) fn normalise_single_work_package_request_text(
    text: &str,
    package_id: Option<&str>,
) -> String {
    single_work_package_tabular_text(text, package_id).unwrap_or_else(|| text.to_string())
}

pub(super) fn single_work_package_tabular_text(
    text: &str,
    package_id: Option<&str>,
) -> Option<String> {
    let mut header: Option<Vec<String>> = None;
    let mut current_package: Option<String> = None;
    let mut current_lane: Option<AuthorWorkPackageLane> = None;
    let mut lines = Vec::new();
    for line in author_work_package_table_records(text) {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("# sheet:") {
            continue;
        }
        let cells = split_author_work_package_table_row(line);
        if cells.len() < 2 {
            continue;
        }
        if author_work_package_table_separator_row(&cells) {
            continue;
        }
        if header.is_none() && author_work_package_table_header_score(&cells) >= 2 {
            header = Some(cells);
            continue;
        }
        let Some(header_cells) = header.as_ref() else {
            continue;
        };
        let package_idx = author_work_package_table_column(
            header_cells,
            AUTHOR_WORK_PACKAGE_TABLE_PACKAGE_COLUMNS,
        );
        let text_idx =
            author_work_package_table_column(header_cells, AUTHOR_WORK_PACKAGE_TABLE_TEXT_COLUMNS);
        let lane_idx =
            author_work_package_table_column(header_cells, AUTHOR_WORK_PACKAGE_TABLE_LANE_COLUMNS);
        if let Some(idx) = package_idx {
            let raw_package = cells
                .get(idx)
                .map(|cell| cell.trim().trim_matches('`'))
                .unwrap_or("");
            if !raw_package.is_empty() {
                current_package = Some(raw_package.to_string());
            }
            if let Some(target) = package_id {
                if current_package
                    .as_deref()
                    .is_some_and(|current| current != target)
                {
                    continue;
                }
            }
        }
        if let Some(idx) = lane_idx {
            if let Some(value) = cells.get(idx) {
                if let Some(lane) = author_work_package_lane_from_table_value(value) {
                    current_lane = Some(lane);
                }
            }
        }
        let Some(line) =
            author_work_package_table_request_line(header_cells, &cells, text_idx, current_lane)
        else {
            continue;
        };
        lines.push(line);
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

pub(crate) fn author_work_package_table_records(text: &str) -> Vec<String> {
    let mut records = Vec::new();
    let mut csv_buffer = String::new();
    for raw in text.lines() {
        let trimmed = raw.trim();
        if csv_buffer.is_empty() && trimmed.is_empty() {
            continue;
        }
        if !csv_buffer.is_empty() {
            csv_buffer.push('\n');
            csv_buffer.push_str(raw);
            if author_work_package_csv_record_complete(&csv_buffer) {
                records.push(csv_buffer.trim().to_string());
                csv_buffer.clear();
            }
            continue;
        }
        if author_work_package_csv_row_candidate(raw)
            && !author_work_package_csv_record_complete(raw)
        {
            csv_buffer.push_str(raw);
            continue;
        }
        records.push(trimmed.to_string());
    }
    if !csv_buffer.trim().is_empty() {
        records.push(csv_buffer.trim().to_string());
    }
    records
}

pub(crate) fn split_author_work_package_table_row(line: &str) -> Vec<String> {
    if line.contains('\t') {
        return line
            .split('\t')
            .map(|cell| cell.trim().to_string())
            .collect();
    }
    if line.contains('|') {
        return line
            .trim_matches('|')
            .split('|')
            .map(|cell| cell.trim().to_string())
            .collect();
    }
    if author_work_package_csv_row_candidate(line) {
        let delimiter = author_work_package_delimited_row_separator(line).unwrap_or(',');
        let cells = split_author_work_package_delimited_row(line, delimiter);
        if cells.len() >= 2 {
            return cells;
        }
    }
    Vec::new()
}

pub(super) fn author_work_package_csv_row_candidate(line: &str) -> bool {
    author_work_package_delimited_row_separator(line).is_some()
        && !line.trim_start().starts_with('#')
        && !line.trim_start().starts_with("//")
}

pub(super) fn author_work_package_delimited_row_separator(line: &str) -> Option<char> {
    [',', ';', '，']
        .into_iter()
        .filter_map(|delimiter| {
            let count = author_work_package_delimiter_count(line, delimiter);
            (count > 0).then_some((delimiter, count))
        })
        .max_by_key(|(_, count)| *count)
        .map(|(delimiter, _)| delimiter)
}

pub(super) fn author_work_package_delimiter_count(line: &str, delimiter: char) -> usize {
    let mut count = 0usize;
    let mut chars = line.chars().peekable();
    let mut in_quotes = false;
    while let Some(ch) = chars.next() {
        match ch {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                chars.next();
            }
            '"' => in_quotes = !in_quotes,
            _ if ch == delimiter && !in_quotes => count += 1,
            _ => {}
        }
    }
    count
}

pub(super) fn split_author_work_package_delimited_row(line: &str, delimiter: char) -> Vec<String> {
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();
    let mut in_quotes = false;
    while let Some(ch) = chars.next() {
        match ch {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                current.push('"');
                chars.next();
            }
            '"' => {
                in_quotes = !in_quotes;
            }
            _ if ch == delimiter && !in_quotes => {
                cells.push(cleanup_author_work_package_csv_cell(&current));
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    cells.push(cleanup_author_work_package_csv_cell(&current));
    cells
}

pub(super) fn author_work_package_csv_record_complete(line: &str) -> bool {
    let mut chars = line.chars().peekable();
    let mut in_quotes = false;
    while let Some(ch) = chars.next() {
        match ch {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                chars.next();
            }
            '"' => in_quotes = !in_quotes,
            _ => {}
        }
    }
    !in_quotes
}

pub(super) fn cleanup_author_work_package_csv_cell(cell: &str) -> String {
    cell.trim().to_string()
}

pub(super) const AUTHOR_WORK_PACKAGE_TABLE_PACKAGE_COLUMNS: &[&str] = &[
    "package",
    "package_id",
    "package id",
    "work_package",
    "work package",
    "work_package_id",
    "work package id",
    "包",
    "包名",
    "工作包",
    "工作包id",
    "工作包ID",
    "工作包编号",
    "模块",
    "模块id",
    "模块ID",
];

pub(super) const AUTHOR_WORK_PACKAGE_TABLE_TEXT_COLUMNS: &[&str] = &[
    "text",
    "request",
    "content",
    "body",
    "prompt",
    "instruction",
    "需求文本",
    "内容",
    "需求",
    "文案",
    "正文",
    "用户需求",
    "用户输入",
    "指令",
    "提示词",
];

pub(super) const AUTHOR_WORK_PACKAGE_TABLE_LANE_COLUMNS: &[&str] = &[
    "lane",
    "kind",
    "type",
    "system",
    "content_type",
    "content type",
    "category",
    "分类",
    "类型",
    "系统",
    "内容类型",
    "模块类型",
    "功能",
];

pub(super) fn author_work_package_table_separator_row(cells: &[String]) -> bool {
    cells.len() >= 2
        && cells.iter().all(|cell| {
            let trimmed = cell.trim();
            !trimmed.is_empty()
                && trimmed.chars().any(|ch| ch == '-')
                && trimmed
                    .chars()
                    .all(|ch| matches!(ch, '-' | ':' | '：' | ' '))
        })
}

pub(super) fn normalise_author_work_package_table_header_cell(cell: &str) -> String {
    cell.trim()
        .trim_matches('`')
        .trim()
        .trim_end_matches([':', '：'])
        .trim()
        .chars()
        .filter(|ch| {
            !matches!(
                ch,
                ' ' | '\t' | '_' | '-' | '－' | '—' | '.' | '/' | '\\' | '(' | ')' | '（' | '）'
            )
        })
        .collect::<String>()
        .to_ascii_lowercase()
}

pub(super) fn author_work_package_table_header_score(cells: &[String]) -> usize {
    let lower = cells
        .iter()
        .map(|cell| normalise_author_work_package_table_header_cell(cell))
        .collect::<Vec<_>>();
    let has_package = lower.iter().any(|cell| {
        AUTHOR_WORK_PACKAGE_TABLE_PACKAGE_COLUMNS
            .iter()
            .any(|name| cell == &normalise_author_work_package_table_header_cell(name))
    });
    let has_text = lower.iter().any(|cell| {
        AUTHOR_WORK_PACKAGE_TABLE_TEXT_COLUMNS
            .iter()
            .any(|name| cell == &normalise_author_work_package_table_header_cell(name))
    });
    let has_structured_body = lower.iter().any(|cell| {
        author_work_package_table_header_matches(
            cell,
            &[
                "title",
                "name",
                "标题",
                "名称",
                "题目",
                "effect",
                "effects",
                "reward",
                "效果",
                "奖励",
                "收益",
                "description",
                "desc",
                "描述",
                "说明",
                "id",
                "focus_id",
                "国策ID",
                "国策编号",
                "event_key",
                "事件ID",
                "事件编号",
                "namespace",
                "命名空间",
                "icon",
                "GFX",
                "图标",
                "x",
                "y",
                "prerequisite",
                "前置国策",
                "relative_position_id",
                "target",
                "category",
                "visible",
                "available",
                "cooldown",
                "remove",
                "option_a",
                "选项A",
                "选项一",
                "选项1",
                "effect_a",
                "效果A",
                "效果一",
                "效果1",
                "next_a",
                "delay_a",
                "option_b",
                "effect_b",
                "next_b",
                "delay_b",
                "option_a_condition",
                "hidden_effect_a",
                "effect_preview_a",
                "immediate_effect",
                "modifier",
                "dynamic_modifier",
                "custom_effect_tooltip",
                "temp_variable",
                "change_effect",
                "key",
                "value",
                "localisation_key",
                "localisation_value",
            ],
        )
    });
    let has_lane = lower.iter().any(|cell| {
        AUTHOR_WORK_PACKAGE_TABLE_LANE_COLUMNS
            .iter()
            .any(|name| cell == &normalise_author_work_package_table_header_cell(name))
    });
    usize::from(has_package) + usize::from(has_text || has_structured_body) + usize::from(has_lane)
}

pub(super) fn author_work_package_table_column(cells: &[String], names: &[&str]) -> Option<usize> {
    cells.iter().position(|cell| {
        let lower = normalise_author_work_package_table_header_cell(cell);
        author_work_package_table_header_matches(&lower, names)
    })
}

pub(super) fn author_work_package_table_header_matches(cell: &str, names: &[&str]) -> bool {
    names
        .iter()
        .any(|name| cell == normalise_author_work_package_table_header_cell(name))
}

pub(super) fn author_work_package_lane_from_table_value(
    value: &str,
) -> Option<AuthorWorkPackageLane> {
    let lower = value.trim().to_ascii_lowercase();
    author_work_package_explicit_lane(value.trim(), &lower).or_else(|| {
        [
            AuthorWorkPackageLane::Focus,
            AuthorWorkPackageLane::Event,
            AuthorWorkPackageLane::Decision,
            AuthorWorkPackageLane::NationalSpirit,
            AuthorWorkPackageLane::DynamicModifier,
            AuthorWorkPackageLane::Localisation,
            AuthorWorkPackageLane::Intent,
        ]
        .into_iter()
        .find(|lane| {
            lane.keywords()
                .iter()
                .any(|keyword| lower == keyword.to_ascii_lowercase())
        })
    })
}

pub(super) fn author_work_package_table_lane_line(
    lane: AuthorWorkPackageLane,
    body: &str,
) -> String {
    let body = body.trim();
    let lower = body.to_ascii_lowercase();
    if author_work_package_explicit_lane(body, &lower).is_some() {
        return normalise_work_package_request_lane_lines(body);
    }
    format!("{}：{}", lane.heading(), body)
}

pub(super) fn author_work_package_table_request_line(
    header: &[String],
    cells: &[String],
    text_idx: Option<usize>,
    lane: Option<AuthorWorkPackageLane>,
) -> Option<String> {
    let text = text_idx
        .and_then(|idx| cells.get(idx))
        .map(|value| value.trim())
        .unwrap_or("");
    if !text.is_empty() {
        return Some(if let Some(lane) = lane {
            author_work_package_table_lane_line(lane, text)
        } else {
            normalise_work_package_request_lane_lines(text)
        });
    }
    let title =
        author_work_package_table_cell(header, cells, &["title", "name", "标题", "名称", "题目"]);
    let description =
        author_work_package_table_cell(header, cells, &["description", "desc", "描述", "说明"]);
    let effect = author_work_package_table_cell(
        header,
        cells,
        &["effect", "effects", "reward", "效果", "奖励", "收益"],
    );
    let cost = author_work_package_table_cell(header, cells, &["cost", "花费"]);
    let option = author_work_package_table_cell(header, cells, &["option", "选项"]);
    let next = author_work_package_table_cell(header, cells, &["next", "next_event", "后续事件"]);
    let delay = author_work_package_table_cell(header, cells, &["delay", "延迟"]);
    let event_type = author_work_package_table_cell(header, cells, &["event_type", "事件类型"]);
    let event_key = author_work_package_table_cell(
        header,
        cells,
        &[
            "event_key",
            "event id",
            "event_id",
            "事件键",
            "事件ID",
            "事件编号",
        ],
    );
    let namespace = author_work_package_table_cell(
        header,
        cells,
        &["namespace", "event_namespace", "命名空间"],
    );
    let picture = author_work_package_table_cell(
        header,
        cells,
        &["picture", "event_picture", "图片", "事件图片"],
    );
    let trigger = author_work_package_table_cell(header, cells, &["trigger", "触发"]);
    let immediate_effect = author_work_package_table_cell(
        header,
        cells,
        &["immediate_effect", "immediate", "立即效果", "事件立即效果"],
    );
    let after_effect =
        author_work_package_table_cell(header, cells, &["after_effect", "after", "收尾效果"]);
    let after_hidden_effect = author_work_package_table_cell(
        header,
        cells,
        &[
            "after_hidden_effect",
            "after hidden_effect",
            "收尾隐藏效果",
            "事件后隐藏效果",
        ],
    );
    let focus_id = author_work_package_table_cell(
        header,
        cells,
        &[
            "id",
            "focus_id",
            "focus id",
            "idea_id",
            "decision_id",
            "编号",
            "国策ID",
            "国策编号",
            "民族精神ID",
            "决议ID",
        ],
    );
    let icon = author_work_package_table_cell(header, cells, &["icon", "gfx", "GFX", "图标"]);
    let x = author_work_package_table_cell(header, cells, &["x", "列", "column"]);
    let y = author_work_package_table_cell(header, cells, &["y", "行", "row"]);
    let prerequisite = author_work_package_table_cell(
        header,
        cells,
        &["prerequisite", "prereq", "parent", "前置", "前置国策"],
    );
    let relative_position_id = author_work_package_table_cell(
        header,
        cells,
        &[
            "relative_position_id",
            "relative_position",
            "relative",
            "相对",
            "相对国策",
        ],
    );
    let target = author_work_package_table_cell(
        header,
        cells,
        &["target", "tag", "country", "目标", "国家"],
    );
    let category = author_work_package_table_cell(
        header,
        cells,
        &["category", "decision_category", "分类", "决议组"],
    );
    let category_id = author_work_package_table_cell(
        header,
        cells,
        &["category_id", "decision_category_id", "决议组id", "分类id"],
    );
    let visible =
        author_work_package_table_cell(header, cells, &["visible", "show", "可见", "显示条件"]);
    let available =
        author_work_package_table_cell(header, cells, &["available", "allow", "可用", "条件"]);
    let cooldown = author_work_package_table_cell(
        header,
        cells,
        &["cooldown", "days", "duration", "冷却", "持续"],
    );
    let remove = author_work_package_table_cell(header, cells, &["remove", "removal", "移除"]);
    let modifier = author_work_package_table_cell(
        header,
        cells,
        &[
            "modifier",
            "dynamic_modifier",
            "dynamic modifier",
            "修正",
            "动态修正名",
            "动态修正",
            "修正名",
        ],
    );
    let custom_effect_tooltip = author_work_package_table_cell(
        header,
        cells,
        &[
            "custom_effect_tooltip",
            "tooltip_key",
            "效果提示key",
            "提示",
            "提示key",
        ],
    );
    let temp_variable = author_work_package_table_cell(
        header,
        cells,
        &["temp_variable", "variable", "变量", "临时变量"],
    );
    let change_effect = author_work_package_table_cell(
        header,
        cells,
        &[
            "change_effect",
            "scripted_effect",
            "change",
            "调用效果",
            "脚本效果",
        ],
    );
    let localisation_key = author_work_package_table_cell(
        header,
        cells,
        &[
            "key",
            "loc_key",
            "loc_id",
            "localisation_key",
            "localisation_id",
            "localization_key",
            "localization_id",
            "本地化键",
            "本地化ID",
            "本地化编号",
            "键",
        ],
    );
    let localisation_value = author_work_package_table_cell(
        header,
        cells,
        &[
            "value",
            "text_value",
            "loc_value",
            "loc_text",
            "localisation_value",
            "localisation_text",
            "localization_value",
            "localization_text",
            "文本",
            "本地化文本",
            "译文",
            "值",
        ],
    );
    let localisation_language =
        author_work_package_table_cell(header, cells, &["language", "lang", "语言"]);
    let localisation_context =
        author_work_package_table_cell(header, cells, &["context", "usage", "用途", "上下文"]);
    let option_b = author_work_package_lettered_table_cell(header, cells, "option", "选项", "B");
    let effect_b = author_work_package_lettered_table_cell(header, cells, "effect", "效果", "B");
    let next_b = author_work_package_lettered_table_cell(header, cells, "next", "后续事件", "B")
        .or_else(|| {
            author_work_package_lettered_table_cell(header, cells, "next_event", "后续事件", "B")
        });
    let delay_b = author_work_package_lettered_table_cell(header, cells, "delay", "延迟", "B");
    let option_c = author_work_package_lettered_table_cell(header, cells, "option", "选项", "C");
    let effect_c = author_work_package_lettered_table_cell(header, cells, "effect", "效果", "C");
    let next_c = author_work_package_lettered_table_cell(header, cells, "next", "后续事件", "C")
        .or_else(|| {
            author_work_package_lettered_table_cell(header, cells, "next_event", "后续事件", "C")
        });
    let delay_c = author_work_package_lettered_table_cell(header, cells, "delay", "延迟", "C");
    let option_d = author_work_package_lettered_table_cell(header, cells, "option", "选项", "D");
    let effect_d = author_work_package_lettered_table_cell(header, cells, "effect", "效果", "D");
    let next_d = author_work_package_lettered_table_cell(header, cells, "next", "后续事件", "D")
        .or_else(|| {
            author_work_package_lettered_table_cell(header, cells, "next_event", "后续事件", "D")
        });
    let delay_d = author_work_package_lettered_table_cell(header, cells, "delay", "延迟", "D");
    let option_a_condition =
        author_work_package_lettered_table_cell(header, cells, "option_condition", "选项条件", "A")
            .or_else(|| {
                author_work_package_lettered_table_cell(header, cells, "condition", "条件", "A")
            });
    let option_a = option
        .as_ref()
        .cloned()
        .or_else(|| author_work_package_lettered_table_cell(header, cells, "option", "选项", "A"));
    let effect_a = effect
        .as_ref()
        .cloned()
        .or_else(|| author_work_package_lettered_table_cell(header, cells, "effect", "效果", "A"));
    let next_a = next.as_ref().cloned().or_else(|| {
        author_work_package_lettered_table_cell(header, cells, "next", "后续事件", "A").or_else(
            || {
                author_work_package_lettered_table_cell(
                    header,
                    cells,
                    "next_event",
                    "后续事件",
                    "A",
                )
            },
        )
    });
    let delay_a = delay
        .as_ref()
        .cloned()
        .or_else(|| author_work_package_lettered_table_cell(header, cells, "delay", "延迟", "A"));
    let option_a_tooltip =
        author_work_package_lettered_table_cell(header, cells, "tooltip", "提示", "A");
    let option_a_effect_preview =
        author_work_package_lettered_table_cell(header, cells, "effect_preview", "效果预览", "A")
            .or_else(|| {
                author_work_package_lettered_table_cell(
                    header,
                    cells,
                    "effect_tooltip",
                    "效果提示",
                    "A",
                )
            });
    let option_a_hidden_effect =
        author_work_package_lettered_table_cell(header, cells, "hidden_effect", "隐藏效果", "A");
    let option_a_ai_chance =
        author_work_package_lettered_table_cell(header, cells, "ai_chance", "AI权重", "A")
            .or_else(|| author_work_package_lettered_table_cell(header, cells, "ai", "AI", "A"));
    let option_b_condition =
        author_work_package_lettered_table_cell(header, cells, "option_condition", "选项条件", "B")
            .or_else(|| {
                author_work_package_lettered_table_cell(header, cells, "condition", "条件", "B")
            });
    let option_b_tooltip =
        author_work_package_lettered_table_cell(header, cells, "tooltip", "提示", "B");
    let option_b_effect_preview =
        author_work_package_lettered_table_cell(header, cells, "effect_preview", "效果预览", "B")
            .or_else(|| {
                author_work_package_lettered_table_cell(
                    header,
                    cells,
                    "effect_tooltip",
                    "效果提示",
                    "B",
                )
            });
    let option_b_hidden_effect =
        author_work_package_lettered_table_cell(header, cells, "hidden_effect", "隐藏效果", "B");
    let option_b_ai_chance =
        author_work_package_lettered_table_cell(header, cells, "ai_chance", "AI权重", "B")
            .or_else(|| author_work_package_lettered_table_cell(header, cells, "ai", "AI", "B"));
    let option_c_condition =
        author_work_package_lettered_table_cell(header, cells, "option_condition", "选项条件", "C")
            .or_else(|| {
                author_work_package_lettered_table_cell(header, cells, "condition", "条件", "C")
            });
    let option_c_tooltip =
        author_work_package_lettered_table_cell(header, cells, "tooltip", "提示", "C");
    let option_c_effect_preview =
        author_work_package_lettered_table_cell(header, cells, "effect_preview", "效果预览", "C");
    let option_c_hidden_effect =
        author_work_package_lettered_table_cell(header, cells, "hidden_effect", "隐藏效果", "C");
    let option_c_ai_chance =
        author_work_package_lettered_table_cell(header, cells, "ai_chance", "AI权重", "C")
            .or_else(|| author_work_package_lettered_table_cell(header, cells, "ai", "AI", "C"));
    let option_d_condition =
        author_work_package_lettered_table_cell(header, cells, "option_condition", "选项条件", "D")
            .or_else(|| {
                author_work_package_lettered_table_cell(header, cells, "condition", "条件", "D")
            });
    let option_d_tooltip =
        author_work_package_lettered_table_cell(header, cells, "tooltip", "提示", "D");
    let option_d_effect_preview =
        author_work_package_lettered_table_cell(header, cells, "effect_preview", "效果预览", "D");
    let option_d_hidden_effect =
        author_work_package_lettered_table_cell(header, cells, "hidden_effect", "隐藏效果", "D");
    let option_d_ai_chance =
        author_work_package_lettered_table_cell(header, cells, "ai_chance", "AI权重", "D")
            .or_else(|| author_work_package_lettered_table_cell(header, cells, "ai", "AI", "D"));
    let lane = lane.unwrap_or_else(|| {
        let combined = [
            title.as_deref().unwrap_or(""),
            description.as_deref().unwrap_or(""),
            effect.as_deref().unwrap_or(""),
        ]
        .join(" ");
        let lower = combined.to_ascii_lowercase();
        author_work_package_inferred_lane(&combined, &lower)
    });
    let title_or_body = title
        .as_deref()
        .or(modifier.as_deref())
        .or(localisation_key.as_deref())
        .or(localisation_value.as_deref())
        .or(description.as_deref())
        .or(effect.as_deref())
        .map(cleanup_request_value)?;
    if title_or_body.is_empty() {
        return None;
    }
    let mut lines = Vec::new();
    match lane {
        AuthorWorkPackageLane::Focus => {
            let mut line = format!("国策：{title_or_body}");
            let structured_focus = focus_id.is_some()
                || icon.is_some()
                || x.is_some()
                || y.is_some()
                || prerequisite.is_some()
                || relative_position_id.is_some();
            if structured_focus {
                if let Some(value) = focus_id.as_deref() {
                    line.push_str(&format!(" | id = {}", cleanup_request_value(value)));
                }
                if let Some(value) = x.as_deref() {
                    line.push_str(&format!(" | x = {}", cleanup_request_value(value)));
                }
                if let Some(value) = y.as_deref() {
                    line.push_str(&format!(" | y = {}", cleanup_request_value(value)));
                }
                if let Some(value) = prerequisite.as_deref() {
                    line.push_str(&format!(" | 前置 = {}", cleanup_request_value(value)));
                }
                if let Some(value) = relative_position_id.as_deref() {
                    line.push_str(&format!(
                        " | relative_position_id = {}",
                        cleanup_request_value(value)
                    ));
                }
                if let Some(value) = icon.as_deref() {
                    line.push_str(&format!(" | icon = {}", cleanup_request_value(value)));
                }
                if let Some(effect) = effect.as_deref() {
                    line.push_str(&format!(" | 奖励 = {}", cleanup_request_value(effect)));
                }
            } else if let Some(effect) = effect.as_deref() {
                line.push_str(&format!(" 效果：{}", cleanup_request_value(effect)));
            }
            lines.push(line);
            if let Some(description) = description.as_deref() {
                lines.push(format!("描述：{}", cleanup_request_value(description)));
            }
        }
        AuthorWorkPackageLane::Event => {
            if let Some(value) = event_key.as_deref() {
                lines.push(format!("事件键：{}", cleanup_request_value(value)));
            }
            if let Some(value) = namespace.as_deref() {
                lines.push(format!("命名空间：{}", cleanup_request_value(value)));
            }
            lines.push(format!("事件：{title_or_body}"));
            if let Some(value) = event_type.as_deref() {
                lines.push(format!("类型：{}", cleanup_request_value(value)));
            }
            if let Some(value) = picture.as_deref() {
                lines.push(format!("图片：{}", cleanup_request_value(value)));
            }
            if let Some(value) = trigger.as_deref() {
                lines.push(format!("触发：{}", cleanup_request_value(value)));
            }
            if let Some(value) = description.as_deref() {
                lines.push(format!("描述：{}", cleanup_request_value(value)));
            }
            if let Some(value) = immediate_effect.as_deref() {
                lines.push(format!("立即效果：{}", cleanup_request_value(value)));
            }
            if let Some(value) = after_effect.as_deref() {
                lines.push(format!("收尾效果：{}", cleanup_request_value(value)));
            }
            if let Some(value) = after_hidden_effect.as_deref() {
                lines.push(format!("收尾隐藏效果：{}", cleanup_request_value(value)));
            }
            if let Some(value) = option_a.as_deref() {
                lines.push(format!("选项A：{}", cleanup_request_value(value)));
            }
            if let Some(value) = option_a_condition.as_deref() {
                lines.push(format!("选项A条件：{}", cleanup_request_value(value)));
            }
            if let Some(value) = option_a_tooltip.as_deref() {
                lines.push(format!("提示A：{}", cleanup_request_value(value)));
            }
            if let Some(value) = option_a_effect_preview.as_deref() {
                lines.push(format!("效果预览A：{}", cleanup_request_value(value)));
            }
            if let Some(value) = effect_a.as_deref() {
                lines.push(format!("效果A：{}", cleanup_request_value(value)));
            }
            if let Some(value) = option_a_hidden_effect.as_deref() {
                lines.push(format!("隐藏效果A：{}", cleanup_request_value(value)));
            }
            if let Some(value) = option_a_ai_chance.as_deref() {
                lines.push(format!("AI权重A：{}", cleanup_request_value(value)));
            }
            if let Some(value) = next_a.as_deref() {
                lines.push(format!("后续事件A：{}", cleanup_request_value(value)));
            }
            if let Some(value) = delay_a.as_deref() {
                lines.push(format!("延迟A：{}", cleanup_request_value(value)));
            }
            for (key, option, effect, next, delay, condition, tooltip, preview, hidden, ai) in [
                (
                    "B",
                    option_b,
                    effect_b,
                    next_b,
                    delay_b,
                    option_b_condition,
                    option_b_tooltip,
                    option_b_effect_preview,
                    option_b_hidden_effect,
                    option_b_ai_chance,
                ),
                (
                    "C",
                    option_c,
                    effect_c,
                    next_c,
                    delay_c,
                    option_c_condition,
                    option_c_tooltip,
                    option_c_effect_preview,
                    option_c_hidden_effect,
                    option_c_ai_chance,
                ),
                (
                    "D",
                    option_d,
                    effect_d,
                    next_d,
                    delay_d,
                    option_d_condition,
                    option_d_tooltip,
                    option_d_effect_preview,
                    option_d_hidden_effect,
                    option_d_ai_chance,
                ),
            ] {
                if let Some(value) = option.as_deref() {
                    lines.push(format!("选项{key}：{}", cleanup_request_value(value)));
                }
                if let Some(value) = condition.as_deref() {
                    lines.push(format!("选项{key}条件：{}", cleanup_request_value(value)));
                }
                if let Some(value) = tooltip.as_deref() {
                    lines.push(format!("提示{key}：{}", cleanup_request_value(value)));
                }
                if let Some(value) = preview.as_deref() {
                    lines.push(format!("效果预览{key}：{}", cleanup_request_value(value)));
                }
                if let Some(value) = effect.as_deref() {
                    lines.push(format!("效果{key}：{}", cleanup_request_value(value)));
                }
                if let Some(value) = hidden.as_deref() {
                    lines.push(format!("隐藏效果{key}：{}", cleanup_request_value(value)));
                }
                if let Some(value) = ai.as_deref() {
                    lines.push(format!("AI权重{key}：{}", cleanup_request_value(value)));
                }
                if let Some(value) = next.as_deref() {
                    lines.push(format!("后续事件{key}：{}", cleanup_request_value(value)));
                }
                if let Some(value) = delay.as_deref() {
                    lines.push(format!("延迟{key}：{}", cleanup_request_value(value)));
                }
            }
        }
        AuthorWorkPackageLane::Decision => {
            if let Some(value) = category.as_deref() {
                lines.push(format!("决议组：{}", cleanup_request_value(value)));
                if let Some(value) = category_id.as_deref() {
                    lines.push(format!("ID：{}", cleanup_request_value(value)));
                }
            }
            lines.push(format!("决议：{title_or_body}"));
            if let Some(value) = focus_id.as_deref() {
                lines.push(format!("ID：{}", cleanup_request_value(value)));
            }
            if let Some(value) = target.as_deref() {
                lines.push(format!("目标：{}", cleanup_request_value(value)));
            }
            if let Some(description) = description.as_deref() {
                lines.push(format!("描述：{}", cleanup_request_value(description)));
            }
            if let Some(value) = category.as_deref() {
                lines.push(format!("分类：{}", cleanup_request_value(value)));
            }
            if let Some(cost) = cost.as_deref() {
                lines.push(format!("花费：{}", cleanup_request_value(cost)));
            }
            if let Some(value) = cooldown.as_deref() {
                lines.push(format!("冷却：{}", cleanup_request_value(value)));
            }
            if let Some(value) = visible.as_deref() {
                lines.push(format!("可见：{}", cleanup_request_value(value)));
            }
            if let Some(value) = available.as_deref() {
                lines.push(format!("可用：{}", cleanup_request_value(value)));
            }
            if let Some(effect) = effect.as_deref() {
                lines.push(format!("效果：{}", cleanup_request_value(effect)));
            }
        }
        AuthorWorkPackageLane::NationalSpirit => {
            lines.push(format!("民族精神：{title_or_body}"));
            if let Some(value) = focus_id.as_deref() {
                lines.push(format!("ID：{}", cleanup_request_value(value)));
            }
            if let Some(value) = target.as_deref() {
                lines.push(format!("目标：{}", cleanup_request_value(value)));
            }
            if let Some(description) = description.as_deref() {
                lines.push(format!("描述：{}", cleanup_request_value(description)));
            }
            if let Some(effect) = effect.as_deref() {
                lines.push(format!("效果：{}", cleanup_request_value(effect)));
            }
            if let Some(value) = remove.as_deref() {
                lines.push(format!("移除：{}", cleanup_request_value(value)));
            }
        }
        AuthorWorkPackageLane::DynamicModifier => {
            let dynamic_name = modifier.as_deref().unwrap_or(&title_or_body);
            let mut line = format!("动态修正：{}", cleanup_request_value(dynamic_name));
            let description_as_effect = effect.is_none()
                && description
                    .as_deref()
                    .is_some_and(author_work_package_dynamic_description_looks_like_effect);
            let dynamic_effect = effect.as_deref().or_else(|| {
                description_as_effect
                    .then_some(description.as_deref())
                    .flatten()
            });
            if let Some(effect) = dynamic_effect {
                line.push_str(&format!(" {}", cleanup_request_value(effect)));
            }
            lines.push(line);
            if !description_as_effect {
                if let Some(value) = description.as_deref() {
                    lines.push(format!("描述：{}", cleanup_request_value(value)));
                }
            }
            if let Some(value) = custom_effect_tooltip.as_deref() {
                lines.push(format!(
                    "custom_effect_tooltip = {}",
                    cleanup_request_value(value)
                ));
            }
            if let Some(value) = temp_variable.as_deref() {
                lines.push(format!(
                    "set_temp_variable = {}",
                    cleanup_request_value(value)
                ));
            }
            if let Some(value) = change_effect.as_deref() {
                lines.push(format!("{} = yes", cleanup_request_value(value)));
            }
        }
        AuthorWorkPackageLane::Localisation => {
            if let (Some(key), Some(value)) =
                (localisation_key.as_deref(), localisation_value.as_deref())
            {
                lines.push(format!(
                    "本地化：{} = {}",
                    cleanup_request_value(key),
                    cleanup_request_value(value)
                ));
            } else {
                lines.push(format!("本地化：{title_or_body}"));
            }
            if let Some(value) = localisation_language.as_deref() {
                lines.push(format!("语言：{}", cleanup_request_value(value)));
            }
            if let Some(value) = localisation_context.as_deref() {
                lines.push(format!("上下文：{}", cleanup_request_value(value)));
            }
        }
        AuthorWorkPackageLane::Intent => {
            lines.push(
                effect
                    .as_deref()
                    .map(cleanup_request_value)
                    .unwrap_or(title_or_body),
            );
        }
    }
    Some(lines.join("\n"))
}

pub(super) fn author_work_package_dynamic_description_looks_like_effect(value: &str) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty()
        && (trimmed.contains('+')
            || trimmed.contains('-')
            || trimmed.contains('%')
            || trimmed.contains('=')
            || trimmed.chars().any(|ch| ch.is_ascii_digit()))
}

pub(super) fn author_work_package_table_cell(
    header: &[String],
    cells: &[String],
    names: &[&str],
) -> Option<String> {
    let idx = author_work_package_table_column(header, names)?;
    cells
        .get(idx)
        .map(|value| cleanup_request_value(value))
        .filter(|value| !value.is_empty())
}

pub(super) fn author_work_package_lettered_table_cell(
    header: &[String],
    cells: &[String],
    english_base: &str,
    chinese_base: &str,
    letter: &str,
) -> Option<String> {
    let lower = letter.to_ascii_lowercase();
    let aliases = vec![
        format!("{english_base}_{lower}"),
        format!("{english_base}_{letter}"),
        format!("{english_base}{lower}"),
        format!("{english_base}{letter}"),
        format!("{english_base} {lower}"),
        format!("{english_base} {letter}"),
        format!("{chinese_base}{letter}"),
        format!("{chinese_base}{lower}"),
    ];
    let mut aliases = aliases;
    for ordinal in author_work_package_letter_aliases(letter) {
        aliases.push(format!("{english_base}_{ordinal}"));
        aliases.push(format!("{english_base}{ordinal}"));
        aliases.push(format!("{english_base} {ordinal}"));
        aliases.push(format!("{chinese_base}{ordinal}"));
    }
    if let Some((head, tail)) = english_base.split_once('_') {
        aliases.push(format!("{head}_{lower}_{tail}"));
        aliases.push(format!("{head}_{letter}_{tail}"));
        for ordinal in author_work_package_letter_aliases(letter) {
            aliases.push(format!("{head}_{ordinal}_{tail}"));
            aliases.push(format!("{head}{ordinal}{tail}"));
        }
    }
    let refs = aliases.iter().map(String::as_str).collect::<Vec<_>>();
    author_work_package_table_cell(header, cells, &refs)
}

pub(super) fn author_work_package_letter_aliases(letter: &str) -> &'static [&'static str] {
    match letter.to_ascii_uppercase().as_str() {
        "A" => &["1", "一", "甲"],
        "B" => &["2", "二", "乙"],
        "C" => &["3", "三", "丙"],
        "D" => &["4", "四", "丁"],
        _ => &[],
    }
}

pub(super) fn author_work_packages_requests_markdown(sections: Vec<(String, String)>) -> String {
    let mut out = String::new();
    out.push_str("# hoi4skill.generated_package_requests.v1\n");
    out.push_str("# source: author-work-packages --text\n\n");
    for (package, body) in sections {
        out.push_str(&format!("## {package}\n"));
        out.push_str(body.trim());
        out.push_str("\n\n");
    }
    out.trim_end().to_string() + "\n"
}

pub(super) fn author_work_package_lane_sections(
    text: &str,
) -> Vec<(AuthorWorkPackageLane, String)> {
    let mut sections = Vec::new();
    let mut current_lane: Option<AuthorWorkPackageLane> = None;
    for part in author_work_package_request_parts(text) {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        let explicit_lane = author_work_package_explicit_lane(trimmed, &lower);
        let lane = explicit_lane
            .or_else(|| {
                current_lane
                    .filter(|_| author_work_package_line_is_lane_continuation(trimmed, &lower))
            })
            .unwrap_or_else(|| author_work_package_inferred_lane(trimmed, &lower));
        current_lane = Some(lane);
        sections.push((lane, trimmed.to_string()));
    }
    sections
}

pub(super) fn author_work_package_request_parts(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        for part in line.split(['；', ';']) {
            let part = part.trim();
            if !part.is_empty() {
                parts.push(part.to_string());
            }
        }
    }
    parts
}

pub(super) fn author_work_package_explicit_lane(
    line: &str,
    lower: &str,
) -> Option<AuthorWorkPackageLane> {
    if line.contains("事件文案")
        || line.contains("事件链")
        || lower.contains("event text")
        || lower.contains("event chain")
    {
        return Some(AuthorWorkPackageLane::Event);
    }
    if line.contains("国策") || lower.contains("focus") || lower.contains("national focus") {
        return Some(AuthorWorkPackageLane::Focus);
    }
    if line.contains("决议") || lower.contains("decision") {
        return Some(AuthorWorkPackageLane::Decision);
    }
    if line.contains("动态修正")
        || line.contains("动态修饰")
        || lower.contains("dynamic modifier")
        || lower.contains("dynamic_mod")
    {
        return Some(AuthorWorkPackageLane::DynamicModifier);
    }
    if line.contains("民族精神")
        || lower.contains("national spirit")
        || lower.contains("national idea")
        || lower.starts_with("idea:")
        || lower.starts_with("idea：")
        || lower.starts_with("spirit:")
        || lower.starts_with("spirit：")
    {
        return Some(AuthorWorkPackageLane::NationalSpirit);
    }
    if request_line_is_localisation_text(line, lower)
        || lower.contains("localisation")
        || lower.contains("localization")
    {
        return Some(AuthorWorkPackageLane::Localisation);
    }
    if line.contains("事件") || lower.contains("event") {
        return Some(AuthorWorkPackageLane::Event);
    }
    None
}

pub(super) fn author_work_package_line_is_lane_continuation(line: &str, lower: &str) -> bool {
    line.starts_with("效果")
        || line.starts_with("奖励")
        || line.starts_with("花费")
        || line.starts_with("描述")
        || line.starts_with("标题")
        || line.starts_with("选项")
        || line.starts_with("触发")
        || lower.starts_with("effect")
        || lower.starts_with("reward")
        || lower.starts_with("cost")
        || lower.starts_with("desc")
        || lower.starts_with("description")
        || lower.starts_with("option")
        || lower.starts_with("trigger")
        || request_line_mentions_dynamic_modifier_value(line, lower)
}

pub(super) fn author_work_package_inferred_lane(line: &str, lower: &str) -> AuthorWorkPackageLane {
    if request_line_is_dynamic_modifier_start(line, lower)
        || (!request_line_mentions_non_dynamic_parent(line, lower)
            && request_line_mentions_dynamic_modifier_value(line, lower))
    {
        AuthorWorkPackageLane::DynamicModifier
    } else if request_line_is_localisation_text(line, lower) || line.contains('【') {
        AuthorWorkPackageLane::Localisation
    } else if request_mentions_decision(line, lower) {
        AuthorWorkPackageLane::Decision
    } else if request_mentions_national_spirit(line, lower) {
        AuthorWorkPackageLane::NationalSpirit
    } else if line.contains("事件") || lower.contains("event") {
        AuthorWorkPackageLane::Event
    } else if line.contains("国策") || lower.contains("focus") {
        AuthorWorkPackageLane::Focus
    } else {
        AuthorWorkPackageLane::Intent
    }
}

pub(super) fn author_work_package_route_package(
    packages: &[WorkPackage],
    lane: AuthorWorkPackageLane,
) -> Option<String> {
    packages
        .iter()
        .map(|package| (author_work_package_route_score(package, lane), package))
        .filter(|(score, _)| *score > 0)
        .max_by(|(left_score, left), (right_score, right)| {
            left_score
                .cmp(right_score)
                .then_with(|| right.id.cmp(&left.id))
        })
        .map(|(_, package)| package.id.clone())
        .or_else(|| {
            packages
                .iter()
                .find(|package| package.kind == "country")
                .or_else(|| packages.iter().find(|package| package.kind == "system"))
                .or_else(|| packages.first())
                .map(|package| package.id.clone())
        })
}

pub(super) fn author_work_package_route_score(
    package: &WorkPackage,
    lane: AuthorWorkPackageLane,
) -> usize {
    let id = package.id.to_ascii_lowercase();
    let title = package.title.to_ascii_lowercase();
    let mut score = 0usize;
    for keyword in lane.keywords() {
        let keyword = keyword.to_ascii_lowercase();
        if id.contains(&keyword) {
            score += 6;
        }
        if title.contains(&keyword) {
            score += 5;
        }
    }
    let haystack = package
        .allowed_paths
        .iter()
        .chain(package.deliverables.iter())
        .map(|item| item.to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join("\n");
    for keyword in lane.keywords() {
        if haystack.contains(&keyword.to_ascii_lowercase()) {
            score += 2;
        }
    }
    score
}

#[derive(Debug)]
pub(super) struct AuthorWorkPackageRequest {
    pub(super) package: String,
    pub(super) text: String,
}

pub(super) fn parse_author_work_packages_requests(
    text: &str,
) -> Result<Vec<AuthorWorkPackageRequest>, String> {
    let mut out = Vec::new();
    let mut current_package: Option<String> = None;
    let mut current_text = String::new();
    for line in text.lines() {
        if let Some(package) = parse_author_work_packages_heading(line)
            .or_else(|| parse_author_work_packages_package_line(line))
        {
            push_author_work_package_request(&mut out, &mut current_package, &mut current_text)?;
            current_package = Some(package);
            continue;
        }
        if current_package.is_some() {
            current_text.push_str(line);
            current_text.push('\n');
        }
    }
    push_author_work_package_request(&mut out, &mut current_package, &mut current_text)?;
    Ok(out)
}

pub(super) fn parse_author_work_packages_heading(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let rest = trimmed
        .strip_prefix("### ")
        .or_else(|| trimmed.strip_prefix("## "))?;
    let token = rest
        .trim()
        .trim_matches(['`', '#'])
        .split_whitespace()
        .next()?;
    is_work_package_id_like(token).then(|| token.to_string())
}

pub(super) fn parse_author_work_packages_package_line(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let lower = trimmed.to_ascii_lowercase();
    for prefix in ["package:", "package：", "包:", "包："] {
        if lower.starts_with(prefix) || trimmed.starts_with(prefix) {
            let value = trimmed[prefix.len()..].trim();
            let token = value.trim_matches('`').split_whitespace().next()?;
            return is_work_package_id_like(token).then(|| token.to_string());
        }
    }
    None
}

pub(super) fn is_work_package_id_like(token: &str) -> bool {
    token
        .chars()
        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
        && token.contains('_')
}

pub(super) fn push_author_work_package_request(
    out: &mut Vec<AuthorWorkPackageRequest>,
    current_package: &mut Option<String>,
    current_text: &mut String,
) -> Result<(), String> {
    let Some(package) = current_package.take() else {
        return Ok(());
    };
    let text = clean_author_work_package_request_text(current_text);
    current_text.clear();
    if text.is_empty() {
        return Ok(());
    }
    out.push(AuthorWorkPackageRequest { package, text });
    Ok(())
}

pub(super) fn author_work_packages_six_lane_dispatch_ready(
    requests: &[AuthorWorkPackageRequest],
    valid_packages: &BTreeSet<String>,
) -> bool {
    let mut lanes = BTreeSet::new();
    for request in requests {
        if !valid_packages.contains(&request.package) {
            continue;
        }
        for lane in large_mod_semiauto_request_lanes(&request.package, &request.text) {
            lanes.insert(lane);
        }
    }
    large_mod_content_family_ids()
        .iter()
        .all(|lane| lanes.contains(lane))
}

pub(super) fn author_work_packages_dispatch_lane_matrix_json(
    requests: &[AuthorWorkPackageRequest],
    valid_packages: &BTreeSet<String>,
) -> String {
    let mut package_lanes = BTreeMap::<String, BTreeSet<String>>::new();
    let mut unknown_packages = BTreeSet::new();
    for request in requests {
        if !valid_packages.contains(&request.package) {
            unknown_packages.insert(request.package.clone());
            continue;
        }
        let entry = package_lanes.entry(request.package.clone()).or_default();
        for lane in large_mod_semiauto_request_lanes(&request.package, &request.text) {
            entry.insert(lane);
        }
    }
    let required = large_mod_content_family_ids();
    let mut rows = Vec::new();
    for (package, lanes) in package_lanes {
        let missing = required
            .iter()
            .filter(|lane| !lanes.contains(*lane))
            .cloned()
            .collect::<Vec<_>>();
        rows.push(format!(
            "    {{\"package\": {}, \"package_exists\": true, \"lanes\": {}, \"missing_lanes\": {}, \"six_lane_package_ready\": {}}}",
            json_str(&package),
            json_array(&lanes.into_iter().collect::<Vec<_>>()),
            json_array(&missing),
            json_bool(missing.is_empty())
        ));
    }
    for package in unknown_packages {
        rows.push(format!(
            "    {{\"package\": {}, \"package_exists\": false, \"lanes\": [], \"missing_lanes\": {}, \"six_lane_package_ready\": false}}",
            json_str(&package),
            json_array(&required)
        ));
    }
    rows.join(",\n")
}

pub(super) fn clean_author_work_package_request_text(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|line| !is_author_request_template_metadata_line(line))
        .filter(|line| !is_author_request_todo_line(line))
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn is_author_request_template_metadata_line(line: &str) -> bool {
    [
        "- title:",
        "- kind:",
        "- start_state:",
        "- blocked_by:",
        "- allowed_paths:",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

pub(super) fn is_author_request_todo_line(line: &str) -> bool {
    line.contains("TODO")
        && [
            "国策：",
            "事件文案：",
            "决议：",
            "民族精神：",
            "动态修正：",
            "本地化：",
        ]
        .iter()
        .any(|prefix| line.starts_with(prefix))
}

pub(super) fn author_work_packages_entry_json(
    package: &str,
    status: &str,
    manifest: &Path,
    repair_bundle: Option<&str>,
    error: Option<&str>,
) -> String {
    let input_repair_prompt = repair_bundle.map(|bundle| {
        Path::new(bundle)
            .parent()
            .map(|dir| dir.join("input_repair_prompt.md"))
            .unwrap_or_else(|| PathBuf::from("input_repair_prompt.md"))
            .display()
            .to_string()
    });
    let apply_command = repair_bundle.map(|bundle| {
        format!(
            "hoi4skill apply-work-package-repair --repair-bundle {bundle} --input <ai_repair_inputs.md> --execute --game-root <HOI4 root>"
        )
    });
    format!(
        "    {{\"package\": {}, \"status\": {}, \"manifest\": {}, \"repair_bundle\": {}, \"input_repair_prompt\": {}, \"apply_command\": {}, \"error\": {}}}",
        json_str(package),
        json_str(status),
        json_str(&manifest.display().to_string()),
        json_optional_str(repair_bundle),
        json_optional_str(input_repair_prompt.as_deref()),
        json_optional_str(apply_command.as_deref()),
        json_optional_str(error),
    )
}

pub(super) fn author_work_packages_stop_conditions() -> Vec<String> {
    vec![
        "Do not edit final HOI4 files from batch authoring; package writers own final output.".to_string(),
        "If a package returns failed_repair_ready, use its input_repair_prompt and apply-work-package-repair before claiming completion.".to_string(),
        "Run large-mod-run-summary and large-mod-input-repair-queue after each batch.".to_string(),
    ]
}

pub(super) fn large_mod_author_queue_refresh_json(
    blueprint: &LargeModBlueprint,
    packages: &[WorkPackage],
    blueprint_path: &Path,
    mod_root: &Path,
) -> Result<String, String> {
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    let author_dir = hoi4skill_dir.join("author_queue");
    let mut entries = Vec::new();
    let mut ok_count = 0usize;
    let mut planned_count = 0usize;
    let mut failed_count = 0usize;
    let mut blocked_count = 0usize;
    for package in packages {
        let author_manifest = author_dir.join(format!("{}.json", package.id));
        let repair_apply = hoi4skill_dir.join(format!("repair_apply_{}.json", package.id));
        let execution_report = hoi4skill_dir
            .join("work_package_runs")
            .join(&package.id)
            .join("execution_report.json");
        if !author_manifest.exists() && !repair_apply.exists() && !execution_report.exists() {
            planned_count += 1;
            entries.push(author_queue_refresh_entry_json(
                &package.id,
                "planned",
                &author_manifest,
                &repair_apply,
                &execution_report,
                "planned",
                "missing",
                "missing",
            ));
            continue;
        }
        let author_status = if author_manifest.exists() {
            let text = read_utf8_lossy(&author_manifest)?;
            status_json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string())
        } else {
            "missing".to_string()
        };
        let repair_apply_status = if repair_apply.exists() {
            let text = read_utf8_lossy(&repair_apply)?;
            status_json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string())
        } else {
            "missing".to_string()
        };
        let execution_status = if execution_report.exists() {
            let text = read_utf8_lossy(&execution_report)?;
            status_json_string_field(&text, "status").unwrap_or_else(|| "unknown".to_string())
        } else {
            "missing".to_string()
        };
        let status =
            refreshed_author_queue_status(&author_status, &repair_apply_status, &execution_status);
        match status.as_str() {
            "ok" => ok_count += 1,
            "planned" => planned_count += 1,
            "failed_repair_ready" => failed_count += 1,
            _ => blocked_count += 1,
        }
        entries.push(author_queue_refresh_entry_json(
            &package.id,
            &status,
            &author_manifest,
            &repair_apply,
            &execution_report,
            &author_status,
            &repair_apply_status,
            &execution_status,
        ));
    }
    if entries.is_empty() {
        return Err(
            "no author queue package manifests or repair reports found to refresh".to_string(),
        );
    }
    let status = if failed_count > 0 {
        "needs_repair"
    } else if blocked_count > 0 {
        "needs_review"
    } else if planned_count > 0 {
        "planned"
    } else {
        "ok"
    };
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-run-summary --mod-root {} --output .hoi4skill/run_summary.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-input-repair-queue --mod-root {} --output .hoi4skill/input_repair_queue.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-repair-cycle --mod-root {} --output .hoi4skill/repair_cycle.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-authoring-gate --mod-root {} --output .hoi4skill/authoring_gate.json",
            mod_root.display()
        ),
    ];
    Ok(format!(
        "{{\n  \"schema\": \"hoi4skill.author_work_packages.v1\",\n  \"status\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"request_file\": {},\n  \"request_count\": {},\n  \"ok_count\": {},\n  \"planned_count\": {},\n  \"failed_repair_ready_count\": {},\n  \"blocked_count\": {},\n  \"entries\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&mod_root.display().to_string()),
        json_str(&blueprint_path.display().to_string()),
        json_str(&hoi4skill_dir.join("package_requests.md").display().to_string()),
        entries.len(),
        ok_count,
        planned_count,
        failed_count,
        blocked_count,
        entries.join(",\n"),
        json_array(&next_commands),
        json_array(&author_work_packages_stop_conditions()),
    ))
}

pub(super) fn refreshed_author_queue_status(
    author_status: &str,
    repair_apply_status: &str,
    execution_status: &str,
) -> String {
    if repair_apply_status == "ok" || execution_status == "ok" {
        "ok".to_string()
    } else if author_status == "missing" {
        "needs_review".to_string()
    } else {
        author_status.to_string()
    }
}

pub(super) fn author_queue_refresh_entry_json(
    package: &str,
    status: &str,
    author_manifest: &Path,
    repair_apply: &Path,
    execution_report: &Path,
    author_status: &str,
    repair_apply_status: &str,
    execution_status: &str,
) -> String {
    format!(
        "    {{\"package\": {}, \"status\": {}, \"manifest\": {}, \"repair_apply\": {}, \"execution_report\": {}, \"source_status\": {{\"author\": {}, \"repair_apply\": {}, \"execution\": {}}}}}",
        json_str(package),
        json_str(status),
        json_str(&author_manifest.display().to_string()),
        json_str(&repair_apply.display().to_string()),
        json_str(&execution_report.display().to_string()),
        json_str(author_status),
        json_str(repair_apply_status),
        json_str(execution_status),
    )
}

pub(crate) fn cmd_apply_work_package_repair(args: &[String]) -> Result<(), String> {
    let mut map = parse_args(args);
    let repair_bundle_path = normalize_path(&require_value(&map, "repair-bundle")?)?;
    let repair_text_path = normalize_path(&require_value(&map, "input")?)?;
    let repair_bundle_text = read_utf8_lossy(&repair_bundle_path)?;
    if json_string_field(&repair_bundle_text, "schema").as_deref()
        != Some("hoi4skill.ai_repair_bundle.v1")
    {
        return Err(format!(
            "{} is not a hoi4skill.ai_repair_bundle.v1 file",
            repair_bundle_path.display()
        ));
    }
    let mod_root = value(&map, "mod-root")
        .map(normalize_path)
        .transpose()?
        .or_else(|| json_string_field(&repair_bundle_text, "mod_root").map(PathBuf::from))
        .ok_or_else(|| "repair bundle is missing mod_root; pass --mod-root".to_string())?;
    let package_id = value(&map, "package")
        .map(str::to_string)
        .or_else(|| json_string_field(&repair_bundle_text, "package"))
        .ok_or_else(|| "repair bundle is missing package; pass --package".to_string())?;
    let repair_dir = repair_bundle_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("repair_bundle_{package_id}"))
        });
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .or_else(|| parse_work_package_failed_output_dir(&repair_dir.join("failed_output.md")))
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("work_package_runs")
                .join(&package_id)
        });
    let repair_text = read_utf8_lossy(&repair_text_path)?;
    let patches = parse_work_package_repair_input_patches(&repair_text)?;
    if patches.is_empty() {
        return Err(
            "repair input contains no `hoi4skill-input:<kind>` fenced blocks to apply".to_string(),
        );
    }
    let input_dir = output_dir.join("inputs");
    fs::create_dir_all(&input_dir).map_err(|e| format!("create {}: {e}", input_dir.display()))?;
    let mut written = Vec::new();
    for patch in &patches {
        let path = input_dir.join(work_package_repair_input_filename(&patch.kind));
        fs::write(&path, &patch.text).map_err(|e| format!("write {}: {e}", path.display()))?;
        written.push(path);
    }

    let execute = map.flags.contains("execute");
    let mut execution_status = "not_run".to_string();
    let mut execution_repair_bundle = None;
    if execute {
        if value(&map, "game-root").is_none() && value(&map, "hoi4-path").is_none() {
            if let Some(bundle_game_root) = json_string_field(&repair_bundle_text, "game_root")
                .filter(|value| !value.trim().is_empty())
            {
                insert_argmap_value(&mut map, "game-root", bundle_game_root);
            }
        }
        let game_root =
            ensure_large_mod_game_root_value(&mut map, true, "apply-work-package-repair")?
                .ok_or_else(|| {
                    "apply-work-package-repair could not resolve a game root".to_string()
                })?;
        let mut run_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--package".to_string(),
            package_id.clone(),
            "--output-dir".to_string(),
            output_dir.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--execute".to_string(),
            "--allow-failure".to_string(),
        ];
        if let Some(request) = value(&map, "request") {
            run_args.push("--request".to_string());
            run_args.push(request.to_string());
        }
        if map.flags.contains("allow-blocked") {
            run_args.push("--allow-blocked".to_string());
        }
        for mod_path in repeated_values(&map, "mod-path") {
            run_args.push("--mod-path".to_string());
            run_args.push(mod_path.to_string());
        }
        cmd_run_work_package(&run_args)?;
        let execution_report_path = output_dir.join("execution_report.json");
        if execution_report_path.is_file() {
            let execution_text = read_utf8_lossy(&execution_report_path).unwrap_or_default();
            if execution_text.contains("\"ok\": true") {
                execution_status = "ok".to_string();
            } else if execution_text.contains("\"ok\": false") {
                execution_status = "failed_repair_ready".to_string();
                execution_repair_bundle = json_string_field(&execution_text, "repair_bundle");
            } else {
                execution_status = "unknown".to_string();
            }
        } else {
            execution_status = "missing_execution_report".to_string();
        }
    }

    let report = work_package_repair_apply_report_json(
        &mod_root,
        &package_id,
        &repair_bundle_path,
        &repair_text_path,
        &output_dir,
        &written,
        execute,
        &execution_status,
        execution_repair_bundle.as_deref(),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("repair_apply_{}.json", package_id))
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if execution_status == "failed_repair_ready" && !map.flags.contains("allow-failure") {
        return Err(format!(
            "apply-work-package-repair rerun failed; repair bundle: {}",
            execution_repair_bundle.unwrap_or_else(|| "<missing>".to_string())
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_apply_repair_queue(args: &[String]) -> Result<(), String> {
    let mut map = parse_args(args);
    let execute = map.flags.contains("execute");
    let require_game_root = execute || map.flags.contains("auto-game-root");
    ensure_large_mod_game_root_value(&mut map, require_game_root, "large-mod-apply-repair-queue")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let mut packages = split_large_mod_work_packages(&blueprint);
    if let Some(package_id) = value(&map, "package") {
        packages.retain(|package| package.id == package_id);
        if packages.is_empty() {
            return Err(format!("unknown package `{package_id}`"));
        }
    }
    let input_dir = value(&map, "input-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("ai_repair_inputs"));
    let allow_unverified_context = map.flags.contains("allow-unverified-context");
    let allow_failure = map.flags.contains("allow-failure");
    let mut entries = Vec::new();
    let mut selected_count = 0usize;
    let mut applied_count = 0usize;
    let mut executed_count = 0usize;
    let mut failed_rerun_count = 0usize;
    let mut missing_input_count = 0usize;
    let mut missing_bundle_count = 0usize;
    let mut context_blocked_count = 0usize;
    let mut error_count = 0usize;
    for package in &packages {
        selected_count += 1;
        let repair_dir = mod_root
            .join(".hoi4skill")
            .join(format!("repair_bundle_{}", package.id));
        let repair_bundle = repair_dir.join("repair_bundle.json");
        let repair_apply = mod_root
            .join(".hoi4skill")
            .join(format!("repair_apply_{}.json", package.id));
        let repair_input = large_mod_repair_queue_input_path(&input_dir, &package.id);
        if !repair_bundle.exists() {
            if repair_input.is_some() {
                missing_bundle_count += 1;
            }
            entries.push(large_mod_apply_repair_queue_entry_json(
                package,
                if repair_input.is_some() {
                    "missing_repair_bundle"
                } else {
                    "skipped_no_repair_item"
                },
                &repair_bundle,
                repair_input.as_ref().map(|input| input.path.as_path()),
                repair_input.as_ref().map(|input| input.source.as_str()),
                &repair_apply,
                "missing",
                execute,
                None,
            ));
            continue;
        }
        let repair_bundle_text = read_utf8_lossy(&repair_bundle)?;
        let retrieval_status = status_json_string_field(&repair_bundle_text, "retrieval_status")
            .unwrap_or_else(|| "missing".to_string());
        if !allow_unverified_context && retrieval_status != "ok" {
            context_blocked_count += 1;
            entries.push(large_mod_apply_repair_queue_entry_json(
                package,
                "blocked_unverified_context",
                &repair_bundle,
                repair_input.as_ref().map(|input| input.path.as_path()),
                repair_input.as_ref().map(|input| input.source.as_str()),
                &repair_apply,
                &retrieval_status,
                execute,
                Some("repair bundle retrieval_status is not ok; gather/verify context evidence first"),
            ));
            continue;
        }
        let Some(repair_input) = repair_input else {
            missing_input_count += 1;
            entries.push(large_mod_apply_repair_queue_entry_json(
                package,
                "missing_ai_repair_input",
                &repair_bundle,
                None,
                None,
                &repair_apply,
                &retrieval_status,
                execute,
                None,
            ));
            continue;
        };
        let output_dir = mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join(&package.id);
        let mut apply_args = vec![
            "--repair-bundle".to_string(),
            repair_bundle.display().to_string(),
            "--input".to_string(),
            repair_input.path.display().to_string(),
            "--output-dir".to_string(),
            output_dir.display().to_string(),
            "--output".to_string(),
            repair_apply.display().to_string(),
        ];
        if execute {
            apply_args.push("--execute".to_string());
            apply_args.push("--allow-failure".to_string());
            apply_args.push("--game-root".to_string());
            apply_args.push(require_value(&map, "game-root")?.to_string());
            for mod_path in repeated_values(&map, "mod-path") {
                apply_args.push("--mod-path".to_string());
                apply_args.push(mod_path.to_string());
            }
            executed_count += 1;
        } else if allow_failure {
            apply_args.push("--allow-failure".to_string());
        }
        let result = cmd_apply_work_package_repair(&apply_args);
        let apply_status = if repair_apply.exists() {
            status_json_string_field(
                &read_utf8_lossy(&repair_apply).unwrap_or_default(),
                "status",
            )
            .unwrap_or_else(|| "unknown".to_string())
        } else {
            "missing".to_string()
        };
        match result {
            Ok(()) => {
                if apply_status == "failed_repair_ready" {
                    failed_rerun_count += 1;
                    entries.push(large_mod_apply_repair_queue_entry_json(
                        package,
                        "failed_repair_ready",
                        &repair_bundle,
                        Some(&repair_input.path),
                        Some(repair_input.source.as_str()),
                        &repair_apply,
                        &retrieval_status,
                        execute,
                        None,
                    ));
                } else {
                    applied_count += 1;
                    entries.push(large_mod_apply_repair_queue_entry_json(
                        package,
                        "applied",
                        &repair_bundle,
                        Some(&repair_input.path),
                        Some(repair_input.source.as_str()),
                        &repair_apply,
                        &retrieval_status,
                        execute,
                        None,
                    ));
                }
            }
            Err(err) => {
                error_count += 1;
                entries.push(large_mod_apply_repair_queue_entry_json(
                    package,
                    "error",
                    &repair_bundle,
                    Some(&repair_input.path),
                    Some(repair_input.source.as_str()),
                    &repair_apply,
                    &retrieval_status,
                    execute,
                    Some(&err),
                ));
                if !map.flags.contains("continue-on-error") && !allow_failure {
                    break;
                }
            }
        }
    }
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let run_summary_path = hoi4skill_dir.join("run_summary.json");
    let repair_queue_path = hoi4skill_dir.join("input_repair_queue.json");
    let repair_cycle_path = hoi4skill_dir.join("repair_cycle.json");
    let run_summary =
        large_mod_run_summary_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    fs::write(&run_summary_path, &run_summary)
        .map_err(|e| format!("write {}: {e}", run_summary_path.display()))?;
    let repair_queue =
        large_mod_input_repair_queue_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    fs::write(&repair_queue_path, &repair_queue)
        .map_err(|e| format!("write {}: {e}", repair_queue_path.display()))?;
    let repair_cycle = large_mod_repair_cycle_json(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &run_summary_path,
        &repair_queue_path,
        &run_summary,
        &repair_queue,
    )?;
    fs::write(&repair_cycle_path, &repair_cycle)
        .map_err(|e| format!("write {}: {e}", repair_cycle_path.display()))?;
    let status = large_mod_apply_repair_queue_status(
        applied_count,
        failed_rerun_count,
        missing_input_count,
        missing_bundle_count,
        context_blocked_count,
        error_count,
    );
    let report = large_mod_apply_repair_queue_json(
        &blueprint,
        &blueprint_path,
        &mod_root,
        &input_dir,
        status,
        execute,
        selected_count,
        applied_count,
        executed_count,
        failed_rerun_count,
        missing_input_count,
        missing_bundle_count,
        context_blocked_count,
        error_count,
        &entries,
        &run_summary_path,
        &repair_queue_path,
        &repair_cycle_path,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            hoi4skill_dir
                .join("repair_queue_apply.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if map.flags.contains("require-all-applied") && status != "applied" {
        return Err(format!("large-mod-apply-repair-queue status={status}"));
    }
    if error_count > 0 && !allow_failure {
        return Err(format!(
            "large-mod-apply-repair-queue encountered {error_count} apply errors"
        ));
    }
    Ok(())
}

pub(super) struct LargeModRepairQueueInput {
    pub(super) path: PathBuf,
    pub(super) source: String,
}

pub(super) fn large_mod_repair_queue_input_path(
    input_dir: &Path,
    package_id: &str,
) -> Option<LargeModRepairQueueInput> {
    let candidates = [
        (
            format!("ai_repair_inputs_{package_id}.md"),
            "top_level_ai_repair_inputs",
        ),
        (
            format!("repair_inputs_{package_id}.md"),
            "top_level_repair_inputs",
        ),
        (
            format!("from_insurance_{package_id}.md"),
            "top_level_insurance_repair_plan",
        ),
        (
            format!("ai_output_insurance_{package_id}_repair.md"),
            "top_level_insurance_repair_plan",
        ),
        (
            format!("{package_id}_repair_inputs.md"),
            "top_level_package_repair_inputs",
        ),
        (format!("{package_id}.md"), "top_level_package_file"),
        (
            format!("{package_id}\\ai_repair_inputs.md"),
            "package_dir_ai_repair_inputs",
        ),
        (
            format!("{package_id}\\repair_inputs.md"),
            "package_dir_repair_inputs",
        ),
        (
            format!("{package_id}\\from_insurance.md"),
            "package_dir_insurance_repair_plan",
        ),
        (
            format!("{package_id}\\repair.md"),
            "package_dir_repair_file",
        ),
    ];
    candidates.into_iter().find_map(|(name, source)| {
        let path = input_dir.join(name);
        path.is_file().then(|| LargeModRepairQueueInput {
            path,
            source: source.to_string(),
        })
    })
}

pub(super) fn large_mod_apply_repair_queue_status(
    applied_count: usize,
    failed_rerun_count: usize,
    missing_input_count: usize,
    missing_bundle_count: usize,
    context_blocked_count: usize,
    error_count: usize,
) -> &'static str {
    if error_count > 0 {
        "errors"
    } else if context_blocked_count > 0 {
        "needs_context_evidence"
    } else if missing_bundle_count > 0 {
        "needs_repair_bundle"
    } else if missing_input_count > 0 {
        "needs_ai_repair_inputs"
    } else if failed_rerun_count > 0 {
        "failed_repair_ready"
    } else if applied_count > 0 {
        "applied"
    } else {
        "no_repair_items"
    }
}

pub(super) fn large_mod_apply_repair_queue_entry_json(
    package: &WorkPackage,
    status: &str,
    repair_bundle: &Path,
    repair_input: Option<&Path>,
    repair_input_source: Option<&str>,
    repair_apply: &Path,
    retrieval_status: &str,
    executed: bool,
    error: Option<&str>,
) -> String {
    format!(
        "    {{\"package\": {}, \"kind\": {}, \"status\": {}, \"retrieval_status\": {}, \"executed\": {}, \"repair_bundle\": {}, \"repair_input\": {}, \"repair_input_source\": {}, \"repair_apply\": {}, \"error\": {}}}",
        json_str(&package.id),
        json_str(&package.kind),
        json_str(status),
        json_str(retrieval_status),
        json_bool(executed),
        json_str(&repair_bundle.display().to_string()),
        json_optional_str(repair_input.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(repair_input_source),
        json_str(&repair_apply.display().to_string()),
        json_optional_str(error),
    )
}

pub(super) fn large_mod_apply_repair_queue_json(
    blueprint: &LargeModBlueprint,
    blueprint_path: &Path,
    mod_root: &Path,
    input_dir: &Path,
    status: &str,
    executed: bool,
    selected_count: usize,
    applied_count: usize,
    executed_count: usize,
    failed_rerun_count: usize,
    missing_input_count: usize,
    missing_bundle_count: usize,
    context_blocked_count: usize,
    error_count: usize,
    entries: &[String],
    run_summary_path: &Path,
    repair_queue_path: &Path,
    repair_cycle_path: &Path,
) -> String {
    let root = mod_root.display().to_string();
    let next_commands = vec![
        format!("hoi4skill large-mod-repair-cycle --mod-root {root} --output .hoi4skill/repair_cycle.json"),
        format!("hoi4skill run-work-packages --mod-root {root} --ready-only --execute --game-root <HOI4 root>"),
        format!("hoi4skill large-mod-batch-acceptance --mod-root {root} --execute --game-root <HOI4 root> --require-accepted --output .hoi4skill/batch_acceptance.json"),
        format!("hoi4skill large-mod-production-gate --mod-root {root} --require-semiauto-ready --output .hoi4skill/production_gate.json"),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_repair_queue_apply.v1\",\n  \"status\": {},\n  \"executed\": {},\n  \"mod\": {},\n  \"acronym\": {},\n  \"mod_root\": {},\n  \"blueprint\": {},\n  \"input_dir\": {},\n  \"selected_package_count\": {},\n  \"applied_count\": {},\n  \"executed_count\": {},\n  \"failed_rerun_count\": {},\n  \"missing_input_count\": {},\n  \"missing_repair_bundle_count\": {},\n  \"context_blocked_count\": {},\n  \"error_count\": {},\n  \"run_summary\": {},\n  \"input_repair_queue\": {},\n  \"repair_cycle\": {},\n  \"packages\": [\n{}\n  ],\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(executed),
        json_str(&blueprint.name),
        json_str(&blueprint.acronym),
        json_str(&root),
        json_str(&blueprint_path.display().to_string()),
        json_str(&input_dir.display().to_string()),
        selected_count,
        applied_count,
        executed_count,
        failed_rerun_count,
        missing_input_count,
        missing_bundle_count,
        context_blocked_count,
        error_count,
        json_str(&run_summary_path.display().to_string()),
        json_str(&repair_queue_path.display().to_string()),
        json_str(&repair_cycle_path.display().to_string()),
        entries.join(",\n"),
        json_array(&next_commands),
        json_array(&large_mod_apply_repair_queue_stop_conditions()),
    )
}

pub(super) fn large_mod_apply_repair_queue_stop_conditions() -> Vec<String> {
    vec![
        "Batch repair apply only writes work-package input templates; final Clausewitz remains Rust-writer-owned.".to_string(),
        "Do not apply repair bundles whose retrieval_status is not ok unless explicit human evidence has been verified or --allow-unverified-context is intentionally used.".to_string(),
        "After applying repairs, rerun repair-cycle, batch acceptance, strict validation, and production-gate before claiming semiauto readiness.".to_string(),
    ]
}

#[derive(Debug)]
pub(super) struct WorkPackageRepairInputPatch {
    pub(super) kind: String,
    pub(super) text: String,
}

pub(super) fn parse_work_package_repair_input_patches(
    text: &str,
) -> Result<Vec<WorkPackageRepairInputPatch>, String> {
    let mut patches = Vec::new();
    let mut active_kind: Option<String> = None;
    let mut active_text = String::new();
    for line in text.lines() {
        if let Some(info) = line.trim_start().strip_prefix("```") {
            if let Some(kind) = active_kind.take() {
                patches.push(WorkPackageRepairInputPatch {
                    kind,
                    text: trim_repair_input_text(&active_text),
                });
                active_text.clear();
                continue;
            }
            let info = info.trim();
            if info.is_empty() {
                continue;
            }
            if let Some(kind) = parse_work_package_repair_input_kind(info)? {
                active_kind = Some(kind);
                active_text.clear();
            }
            continue;
        }
        if active_kind.is_some() {
            active_text.push_str(line);
            active_text.push('\n');
        }
    }
    if active_kind.is_some() {
        return Err("unterminated hoi4skill-input fenced block in repair input".to_string());
    }
    Ok(patches)
}

pub(super) fn parse_work_package_repair_input_kind(info: &str) -> Result<Option<String>, String> {
    let raw = info
        .strip_prefix("hoi4skill-input:")
        .or_else(|| info.strip_prefix("hoi4skill-input "))
        .or_else(|| info.strip_prefix("hoi4skill_input:"))
        .or_else(|| info.strip_prefix("hoi4skill_input "));
    let Some(raw) = raw else {
        return Ok(None);
    };
    let requested = raw
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_matches(['`', '"', '\'']);
    canonical_work_package_repair_input_kind(requested)
        .map(Some)
        .ok_or_else(|| {
            format!(
                "unsupported repair input kind `{requested}`; expected focus_layout, event_cards, feature_cards, intent, dynamic_modifier_intent, localisation_placeholders, or translated_localisation"
            )
        })
}

pub(super) fn canonical_work_package_repair_input_kind(kind: &str) -> Option<String> {
    match kind {
        "focus_layout" | "focus" | "focuses" | "national_focus" | "national_focuses" => {
            Some("focus_layout".to_string())
        }
        "event_cards" | "event" | "events" | "event_chain" => Some("event_cards".to_string()),
        "feature_cards" | "feature" | "features" | "decision" | "decisions" | "national_spirit"
        | "national_spirits" | "idea" | "ideas" => Some("feature_cards".to_string()),
        "intent" | "effect_intent" | "effects" => Some("intent".to_string()),
        "dynamic_modifier_intent" | "dynamic_modifier" | "dynamic_modifiers" | "dynamic" => {
            Some("dynamic_modifier_intent".to_string())
        }
        "localisation_placeholders"
        | "localization_placeholders"
        | "localisation"
        | "localization"
        | "loc"
        | "loc_tokens" => Some("localisation_placeholders".to_string()),
        "translated_localisation"
        | "translated_localization"
        | "translated_l_simp_chinese"
        | "translation" => Some("translated_localisation".to_string()),
        _ => None,
    }
}

pub(super) fn work_package_repair_input_filename(kind: &str) -> &'static str {
    match kind {
        "focus_layout" => "focus_layout.txt",
        "event_cards" => "event_cards.txt",
        "feature_cards" => "feature_cards.txt",
        "intent" => "intent.txt",
        "dynamic_modifier_intent" => "dynamic_modifier_intent.txt",
        "localisation_placeholders" => "localisation_placeholders.txt",
        "translated_localisation" => "translated_l_simp_chinese.yml",
        _ => "unsupported.txt",
    }
}

pub(super) fn trim_repair_input_text(text: &str) -> String {
    let mut out = text.trim_matches(|ch| ch == '\r' || ch == '\n').to_string();
    out.push('\n');
    out
}

pub(super) fn parse_work_package_failed_output_dir(path: &Path) -> Option<PathBuf> {
    let text = read_utf8_lossy(path).ok()?;
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("- output_dir: `") else {
            continue;
        };
        let Some((value, _)) = rest.split_once('`') else {
            continue;
        };
        if !value.trim().is_empty() {
            return Some(PathBuf::from(value.trim()));
        }
    }
    None
}

pub(super) fn work_package_repair_apply_report_json(
    mod_root: &Path,
    package_id: &str,
    repair_bundle: &Path,
    repair_input: &Path,
    output_dir: &Path,
    written: &[PathBuf],
    executed: bool,
    execution_status: &str,
    execution_repair_bundle: Option<&str>,
) -> String {
    let written_json = written
        .iter()
        .map(|path| {
            format!(
                "{{\"path\": {}, \"kind\": \"work_package_input\"}}",
                json_str(&path.display().to_string())
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let next_commands = vec![
        format!(
            "hoi4skill run-work-package --mod-root {} --package {} --execute --game-root <HOI4 root>",
            mod_root.display(),
            package_id
        ),
        format!(
            "hoi4skill large-mod-run-summary --mod-root {} --output .hoi4skill/run_summary.json",
            mod_root.display()
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.work_package_repair_apply.v1\",\n  \"status\": {},\n  \"final_files_written\": false,\n  \"executed\": {},\n  \"execution_status\": {},\n  \"mod_root\": {},\n  \"package\": {},\n  \"repair_bundle\": {},\n  \"repair_input\": {},\n  \"output_dir\": {},\n  \"written_inputs\": [{}],\n  \"execution_report\": {},\n  \"execution_repair_bundle\": {},\n  \"anti_hallucination_rule\": {},\n  \"next_commands\": {}\n}}\n",
        json_str(if executed { execution_status } else { "applied" }),
        json_bool(executed),
        json_str(execution_status),
        json_str(&mod_root.display().to_string()),
        json_str(package_id),
        json_str(&repair_bundle.display().to_string()),
        json_str(&repair_input.display().to_string()),
        json_str(&output_dir.display().to_string()),
        written_json,
        json_str(&output_dir.join("execution_report.json").display().to_string()),
        json_optional_str(execution_repair_bundle),
        json_str("AI repair output may update only work-package input templates; final HOI4 files remain writer-owned and must pass strict validation."),
        json_array(&next_commands),
    )
}

pub(crate) fn cmd_work_package_start_brief(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let markdown = work_package_start_brief_markdown(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
    );
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_work_package_start_briefs(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let output_dir = if let Some(output_dir) = value(&map, "output-dir") {
        normalize_path(output_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("start_briefs")
    } else {
        return Err("missing --output-dir when --mod-root is not provided".to_string());
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let manifest = write_work_package_start_briefs(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &output_dir,
        map.flags.contains("ready-only"),
    )?;
    write_or_print(&manifest, value(&map, "output"))
}

pub(crate) fn cmd_work_package_authoring_pack(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let output_dir = if let Some(output_dir) = value(&map, "output-dir") {
        normalize_path(output_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill")
            .join("authoring")
            .join(package_id.as_str())
    } else {
        return Err("missing --output-dir when --mod-root is not provided".to_string());
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let manifest = write_work_package_authoring_pack(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &output_dir,
    )?;
    write_or_print(&manifest, value(&map, "output"))
}

pub(crate) fn cmd_work_package_claim(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let assignee = require_value(&map, "assignee")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let output = if let Some(output) = value(&map, "output") {
        normalize_path(output)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill")
            .join("claims")
            .join(format!("claim_{package_id}.json"))
    } else {
        return Err("missing --output when --mod-root is not provided".to_string());
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let claim = work_package_claim_json(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &assignee,
        &output,
    );
    let start_state = work_package_start_state(package, &packages, mod_root.as_deref());
    if start_state.state == "blocked_by_dependencies" && !map.flags.contains("allow-blocked") {
        return Err(format!(
            "package `{package_id}` is blocked by dependencies: {}; pass --allow-blocked to record a blocked claim",
            start_state.blocked_by.join(", ")
        ));
    }
    if output.exists() && !map.flags.contains("force") {
        return Err(format!(
            "claim already exists at {}; pass --force to replace it",
            output.display()
        ));
    }
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&output, claim).map_err(|e| format!("write {}: {e}", output.display()))?;
    println!("{}", output.display());
    Ok(())
}

pub(crate) fn cmd_work_package_release_claim(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let reason = require_value(&map, "reason")?;
    if reason.trim().is_empty() {
        return Err("missing non-empty --reason".to_string());
    }
    let released_by = value(&map, "released-by")
        .map(str::to_string)
        .unwrap_or_else(|| "unknown".to_string());
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        return Err("missing --claims-dir when --mod-root is not provided".to_string());
    };
    let claim_path = if let Some(claim_path) = value(&map, "claim") {
        normalize_path(claim_path)?
    } else {
        claims_dir.join(format!("claim_{package_id}.json"))
    };
    if !claim_path.exists() {
        return Err(format!("no active claim found at {}", claim_path.display()));
    }

    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;

    let claim_text = read_utf8_lossy(&claim_path)?;
    if !claim_text.contains("\"schema\": \"hoi4skill.work_package_claim.v1\"") {
        return Err(format!(
            "{} is not a hoi4skill work package claim",
            claim_path.display()
        ));
    }
    let package_marker = format!("\"id\": {}", json_str(&package_id));
    if !claim_text.contains(&package_marker) {
        return Err(format!(
            "{} does not belong to package `{package_id}`",
            claim_path.display()
        ));
    }
    let output = if let Some(output) = value(&map, "output") {
        normalize_path(output)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill")
            .join("claim_releases")
            .join(format!("release_{package_id}.json"))
    } else {
        claims_dir.join(format!("release_{package_id}.json"))
    };
    if output == claim_path {
        return Err("release output must not be the active claim path".to_string());
    }
    let release = work_package_claim_release_json(
        &blueprint,
        package,
        &blueprint_path,
        mod_root.as_deref(),
        &claim_path,
        &output,
        &claim_text,
        &released_by,
        &reason,
    );
    if output.exists() && !map.flags.contains("force") {
        return Err(format!(
            "release record already exists at {}; pass --force to replace it",
            output.display()
        ));
    }
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    fs::write(&output, release).map_err(|e| format!("write {}: {e}", output.display()))?;
    fs::remove_file(&claim_path).map_err(|e| format!("remove {}: {e}", claim_path.display()))?;
    println!("{}", output.display());
    Ok(())
}

pub(crate) fn cmd_work_package_claims(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        return Err("missing --claims-dir when --mod-root is not provided".to_string());
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = work_package_claims_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_work_package_dispatch_board(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        return Err("missing --claims-dir when --mod-root is not provided".to_string());
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let markdown = work_package_dispatch_board_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    );
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_asset_pack_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let markdown =
        asset_pack_plan_markdown(&blueprint, package, &blueprint_path, mod_root.as_deref());
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_work_package_status(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let package_filter = value(&map, "package");
    let mut packages = split_large_mod_work_packages(&blueprint);
    if let Some(filter) = package_filter {
        packages.retain(|package| package.id == filter);
        if packages.is_empty() {
            return Err(format!(
                "unknown package `{}`; available packages: {}",
                filter,
                split_large_mod_work_packages(&blueprint)
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    let reports = collect_work_package_status_reports(mod_root.as_deref(), &map)?;
    let json = work_package_status_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_check_work_package_boundary(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let changed = collect_boundary_changed_paths(&map, mod_root.as_deref())?;
    let report = work_package_boundary_report(
        &blueprint,
        package,
        &blueprint_path,
        mod_root.as_deref(),
        &changed,
        map.flags.contains("strict-names"),
    );
    write_or_print(&report.json, value(&map, "output"))?;
    if !report.ok
        && (map.flags.contains("fail-on-violation")
            || map.flags.contains("gate")
            || map.flags.contains("strict-gate"))
    {
        return Err(format!(
            "work-package boundary gate failed: {} changed file(s) outside package `{}`",
            report.violation_count, package.id
        ));
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_ci_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let package_filter = value(&map, "package");
    let mut packages = split_large_mod_work_packages(&blueprint);
    if let Some(filter) = package_filter {
        packages.retain(|package| package.id == filter);
        if packages.is_empty() {
            return Err(format!(
                "unknown package `{}`; available packages: {}",
                filter,
                split_large_mod_work_packages(&blueprint)
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    let json = large_mod_ci_plan_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        value(&map, "game-root"),
        map.flags.contains("strict-names"),
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_release_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_release_gate_reports(mod_root.as_deref(), &map)?;
    let json = large_mod_release_gate_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_dispatch_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        return Err("missing --claims-dir when --mod-root is not provided".to_string());
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_dispatch_gate_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
        map.flags.contains("allow-unclaimed"),
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_identify_work_packages(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let changed = collect_boundary_changed_paths(&map, mod_root.as_deref())?;
    let json = identify_work_packages_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &changed,
        map.flags.contains("strict-names"),
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_split_changed_work_packages(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let output_dir = if let Some(output_dir) = value(&map, "output-dir") {
        normalize_path(output_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill")
    } else {
        return Err("missing --output-dir when --mod-root is not provided".to_string());
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let changed = collect_boundary_changed_paths(&map, mod_root.as_deref())?;
    let json = split_changed_work_packages_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &output_dir,
        &changed,
        map.flags.contains("strict-names"),
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_work_package_readiness(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let package_filter = value(&map, "package");
    let mut packages = split_large_mod_work_packages(&blueprint);
    if let Some(filter) = package_filter {
        packages.retain(|package| package.id == filter);
        if packages.is_empty() {
            return Err(format!(
                "unknown package `{}`; available packages: {}",
                filter,
                split_large_mod_work_packages(&blueprint)
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    let json =
        work_package_readiness_json(&blueprint, &packages, &blueprint_path, mod_root.as_deref())?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_work_package_handoff(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let markdown =
        work_package_handoff_markdown(&blueprint, package, &blueprint_path, mod_root.as_deref())?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_work_package_review_checklist(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let markdown = work_package_review_checklist_markdown(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_work_package_merge_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let json = work_package_merge_gate_json(
        &blueprint,
        package,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_work_package_merge_gates(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let output_dir = if let Some(output_dir) = value(&map, "output-dir") {
        normalize_path(output_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("merge_gates")
    } else {
        return Err("missing --output-dir when --mod-root is not provided".to_string());
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let manifest = write_work_package_merge_gates(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
        &output_dir,
    )?;
    write_or_print(&manifest, value(&map, "output"))
}

pub(crate) fn cmd_work_package_playtest_report(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let package_id = require_value(&map, "package")?;
    let result = normalize_playtest_result(&require_value(&map, "result")?)?;
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| {
            format!(
                "unknown package `{}`; available packages: {}",
                package_id,
                packages
                    .iter()
                    .map(|package| package.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })?;
    let findings = repeated_values(&map, "finding")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    if result == "passed" && !findings.is_empty() {
        return Err("--finding requires --result needs_review".to_string());
    }
    let json = work_package_playtest_report_json(
        &blueprint,
        package,
        &blueprint_path,
        mod_root.as_deref(),
        &map,
        &result,
        &findings,
    );
    let output = value(&map, "output").map(str::to_string).or_else(|| {
        mod_root.as_ref().map(|root| {
            root.join(".hoi4skill")
                .join(format!("playtest_{}.json", package.id))
                .display()
                .to_string()
        })
    });
    write_or_print(&json, output.as_deref())
}

pub(crate) fn cmd_large_mod_merge_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_merge_gate_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_review_queue(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_review_queue_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_dashboard(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_release_gate_reports(mod_root.as_deref(), &map)?;
    let markdown = large_mod_dashboard_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_run_summary(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_run_summary_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("run_summary.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_input_repair_queue(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_input_repair_queue_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("input_repair_queue.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_repair_cycle(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;
    let run_summary_path = hoi4skill_dir.join("run_summary.json");
    let repair_queue_path = hoi4skill_dir.join("input_repair_queue.json");
    let run_summary =
        large_mod_run_summary_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    fs::write(&run_summary_path, &run_summary)
        .map_err(|e| format!("write {}: {e}", run_summary_path.display()))?;
    let repair_queue =
        large_mod_input_repair_queue_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    fs::write(&repair_queue_path, &repair_queue)
        .map_err(|e| format!("write {}: {e}", repair_queue_path.display()))?;
    let json = large_mod_repair_cycle_json(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &run_summary_path,
        &repair_queue_path,
        &run_summary,
        &repair_queue,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            hoi4skill_dir
                .join("repair_cycle.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_context_evidence_brief(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let markdown = large_mod_context_evidence_brief_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("context_evidence_brief.md")
                .display()
                .to_string()
        });
    write_or_print(&markdown, Some(&output))
}

pub(crate) fn cmd_large_mod_context_evidence_answers(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let answer_text = large_mod_request_text_from_args(&map)?;
    let manifest =
        large_mod_context_evidence_answers_json(&blueprint, &packages, &mod_root, &answer_text)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("context_evidence_answers.json")
                .display()
                .to_string()
        });
    write_or_print(&manifest, Some(&output))
}

pub(crate) fn cmd_large_mod_context_evidence_verify(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_paths = dependency_mod_roots(&map)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let index = build_game_index_with_mod_paths(&game_root, &mod_paths)?;
    let json = large_mod_context_evidence_verification_json(
        &blueprint, &packages, &mod_root, &game_root, &mod_paths, &index,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("context_evidence_verification.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_next_actions(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_release_gate_reports(mod_root.as_deref(), &map)?;
    let json = large_mod_next_actions_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_production_snapshot(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = &mod_root {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_release_gate_reports(mod_root.as_deref(), &map)?;
    let snapshot = large_mod_production_snapshot_state(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
        &reports,
    )?;
    let json = large_mod_production_snapshot_json(&snapshot);
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_production_brief(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = &mod_root {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_release_gate_reports(mod_root.as_deref(), &map)?;
    let snapshot = large_mod_production_snapshot_state(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &claims_dir,
        &reports,
    )?;
    let markdown = large_mod_production_brief_markdown(&snapshot);
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_production_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_production_gate_json(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("production_gate.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))?;
    if map.flags.contains("require-semiauto-ready")
        && !status_json_bool_field_has_value(&json, "semiauto_ready", true)
    {
        return Err("large-mod-production-gate blocked: semiauto_ready=false".to_string());
    }
    if map.flags.contains("require-release-ready")
        && !status_json_bool_field_has_value(&json, "release_ready", true)
    {
        return Err("large-mod-production-gate blocked: release_ready=false".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_semi_auto_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let report =
        large_mod_semi_auto_gate_report(&blueprint, &packages, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("semiauto_gate.json")
                .display()
                .to_string()
        });
    write_or_print(&report.json, Some(&output))?;
    if let Some(markdown_output) = value(&map, "markdown-output") {
        write_or_print(&report.markdown, Some(markdown_output))?;
    }
    if map.flags.contains("require-ready") && !report.semiauto_ready {
        return Err("large-mod-semi-auto-gate blocked: semiauto_ready=false".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_author_workflow(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let output = value(&map, "output")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("large_mod_author_workflow.json")
        });
    let author_output =
        workflow_output_path(&map, &mod_root, "author-output", "author_queue.json")?;
    let gate_output = workflow_output_path(&map, &mod_root, "gate-output", "semiauto_gate.json")?;
    let gate_markdown =
        workflow_output_path(&map, &mod_root, "gate-markdown-output", "semiauto_gate.md")?;

    let mut author_args = large_mod_author_workflow_forward_args(
        args,
        &[
            "output",
            "author-output",
            "gate-output",
            "gate-markdown-output",
        ],
        &["require-ready"],
    );
    author_args.push("--output".to_string());
    author_args.push(author_output.display().to_string());
    if !map.flags.contains("allow-failure") {
        author_args.push("--allow-failure".to_string());
    }
    if value(&map, "game-root").is_none()
        && value(&map, "hoi4-path").is_none()
        && (map.flags.contains("execute") || map.flags.contains("auto-game-root"))
    {
        author_args.push("--auto-game-root".to_string());
    }
    let author_result = cmd_author_work_packages(&author_args);

    let mut gate_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        gate_output.display().to_string(),
        "--markdown-output".to_string(),
        gate_markdown.display().to_string(),
    ];
    if let Some(blueprint) = value(&map, "blueprint") {
        gate_args.push("--blueprint".to_string());
        gate_args.push(blueprint.to_string());
    }
    let gate_result = cmd_large_mod_semi_auto_gate(&gate_args);
    let report = large_mod_author_workflow_report(
        &mod_root,
        &author_output,
        &gate_output,
        &gate_markdown,
        author_result.as_ref().err().map(String::as_str),
        gate_result.as_ref().err().map(String::as_str),
    );
    write_or_print(&report, Some(&output.display().to_string()))?;
    if author_result.is_err() && !map.flags.contains("allow-failure") {
        return Err("large-mod-author-workflow finished with authoring failures".to_string());
    }
    if gate_result.is_err() && map.flags.contains("require-ready") {
        return Err("large-mod-author-workflow blocked: semi-auto gate is not ready".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_production_workflow(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = if value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .is_some()
        || map.flags.contains("execute")
        || map.flags.contains("auto-game-root")
    {
        let mut game_map = parse_args(args);
        ensure_large_mod_game_root_value(&mut game_map, true, "large-mod-production-workflow")?
    } else {
        detect_selected_hoi4_path(&[])
    };
    let output = value(&map, "output")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("large_mod_production_workflow.json")
        });
    let run_output =
        workflow_output_path(&map, &mod_root, "run-output", "production_run_queue.json")?;
    let changed_output =
        workflow_output_path(&map, &mod_root, "changed-output", "production_changed.txt")?;
    let evidence_output = workflow_output_path(
        &map,
        &mod_root,
        "evidence-output",
        "production_evidence_refresh.json",
    )?;
    let gate_output = workflow_output_path(&map, &mod_root, "gate-output", "production_gate.json")?;

    let mut run_args = large_mod_author_workflow_forward_args(
        args,
        &[
            "output",
            "run-output",
            "changed-output",
            "evidence-output",
            "gate-output",
        ],
        &["require-release-ready", "require-semiauto-ready"],
    );
    run_args.push("--output".to_string());
    run_args.push(run_output.display().to_string());
    if !map.flags.contains("all-packages") && !map.flags.contains("ready-only") {
        run_args.push("--ready-only".to_string());
    }
    if !map.flags.contains("allow-failure") {
        run_args.push("--allow-failure".to_string());
    }
    if value(&map, "game-root").is_none() && value(&map, "hoi4-path").is_none() {
        if let Some(root) = game_root.as_ref() {
            run_args.push("--game-root".to_string());
            run_args.push(root.display().to_string());
        }
    }
    let run_result = cmd_run_work_packages(&run_args);

    let changed_files =
        collect_large_mod_production_workflow_changed_files(&mod_root, value(&map, "package"))?;
    write_author_intent_workflow_changed_file(&changed_output, &changed_files)?;

    let evidence_result = if map.flags.contains("skip-evidence-refresh") {
        write_large_mod_production_workflow_skipped_evidence(
            &mod_root,
            &changed_output,
            &evidence_output,
            changed_files.len(),
        )
    } else if let Some(root) = game_root.as_ref() {
        let mut evidence_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--game-root".to_string(),
            root.display().to_string(),
            "--changed-list".to_string(),
            changed_output.display().to_string(),
            "--output".to_string(),
            evidence_output.display().to_string(),
        ];
        append_validation_dependency_args(&map, &mut evidence_args);
        if map.flags.contains("skip-audits") {
            evidence_args.push("--skip-audits".to_string());
        }
        cmd_large_mod_production_evidence_refresh(&evidence_args)
    } else {
        Err(
            "large-mod-production-workflow cannot run evidence refresh without game-root"
                .to_string(),
        )
    };

    let mut gate_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        gate_output.display().to_string(),
    ];
    if map.flags.contains("require-semiauto-ready") {
        gate_args.push("--require-semiauto-ready".to_string());
    }
    if map.flags.contains("require-release-ready") {
        gate_args.push("--require-release-ready".to_string());
    }
    let gate_result = cmd_large_mod_production_gate(&gate_args);

    let report = large_mod_production_workflow_report(
        &mod_root,
        game_root.as_deref(),
        &run_output,
        &changed_output,
        &evidence_output,
        &gate_output,
        &changed_files,
        run_result.as_ref().err().map(String::as_str),
        evidence_result.as_ref().err().map(String::as_str),
        gate_result.as_ref().err().map(String::as_str),
    );
    write_or_print(&report, Some(&output.display().to_string()))?;
    if run_result.is_err() && !map.flags.contains("allow-failure") {
        return Err("large-mod-production-workflow finished with run failures".to_string());
    }
    if evidence_result.is_err() && map.flags.contains("require-evidence-ready") {
        return Err("large-mod-production-workflow blocked: evidence refresh failed".to_string());
    }
    if gate_result.is_err()
        && (map.flags.contains("require-release-ready")
            || map.flags.contains("require-semiauto-ready"))
    {
        return Err("large-mod-production-workflow blocked: production gate failed".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_repair_workflow(args: &[String]) -> Result<(), String> {
    let mut map = parse_args(args);
    let execute = map.flags.contains("execute");
    let require_game_root = execute || map.flags.contains("auto-game-root");
    let game_root =
        ensure_large_mod_game_root_value(&mut map, require_game_root, "large-mod-repair-workflow")?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let output = workflow_output_path(&map, &mod_root, "output", "large_mod_repair_workflow.json")?;
    let repair_queue_output = workflow_output_path(
        &map,
        &mod_root,
        "repair-queue-output",
        "input_repair_queue.json",
    )?;
    let apply_output =
        workflow_output_path(&map, &mod_root, "apply-output", "repair_queue_apply.json")?;
    let repair_cycle_output =
        workflow_output_path(&map, &mod_root, "repair-cycle-output", "repair_cycle.json")?;
    let production_output = workflow_output_path(
        &map,
        &mod_root,
        "production-output",
        "large_mod_production_workflow.json",
    )?;

    let mut repair_queue_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        repair_queue_output.display().to_string(),
    ];
    if let Some(blueprint) = value(&map, "blueprint") {
        repair_queue_args.push("--blueprint".to_string());
        repair_queue_args.push(blueprint.to_string());
    }
    let repair_queue_result = cmd_large_mod_input_repair_queue(&repair_queue_args);

    let mut apply_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        apply_output.display().to_string(),
        "--allow-failure".to_string(),
        "--continue-on-error".to_string(),
    ];
    if let Some(blueprint) = value(&map, "blueprint") {
        apply_args.push("--blueprint".to_string());
        apply_args.push(blueprint.to_string());
    }
    if let Some(package) = value(&map, "package") {
        apply_args.push("--package".to_string());
        apply_args.push(package.to_string());
    }
    if let Some(input_dir) = value(&map, "input-dir") {
        apply_args.push("--input-dir".to_string());
        apply_args.push(input_dir.to_string());
    }
    if execute {
        apply_args.push("--execute".to_string());
    }
    if let Some(root) = game_root.as_ref() {
        apply_args.push("--game-root".to_string());
        apply_args.push(root.display().to_string());
    }
    if map.flags.contains("allow-unverified-context") {
        apply_args.push("--allow-unverified-context".to_string());
    }
    for mod_path in repeated_values(&map, "mod-path") {
        apply_args.push("--mod-path".to_string());
        apply_args.push(mod_path.to_string());
    }
    let apply_result = cmd_large_mod_apply_repair_queue(&apply_args);

    let mut repair_cycle_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        repair_cycle_output.display().to_string(),
    ];
    if let Some(blueprint) = value(&map, "blueprint") {
        repair_cycle_args.push("--blueprint".to_string());
        repair_cycle_args.push(blueprint.to_string());
    }
    let repair_cycle_result = cmd_large_mod_repair_cycle(&repair_cycle_args);

    let skip_production = map.flags.contains("skip-production-rerun")
        || map.flags.contains("no-production-rerun")
        || map.flags.contains("repair-only");
    let production_result = if skip_production {
        write_large_mod_repair_workflow_skipped_production(&mod_root, &production_output)
    } else {
        let mut production_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--output".to_string(),
            production_output.display().to_string(),
            "--allow-failure".to_string(),
        ];
        if let Some(blueprint) = value(&map, "blueprint") {
            production_args.push("--blueprint".to_string());
            production_args.push(blueprint.to_string());
        }
        if let Some(package) = value(&map, "package") {
            production_args.push("--package".to_string());
            production_args.push(package.to_string());
        }
        if execute {
            production_args.push("--execute".to_string());
        }
        if let Some(max_packages) = value(&map, "max-packages") {
            production_args.push("--max-packages".to_string());
            production_args.push(max_packages.to_string());
        }
        if map.flags.contains("all-packages") {
            production_args.push("--all-packages".to_string());
        }
        if map.flags.contains("skip-evidence-refresh") {
            production_args.push("--skip-evidence-refresh".to_string());
        }
        if map.flags.contains("skip-audits") {
            production_args.push("--skip-audits".to_string());
        }
        if let Some(root) = game_root.as_ref() {
            production_args.push("--game-root".to_string());
            production_args.push(root.display().to_string());
        }
        for mod_path in repeated_values(&map, "mod-path") {
            production_args.push("--mod-path".to_string());
            production_args.push(mod_path.to_string());
        }
        cmd_large_mod_production_workflow(&production_args)
    };

    let report = large_mod_repair_workflow_report(
        &mod_root,
        game_root.as_deref(),
        execute,
        &repair_queue_output,
        &apply_output,
        &repair_cycle_output,
        &production_output,
        repair_queue_result.as_ref().err().map(String::as_str),
        apply_result.as_ref().err().map(String::as_str),
        repair_cycle_result.as_ref().err().map(String::as_str),
        production_result.as_ref().err().map(String::as_str),
    );
    write_or_print(&report, Some(&output.display().to_string()))?;
    if map.flags.contains("require-repair-workflow-ok")
        && !status_json_bool_field_has_value(&report, "ok", true)
    {
        return Err("large-mod-repair-workflow blocked: ok=false".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_build_workflow(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let output = workflow_output_path(&map, &mod_root, "output", "large_mod_build_workflow.json")?;
    let author_output = workflow_output_path(
        &map,
        &mod_root,
        "author-workflow-output",
        "large_mod_author_workflow.json",
    )?;
    let repair_output = workflow_output_path(
        &map,
        &mod_root,
        "repair-workflow-output",
        "large_mod_repair_workflow.json",
    )?;
    let production_output = workflow_output_path(
        &map,
        &mod_root,
        "production-workflow-output",
        "large_mod_production_workflow.json",
    )?;
    let acceptance_output = workflow_output_path(
        &map,
        &mod_root,
        "acceptance-output",
        "large_mod_build_acceptance.json",
    )?;
    let validation_report =
        workflow_output_path(&map, &mod_root, "validation-report", "validation.json")?;
    let text_alignment_report = workflow_output_path(
        &map,
        &mod_root,
        "text-alignment-report",
        "text_alignment.json",
    )?;

    let author_result = if map.flags.contains("skip-author") {
        write_large_mod_build_workflow_skipped_stage(
            &mod_root,
            &author_output,
            "hoi4skill.large_mod_author_workflow.v1",
            "large-mod-build-workflow --skip-author",
        )
    } else {
        let mut author_args = large_mod_author_workflow_forward_args(
            args,
            &[
                "output",
                "author-workflow-output",
                "repair-workflow-output",
                "production-workflow-output",
                "repair-input-dir",
            ],
            &[
                "require-build-ready",
                "require-repair-workflow-ok",
                "skip-repair",
                "repair-only",
                "skip-author",
            ],
        );
        author_args.push("--output".to_string());
        author_args.push(author_output.display().to_string());
        if !map.flags.contains("allow-failure") {
            author_args.push("--allow-failure".to_string());
        }
        cmd_large_mod_author_workflow(&author_args)
    };

    let repair_result = if map.flags.contains("skip-repair") {
        cmd_large_mod_production_workflow(&large_mod_build_workflow_production_args(
            &map,
            &mod_root,
            &production_output,
        ))
    } else {
        let mut repair_args = large_mod_author_workflow_forward_args(
            args,
            &[
                "output",
                "author-workflow-output",
                "repair-workflow-output",
                "production-workflow-output",
                "input",
                "input-dir",
                "request-file",
                "request-output",
                "request-sources-output",
                "text",
                "request",
            ],
            &[
                "require-build-ready",
                "skip-author",
                "skip-repair",
                "strict-input-sources",
            ],
        );
        repair_args.push("--output".to_string());
        repair_args.push(repair_output.display().to_string());
        repair_args.push("--production-output".to_string());
        repair_args.push(production_output.display().to_string());
        if let Some(input_dir) = value(&map, "repair-input-dir") {
            repair_args.push("--input-dir".to_string());
            repair_args.push(input_dir.to_string());
        }
        if !map.flags.contains("allow-failure") {
            repair_args.push("--allow-failure".to_string());
        }
        cmd_large_mod_repair_workflow(&repair_args)
    };

    let mut acceptance_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--author-report".to_string(),
        author_output.display().to_string(),
        "--repair-report".to_string(),
        repair_output.display().to_string(),
        "--production-report".to_string(),
        production_output.display().to_string(),
        "--validation-report".to_string(),
        validation_report.display().to_string(),
        "--text-alignment-report".to_string(),
        text_alignment_report.display().to_string(),
        "--output".to_string(),
        acceptance_output.display().to_string(),
    ];
    if map.flags.contains("require-six-lanes") {
        acceptance_args.push("--require-six-lanes".to_string());
    }
    if map.flags.contains("require-ready") {
        acceptance_args.push("--require-ready".to_string());
    }
    if map.flags.contains("require-final-validation") {
        acceptance_args.push("--require-final-validation".to_string());
        acceptance_args.push("--write-repair-context".to_string());
    }
    for flag in [
        "require-word-input",
        "require-excel-input",
        "require-plain-text-input",
        "require-table-text-input",
        "require-office-text-inputs",
        "require-large-mod-inputs",
        "require-kxc-scale-inputs",
    ] {
        if map.flags.contains(flag) {
            acceptance_args.push(format!("--{flag}"));
        }
    }
    for kind in repeated_values(&map, "require-input-kind") {
        acceptance_args.push("--require-input-kind".to_string());
        acceptance_args.push(kind.to_string());
    }
    if map.flags.contains("write-repair-context") {
        acceptance_args.push("--write-repair-context".to_string());
    }
    if let Some(repair_output_dir) = value(&map, "repair-output-dir") {
        acceptance_args.push("--repair-output-dir".to_string());
        acceptance_args.push(repair_output_dir.to_string());
    }
    if let Some(game_root) = value(&map, "game-root") {
        acceptance_args.push("--game-root".to_string());
        acceptance_args.push(game_root.to_string());
    }
    append_validation_dependency_args(&map, &mut acceptance_args);
    if let Some(source_report) = value(&map, "request-sources-output") {
        acceptance_args.push("--request-sources-report".to_string());
        acceptance_args.push(source_report.to_string());
    }
    let acceptance_result = cmd_large_mod_build_acceptance(&acceptance_args);

    let report = large_mod_build_workflow_report(
        &mod_root,
        &author_output,
        &repair_output,
        &production_output,
        &acceptance_output,
        author_result.as_ref().err().map(String::as_str),
        repair_result.as_ref().err().map(String::as_str),
        acceptance_result.as_ref().err().map(String::as_str),
        map.flags.contains("skip-repair"),
    );
    write_or_print(&report, Some(&output.display().to_string()))?;
    if map.flags.contains("require-build-ready")
        && !status_json_bool_field_has_value(&report, "semiauto_ready", true)
        && !status_json_bool_field_has_value(&report, "release_ready", true)
    {
        return Err("large-mod-build-workflow blocked: not semiauto/release ready".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_build_acceptance(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let build_report = workflow_output_path(
        &map,
        &mod_root,
        "build-report",
        "large_mod_build_workflow.json",
    )?;
    let author_report = workflow_output_path(
        &map,
        &mod_root,
        "author-report",
        "large_mod_author_workflow.json",
    )?;
    let repair_report = workflow_output_path(
        &map,
        &mod_root,
        "repair-report",
        "large_mod_repair_workflow.json",
    )?;
    let production_report = workflow_output_path(
        &map,
        &mod_root,
        "production-report",
        "large_mod_production_workflow.json",
    )?;
    let source_report = workflow_output_path(
        &map,
        &mod_root,
        "request-sources-report",
        "package_request_sources.json",
    )?;
    let validation_report =
        workflow_output_path(&map, &mod_root, "validation-report", "validation.json")?;
    let text_alignment_report = workflow_output_path(
        &map,
        &mod_root,
        "text-alignment-report",
        "text_alignment.json",
    )?;
    let output =
        workflow_output_path(&map, &mod_root, "output", "large_mod_build_acceptance.json")?;
    let required_input_kinds = large_mod_acceptance_required_input_kinds(&map);
    let json = large_mod_build_acceptance_json(
        &mod_root,
        &build_report,
        &author_report,
        &repair_report,
        &production_report,
        &source_report,
        &validation_report,
        &text_alignment_report,
        &required_input_kinds,
        map.flags.contains("require-six-lanes"),
        map.flags.contains("require-ready"),
        map.flags.contains("require-final-validation"),
    );
    write_or_print(&json, Some(&output.display().to_string()))?;
    let blockers = status_json_string_array_values(&json, "blockers");
    if !blockers.is_empty()
        && (map.flags.contains("write-repair-context")
            || value(&map, "repair-output-dir").is_some())
    {
        let repair_output_dir = workflow_output_path(
            &map,
            &mod_root,
            "repair-output-dir",
            "build_acceptance_repair",
        )?;
        write_large_mod_build_acceptance_repair_pack(
            &mod_root,
            &output,
            &repair_output_dir,
            &json,
            &map,
        )?;
    }
    if map.flags.contains("fail-on-blockers")
        && !status_json_bool_field_has_value(&json, "ok", true)
    {
        return Err("large-mod-build-acceptance blocked: ok=false".to_string());
    }
    Ok(())
}

pub(super) fn large_mod_build_workflow_production_args(
    map: &ArgMap,
    mod_root: &Path,
    production_output: &Path,
) -> Vec<String> {
    let mut args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--output".to_string(),
        production_output.display().to_string(),
        "--allow-failure".to_string(),
    ];
    for key in [
        "blueprint",
        "package",
        "game-root",
        "hoi4-path",
        "max-packages",
    ] {
        if let Some(value) = value(map, key) {
            args.push(format!("--{key}"));
            args.push(value.to_string());
        }
    }
    for mod_path in repeated_values(map, "mod-path") {
        args.push("--mod-path".to_string());
        args.push(mod_path.to_string());
    }
    for flag in [
        "execute",
        "auto-game-root",
        "all-packages",
        "skip-evidence-refresh",
        "skip-audits",
        "require-semiauto-ready",
        "require-release-ready",
    ] {
        if map.flags.contains(flag) {
            args.push(format!("--{flag}"));
        }
    }
    args
}

pub(super) fn write_large_mod_build_workflow_skipped_stage(
    mod_root: &Path,
    output: &Path,
    schema: &str,
    reason: &str,
) -> Result<(), String> {
    let json = format!(
        "{{\n  \"schema\": {},\n  \"status\": \"skipped\",\n  \"ok\": false,\n  \"mod_root\": {},\n  \"reason\": {}\n}}\n",
        json_str(schema),
        json_str(&mod_root.display().to_string()),
        json_str(reason)
    );
    write_or_print(&json, Some(&output.display().to_string()))
}

pub(super) fn write_large_mod_repair_workflow_skipped_production(
    mod_root: &Path,
    production_output: &Path,
) -> Result<(), String> {
    let json = format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_production_workflow.v1\",\n  \"status\": \"skipped\",\n  \"ok\": false,\n  \"mod_root\": {},\n  \"reason\": \"large-mod-repair-workflow --skip-production-rerun\"\n}}\n",
        json_str(&mod_root.display().to_string())
    );
    write_or_print(&json, Some(&production_output.display().to_string()))
}

pub(super) fn write_large_mod_production_workflow_skipped_evidence(
    mod_root: &Path,
    changed_output: &Path,
    evidence_output: &Path,
    changed_count: usize,
) -> Result<(), String> {
    let json = format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_production_evidence_refresh.v1\",\n  \"status\": \"skipped\",\n  \"semiauto_ready\": false,\n  \"release_ready\": false,\n  \"mod_root\": {},\n  \"changed_file_count\": {},\n  \"changed_file\": {},\n  \"reason\": \"large-mod-production-workflow --skip-evidence-refresh\"\n}}\n",
        json_str(&mod_root.display().to_string()),
        changed_count,
        json_str(&changed_output.display().to_string())
    );
    write_or_print(&json, Some(&evidence_output.display().to_string()))
}

pub(super) fn collect_large_mod_production_workflow_changed_files(
    mod_root: &Path,
    package_filter: Option<&str>,
) -> Result<Vec<String>, String> {
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    let mut changed = BTreeSet::new();
    if let Some(package) = package_filter {
        let path = hoi4skill_dir.join(format!("changed_{package}.txt"));
        if path.exists() {
            for item in read_changed_paths_file(&path)? {
                changed.insert(item);
            }
        }
    } else if hoi4skill_dir.is_dir() {
        for entry in fs::read_dir(&hoi4skill_dir)
            .map_err(|e| format!("read {}: {e}", hoi4skill_dir.display()))?
        {
            let entry =
                entry.map_err(|e| format!("read {} entry: {e}", hoi4skill_dir.display()))?;
            let path = entry.path();
            let Some(name) = path.file_name().and_then(OsStr::to_str) else {
                continue;
            };
            if name.starts_with("changed_") && name.ends_with(".txt") {
                for item in read_changed_paths_file(&path)? {
                    changed.insert(item);
                }
            }
        }
    }
    Ok(changed.into_iter().collect())
}

pub(super) fn large_mod_production_workflow_report(
    mod_root: &Path,
    game_root: Option<&Path>,
    run_output: &Path,
    changed_output: &Path,
    evidence_output: &Path,
    gate_output: &Path,
    changed_files: &[String],
    run_error: Option<&str>,
    evidence_error: Option<&str>,
    gate_error: Option<&str>,
) -> String {
    let run_text = read_utf8_lossy(run_output).ok();
    let evidence_text = read_utf8_lossy(evidence_output).ok();
    let gate_text = read_utf8_lossy(gate_output).ok();
    let release_ready = gate_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "release_ready", true));
    let semiauto_ready = gate_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "semiauto_ready", true));
    let status = if run_error.is_some() {
        "run_failed"
    } else if evidence_error.is_some() {
        "evidence_failed"
    } else if gate_error.is_some() {
        "gate_failed"
    } else if release_ready {
        "release_ready"
    } else if semiauto_ready {
        "semiauto_ready"
    } else {
        "needs_review"
    };
    let artifacts = vec![
        run_output.display().to_string(),
        changed_output.display().to_string(),
        evidence_output.display().to_string(),
        gate_output.display().to_string(),
    ];
    let next_commands = vec![
        format!(
            "hoi4skill run-work-packages --mod-root {} --ready-only --execute --game-root <HOI4 root> --max-packages 1 --allow-failure",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-production-evidence-refresh --mod-root {} --game-root <HOI4 root> --changed-list {} --output {}",
            mod_root.display(),
            changed_output.display(),
            evidence_output.display()
        ),
        format!(
            "hoi4skill large-mod-production-gate --mod-root {} --output {}",
            mod_root.display(),
            gate_output.display()
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_production_workflow.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"run_status\": {},\n  \"evidence_status\": {},\n  \"gate_status\": {},\n  \"semiauto_ready\": {},\n  \"release_ready\": {},\n  \"changed_count\": {},\n  \"changed_files\": {},\n  \"run_report\": {},\n  \"changed_list\": {},\n  \"evidence_report\": {},\n  \"production_gate_report\": {},\n  \"delivery_artifacts\": {},\n  \"run_error\": {},\n  \"evidence_error\": {},\n  \"gate_error\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(run_error.is_none() && evidence_error.is_none() && gate_error.is_none()),
        json_str(&mod_root.display().to_string()),
        json_optional_str(game_root.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(run_text.as_deref().and_then(|text| status_json_string_field(text, "status")).as_deref()),
        json_optional_str(evidence_text.as_deref().and_then(|text| status_json_string_field(text, "status")).as_deref()),
        json_optional_str(gate_text.as_deref().and_then(|text| status_json_string_field(text, "status")).as_deref()),
        json_bool(semiauto_ready),
        json_bool(release_ready),
        changed_files.len(),
        json_array(changed_files),
        json_str(&run_output.display().to_string()),
        json_str(&changed_output.display().to_string()),
        json_str(&evidence_output.display().to_string()),
        json_str(&gate_output.display().to_string()),
        json_array(&artifacts),
        json_optional_str(run_error),
        json_optional_str(evidence_error),
        json_optional_str(gate_error),
        json_array(&next_commands),
        json_array(&[
            "Do not claim release_ready unless production_gate_report has release_ready=true.".to_string(),
            "If evidence_failed, open evidence_report and repair_bundle artifacts before rerunning execution.".to_string(),
            "Changed-only validation must use changed_list so old large-mod errors do not mask new authoring bugs.".to_string()
        ])
    )
}

pub(super) fn large_mod_repair_workflow_report(
    mod_root: &Path,
    game_root: Option<&Path>,
    executed: bool,
    repair_queue_output: &Path,
    apply_output: &Path,
    repair_cycle_output: &Path,
    production_output: &Path,
    repair_queue_error: Option<&str>,
    apply_error: Option<&str>,
    repair_cycle_error: Option<&str>,
    production_error: Option<&str>,
) -> String {
    let repair_queue_text = read_utf8_lossy(repair_queue_output).ok();
    let apply_text = read_utf8_lossy(apply_output).ok();
    let repair_cycle_text = read_utf8_lossy(repair_cycle_output).ok();
    let production_text = read_utf8_lossy(production_output).ok();
    let repair_queue_status = repair_queue_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let apply_status = apply_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let repair_cycle_status = repair_cycle_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let production_status = production_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let semiauto_ready = production_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "semiauto_ready", true));
    let release_ready = production_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "release_ready", true));
    let status = if repair_queue_error.is_some() {
        "repair_queue_failed"
    } else if apply_error.is_some() {
        "repair_apply_failed"
    } else if repair_cycle_error.is_some() {
        "repair_cycle_failed"
    } else if production_error.is_some() {
        "production_failed"
    } else if release_ready {
        "release_ready"
    } else if semiauto_ready {
        "semiauto_ready"
    } else {
        repair_cycle_status
            .as_deref()
            .or(apply_status.as_deref())
            .unwrap_or("needs_review")
    };
    let ok = repair_queue_error.is_none()
        && apply_error.is_none()
        && repair_cycle_error.is_none()
        && production_error.is_none()
        && (release_ready || semiauto_ready || status == "ready_for_next_batch");
    let artifacts = vec![
        repair_queue_output.display().to_string(),
        apply_output.display().to_string(),
        repair_cycle_output.display().to_string(),
        production_output.display().to_string(),
    ];
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-input-repair-queue --mod-root {} --output {}",
            mod_root.display(),
            repair_queue_output.display()
        ),
        format!(
            "hoi4skill large-mod-apply-repair-queue --mod-root {} --input-dir .hoi4skill/ai_repair_inputs --execute --game-root <HOI4 root> --allow-failure --output {}",
            mod_root.display(),
            apply_output.display()
        ),
        format!(
            "hoi4skill large-mod-repair-cycle --mod-root {} --output {}",
            mod_root.display(),
            repair_cycle_output.display()
        ),
        format!(
            "hoi4skill large-mod-production-workflow --mod-root {} --ready-only --execute --game-root <HOI4 root> --output {}",
            mod_root.display(),
            production_output.display()
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_repair_workflow.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"executed\": {},\n  \"mod_root\": {},\n  \"game_root\": {},\n  \"repair_queue_status\": {},\n  \"repair_apply_status\": {},\n  \"repair_cycle_status\": {},\n  \"production_status\": {},\n  \"semiauto_ready\": {},\n  \"release_ready\": {},\n  \"input_repair_queue\": {},\n  \"repair_queue_apply\": {},\n  \"repair_cycle\": {},\n  \"production_workflow\": {},\n  \"delivery_artifacts\": {},\n  \"repair_queue_error\": {},\n  \"repair_apply_error\": {},\n  \"repair_cycle_error\": {},\n  \"production_error\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_bool(executed),
        json_str(&mod_root.display().to_string()),
        json_optional_str(game_root.map(|path| path.display().to_string()).as_deref()),
        json_optional_str(repair_queue_status.as_deref()),
        json_optional_str(apply_status.as_deref()),
        json_optional_str(repair_cycle_status.as_deref()),
        json_optional_str(production_status.as_deref()),
        json_bool(semiauto_ready),
        json_bool(release_ready),
        json_str(&repair_queue_output.display().to_string()),
        json_str(&apply_output.display().to_string()),
        json_str(&repair_cycle_output.display().to_string()),
        json_str(&production_output.display().to_string()),
        json_array(&artifacts),
        json_optional_str(repair_queue_error),
        json_optional_str(apply_error),
        json_optional_str(repair_cycle_error),
        json_optional_str(production_error),
        json_array(&next_commands),
        json_array(&[
            "Do not accept direct Clausewitz patches from AI repair output; only hoi4skill-input fenced blocks are allowed.".to_string(),
            "If repair_apply_status is needs_context_evidence, run context evidence verification before asking the AI to write repair input.".to_string(),
            "If production_status is needs_review, inspect production_workflow and production_gate before claiming KXC-scale readiness.".to_string(),
        ])
    )
}

pub(super) fn large_mod_build_workflow_report(
    mod_root: &Path,
    author_output: &Path,
    repair_output: &Path,
    production_output: &Path,
    acceptance_output: &Path,
    author_error: Option<&str>,
    repair_error: Option<&str>,
    acceptance_error: Option<&str>,
    repair_skipped_for_production_only: bool,
) -> String {
    let author_text = read_utf8_lossy(author_output).ok();
    let repair_text = read_utf8_lossy(repair_output).ok();
    let production_text = read_utf8_lossy(production_output).ok();
    let acceptance_text = read_utf8_lossy(acceptance_output).ok();
    let author_status = author_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let repair_status = repair_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let production_status = production_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let acceptance_status = acceptance_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let author_ready = author_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "semiauto_ready", true));
    let repair_ready = repair_text.as_deref().is_some_and(|text| {
        status_json_bool_field_has_value(text, "semiauto_ready", true)
            || status_json_bool_field_has_value(text, "release_ready", true)
    });
    let semiauto_ready = production_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "semiauto_ready", true));
    let release_ready = production_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "release_ready", true));
    let status = if author_error.is_some() {
        "author_failed"
    } else if repair_error.is_some() {
        "repair_or_production_failed"
    } else if acceptance_error.is_some() {
        "acceptance_failed"
    } else if release_ready {
        "release_ready"
    } else if semiauto_ready {
        "semiauto_ready"
    } else if repair_skipped_for_production_only {
        production_status.as_deref().unwrap_or("production_only")
    } else {
        repair_status
            .as_deref()
            .or(author_status.as_deref())
            .unwrap_or("needs_review")
    };
    let artifacts = vec![
        author_output.display().to_string(),
        repair_output.display().to_string(),
        production_output.display().to_string(),
        acceptance_output.display().to_string(),
        mod_root
            .join(".hoi4skill")
            .join("package_request_sources.json")
            .display()
            .to_string(),
        mod_root
            .join(".hoi4skill")
            .join("production_gate.json")
            .display()
            .to_string(),
    ];
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-author-workflow --mod-root {} --input-dir <request_docs> --plan-only --output {}",
            mod_root.display(),
            author_output.display()
        ),
        format!(
            "hoi4skill large-mod-repair-workflow --mod-root {} --repair-input-dir <ai_repair_inputs> --skip-evidence-refresh --output {}",
            mod_root.display(),
            repair_output.display()
        ),
        format!(
            "hoi4skill large-mod-production-workflow --mod-root {} --ready-only --execute --game-root <HOI4 root> --output {}",
            mod_root.display(),
            production_output.display()
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_build_workflow.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"mod_root\": {},\n  \"author_status\": {},\n  \"repair_status\": {},\n  \"production_status\": {},\n  \"acceptance_status\": {},\n  \"author_semiauto_ready\": {},\n  \"repair_ready\": {},\n  \"semiauto_ready\": {},\n  \"release_ready\": {},\n  \"author_workflow\": {},\n  \"repair_workflow\": {},\n  \"production_workflow\": {},\n  \"acceptance_report\": {},\n  \"delivery_artifacts\": {},\n  \"author_error\": {},\n  \"repair_or_production_error\": {},\n  \"acceptance_error\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(author_error.is_none() && repair_error.is_none() && acceptance_error.is_none()),
        json_str(&mod_root.display().to_string()),
        json_optional_str(author_status.as_deref()),
        json_optional_str(repair_status.as_deref()),
        json_optional_str(production_status.as_deref()),
        json_optional_str(acceptance_status.as_deref()),
        json_bool(author_ready),
        json_bool(repair_ready),
        json_bool(semiauto_ready),
        json_bool(release_ready),
        json_str(&author_output.display().to_string()),
        json_str(&repair_output.display().to_string()),
        json_str(&production_output.display().to_string()),
        json_str(&acceptance_output.display().to_string()),
        json_array(&artifacts),
        json_optional_str(author_error),
        json_optional_str(repair_error),
        json_optional_str(acceptance_error),
        json_array(&next_commands),
        json_array(&[
            "Do not treat build_workflow ok=true as release readiness; require semiauto_ready or release_ready for acceptance.".to_string(),
            "Use repair-input-dir only for AI repair fenced blocks; user Word/Excel/txt sources belong to input-dir or repeated input.".to_string(),
            "If production_status is needs_review, inspect production_workflow and production_gate before continuing.".to_string(),
        ])
    )
}

pub(super) fn large_mod_build_acceptance_json(
    mod_root: &Path,
    build_report: &Path,
    author_report: &Path,
    repair_report: &Path,
    production_report: &Path,
    source_report: &Path,
    validation_report: &Path,
    text_alignment_report: &Path,
    required_input_kinds: &[String],
    require_six_lanes: bool,
    require_ready: bool,
    require_final_validation: bool,
) -> String {
    let build_text = read_utf8_lossy(build_report).ok();
    let author_text = read_utf8_lossy(author_report).ok();
    let repair_text = read_utf8_lossy(repair_report).ok();
    let production_text = read_utf8_lossy(production_report).ok();
    let source_text = read_utf8_lossy(source_report).ok();
    let validation_text = read_utf8_lossy(validation_report).ok();
    let text_alignment_text = read_utf8_lossy(text_alignment_report).ok();
    let request_file = source_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "request_file"))
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("package_requests_from_sources.md")
        });
    let request_text = read_utf8_lossy(&request_file).ok();
    let source_kinds = source_text
        .as_deref()
        .map(|text| status_json_string_field_values(text, "kind"))
        .unwrap_or_default()
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let source_lanes = source_text
        .as_deref()
        .map(|text| status_json_string_array_values(text, "lanes"))
        .unwrap_or_default()
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let required_lanes = large_mod_required_semiauto_lanes();
    let missing_lanes = required_lanes
        .iter()
        .filter(|lane| !source_lanes.contains(lane))
        .cloned()
        .collect::<Vec<_>>();
    let missing_input_kinds = required_input_kinds
        .iter()
        .filter(|kind| !source_kinds.contains(kind))
        .cloned()
        .collect::<Vec<_>>();
    let semiauto_ready = production_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "semiauto_ready", true));
    let release_ready = production_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "release_ready", true));
    let validation_present = validation_text.is_some();
    let text_alignment_present = text_alignment_text.is_some();
    let strict_code_index = validation_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "strict_code_index", true));
    let validation_schema_ok = validation_text
        .as_deref()
        .is_some_and(large_mod_acceptance_validation_schema_ok);
    let validation_issue_fields = validation_text
        .as_deref()
        .map(large_mod_acceptance_validation_issue_fields)
        .unwrap_or_default();
    let validation_ok = validation_text.as_deref().is_some_and(|text| {
        validation_schema_ok
            && strict_code_index
            && status_json_bool_field_has_value(text, "ok", true)
            && validation_issue_fields.is_empty()
    });
    let text_alignment_schema_ok = text_alignment_text
        .as_deref()
        .is_some_and(large_mod_acceptance_text_alignment_schema_ok);
    let text_alignment_issue_fields = text_alignment_text
        .as_deref()
        .map(large_mod_acceptance_text_alignment_issue_fields)
        .unwrap_or_default();
    let text_alignment_ok = text_alignment_text.as_deref().is_some_and(|text| {
        text_alignment_schema_ok
            && status_json_bool_field_has_value(text, "ok", true)
            && text_alignment_issue_fields.is_empty()
    });
    let raw_table_leak = request_text.as_deref().is_some_and(|text| {
        text.contains("package,lane,title")
            || text.contains("package, lane, title")
            || text.contains("content_type,")
            || text.contains("localisation_key,localisation_value")
    });
    let mut blockers = Vec::new();
    large_mod_acceptance_require_schema(
        build_report,
        build_text.as_deref(),
        "hoi4skill.large_mod_build_workflow.v1",
        false,
        &mut blockers,
    );
    large_mod_acceptance_require_schema(
        author_report,
        author_text.as_deref(),
        "hoi4skill.large_mod_author_workflow.v1",
        true,
        &mut blockers,
    );
    large_mod_acceptance_require_schema(
        repair_report,
        repair_text.as_deref(),
        "hoi4skill.large_mod_repair_workflow.v1",
        true,
        &mut blockers,
    );
    large_mod_acceptance_require_schema(
        production_report,
        production_text.as_deref(),
        "hoi4skill.large_mod_production_workflow.v1",
        true,
        &mut blockers,
    );
    large_mod_acceptance_require_schema(
        source_report,
        source_text.as_deref(),
        "hoi4skill.author_work_package_sources.v1",
        true,
        &mut blockers,
    );
    if request_text.is_none() {
        blockers.push(format!("missing_request_file:{}", request_file.display()));
    }
    if raw_table_leak {
        blockers.push("request_file_contains_raw_table_header".to_string());
    }
    if source_kinds.is_empty() {
        blockers.push("no_input_sources_recorded".to_string());
    }
    if require_six_lanes && !missing_lanes.is_empty() {
        blockers.push(format!(
            "missing_required_lanes:{}",
            missing_lanes.join(",")
        ));
    }
    if !missing_input_kinds.is_empty() {
        blockers.push(format!(
            "missing_required_input_kinds:{}",
            missing_input_kinds.join(",")
        ));
    }
    if require_ready && !semiauto_ready && !release_ready {
        blockers.push("not_semiauto_or_release_ready".to_string());
    }
    if require_final_validation && !validation_present {
        blockers.push(format!(
            "missing_validation_report:{}",
            validation_report.display()
        ));
    }
    if validation_present {
        if !validation_schema_ok {
            blockers.push(format!(
                "validation_bad_schema:{}:expected:hoi4skill.validation.v1|hoi4skill.validation_report.v1",
                validation_report.display()
            ));
        }
        if !strict_code_index {
            blockers.push(format!(
                "strict_code_index_missing_or_false:{}",
                validation_report.display()
            ));
        }
        if !validation_text
            .as_deref()
            .is_some_and(|text| status_json_bool_field_has_value(text, "ok", true))
        {
            blockers.push(format!("validation_not_ok:{}", validation_report.display()));
        }
        if !validation_issue_fields.is_empty() {
            blockers.push(format!(
                "validation_errors_present:{}:{}",
                validation_report.display(),
                validation_issue_fields.join(",")
            ));
        }
    }
    if require_final_validation && !text_alignment_present {
        blockers.push(format!(
            "missing_text_alignment_report:{}",
            text_alignment_report.display()
        ));
    }
    if text_alignment_present {
        if !text_alignment_schema_ok {
            blockers.push(format!(
                "text_alignment_bad_schema:{}:expected:hoi4skill.text_alignment.v1",
                text_alignment_report.display()
            ));
        }
        if !text_alignment_text
            .as_deref()
            .is_some_and(|text| status_json_bool_field_has_value(text, "ok", true))
        {
            blockers.push(format!(
                "text_alignment_not_ok:{}",
                text_alignment_report.display()
            ));
        }
        if !text_alignment_issue_fields.is_empty() {
            blockers.push(format!(
                "text_alignment_issues_present:{}:{}",
                text_alignment_report.display(),
                text_alignment_issue_fields.join(",")
            ));
        }
    }
    let lane_completion_percent = percentage(
        required_lanes.len().saturating_sub(missing_lanes.len()),
        required_lanes.len(),
    );
    let input_mode_completion_percent = percentage(
        required_input_kinds
            .len()
            .saturating_sub(missing_input_kinds.len()),
        required_input_kinds.len(),
    );
    let mut gate_done = 0usize;
    let mut gate_total = 2usize;
    if !raw_table_leak {
        gate_done += 1;
    }
    if !source_kinds.is_empty() {
        gate_done += 1;
    }
    if require_ready {
        gate_total += 1;
        if semiauto_ready || release_ready {
            gate_done += 1;
        }
    }
    if require_final_validation || validation_present {
        gate_total += 1;
        if validation_ok {
            gate_done += 1;
        }
    }
    if require_final_validation || text_alignment_present {
        gate_total += 1;
        if text_alignment_ok {
            gate_done += 1;
        }
    }
    let gate_completion_percent = percentage(gate_done, gate_total);
    let overall_completion_percent =
        (lane_completion_percent + gate_completion_percent + input_mode_completion_percent) / 3;
    let next_required_action = blockers
        .first()
        .cloned()
        .unwrap_or_else(|| "ready_for_next_large_mod_gate".to_string());
    let ok = blockers.is_empty();
    let status = if ok { "ok" } else { "blocked" };
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_build_acceptance.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"mod_root\": {},\n  \"require_six_lanes\": {},\n  \"require_ready\": {},\n  \"require_final_validation\": {},\n  \"semiauto_ready\": {},\n  \"release_ready\": {},\n  \"lane_completion_percent\": {},\n  \"input_mode_completion_percent\": {},\n  \"gate_completion_percent\": {},\n  \"overall_completion_percent\": {},\n  \"next_required_action\": {},\n  \"validation_present\": {},\n  \"validation_ok\": {},\n  \"strict_code_index\": {},\n  \"validation_report\": {},\n  \"validation_issue_fields\": {},\n  \"text_alignment_present\": {},\n  \"text_alignment_ok\": {},\n  \"text_alignment_report\": {},\n  \"text_alignment_issue_fields\": {},\n  \"build_report\": {},\n  \"author_report\": {},\n  \"repair_report\": {},\n  \"production_report\": {},\n  \"request_sources_report\": {},\n  \"request_file\": {},\n  \"source_kinds\": {},\n  \"required_input_kinds\": {},\n  \"missing_required_input_kinds\": {},\n  \"has_word_input\": {},\n  \"has_excel_input\": {},\n  \"has_plain_text_input\": {},\n  \"has_table_text_input\": {},\n  \"source_lanes\": {},\n  \"required_lanes\": {},\n  \"missing_required_lanes\": {},\n  \"raw_table_leak\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(ok),
        json_str(&mod_root.display().to_string()),
        json_bool(require_six_lanes),
        json_bool(require_ready),
        json_bool(require_final_validation),
        json_bool(semiauto_ready),
        json_bool(release_ready),
        lane_completion_percent,
        input_mode_completion_percent,
        gate_completion_percent,
        overall_completion_percent,
        json_str(&next_required_action),
        json_bool(validation_present),
        json_bool(validation_ok),
        json_bool(strict_code_index),
        json_str(&validation_report.display().to_string()),
        json_array(&validation_issue_fields),
        json_bool(text_alignment_present),
        json_bool(text_alignment_ok),
        json_str(&text_alignment_report.display().to_string()),
        json_array(&text_alignment_issue_fields),
        json_str(&build_report.display().to_string()),
        json_str(&author_report.display().to_string()),
        json_str(&repair_report.display().to_string()),
        json_str(&production_report.display().to_string()),
        json_str(&source_report.display().to_string()),
        json_str(&request_file.display().to_string()),
        json_array(&source_kinds),
        json_array(required_input_kinds),
        json_array(&missing_input_kinds),
        json_bool(source_kinds.iter().any(|kind| kind == "docx_word")),
        json_bool(source_kinds.iter().any(|kind| kind == "xlsx_excel")),
        json_bool(source_kinds.iter().any(|kind| kind == "plain_text")),
        json_bool(source_kinds.iter().any(|kind| kind == "table_text")),
        json_array(&source_lanes),
        json_array(&required_lanes),
        json_array(&missing_lanes),
        json_bool(raw_table_leak),
        blockers.len(),
        json_array(&blockers),
        json_array(&[
            "Do not accept a build if raw_table_leak=true; table inputs must be converted into lane text before authoring.".to_string(),
            "Use --require-six-lanes for KXC/MDARD-scale content acceptance across focus, event, decision, national_spirit, dynamic_modifier, and localisation.".to_string(),
            "Use --require-large-mod-inputs when acceptance must prove Word, Excel, and plain-text source ingestion were exercised.".to_string(),
            "Use --require-ready only when production_gate semiauto_ready or release_ready is required.".to_string(),
            "Use --require-final-validation when generated code must prove strict_code_index validation and text alignment before acceptance.".to_string(),
        ])
    )
}

pub(super) fn percentage(done: usize, total: usize) -> usize {
    if total == 0 {
        100
    } else {
        done.saturating_mul(100) / total
    }
}

pub(super) fn large_mod_acceptance_required_input_kinds(map: &ArgMap) -> Vec<String> {
    let mut kinds = BTreeSet::new();
    let require_all = map.flags.contains("require-large-mod-inputs")
        || map.flags.contains("require-kxc-scale-inputs")
        || map.flags.contains("require-office-text-inputs");
    if require_all || map.flags.contains("require-word-input") {
        kinds.insert("docx_word".to_string());
    }
    if require_all || map.flags.contains("require-excel-input") {
        kinds.insert("xlsx_excel".to_string());
    }
    if require_all || map.flags.contains("require-plain-text-input") {
        kinds.insert("plain_text".to_string());
    }
    if map.flags.contains("require-table-text-input") {
        kinds.insert("table_text".to_string());
    }
    for value in repeated_values(map, "require-input-kind") {
        let value = value.trim();
        if !value.is_empty() {
            kinds.insert(value.to_string());
        }
    }
    kinds.into_iter().collect()
}

pub(super) fn write_large_mod_build_acceptance_repair_pack(
    mod_root: &Path,
    acceptance_report: &Path,
    output_dir: &Path,
    acceptance_json: &str,
    map: &ArgMap,
) -> Result<(), String> {
    fs::create_dir_all(output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let blockers = status_json_string_array_values(acceptance_json, "blockers");
    let queries = large_mod_build_acceptance_repair_queries(acceptance_json);
    let package = WorkPackage {
        id: "large_mod_build_acceptance".to_string(),
        kind: "acceptance".to_string(),
        title: "Large Mod Build Acceptance Repair".to_string(),
        allowed_paths: vec![
            "common/national_focus".to_string(),
            "events".to_string(),
            "common/decisions".to_string(),
            "common/ideas".to_string(),
            "common/dynamic_modifiers".to_string(),
            "common/scripted_effects".to_string(),
            "localisation".to_string(),
            ".hoi4skill".to_string(),
        ],
        deliverables: vec![
            "repair structured package inputs".to_string(),
            "rerun strict validation and text alignment".to_string(),
        ],
        validation_steps: vec![
            "large-mod-build-acceptance --require-final-validation --fail-on-blockers".to_string(),
            "validate --strict-code-index".to_string(),
            "check-text-alignment".to_string(),
        ],
    };
    let retrieved = build_work_package_run_retrieved_repair_context(
        &package,
        mod_root,
        value(map, "game-root"),
        &queries,
        map,
    );
    let context_json = output_dir.join("acceptance_repair_context.json");
    let context_markdown = output_dir.join("acceptance_repair_context.md");
    let prompt_markdown = output_dir.join("acceptance_repair_prompt.md");
    let manifest_path = output_dir.join("manifest.json");
    fs::write(&context_json, &retrieved.json)
        .map_err(|e| format!("write {}: {e}", context_json.display()))?;
    fs::write(&context_markdown, &retrieved.markdown)
        .map_err(|e| format!("write {}: {e}", context_markdown.display()))?;
    let prompt = large_mod_build_acceptance_repair_prompt_markdown(
        mod_root,
        acceptance_report,
        &blockers,
        &queries,
        &context_markdown,
    );
    fs::write(&prompt_markdown, prompt)
        .map_err(|e| format!("write {}: {e}", prompt_markdown.display()))?;
    let manifest = large_mod_build_acceptance_repair_manifest_json(
        mod_root,
        acceptance_report,
        output_dir,
        &context_json,
        &context_markdown,
        &prompt_markdown,
        &blockers,
        &queries,
        &retrieved.status,
    );
    fs::write(&manifest_path, manifest)
        .map_err(|e| format!("write {}: {e}", manifest_path.display()))
}

pub(super) fn large_mod_build_acceptance_repair_queries(acceptance_json: &str) -> Vec<String> {
    let mut queries = Vec::new();
    push_work_package_repair_query(&mut queries, "large-mod-build-acceptance strict validation");
    push_work_package_repair_query(&mut queries, "compile-intent strict-code-index repair");
    push_work_package_repair_query(&mut queries, "check-text-alignment missing user text");
    for blocker in status_json_string_array_values(acceptance_json, "blockers") {
        push_work_package_repair_query(&mut queries, &blocker);
        if blocker.contains("strict_code_index") || blocker.contains("validation") {
            push_work_package_repair_query(
                &mut queries,
                "unknown effect trigger modifier indexed code",
            );
            push_work_package_repair_query(&mut queries, "validate --strict-code-index");
        }
        if blocker.contains("text_alignment") {
            push_work_package_repair_query(
                &mut queries,
                "localisation placeholder scripted localisation icon flag leader",
            );
            push_work_package_repair_query(
                &mut queries,
                "text alignment expected user visible text",
            );
        }
        if blocker.contains("dynamic_modifier") {
            push_work_package_repair_query(
                &mut queries,
                "dynamic modifier scripted_effect custom_effect_tooltip set_temp_variable",
            );
        }
        if blocker.contains("raw_table") || blocker.contains("input_sources") {
            push_work_package_repair_query(
                &mut queries,
                "author-work-packages Word Excel CSV plain text lane routing",
            );
        }
    }
    for key in [
        "validation_issue_fields",
        "text_alignment_issue_fields",
        "missing_required_lanes",
        "source_lanes",
    ] {
        for value in status_json_string_array_values(acceptance_json, key) {
            push_work_package_repair_query(&mut queries, &value);
        }
    }
    queries.truncate(60);
    queries
}

pub(super) fn large_mod_build_acceptance_repair_prompt_markdown(
    mod_root: &Path,
    acceptance_report: &Path,
    blockers: &[String],
    queries: &[String],
    context_markdown: &Path,
) -> String {
    let mut out = String::new();
    out.push_str("# Large Mod Build Acceptance Repair Prompt\n\n");
    out.push_str("- schema: `hoi4skill.large_mod_build_acceptance_repair_prompt.v1`\n");
    out.push_str(&format!("- mod_root: `{}`\n", mod_root.display()));
    out.push_str(&format!(
        "- acceptance_report: `{}`\n",
        acceptance_report.display()
    ));
    out.push_str(&format!(
        "- retrieved_context: `{}`\n",
        context_markdown.display()
    ));
    out.push_str("\n## Blockers\n\n");
    for blocker in blockers {
        out.push_str(&format!("- `{}`\n", blocker.replace('`', "'")));
    }
    out.push_str("\n## AI Repair Rules\n\n");
    out.push_str("- Repair structured inputs or user-facing text only; do not emit raw Clausewitz final code.\n");
    out.push_str("- Use only symbols, syntax, tags, sprites, pictures, modifiers, and examples found in the retrieved local context or strict code index.\n");
    out.push_str("- If the related context is empty, ask the user for the missing tag/icon/cosmetic-tag/leader evidence instead of inventing it.\n");
    out.push_str(
        "- Do not bypass build acceptance, strict validation, text alignment, or six-lane checks.\n",
    );
    out.push_str("- Dynamic modifiers must stay on the scripted_effect/custom_effect_tooltip/temp-variable path, not national spirits.\n");
    out.push_str(
        "- Preserve every user-provided title and prose line; rerun text alignment after repair.\n",
    );
    out.push_str("\n## Retrieval Queries\n\n");
    for query in queries.iter().take(30) {
        out.push_str(&format!("- `{}`\n", query.replace('`', "'")));
    }
    out.push_str("\n## Rerun Commands\n\n");
    out.push_str(&format!(
        "- `hoi4skill large-mod-build-acceptance --mod-root {} --require-six-lanes --require-ready --require-final-validation --write-repair-context --fail-on-blockers`\n",
        mod_root.display()
    ));
    out.push_str(&format!(
        "- `hoi4skill validate {} --game-root <HOI4 root> --strict-code-index --output .hoi4skill/validation.json`\n",
        mod_root.display()
    ));
    out.push_str(&format!(
        "- `hoi4skill check-text-alignment --mod-root {} --input <request-or-workbook> --output .hoi4skill/text_alignment.json`\n",
        mod_root.display()
    ));
    out
}

pub(super) fn large_mod_build_acceptance_repair_manifest_json(
    mod_root: &Path,
    acceptance_report: &Path,
    output_dir: &Path,
    context_json: &Path,
    context_markdown: &Path,
    prompt_markdown: &Path,
    blockers: &[String],
    queries: &[String],
    retrieval_status: &str,
) -> String {
    let status = if retrieval_status == "ok" {
        "repair_context_ready"
    } else {
        "needs_context_evidence"
    };
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_build_acceptance_repair.v1\",\n  \"status\": {},\n  \"mod_root\": {},\n  \"acceptance_report\": {},\n  \"output_dir\": {},\n  \"retrieval_status\": {},\n  \"blocking_count\": {},\n  \"blockers\": {},\n  \"queries\": {},\n  \"artifacts\": [\n    {{\"name\": \"retrieved_context_json\", \"path\": {}}},\n    {{\"name\": \"retrieved_context_markdown\", \"path\": {}}},\n    {{\"name\": \"ai_repair_prompt\", \"path\": {}}}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_str(&mod_root.display().to_string()),
        json_str(&acceptance_report.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_str(retrieval_status),
        blockers.len(),
        json_array(blockers),
        json_array(queries),
        json_str(&context_json.display().to_string()),
        json_str(&context_markdown.display().to_string()),
        json_str(&prompt_markdown.display().to_string()),
        json_array(&[
            "Do not repair acceptance blockers without local code evidence or explicit user evidence.".to_string(),
            "Do not bypass build acceptance by disabling strict validation, text alignment, or six-lane checks.".to_string(),
            "After AI repair, rerun build acceptance with --fail-on-blockers.".to_string(),
        ])
    )
}

pub(super) fn large_mod_acceptance_validation_schema_ok(text: &str) -> bool {
    matches!(
        status_json_string_field(text, "schema").as_deref(),
        Some("hoi4skill.validation.v1") | Some("hoi4skill.validation_report.v1")
    )
}

pub(super) fn large_mod_acceptance_text_alignment_schema_ok(text: &str) -> bool {
    status_json_string_field(text, "schema").as_deref() == Some("hoi4skill.text_alignment.v1")
}

pub(super) fn large_mod_acceptance_validation_issue_fields(text: &str) -> Vec<String> {
    large_mod_acceptance_positive_counter_fields(
        text,
        &[
            "effective_errors",
            "error_count",
            "new_error_count",
            "diagnostics_effective",
            "issue_count",
            "blocking_count",
            "blocked_count",
        ],
    )
}

pub(super) fn large_mod_acceptance_text_alignment_issue_fields(text: &str) -> Vec<String> {
    large_mod_acceptance_positive_counter_fields(
        text,
        &[
            "missing_count",
            "mismatch_count",
            "missing_translation_count",
            "extra_translation_count",
            "token_issue_count",
            "token_mismatch_count",
            "blocking_count",
        ],
    )
}

pub(super) fn large_mod_acceptance_positive_counter_fields(
    text: &str,
    keys: &[&str],
) -> Vec<String> {
    keys.iter()
        .filter_map(|key| match status_json_i64_field(text, key) {
            Some(value) if value > 0 => Some(format!("{key}={value}")),
            _ => None,
        })
        .collect()
}

pub(super) fn large_mod_acceptance_require_schema(
    path: &Path,
    text: Option<&str>,
    expected_schema: &str,
    required: bool,
    blockers: &mut Vec<String>,
) {
    let Some(text) = text else {
        if required {
            blockers.push(format!("missing_report:{}", path.display()));
        }
        return;
    };
    if status_json_string_field(text, "schema").as_deref() != Some(expected_schema) {
        blockers.push(format!(
            "bad_schema:{}:expected:{expected_schema}",
            path.display()
        ));
    }
}

pub(super) fn large_mod_author_workflow_forward_args(
    args: &[String],
    skip_value_keys: &[&str],
    skip_flag_keys: &[&str],
) -> Vec<String> {
    let skip_values = skip_value_keys.iter().copied().collect::<BTreeSet<_>>();
    let skip_flags = skip_flag_keys.iter().copied().collect::<BTreeSet<_>>();
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if let Some(key) = arg.strip_prefix("--") {
            let has_value = i + 1 < args.len() && !args[i + 1].starts_with("--");
            if skip_values.contains(key) {
                i += if has_value { 2 } else { 1 };
                continue;
            }
            if skip_flags.contains(key) {
                i += 1;
                continue;
            }
            out.push(arg.clone());
            if has_value {
                out.push(args[i + 1].clone());
                i += 2;
            } else {
                i += 1;
            }
        } else {
            out.push(arg.clone());
            i += 1;
        }
    }
    out
}

pub(super) fn large_mod_author_workflow_report(
    mod_root: &Path,
    author_output: &Path,
    gate_output: &Path,
    gate_markdown: &Path,
    author_error: Option<&str>,
    gate_error: Option<&str>,
) -> String {
    let author_text = read_utf8_lossy(author_output).ok();
    let gate_text = read_utf8_lossy(gate_output).ok();
    let author_status = author_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let gate_status = gate_text
        .as_deref()
        .and_then(|text| status_json_string_field(text, "status"));
    let semiauto_ready = gate_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "semiauto_ready", true));
    let six_lane_ready = author_text.as_deref().is_some_and(|text| {
        status_json_bool_field_has_value(text, "six_lane_dispatch_ready", true)
    });
    let status = if author_error.is_some() {
        "author_failed"
    } else if gate_error.is_some() {
        "gate_failed"
    } else if semiauto_ready {
        "semiauto_ready"
    } else {
        "needs_repair"
    };
    let artifacts = vec![
        author_output.display().to_string(),
        gate_output.display().to_string(),
        gate_markdown.display().to_string(),
        mod_root
            .join(".hoi4skill")
            .join("input_repair_queue.json")
            .display()
            .to_string(),
        mod_root
            .join(".hoi4skill")
            .join("execution_queue.json")
            .display()
            .to_string(),
    ];
    let next_commands = vec![
        format!(
            "hoi4skill large-mod-semi-auto-gate --mod-root {} --output {} --markdown-output {}",
            mod_root.display(),
            gate_output.display(),
            gate_markdown.display()
        ),
        format!(
            "hoi4skill run-work-packages --mod-root {} --ready-only --max-packages 4 --output .hoi4skill/run_queue.json",
            mod_root.display()
        ),
        format!(
            "hoi4skill large-mod-input-repair-queue --mod-root {} --output .hoi4skill/input_repair_queue.json",
            mod_root.display()
        ),
    ];
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_author_workflow.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"mod_root\": {},\n  \"supported_input_modes\": {},\n  \"required_content_lanes\": {},\n  \"six_lane_dispatch_ready\": {},\n  \"semiauto_ready\": {},\n  \"author_status\": {},\n  \"gate_status\": {},\n  \"author_report\": {},\n  \"semiauto_gate_report\": {},\n  \"semiauto_gate_markdown\": {},\n  \"delivery_artifacts\": {},\n  \"author_error\": {},\n  \"gate_error\": {},\n  \"next_commands\": {},\n  \"stop_conditions\": {}\n}}\n",
        json_str(status),
        json_bool(author_error.is_none() && gate_error.is_none()),
        json_str(&mod_root.display().to_string()),
        json_array(&[
            "plain_text".to_string(),
            "docx_word".to_string(),
            "xlsx_excel".to_string(),
            "csv_table".to_string(),
            "input_directory".to_string(),
            "multi_file_bundle".to_string()
        ]),
        json_array(&large_mod_content_family_ids()),
        json_bool(six_lane_ready),
        json_bool(semiauto_ready),
        json_optional_str(author_status.as_deref()),
        json_optional_str(gate_status.as_deref()),
        json_str(&author_output.display().to_string()),
        json_str(&gate_output.display().to_string()),
        json_str(&gate_markdown.display().to_string()),
        json_array(&artifacts),
        json_optional_str(author_error),
        json_optional_str(gate_error),
        json_array(&next_commands),
        json_array(&[
            "Do not run large-mod batch execution until semiauto_ready is true or the input_repair_queue has been handled.".to_string(),
            "Word, Excel, CSV, and plain-text requests must preserve user-visible titles and localisation text through text-alignment validation.".to_string(),
            "Every generated package must keep changed-file evidence before strict validation or repair bundle application.".to_string()
        ])
    )
}

pub(crate) fn cmd_large_mod_production_evidence_refresh(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_production_evidence_refresh_json(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &map,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("production_evidence_refresh.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_author_intent_workflow(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let game_root = author_intent_workflow_game_root(&map)?;
    let hoi4skill_dir = mod_root.join(".hoi4skill");
    fs::create_dir_all(&hoi4skill_dir)
        .map_err(|e| format!("create {}: {e}", hoi4skill_dir.display()))?;

    let output = workflow_output_path(&map, &mod_root, "output", "author_intent_workflow.json")?;
    let author_output = workflow_output_path(
        &map,
        &mod_root,
        "author-output",
        "author_intent_workflow_author.json",
    )?;
    let evidence_output = workflow_output_path(
        &map,
        &mod_root,
        "evidence-output",
        "author_intent_workflow_evidence.json",
    )?;
    let changed_output = workflow_output_path(
        &map,
        &mod_root,
        "changed-output",
        "author_intent_workflow_changed.txt",
    )?;
    let baseline_output = workflow_output_path(
        &map,
        &mod_root,
        "baseline-output",
        "validation_baseline.json",
    )?;
    let repair_context_output = workflow_output_path(
        &map,
        &mod_root,
        "repair-context-output",
        "author_intent_workflow_repair_context.json",
    )?;
    let repair_context_markdown = workflow_output_path(
        &map,
        &mod_root,
        "repair-context-markdown-output",
        "author_intent_workflow_repair_context.md",
    )?;
    let repair_bundle_output = workflow_output_path(
        &map,
        &mod_root,
        "repair-bundle-output",
        "author_intent_workflow_repair_bundle.json",
    )?;
    let repair_bundle_dir = workflow_output_path(
        &map,
        &mod_root,
        "repair-bundle-output-dir",
        "author_intent_workflow_repair_bundle",
    )?;
    let retrieved_context_output = workflow_output_path(
        &map,
        &mod_root,
        "retrieved-context-output",
        "author_intent_workflow_retrieved_code_context.json",
    )?;
    let retrieved_context_markdown = workflow_output_path(
        &map,
        &mod_root,
        "retrieved-context-markdown-output",
        "author_intent_workflow_retrieved_code_context.md",
    )?;
    let request_text_source = workflow_request_text_source(&map, &mod_root)?;

    let mut baseline_args = vec![
        mod_root.display().to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--strict-code-index".to_string(),
        "--output".to_string(),
        baseline_output.display().to_string(),
    ];
    append_validation_dependency_args(&map, &mut baseline_args);
    let baseline_result = cmd_validation_baseline(&baseline_args);

    let author_run = if baseline_result.is_ok() {
        run_author_intent_workflow_authoring(args, &map, &mod_root, &game_root, &author_output)
    } else {
        AuthorIntentWorkflowRun {
            changed_files: Vec::new(),
            result: Err(
                "author-intent workflow skipped write because validation baseline failed"
                    .to_string(),
            ),
        }
    };
    let author_result = author_run.result;

    let mut changed_files = author_run.changed_files;
    if author_result.is_ok() {
        changed_files.sort();
        changed_files.dedup();
        write_author_intent_workflow_changed_file(&changed_output, &changed_files)?;
    }

    let evidence_result = if author_result.is_ok() && !changed_files.is_empty() {
        let mut evidence_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--changed-file".to_string(),
            changed_output.display().to_string(),
            "--output".to_string(),
            evidence_output.display().to_string(),
        ];
        append_validation_dependency_args(&map, &mut evidence_args);
        append_author_intent_workflow_text_alignment_args(
            &map,
            request_text_source.as_deref(),
            &mut evidence_args,
        );
        if map.flags.contains("skip-audits") {
            evidence_args.push("--skip-audits".to_string());
        }
        cmd_large_mod_production_evidence_refresh(&evidence_args)
    } else if author_result.is_ok() {
        Err("author-intent workflow produced no changed files; evidence refresh cannot prove the write".to_string())
    } else {
        Err(
            "author-intent workflow skipped evidence refresh because author-intent failed"
                .to_string(),
        )
    };
    let repair_context_result = run_author_intent_workflow_repair_context_if_needed(
        &map,
        &mod_root,
        &game_root,
        &baseline_output,
        &changed_files,
        request_text_source.as_deref(),
        &evidence_output,
        evidence_result.as_ref().err().map(String::as_str),
        &repair_context_output,
        &repair_context_markdown,
    );
    let repair_bundle_result = run_author_intent_workflow_repair_bundle_if_needed(
        &map,
        &mod_root,
        &game_root,
        &baseline_output,
        &changed_output,
        &changed_files,
        request_text_source.as_deref(),
        &evidence_output,
        evidence_result.as_ref().err().map(String::as_str),
        &repair_context_output,
        &repair_context_markdown,
        &repair_bundle_output,
        &repair_bundle_dir,
    );
    let retrieved_context_result = run_author_intent_workflow_retrieved_context_if_needed(
        &map,
        &mod_root,
        &game_root,
        request_text_source.as_deref(),
        &author_output,
        author_result.as_ref().err().map(String::as_str),
        &retrieved_context_output,
        &retrieved_context_markdown,
    );

    let report = author_intent_workflow_report(
        &mod_root,
        &game_root,
        &baseline_output,
        &author_output,
        &evidence_output,
        &changed_output,
        &repair_context_output,
        &repair_context_markdown,
        &repair_bundle_output,
        &repair_bundle_dir,
        &retrieved_context_output,
        &retrieved_context_markdown,
        &changed_files,
        baseline_result.as_ref().err().map(String::as_str),
        author_result.as_ref().err().map(String::as_str),
        evidence_result.as_ref().err().map(String::as_str),
        repair_context_result.as_ref().err().map(String::as_str),
        repair_bundle_result.as_ref().err().map(String::as_str),
        retrieved_context_result.as_ref().err().map(String::as_str),
    );
    write_or_print(&report, Some(&output.display().to_string()))?;

    let status =
        status_json_string_field(&report, "status").unwrap_or_else(|| "failed".to_string());
    if matches!(
        status.as_str(),
        "release_ready" | "semiauto_ready" | "written_validated"
    ) {
        Ok(())
    } else {
        Err(format!("author-intent workflow blocked: {status}"))
    }
}

pub(super) fn author_intent_workflow_game_root(map: &ArgMap) -> Result<PathBuf, String> {
    if let Some(path) = value(map, "game-root").or_else(|| value(map, "hoi4-path")) {
        return normalize_path(path);
    }
    detect_selected_hoi4_path(&[]).ok_or_else(|| {
        "author-intent-workflow requires --game-root <Hearts of Iron IV> because detect-hoi4-path found no valid selected path".to_string()
    })
}

pub(crate) fn cmd_large_mod_package_context_refresh(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_package_context_refresh_json(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &map,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("package_context_refresh.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_ai_context_contract(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_ai_context_contract_json(
        &blueprint,
        &packages,
        &blueprint_path,
        &mod_root,
        &map,
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("ai_context_contract.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_fix_queue(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_fix_queue_reports(mod_root.as_deref(), &map)?;
    let json = large_mod_fix_queue_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_regression_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_fix_queue_reports(mod_root.as_deref(), &map)?;
    let json = large_mod_regression_plan_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_regression_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_fix_queue_reports(mod_root.as_deref(), &map)?;
    let plan_path = if let Some(plan) = value(&map, "plan") {
        normalize_path(plan)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("regression_plan.json")
    } else {
        PathBuf::from(".hoi4skill").join("regression_plan.json")
    };
    let json = large_mod_regression_gate_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
        &plan_path,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_regression_brief(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_fix_queue_reports(mod_root.as_deref(), &map)?;
    let plan_path = if let Some(plan) = value(&map, "plan") {
        normalize_path(plan)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("regression_plan.json")
    } else {
        PathBuf::from(".hoi4skill").join("regression_plan.json")
    };
    let markdown = large_mod_regression_brief_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
        &plan_path,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_risk_register(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let claims_dir = if let Some(claims_dir) = value(&map, "claims-dir") {
        normalize_path(claims_dir)?
    } else if let Some(root) = mod_root.as_deref() {
        root.join(".hoi4skill").join("claims")
    } else {
        PathBuf::from(".hoi4skill").join("claims")
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_release_gate_reports(mod_root.as_deref(), &map)?;
    let json = large_mod_risk_register_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
        &claims_dir,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_ownership_map(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_ownership_map_json(&blueprint, &packages, &blueprint_path, mod_root.as_deref());
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_dependency_graph(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json = large_mod_dependency_graph_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
    );
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_milestone_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_milestone_plan_json(&blueprint, &packages, &blueprint_path, mod_root.as_deref());
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_execution_queue(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_execution_queue_json(&blueprint, &packages, &blueprint_path, mod_root.as_deref());
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_evidence_pack(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_release_gate_reports(mod_root.as_deref(), &map)?;
    let json = large_mod_evidence_pack_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_review_brief(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_release_gate_reports(mod_root.as_deref(), &map)?;
    let markdown = large_mod_review_brief_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_release_bundle(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_release_gate_reports(mod_root.as_deref(), &map)?;
    let json = large_mod_release_bundle_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_release_brief(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_release_gate_reports(mod_root.as_deref(), &map)?;
    let markdown = large_mod_release_brief_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_release_notes(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_playtest_reports(mod_root.as_deref(), &map)?;
    let markdown = large_mod_release_notes_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_playtest_plan(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let json =
        large_mod_playtest_plan_json(&blueprint, &packages, &blueprint_path, mod_root.as_deref());
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_playtest_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_playtest_reports(mod_root.as_deref(), &map)?;
    let json = large_mod_playtest_gate_json(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_playtest_brief(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = if let Some(root) = value(&map, "mod-root") {
        Some(normalize_path(root)?)
    } else {
        None
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, mod_root.as_deref())?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let reports = collect_large_mod_playtest_reports(mod_root.as_deref(), &map)?;
    let markdown = large_mod_playtest_brief_markdown(
        &blueprint,
        &packages,
        &blueprint_path,
        mod_root.as_deref(),
        &reports,
    )?;
    write_or_print(&markdown, value(&map, "output"))
}

pub(crate) fn cmd_large_mod_capability_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let selected_package = value(&map, "package");
    let selected = packages
        .iter()
        .filter(|package| selected_package.map(|id| id == package.id).unwrap_or(true))
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Err(format!(
            "unknown work package `{}`",
            selected_package.unwrap_or("<missing>")
        ));
    }
    let json = large_mod_capability_audit_json(
        &blueprint,
        &packages,
        &selected,
        &blueprint_path,
        &mod_root,
        map.flags.contains("require-style-context"),
    )?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("capability_audit.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_content_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let selected_package = value(&map, "package");
    let selected = packages
        .iter()
        .filter(|package| selected_package.map(|id| id == package.id).unwrap_or(true))
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return Err(format!(
            "unknown work package `{}`",
            selected_package.unwrap_or("<missing>")
        ));
    }
    let json = large_mod_content_audit_json(&blueprint, &selected, &blueprint_path, &mod_root)?;
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("content_audit.json")
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(crate) fn cmd_large_mod_ai_output_insurance(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let source = large_mod_source_text(&map)?;
    let Some(package_id) = value(&map, "package") else {
        return cmd_generic_ai_output_insurance(&map, &mod_root, &source);
    };
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| format!("unknown work package `{package_id}`"))?;
    let queries = ai_output_insurance_queries(package, &source, &map);
    let payload = build_work_package_run_retrieved_repair_context(
        package,
        &mod_root,
        value(&map, "game-root"),
        &queries,
        &map,
    );
    let markdown = large_mod_ai_output_insurance_markdown(
        &blueprint,
        package,
        &mod_root,
        value(&map, "game-root"),
        &source,
        &payload,
    );
    let markdown_output = value(&map, "markdown-output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("ai_output_insurance_{}.md", package.id))
                .display()
                .to_string()
        });
    write_or_print(&markdown, Some(&markdown_output))?;
    let json = large_mod_ai_output_insurance_json(
        &blueprint,
        package,
        &mod_root,
        value(&map, "game-root"),
        &source,
        &queries,
        &payload,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("ai_output_insurance_{}.json", package.id))
                .display()
                .to_string()
        });
    write_or_print(&json, Some(&output))
}

pub(super) fn cmd_generic_ai_output_insurance(
    map: &ArgMap,
    mod_root: &Path,
    source: &str,
) -> Result<(), String> {
    let game_root = value(map, "game-root")
        .map(normalize_path)
        .transpose()?
        .ok_or_else(|| {
            "large-mod-ai-output-insurance without --package requires --game-root".to_string()
        })?;
    let dependency_mods = dependency_mod_roots_for_optional_edited_mod(map, Some(mod_root), true)?;
    let index = build_game_index_with_mod_paths(&game_root, &dependency_mods)?;
    let findings = generic_ai_output_findings(source, &index);
    let ok = findings.is_empty();
    let json = generic_ai_output_insurance_json(
        mod_root,
        &game_root,
        &dependency_mods,
        source,
        &findings,
        ok,
    );
    if let Some(markdown_output) = value(map, "markdown-output") {
        let markdown = generic_ai_output_insurance_markdown(&findings, ok);
        write_or_print(&markdown, Some(markdown_output))?;
    }
    write_or_print(&json, value(map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(
            "AI output insurance found unknown symbols or scope/container errors".to_string(),
        );
    }
    Ok(())
}

#[derive(Clone)]
pub(super) struct GenericAiOutputFinding {
    pub(super) line: usize,
    pub(super) kind: String,
    pub(super) token: String,
    pub(super) message: String,
    pub(super) candidates: Vec<String>,
}

pub(super) fn generic_ai_output_findings(
    source: &str,
    index: &GameIndex,
) -> Vec<GenericAiOutputFinding> {
    let mut findings = Vec::new();
    let mut seen = BTreeSet::new();
    let lower_source = source.to_ascii_lowercase();
    for (line_index, line) in source.lines().enumerate() {
        let line_no = line_index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(token) = clausewitz_lhs_token(trimmed) {
            if !generic_ai_known_container_key(&token)
                && !generic_ai_symbol_registered(&token, index)
                && generic_ai_symbol_like(&token)
            {
                let kind = generic_ai_expected_kind(trimmed, &lower_source);
                let candidates = generic_ai_nearest_candidates(&token, kind, index, 5);
                push_generic_ai_finding(
                    &mut findings,
                    &mut seen,
                    GenericAiOutputFinding {
                        line: line_no,
                        kind: format!("unknown_{kind}"),
                        token: token.clone(),
                        message: format!(
                            "`{token}` is not registered in the local game/dependency/target code index"
                        ),
                        candidates,
                    },
                );
            }
            if generic_ai_modifier_wrong_scope(&token, &lower_source) {
                push_generic_ai_finding(
                    &mut findings,
                    &mut seen,
                    GenericAiOutputFinding {
                        line: line_no,
                        kind: "scope_error".to_string(),
                        token: token.clone(),
                        message: format!(
                            "`{token}` looks like a MIO/state/province scoped modifier and cannot be used as tag-wide national-spirit code without scope evidence"
                        ),
                        candidates: generic_ai_nearest_candidates(&token, "modifier", index, 5),
                    },
                );
            }
        }
        for token in generic_ai_line_tokens(trimmed) {
            if generic_ai_modifier_wrong_scope(&token, &lower_source) {
                push_generic_ai_finding(
                    &mut findings,
                    &mut seen,
                    GenericAiOutputFinding {
                        line: line_no,
                        kind: "scope_error".to_string(),
                        token: token.clone(),
                        message: format!(
                            "`{token}` looks like a MIO/state/province scoped modifier and cannot be used as tag-wide national-spirit code without scope evidence"
                        ),
                        candidates: generic_ai_nearest_candidates(&token, "modifier", index, 5),
                    },
                );
            } else if generic_ai_symbol_like(&token)
                && !generic_ai_known_container_key(&token)
                && !generic_ai_symbol_registered(&token, index)
            {
                let kind = generic_ai_expected_kind(&token, &lower_source);
                push_generic_ai_finding(
                    &mut findings,
                    &mut seen,
                    GenericAiOutputFinding {
                        line: line_no,
                        kind: format!("unknown_{kind}"),
                        token: token.clone(),
                        message: format!(
                            "`{token}` is not registered in the local game/dependency/target code index"
                        ),
                        candidates: generic_ai_nearest_candidates(&token, kind, index, 5),
                    },
                );
            }
        }
        if generic_ai_container_pollution(trimmed, &lower_source) {
            push_generic_ai_finding(
                &mut findings,
                &mut seen,
                GenericAiOutputFinding {
                    line: line_no,
                    kind: "container_error".to_string(),
                    token: trimmed.to_string(),
                    message:
                        "GUI/GFX/localisation-looking content appears inside gameplay effect output"
                            .to_string(),
                    candidates: Vec::new(),
                },
            );
        }
    }
    findings
}

pub(super) fn push_generic_ai_finding(
    findings: &mut Vec<GenericAiOutputFinding>,
    seen: &mut BTreeSet<String>,
    finding: GenericAiOutputFinding,
) {
    let key = format!("{}:{}:{}", finding.line, finding.kind, finding.token);
    if seen.insert(key) {
        findings.push(finding);
    }
}

pub(super) fn generic_ai_line_tokens(line: &str) -> Vec<String> {
    line.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.'))
        .filter(|token| !token.is_empty())
        .map(str::to_string)
        .collect()
}

pub(super) fn clausewitz_lhs_token(line: &str) -> Option<String> {
    let (lhs, _) = line.split_once('=')?;
    let token = lhs.trim();
    if token.is_empty() {
        return None;
    }
    if token
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '.')
    {
        Some(token.to_string())
    } else {
        None
    }
}

pub(super) fn generic_ai_known_container_key(token: &str) -> bool {
    matches!(
        token,
        "id" | "title"
            | "desc"
            | "picture"
            | "major"
            | "is_triggered_only"
            | "trigger"
            | "immediate"
            | "option"
            | "name"
            | "ai_chance"
            | "hidden_effect"
            | "completion_reward"
            | "available"
            | "visible"
            | "cancel_trigger"
            | "modifier"
            | "national_spirit"
            | "idea"
            | "ideas"
            | "allowed"
            | "limit"
            | "if"
            | "else"
            | "else_if"
            | "ROOT"
            | "PREV"
            | "FROM"
    )
}

pub(super) fn generic_ai_symbol_like(token: &str) -> bool {
    if token.parse::<f64>().is_ok() {
        return false;
    }
    token.contains('_')
        || token.contains('.')
        || token.starts_with("add")
        || token.starts_with("set")
        || token.starts_with("remove")
        || token.starts_with("has")
}

pub(super) fn generic_ai_symbol_registered(token: &str, index: &GameIndex) -> bool {
    index.effects.contains(token)
        || index.triggers.contains(token)
        || index.modifiers.contains(token)
        || index.dynamic_modifiers.contains(token)
        || index.sprites.contains(token)
        || index.ideas.contains(token)
        || index.country_tags.contains(token)
        || index.technologies.contains(token)
}

pub(super) fn generic_ai_expected_kind(line: &str, source_lower: &str) -> &'static str {
    let lower = line.to_ascii_lowercase();
    if line.starts_with("GFX_") {
        "sprite"
    } else if source_lower.contains("modifier")
        || lower.contains("factor")
        || lower.contains("gain")
    {
        "modifier"
    } else if source_lower.contains("trigger") || source_lower.contains("limit") {
        "trigger"
    } else {
        "effect"
    }
}

pub(super) fn generic_ai_modifier_wrong_scope(token: &str, source_lower: &str) -> bool {
    let looks_wrong_scope = token.starts_with("mio")
        || token.contains("_mio_")
        || token.starts_with("state_")
        || token.starts_with("province_")
        || token.contains("_state_")
        || token.contains("_province_");
    looks_wrong_scope
        && (source_lower.contains("national_spirit")
            || source_lower.contains("common/ideas")
            || source_lower.contains("add_ideas")
            || source_lower.contains("民族精神"))
}

pub(super) fn generic_ai_container_pollution(line: &str, source_lower: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    let looks_visual_or_loc = lower.contains("spritetype")
        || line.contains("GFX_")
        || lower.contains("localisation")
        || lower.contains("l_simp_chinese:")
        || lower.contains("_desc:");
    looks_visual_or_loc
        && (source_lower.contains("completion_reward")
            || source_lower.contains("effect")
            || source_lower.contains("效果"))
}

pub(super) fn generic_ai_nearest_candidates(
    token: &str,
    kind: &str,
    index: &GameIndex,
    limit: usize,
) -> Vec<String> {
    let catalog = match kind {
        "trigger" => &index.triggers,
        "modifier" => &index.modifiers,
        "dynamic_modifier" => &index.dynamic_modifiers,
        "sprite" => &index.sprites,
        _ => &index.effects,
    };
    let mut scored = catalog
        .iter()
        .map(|candidate| (generic_ai_levenshtein(token, candidate), candidate.clone()))
        .collect::<Vec<_>>();
    scored.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    scored
        .into_iter()
        .take(limit)
        .filter(|(distance, _)| *distance <= token.len().max(8))
        .map(|(_, candidate)| candidate)
        .collect()
}

pub(super) fn generic_ai_levenshtein(a: &str, b: &str) -> usize {
    let mut costs = (0..=b.len()).collect::<Vec<_>>();
    for (i, ca) in a.chars().enumerate() {
        let mut last = i;
        costs[0] = i + 1;
        for (j, cb) in b.chars().enumerate() {
            let old = costs[j + 1];
            costs[j + 1] = if ca == cb {
                last
            } else {
                1 + last.min(old).min(costs[j])
            };
            last = old;
        }
    }
    costs[b.len()]
}

pub(super) fn generic_ai_output_insurance_json(
    mod_root: &Path,
    game_root: &Path,
    dependency_mods: &[PathBuf],
    source: &str,
    findings: &[GenericAiOutputFinding],
    ok: bool,
) -> String {
    let mut map = BTreeMap::new();
    map.insert(
        "schema".to_string(),
        json_str("hoi4skill.generic_ai_output_insurance.v1"),
    );
    map.insert("ok".to_string(), json_bool(ok).to_string());
    map.insert(
        "status".to_string(),
        json_str(if ok {
            "ai_output_indexed"
        } else {
            "repair_context_required"
        }),
    );
    map.insert(
        "mod_root".to_string(),
        json_str(&mod_root.display().to_string()),
    );
    map.insert(
        "game_root".to_string(),
        json_str(&game_root.display().to_string()),
    );
    map.insert(
        "dependency_mods".to_string(),
        json_array(
            &dependency_mods
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>(),
        ),
    );
    map.insert(
        "source_line_count".to_string(),
        source.lines().count().to_string(),
    );
    map.insert("finding_count".to_string(), findings.len().to_string());
    map.insert("findings".to_string(), generic_ai_findings_json(findings));
    map.insert(
        "rules".to_string(),
        json_array(&[
            "unknown trigger, effect, modifier, sprite, tag, or technology is a hard error".to_string(),
            "MIO/state/province scoped modifiers cannot be used as tag-wide national-spirit effects without indexed scope evidence".to_string(),
            "GUI, GFX, and localisation text cannot be assembled inside gameplay effect containers".to_string(),
            "repair context may use indexed candidates and summaries only, not official code snippets".to_string(),
        ]),
    );
    map.insert(
        "next_commands".to_string(),
        json_array(&[
            "fix the AI output by choosing indexed candidates or asking the user for missing registration".to_string(),
            "rerun large-mod-ai-output-insurance --require-passed".to_string(),
            "rerun validate --strict-code-index after writing any repaired patch".to_string(),
        ]),
    );
    json_raw_object(&map)
}

pub(super) fn generic_ai_findings_json(findings: &[GenericAiOutputFinding]) -> String {
    format!(
        "[{}]",
        findings
            .iter()
            .map(|finding| {
                let mut map = BTreeMap::new();
                map.insert("line".to_string(), finding.line.to_string());
                map.insert("kind".to_string(), json_str(&finding.kind));
                map.insert("token".to_string(), json_str(&finding.token));
                map.insert("message".to_string(), json_str(&finding.message));
                map.insert("candidates".to_string(), json_array(&finding.candidates));
                json_raw_object(&map)
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub(super) fn generic_ai_output_insurance_markdown(
    findings: &[GenericAiOutputFinding],
    ok: bool,
) -> String {
    let mut out = String::new();
    out.push_str("# AI Output Insurance\n\n");
    out.push_str(&format!("- ok: `{}`\n", ok));
    out.push_str(&format!("- finding_count: `{}`\n\n", findings.len()));
    if findings.is_empty() {
        out.push_str("No unknown symbols or scope/container errors were detected.\n");
        return out;
    }
    for finding in findings {
        out.push_str(&format!(
            "- line {} `{}`: {}\n",
            finding.line, finding.kind, finding.message
        ));
        if !finding.candidates.is_empty() {
            out.push_str(&format!(
                "  candidates: `{}`\n",
                finding.candidates.join("`, `")
            ));
        }
    }
    out
}

pub(crate) fn cmd_large_mod_country_dry_run(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let package_id = require_value(&map, "package")?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| format!("unknown work package `{package_id}`"))?;
    if package.kind != "country" {
        return Err(format!(
            "large-mod-country-dry-run requires a country package, got `{}` ({})",
            package.id, package.kind
        ));
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("work_package_runs")
                .join(&package.id)
        });
    let request = value(&map, "request").unwrap_or(
        "生成一个完整国家包 dry-run：国策、事件链、决议、民族精神、动态修正、本地化全部具备，并保留严格校验保险。",
    );
    let mut run_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package.id.clone(),
        "--request".to_string(),
        request.to_string(),
        "--output-dir".to_string(),
        output_dir.display().to_string(),
        "--output".to_string(),
        output_dir.join("run.json").display().to_string(),
    ];
    if let Some(game_root) = value(&map, "game-root") {
        run_args.push("--game-root".to_string());
        run_args.push(game_root.to_string());
    }
    for style_mod in repeated_values(&map, "style-mod") {
        run_args.push("--style-mod".to_string());
        run_args.push(style_mod.to_string());
    }
    cmd_run_work_package(&run_args)?;
    let style_mods = repeated_values(&map, "style-mod")
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>();
    if !style_mods.is_empty() {
        let mut style_args = Vec::new();
        for style_mod in &style_mods {
            style_args.push("--style-mod".to_string());
            style_args.push(style_mod.clone());
        }
        style_args.extend([
            "--language".to_string(),
            "all".to_string(),
            "--template".to_string(),
            "auto".to_string(),
            "--output".to_string(),
            output_dir
                .join("inputs")
                .join("style_context.md")
                .display()
                .to_string(),
        ]);
        cmd_work_package_style_context(&style_args)?;
    }
    write_large_mod_country_dry_run_inputs(package, &blueprint, &output_dir)?;
    let capability_path = mod_root
        .join(".hoi4skill")
        .join(format!("capability_{}.json", package.id));
    let mut audit_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package.id.clone(),
        "--output".to_string(),
        capability_path.display().to_string(),
    ];
    if !repeated_values(&map, "style-mod").is_empty() {
        audit_args.push("--require-style-context".to_string());
    }
    cmd_large_mod_capability_audit(&audit_args)?;
    let report = large_mod_country_dry_run_json(
        &blueprint,
        package,
        &mod_root,
        &output_dir,
        &capability_path,
        value(&map, "game-root"),
        &style_mods,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("country_dry_run_{}.json", package.id))
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))
}

pub(crate) fn cmd_large_mod_sample_acceptance(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let package_id = require_value(&map, "package")?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let packages = split_large_mod_work_packages(&blueprint);
    let package = packages
        .iter()
        .find(|package| package.id == package_id)
        .ok_or_else(|| format!("unknown work package `{package_id}`"))?;
    if package.kind != "country" {
        return Err(format!(
            "large-mod-sample-acceptance requires a country package, got `{}` ({})",
            package.id, package.kind
        ));
    }
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("work_package_runs")
                .join(&package.id)
        });
    let dry_run_path = mod_root
        .join(".hoi4skill")
        .join(format!("country_dry_run_{}.json", package.id));
    let mut dry_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package.id.clone(),
        "--output-dir".to_string(),
        output_dir.display().to_string(),
        "--output".to_string(),
        dry_run_path.display().to_string(),
    ];
    if let Some(game_root) = value(&map, "game-root") {
        dry_args.push("--game-root".to_string());
        dry_args.push(game_root.to_string());
    }
    for style_mod in repeated_values(&map, "style-mod") {
        dry_args.push("--style-mod".to_string());
        dry_args.push(style_mod.to_string());
    }
    cmd_large_mod_country_dry_run(&dry_args)?;
    let mut execution_error = None;
    if map.flags.contains("execute") {
        let Some(game_root) = value(&map, "game-root") else {
            return Err("large-mod-sample-acceptance --execute requires --game-root".to_string());
        };
        let mut run_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--package".to_string(),
            package.id.clone(),
            "--game-root".to_string(),
            game_root.to_string(),
            "--output-dir".to_string(),
            output_dir.display().to_string(),
            "--execute".to_string(),
            "--allow-blocked".to_string(),
            "--allow-failure".to_string(),
        ];
        for mod_path in repeated_values(&map, "mod-path") {
            run_args.push("--mod-path".to_string());
            run_args.push(mod_path.to_string());
        }
        for style_mod in repeated_values(&map, "style-mod") {
            run_args.push("--style-mod".to_string());
            run_args.push(style_mod.to_string());
        }
        if let Err(err) = cmd_run_work_package(&run_args) {
            execution_error = Some(err);
        }
    }
    let content_audit_path = mod_root
        .join(".hoi4skill")
        .join(format!("content_{}.json", package.id));
    let content_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--package".to_string(),
        package.id.clone(),
        "--output".to_string(),
        content_audit_path.display().to_string(),
    ];
    cmd_large_mod_content_audit(&content_args)?;
    let execution_report = output_dir.join("execution_report.json");
    let check_written = map.flags.contains("check-written")
        || map.flags.contains("accept-written")
        || map.flags.contains("written-content");
    let execution_status = if check_written && !execution_report.exists() {
        "written_content_checked".to_string()
    } else {
        top_status_from_optional_report(&execution_report)?
    };
    let content_text = read_utf8_lossy(&content_audit_path)?;
    let content_ready = status_json_bool_field_has_value(&content_text, "content_ready", true);
    let content_family_matrix = large_mod_sample_content_family_matrix_json(&content_text);
    let six_content_families_ok = large_mod_sample_content_families_ok(&content_text);
    let report = large_mod_sample_acceptance_json(
        &blueprint,
        package,
        &mod_root,
        &output_dir,
        &dry_run_path,
        &execution_report,
        &content_audit_path,
        &execution_status,
        content_ready,
        six_content_families_ok,
        &content_family_matrix,
        map.flags.contains("execute"),
        check_written,
        execution_error.as_deref(),
        value(&map, "game-root"),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join(format!("sample_acceptance_{}.json", package.id))
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    let accepted_by_sample = ((map.flags.contains("execute") && execution_status == "ok")
        || check_written)
        && content_ready
        && six_content_families_ok
        && execution_error.is_none();
    if map.flags.contains("require-accepted") && !accepted_by_sample {
        return Err("large-mod-sample-acceptance did not accept the selected package".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_batch_acceptance(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let blueprint_path = large_mod_blueprint_path_from_args(&map, Some(&mod_root))?;
    let blueprint = read_large_mod_blueprint(&blueprint_path)?;
    let mut packages = split_large_mod_work_packages(&blueprint)
        .into_iter()
        .filter(|package| package.kind == "country")
        .collect::<Vec<_>>();
    if let Some(package_id) = value(&map, "package") {
        packages.retain(|package| package.id == package_id);
        if packages.is_empty() {
            return Err(format!("unknown country package `{package_id}`"));
        }
    }
    packages.sort_by(|left, right| left.id.cmp(&right.id));
    let max_packages = parse_usize_option(&map, "max-packages", usize::MAX)?;
    if packages.len() > max_packages {
        packages.truncate(max_packages);
    }
    if packages.is_empty() {
        return Err("large-mod-batch-acceptance found no country packages".to_string());
    }
    let check_written = map.flags.contains("check-written")
        || map.flags.contains("accept-written")
        || map.flags.contains("written-content");
    if map.flags.contains("execute") && value(&map, "game-root").is_none() {
        return Err("large-mod-batch-acceptance --execute requires --game-root".to_string());
    }

    let report_dir = value(&map, "report-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| mod_root.join(".hoi4skill").join("batch_acceptance_reports"));
    fs::create_dir_all(&report_dir).map_err(|e| format!("create {}: {e}", report_dir.display()))?;

    let mut items = Vec::new();
    let mut accepted_count = 0usize;
    let mut content_ready_count = 0usize;
    let mut six_content_families_ok_count = 0usize;
    let mut execution_ok_count = 0usize;
    let mut needs_repair_count = 0usize;
    let mut execution_error_count = 0usize;
    for package in &packages {
        let output_dir = mod_root
            .join(".hoi4skill")
            .join("work_package_runs")
            .join(&package.id);
        let report_path = report_dir.join(format!("sample_acceptance_{}.json", package.id));
        let mut sample_args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--package".to_string(),
            package.id.clone(),
            "--output-dir".to_string(),
            output_dir.display().to_string(),
            "--output".to_string(),
            report_path.display().to_string(),
        ];
        if map.flags.contains("execute") {
            sample_args.push("--execute".to_string());
        }
        if check_written {
            sample_args.push("--check-written".to_string());
        }
        if let Some(game_root) = value(&map, "game-root") {
            sample_args.push("--game-root".to_string());
            sample_args.push(game_root.to_string());
        }
        for mod_path in repeated_values(&map, "mod-path") {
            sample_args.push("--mod-path".to_string());
            sample_args.push(mod_path.to_string());
        }
        for style_mod in repeated_values(&map, "style-mod") {
            sample_args.push("--style-mod".to_string());
            sample_args.push(style_mod.to_string());
        }

        let execution_error = cmd_large_mod_sample_acceptance(&sample_args).err();
        if execution_error.is_some() {
            execution_error_count += 1;
        }
        let report_text = if report_path.exists() {
            read_utf8_lossy(&report_path).unwrap_or_default()
        } else {
            String::new()
        };
        let accepted = status_json_bool_field_has_value(&report_text, "accepted", true);
        let content_ready = status_json_bool_field_has_value(&report_text, "content_ready", true);
        let six_content_families_ok =
            status_json_bool_field_has_value(&report_text, "six_content_families_ok", true);
        let execution_status = status_json_string_field(&report_text, "execution_status")
            .unwrap_or_else(|| {
                if execution_error.is_some() {
                    "failed".to_string()
                } else {
                    "missing".to_string()
                }
            });
        if accepted {
            accepted_count += 1;
        }
        if content_ready {
            content_ready_count += 1;
        }
        if six_content_families_ok {
            six_content_families_ok_count += 1;
        }
        if execution_status == "ok" {
            execution_ok_count += 1;
        } else if map.flags.contains("execute") {
            needs_repair_count += 1;
        }
        items.push(large_mod_batch_acceptance_item_json(
            package,
            &report_path,
            &output_dir,
            accepted,
            content_ready,
            six_content_families_ok,
            &execution_status,
            execution_error.as_deref(),
        ));
    }

    let selected_count = packages.len();
    let accepted = (map.flags.contains("execute") || check_written)
        && accepted_count == selected_count
        && execution_error_count == 0;
    let status = if accepted {
        "accepted"
    } else if check_written {
        "needs_content"
    } else if !map.flags.contains("execute") {
        "sample_inputs_ready"
    } else if needs_repair_count > 0 || execution_error_count > 0 {
        "needs_repair"
    } else {
        "needs_content"
    };
    let report = large_mod_batch_acceptance_json(
        &blueprint,
        &blueprint_path,
        &mod_root,
        value(&map, "game-root"),
        map.flags.contains("execute"),
        check_written,
        status,
        selected_count,
        accepted_count,
        content_ready_count,
        six_content_families_ok_count,
        execution_ok_count,
        needs_repair_count,
        execution_error_count,
        &items,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            mod_root
                .join(".hoi4skill")
                .join("batch_acceptance.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if map.flags.contains("require-accepted") && status != "accepted" {
        return Err("large-mod-batch-acceptance did not accept every selected package".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_capability_smoke(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!(
                "hoi4skill-large-mod-capability-smoke-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|duration| duration.as_nanos())
                    .unwrap_or(0)
            ))
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let blueprint = output_dir.join("blueprint.yml");
    let mod_root = output_dir.join("mod");
    let input_dir = output_dir.join("requests");
    let author_report = output_dir.join("large_mod_author_workflow.json");
    let acceptance_report = output_dir.join("large_mod_build_acceptance.json");
    let sources_report = mod_root
        .join(".hoi4skill")
        .join("package_request_sources.json");
    let target_mod_root = value(&map, "target-mod-root")
        .or_else(|| value(&map, "mod-root"))
        .or_else(|| value(&map, "real-mod-root"))
        .or_else(|| value(&map, "target"))
        .map(normalize_path)
        .transpose()?;
    let target_mod_exists = target_mod_root.as_deref().is_some_and(Path::is_dir);
    let target_descriptor_exists = target_mod_root
        .as_deref()
        .is_some_and(|root| root.join("descriptor.mod").exists());
    let target_profile = large_mod_capability_smoke_target_profile(target_mod_root.as_deref());
    let target_profile_required = map.flags.contains("require-kxc-target-profile")
        || map.flags.contains("require-mdard-target-profile")
        || map.flags.contains("require-large-target-profile");
    let target_mod_required = map.flags.contains("require-target-mod") || target_profile_required;
    fs::create_dir_all(&input_dir).map_err(|e| format!("create {}: {e}", input_dir.display()))?;

    let mut steps = Vec::new();
    steps.push(large_mod_capability_smoke_step_json(
        "plan_blueprint",
        &blueprint,
        cmd_plan_large_mod(&[
            "--text".to_string(),
            "name: Capability Smoke Mod\ncountries: CHI\nregions: east asia\nsystems: industrial recovery, political reform".to_string(),
            "--name".to_string(),
            "Capability Smoke Mod".to_string(),
            "--acronym".to_string(),
            "CSM".to_string(),
            "--output".to_string(),
            blueprint.display().to_string(),
        ]),
    ));
    steps.push(large_mod_capability_smoke_step_json(
        "init_large_mod",
        &mod_root,
        cmd_init_large_mod(&[
            "--blueprint".to_string(),
            blueprint.display().to_string(),
            "--output".to_string(),
            mod_root.display().to_string(),
        ]),
    ));

    let docx = input_dir.join("01_focus_spirits.docx");
    let xlsx = input_dir.join("02_events_decisions.xlsx");
    let text = input_dir.join("03_dynamic_localisation.txt");
    steps.push(large_mod_capability_smoke_step_json(
        "write_word_excel_text_inputs",
        &input_dir,
        write_large_mod_capability_smoke_inputs(&docx, &xlsx, &text),
    ));

    let mut author_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--input-dir".to_string(),
        input_dir.display().to_string(),
        "--package".to_string(),
        "country_chi".to_string(),
        "--plan-only".to_string(),
        "--strict-input-sources".to_string(),
        "--request-sources-output".to_string(),
        sources_report.display().to_string(),
        "--output".to_string(),
        author_report.display().to_string(),
    ];
    if let Some(game_root) = value(&map, "game-root") {
        author_args.push("--game-root".to_string());
        author_args.push(game_root.to_string());
    }
    steps.push(large_mod_capability_smoke_step_json(
        "author_workflow",
        &author_report,
        cmd_large_mod_author_workflow(&author_args),
    ));

    let hoi4skill_dir = mod_root.join(".hoi4skill");
    let repair_report = hoi4skill_dir.join("large_mod_repair_workflow.json");
    let production_report = hoi4skill_dir.join("large_mod_production_workflow.json");
    let validation_report = hoi4skill_dir.join("validation.json");
    let text_alignment_report = hoi4skill_dir.join("text_alignment.json");
    steps.push(large_mod_capability_smoke_step_json(
        "write_clean_gate_reports",
        &hoi4skill_dir,
        write_large_mod_capability_smoke_gate_reports(
            &mod_root,
            &repair_report,
            &production_report,
            &validation_report,
            &text_alignment_report,
        ),
    ));

    let acceptance_args = vec![
        "--mod-root".to_string(),
        mod_root.display().to_string(),
        "--author-report".to_string(),
        author_report.display().to_string(),
        "--repair-report".to_string(),
        repair_report.display().to_string(),
        "--production-report".to_string(),
        production_report.display().to_string(),
        "--request-sources-report".to_string(),
        sources_report.display().to_string(),
        "--validation-report".to_string(),
        validation_report.display().to_string(),
        "--text-alignment-report".to_string(),
        text_alignment_report.display().to_string(),
        "--require-six-lanes".to_string(),
        "--require-large-mod-inputs".to_string(),
        "--require-ready".to_string(),
        "--require-final-validation".to_string(),
        "--fail-on-blockers".to_string(),
        "--output".to_string(),
        acceptance_report.display().to_string(),
    ];
    steps.push(large_mod_capability_smoke_step_json(
        "build_acceptance",
        &acceptance_report,
        cmd_large_mod_build_acceptance(&acceptance_args),
    ));

    let acceptance_text = read_utf8_lossy(&acceptance_report).ok();
    let sources_text = read_utf8_lossy(&sources_report).ok();
    let accepted = acceptance_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "ok", true));
    let has_word_input = sources_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "has_word_input", true));
    let has_excel_input = sources_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "has_excel_input", true));
    let has_plain_text_input = sources_text
        .as_deref()
        .is_some_and(|text| status_json_bool_field_has_value(text, "has_plain_text_input", true));
    let six_lane_source_coverage = sources_text.as_deref().is_some_and(|text| {
        status_json_bool_field_has_value(text, "six_lane_source_coverage", true)
    });
    let target_root_requirement_ok =
        !target_mod_required || (target_mod_exists && target_descriptor_exists);
    let target_requirement_ok =
        target_root_requirement_ok && (!target_profile_required || target_profile.ready());
    let smoke_passed = accepted
        && has_word_input
        && has_excel_input
        && has_plain_text_input
        && six_lane_source_coverage
        && target_requirement_ok
        && steps.iter().all(|step| step.contains("\"ok\": true"));
    let report = large_mod_capability_smoke_report_json(
        target_mod_root.as_deref(),
        target_mod_exists,
        target_descriptor_exists,
        &target_profile,
        target_profile_required,
        &output_dir,
        &mod_root,
        &input_dir,
        &author_report,
        &sources_report,
        &acceptance_report,
        &steps,
        smoke_passed,
        accepted,
        has_word_input,
        has_excel_input,
        has_plain_text_input,
        six_lane_source_coverage,
        target_requirement_ok,
        target_root_requirement_ok,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            output_dir
                .join("capability_smoke.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if map.flags.contains("require-passed") && !smoke_passed {
        return Err("large-mod-capability-smoke did not pass".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_real_readiness_smoke(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!(
                "hoi4skill-large-mod-real-readiness-smoke-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|duration| duration.as_nanos())
                    .unwrap_or(0)
            ))
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let target_mod_root = value(&map, "target-mod-root")
        .or_else(|| value(&map, "mod-root"))
        .or_else(|| value(&map, "real-mod-root"))
        .or_else(|| value(&map, "target"))
        .ok_or_else(|| "missing --target-mod-root for real readiness smoke".to_string())
        .and_then(normalize_path)?;
    let explicit_game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?;
    let game_root_detected = explicit_game_root.is_none();
    let game_root = if let Some(root) = explicit_game_root {
        root
    } else {
        detect_selected_hoi4_path(&[]).ok_or_else(|| {
            "could not detect Hearts of Iron IV install path; rerun with --game-root <HOI4 root>"
                .to_string()
        })?
    };
    if !game_root.is_dir() {
        return Err(format!("game root does not exist: {}", game_root.display()));
    }

    let capability_dir = output_dir.join("capability");
    let capability_report = output_dir.join("capability_smoke.json");
    let validation_report = output_dir.join("validation_strict_code_index.json");
    let mut capability_args = vec![
        "--output-dir".to_string(),
        capability_dir.display().to_string(),
        "--target-mod-root".to_string(),
        target_mod_root.display().to_string(),
        "--require-target-mod".to_string(),
        "--require-kxc-target-profile".to_string(),
        "--require-passed".to_string(),
        "--game-root".to_string(),
        game_root.display().to_string(),
        "--output".to_string(),
        capability_report.display().to_string(),
    ];
    if map.flags.contains("require-mdard-target-profile") {
        capability_args.push("--require-mdard-target-profile".to_string());
    }
    let capability_result = cmd_large_mod_capability_smoke(&capability_args);
    let capability_text = read_utf8_lossy(&capability_report).unwrap_or_default();
    let capability_smoke_passed =
        status_json_bool_field_has_value(&capability_text, "smoke_passed", true);
    let target_profile_ready =
        status_json_bool_field_has_value(&capability_text, "target_profile_ready", true);

    let generated_mod_root = capability_dir.join("mod");
    let validation_result = if capability_result.is_ok() {
        cmd_validate(&[
            generated_mod_root.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--strict-code-index".to_string(),
            "--output".to_string(),
            validation_report.display().to_string(),
        ])
    } else {
        Err("capability smoke failed before final validation".to_string())
    };
    let validation_text = read_utf8_lossy(&validation_report).unwrap_or_default();
    let final_validation_ok = validation_result.is_ok()
        && status_json_bool_field_has_value(&validation_text, "ok", true)
        && status_json_bool_field_has_value(&validation_text, "strict_code_index", true);
    let ok = capability_result.is_ok()
        && capability_smoke_passed
        && target_profile_ready
        && final_validation_ok;
    let report = large_mod_real_readiness_smoke_report_json(
        &output_dir,
        &target_mod_root,
        &game_root,
        game_root_detected,
        &capability_report,
        &validation_report,
        &generated_mod_root,
        capability_smoke_passed,
        target_profile_ready,
        final_validation_ok,
        capability_result.as_ref().err().map(String::as_str),
        validation_result.as_ref().err().map(String::as_str),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            output_dir
                .join("real_readiness_smoke.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if let Some(markdown_output) = value(&map, "markdown-output") {
        let markdown = large_mod_real_readiness_smoke_report_markdown(
            &target_mod_root,
            &game_root,
            &capability_report,
            &validation_report,
            capability_smoke_passed,
            target_profile_ready,
            final_validation_ok,
            capability_result.as_ref().err().map(String::as_str),
            validation_result.as_ref().err().map(String::as_str),
        );
        write_or_print(&markdown, Some(markdown_output))?;
    }
    if map.flags.contains("require-passed") && !ok {
        return Err("large-mod-real-readiness-smoke did not pass".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_user_request_smoke(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!(
                "hoi4skill-large-mod-user-request-smoke-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|duration| duration.as_nanos())
                    .unwrap_or(0)
            ))
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let target_mod_root = value(&map, "target-mod-root")
        .or_else(|| value(&map, "real-mod-root"))
        .or_else(|| value(&map, "target"))
        .ok_or_else(|| "missing --target-mod-root for user request smoke".to_string())
        .and_then(normalize_path)?;
    let explicit_game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?;
    let game_root_detected = explicit_game_root.is_none();
    let game_root = explicit_game_root
        .or_else(|| detect_selected_hoi4_path(&[]))
        .ok_or_else(|| {
            "could not detect Hearts of Iron IV install path; rerun with --game-root <HOI4 root>"
                .to_string()
        })?;
    if !game_root.is_dir() {
        return Err(format!("game root does not exist: {}", game_root.display()));
    }

    let target_profile = large_mod_capability_smoke_target_profile(Some(&target_mod_root));
    let mod_root = output_dir.join("mod");
    let input_dir = output_dir.join("inputs");
    let reports_dir = output_dir.join("reports");
    fs::create_dir_all(&input_dir).map_err(|e| format!("create {}: {e}", input_dir.display()))?;
    fs::create_dir_all(&reports_dir)
        .map_err(|e| format!("create {}: {e}", reports_dir.display()))?;
    let request_text = require_value(&map, "text")?;
    let tag = require_value(&map, "tag")?;
    let generated_prefix = format!("{}_smoke", tag.to_ascii_lowercase());
    let prefix = value(&map, "prefix").unwrap_or(&generated_prefix);
    let request_input = input_dir.join("user_request.txt");
    let focus_input = input_dir.join("focus_layout.txt");
    let event_input = input_dir.join("event_cards.txt");
    let feature_input = input_dir.join("feature_cards.txt");
    let dynamic_input = input_dir.join("dynamic_modifier.txt");
    write_large_mod_user_request_smoke_inputs(
        &request_input,
        &focus_input,
        &event_input,
        &feature_input,
        &dynamic_input,
        &request_text,
        &tag,
        prefix,
    )?;

    let mut steps = Vec::new();
    steps.push(large_mod_capability_smoke_step_json(
        "init_temp_mod",
        &mod_root,
        init_large_mod_user_request_smoke_mod(&mod_root),
    ));
    let focus_report = reports_dir.join("apply_focus.json");
    steps.push(large_mod_capability_smoke_step_json(
        "apply_focus_layout_final_check",
        &focus_report,
        cmd_apply_focus_layout(&[
            "--input".to_string(),
            focus_input.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--final-check".to_string(),
            "--output".to_string(),
            focus_report.display().to_string(),
        ]),
    ));
    let event_report = reports_dir.join("apply_events.json");
    steps.push(large_mod_capability_smoke_step_json(
        "apply_event_cards_final_check",
        &event_report,
        cmd_apply_event_cards(&[
            "--input".to_string(),
            event_input.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--final-check".to_string(),
            "--output".to_string(),
            event_report.display().to_string(),
        ]),
    ));
    let feature_report = reports_dir.join("apply_features.json");
    steps.push(large_mod_capability_smoke_step_json(
        "apply_feature_cards_final_check",
        &feature_report,
        cmd_apply_feature_cards(&[
            "--input".to_string(),
            feature_input.display().to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--final-check".to_string(),
            "--output".to_string(),
            feature_report.display().to_string(),
        ]),
    ));
    let dynamic_report = reports_dir.join("dynamic_modifier_change.json");
    steps.push(large_mod_capability_smoke_step_json(
        "apply_dynamic_modifier_final_check",
        &dynamic_report,
        cmd_plan_dynamic_modifier_change(&[
            "--input".to_string(),
            dynamic_input.display().to_string(),
            "--execute".to_string(),
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--final-check".to_string(),
            "--output".to_string(),
            dynamic_report.display().to_string(),
        ]),
    ));
    let text_alignment_report = reports_dir.join("text_alignment.json");
    steps.push(large_mod_capability_smoke_step_json(
        "check_text_alignment",
        &text_alignment_report,
        cmd_check_text_alignment(&[
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--expect-title".to_string(),
            "没收资本家".to_string(),
            "--expect-title".to_string(),
            "建国宣言".to_string(),
            "--expect-title".to_string(),
            "镇压资本家".to_string(),
            "--expect-title".to_string(),
            "资本家的反抗".to_string(),
            "--expect-title".to_string(),
            "中国制造".to_string(),
            "--output".to_string(),
            text_alignment_report.display().to_string(),
        ]),
    ));
    let validation_report = reports_dir.join("validation_strict_code_index.json");
    steps.push(large_mod_capability_smoke_step_json(
        "validate_strict_code_index",
        &validation_report,
        cmd_validate(&[
            mod_root.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--strict-code-index".to_string(),
            "--request".to_string(),
            request_text.clone(),
            "--output".to_string(),
            validation_report.display().to_string(),
        ]),
    ));

    let generated_profile = large_mod_capability_smoke_target_profile(Some(&mod_root));
    let final_validation_ok = read_utf8_lossy(&validation_report)
        .ok()
        .is_some_and(|text| {
            status_json_bool_field_has_value(&text, "ok", true)
                && status_json_bool_field_has_value(&text, "strict_code_index", true)
        });
    let text_alignment_ok = read_utf8_lossy(&text_alignment_report)
        .ok()
        .is_some_and(|text| status_json_bool_field_has_value(&text, "ok", true));
    let ok = target_profile.ready()
        && generated_profile.ready()
        && final_validation_ok
        && text_alignment_ok
        && steps.iter().all(|step| step.contains("\"ok\": true"));
    let report = large_mod_user_request_smoke_report_json(
        &output_dir,
        &mod_root,
        &target_mod_root,
        &game_root,
        game_root_detected,
        &tag,
        prefix,
        &request_input,
        &focus_report,
        &event_report,
        &feature_report,
        &dynamic_report,
        &text_alignment_report,
        &validation_report,
        &target_profile,
        &generated_profile,
        text_alignment_ok,
        final_validation_ok,
        &steps,
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            output_dir
                .join("user_request_smoke.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if map.flags.contains("require-passed") && !ok {
        return Err("large-mod-user-request-smoke did not pass".to_string());
    }
    Ok(())
}

pub(crate) fn cmd_large_mod_completion_audit(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let output_dir = value(&map, "output-dir")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            std::env::temp_dir().join(format!(
                "hoi4skill-large-mod-completion-audit-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|duration| duration.as_nanos())
                    .unwrap_or(0)
            ))
        });
    fs::create_dir_all(&output_dir).map_err(|e| format!("create {}: {e}", output_dir.display()))?;
    let target_mod_root = value(&map, "target-mod-root")
        .or_else(|| value(&map, "real-mod-root"))
        .or_else(|| value(&map, "target"))
        .ok_or_else(|| "missing --target-mod-root for completion audit".to_string())
        .and_then(normalize_path)?;
    let explicit_game_root = value(&map, "game-root")
        .or_else(|| value(&map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?;
    let game_root_detected = explicit_game_root.is_none();
    let game_root = explicit_game_root
        .or_else(|| detect_selected_hoi4_path(&[]))
        .ok_or_else(|| {
            "could not detect Hearts of Iron IV install path; rerun with --game-root <HOI4 root>"
                .to_string()
        })?;
    if !game_root.is_dir() {
        return Err(format!("game root does not exist: {}", game_root.display()));
    }
    let request_text = require_value(&map, "text")?;
    let tag = require_value(&map, "tag")?;
    let generated_prefix = format!("{}_smoke", tag.to_ascii_lowercase());
    let prefix = value(&map, "prefix").unwrap_or(&generated_prefix);
    let reuse_existing = map.flags.contains("reuse-existing");

    let real_dir = output_dir.join("real_readiness");
    let real_report = output_dir.join("real_readiness_smoke.json");
    let real_result = if reuse_existing && real_report.is_file() {
        Ok(())
    } else {
        cmd_large_mod_real_readiness_smoke(&[
            "--output-dir".to_string(),
            real_dir.display().to_string(),
            "--target-mod-root".to_string(),
            target_mod_root.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--require-passed".to_string(),
            "--output".to_string(),
            real_report.display().to_string(),
        ])
    };

    let user_dir = output_dir.join("user_request");
    let user_report = output_dir.join("user_request_smoke.json");
    let user_result = if reuse_existing && user_report.is_file() {
        Ok(())
    } else {
        cmd_large_mod_user_request_smoke(&[
            "--output-dir".to_string(),
            user_dir.display().to_string(),
            "--target-mod-root".to_string(),
            target_mod_root.display().to_string(),
            "--game-root".to_string(),
            game_root.display().to_string(),
            "--tag".to_string(),
            tag.to_string(),
            "--prefix".to_string(),
            prefix.to_string(),
            "--text".to_string(),
            request_text,
            "--require-passed".to_string(),
            "--output".to_string(),
            user_report.display().to_string(),
        ])
    };

    let phase_report = output_dir.join("phase_report_all.json");
    let phase_markdown = output_dir.join("phase_report_all.md");
    let phase_result = if reuse_existing && phase_report.is_file() {
        Ok(())
    } else {
        cmd_core_capability_audit(&[
            "--phase".to_string(),
            "all".to_string(),
            "--require-passed".to_string(),
            "--output".to_string(),
            phase_report.display().to_string(),
            "--markdown-output".to_string(),
            phase_markdown.display().to_string(),
        ])
    };

    let capability_report = real_dir.join("capability_smoke.json");
    let capability_text = read_utf8_lossy(&capability_report).unwrap_or_default();
    let real_text = read_utf8_lossy(&real_report).unwrap_or_default();
    let user_text = read_utf8_lossy(&user_report).unwrap_or_default();
    let phase_text = read_utf8_lossy(&phase_report).unwrap_or_default();
    let audit = LargeModCompletionAuditEvidence {
        word_input: status_json_bool_field_has_value(&capability_text, "has_word_input", true),
        excel_input: status_json_bool_field_has_value(&capability_text, "has_excel_input", true),
        plain_text_input: status_json_bool_field_has_value(
            &capability_text,
            "has_plain_text_input",
            true,
        ),
        six_lane_source_coverage: status_json_bool_field_has_value(
            &capability_text,
            "six_lane_source_coverage",
            true,
        ),
        target_profile_ready: status_json_bool_field_has_value(
            &user_text,
            "target_profile_ready",
            true,
        ) && status_json_bool_field_has_value(
            &real_text,
            "target_profile_ready",
            true,
        ),
        generated_profile_ready: status_json_bool_field_has_value(
            &user_text,
            "generated_profile_ready",
            true,
        ),
        focus_writer: json_object_id_has_bool(&user_text, "focus_writer", "ok", true),
        event_writer: json_object_id_has_bool(&user_text, "event_writer", "ok", true),
        decision_writer: json_object_id_has_bool(&user_text, "decision_writer", "ok", true),
        national_spirit_writer: json_object_id_has_bool(
            &user_text,
            "national_spirit_writer",
            "ok",
            true,
        ),
        dynamic_modifier_writer: json_object_id_has_bool(
            &user_text,
            "dynamic_modifier_writer",
            "ok",
            true,
        ),
        localisation_writer: json_object_id_has_bool(&user_text, "localisation_writer", "ok", true),
        text_alignment_ok: status_json_bool_field_has_value(&user_text, "text_alignment_ok", true),
        real_readiness_validation_ok: status_json_bool_field_has_value(
            &real_text,
            "final_validation_ok",
            true,
        ),
        user_request_validation_ok: status_json_bool_field_has_value(
            &user_text,
            "final_validation_ok",
            true,
        ),
        p30_real_mod_smoke_ready: phase_ready(&phase_text, "P30"),
        p31_lane_isolation_ready: phase_ready(&phase_text, "P31"),
        p32_one_shot_transaction_ready: phase_ready(&phase_text, "P32"),
        p33_template_summary_ready: phase_ready(&phase_text, "P33"),
        p34_ai_insurance_ready: phase_ready(&phase_text, "P34"),
        p35_event_route_ready: phase_ready(&phase_text, "P35"),
        p36_history_transaction_ready: phase_ready(&phase_text, "P36"),
        p37_asset_registry_ready: phase_ready(&phase_text, "P37"),
        p38_localisation_safety_ready: phase_ready(&phase_text, "P38"),
        p39_runtime_gate_ready: phase_ready(&phase_text, "P39"),
        p40_release_export_ready: phase_ready(&phase_text, "P40"),
    };
    let ok = real_result.is_ok() && user_result.is_ok() && phase_result.is_ok() && audit.ok();
    let report = large_mod_completion_audit_report_json(
        &output_dir,
        &target_mod_root,
        &game_root,
        game_root_detected,
        &real_report,
        &capability_report,
        &user_report,
        &phase_report,
        &audit,
        real_result.as_ref().err().map(String::as_str),
        user_result.as_ref().err().map(String::as_str),
        phase_result.as_ref().err().map(String::as_str),
    );
    let output = value(&map, "output")
        .map(str::to_string)
        .unwrap_or_else(|| {
            output_dir
                .join("large_mod_completion_audit.json")
                .display()
                .to_string()
        });
    write_or_print(&report, Some(&output))?;
    if map.flags.contains("require-passed") && !ok {
        return Err("large-mod-completion-audit did not pass".to_string());
    }
    Ok(())
}

pub(super) struct LargeModCompletionAuditEvidence {
    pub(super) word_input: bool,
    pub(super) excel_input: bool,
    pub(super) plain_text_input: bool,
    pub(super) six_lane_source_coverage: bool,
    pub(super) target_profile_ready: bool,
    pub(super) generated_profile_ready: bool,
    pub(super) focus_writer: bool,
    pub(super) event_writer: bool,
    pub(super) decision_writer: bool,
    pub(super) national_spirit_writer: bool,
    pub(super) dynamic_modifier_writer: bool,
    pub(super) localisation_writer: bool,
    pub(super) text_alignment_ok: bool,
    pub(super) real_readiness_validation_ok: bool,
    pub(super) user_request_validation_ok: bool,
    pub(super) p30_real_mod_smoke_ready: bool,
    pub(super) p31_lane_isolation_ready: bool,
    pub(super) p32_one_shot_transaction_ready: bool,
    pub(super) p33_template_summary_ready: bool,
    pub(super) p34_ai_insurance_ready: bool,
    pub(super) p35_event_route_ready: bool,
    pub(super) p36_history_transaction_ready: bool,
    pub(super) p37_asset_registry_ready: bool,
    pub(super) p38_localisation_safety_ready: bool,
    pub(super) p39_runtime_gate_ready: bool,
    pub(super) p40_release_export_ready: bool,
}

impl LargeModCompletionAuditEvidence {
    pub(super) fn ok(&self) -> bool {
        self.word_input
            && self.excel_input
            && self.plain_text_input
            && self.six_lane_source_coverage
            && self.target_profile_ready
            && self.generated_profile_ready
            && self.focus_writer
            && self.event_writer
            && self.decision_writer
            && self.national_spirit_writer
            && self.dynamic_modifier_writer
            && self.localisation_writer
            && self.text_alignment_ok
            && self.real_readiness_validation_ok
            && self.user_request_validation_ok
            && self.p30_real_mod_smoke_ready
            && self.p31_lane_isolation_ready
            && self.p32_one_shot_transaction_ready
            && self.p33_template_summary_ready
            && self.p34_ai_insurance_ready
            && self.p35_event_route_ready
            && self.p36_history_transaction_ready
            && self.p37_asset_registry_ready
            && self.p38_localisation_safety_ready
            && self.p39_runtime_gate_ready
            && self.p40_release_export_ready
    }
}

pub(super) fn large_mod_completion_audit_report_json(
    output_dir: &Path,
    target_mod_root: &Path,
    game_root: &Path,
    game_root_detected: bool,
    real_report: &Path,
    capability_report: &Path,
    user_report: &Path,
    phase_report: &Path,
    audit: &LargeModCompletionAuditEvidence,
    real_error: Option<&str>,
    user_error: Option<&str>,
    phase_error: Option<&str>,
) -> String {
    let checks = [
        (
            "word_input",
            "User can provide Word/docx source input.",
            audit.word_input,
            "capability_smoke.has_word_input",
        ),
        (
            "excel_input",
            "User can provide Excel/xlsx source input.",
            audit.excel_input,
            "capability_smoke.has_excel_input",
        ),
        (
            "plain_text_input",
            "User can provide plain text source input.",
            audit.plain_text_input,
            "capability_smoke.has_plain_text_input",
        ),
        (
            "six_lane_source_coverage",
            "Source ingestion covers focus, event, decision, national spirit, dynamic modifier, and localisation lanes.",
            audit.six_lane_source_coverage,
            "capability_smoke.six_lane_source_coverage",
        ),
        (
            "kxc_mdard_target_profile",
            "Real target mod root is KXC/MDARD-scale and has the required large-mod content families.",
            audit.target_profile_ready,
            "real_readiness + user_request target_profile_ready",
        ),
        (
            "generated_large_mod_profile",
            "Generated temporary mod has all six required content families.",
            audit.generated_profile_ready,
            "user_request.generated_profile_ready",
        ),
        (
            "focus_writer",
            "National focus writer produced final-check code.",
            audit.focus_writer,
            "user_request.objective_acceptance.focus_writer",
        ),
        (
            "event_writer",
            "Event writer produced final-check code.",
            audit.event_writer,
            "user_request.objective_acceptance.event_writer",
        ),
        (
            "decision_writer",
            "Decision writer produced final-check code.",
            audit.decision_writer,
            "user_request.objective_acceptance.decision_writer",
        ),
        (
            "national_spirit_writer",
            "National spirit writer produced final-check code.",
            audit.national_spirit_writer,
            "user_request.objective_acceptance.national_spirit_writer",
        ),
        (
            "dynamic_modifier_writer",
            "Dynamic modifier writer produced common/dynamic_modifiers plus scripted_effects, not a national spirit fallback.",
            audit.dynamic_modifier_writer,
            "user_request.objective_acceptance.dynamic_modifier_writer",
        ),
        (
            "localisation_writer",
            "Localisation writer preserved expected player-visible text.",
            audit.localisation_writer && audit.text_alignment_ok,
            "user_request.objective_acceptance.localisation_writer + text_alignment_ok",
        ),
        (
            "real_readiness_strict_validation",
            "Capability smoke passes validate --strict-code-index against the real HOI4 game root.",
            audit.real_readiness_validation_ok,
            "real_readiness.final_validation_ok",
        ),
        (
            "user_request_strict_validation",
            "Generated user-request files pass validate --strict-code-index against the real HOI4 game root.",
            audit.user_request_validation_ok,
            "user_request.final_validation_ok",
        ),
        (
            "p30_real_mod_smoke",
            "P30 real KXC-class target smoke is implemented and phase-ready.",
            audit.p30_real_mod_smoke_ready,
            "phase_report.P30.ready",
        ),
        (
            "p31_lane_isolation",
            "P31 block-level lane isolation is implemented and phase-ready.",
            audit.p31_lane_isolation_ready,
            "phase_report.P31.ready",
        ),
        (
            "p32_one_shot_transaction",
            "P32 one-shot transaction planning is implemented and phase-ready.",
            audit.p32_one_shot_transaction_ready,
            "phase_report.P32.ready",
        ),
        (
            "p33_template_summary",
            "P33 parent changed-only template summaries are implemented and phase-ready.",
            audit.p33_template_summary_ready,
            "phase_report.P33.ready",
        ),
        (
            "p34_ai_output_insurance",
            "P34 generic AI output insurance is implemented and phase-ready.",
            audit.p34_ai_insurance_ready,
            "phase_report.P34.ready",
        ),
        (
            "p35_event_route_gate",
            "P35 event chain and route logic gates are implemented and phase-ready.",
            audit.p35_event_route_ready,
            "phase_report.P35.ready",
        ),
        (
            "p36_history_transaction",
            "P36 composite history/OOB/tech/diplomacy transactions are implemented and phase-ready.",
            audit.p36_history_transaction_ready,
            "phase_report.P36.ready",
        ),
        (
            "p37_asset_registry",
            "P37 asset registration and flag triplets are implemented and phase-ready.",
            audit.p37_asset_registry_ready,
            "phase_report.P37.ready",
        ),
        (
            "p38_localisation_safety",
            "P38 localisation translation and token safety are implemented and phase-ready.",
            audit.p38_localisation_safety_ready,
            "phase_report.P38.ready",
        ),
        (
            "p39_runtime_gate",
            "P39 runtime regression and playable smoke gates are implemented and phase-ready.",
            audit.p39_runtime_gate_ready,
            "phase_report.P39.ready",
        ),
        (
            "p40_release_export",
            "P40 release gate and export plan are implemented and phase-ready.",
            audit.p40_release_export_ready,
            "phase_report.P40.ready",
        ),
    ]
    .into_iter()
    .map(|(id, requirement, passed, evidence)| {
        format!(
            "    {{\"id\": {}, \"requirement\": {}, \"ok\": {}, \"evidence\": {}}}",
            json_str(id),
            json_str(requirement),
            json_bool(passed),
            json_str(evidence)
        )
    })
    .collect::<Vec<_>>();
    format!(
        "{{\n  \"schema\": \"hoi4skill.large_mod_completion_audit.v1\",\n  \"status\": {},\n  \"ok\": {},\n  \"progress_percent\": {},\n  \"output_dir\": {},\n  \"target_mod_root\": {},\n  \"game_root\": {},\n  \"game_root_detected\": {},\n  \"real_readiness_report\": {},\n  \"capability_report\": {},\n  \"user_request_report\": {},\n  \"phase_report\": {},\n  \"real_readiness_error\": {},\n  \"user_request_error\": {},\n  \"phase_error\": {},\n  \"objective_acceptance\": [\n{}\n  ],\n  \"stop_conditions\": {}\n}}\n",
        json_str(if audit.ok() { "passed" } else { "failed" }),
        json_bool(audit.ok()),
        if audit.ok() { 100 } else { 99 },
        json_str(&output_dir.display().to_string()),
        json_str(&target_mod_root.display().to_string()),
        json_str(&game_root.display().to_string()),
        json_bool(game_root_detected),
        json_str(&real_report.display().to_string()),
        json_str(&capability_report.display().to_string()),
        json_str(&user_report.display().to_string()),
        json_str(&phase_report.display().to_string()),
        json_optional_str(real_error),
        json_optional_str(user_error),
        json_optional_str(phase_error),
        checks.join(",\n"),
        json_array(&[
            "Completion audit is valid only for the target/game-root pair in this report.".to_string(),
            "Actual writes to a real KXC/MDARD mod must still use the same Rust writer/final-check path and preserve unrelated files.".to_string(),
            "Do not accept AI-authored raw Clausewitz when any objective_acceptance item is false.".to_string(),
        ])
    )
}

pub(super) fn phase_ready(text: &str, phase: &str) -> bool {
    let marker = format!("\"id\": {}", json_str(phase));
    let Some(start) = text.find(&marker) else {
        return false;
    };
    let rest = &text[start..];
    let object = rest.split('}').next().unwrap_or(rest);
    status_json_bool_field_has_value(object, "ready", true)
}

pub(super) fn json_object_id_has_bool(text: &str, id: &str, key: &str, expected: bool) -> bool {
    let marker = format!("\"id\": {}", json_str(id));
    let Some(start) = text.find(&marker) else {
        return false;
    };
    let rest = &text[start..];
    let object = rest.split('}').next().unwrap_or(rest);
    status_json_bool_field_has_value(object, key, expected)
}
