use crate::*;

pub(crate) fn cmd_resolve_country_tag(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = one_sentence_input_text(&map)?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let dependency_mods = dependency_mod_roots(&map)?;
    let game_index = build_country_tag_index_with_mod_paths(&game_root, &dependency_mods)?;
    let inferred = infer_country_from_sources(&text, &generate_mod_source_roots(&map)?)?
        .or_else(|| infer_country_from_text(&text));
    let resolution = resolve_country_tag(
        &text,
        value(&map, "tag"),
        inferred,
        Some(&game_index),
        map.flags.contains("allow-new-tag"),
    )?;
    write_or_print(
        &country_tag_resolution_json(&text, &resolution),
        value(&map, "output"),
    )
}

pub(crate) fn cmd_run_workflow(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("mod");
    let sheet = value(&map, "sheet");
    let tree_id = value(&map, "tree-id");
    let dry_run = map.flags.contains("dry-run") || mod_root.is_none();
    let dependency_mods = dependency_mod_roots(&map)?;
    let game_index = value(&map, "game-root")
        .map(normalize_path)
        .transpose()?
        .map(|path| build_game_index_with_mod_paths(&path, &dependency_mods))
        .transpose()?;
    if game_index.is_none() && !dependency_mods.is_empty() {
        return Err(EngineError::Analysis(
            "--mod-path requires --game-root during workflow generation".to_string(),
        ));
    }
    let validation_options = validation_options_from_args(&map);
    let mut workflow_input = workflow_input_from_path(&input, sheet, tag, prefix)?;
    append_explicit_request(&mut workflow_input, value(&map, "request"));
    enforce_tag_request_contract(&map, tag, game_index.as_ref())?;
    let json = run_workflow_json_with_focus_layout_options(
        &workflow_input.text,
        workflow_input.focus_layout.as_ref(),
        mod_root.as_deref(),
        tag,
        prefix,
        tree_id,
        dry_run,
        game_index.as_ref(),
        validation_options,
    )?;
    write_or_print(&json, value(&map, "output"))
}

pub(crate) fn workflow_input_from_path(
    input: &Path,
    sheet: Option<&str>,
    tag: &str,
    prefix: &str,
) -> EngineResult<WorkflowInput> {
    let extension = input
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    if matches!(extension.as_str(), "xlsx" | "xls" | "xlsm" | "xlsb" | "ods") {
        let markdown = render_focus_excel_markdown(input, sheet, tag, prefix)?;
        let text = format!(
            "{markdown}\n\n## Immutable Excel Import Contract\n\n\
- Every imported focus title is a literal value. Do not rename, paraphrase, split, merge, add, or remove focuses.\n\
- Preserve worksheet rows, columns, blank-column spacing, and explicit mutual-exclusion markers.\n\
- Do not reconstruct coordinates from prose. Apply the structured focus layout supplied by the workflow.\n\
- All non-opening focuses are anchored to the opening focus with relative offsets. Never combine parent-relative anchors with absolute worksheet x/y coordinates.\n"
        );
        let focus_layout = read_focus_excel_layout(input, sheet, tag, prefix)?;
        return Ok(WorkflowInput {
            text,
            focus_layout: Some(focus_layout),
        });
    }
    let text = read_text_document(input)?;
    Ok(WorkflowInput {
        text: normalise_single_work_package_request_text(&text, None),
        focus_layout: None,
    })
}

