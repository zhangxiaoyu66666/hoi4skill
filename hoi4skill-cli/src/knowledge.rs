use crate::*;

pub(crate) fn cmd_knowledge_base_refresh(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let roots = knowledge_roots_from_args(&map)?;
    let max_files = parse_usize_option(&map, "max-files", 10000)?;
    let output_path = value(&map, "output").map(normalize_path).transpose()?;
    let previous_path = value(&map, "previous")
        .map(normalize_path)
        .transpose()?
        .or_else(|| output_path.clone().filter(|path| path.exists()));
    let previous = previous_path
        .as_deref()
        .map(read_previous_knowledge_signatures)
        .transpose()?
        .unwrap_or_default();
    let files = collect_knowledge_files(&roots, &previous, max_files)?;
    let json = render_knowledge_base_refresh_json(
        &roots,
        &files,
        previous_path.as_deref(),
        map.flags.contains("incremental"),
        max_files,
    );

    if let Some(path) = output_path {
        write_or_print(&json, Some(&path.display().to_string()))
    } else {
        write_or_print(&json, None)
    }
}

pub(crate) fn cmd_knowledge_template_summarize(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let mut roots = knowledge_roots_from_args(&map)?;
    if let Some(source) = value(&map, "source") {
        let kind = knowledge_source_kind(source)?;
        roots.retain(|root| root.kind == kind);
        if roots.is_empty() {
            return Err(EngineError::Analysis(format!(
                "--source {source} did not match any supplied root"
            )));
        }
    }
    let max_files = parse_usize_option(&map, "max-files", 10000)?;
    let max_examples = parse_usize_option(&map, "max-examples", 8)?;
    let previous = value(&map, "previous")
        .map(normalize_path)
        .transpose()?
        .map(|path| read_previous_knowledge_signatures(&path))
        .transpose()?
        .unwrap_or_default();
    let mut files = collect_knowledge_files(&roots, &previous, max_files)?;
    if map.flags.contains("changed-only") {
        if let Some(knowledge) = value(&map, "knowledge").or_else(|| value(&map, "refresh-report"))
        {
            let changed = read_changed_knowledge_cache_keys(&normalize_path(knowledge)?)?;
            files.retain(|file| changed.contains(&file.cache_key));
        } else {
            files.retain(|file| file.change != "unchanged");
        }
    }
    let summaries = summarize_templates_from_roots(&roots, &files, max_examples)?;
    let evidence_count = summaries.iter().filter(|summary| summary.count > 0).count();
    let json = render_knowledge_template_summary_json(
        &roots,
        &summaries,
        evidence_count,
        value(&map, "source"),
        map.flags.contains("changed-only"),
        files.len(),
    );
    write_or_print(&json, value(&map, "output"))?;

    if map.flags.contains("require-evidence") && evidence_count == 0 {
        return Err(EngineError::Analysis(
            "no reusable HOI4 code or prose templates were found in supplied roots".to_string(),
        ));
    }

    Ok(())
}

pub(crate) fn cmd_evidence_db_audit(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let roots = knowledge_roots_from_args(&map)?;
    let max_files = parse_usize_option(&map, "max-files", 10000)?;
    let previous_path = value(&map, "previous").map(normalize_path).transpose()?;
    let previous = previous_path
        .as_deref()
        .map(read_previous_knowledge_signatures)
        .transpose()?
        .unwrap_or_default();
    let files = collect_knowledge_files(&roots, &previous, max_files)?;
    let summaries = summarize_templates_from_roots(&roots, &files, 6)?;
    let json = render_evidence_db_audit_json(&roots, &files, &summaries, previous_path.as_deref());
    write_or_print(&json, value(&map, "output"))?;
    Ok(())
}

pub(crate) fn cmd_knowledge_compatibility_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let roots = knowledge_roots_from_args(&map)?;
    let max_files = parse_usize_option(&map, "max-files", 10000)?;
    let previous_path = value(&map, "previous")
        .or_else(|| value(&map, "knowledge"))
        .map(normalize_path)
        .transpose()?;
    let previous = previous_path
        .as_deref()
        .map(read_previous_knowledge_signatures)
        .transpose()?
        .unwrap_or_default();
    let files = collect_knowledge_files(&roots, &previous, max_files)?;
    let manifest_paths = knowledge_manifest_paths_from_args(&map)?;
    let manifest_files = knowledge_manifest_files(&manifest_paths)?;
    let steamdb_inputs = knowledge_steamdb_inputs(&map);
    let explicit_full_rebuild = map.flags.contains("full-rebuild");
    let schema_version = value(&map, "schema-version").unwrap_or("p102.v1");
    let previous_schema = value(&map, "previous-schema-version").unwrap_or(schema_version);
    let first_scan = previous_path.is_none() || previous.is_empty();
    let schema_changed = schema_version != previous_schema;
    let full_rebuild_required = explicit_full_rebuild || first_scan || schema_changed;
    let json = render_knowledge_compatibility_plan_json(
        &roots,
        &files,
        &manifest_files,
        &steamdb_inputs,
        previous_path.as_deref(),
        schema_version,
        previous_schema,
        full_rebuild_required,
        explicit_full_rebuild,
        first_scan,
        schema_changed,
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && full_rebuild_required {
        return Err(EngineError::Analysis(
            "knowledge compatibility plan requires full rebuild before apply".to_string(),
        ));
    }
    Ok(())
}

fn knowledge_manifest_paths_from_args(map: &ArgMap) -> EngineResult<Vec<PathBuf>> {
    repeated_values(map, "manifest")
        .into_iter()
        .chain(repeated_values(map, "game-manifest"))
        .chain(repeated_values(map, "mod-manifest"))
        .map(normalize_path)
        .collect::<hoi4skill_core::EngineResult<Vec<_>>>()
}

fn knowledge_steamdb_inputs(map: &ArgMap) -> Vec<(String, String)> {
    let mut inputs = Vec::new();
    if let Some(value) = value(map, "steamdb-game-updated-at") {
        inputs.push(("game".to_string(), value.to_string()));
    }
    for value in repeated_values(map, "steamdb-parent-updated-at") {
        inputs.push(("dependency_mod".to_string(), value.to_string()));
    }
    inputs
}

fn knowledge_roots_from_args(map: &ArgMap) -> EngineResult<Vec<KnowledgeRoot>> {
    let mut roots = Vec::new();
    if let Some(input) = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(map, "mod-root").map(str::to_string))
    {
        let resolved = resolve_mod_root(&normalize_path(&input)?)?;
        roots.push(KnowledgeRoot {
            kind: "target_mod".to_string(),
            root: resolved.root,
        });
    }
    if let Some(game_root) = value(map, "game-root") {
        let root = normalize_path(game_root)?;
        if !root.is_dir() {
            return Err(EngineError::Analysis(format!(
                "{}: game root is not a directory",
                root.display()
            )));
        }
        roots.push(KnowledgeRoot {
            kind: "game".to_string(),
            root,
        });
    }
    for dependency in repeated_values(map, "mod-path") {
        let resolved = resolve_mod_root(&normalize_path(dependency)?)?;
        roots.push(KnowledgeRoot {
            kind: "dependency_mod".to_string(),
            root: resolved.root,
        });
    }
    if roots.is_empty() {
        return Err(EngineError::Analysis(
            "missing --mod-root, positional mod root, --game-root, or --mod-path".to_string(),
        ));
    }
    roots.sort_by(|a, b| a.kind.cmp(&b.kind).then(a.root.cmp(&b.root)));
    roots.dedup_by(|a, b| a.kind == b.kind && a.root == b.root);
    Ok(roots)
}
