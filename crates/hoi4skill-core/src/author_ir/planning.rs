use super::*;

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

    let systems = validate_authoring_ir_in(
        draft,
        mod_root,
        ir,
        &tag,
        game_index,
        options,
        allow_new_tag,
        &mut errors,
        &mut warnings,
    )
    .map_err(|e| e.to_string())?;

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

    systems
        .stage(
            draft,
            mod_root,
            game_index,
            &mut loc_entries,
            &mut changed_files,
        )
        .map_err(|e| e.to_string())?;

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

fn append_ideas_to_country_wrapper_in(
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
