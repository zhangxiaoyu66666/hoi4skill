use super::*;

mod definitions;

#[derive(Default)]
pub(super) struct SystemPlan {
    pub(super) local_sprites: BTreeSet<String>,
    pub(super) effects: BTreeSet<String>,
    events: BTreeSet<String>,
    opinions: BTreeSet<String>,
    dynamics: BTreeSet<String>,
    definitions: BTreeMap<String, ModifierDefinition>,
    files: BTreeMap<String, String>,
    names: BTreeMap<String, String>,
}

pub(super) struct ScriptContext<'a> {
    pub(super) index: &'a GameIndex,
    pub(super) plan: &'a SystemPlan,
}

impl ScriptContext<'_> {
    pub(super) fn definition(&self, key: &str) -> Option<&ModifierDefinition> {
        self.plan
            .definitions
            .get(key)
            .or_else(|| self.index.modifier_definitions.get(key))
    }

    pub(super) fn dynamic(&self, id: &str) -> bool {
        self.plan.dynamics.contains(id) || self.index.dynamic_modifiers.contains(id)
    }

    pub(super) fn check_opinion(
        &self,
        context: &str,
        stmt: &ClausewitzStmt,
        reporter: &mut Reporter,
    ) {
        let (target, id) = match stmt {
            ClausewitzStmt::Assign { key, value, .. } if key == "add_opinion_modifier" => (
                value.get("target").and_then(|v| v.as_str()),
                value.get("modifier").and_then(|v| v.as_str()),
            ),
            ClausewitzStmt::Block { key, body } if key == "add_opinion_modifier" => {
                let get = |name: &str| {
                    body.iter().find_map(|s| match s {
                        ClausewitzStmt::Assign { key, value, .. } if key == name => value.as_str(),
                        _ => None,
                    })
                };
                (get("target"), get("modifier"))
            }
            _ => return,
        };
        if target.is_none_or(|t| t.trim().is_empty()) {
            reporter.error(format!("{context}: add_opinion_modifier requires a target"));
        }
        match id {
            Some(id)
                if self.plan.opinions.contains(id) || self.index.opinion_modifiers.contains(id) => {
            }
            Some(id) => reporter.error(format!(
                "{context}: unknown opinion modifier {id} in add_opinion_modifier"
            )),
            None => reporter.error(format!(
                "{context}: add_opinion_modifier requires a modifier"
            )),
        }
    }
}

impl SystemPlan {
    // The CLI game index excludes the project. The embedded index already has
    // effective declarations, so only fill gaps that need project evidence.
    pub(super) fn from_project(
        ir: &AuthoringIr,
        draft: &mut Draft<'_>,
        root: &Path,
        index: Option<&GameIndex>,
    ) -> EngineResult<Self> {
        let mut plan = Self::default();
        if (draft.is_disk() || index.is_none())
            && (!ir.ideas.is_empty()
                || !ir.dynamic_modifiers.is_empty()
                || !ir.decisions.is_empty())
        {
            plan.read_project_definitions(draft, root)?;
        }
        if ir.on_actions.iter().any(|a| {
            !ir.events.iter().any(|e| e.id == a.event)
                && !index.is_some_and(|i| i.event_ids.contains(&a.event))
        }) {
            plan.events
                .extend(scan_existing_event_id_types_in(draft, root)?.into_keys());
        }
        let dir = root.join("common/opinion_modifiers");
        if (draft.is_disk() || index.is_none()) && draft.exists(&dir) {
            for file in draft.list(&dir)? {
                if file
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
                {
                    crate::game_index::collect_opinion_ids(&draft.text(&file)?, &mut plan.opinions);
                }
            }
        }
        Ok(plan)
    }

    fn file(&mut self, path: String, text: String, errors: &mut Vec<String>) {
        let path = path.to_ascii_lowercase();
        if self.files.insert(path.clone(), text).is_some() {
            errors.push(format!("duplicate declaration for {path}"));
        }
    }

