//! Validate structured scopes in one traversal. Malformed scripts retain
//! structural and best-effort checks through the existing text entry points.
use super::*;
use crate::clausewitz_ast::{ClausewitzOp, Field, Fields, ScriptTape};

struct ScopeCheck<'a> {
    path: &'a Path,
    norm: &'a str,
    index: Option<&'a ValidationIndex<'a>>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    out: &'a mut Reporter,
}

// Popularity and building counts can be compared by their data-defined ID.
// A plain assignment still needs to resolve as a trigger, even for a known ID.
fn is_indexed_comparison(field: Field<'_>, index: &ValidationIndex<'_>) -> bool {
    matches!(
        field.op,
        ClausewitzOp::Lt
            | ClausewitzOp::Le
            | ClausewitzOp::Gt
            | ClausewitzOp::Ge
            | ClausewitzOp::Exact
            | ClausewitzOp::NotEq
    ) && field.scalar().is_some()
        && (index.ideologies.contains(field.key) || index.buildings.contains(field.key))
}

pub(super) fn check_ast(
    path: &Path,
    norm: &str,
    text: &str,
    index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    out: &mut Reporter,
) -> bool {
    let Ok(Some(tape)) = ScriptTape::parse(text, &NeverCancel) else {
        return false;
    };
    walk(
        &tape,
        path,
        norm,
        index,
        options,
        purpose,
        out,
        &NeverCancel,
        |_, _| Ok(()),
    )
    .expect("infallible probe");
    true
}

pub(super) fn walk<'t>(
    tape: &'t ScriptTape<'t>,
    path: &Path,
    norm: &str,
    index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
    purpose: ValidationPurpose,
    out: &mut Reporter,
    cancel: &dyn CancelProbe,
    mut visit: impl FnMut(&[&'t str], Field<'t>) -> EngineResult<()>,
) -> EngineResult<()> {
    let mut check = ScopeCheck {
        path,
        norm,
        index,
        options,
        purpose,
        out,
    };
    let mut ancestors = Vec::new();
    let mut stack = vec![tape.fields()];
    while let Some(fields) = stack.last_mut() {
        cancel.check()?;
        if let Some(field) = fields.next() {
            visit(&ancestors, field)?;
            check.event_reference(&ancestors, field);
            if matches!(ancestors.as_slice(), ["ideas", "country", _, "modifier"])
                && norm.contains("/common/ideas/")
            {
                check.country_idea_modifier(field);
            }
            if let Some(child) = field.children() {
                check.block(&ancestors, field, child);
                ancestors.push(field.key);
                stack.push(child);
            }
        } else {
            stack.pop();
            ancestors.pop();
        }
    }
    Ok(())
}

