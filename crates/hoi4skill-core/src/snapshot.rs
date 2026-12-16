//! Optional per-file contributions for editors that refresh the same index.
//! A one-shot build does not retain these contributions.
use crate::*;
use std::sync::Arc;

type Key = (SourceLayer, PathBuf);
type Contributions = BTreeMap<Key, Arc<GameIndex>>;

fn relevant(file: &SourceFile, profile: GameIndexProfile) -> bool {
    let name = path_key(&file.path);
    (profile != GameIndexProfile::ClausewitzReference && name == "map/definition.csv")
        || (matches!(
            name.rsplit('.').next(),
            Some("txt" | "md" | "gfx" | "yml" | "yaml")
        ) && index_directories(profile).iter().any(|dir| {
            name.strip_prefix(dir)
                .is_some_and(|tail| tail.starts_with('/'))
        }))
}

fn collect(
    view: &SourceView<'_>,
    file: &SourceFile,
    profile: GameIndexProfile,
    index: &mut GameIndex,
) -> EngineResult<()> {
    let path = view.root.join(&file.path);
    collect_index_content(
        index,
        view.root,
        &path,
        profile,
        || view.text(&path),
        view.cancel,
    )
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

impl GameIndex {
    /// Low-memory build. The manifest already reflects replace_path and DLC mounts.
    pub fn from_overlay(
        source: &dyn SourceOverlay,
        profile: GameIndexProfile,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Arc<Self>> {
        let view = SourceView::new(Path::new("."), source, cancel)?;
        let mut index = GameIndex::default();
        let mut base_complete = false;
        for file in &view.files {
            cancel.check()?;
            if !base_complete && file.layer > SourceLayer::Dlc {
                index
                    .modifiers
                    .extend(index.observed_modifiers.iter().cloned());
                base_complete = true;
            }
            if relevant(file, profile) {
                collect(&view, file, profile, &mut index)?;
            }
        }
        if !base_complete {
            index
                .modifiers
                .extend(index.observed_modifiers.iter().cloned());
        }
        finish(index, profile, cancel)
    }
}

/// Immutable, shareable snapshot. Refresh publishes nothing until the new
/// manifest, all changed contributions and derived names have succeeded.
#[derive(Clone)]
pub struct IndexSnapshot {
    index: Arc<GameIndex>,
    parts: Arc<Contributions>,
    profile: GameIndexProfile,
}

impl IndexSnapshot {
    pub fn build(
        source: &dyn SourceOverlay,
        profile: GameIndexProfile,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Self> {
        Self::refresh(None, source, profile, &[], cancel)
    }

    pub fn index(&self) -> Arc<GameIndex> {
        Arc::clone(&self.index)
    }

    /// Pass paths whose bytes changed in place. Additions, removals and
    /// changes of winning layer are also inferred from the new inventory.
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
        let mut parts = Contributions::new();
        let mut dirty = false;
        for file in &view.files {
            cancel.check()?;
            if !relevant(file, profile) {
                continue;
            }
            let key = (file.layer, file.path.clone());
            let previous = old
                .and_then(|s| s.parts.get(&key))
                .filter(|_| !invalidated.contains(&path_key(&file.path)));
            let part = if let Some(part) = previous {
                Arc::clone(part)
            } else {
                dirty = true;
                let mut index = GameIndex::default();
                collect(&view, file, profile, &mut index)?;
                Arc::new(index)
            };
            parts.insert(key, part);
        }
        cancel.check()?;
        if let Some(old) = old.filter(|old| !dirty && old.parts.len() == parts.len()) {
            return Ok(old.clone());
        }
        let mut index = GameIndex::default();
        for ((layer, _), part) in &parts {
            cancel.check()?;
            merge_game_index_layer(&mut index, part, usize::from(*layer > SourceLayer::Dlc));
        }
        Ok(Self {
            index: finish(index, profile, cancel)?,
            parts: Arc::new(parts),
            profile,
        })
    }

    /// Includes the aggregate and all per-path contributions. Counts shared
    /// contributions conservatively when multiple generations are retained.
    pub fn estimated_heap_bytes(&self) -> usize {
        let mut bytes = std::mem::size_of::<GameIndex>() + self.index.estimated_heap_bytes();
        for ((_, path), part) in self.parts.iter() {
            bytes += std::mem::size_of::<GameIndex>()
                + part.estimated_heap_bytes()
                + 2 * std::mem::size_of::<(Key, Arc<GameIndex>)>()
                + path.capacity()
                + 32;
        }
        bytes
    }
}
