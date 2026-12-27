//! Immutable overlay generations. Only the editable project needs per-file data.
use crate::heap::Heap;
use crate::*;

use std::mem::size_of;
use std::sync::{Arc, OnceLock};

#[derive(PartialEq)]
struct Stamp {
    layer: SourceLayer,
    bytes: u64,
    revision: Option<u64>,
}
impl Heap for Stamp {
    fn heap(&self) -> usize {
        0
    }
}

// The public index owns a String per key and value. Keep the read-only
// snapshot's sorted locale table in a single UTF-8 allocation instead. usize
// offsets work across 4 GiB; only index() reconstructs the public BTreeMap.
#[derive(Default)]
pub(crate) struct FrozenLocalisation {
    text: String,
    offsets: Vec<(usize, usize)>,
}
impl Heap for FrozenLocalisation {
    fn heap(&self) -> usize {
        self.text.heap() + self.offsets.capacity() * size_of::<(usize, usize)>()
    }
}
impl FrozenLocalisation {
    fn freeze(
        mut entries: Vec<(String, String)>,
        aliases: &mut Aliases,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Self> {
        use rayon::prelude::*;
        // Each file is already sorted. A stable merge keeps later winners
        // last without inserting every entry into a second temporary tree.
        cancel.check()?;
        entries.par_sort_by(|a, b| a.0.cmp(&b.0));
        let mut bytes = 0;
        for (key, value) in &entries {
            cancel.check()?;
            bytes += key.len() + value.len();
        }
        let mut text = String::with_capacity(bytes);
        let mut offsets = Vec::with_capacity(entries.len());
        let mut entries = entries.into_iter().peekable();
        while let Some((key, value)) = entries.next() {
            cancel.check()?;
            if let Some((_, next)) = entries.peek().filter(|(k, _)| k == &key) {
                if next != &value {
                    aliases.entry(key).or_default().insert(value);
                }
                continue;
            }
            let start = text.len();
            text.push_str(&key);
            offsets.push((start, text.len()));
            text.push_str(&value);
        }
        text.shrink_to_fit();
        offsets.shrink_to_fit();
        Ok(Self { text, offsets })
    }
    fn entry(&self, i: usize) -> (&str, &str) {
        let (start, mid) = self.offsets[i];
        let end = self.offsets.get(i + 1).map_or(self.text.len(), |p| p.0);
        (&self.text[start..mid], &self.text[mid..end])
    }
    pub(crate) fn get(&self, key: &str) -> Option<&str> {
        let i = self
            .offsets
            .binary_search_by(|&(a, b)| self.text[a..b].cmp(key))
            .ok()?;
        Some(self.entry(i).1)
    }
    fn export(&self, cancel: &dyn CancelProbe) -> EngineResult<BTreeMap<String, String>> {
        (0..self.offsets.len())
            .map(|i| {
                cancel.check()?;
                let (k, v) = self.entry(i);
                Ok((k.to_owned(), v.to_owned()))
            })
            .collect()
    }
}
// Maintain the same (layer, path) order as SourceView for a linear merge.
type Manifest = Vec<(PathBuf, Stamp)>;
type Parts = BTreeMap<PathBuf, Arc<FileSymbols>>;

// Empty columns occupy no space in a retained contribution. Both the move
// (cold) and borrowed (editor) reducers use the same schema and ordering.
macro_rules! columns {
    ($($field:ident:$ty:ty),+ $(,)?)=>{
        #[allow(non_camel_case_types)]
        enum Column { $($field($ty)),+ }
        impl Heap for Column {
            fn heap(&self)->usize {match self {$(Self::$field(v)=>v.heap()),+}}
        }
        impl FileSymbols {
            fn take(index:GameIndex, namespaces:Vec<String>)->Self{
                let mut columns=Vec::new();
                $(if !index.$field.is_empty(){ columns.push(Column::$field(index.$field)); })+
                Self { columns,namespaces,entries:Vec::new() }
            }
            fn apply(self,index:&mut GameIndex,cancel:&dyn CancelProbe)->EngineResult<()>{
                for (k,v) in self.entries {cancel.check()?;insert_compact_localisation(index,k,v);}
                for col in self.columns {
                    cancel.check()?;
                    match col {$(Column::$field(v)=>merge_column(&mut index.$field,v,cancel)?),+}
                }
                Ok(())
            }
        }
        impl Column {
            // Never clone dirty trees only to discard them. All contributed
            // columns are covered by the same schema as extraction and merge.
            fn reuse_clean(
                old: &GameIndex,
                dirty:&std::collections::HashSet<std::mem::Discriminant<Column>>,
                cancel:&dyn CancelProbe,
            )->EngineResult<GameIndex>{
                let mut out=GameIndex::default();
                $(
                    cancel.check()?;
                    let tag=std::mem::discriminant(&Self::$field(Default::default()));
                    if !dirty.contains(&tag) {
                        out.$field=old.$field.clone();
                    }
                )+
                Ok(out)
            }
            fn append(&self,index:&mut GameIndex,cancel:&dyn CancelProbe)->EngineResult<()>{
                match self {$(Self::$field(v)=>index.$field.copy_from_part(v,cancel)),+}
            }
        }
    }
}
trait Merge: Clone {
    fn copy_from_part(&mut self, other: &Self, cancel: &dyn CancelProbe) -> EngineResult<()> {
        self.absorb(other.clone(), cancel)
    }
    fn absorb(&mut self, other: Self, cancel: &dyn CancelProbe) -> EngineResult<()>;
}
fn merge_column<T: Merge>(to: &mut T, from: T, cancel: &dyn CancelProbe) -> EngineResult<()> {
    to.absorb(from, cancel)
}
impl<T: Ord + Clone> Merge for BTreeSet<T> {
    fn copy_from_part(&mut self, other: &Self, cancel: &dyn CancelProbe) -> EngineResult<()> {
        for entry in other {
            cancel.check()?;
            self.insert(entry.clone());
        }
        Ok(())
    }
    fn absorb(&mut self, other: Self, cancel: &dyn CancelProbe) -> EngineResult<()> {
        if self.is_empty() {
            *self = other;
            return Ok(());
        }
        for entry in other {
            cancel.check()?;
            self.insert(entry);
        }
        Ok(())
    }
}
impl Merge for BTreeMap<String, ModifierDefinition> {
    fn copy_from_part(&mut self, other: &Self, cancel: &dyn CancelProbe) -> EngineResult<()> {
        for (key, value) in other {
            cancel.check()?;
            self.insert(key.clone(), value.clone());
        }
        Ok(())
    }
    fn absorb(&mut self, other: Self, cancel: &dyn CancelProbe) -> EngineResult<()> {
        if self.is_empty() {
            *self = other;
            return Ok(());
        }
        for (key, value) in other {
            cancel.check()?;
            self.insert(key, value);
        }
        Ok(())
    }
}
impl Merge for BTreeMap<String, i64> {
    fn absorb(&mut self, other: Self, cancel: &dyn CancelProbe) -> EngineResult<()> {
        for (key, value) in other {
            cancel.check()?;
            self.insert(key, value);
        }
        Ok(())
    }
}
impl Merge for BTreeMap<String, BTreeSet<String>> {
    fn absorb(&mut self, other: Self, cancel: &dyn CancelProbe) -> EngineResult<()> {
        for (key, value) in other {
            cancel.check()?;
            self.entry(key).or_default().absorb(value, cancel)?;
        }
        Ok(())
    }
}
impl Merge for BTreeMap<String, String> {
    fn absorb(&mut self, other: Self, cancel: &dyn CancelProbe) -> EngineResult<()> {
        for (key, value) in other {
            cancel.check()?;
            self.insert(key, value);
        }
        Ok(())
    }
}
type Names = BTreeSet<String>;
type Aliases = BTreeMap<String, Names>;
columns! {
    country_tags:Names,country_name_tags:Aliases,localisation_icon_names:Aliases,
    focus_ids:Names,state_ids:BTreeSet<i64>,state_names:BTreeMap<String,i64>,
    province_ids:BTreeSet<i64>,sprites:Names,raw_gfx_names:Names,focus_goal_sprites:Names,
    idea_pictures:Names,event_pictures:Names,decision_icons:Names,decision_categories:Names,
    decision_category_pictures:Names,leader_portraits:Names,buildings:Names,
    building_max_levels:BTreeMap<String,i64>,resources:Names,ideologies:Names,
    ideology_types:Names,characters:Names,traits:Names,equipment_types:Names,
    equipment_duplicate_archetypes:BTreeMap<String,String>,technologies:Names,
    technology_categories:Names,sub_units:Names,wargoal_types:Names,effects:Names,
    documented_effect_parameters:Names,triggers:Names,documented_dynamic_variables:Names,
    modifiers:Names,observed_modifiers:Names,ideas:Names,event_ids:Names,
    modifier_definitions:BTreeMap<String,ModifierDefinition>,
    opinion_modifiers:Names,dynamic_modifiers:Names,dynamic_modifier_variables:Names,
    localisation_entry_aliases:Aliases,
}
struct FileSymbols {
    columns: Vec<Column>,
    // A separate stream preserves the superseded value on a cross-file collision.
    entries: Vec<(String, String)>,
    namespaces: Vec<String>,
}
impl Heap for FileSymbols {
    fn heap(&self) -> usize {
        self.columns.heap() + self.entries.heap() + self.namespaces.heap()
    }
}

fn extract(
    view: &SourceView<'_>,
    file: &SourceFile,
    profile: GameIndexProfile,
) -> EngineResult<FileSymbols> {
    let path = view.root.join(&file.path);
    let key = path_key(&file.path);
    let mut index = GameIndex::default();
    let mut namespaces = Vec::new();
    let mut entries = Vec::new();
    if key.starts_with("localisation/")
        && (key.ends_with(".yml") || key.ends_with(".yaml"))
        && profile != GameIndexProfile::Validation
    {
        let bytes = view.bytes(&path)?;
        let text = String::from_utf8_lossy(&bytes);
        for line in text.trim_start_matches('\u{feff}').lines() {
            view.cancel.check()?;
            collect_localisation_data(&mut index, line, true);
        }
    } else {
        collect_index_content(
            &mut index,
            view.root,
            &path,
            profile,
            || {
                let text = view.text(&path)?;
                if file.layer == SourceLayer::ProjectMod && key.starts_with("events/") {
                    for line in text.lines() {
                        view.cancel.check()?;
                        if let Some(n) = assignment_value(line.trim(), "add_namespace") {
                            namespaces.push(n.to_owned());
                        }
                    }
                }
                Ok(text)
            },
            view.cancel,
        )?;
    }
    if file.layer <= SourceLayer::Dlc {
        index
            .modifiers
            .extend(index.observed_modifiers.iter().cloned());
    }
    entries.extend(std::mem::take(&mut index.localisation_entries));
    let mut part = FileSymbols::take(index, namespaces);
    part.entries = entries;
    Ok(part)
}

fn visit_parts(
    view: &SourceView<'_>,
    profile: GameIndexProfile,
    selected: &[&SourceFile],
    mut visit: impl FnMut(&SourceFile, FileSymbols) -> EngineResult<()>,
) -> EngineResult<()> {
    let work: Vec<_> = selected
        .iter()
        .map(|file| FileWork {
            path: PathBuf::new(),
            bytes: file.bytes,
        })
        .collect();
    ordered_chunks(
        &work,
        view.cancel,
        |c| {
            let mut parts = Vec::new();
            for file in &selected[c.start..c.end] {
                view.cancel.check()?;
                parts.push((*file, extract(view, file, profile)?));
            }
            Ok(parts)
        },
        |chunk| {
            for (file, part) in chunk {
                view.cancel.check()?;
                visit(file, part)?;
            }
            Ok(())
        },
    )
}

fn expand_aliases(
    index: &mut GameIndex,
    profile: GameIndexProfile,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    if profile != GameIndexProfile::Validation {
        let mut extra = std::mem::take(&mut index.localisation_entry_aliases);
        let mut aliases = Vec::with_capacity(index.localisation_entries.len());
        for (key, value) in &index.localisation_entries {
            cancel.check()?;
            let mut names = extra.remove(key).unwrap_or_default();
            names.insert(value.clone());
            aliases.push((key.clone(), names));
        }
        index.localisation_entry_aliases = aliases.into_iter().collect();
    }
    cancel.check()
}

impl GameIndex {
    pub fn from_overlay(
        source: &dyn SourceOverlay,
        profile: GameIndexProfile,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Arc<Self>> {
        let view = SourceView::new(Path::new("."), source, cancel)?;
        let mut selected = Vec::new();
        for f in &view.files {
            cancel.check()?;
            if relevant(&path_key(&f.path), profile) {
                selected.push(f);
            }
        }
        let mut index = Self::default();
        visit_parts(&view, profile, &selected, |_, part| {
            part.apply(&mut index, cancel)
        })?;
        expand_aliases(&mut index, profile, cancel)?;
        finish(index, profile, cancel)
    }
}

pub(crate) fn is_asset(key: &str) -> bool {
    key.starts_with("gfx/")
        || matches!(
            key.rsplit_once('.').map(|(_, ext)| ext),
            Some("dds" | "png" | "tga" | "bmp")
        )
}

#[derive(Clone)]
pub struct IndexSnapshot {
    pub(crate) base: Arc<GameIndex>,
    pub(crate) localisation: Arc<FrozenLocalisation>,
    pub(crate) project: Arc<GameIndex>,
    parts: Arc<Parts>,
    manifest: Arc<Manifest>,
    pub(crate) assets: Arc<BTreeMap<String, PathBuf>>,
    pub(crate) files: Arc<BTreeMap<String, SourceFile>>,
    profile: GameIndexProfile,
    flat: Arc<OnceLock<Arc<GameIndex>>>,
}

impl IndexSnapshot {
    pub fn build(
        source: &dyn SourceOverlay,
        profile: GameIndexProfile,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Self> {
        Self::refresh(None, source, profile, &[], cancel)
    }
    pub fn updated(
        &self,
        source: &dyn SourceOverlay,
        changed: &[PathBuf],
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Self> {
        Self::refresh(Some(self), source, self.profile, changed, cancel)
    }

    fn refresh(
        old: Option<&Self>,
        source: &dyn SourceOverlay,
        profile: GameIndexProfile,
        changed: &[PathBuf],
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Self> {
        let view = SourceView::new(Path::new("."), source, cancel)?;
        let mut invalidated = BTreeSet::new();
        for path in changed {
            cancel.check()?;
            invalidated.insert(path_key(&virtual_path(path)?));
        }
        let mut manifest = Manifest::new();
        let mut previous = old.into_iter().flat_map(|s| s.manifest.iter()).peekable();
        let mut base_files = Vec::new();
        let mut parts = Parts::new();
        let mut files = BTreeMap::new();
        let mut assets = old.map(|s| s.assets.clone()).unwrap_or_default();
        let mut seen_assets = 0;
        let mut base_dirty = old.is_none();
        let mut need = Vec::new();
        let mut changed_parts = Vec::new();
        for f in &view.files {
            cancel.check()?;
            let key = path_key(&f.path);
            if is_asset(&key) {
                seen_assets += 1;
                if assets.get(&key) != Some(&f.path) {
                    Arc::make_mut(&mut assets).insert(key.clone(), f.path.clone());
                }
            }
            if f.layer == SourceLayer::ProjectMod {
                files.insert(key.clone(), f.clone());
            }
            if !relevant(&key, profile) {
                continue;
            }
            let stamp = Stamp {
                layer: f.layer,
                bytes: f.bytes,
                revision: source.file_revision(&f.path),
            };
            let order = (f.layer, &f.path);
            while let Some((_, removed)) = previous.next_if(|(path, old)| (old.layer, path) < order)
            {
                cancel.check()?;
                base_dirty |= removed.layer != SourceLayer::ProjectMod;
            }
            let prior = previous.next_if(|(path, old)| (old.layer, path) == order);
            let dirty = invalidated.contains(&key) || prior.map(|(_, stamp)| stamp) != Some(&stamp);
            if f.layer == SourceLayer::ProjectMod {
                if dirty {
                    need.push(f);
                } else if let Some(part) = old.and_then(|s| s.parts.get(&f.path)) {
                    parts.insert(f.path.clone(), part.clone());
                }
            } else {
                base_dirty |= dirty;
                base_files.push(f);
            }
            manifest.push((f.path.clone(), stamp));
        }
        if seen_assets != assets.len() {
            let mut keep = BTreeSet::new();
            for f in &view.files {
                cancel.check()?;
                keep.insert(path_key(&f.path));
            }
            Arc::make_mut(&mut assets).retain(|key, _| keep.contains(key));
        }
        if let Some(old) = old {
            for (_, stamp) in previous {
                cancel.check()?;
                base_dirty |= stamp.layer != SourceLayer::ProjectMod;
            }
            for (path, part) in old.parts.iter() {
                cancel.check()?;
                if !parts.contains_key(path) {
                    changed_parts.push(part.clone());
                }
            }
            if !base_dirty && need.is_empty() && changed_parts.is_empty() {
                return Ok(Self {
                    assets,
                    files: Arc::new(files),
                    ..old.clone()
                });
            }
        }
        let mut base = GameIndex::default();
        if base_dirty {
            base_files.extend(need);
            need = base_files;
        }
        let mut base_entries = Vec::new();
        visit_parts(&view, profile, &need, |file, mut part| {
            if file.layer == SourceLayer::ProjectMod {
                let part = Arc::new(part);
                changed_parts.push(part.clone());
                parts.insert(file.path.clone(), part);
            } else {
                base_entries.append(&mut part.entries);
                part.apply(&mut base, cancel)?;
            }
            Ok(())
        })?;

        let (base, localisation, mut project, labels) = if let Some(prev) =
            old.filter(|_| !base_dirty)
        {
            let (project, labels) = project_index(&prev.base, &parts, old, changed_parts, cancel)?;
            (
                prev.base.clone(),
                prev.localisation.clone(),
                project,
                labels,
            )
        } else {
            finalize_ideology_derived_modifiers(&mut base);
            finalize_building_derived_modifiers(&mut base);
            finalize_resource_derived_modifiers(&mut base);
            // Project columns don't need the locale pool until name resolution.
            let mut aliases = std::mem::take(&mut base.localisation_entry_aliases);
            let (frozen, columns) = rayon::join(
                || FrozenLocalisation::freeze(base_entries, &mut aliases, cancel),
                || project_index(&base, &parts, None, changed_parts, cancel),
            );
            base.localisation_entry_aliases = aliases;
            let (project, labels) = columns?;
            (Arc::new(base), Arc::new(frozen?), project, labels)
        };
        if labels && profile == GameIndexProfile::Full {
            resolve_labels(&base, &localisation, &mut project, cancel)?;
        }
        cancel.check()?;
        Ok(Self {
            base,
            localisation,
            project: Arc::new(project),
            manifest: Arc::new(manifest),
            parts: Arc::new(parts),
            assets,
            files: Arc::new(files),
            flat: Arc::default(),
            profile,
        })
    }

    /// Materialize the public owned B-tree fields once per generation.
    pub fn index(&self) -> Arc<GameIndex> {
        self.flat
            .get_or_init(|| self.export(&NeverCancel).expect("infallible probe"))
            .clone()
    }

    fn export(&self, cancel: &dyn CancelProbe) -> EngineResult<Arc<GameIndex>> {
        let mut out = (*self.base).clone();
        out.localisation_entries = self.localisation.export(cancel)?;
        out.related_symbol_cache = Arc::default();
        let mut project = (*self.project).clone();
        for (k, v) in std::mem::take(&mut project.localisation_entries) {
            cancel.check()?;
            insert_compact_localisation(&mut out, k, v);
        }
        out.idea_names = std::mem::take(&mut project.idea_names);
        out.dynamic_modifier_names = std::mem::take(&mut project.dynamic_modifier_names);
        out.dynamic_modifier_effect_tooltips =
            std::mem::take(&mut project.dynamic_modifier_effect_tooltips);
        FileSymbols::take(project, vec![]).apply(&mut out, cancel)?;
        if self.profile == GameIndexProfile::Full {
            for id in &out.ideas {
                cancel.check()?;
                out.idea_names
                    .entry(id.clone())
                    .or_default()
                    .insert(id.clone());
            }
        }
        expand_aliases(&mut out, self.profile, cancel)?;
        Ok(Arc::new(out))
    }

    pub(crate) fn extend_context(
        &self,
        files: &mut Vec<PathBuf>,
        ids: &mut BTreeMap<String, BTreeSet<crate::validate::FileId>>,
        namespaces: &mut BTreeMap<String, BTreeSet<crate::validate::FileId>>,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<()> {
        if ids.is_empty() && namespaces.is_empty() {
            return cancel.check();
        }
        for (path, part) in self.parts.iter() {
            let mut resolved = None;
            let mut file_id = || {
                *resolved.get_or_insert_with(|| {
                    let full = Path::new(".").join(path);
                    let pos = files.iter().position(|p| p == &full).unwrap_or_else(|| {
                        files.push(full);
                        files.len() - 1
                    });
                    crate::validate::FileId(pos as u32)
                })
            };
            cancel.check()?;
            for col in &part.columns {
                if let Column::focus_ids(known) | Column::event_ids(known) = col {
                    for (id, paths) in ids.iter_mut() {
                        cancel.check()?;
                        if known.contains(id) {
                            paths.insert(file_id());
                        }
                    }
                }
            }
            for namespace in &part.namespaces {
                cancel.check()?;
                if let Some(paths) = namespaces.get_mut(namespace) {
                    paths.insert(file_id());
                }
            }
        }
        Ok(())
    }
    pub fn estimated_heap_bytes(&self) -> usize {
        self.base.heap()
            + self.localisation.heap()
            + self.project.heap()
            + self.parts.heap()
            + self.manifest.heap()
            + self.files.heap()
            + self.assets.heap()
            + 2 * size_of::<usize>()
            + size_of::<OnceLock<Arc<GameIndex>>>()
            + self.flat.get().map_or(0, Heap::heap)
    }
}

impl Heap for SourceFile {
    fn heap(&self) -> usize {
        self.path.capacity()
    }
}

// Rebuild only dirty columns, in path order. A deletion must reveal earlier
// contributors to a map key and preserve a set member owned by another file.
fn project_index(
    base: &GameIndex,
    parts: &Parts,
    old: Option<&IndexSnapshot>,
    changes: Vec<Arc<FileSymbols>>,
    cancel: &dyn CancelProbe,
) -> EngineResult<(GameIndex, bool)> {
    use std::mem::discriminant;
    let mut dirty = std::collections::HashSet::new();
    let mut loc = old.is_none();
    let mut labels = loc;
    let mut modifiers = loc;
    let mut equipment = loc;
    for part in changes {
        cancel.check()?;
        loc |= !part.entries.is_empty();
        for col in &part.columns {
            dirty.insert(discriminant(col));
            match col {
                Column::ideas(_)
                | Column::sprites(_)
                | Column::dynamic_modifiers(_)
                | Column::effects(_)
                | Column::localisation_icon_names(_) => labels = true,
                Column::ideologies(_)
                | Column::resources(_)
                | Column::buildings(_)
                | Column::modifiers(_) => modifiers = true,
                Column::equipment_duplicate_archetypes(_) | Column::equipment_types(_) => {
                    equipment = true
                }
                _ => {}
            }
        }
    }
    labels |= loc;
    let mut project = GameIndex::default();
    if let Some(prev) = old {
        let prior = &prev.project;
        project = Column::reuse_clean(prior, &dirty, cancel)?;
        if !loc {
            project.localisation_entries = prior.localisation_entries.clone();
        }
        if !labels {
            project.idea_names = prior.idea_names.clone();
            project.dynamic_modifier_names = prior.dynamic_modifier_names.clone();
            project.dynamic_modifier_effect_tooltips =
                prior.dynamic_modifier_effect_tooltips.clone();
        }
    }
    if loc {
        project.localisation_entry_aliases.clear();
    }
    if labels {
        project.localisation_icon_names.clear();
    }
    if equipment {
        project.equipment_types.clear();
    }
    if modifiers {
        project.modifiers.clear();
    }
    for part in parts.values() {
        cancel.check()?;
        if loc {
            for (k, v) in &part.entries {
                cancel.check()?;
                insert_compact_localisation(&mut project, k.clone(), v.clone());
            }
        }
        for col in &part.columns {
            if old.is_none()
                || dirty.contains(&discriminant(col))
                || matches!(col,Column::localisation_icon_names(_) if labels)
                || matches!(col,Column::equipment_types(_) if equipment)
                || matches!(col,Column::modifiers(_) if modifiers)
                || matches!(col,Column::localisation_entry_aliases(_) if loc)
            {
                col.append(&mut project, cancel)?;
            }
        }
    }
    if modifiers {
        finalize_ideology_derived_modifiers(&mut project);
        finalize_building_derived_modifiers(&mut project);
        finalize_resource_derived_modifiers(&mut project);
    }
    if equipment {
        let mut merged = GameIndex {
            equipment_types: base.equipment_types.clone(),
            equipment_duplicate_archetypes: base.equipment_duplicate_archetypes.clone(),
            ..Default::default()
        };
        merged
            .equipment_types
            .extend(project.equipment_types.iter().cloned());
        merged
            .equipment_duplicate_archetypes
            .extend(project.equipment_duplicate_archetypes.clone());
        finalize_equipment_derived_types(&mut merged);
        project.equipment_types = merged
            .equipment_types
            .difference(&base.equipment_types)
            .cloned()
            .collect();
    }
    Ok((project, labels))
}

fn resolve_labels(
    base: &GameIndex,
    localisation: &FrozenLocalisation,
    project: &mut GameIndex,
    cancel: &dyn CancelProbe,
) -> EngineResult<()> {
    // The three name tables are independent. Borrow both layers, keeping
    // only translated idea aliases until export restores ID -> {ID}.
    let lookup = |key: &str| {
        project
            .localisation_entries
            .get(key)
            .map(String::as_str)
            .or_else(|| localisation.get(key))
    };
    let (icons, ideas) = rayon::join(
        || {
            extend_localised_names(
                base.sprites.union(&project.sprites),
                lookup,
                clean_localisation_icon_label,
                false,
                &mut project.localisation_icon_names,
                cancel,
            )
        },
        || {
            extend_localised_names(
                base.ideas.union(&project.ideas),
                lookup,
                clean_dynamic_modifier_label,
                false,
                &mut project.idea_names,
                cancel,
            )
        },
    );
    icons?;
    ideas?;
    let modifiers = base.dynamic_modifiers.union(&project.dynamic_modifiers);
    extend_localised_names(
        modifiers.clone(),
        lookup,
        clean_dynamic_modifier_label,
        true,
        &mut project.dynamic_modifier_names,
        cancel,
    )?;
    extend_modifier_tooltips(
        base.effects.union(&project.effects),
        modifiers,
        lookup,
        &mut project.dynamic_modifier_effect_tooltips,
        cancel,
    )?;
    Ok(())
}
fn relevant(name: &str, profile: GameIndexProfile) -> bool {
    (profile != GameIndexProfile::ClausewitzReference && name == "map/definition.csv")
        || (matches!(
            name.rsplit('.').next(),
            Some("txt" | "md" | "gfx" | "yml" | "yaml")
        ) && index_directories(profile).iter().any(|dir| {
            name.strip_prefix(dir)
                .is_some_and(|tail| tail.starts_with('/'))
        }))
}

fn finish(
    mut index: GameIndex,
    profile: GameIndexProfile,
    cancel: &dyn CancelProbe,
) -> EngineResult<Arc<GameIndex>> {
    cancel.check()?;
    finalize_ideology_derived_modifiers(&mut index);
    finalize_building_derived_modifiers(&mut index);
    finalize_resource_derived_modifiers(&mut index);
    finalize_equipment_derived_types(&mut index);
    if profile == GameIndexProfile::Full {
        finalize_localisation_icon_names_with_cancel(&mut index, cancel)?;
        finalize_dynamic_modifier_localisation_with_cancel(&mut index, cancel)?;
    }
    cancel.check()?;
    Ok(Arc::new(index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use SourceLayer::*;
    fn compare(source: &MemorySourceOverlay, snapshot: &IndexSnapshot) {
        let cold = IndexSnapshot::build(source, snapshot.profile, &NeverCancel).unwrap();
        let direct = GameIndex::from_overlay(source, snapshot.profile, &NeverCancel).unwrap();
        let bytes =
            |i: &GameIndex| bincode::serde::encode_to_vec(i, bincode::config::standard()).unwrap();
        assert_eq!(bytes(&snapshot.index()), bytes(&cold.index()));
        assert_eq!(bytes(&snapshot.index()), bytes(&direct));
    }
    #[test]
    fn frozen_baseline_and_revision_invalidation() -> EngineResult<()> {
        let mut s = MemorySourceOverlay::new();
        s.insert_text(Game, "localisation/game.yml", " key:0 \"a\"\n key:0 \"b\"")?;
        s.insert_text(
            Dlc,
            "common/ideas/base.txt",
            "ideas = { country = { test_idea = {} } }",
        )?;
        s.insert_text(
            ParentMod,
            "localisation/parent.yml",
            " key:0 \"c\"\n test_idea:0 \"before\"",
        )?;
        s.insert_text(
            ProjectMod,
            "localisation/p.yml",
            " key:0 \"d\"\n test_idea:0 \"after\"",
        )?;
        s.insert_text(ProjectMod, "common/scripted_effects/a.txt", "a = {}")?;
        s.insert_text(ProjectMod, "common/scripted_effects/b.txt", "a = {}")?;
        s.insert_text(Game, "gfx/old.dds", "x")?;
        for profile in [GameIndexProfile::Full, GameIndexProfile::Validation] {
            let mut s = s.clone();
            let a = IndexSnapshot::build(&s, profile, &NeverCancel)?;
            compare(&s, &a);
            if profile == GameIndexProfile::Full {
                assert_eq!(a.index().localisation_entry_aliases["key"].len(), 4);
            }
            s.insert_text(ProjectMod, "common/scripted_effects/a.txt", "b = {}")?;
            let b = a.updated(&s, &[], &NeverCancel)?;
            assert!(Arc::ptr_eq(&a.base, &b.base));
            assert!(Arc::ptr_eq(&a.assets, &b.assets));
            assert!(b.index().effects.contains("a") && b.index().effects.contains("b"));
            compare(&s, &b);
            s.remove("localisation/p.yml")?;
            s.remove("gfx/old.dds")?;
            let c = b.updated(&s, &[], &NeverCancel)?;
            assert!(c.assets.is_empty());
            compare(&s, &c);
            s.insert_text(ProjectMod, "localisation/parent.yml", " key:0 \"z\"")?;
            let d = c.updated(&s, &[], &NeverCancel)?;
            assert!(!Arc::ptr_eq(&c.base, &d.base));
            compare(&s, &d);
        }
        Ok(())
    }

    #[test]
    fn borrowed_validation_and_compatibility_export_agree() -> EngineResult<()> {
        let mut s = MemorySourceOverlay::new();
        s.insert_text(
            Game,
            "common/ideas/g.txt",
            "ideas = { country = { idea_x = {} } }",
        )?;
        s.insert_text(
            ParentMod,
            "common/ideas/p.txt",
            "ideas = { country = { idea_y = {} } }",
        )?;
        s.insert_text(
            Dlc,
            "localisation/l_english.yml",
            " idea_x:0 \"Title\"\n focus_a:0 \"Focus\"\n focus_a_desc:0 \"Desc\"\n",
        )?;
        s.insert_text(
            ProjectMod,
            "common/ideas/m.txt",
            "ideas = { country = { idea_z = {} } }",
        )?;
        s.insert_text(ProjectMod,"common/national_focus/a.txt",
        "focus_tree = {\n focus = {\n id = focus_a\n completion_reward = {\n add_ideas = idea_x\n add_ideas = idea_z\n add_ideas = idea_unknown\n }\n }\n}")?;
        for profile in [GameIndexProfile::Validation, GameIndexProfile::Full] {
            let snapshot = IndexSnapshot::build(&s, profile, &NeverCancel)?;
            let options = ValidationOptions {
                strict_code_index: true,
            };
            let purpose = ValidationPurpose::ProjectCheck;
            let layered = validate_snapshot(&s, &snapshot, options, purpose, &NeverCancel)?;
            assert!(snapshot.flat.get().is_none());
            let flat = validate_overlay(&s, &snapshot.index(), options, purpose, &NeverCancel)?;
            assert_eq!(
                serde_json::to_string(&layered.effective_diagnostics()).unwrap(),
                serde_json::to_string(&flat.effective_diagnostics()).unwrap()
            );
            assert!(flat.errors.iter().any(|m| m.contains("idea_unknown")));
        }
        Ok(())
    }

    struct Trip(AtomicUsize, usize);
    impl CancelProbe for Trip {
        fn is_cancelled(&self) -> bool {
            self.0.fetch_add(1, Ordering::Relaxed) >= self.1
        }
    }
    #[test]
    fn compact_heap_and_cancellable_reductions() -> EngineResult<()> {
        let mut s = MemorySourceOverlay::new();
        for n in 0..50 {
            let yml = (0..250)
                .map(|i| format!(" key_{n}_{i}:0 \"some longer text for the fixture\"\n"))
                .collect::<String>();
            s.insert_text(Game, format!("localisation/{n}.yml"), yml)?;
        }
        s.insert_text(ProjectMod, "localisation/p.yml", " foo:0 \"bar\"")?;
        let p = GameIndexProfile::Full;
        let probe = || Trip(AtomicUsize::new(0), 500);
        assert!(matches!(
            IndexSnapshot::build(&s, p, &probe()),
            Err(EngineError::Cancelled)
        ));
        let a = IndexSnapshot::build(&s, p, &NeverCancel)?;
        let compact = a.estimated_heap_bytes();
        let public = a.index().estimated_heap_bytes();
        assert!(compact < public);
        assert!(a.estimated_heap_bytes() >= compact + public);
        s.insert_text(
            ProjectMod,
            "localisation/p.yml",
            " foo:0 \"new\"\n".repeat(5000),
        )?;
        assert!(matches!(
            a.updated(&s, &[], &probe()),
            Err(EngineError::Cancelled)
        ));
        assert_eq!(a.index().localisation_entries["foo"], "bar");
        Ok(())
    }
    #[test]
    fn targets_use_the_cached_inventory_and_duplicate_context() -> EngineResult<()> {
        struct ReadOne(MemorySourceOverlay);
        impl SourceOverlay for ReadOne {
            fn files(&self, _: &dyn CancelProbe) -> EngineResult<Vec<SourceFile>> {
                panic!("unexpected enumeration")
            }
            fn read(&self, path: &Path, cancel: &dyn CancelProbe) -> EngineResult<Arc<[u8]>> {
                assert!(path.ends_with("a.txt"));
                self.0.read(path, cancel)
            }
        }
        let mut s = MemorySourceOverlay::new();
        for name in ["a", "b"] {
            s.insert_text(
                ProjectMod,
                format!("common/national_focus/{name}.txt"),
                "focus = { id = duplicate }",
            )?;
        }
        let snapshot = IndexSnapshot::build(&s, GameIndexProfile::Full, &NeverCancel)?;
        let report = validate_overlay_targets(
            &ReadOne(s),
            &snapshot,
            &["common/national_focus/a.txt".into()],
            ValidationOptions::default(),
            ValidationPurpose::ProjectCheck,
            &NeverCancel,
        )?;
        assert!(snapshot.flat.get().is_none());
        assert!(report
            .warnings
            .iter()
            .any(|m| m.contains("duplicate high-risk id duplicate")));
        Ok(())
    }
}
