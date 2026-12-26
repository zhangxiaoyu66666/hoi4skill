use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildingLevelRef<P = PathBuf> {
    pub building: String,
    pub level: i64,
    pub path: P,
}

pub fn add_ref(refs: &mut BTreeMap<String, BTreeSet<PathBuf>>, key: &str, path: &Path) {
    refs.entry(key.to_string())
        .or_default()
        .insert(path.to_path_buf());
}

#[cfg(feature = "cli-workflows")]
pub fn report_unknown_index_refs(
    label: &str,
    refs: &BTreeMap<String, BTreeSet<PathBuf>>,
    known: &BTreeSet<String>,
    reporter: &mut Reporter,
    as_error: bool,
    related_index: Option<(&GameIndex, &str)>,
) {
    let layers = related_index.map(|(index, kind)| (ValidationIndex::single(index), kind));
    let related_index = layers.as_ref().map(|(index, k)| (index, *k));
    report_unknown_index_refs_checked(
        &[],
        &NeverCancel,
        label,
        refs,
        &SetView::single(known),
        reporter,
        as_error,
        related_index,
    )
    .expect("infallible probe");
}

pub(super) fn report_unknown_index_refs_checked<P: PathRef>(
    files: &[PathBuf],
    cancel: &dyn CancelProbe,
    label: &str,
    refs: &BTreeMap<String, BTreeSet<P>>,
    known: &SetView<'_>,
    reporter: &mut Reporter,
    as_error: bool,
    related_index: Option<(&ValidationIndex<'_>, &str)>,
) -> EngineResult<()> {
    for (key, paths) in refs {
        cancel.check()?;
        if !known.contains_ascii(key) {
            let related = related_index
                .map(|(index, kind)| index.related(key, Some(kind)))
                .unwrap_or_default();
            report_paths(
                files,
                reporter,
                ref_category(label),
                key,
                as_error,
                format!("{label} {key} is referenced but not present in game index{related}"),
                paths,
            );
        }
    }
    Ok(())
}

#[cfg(feature = "cli-workflows")]
pub fn report_unknown_index_refs_if_indexed(
    label: &str,
    refs: &BTreeMap<String, BTreeSet<PathBuf>>,
    known: &BTreeSet<String>,
    reporter: &mut Reporter,
    as_error: bool,
    strict_code_index: bool,
    related_index: Option<(&GameIndex, &str)>,
) {
    let layers = related_index.map(|(index, kind)| (ValidationIndex::single(index), kind));
    let related_index = layers.as_ref().map(|(index, k)| (index, *k));
    report_unknown_index_refs_if_indexed_checked(
        &[],
        &NeverCancel,
        label,
        refs,
        &SetView::single(known),
        reporter,
        as_error,
        strict_code_index,
        related_index,
    )
    .expect("infallible probe");
}

pub(super) fn report_unknown_index_refs_if_indexed_checked<P: PathRef>(
    files: &[PathBuf],
    cancel: &dyn CancelProbe,
    label: &str,
    refs: &BTreeMap<String, BTreeSet<P>>,
    known: &SetView<'_>,
    reporter: &mut Reporter,
    as_error: bool,
    strict_code_index: bool,
    related_index: Option<(&ValidationIndex<'_>, &str)>,
) -> EngineResult<()> {
    if known.is_empty() {
        if strict_code_index && !refs.is_empty() {
            for (key, paths) in refs {
                cancel.check()?;
                report_paths(files,
                    reporter,
                    ref_category(label), key, true,
                    format!(
                        "{label} {key} cannot be verified because the strict code index has no `{label}` entries; rebuild the index from the HOI4 game root and required dependency mods"
                    ),
                    paths,
                );
            }
        }
        return Ok(());
    }
    report_unknown_index_refs_checked(
        files,
        cancel,
        label,
        refs,
        known,
        reporter,
        as_error,
        related_index,
    )?;
    Ok(())
}

#[cfg(feature = "cli-workflows")]
pub fn report_dynamic_modifiers_used_as_ideas(
    refs: &BTreeMap<String, BTreeSet<PathBuf>>,
    index: &GameIndex,
    reporter: &mut Reporter,
    strict_code_index: bool,
) {
    report_dynamic_modifiers_used_as_ideas_checked(
        &[],
        &NeverCancel,
        refs,
        &ValidationIndex::single(index),
        reporter,
        strict_code_index,
    )
    .expect("infallible probe");
}

pub(super) fn report_dynamic_modifiers_used_as_ideas_checked<P: PathRef>(
    files: &[PathBuf],
    cancel: &dyn CancelProbe,
    refs: &BTreeMap<String, BTreeSet<P>>,
    index: &ValidationIndex<'_>,
    reporter: &mut Reporter,
    strict_code_index: bool,
) -> EngineResult<()> {
    if !strict_code_index {
        return Ok(());
    }
    for (idea, paths) in refs {
        cancel.check()?;
        if index.dynamic_modifiers.contains(idea) && !index.ideas.contains(idea) {
            report_paths(files,
                reporter,
                "idea", idea, true,
                format!(
                    "dynamic modifier {idea} is used as a national spirit/idea reference; dynamic modifiers must use add_dynamic_modifier/remove_dynamic_modifier/has_dynamic_modifier or the dynamic_modifier_scripted_effect_protocol, not add_ideas/remove_ideas/has_idea/swap_ideas"
                ),
                paths,
            );
        }
    }
    Ok(())
}

fn ref_category(label: &str) -> &'static str {
    match label {
        "idea" => "idea",
        "trait" => "trait",
        "dynamic modifier variable" => "variable",
        _ => "reference",
    }
}

pub(super) fn report_paths<P: PathRef>(
    files: &[PathBuf],
    reporter: &mut Reporter,
    category: &str,
    symbol: &str,
    as_error: bool,
    message: String,
    paths: &BTreeSet<P>,
) {
    let mut resolved = paths.iter().map(|p| p.path(files)).collect::<Vec<_>>();
    resolved.sort_unstable();
    let paths = &resolved;
    let rendered = format!(
        "{message}: {}",
        paths
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    reporter.for_paths(
        if as_error { "error" } else { "warning" },
        category,
        symbol,
        paths,
        rendered,
    );
}

#[cfg(feature = "cli-workflows")]
pub fn warn_building_levels(refs: &[BuildingLevelRef], index: &GameIndex, reporter: &mut Reporter) {
    warn_building_levels_in(&[], refs, &ValidationIndex::single(index), reporter)
}
pub(super) fn warn_building_levels_in<P: PathRef>(
    files: &[PathBuf],
    refs: &[BuildingLevelRef<P>],
    index: &ValidationIndex<'_>,
    reporter: &mut Reporter,
) {
    for reference in refs {
        if let Some(max_level) = index.building_max_level(&reference.building) {
            if reference.level > *max_level {
                reporter.emit(
                    "warning",
                    "reference",
                    Site::symbol(reference.path.path(files), &reference.building),
                    format!(
                        "{}: building type {} level {} exceeds game max_level {}",
                        reference.path.path(files).display(),
                        reference.building,
                        reference.level,
                        max_level
                    ),
                );
            }
        }
    }
}

pub fn is_reference_identifier(value: &str) -> bool {
    is_identifier_like(value) && !is_reserved_reference_value(value)
}

pub fn is_reserved_reference_value(value: &str) -> bool {
    matches!(
        value,
        "yes"
            | "no"
            | "none"
            | "all"
            | "ROOT"
            | "FROM"
            | "PREV"
            | "THIS"
            | "TAG"
            | "random"
            | "owner"
            | "controller"
    ) || value.parse::<i64>().is_ok()
}

pub fn is_modifier_ref_candidate(key: &str) -> bool {
    is_reference_identifier(key)
        && !matches!(
            key,
            "add"
                | "factor"
                | "base"
                | "tag"
                | "limit"
                | "modifier"
                | "days"
                | "value"
                | "icon"
                | "picture"
                | "custom_modifier_tooltip"
                | "allowed"
                | "available"
                | "visible"
                | "ai_will_do"
                | "target_trigger"
                | "state_trigger"
                | "target_root_trigger"
                | "always"
                | "has_war"
                | "has_completed_focus"
                | "has_idea"
                | "has_government"
                | "original_tag"
                | "is_ai"
                | "NOT"
                | "OR"
                | "AND"
        )
}

pub fn is_likely_modifier_assignment_key(key: &str) -> bool {
    key.ends_with("_factor") || key.ends_with("_modifier")
}

pub fn token_candidates(text: &str) -> Vec<&str> {
    reference_tokens(text).collect()
}

pub(super) fn reference_tokens(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':' | '-')))
        .filter(|token| !token.is_empty())
}

