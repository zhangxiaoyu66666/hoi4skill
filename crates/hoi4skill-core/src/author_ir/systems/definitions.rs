use super::*;
use std::fmt::Write;

impl SystemPlan {
    // The CLI supplies an index of the game and its dependencies. Include
    // existing keys in the edited mod without rebuilding that whole index.
    pub(super) fn read_project_definitions(
        &mut self,
        draft: &mut Draft<'_>,
        root: &Path,
    ) -> EngineResult<()> {
        let dir = root.join("common/modifier_definitions");
        if !draft.is_dir(&dir) {
            return Ok(());
        }
        let mut local = GameIndex::default();
        let cancel = draft.cancel();
        for file in draft.list(&dir)? {
            cancel.check()?;
            crate::game_index::collect_index_content(
                &mut local,
                root,
                &file,
                GameIndexProfile::Validation,
                || draft.text(&file),
                cancel,
            )?;
        }
        self.definitions = local.modifier_definitions;
        Ok(())
    }

    pub(super) fn compile_definitions(
        &mut self,
        ir: &AuthoringIr,
        prefix: &str,
        index: Option<&GameIndex>,
        options: ValidationOptions,
        errors: &mut Vec<String>,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<()> {
        let mut body = String::new();
        let mut declared = BTreeSet::new();
        for spec in &ir.modifier_definitions {
            cancel.check()?;
            let id = &spec.id;
            if !is_reference_identifier(id) || !declared.insert(id) {
                errors.push(format!("invalid or duplicate modifier definition `{id}`"));
                continue;
            }
            self.name(id, &spec.name, index, options, errors);
            let mut definition = ModifierDefinition {
                color_type: spec.color_type.clone(),
                value_type: spec.value_type.clone(),
                precision: spec.precision,
                postfix: spec.postfix.clone(),
                categories: Vec::new(),
            };
            writeln!(body, "{id} = {{").unwrap();
            for (field, value, allowed) in [
                (
                    "color_type",
                    spec.color_type.as_deref(),
                    &["good", "bad", "neutral"][..],
                ),
                (
                    "value_type",
                    spec.value_type.as_deref(),
                    &["percentage", "percentage_in_hundred", "number", "yes_no"],
                ),
                (
                    "postfix",
                    spec.postfix.as_deref(),
                    &["none", "days", "hours", "daily"],
                ),
            ] {
                let Some(value) = value else { continue };
                if !allowed.contains(&value) {
                    errors.push(format!("{id}: invalid {field} `{value}`"));
                    continue;
                }
                writeln!(body, "    {field} = {value}").unwrap();
            }
            if let Some(precision) = spec.precision {
                if precision < 0 {
                    errors.push(format!("{id}: precision must be non-negative"));
                }
                writeln!(body, "    precision = {precision}").unwrap();
            }
            // HOI4's own modifier_definitions template uses repeated category keys.
            for category in &spec.categories {
                cancel.check()?;
                if !category
                    .bytes()
                    .all(|b| b.is_ascii_alphabetic() || b == b'_')
                    || category.is_empty()
                {
                    errors.push(format!("{id}: invalid modifier category `{category}`"));
                    continue;
                }
                definition.add_category(category);
            }
            for category in &definition.categories {
                writeln!(body, "    category = {category}").unwrap();
            }
            body.push_str("}\n\n");
            self.definitions.insert(id.clone(), definition);
        }
        if !body.is_empty() {
            self.file(
                format!("common/modifier_definitions/{prefix}_modifier_definitions.txt"),
                body,
                errors,
            );
        }
        Ok(())
    }
}
