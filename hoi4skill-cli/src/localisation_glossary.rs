use crate::*;

pub(crate) fn localisation_glossary_path(
    map: &ArgMap,
    mod_root: Option<&Path>,
) -> Result<Option<PathBuf>, String> {
    if let Some(raw) = value(map, "glossary") {
        return normalize_path(raw).map(Some).map_err(String::from);
    }
    Ok(mod_root.map(|root| root.join(DEFAULT_LOCALISATION_GLOSSARY)))
}

pub(crate) fn cmd_localisation_glossary(args: &[String]) -> Result<(), String> {
    cmd_localisation_glossary_options(parse_args(args))
}

pub(crate) fn cmd_localisation_glossary_options(map: crate::args::ArgMap) -> Result<(), String> {
    let mod_root = value(&map, "mod-root")
        .or_else(|| map.positionals.first().map(String::as_str))
        .map(normalize_path)
        .transpose()?;
    let path = localisation_glossary_path(&map, mod_root.as_deref())?.ok_or_else(|| {
        "localisation-glossary requires --mod-root <mod> or --glossary <file>".to_string()
    })?;
    let from = normalise_localisation_language(value(&map, "from").unwrap_or("simp_chinese"))?;
    let to = normalise_localisation_language(value(&map, "to").unwrap_or("english"))?;
    let mut glossary = load_localisation_glossary(Some(&path))?;
    let mut changed = false;

    let mut set_specs = repeated_values(&map, "set")
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    match (value(&map, "source"), value(&map, "target")) {
        (Some(source), Some(target)) => set_specs.push(format!("{source}={target}")),
        (None, None) => {}
        _ => return Err("use --source and --target together".to_string()),
    }
    let note = value(&map, "note").unwrap_or("").trim().to_string();
    let mut updates = BTreeMap::<String, String>::new();
    for spec in set_specs {
        let (source, target) = spec.split_once('=').ok_or_else(|| {
            format!("invalid --set `{spec}`; expected <source>=<required-target>")
        })?;
        let source = source.trim().to_string();
        let target = target.trim().to_string();
        if source.is_empty() || target.is_empty() {
            return Err(format!(
                "invalid --set `{spec}`; source and target terms cannot be empty"
            ));
        }
        if let Some(previous) = updates.insert(source.clone(), target.clone()) {
            if previous != target {
                return Err(format!(
                    "conflicting --set values for `{source}`: `{previous}` and `{target}`"
                ));
            }
        }
    }
    for (source, target) in updates {
        glossary
            .entries
            .retain(|entry| !(entry.from == from && entry.to == to && entry.source == source));
        glossary.entries.push(LocalisationGlossaryEntry {
            from: from.clone(),
            to: to.clone(),
            source,
            target,
            note: note.clone(),
        });
        changed = true;
    }
    for source in repeated_values(&map, "remove") {
        let before = glossary.entries.len();
        glossary.entries.retain(|entry| {
            !(entry.from == from && entry.to == to && entry.source == source.trim())
        });
        changed |= glossary.entries.len() != before;
    }
    canonicalise_localisation_glossary(&mut glossary)?;
    if changed {
        write_localisation_glossary(&path, &glossary)?;
    }

    let pair_entries = localisation_glossary_entries_for_pair(&glossary, &from, &to);
    let mut violations = Vec::new();
    let mut checked_values = 0usize;
    if map.flags.contains("check") {
        let mod_root = mod_root.as_deref().ok_or_else(|| {
            "localisation-glossary --check requires --mod-root to read source and target localisation"
                .to_string()
        })?;
        let source_roots = vec![mod_root.join("localisation").join(&from)];
        let source_files = collect_localisation_source_files(
            Some(mod_root),
            &source_roots,
            &[],
            &BTreeSet::new(),
            usize::MAX,
        )?;
        let target_values = collect_localisation_values(&mod_root.join("localisation").join(&to))?;
        for entry in all_translation_entries(&source_files) {
            if let Some(target_value) = target_values.get(&entry.key) {
                checked_values += 1;
                violations.extend(check_localisation_glossary_value(
                    &entry,
                    target_value,
                    &pair_entries,
                ));
            }
        }
    }

    let report = format!(
        concat!(
            "{{\"schema\": \"hoi4skill.localisation_glossary.report.v1\", ",
            "\"path\": {}, \"from\": {}, \"to\": {}, \"changed\": {}, ",
            "\"entries_total\": {}, \"pair_entries_total\": {}, \"checked_values\": {}, ",
            "\"violation_count\": {}, \"entries\": [{}], \"violations\": [{}]}}\n"
        ),
        json_str(&slash_path(&path)),
        json_str(&from),
        json_str(&to),
        changed,
        glossary.entries.len(),
        pair_entries.len(),
        checked_values,
        violations.len(),
        pair_entries
            .iter()
            .map(localisation_glossary_entry_json)
            .collect::<Vec<_>>()
            .join(", "),
        violations
            .iter()
            .map(localisation_glossary_violation_json)
            .collect::<Vec<_>>()
            .join(", ")
    );
    write_or_print(
        &report,
        value(&map, "output").or_else(|| value(&map, "report")),
    )?;
    if !violations.is_empty() {
        return Err(format!(
            "localisation glossary check failed: {} inconsistent translation(s); update the translations or explicitly revise the glossary",
            violations.len()
        ));
    }
    Ok(())
}