pub fn is_known_vanilla_gfx(sprite: &str) -> bool {
    sprite.starts_with("GFX_goal_generic_")
        || sprite.starts_with("GFX_report_event_")
        || sprite.starts_with("GFX_decision_")
        || sprite.starts_with("GFX_idea_")
        || matches!(
            sprite,
            "GFX_goal_unknown"
                | "GFX_report_event_generic"
                | "GFX_decision_category_generic_political_reform"
        )
}

#[cfg(feature = "cli-workflows")]
pub fn is_known_sprite(
    sprite: &str,
    local_sprites: &BTreeSet<String>,
    game_index: Option<&GameIndex>,
) -> bool {
    is_known_sprite_with_options(
        sprite,
        local_sprites,
        game_index,
        ValidationOptions::default(),
    )
}

#[cfg(feature = "cli-workflows")]
pub fn is_known_sprite_with_options(
    sprite: &str,
    local_sprites: &BTreeSet<String>,
    game_index: Option<&GameIndex>,
    options: ValidationOptions,
) -> bool {
    is_known_sprite_with_options_in(
        sprite,
        local_sprites,
        game_index.map(ValidationIndex::single).as_ref(),
        options,
    )
}
pub(super) fn is_known_sprite_with_options_in(
    sprite: &str,
    local_sprites: &BTreeSet<String>,
    game_index: Option<&ValidationIndex<'_>>,
    options: ValidationOptions,
) -> bool {
    let sprite = gfx_sprite_base_name(sprite);
    if options.strict_code_index {
        return local_sprites.contains(sprite)
            || game_index.is_some_and(|index| index.sprites.contains(sprite));
    }
    local_sprites.contains(sprite)
        || game_index.is_some_and(|index| index.sprites.contains(sprite))
        || is_known_vanilla_gfx(sprite)
}

pub fn gfx_sprite_base_name(sprite: &str) -> &str {
    sprite
        .rsplit_once(':')
        .filter(|(_, frame)| !frame.is_empty() && frame.bytes().all(|byte| byte.is_ascii_digit()))
        .map_or(sprite, |(base, _)| base)
}

pub fn is_known_localisation_key(
    key: &str,
    local_keys: &BTreeSet<String>,
    game_index: Option<&GameIndex>,
) -> bool {
    local_keys.contains(key)
        || game_index.is_some_and(|index| index.localisation_entries.contains_key(key))
}

pub fn is_dynamic_tag_ref(tag: &str) -> bool {
    matches!(tag, "TAG" | "ROOT" | "FROM" | "PREV")
}
