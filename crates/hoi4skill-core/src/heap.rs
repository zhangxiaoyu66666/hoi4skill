//! Estimate owned allocations without serialising the index or allocating a copy.
//! Count reserved string/vector capacity. Approximate B-tree nodes at half
//! occupancy with space for child pointers. Does not include allocator overhead.
use crate::game_index::*;
use crate::layered_sources::*;
use std::collections::{BTreeMap, BTreeSet};
use std::mem::size_of;
use std::path::PathBuf;

pub(crate) trait Heap {
    fn heap(&self) -> usize;
}

impl Heap for String {
    fn heap(&self) -> usize {
        self.capacity()
    }
}
impl Heap for PathBuf {
    fn heap(&self) -> usize {
        self.capacity()
    }
}
impl<T: Heap> Heap for std::sync::Arc<T> {
    fn heap(&self) -> usize {
        2 * size_of::<usize>() + size_of::<T>() + (**self).heap()
    }
}
impl<A: Heap, B: Heap> Heap for (A, B) {
    fn heap(&self) -> usize {
        self.0.heap() + self.1.heap()
    }
}
impl Heap for GameIndex {
    fn heap(&self) -> usize {
        self.estimated_heap_bytes()
    }
}
impl Heap for ModifierDefinition {
    fn heap(&self) -> usize {
        self.color_type.as_ref().map_or(0, Heap::heap)
            + self.value_type.as_ref().map_or(0, Heap::heap)
            + self.postfix.as_ref().map_or(0, Heap::heap)
            + self.categories.heap()
    }
}
impl Heap for i64 {
    fn heap(&self) -> usize {
        0
    }
}
impl<T: Heap> Heap for Vec<T> {
    fn heap(&self) -> usize {
        self.capacity() * size_of::<T>() + self.iter().map(Heap::heap).sum::<usize>()
    }
}

fn nodes<T>(len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    (len * 2).max(11) * size_of::<T>() + len.div_ceil(6) * 4 * size_of::<usize>()
}
impl<T: Heap> Heap for BTreeSet<T> {
    fn heap(&self) -> usize {
        nodes::<T>(self.len()) + self.iter().map(Heap::heap).sum::<usize>()
    }
}
impl<K: Heap, V: Heap> Heap for BTreeMap<K, V> {
    fn heap(&self) -> usize {
        nodes::<(K, V)>(self.len()) + self.iter().map(|(k, v)| k.heap() + v.heap()).sum::<usize>()
    }
}
impl Heap for ReplacePathDeclaration {
    fn heap(&self) -> usize {
        self.root.heap() + self.path.heap()
    }
}
impl Heap for ReplacedFileDiagnostic {
    fn heap(&self) -> usize {
        self.hidden_root.heap()
            + self.replaced_by.heap()
            + self.replace_path.heap()
            + self.relative_path.heap()
            + self.content_hash.heap()
    }
}
impl Heap for LayeredScanReport {
    fn heap(&self) -> usize {
        self.mode.heap() + self.declarations.heap() + self.diagnostic_files.heap()
    }
}
impl Heap for CodeSymbolMatch {
    fn heap(&self) -> usize {
        self.symbol.heap()
    }
}

impl GameIndex {
    /// Estimate resident heap at sampling time, including the live query cache.
    /// Charge once per shared Arc, and resample after new symbol queries.
    pub fn estimated_heap_bytes(&self) -> usize {
        // Exhaustive pattern makes adding an unbudgeted field a compile error.
        macro_rules! owned_fields {
            ($($field:ident),+ $(,)?) => {{
                let Self { $($field,)+ related_symbol_cache, suppress_related_symbol_search:_ } = self;
                let owned = 0usize $(+ $field.heap())+;
                let cache = related_symbol_cache.lock().unwrap_or_else(|err|err.into_inner());
                owned + std::mem::size_of_val(&**related_symbol_cache) + 2 * size_of::<usize>()
                    + cache.capacity() * (size_of::<((String,String,usize),Vec<CodeSymbolMatch>)>() + 1)
                    + cache.iter().map(|((kind, query, _), hits)| kind.heap()+query.heap()+hits.heap()).sum::<usize>()
            }}
        }
        owned_fields!(
            game_root,
            indexed_roots,
            country_tags,
            country_name_tags,
            localisation_icon_names,
            focus_ids,
            state_ids,
            state_names,
            province_ids,
            sprites,
            raw_gfx_names,
            focus_goal_sprites,
            idea_pictures,
            event_pictures,
            decision_icons,
            decision_categories,
            decision_category_pictures,
            leader_portraits,
            buildings,
            building_max_levels,
            resources,
            ideologies,
            ideology_types,
            characters,
            traits,
            equipment_types,
            equipment_duplicate_archetypes,
            technologies,
            technology_categories,
            sub_units,
            wargoal_types,
            effects,
            documented_effect_parameters,
            triggers,
            documented_dynamic_variables,
            modifiers,
            modifier_definitions,
            observed_modifiers,
            ideas,
            idea_names,
            event_ids,
            opinion_modifiers,
            dynamic_modifiers,
            dynamic_modifier_variables,
            dynamic_modifier_names,
            dynamic_modifier_effect_tooltips,
            localisation_entries,
            localisation_entry_aliases,
            layered_scan,
        )
    }
}
