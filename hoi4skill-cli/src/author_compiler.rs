use crate::*;

pub(crate) fn cmd_author_compiler_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let target_root = resolve_mod_root(&mod_root)?.root;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let parent_roots = repeated_values(&map, "mod-path")
        .into_iter()
        .map(|path| resolve_mod_root(&normalize_path(path)?).map(|resolved| resolved.root))
        .collect::<hoi4skill_core::EngineResult<Vec<_>>>()?;

    let input = author_compiler_input(&map)?;
    let plan = plan_author_input(&input);
    let mut blockers = Vec::new();
    if !target_root.is_dir() {
        blockers.push(format!(
            "mod root `{}` does not exist",
            target_root.display()
        ));
    }
    if !game_root.is_dir() {
        blockers.push(format!(
            "game root `{}` does not exist",
            game_root.display()
        ));
    }
    for item in &input.source_items {
        if item.kind == "image_asset" {
            let path = PathBuf::from(&item.reference);
            if !path.is_file() {
                blockers.push(format!("image asset `{}` does not exist", item.reference));
            }
        }
    }
    blockers.extend(plan.blockers);
    let ok = blockers.is_empty();
    let report = author_compiler_json(
        ok,
        &target_root,
        &game_root,
        &parent_roots,
        &input,
        &plan.lanes,
        &plan.changed_files,
        &plan.questions,
        &blockers,
    );
    write_or_print(&report, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

fn author_compiler_input(map: &ArgMap) -> EngineResult<AuthorCompilerInput> {
    let mut source_items = Vec::new();
    let mut text_parts = Vec::new();
    if let Some(text) = value(map, "text").or_else(|| value(map, "request")) {
        source_items.push(AuthorCompilerSourceItem {
            kind: "plain_text".to_string(),
            reference: "inline_text".to_string(),
            locator: "inline_text".to_string(),
            lane_hint: "auto".to_string(),
        });
        text_parts.push(text.to_string());
    }

    let input_values = repeated_values(map, "input")
        .into_iter()
        .chain(repeated_values(map, "file"))
        .collect::<Vec<_>>();
    for input_value in input_values {
        let input = normalize_path(input_value)?;
        let source_kind = author_compiler_source_kind(&input);
        let text = read_text_document(&input)?;
        source_items.push(AuthorCompilerSourceItem {
            kind: source_kind,
            reference: input.display().to_string(),
            locator: author_compiler_source_locator(&input),
            lane_hint: "auto".to_string(),
        });
        text_parts.push(text);
    }

    for image_value in repeated_values(map, "image") {
        let image = normalize_path(image_value)?;
        let extension = image
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        source_items.push(AuthorCompilerSourceItem {
            kind: "image_asset".to_string(),
            reference: image.display().to_string(),
            locator: format!("image_extension:{extension}"),
            lane_hint: "asset".to_string(),
        });
        text_parts.push(format!("图片素材：{}", image.display()));
    }

    if source_items.is_empty() {
        return Err(EngineError::Analysis(
            "expected --text, --request, --input, --file, or --image".to_string(),
        ));
    }

    let source_kind = if source_items.len() == 1 {
        source_items[0].kind.clone()
    } else {
        "multi_source".to_string()
    };
    let source_ref = source_items
        .iter()
        .map(|item| item.reference.clone())
        .collect::<Vec<_>>()
        .join("; ");
    Ok(AuthorCompilerInput {
        source_kind,
        source_ref,
        text: text_parts.join("\n"),
        source_items,
    })
}
