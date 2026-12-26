use super::*;
use std::sync::Arc;

// A production gate evaluates a fixed group of evidence files. Keep one view
// for the duration of the call, including absence, then drop it before the
// next gate. No process-wide cache or stale evidence across executions.
#[derive(Default)]
pub(super) struct GateReports {
    files: BTreeMap<PathBuf, Option<Arc<str>>>,
    #[cfg(test)]
    reads: usize,
}

impl GateReports {
    pub(super) fn read(&mut self, path: &Path) -> EngineResult<Option<Arc<str>>> {
        use std::collections::btree_map::Entry;
        let entry = match self.files.entry(path.to_owned()) {
            Entry::Occupied(entry) => return Ok(entry.get().clone()),
            Entry::Vacant(entry) => entry,
        };
        let text = if path.exists() {
            #[cfg(test)]
            {
                self.reads += 1;
            }
            Some(Arc::from(try_read_utf8_lossy(path)?))
        } else {
            None
        };
        Ok(entry.insert(text).clone())
    }

    pub(super) fn has_required_families(
        &mut self,
        directory: &Path,
        families: &[String],
    ) -> EngineResult<bool> {
        let mut missing = Vec::new();
        for (file, key) in [
            ("capability_audit.json", "required_content_lanes"),
            ("content_audit.json", "required_content_families"),
        ] {
            let Some(text) = self.read(&directory.join(file))? else {
                return Ok(false);
            };
            require_json_array_contains_all(&text, key, families, &mut missing);
        }
        Ok(missing.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_and_family_checks_read_once_per_gate_and_observe_the_next_revision() {
        let root =
            std::env::temp_dir().join(format!("hoi4skill-gate-inputs-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let capability = root.join("capability_audit.json");
        let content = root.join("content_audit.json");
        let families = vec!["events".to_string()];
        std::fs::write(
            &capability,
            r#"{"toolchain_ready":true, "required_content_lanes":["events"]}"#,
        )
        .unwrap();
        std::fs::write(&content, r#"{"required_content_families":["events"]}"#).unwrap();
        let mut reports = GateReports::default();
        let (ok, _) = large_mod_production_gate_report_ok(
            &mut reports,
            "capability_audit",
            &capability,
            "toolchain_ready",
            None,
        )
        .unwrap();
        assert!(ok);
        assert!(reports.has_required_families(&root, &families).unwrap());
        assert_eq!(reports.reads, 2);
        std::fs::write(&content, r#"{"required_content_families":[], "nested":{"required_content_families":["events"]}}"#).unwrap();
        let mut next = GateReports::default();
        assert!(!next.has_required_families(&root, &families).unwrap());
        assert_eq!(next.reads, 2);
        std::fs::remove_file(capability).unwrap();
        std::fs::remove_file(content).unwrap();
        std::fs::remove_dir(root).unwrap();
    }
}