impl ScopeCheck<'_> {
    fn country_idea_modifier(&mut self, field: Field<'_>) {
        if field.op != ClausewitzOp::Eq || field.scalar().is_none() {
            return;
        }
        let key = field.key;
        let Some(definition) = self
            .index
            .and_then(|i| i.modifier_definition(key))
            .filter(|d| d.state_only())
        else {
            return;
        };
        let categories = definition.categories.join(", ");
        let zh = format!(
            "自定义修正「{key}」仅允许用于地区（{categories}），不能直接用于国家级民族精神。"
        );
        let site = Site {
            span: field.span(),
            class: Some("confirmed_error"),
            ..Site::symbol(self.path, key)
        };
        self.out.emit(
            "error",
            "modifier",
            site.explain("modifier_scope_mismatch", &zh),
            format!(
                "{}: state-only modifier {key} ({categories}) cannot be used in a country idea",
                self.path.display()
            ),
        );
    }

    fn event_reference(&mut self, ancestors: &[&str], field: Field<'_>) {
        if !matches!(field.key, "country_event" | "news_event" | "state_event")
            || (ancestors.is_empty() && self.norm.contains("/events/"))
        {
            return;
        }
        let Some(index) = self.index else { return };
        let value = field.field("id").unwrap_or(field);
        let Some(id) = value.scalar() else {
            return;
        };
        if event_id_namespace_number(id).is_none()
            || index.event_ids.contains(id)
            || (index.event_ids.is_empty() && !self.options.strict_code_index)
        {
            return;
        }
        let site = Site {
            span: value.value_span(),
            ..Site::symbol(self.path, id)
        };
        self.out.emit(
            "warning",
            "reference",
            site.explain("definition_reference_missing", "找不到此处调用的事件"),
            format!(
                "{}: event id {id} is referenced but not present in game index",
                self.path.display()
            ),
        );
    }

    fn block(&mut self, ancestors: &[&str], field: Field<'_>, fields: Fields<'_>) {
        let name = field.key;
        if name == "focus" && self.norm.contains("/common/national_focus/") {
            self.typos("focus", field, fields, CRITICAL_FOCUS_FIELDS);
        }
        if matches!(
            name,
            "country_event"
                | "news_event"
                | "state_event"
                | "unit_leader_event"
                | "operative_leader_event"
        ) && self.norm.contains("/events/")
            && fields.into_iter().any(|f| {
                EVENT_DEFINITION_FIELDS.contains(&f.key)
                    || (!matches!(f.key, "id" | "days")
                        && closest_critical_field(f.key, &EVENT_DEFINITION_FIELDS).is_some())
            })
        {
            self.typos("event", field, fields, CRITICAL_EVENT_FIELDS);
        }
        if ancestors.is_empty() {
            if self.norm.contains("/common/scripted_effects/") {
                self.keys(true, &format!("scripted_effect `{name}`"), fields);
            }
            if self.norm.contains("/common/scripted_triggers/") {
                self.keys(false, &format!("scripted_trigger `{name}`"), fields);
            }
        }
        if self.norm.contains("/common/game_rules/") {
            return;
        }
        let effect = match name {
            "option" if !self.norm.contains("/events/") => return,
            "effect" if self.norm.contains("/common/aces/") => return,
            "complete_effect" | "completion_reward" | "hidden_effect" | "effect_tooltip"
            | "effect" | "effects" | "option" | "select_effect" => true,
            "trigger"
            | "triggers"
            | "available"
            | "visible"
            | "allowed"
            | "limit"
            | "target_root_trigger"
            | "target_trigger"
            | "state_trigger" => false,
            _ => return,
        };
        if matches!(name, "effects" | "triggers") && self.norm.contains("/common/scripted_guis/") {
            for callback in fields {
                if let Some(body) = callback.children() {
                    let kind = if effect { "effect" } else { "trigger" };
                    self.keys(
                        effect,
                        &format!("scripted_gui {kind} `{}`", callback.key),
                        body,
                    );
                } else {
                    self.keys(effect, &format!("scripted_gui {name}"), callback.only());
                }
            }
            return;
        }
        if effect {
            self.nested_effects(fields);
        }
        for key in fields {
            let k = key.key;
            let (detail, zh, suggestion) = match (effect, k) {
                (true, "has_war" | "has_completed_focus" | "has_idea") => (
                    format!("trigger-like condition `{k}` appears directly inside an effect context"),
                    format!("条件「{k}」不能直接用作效果"),
                    "limit",
                ),
                (true, "add_building_construction" | "add_extra_state_shared_building_slots") => (
                    format!("state effect `{k}` appears directly inside an effect context; enter a state scope first"),
                    format!("「{k}」需要先进入地区作用域"),
                    "state scope",
                ),
                (
                    false,
                    "add_political_power"
                    | "add_stability"
                    | "add_war_support"
                    | "set_country_flag"
                    | "add_building_construction"
                    | "add_ideas"
                    | "remove_ideas",
                ) => (
                    format!("effect-like command `{k}` appears directly inside a trigger context"),
                    format!("效果「{k}」不能直接用作条件"),
                    "effect",
                ),
                _ => continue,
            };
            self.out.script(
                "warning",
                if effect { "effect" } else { "trigger" },
                "advisory",
                self.path,
                key,
                detail,
                zh,
                vec![suggestion.into()],
            );
        }
        self.keys(effect, name, fields);
    }

    fn typos(&mut self, kind: &str, block: Field<'_>, fields: Fields<'_>, expected: &[&str]) {
        let id = block.field_str("id").unwrap_or("<unknown>");
        for field in fields {
            let key = field.key;
            if expected.iter().any(|k| k.eq_ignore_ascii_case(key)) {
                continue;
            }
            let alias = if kind == "focus" {
                focus_field_alias(key)
            } else {
                None
            };
            if let Some(correct) = alias.or_else(|| closest_critical_field(key, expected)) {
                self.out.script(
                    "error",
                    "reference",
                    "unresolved_reference",
                    self.path,
                    field,
                    format!("{kind} {id} uses unknown near-match field `{key}`; use the exact HOI4 field `{correct}`"),
                    format!("「{id}」中的字段「{key}」应为「{correct}」"),
                    vec![correct.into()],
                );
            }
        }
    }

    fn nested_effects(&mut self, fields: Fields<'_>) {
        for field in fields {
            let Some(inner) = field.children() else {
                continue;
            };
            if field.key == "news_event"
                && inner
                    .into_iter()
                    .any(|f| matches!(f.key, "title" | "desc" | "picture" | "is_triggered_only"))
            {
                self.out.script(
                    "warning",
                    "effect",
                    "advisory",
                    self.path,
                    field,
                    "news_event definition appears inside an effect context; trigger an existing event by id instead".into(),
                    "请通过 ID 触发已有新闻事件".into(),
                    vec!["news_event = { id = ... }".into()],
                );
            }
            if field.key == "modifier" && !self.purpose.is_project_check() {
                self.out.script(
                    "warning",
                    "effect",
                    "advisory",
                    self.path,
                    field,
                    "modifier = { ... } appears inside an effect context; modifiers belong in national spirits (`common/ideas`) or valid modifier fields. A focus completion_reward cannot apply long-term modifiers directly; create an idea and use add_ideas, then remove_ideas at the ending boundary if it is temporary".into(),
                    "请通过民族精神应用持续修正".into(),
                    vec!["add_ideas".into()],
                );
            }
            self.nested_effects(inner);
        }
    }

    fn keys(&mut self, effect: bool, context: &str, fields: Fields<'_>) {
        let Some(index) = self.index else { return };
        for field in fields {
            let key = field.key;
            if effect {
                if index.effects.is_empty() {
                    if self.options.strict_code_index {
                        report_unverifiable_effect_key_at(
                            self.path,
                            context,
                            key,
                            self.out,
                            Some(field),
                        );
                    }
                } else {
                    report_unknown_effect_key_at(
                        self.path,
                        context,
                        key,
                        index,
                        self.out,
                        Some(field),
                    );
                }
            } else if is_indexed_comparison(field, index) {
                continue;
            } else if index.triggers.is_empty() {
                if self.options.strict_code_index {
                    report_unverifiable_trigger_key_at(
                        self.path,
                        context,
                        key,
                        self.out,
                        Some(field),
                    );
                }
            } else {
                report_unknown_trigger_key_at(
                    self.path,
                    context,
                    key,
                    index,
                    self.out,
                    Some(field),
                );
            }
        }
        for field in fields {
            let Some(body) = field.children() else {
                continue;
            };
            let key = field.key;
            let recurse = if effect {
                if index.effects.is_empty() {
                    self.options.strict_code_index
                        && is_effect_scope_key_without_effect_docs_in(key, index)
                } else {
                    is_effect_scope_key_in(key, index) || is_effect_control_block(key)
                }
            } else {
                is_trigger_child_context_in(key, index) || is_trigger_control_block(key)
            };
            if recurse {
                self.keys(effect, context, body)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clausewitz_ast::ClausewitzAst;

    #[test]
    fn trigger_comparisons_resolve_mod_defined_operands_without_hiding_unknown_keys() {
        let mut index = GameIndex::default();
        index.triggers.insert("has_government".into());
        index.ideologies.insert("my_ideology".into());
        index.buildings.insert("my_factory".into());
        let text = "available = {
            if = {
                limit = { has_government = my_ideology }
                my_ideology > 0.35
            }
            OR = { my_factory > 0 my_factory <= 4 }
            unknown_factory > 0
            my_ideology = yes
            unknown_command = yes
        }";
        let mut out = Reporter::default();
        check_script_semantics_with_options(
            Path::new("mod/common/national_focus/compare.txt"),
            text,
            Some(&index),
            ValidationOptions {
                strict_code_index: true,
            },
            &mut out,
        );
        let unknown = out
            .diagnostics
            .iter()
            .filter(|d| d.message.contains("unknown trigger"))
            .map(|d| (d.symbol.as_deref().unwrap(), d.line.unwrap()))
            .collect::<Vec<_>>();
        assert_eq!(
            unknown,
            [
                ("unknown_factory", 7),
                ("my_ideology", 8),
                ("unknown_command", 9)
            ]
        );
    }

    #[test]
    fn coordinates_use_original_utf8_with_bom_crlf_comments_and_quoted_values() {
        let text = "\u{feff}focus_tree = {\r\n# completion_rewrad = ignored\r\n  focus = { id = CHI_test desc = \"汉字 # { x }\" completion_rewrad = { } }\r\n}";
        let ast = ClausewitzAst::parse(text).unwrap();
        assert_eq!(ast.fields[0].span.unwrap().column, 1);
        assert_eq!(ast.fields[0].span.unwrap().byte_start, 3);
        let start = text.rfind("completion_rewrad").unwrap();
        let mut hits = Vec::new();
        ast.walk_fields(&mut |ancestors, f| {
            if f.key == "completion_rewrad" {
                assert_eq!(ancestors, ["focus_tree", "focus"]);
                hits.push(f.span.unwrap());
            }
        });
        assert_eq!(hits.len(), 1);
        let span = hits[0];
        assert_eq!(&text[span.byte_start..span.byte_end], "completion_rewrad");
        assert_eq!(span.byte_start, start);
        assert_eq!(span.line, 3);
        assert_eq!(
            span.column,
            text[..start].rsplit('\n').next().unwrap().chars().count() + 1
        );
        let mut overlay = MemorySourceOverlay::new();
        overlay
            .insert_text(SourceLayer::ProjectMod, "common/national_focus/t.txt", text)
            .unwrap();
        let report = validate_overlay(
            &overlay,
            &GameIndex::default(),
            ValidationOptions::default(),
            ValidationPurpose::ProjectCheck,
            &NeverCancel,
        )
        .unwrap();
        let issue = report
            .diagnostics
            .iter()
            .find(|d| d.symbol.as_deref() == Some("completion_rewrad"))
            .unwrap();
        assert_eq!(issue.span, Some(span));
        assert_eq!(issue.suggestions, ["completion_reward"]);
        assert!(issue.path.as_ref().unwrap().ends_with("t.txt"));
        let json = serde_json::to_string(&issue).unwrap();
        assert_eq!(&serde_json::from_str::<Diagnostic>(&json).unwrap(), issue);
    }

    #[test]
    fn wrong_scope_and_repeated_unknown_keys_keep_locations_after_text_filtering() {
        let mut index = GameIndex::default();
        index.effects.insert("add_stability".into());
        let mut out = Reporter::default();
        check_script_semantics_with_options(
            Path::new("mod/events/demo.txt"),
            "option = {\n name = \"# phantom_effect = yes\"\n add_building_construction = { type = arms_factory }\n wrong_effect = yes\n wrong_effect = no\n}\ntrigger = { add_stability = 1 }",
            Some(&index),
            ValidationOptions::default(),
            &mut out,
        );
        out.deduplicate();
        let lines = |name: &str| {
            out.diagnostics
                .iter()
                .filter(|d| d.symbol.as_deref() == Some(name))
                .map(|d| d.line.unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(lines("wrong_effect"), [4, 5]);
        assert_eq!(lines("add_stability"), [7]);
        assert!(lines("phantom_effect").is_empty());
        assert!(out
            .diagnostics
            .iter()
            .any(|d| d.line == Some(3) && d.suggestions == ["state scope"]));
        out.errors.retain(|e| e.contains("wrong_effect"));
        out.warnings.clear();
        let filtered = out.effective_diagnostics();
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].column, Some(2));
    }
}