pub(crate) fn cmd_generate_mod(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = one_sentence_input_text(&map)?;
    let source_roots = generate_mod_source_roots(&map)?;
    let explicit_source_roots = generate_mod_explicit_source_roots(&map)?;
    let country = if let Some(country) = infer_country_from_sources(&text, &explicit_source_roots)?
    {
        Some(country)
    } else if let Some(country) = infer_country_from_sources(&text, &source_roots)? {
        Some(country)
    } else {
        infer_country_from_text(&text)
    };
    let dependency_mods = dependency_mod_roots(&map)?;
    let game_index = value(&map, "game-root")
        .map(normalize_path)
        .transpose()?
        .map(|path| build_game_index_with_mod_paths(&path, &dependency_mods))
        .transpose()?;
    if game_index.is_none() && !dependency_mods.is_empty() {
        return Err(EngineError::Analysis(
            "--mod-path requires --game-root during one-sentence mod generation".to_string(),
        ));
    }
    let validation_options = validation_options_from_args(&map);
    if validation_options.strict_code_index && game_index.is_none() {
        return Err(EngineError::Analysis(
            "strict generate-mod requires --game-root before accepting generated files".to_string(),
        ));
    }
    let resolution = resolve_country_tag(
        &text,
        value(&map, "tag"),
        country.clone(),
        game_index.as_ref(),
        map.flags.contains("allow-new-tag"),
    )?;
    let tag = resolution.tag;
    let title = infer_one_sentence_title(&text);
    let prefix = value(&map, "prefix")
        .map(|value| sanitize_identifier_part(value, "mod"))
        .unwrap_or_else(|| infer_one_sentence_prefix(&tag, &title));
    let name = value(&map, "name")
        .map(str::to_string)
        .unwrap_or_else(|| infer_one_sentence_mod_name(country.as_ref(), &title));
    let output = value(&map, "output")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join(format!("{}_mod", sanitize_identifier_part(&prefix, "mod")))
        });
    let tags = value(&map, "tags").unwrap_or("Alternative History");
    let version = value(&map, "version").unwrap_or("0.1.0");
    let supported_version = value(&map, "supported-version").unwrap_or("*");
    let dry_run = map.flags.contains("dry-run");
    let launcher_file = map.flags.contains("launcher-file");
    let request = GenerateModRequest {
        text: &text,
        mod_root: &output,
        name: &name,
        tag: &tag,
        prefix: &prefix,
        tags,
        version,
        supported_version,
        launcher_file,
        dry_run,
        country_source: Some(&resolution.source),
        game_index: game_index.as_ref(),
        validation_options,
    };
    let json = generate_mod_json(&request)?;
    write_or_print(&json, value(&map, "report"))
}

pub(crate) fn enforce_tag_request_contract(
    map: &ArgMap,
    tag: &str,
    game_index: Option<&GameIndex>,
) -> EngineResult<()> {
    let Some(request) = value(map, "request") else {
        return Ok(());
    };
    let inferred = if let Some(index) = game_index {
        infer_country_from_sources(request, &index.indexed_roots)?
            .or_else(|| infer_country_from_text(request))
    } else {
        infer_country_from_text(request)
    };
    resolve_country_tag(
        request,
        Some(tag),
        inferred,
        game_index,
        map.flags.contains("allow-new-tag"),
    )
    .map(|_| ())
}

pub(crate) fn one_sentence_input_text(map: &ArgMap) -> EngineResult<String> {
    if let Some(text) = value(map, "text").or_else(|| value(map, "sentence")) {
        return Ok(text.trim().to_string());
    }
    if let Some(input) = value(map, "input") {
        return read_text_document(&normalize_path(input)?);
    }
    let text = map.positionals.join(" ");
    if text.trim().is_empty() {
        Err(EngineError::Analysis(
            "missing --text, --input, or positional sentence".to_string(),
        ))
    } else {
        Ok(text.trim().to_string())
    }
}

pub(crate) fn generate_mod_source_roots(map: &ArgMap) -> EngineResult<Vec<PathBuf>> {
    let mut roots = Vec::new();

    for raw in repeated_values(map, "game-root") {
        for path in split_path_option(raw) {
            roots.push(normalize_path(path)?);
        }
    }

    roots.extend(generate_mod_explicit_source_roots(map)?);
    Ok(dedupe_paths(roots))
}

pub(crate) fn generate_mod_explicit_source_roots(map: &ArgMap) -> EngineResult<Vec<PathBuf>> {
    let mut roots = Vec::new();
    for key in ["source-root", "source-mod", "source-mod-root"] {
        for raw in repeated_values(map, key) {
            for path in split_path_option(raw) {
                let path = normalize_path(path)?;
                roots.push(resolve_mod_root(&path)?.root);
            }
        }
    }

    roots.extend(dependency_mod_roots(map)?);
    Ok(dedupe_paths(roots))
}

pub(crate) fn cmd_country_localisation_template(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let tag = require_value(&map, "tag")?;
    let name = require_value(&map, "name")?;
    let default_prefix = tag.to_ascii_lowercase();
    let prefix = value(&map, "prefix").unwrap_or(&default_prefix);
    let template = country_localisation_template(&map, &tag, &name, prefix);
    write_or_print(&template, value(&map, "output"))
}