    fn name(
        &mut self,
        key: &str,
        text: &str,
        index: Option<&GameIndex>,
        options: ValidationOptions,
        errors: &mut Vec<String>,
    ) {
        if !is_reference_identifier(key) || text.trim().is_empty() {
            errors.push(format!("invalid localisation key or empty text for {key}"));
            return;
        }
        let compiled = match index {
            Some(index) => match compile_author_localisation_placeholders_with_index(text, index) {
                Ok(value) => value,
                Err(error) => {
                    errors.push(format!("{key}: {error}"));
                    return;
                }
            },
            None => compile_author_localisation_placeholders_without_index(text),
        };
        let (_, issues) = extract_localisation_tokens(&compiled);
        errors.extend(
            issues
                .into_iter()
                .map(|issue| format!("{key}: {}", issue.message)),
        );
        let mut report = Reporter::default();
        check_indexed_localisation_tokens(
            Path::new("author_ir.json"),
            &format!(" {key}:0 \"{}\"", localisation_value(&compiled)),
            index,
            options,
            &mut report,
        );
        errors.extend(report.errors);
        if self.names.insert(key.to_owned(), compiled).is_some() {
            errors.push(format!("duplicate localisation key {key}"));
        }
    }

    pub(super) fn compile(
        &mut self,
        ir: &AuthoringIr,
        index: Option<&GameIndex>,
        options: ValidationOptions,
        errors: &mut Vec<String>,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<()> {
        let prefix = sanitize_identifier_part(&ir.prefix, "mod");
        self.compile_definitions(ir, &prefix, index, options, errors, cancel)?;
        self.events.extend(ir.events.iter().map(|e| e.id.clone()));
        self.effects
            .extend(ir.scripted_effects.iter().map(|e| e.id.clone()));
        let mut variables = BTreeSet::new();
        for spec in &ir.dynamic_modifiers {
            cancel.check()?;
            let id = &spec.id;
            let helper = &spec.scripted_effect;
            if !is_reference_identifier(id)
                || !self.dynamics.insert(id.clone())
                || spec.entries.is_empty()
                || !is_reference_identifier(helper)
                || !self.effects.insert(helper.clone())
            {
                errors.push(format!(
                    "invalid or duplicate dynamic modifier {id}, helper {helper}, or empty entries"
                ));
                continue;
            }
            let mut fields = BTreeSet::new();
            let mut init = format!("{helper} = {{\n");
            for entry in &spec.entries {
                cancel.check()?;
                let key = &entry.modifier;
                let variable = &entry.variable;
                if !is_reference_identifier(key)
                    || !fields.insert(key)
                    || !entry.initial.is_finite()
                    || !is_reference_identifier(variable)
                    || !variables.insert(variable)
                {
                    errors.push(format!(
                        "{id}: invalid or duplicate binding {key} = {variable}"
                    ));
                }
                if let Some(index) = index {
                    check_ir_modifier_key(
                        id,
                        key,
                        &ScriptContext { index, plan: self },
                        options,
                        errors,
                    );
                }
                init.push_str(&format!(
                    "    set_variable = {{ {variable} = {} }}\n",
                    entry.initial
                ));
            }
            if let Some(index) = index.filter(|_| options.strict_code_index) {
                for key in ["set_variable", "add_dynamic_modifier"] {
                    if !index.effects.contains(key) {
                        errors.push(format!("{helper}: unindexed effect {key}"));
                    }
                }
            }
            init.push_str(&format!(
                "    add_dynamic_modifier = {{ modifier = {id} }}\n}}\n"
            ));
            self.file(
                format!("common/scripted_effects/{prefix}_{helper}.txt"),
                init,
                errors,
            );
            let definition = crate::cards::render_dynamic_definition(
                id,
                "",
                spec.entries
                    .iter()
                    .map(|e| (e.modifier.as_str(), e.variable.as_str())),
            );
            self.file(
                format!("common/dynamic_modifiers/{prefix}_{id}.txt"),
                definition,
                errors,
            );
            self.name(id, &spec.name, index, options, errors);
        }
        for action in &ir.on_actions {
            cancel.check()?;
            let OnActionIr { hook, event } = action;
            if !hook.starts_with("on_")
                || !is_reference_identifier(hook)
                || !event_id_namespace_number(event)
                    .is_some_and(|(ns, n)| is_reference_identifier(&ns) && n >= 0)
                || !(self.events.contains(event)
                    || index.is_some_and(|i| i.event_ids.contains(event)))
            {
                errors.push(format!(
                    "on_actions: invalid hook {hook} or missing event {event}"
                ));
                continue;
            }
            // Distinct files let the game combine handlers without rewriting a
            // parent or editing the body (or comments) of an existing hook.
            self.file(format!("common/on_actions/{prefix}_{hook}_{event}.txt"),format!("on_actions = {{\n    {hook} = {{\n        events = {{ {event} }}\n    }}\n}}\n"),errors);
        }
        for item in &ir.scripted_localisation {
            cancel.check()?;
            let name = &item.name;
            if !is_reference_identifier(name) || item.texts.is_empty() {
                errors.push(format!(
                    "invalid scripted localisation {name} or empty texts"
                ));
                continue;
            }
            let mut out = format!("defined_text = {{\n    name = {name}\n");
            for t in &item.texts {
                cancel.check()?;
                self.name(&t.key, &t.text, index, options, errors);
                out.push_str("    text = {\n");
                if !t.trigger.is_empty() {
                    let script = render_clausewitz_stmts(&t.trigger, "            ");
                    let mut report = Reporter::default();
                    check_unknown_trigger_keys(
                        Path::new("author_ir.json"),
                        name,
                        &script,
                        index,
                        options,
                        &mut report,
                    );
                    errors.extend(report.errors);
                    out.push_str(&format!("        trigger = {{\n{script}        }}\n"));
                }
                out.push_str(&format!("        localization_key = {}\n    }}\n", t.key));
            }
            out.push_str("}\n");
            self.file(
                format!("common/scripted_localisation/{prefix}_{name}.txt"),
                out,
                errors,
            );
        }
        for item in &ir.opinion_modifiers {
            cancel.check()?;
            let id = &item.id;
            if !is_reference_identifier(id)
                || item.months == Some(0)
                || item.decay.is_some_and(|d| !d.is_finite())
            {
                errors.push(format!("invalid opinion modifier {id}"));
                continue;
            }
            self.opinions.insert(id.clone());
            self.name(id, &item.name, index, options, errors);
            let mut out = format!(
                "opinion_modifiers = {{\n    {id} = {{\n        value = {}\n",
                item.value
            );
            if let Some(months) = item.months {
                out.push_str(&format!("        months = {months}\n"));
            }
            if let Some(decay) = item.decay {
                out.push_str(&format!("        decay = {decay}\n"));
            }
            if item.trade {
                out.push_str("        trade = yes\n");
            }
            out.push_str("    }\n}\n");
            self.file(
                format!("common/opinion_modifiers/{prefix}_{id}.txt"),
                out,
                errors,
            );
        }
        Ok(())
    }

    pub(super) fn stage(
        self,
        draft: &mut Draft<'_>,
        root: &Path,
        index: Option<&GameIndex>,
        names: &mut BTreeMap<String, String>,
        changed: &mut Vec<String>,
    ) -> EngineResult<()> {
        for (relative, body) in self.files {
            draft.cancel().check()?;
            let path = root.join(&relative);
            if draft.inherited(&path)
                || draft.is_disk()
                    && index.is_some_and(|i| {
                        i.indexed_roots
                            .iter()
                            .any(|r| r != root && r.join(&relative).exists())
                    })
            {
                return Err(EngineError::Analysis(format!(
                    "inherited patch target: {relative}"
                )));
            }
            if draft.exists(&path) {
                if draft.text(&path)?.replace("\r\n", "\n") != body {
                    return Err(EngineError::Analysis(format!(
                        "refusing to replace existing declaration: {relative}"
                    )));
                }
            } else {
                draft.write(&path, body)?;
                changed.push(relative);
            }
        }
        for (key, text) in self.names {
            if names.insert(key.clone(), text).is_some() {
                return Err(EngineError::Analysis(format!(
                    "duplicate localisation key {key}"
                )));
            }
        }
        Ok(())
    }
}
