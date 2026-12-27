use super::*;
use crate::clausewitz_ast::{ClausewitzOp, Fields, ScriptTape};

#[cfg(test)]
mod tests;

impl ModifierDefinition {
    pub(crate) fn add_category(&mut self, category: &str) {
        if !self
            .categories
            .iter()
            .any(|c| c.eq_ignore_ascii_case(category))
        {
            self.categories.push(category.to_owned());
        }
    }

    fn parse(fields: Fields<'_>, cancel: &dyn CancelProbe) -> EngineResult<Self> {
        let mut definition = Self::default();
        let mut complete = true;
        for field in fields {
            cancel.check()?;
            let value = field.scalar();
            match field.key {
                "color_type" => definition.color_type = value.map(str::to_owned),
                "value_type" => definition.value_type = value.map(str::to_owned),
                "precision" => definition.precision = value.and_then(|s| s.parse().ok()),
                "postfix" => definition.postfix = value.map(str::to_owned),
                "category" | "category_type" | "categories" => {
                    if field.op != ClausewitzOp::Eq {
                        complete = false;
                    } else if let Some(category) = value {
                        definition.add_category(category);
                    } else if let Some(categories) = field.scalar_list() {
                        for category in categories {
                            cancel.check()?;
                            definition.add_category(category);
                        }
                    } else {
                        complete = false;
                    }
                }
                _ => {}
            }
        }
        // An incomplete list is not evidence for a scope restriction.
        if !complete {
            definition.categories.clear();
        }
        Ok(definition)
    }

    pub(crate) fn state_only(&self) -> bool {
        !self.categories.is_empty()
            && self.categories.iter().all(|category| {
                category.eq_ignore_ascii_case("state") || category.eq_ignore_ascii_case("states")
            })
    }
}

pub(super) fn collect(
    index: &mut GameIndex,
    text: &str,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    let Some(tape) = ScriptTape::parse(text, cancel)? else {
        // Keep the historical best-effort IDs, but do not infer restrictions
        // from an invalid document or inherit metadata from a lower layer.
        let mut ids = BTreeSet::new();
        collect_modifier_definition_ids(text, &mut ids);
        for id in ids {
            cancel.check()?;
            index.modifiers.insert(id.clone());
            index
                .modifier_definitions
                .insert(id, ModifierDefinition::default());
        }
        return Ok(());
    };
    for field in tape.fields() {
        cancel.check()?;
        if field.op == ClausewitzOp::Eq && is_reference_identifier(field.key) {
            if let Some(fields) = field.children() {
                let definition = ModifierDefinition::parse(fields, cancel)?;
                index.modifiers.insert(field.key.to_owned());
                index
                    .modifier_definitions
                    .insert(field.key.to_owned(), definition);
            }
        }
    }
    Ok(())
}

pub(super) fn collect_static(
    entries: &mut BTreeSet<String>,
    text: &str,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    const WRAPPERS: &[&str] = &["modifiers", "static_modifiers", "dynamic_modifiers"];
    let valid = |key: &str| {
        !WRAPPERS.contains(&key) && !is_common_definition_field(key) && is_reference_identifier(key)
    };
    let Some(tape) = ScriptTape::parse(text, cancel)? else {
        let mut wrapped = BTreeSet::new();
        collect_direct_entries_in_wrappers(text, &mut wrapped, WRAPPERS);
        entries.extend(wrapped.into_iter().filter(|id| valid(id)));
        for (id, _) in direct_child_blocks(&strip_comments(text)) {
            cancel.check()?;
            if valid(&id) {
                entries.insert(id);
            }
        }
        return Ok(());
    };
    for field in tape.fields() {
        cancel.check()?;
        if field.op != ClausewitzOp::Eq {
            continue;
        }
        let Some(children) = field.children() else {
            continue;
        };
        if WRAPPERS.contains(&field.key) {
            for entry in children {
                cancel.check()?;
                if entry.op == ClausewitzOp::Eq && valid(entry.key) && entry.children().is_some() {
                    entries.insert(entry.key.to_owned());
                }
            }
        } else if valid(field.key) {
            entries.insert(field.key.to_owned());
        }
    }
    Ok(())
}