pub(crate) fn country_localisation_template(
    map: &ArgMap,
    tag: &str,
    name: &str,
    prefix: &str,
) -> String {
    let tag = sanitize_identifier_part(tag, "TAG").to_ascii_uppercase();
    let prefix = sanitize_identifier_part(prefix, "mod");
    let def_name = value(map, "def").unwrap_or(name);
    let adjective = value(map, "adj").unwrap_or(name);
    let cosmetic_id = value(map, "cosmetic-id")
        .map(|value| sanitize_identifier_part(value, "cosmetic"))
        .unwrap_or_else(|| format!("{}_{}_cosmetic", tag, prefix));
    let cosmetic_name = value(map, "cosmetic-name").unwrap_or(name);
    let cosmetic_def = value(map, "cosmetic-def").unwrap_or(cosmetic_name);
    let cosmetic_adj = value(map, "cosmetic-adj").unwrap_or(adjective);

    let focuses = localisation_item_specs(map, &["focus", "focus-id"]);
    let ideas = localisation_item_specs(map, &["idea", "idea-id"])
        .into_iter()
        .map(|(id, title)| (ensure_idea_localisation_key_suffix(&id), title))
        .collect::<Vec<_>>();
    let decisions = localisation_item_specs(map, &["decision", "decision-id"]);
    let events = localisation_item_specs(map, &["event", "event-id"]);
    let technologies = localisation_item_specs(map, &["tech", "tech-id", "technology"]);
    let gui = localisation_item_specs(map, &["gui", "gui-key"]);

    let mut out = String::new();
    out.push('\u{feff}');
    out.push_str("l_simp_chinese:\n");
    out.push_str("  # ===== 国家 tag / 国家名 =====\n");
    out.push_str(&format!("  {tag}:0 \"{}\"\n", localisation_value(name)));
    out.push_str(&format!(
        "  {tag}_DEF:0 \"{}\"\n",
        localisation_value(def_name)
    ));
    out.push_str(&format!(
        "  {tag}_ADJ:0 \"{}\"\n",
        localisation_value(adjective)
    ));
    out.push_str("\n  # ===== 国家 cosmetic 名 =====\n");
    out.push_str(&format!(
        "  {cosmetic_id}:0 \"{}\"\n",
        localisation_value(cosmetic_name)
    ));
    out.push_str(&format!(
        "  {cosmetic_id}_DEF:0 \"{}\"\n",
        localisation_value(cosmetic_def)
    ));
    out.push_str(&format!(
        "  {cosmetic_id}_ADJ:0 \"{}\"\n",
        localisation_value(cosmetic_adj)
    ));

    out.push_str("\n  # ===== 国策树 =====\n");
    out.push_str(&format!(
        "  {prefix}_{tag}_focus_tree:0 \"{}国策树\"\n",
        localisation_value(name)
    ));
    push_localisation_title_desc_section(&mut out, &focuses, "focus");

    out.push_str("\n  # ===== 民族精神 =====\n");
    push_localisation_title_desc_section(&mut out, &ideas, "idea");

    out.push_str("\n  # ===== 决议 =====\n");
    push_localisation_title_desc_section(&mut out, &decisions, "decision");

    out.push_str("\n  # ===== 事件 =====\n");
    if events.is_empty() {
        out.push_str("  # TODO: event id example: namespace.1.t / namespace.1.d / namespace.1.a\n");
    } else {
        for (id, title) in events {
            out.push_str(&format!("  {id}.t:0 \"{}\"\n", localisation_value(&title)));
            out.push_str(&format!(
                "  {id}.d:0 \"{}\"\n",
                localisation_value(&format!("{title}。"))
            ));
            out.push_str(&format!("  {id}.a:0 \"好的。\"\n"));
        }
    }

    out.push_str("\n  # ===== 独有特殊科技 =====\n");
    push_localisation_title_desc_section(&mut out, &technologies, "technology");

    out.push_str("\n  # ===== 特殊 GUI =====\n");
    if gui.is_empty() {
        out.push_str("  # TODO: GUI_KEY:0 \"界面文本\"\n");
    } else {
        for (key, title) in gui {
            out.push_str(&format!("  {key}:0 \"{}\"\n", localisation_value(&title)));
        }
    }
    out
}

pub(crate) fn localisation_item_specs(map: &ArgMap, keys: &[&str]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for key in keys {
        for raw in repeated_values(map, key) {
            out.push(localisation_item_spec(raw));
        }
    }
    out
}
