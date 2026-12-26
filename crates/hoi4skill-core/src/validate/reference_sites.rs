//! Keep candidate offsets until the cross-file checks finish. No source text
//! or parsed trees survive the per-file pass.
use super::*;

pub(super) type ReferenceSites = BTreeMap<PathBuf, Vec<(Box<str>, SourceSpan)>>;

impl ValidationScan<PathBuf> {
    pub(super) fn capture_sites(
        &mut self,
        path: &Path,
        raw: &str,
        cleaned: &str,
        index: Option<&ValidationIndex<'_>>,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<()> {
        let data = &self.game_data_refs;
        let mut targets = std::collections::HashSet::new();
        // A resolved definition cannot produce a missing-reference report.
        // IDs remain candidates because duplicates are detected across files.
        for refs in [
            &self.ids,
            &self.namespaces,
            &self.idea_picture_refs,
            &self.event_picture_refs,
            &data.buildings,
            &data.resources,
            &data.ideologies,
            &data.traits,
            &data.equipment,
            &data.technologies,
            &data.technology_categories,
            &data.sub_units,
            &data.wargoal_types,
            &data.modifiers,
            &data.dynamic_modifier_variables,
        ] {
            targets.extend(refs.keys().map(String::as_str));
        }
        for (refs, known) in [
            (&self.gfx_refs, index.map(|i| &i.sprites)),
            (&self.tag_refs, index.map(|i| &i.country_tags)),
            (&self.focus_refs, index.map(|i| &i.focus_ids)),
            (&data.ideas, index.map(|i| &i.ideas)),
            (&data.dynamic_modifiers, index.map(|i| &i.dynamic_modifiers)),
        ] {
            targets.extend(
                refs.keys()
                    .map(String::as_str)
                    .filter(|key| !known.is_some_and(|set| set.contains(key))),
            );
        }
        for key in self
            .localisation_refs
            .keys()
            .chain(self.optional_localisation_refs.keys())
        {
            if !index.is_some_and(|i| i.has_localisation(key)) {
                targets.insert(key.as_str());
            }
        }
        targets.extend(
            self.reporter
                .diagnostics
                .iter()
                .filter(|d| d.span.is_none())
                .filter_map(|d| d.symbol.as_deref()),
        );
        if targets.is_empty() {
            return Ok(());
        }
        let mut sites = Vec::new();
        for (line, code) in source_lines(raw).zip(cleaned.lines()) {
            cancel.check()?;
            // strip_comments preserves the original line prefix.
            let Some(prefix) = line.text.get(..code.len()) else {
                continue;
            };
            let mut previous = 0;
            let mut column = 1;
            for value in reference_tokens(prefix) {
                if !targets.contains(value) {
                    continue;
                }
                let pos = value.as_ptr() as usize - line.text.as_ptr() as usize;
                if let Some(field) = assigned_field(&prefix[..pos]) {
                    if (self.tag_refs.contains_key(value) && !COUNTRY_FIELDS.contains(&field))
                        || (self.focus_refs.contains_key(value) && !FOCUS_FIELDS.contains(&field))
                        || (data.ideas.contains_key(value)
                            && !IDEA_FIELDS.contains(&field)
                            && !SWAP_FIELDS.contains(&field))
                        || (data.dynamic_modifiers.contains_key(value)
                            && field != "modifier"
                            && !DYNAMIC_FIELDS.contains(&field))
                    {
                        continue;
                    }
                }
                column += line.text[previous..pos].chars().count();
                previous = pos;
                let byte_start = line.start + pos;
                sites.push((
                    Box::<str>::from(value),
                    SourceSpan {
                        line: line.number,
                        column,
                        byte_start,
                        byte_end: byte_start + value.len(),
                    },
                ));
            }
        }
        if !sites.is_empty() {
            sites.sort_by(|(a, _), (b, _)| a.cmp(b));
            self.sites.insert(path.to_path_buf(), sites);
        }
        Ok(())
    }
}

pub(super) fn assigned_field(prefix: &str) -> Option<&str> {
    let lhs = prefix
        .trim_end_matches('"')
        .trim_end()
        .strip_suffix('=')?
        .trim_end();
    lhs.rsplit(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .next()
}

fn positions<'a>(sites: &'a [(Box<str>, SourceSpan)], key: &str) -> &'a [(Box<str>, SourceSpan)] {
    let first = sites.partition_point(|(s, _)| s.as_ref() < key);
    let tail = &sites[first..];
    &tail[..tail.partition_point(|(s, _)| s.as_ref() == key)]
}

impl Reporter {
    pub(super) fn locate_references(
        &mut self,
        locations: &ReferenceSites,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<()> {
        let mut additional = Vec::new();
        let mut expanded = BTreeSet::new();
        for d in &mut self.diagnostics {
            cancel.check()?;
            if d.span.is_some() {
                continue;
            }
            let (Some(path), Some(key)) = (&d.path, &d.symbol) else {
                continue;
            };
            let Some(sites) = locations.get(Path::new(path)) else {
                continue;
            };
            let mut hits = positions(sites, key);
            if hits.is_empty() && d.category == "localisation" {
                if let Some(id) = key.strip_suffix("_desc") {
                    hits = positions(sites, id);
                }
            }
            let Some((first, rest)) = hits.split_first() else {
                continue;
            };
            d.set_span(first.1);
            // Many checks report the same unresolved name once per use.
            // Expand each message once, before the normal report deduplication.
            if rest.is_empty()
                || !expanded.insert((
                    d.path.as_deref(),
                    d.symbol.as_deref(),
                    d.severity.as_str(),
                    d.raw.as_str(),
                ))
            {
                continue;
            }
            for (_, span) in rest {
                cancel.check()?;
                let mut next = d.clone();
                next.set_span(*span);
                additional.push(next);
            }
        }
        self.diagnostics.extend(additional);
        cancel.check()
    }
}

impl Diagnostic {
    fn set_span(&mut self, span: SourceSpan) {
        self.span = Some(span);
        self.line = Some(span.line);
        self.column = Some(span.column);
    }
}

#[test]
fn repeated_messages_expand_at_most_once_per_location() {
    let path = Path::new("events/repeated.txt");
    let mut reporter = Reporter::default();
    let mut hits = Vec::new();
    for i in 0..128 {
        reporter.emit(
            "warning",
            "event",
            Site {
                path: Some(path),
                symbol: Some("id"),
                ..Site::default()
            },
            "missing id".into(),
        );
        hits.push((
            Box::<str>::from("id"),
            SourceSpan {
                line: i + 1,
                column: 1,
                byte_start: i * 3,
                byte_end: i * 3 + 2,
            },
        ));
    }
    reporter
        .locate_references(&BTreeMap::from([(path.to_owned(), hits)]), &NeverCancel)
        .unwrap();
    assert_eq!(reporter.diagnostics.len(), 128 + 127);
    reporter.deduplicate();
    assert_eq!(reporter.effective_diagnostics().len(), 128);
}
