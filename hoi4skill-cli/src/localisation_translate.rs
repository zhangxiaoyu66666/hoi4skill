use crate::*;

pub(crate) fn cmd_translate_localisation(args: &[String]) -> EngineResult<()> {
    cmd_translate_localisation_options(parse_args(args))
}

pub(crate) fn cmd_translate_localisation_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let from = normalise_localisation_language(value(&map, "from").unwrap_or("english"))?;
    let to = normalise_localisation_language(value(&map, "to").unwrap_or("simp_chinese"))?;
    let format = parse_translation_format(value(&map, "format").unwrap_or("prompt"))?;
    let max_items = parse_usize_option(&map, "max-items", usize::MAX)?;
    let include_existing = map.flags.contains("include-existing");
    let overwrite = map.flags.contains("overwrite");
    let allow_token_mismatch = map.flags.contains("allow-token-mismatch");
    let translated_inputs = repeated_values(&map, "translated-input")
        .into_iter()
        .chain(repeated_values(&map, "translation"))
        .chain(repeated_values(&map, "translated"))
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    let apply = map.flags.contains("apply") || !translated_inputs.is_empty();
    let key_prefixes = repeated_values(&map, "key-prefix")
        .into_iter()
        .chain(repeated_values(&map, "prefix"))
        .map(str::to_string)
        .collect::<Vec<_>>();

    let mod_root = value(&map, "mod-root")
        .or_else(|| map.positionals.first().map(String::as_str))
        .map(normalize_path)
        .transpose()?;
    let glossary_path = localisation_glossary_path(&map, mod_root.as_deref())?;
    let glossary = load_localisation_glossary(glossary_path.as_deref())?;
    let source_roots = source_localisation_roots(&map, mod_root.as_deref(), &from)?;
    if apply {
        let Some(mod_root) = mod_root.as_deref() else {
            return Err(EngineError::Analysis(
                "--apply requires --mod-root so translated keys can be written back".to_string(),
            ));
        };
        if translated_inputs.is_empty() {
            return Err(EngineError::Analysis(
                "--apply requires at least one --translated-input <file-or-dir>".to_string(),
            ));
        }
        let translations = collect_translated_localisation_map(&translated_inputs)?;
        let source_files = collect_localisation_source_files(
            Some(mod_root),
            &source_roots,
            &key_prefixes,
            &BTreeSet::new(),
            max_items,
        )?;
        let report = apply_localisation_translations_with_glossary(
            mod_root,
            &source_files,
            &from,
            &to,
            &translations,
            overwrite,
            allow_token_mismatch,
            &glossary,
            glossary_path.as_deref(),
        )?;
        return write_or_print(
            &report,
            value(&map, "report").or_else(|| value(&map, "output")),
        );
    }

    let target_existing = if include_existing {
        BTreeSet::new()
    } else {
        target_existing_keys(mod_root.as_deref(), &to)?
    };
    let source_files = collect_localisation_source_files(
        mod_root.as_deref(),
        &source_roots,
        &key_prefixes,
        &target_existing,
        max_items,
    )?;
    let entries_total = source_files
        .iter()
        .map(|file| file.entries.len())
        .sum::<usize>();

    match format {
        LocalisationTranslationFormat::Prompt => {
            let prompt = render_localisation_translation_prompt_with_glossary(
                &from,
                &to,
                &source_files,
                &glossary,
                glossary_path.as_deref(),
            );
            write_or_print(&prompt, value(&map, "output"))
        }
        LocalisationTranslationFormat::Json => {
            let json = localisation_translation_json_with_glossary(
                &from,
                &to,
                &source_files,
                entries_total,
                &glossary,
                glossary_path.as_deref(),
            );
            write_or_print(&json, value(&map, "output"))
        }
        LocalisationTranslationFormat::Yml => {
            if let Some(output_dir) = value(&map, "output-dir") {
                let output_dir = normalize_path(output_dir)?;
                let report =
                    write_translation_yml_files(&source_files, &from, &to, &output_dir, overwrite)?;
                write_or_print(&report, value(&map, "report"))
            } else {
                let yml = render_localisation_translation_yml(
                    &to,
                    &all_translation_entries(&source_files),
                );
                write_or_print(&yml, value(&map, "output"))
            }
        }
    }
}

pub(crate) fn source_localisation_roots(
    map: &ArgMap,
    mod_root: Option<&Path>,
    from: &str,
) -> EngineResult<Vec<PathBuf>> {
    let mut roots = repeated_values(map, "input")
        .into_iter()
        .map(normalize_path)
        .collect::<Result<Vec<_>, _>>()?;
    if roots.is_empty() {
        let Some(root) = mod_root else {
            return Err(EngineError::Analysis(
                "missing --mod-root or --input".to_string(),
            ));
        };
        roots.push(root.join("localisation").join(from));
    }
    Ok(roots)
}
