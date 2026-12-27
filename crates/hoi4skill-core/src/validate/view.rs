//! Read-only validation projection. Keep ownership and serialisation in GameIndex.
//! A projection lives for one request, including all parallel scan chunks.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{collections::HashSet, sync::OnceLock};

pub(super) struct SetView<'a> {
    first: &'a BTreeSet<String>,
    second: Option<&'a BTreeSet<String>>,
    queried: AtomicBool,
    folded: OnceLock<HashSet<String>>,
}
impl<'a> SetView<'a> {
    pub(super) fn single(first: &'a BTreeSet<String>) -> Self {
        Self {
            first,
            second: None,
            queried: AtomicBool::new(false),
            folded: OnceLock::new(),
        }
    }
    pub(super) fn contains(&self, key: &str) -> bool {
        self.second.is_some_and(|s| s.contains(key)) || self.first.contains(key)
    }
    pub(super) fn is_empty(&self) -> bool {
        self.first.is_empty() && self.second.is_none_or(BTreeSet::is_empty)
    }
    pub(super) fn iter(&self) -> impl Iterator<Item = &'a String> + '_ {
        self.first.iter().chain(self.second.into_iter().flatten())
    }
    // Never iterate a hash table for reporting. Small sets and exact hits
    // are cheaper to check directly. Avoid building a table for one-off
    // CLI checks and requests that only have one case-insensitive miss.
    pub(super) fn contains_ascii(&self, key: &str) -> bool {
        if self.contains(key) {
            return true;
        }
        if self.first.len() + self.second.map_or(0, BTreeSet::len) < 64
            || (!self.queried.load(Ordering::Relaxed)
                && !self.queried.swap(true, Ordering::Relaxed))
        {
            return self.iter().any(|s| s.eq_ignore_ascii_case(key));
        }
        self.folded
            .get_or_init(|| self.iter().map(|s| s.to_ascii_lowercase()).collect())
            .contains(&key.to_ascii_lowercase())
    }
}

macro_rules! validation_sets {
    ($($field:ident),+ $(,)?) => {
        pub(super) struct ValidationIndex<'a>{
            pub(super) base: &'a GameIndex,
            project: Option<&'a GameIndex>,
            frozen: Option<&'a crate::snapshot::FrozenLocalisation>,
            $(pub(super) $field: SetView<'a>,)+
        }
        impl<'a> ValidationIndex<'a>{
            fn new(base:&'a GameIndex,project:Option<&'a GameIndex>)->Self{
                Self{base,project,frozen:None,$($field:SetView{second:project.map(|p|&p.$field),..SetView::single(&base.$field)},)+}
            }
        }
    };
}
validation_sets! {
 country_tags, focus_ids, sprites, raw_gfx_names, idea_pictures, event_pictures,
 buildings, resources, ideologies, ideology_types, characters, traits, equipment_types,
 technologies, technology_categories, sub_units, wargoal_types, effects, documented_effect_parameters,
 triggers, documented_dynamic_variables, modifiers, observed_modifiers, ideas, event_ids,
 dynamic_modifiers, dynamic_modifier_variables,
}

impl<'a> ValidationIndex<'a> {
    pub(super) fn single(base: &'a GameIndex) -> Self {
        Self::new(base, None)
    }
    pub(super) fn disk(base: &'a GameIndex, project: &'a GameIndex) -> Self {
        let mut view = Self::new(base, Some(project));
        // The historical validation profile excludes observed base modifiers.
        view.observed_modifiers = SetView::single(&project.observed_modifiers);
        view
    }
    pub(super) fn snapshot(s: &'a IndexSnapshot) -> Self {
        let mut view = Self::new(&s.base, Some(&s.project));
        view.frozen = Some(&s.localisation);
        view
    }
    pub(super) fn roots(&self) -> &'a GameIndex {
        self.project.unwrap_or(self.base)
    }
    // For additive disk roots the reporter checks base localisation separately.
    // Preserve target-only site capture for that mode.
    pub(super) fn has_localisation(&self, key: &str) -> bool {
        self.project
            .is_some_and(|p| p.localisation_entries.contains_key(key))
            || self.frozen.is_some_and(|loc| loc.get(key).is_some())
            || (self.project.is_none() && self.base.localisation_entries.contains_key(key))
    }
    pub(super) fn modifier_definition(
        &self,
        key: &str,
    ) -> Option<&'a crate::game_index::ModifierDefinition> {
        self.project
            .and_then(|p| p.modifier_definitions.get(key))
            .or_else(|| self.base.modifier_definitions.get(key))
    }
    pub(super) fn building_max_level(&self, key: &str) -> Option<&'a i64> {
        self.project
            .and_then(|p| p.building_max_levels.get(key))
            .or_else(|| self.base.building_max_levels.get(key))
    }
    pub(super) fn related(&self, query: &str, kind: Option<&str>) -> String {
        let matches = crate::game_index::related_layer_matches(
            self.base,
            self.project,
            self.frozen.is_none() && self.project.is_some(),
            query,
            kind,
            5,
        );
        crate::cards::render_related(&matches)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn additive_lookup_preserves_the_validation_projection() {
        let mut base = GameIndex::default();
        base.building_max_levels.insert("factory".into(), 1);
        base.observed_modifiers.insert("base_observed".into());
        base.characters = (0..200).map(|i| format!("TAG_{i}")).collect();
        let mut project = GameIndex::default();
        project.building_max_levels.insert("factory".into(), 3);
        project.characters.insert("MOD_name".into());
        let view = ValidationIndex::disk(&base, &project);
        assert_eq!(view.building_max_level("factory"), Some(&3));
        assert!(!view.observed_modifiers.contains("base_observed"));
        assert!(view.characters.contains_ascii("tag_1"));
        assert!(view.characters.contains_ascii("mod_NAME"));
        assert!(!view.characters.contains_ascii("missing"));
        assert_eq!(base.building_max_levels["factory"], 1);
        assert!(!base.characters.contains("MOD_name"));
    }

    #[test]
    #[ignore = "release lookup microbenchmark"]
    fn folded_lookup_cost() {
        use std::{hint::black_box, time::Instant};
        let set = (0..8192)
            .map(|i| format!("Tag_character_{i}"))
            .collect::<BTreeSet<_>>();
        let keys = (0..4096)
            .map(|i| format!("TAG_Character_{}", i * 3))
            .collect::<Vec<_>>();
        let t = Instant::now();
        let slow = keys
            .iter()
            .filter(|key| set.iter().any(|s| s.eq_ignore_ascii_case(black_box(key))))
            .count();
        let linear = t.elapsed();
        let t = Instant::now();
        let table = SetView::single(&set);
        let fast = keys
            .iter()
            .filter(|key| table.contains_ascii(black_box(key)))
            .count();
        let hashed = t.elapsed();
        assert_eq!(slow, fast);
        println!("lookup linear {linear:?} folded including construction {hashed:?} hits {fast}");
    }
}
