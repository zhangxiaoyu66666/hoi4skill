use crate::*;
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};
use SourceLayer::*;

fn index(source: &dyn SourceOverlay) -> Arc<GameIndex> {
    GameIndex::from_overlay(source, GameIndexProfile::Full, &NeverCancel).unwrap()
}

#[test]
fn draft_overrides_disk_and_new_virtual_file_never_needs_staging() {
    let dir = std::env::temp_dir().join(format!("hoi4skill-draft-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let original = dir.join("host-file.txt");
    fs::write(&original, "old_effect = { }").unwrap();
    let disk = FsSourceOverlay::new(&dir);
    assert_eq!(disk.files(&NeverCancel).unwrap().len(), 1);
    let mut source = MemorySourceOverlay::new();
    let path = "common/scripted_effects/test.txt";
    source.insert_disk(ProjectMod, path, &original).unwrap();
    assert!(index(&source).effects.contains("old_effect"));
    source
        .insert_bytes(ProjectMod, path, b"\xef\xbb\xbfnew_effect = { }".as_slice())
        .unwrap();
    source
        .insert_text(
            ProjectMod,
            "events/new.txt",
            "namespace = bad\ncountry_event = { id = bad.1 immediate = { new_effect = yes } }",
        )
        .unwrap();
    let current = index(&source);
    assert!(current.effects.contains("new_effect"));
    assert!(!current.effects.contains("old_effect"));
    let result = validate_overlay(
        &source,
        &current,
        ValidationOptions {
            strict_code_index: true,
        },
        ValidationPurpose::Authoring,
        &NeverCancel,
    )
    .unwrap();
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.contains("new.txt") && e.contains("event namespace")),
        "{:?}",
        result.errors
    );
    assert!(!result.errors.iter().any(|e| e.contains("descriptor.mod")
        || (e.contains("unknown effect") && e.contains("new_effect"))));
    let symbols = build_mod_index_overlay(&source, &NeverCancel).unwrap();
    let impact =
        impact_overlay(&source, &symbols, None, Some(path), 80, 200, &NeverCancel).unwrap();
    assert_eq!(impact.seed_symbols[0].id, "new_effect");
    assert!(impact
        .references
        .iter()
        .any(|r| r.file == "events/new.txt" && r.symbol == "new_effect"));
    assert!(impact
        .affected_files
        .contains(&"events/new.txt".to_string()));
    assert_eq!(fs::read_to_string(&original).unwrap(), "old_effect = { }");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    fs::remove_file(original).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn four_layers_have_one_winner_and_inherited_references_resolve() {
    let mut source = MemorySourceOverlay::new();
    for (layer, tag) in [
        (ProjectMod, "PRJ"),
        (Game, "GAM"),
        (ParentMod, "PAR"),
        (Dlc, "DLC"),
    ] {
        source
            .insert_text(
                layer,
                format!("common/country_tags/{tag}.txt"),
                format!("{tag} = \"{tag}.txt\""),
            )
            .unwrap();
        source
            .insert_text(
                layer,
                "common/country_tags/shared.txt",
                format!(
                    "{} = \"winner.txt\"",
                    if layer == ProjectMod { "WIN" } else { "OLD" }
                ),
            )
            .unwrap();
    }
    source
        .insert_text(
            ParentMod,
            "common/scripted_effects/parent.txt",
            "parent_effect = { }",
        )
        .unwrap();
    source
        .insert_text(
            Dlc,
            "localisation/simp_chinese/base_l_simp_chinese.yml",
            "\u{feff}l_simp_chinese:\n inherited:0 \"父级文本\"",
        )
        .unwrap();
    source
        .insert_text(
            ProjectMod,
            "localisation/simp_chinese/add_l_simp_chinese.yml",
            "\u{feff}l_simp_chinese:\n test_title:0 \"项目文本\"",
        )
        .unwrap();
    source.insert_text(ProjectMod,"events/virtual.txt","add_namespace = v\ncountry_event = { id = v.1 title = inherited immediate = { parent_effect = yes } }").unwrap();
    source
        .insert_bytes(Game, "gfx/test.dds", dds::header())
        .unwrap();
    source.insert_text(ProjectMod,"interface/overlay.gfx","spriteTypes = { spriteType = { name = \"GFX_example\" texturefile = \"gfx/test.dds\" } }").unwrap();
    let current = index(&source);
    for tag in ["PRJ", "GAM", "PAR", "DLC", "WIN"] {
        assert!(current.country_tags.contains(tag), "{tag}");
    }
    assert!(!current.country_tags.contains("OLD"));
    assert_eq!(current.localisation_entries["inherited"], "父级文本");
    assert!(current.sprites.contains("GFX_example"));
    let reporter = validate_overlay(
        &source,
        &current,
        ValidationOptions {
            strict_code_index: true,
        },
        ValidationPurpose::ProjectCheck,
        &NeverCancel,
    )
    .unwrap();
    assert!(
        !reporter
            .errors
            .iter()
            .chain(&reporter.warnings)
            .any(|e| e.contains("parent_effect")
                || e.contains("gfx/test.dds")
                || e.contains("inherited")),
        "{:?} {:?}",
        reporter.errors,
        reporter.warnings
    );
    let expected = ["项目文本", "父级文本"].map(|text| ExpectedText {
        text: text.into(),
        source: "brief".into(),
    });
    let alignment = text_alignment_overlay(&source, expected.into(), &NeverCancel).unwrap();
    assert_eq!(alignment.matched_count(), 1);
    assert_eq!(alignment.missing()[0].expected.text, "父级文本");
    assert_eq!(
        audit_logic_overlay(&source, &NeverCancel)
            .unwrap()
            .event_total,
        1
    );
    assert!(matches!(
        source.insert_text(ProjectMod, "../escape.txt", ""),
        Err(EngineError::InvalidPath(_))
    ));
    assert!(matches!(
        source.insert_text(ProjectMod, r"C:\outside.txt", ""),
        Err(EngineError::InvalidPath(_))
    ));
}

struct ObservedSource {
    inner: MemorySourceOverlay,
    reads: AtomicUsize,
    stop: AtomicBool,
}

impl SourceOverlay for ObservedSource {
    fn files(&self, cancel: &dyn CancelProbe) -> EngineResult<Vec<SourceFile>> {
        self.inner.files(cancel)
    }
    fn read(&self, path: &Path, cancel: &dyn CancelProbe) -> EngineResult<Arc<[u8]>> {
        let bytes = self.inner.read(path, cancel)?;
        self.reads.fetch_add(1, Ordering::Relaxed);
        Ok(bytes)
    }
}

impl CancelProbe for ObservedSource {
    fn is_cancelled(&self) -> bool {
        self.stop.load(Ordering::Relaxed) && self.reads.load(Ordering::Relaxed) > 0
    }
}

fn observed() -> ObservedSource {
    let mut inner = MemorySourceOverlay::new();
    for number in 0..4 {
        inner
            .insert_text(
                ProjectMod,
                format!("common/scripted_effects/{number}.txt"),
                format!("effect_{number} = {{ }}"),
            )
            .unwrap();
    }
    ObservedSource {
        inner,
        reads: AtomicUsize::new(0),
        stop: AtomicBool::new(false),
    }
}

#[test]
fn cancel_probe_interrupts_scan_index_validation_logic_and_impact_during_reads() {
    let source = observed();
    let current = index(&source);
    let symbols = build_mod_index_overlay(&source, &NeverCancel).unwrap();
    source.stop.store(true, Ordering::Relaxed);
    macro_rules! cancelled {
        ($work:expr) => {{
            source.reads.store(0, Ordering::Relaxed);
            assert!(matches!($work, Err(EngineError::Cancelled)));
            assert!(source.reads.load(Ordering::Relaxed) > 0);
        }};
    }
    cancelled!(GameIndex::from_overlay(
        &source,
        GameIndexProfile::Full,
        &source
    ));
    assert_eq!(source.reads.load(Ordering::Relaxed), 1);
    cancelled!(build_mod_index_overlay(&source, &source));
    cancelled!(validate_overlay(
        &source,
        &current,
        ValidationOptions::default(),
        ValidationPurpose::Authoring,
        &source
    ));
    cancelled!(audit_logic_overlay(&source, &source));
    cancelled!(text_alignment_overlay(&source, vec![], &source));
    cancelled!(impact_overlay(
        &source,
        &symbols,
        Some("effect_1"),
        None,
        80,
        200,
        &source
    ));
    assert!(matches!(
        source.files(&AtomicBool::new(true)),
        Err(EngineError::Cancelled)
    ));
}

#[test]
fn incremental_refresh_reuses_unchanged_paths_and_drops_stale_symbols() {
    fn thread_safe<T: Send + Sync>() {}
    thread_safe::<IndexSnapshot>();
    thread_safe::<Arc<GameIndex>>();
    thread_safe::<Arc<dyn SourceOverlay>>();
    thread_safe::<Arc<dyn CancelProbe>>();
    let mut source = observed();
    let snapshot = IndexSnapshot::build(&source, GameIndexProfile::Full, &NeverCancel).unwrap();
    let before = snapshot.index();
    assert_eq!(source.reads.swap(0, Ordering::Relaxed), 4);
    assert!(snapshot.estimated_heap_bytes() > before.estimated_heap_bytes());
    assert!(before.estimated_heap_bytes() > GameIndex::default().estimated_heap_bytes());
    let same = snapshot.updated(&source, &[], &NeverCancel).unwrap();
    assert!(Arc::ptr_eq(&before, &same.index()));
    let changed = "common/scripted_effects/0.txt";
    source
        .inner
        .insert_text(ProjectMod, changed, "changed_effect = { }")
        .unwrap();
    source
        .inner
        .remove("common/scripted_effects/1.txt")
        .unwrap();
    let after = snapshot
        .updated(&source, &[changed.into()], &NeverCancel)
        .unwrap()
        .index();
    assert_eq!(source.reads.load(Ordering::Relaxed), 1);
    assert!(before.effects.contains("effect_0") && before.effects.contains("effect_1"));
    assert!(after.effects.contains("changed_effect") && after.effects.contains("effect_2"));
    assert!(!after.effects.contains("effect_0") && !after.effects.contains("effect_1"));
    assert_eq!(after.effects, index(&source).effects);
    assert!(matches!(
        snapshot.updated(&source, &[changed.into()], &AtomicBool::new(true)),
        Err(EngineError::Cancelled)
    ));
    assert!(Arc::ptr_eq(&before, &snapshot.index()));
}

#[test]
fn cancellation_inside_a_single_large_localisation_file_is_typed() {
    struct Countdown(AtomicUsize);
    impl CancelProbe for Countdown {
        fn is_cancelled(&self) -> bool {
            self.0.fetch_add(1, Ordering::Relaxed) >= 100
        }
    }
    let mut source = MemorySourceOverlay::new();
    source
        .insert_text(
            ProjectMod,
            "localisation/huge.yml",
            " key:0 \"旧版文本\"\n".repeat(10_000),
        )
        .unwrap();
    let probe = Countdown(AtomicUsize::new(0));
    assert!(matches!(
        GameIndex::from_overlay(&source, GameIndexProfile::Validation, &probe),
        Err(EngineError::Cancelled)
    ));
    assert_eq!(probe.0.load(Ordering::Relaxed), 101);
}

#[test]
fn concurrent_requests_keep_index_cache_and_cancellation_independent() {
    let mut files = MemorySourceOverlay::new();
    files
        .insert_text(Game, "common/country_tags/one.txt", "TST = \"country.txt\"")
        .unwrap();
    let base = index(&files);
    let ir: AuthoringIr = serde_json::from_str(r#"{"tag":"TST","prefix":"test"}"#).unwrap();
    let options = ValidationOptions {
        strict_code_index: true,
    };
    std::thread::scope(|threads| {
        let shared = base.clone();
        let request = &ir;
        let stopped = threads.spawn(move || {
            validate_authoring_ir_in_memory(
                request,
                &shared,
                options,
                false,
                &AtomicBool::new(true),
            )
        });
        let active = threads
            .spawn(|| validate_authoring_ir_in_memory(&ir, &base, options, false, &NeverCancel));
        assert_eq!(stopped.join().unwrap(), Err(EngineError::Cancelled));
        assert!(active.join().unwrap().unwrap().errors.is_empty());
    });
    let before = base.estimated_heap_bytes();
    let _ = related_code_symbol_matches(&base, "TSX", Some("country_tag"), 4);
    assert!(base.estimated_heap_bytes() > before);
    let second = index(&files);
    assert_eq!(second.estimated_heap_bytes(), before);
}

#[test]
fn disk_index_keeps_the_read_path_and_legacy_message() {
    use crate::{game_index::collect_game_index_file, GameIndex, GameIndexProfile};
    let root = Path::new("never-created-index-root");
    let file = root.join("common/country_tags/not-found.txt");
    let error = collect_game_index_file(
        &mut GameIndex::default(),
        root,
        &file,
        GameIndexProfile::Validation,
    )
    .unwrap_err();
    assert!(
        matches!(&error, EngineError::Read {path, message} if path == &file && !message.is_empty())
    );
    assert_eq!(
        String::from(error),
        crate::read_utf8_lossy(&file).unwrap_err()
    );
}

#[test]
fn parser_errors_remain_analysis_errors() {
    use crate::clausewitz_ast::ClausewitzAst;
    // Jomini tolerates one missing closing brace at EOF.
    assert!(ClausewitzAst::parse("broken = { value = 1").is_ok());
    let result = ClausewitzAst::parse("broken = \"unterminated");
    assert!(
        matches!(result, Err(EngineError::Analysis(message)) if message.starts_with("Clausewitz parse error:"))
    );
}

#[test]
fn overlay_reducers_keep_manifest_order_across_thread_counts() -> EngineResult<()> {
    let mut source = MemorySourceOverlay::new();
    for n in 0..40 {
        source.insert_text(ProjectMod,format!("events/e{n:02}.txt"),format!("add_namespace = e\ncountry_event = {{ id = e.{n} title = event_title option = {{ name = opt_{n} }} }}"))?;
        source.insert_text(
            ProjectMod,
            format!("localisation/l{n:02}_l_simp_chinese.yml"),
            format!("l_simp_chinese:\n event_title:0 \"title {n}\"\n opt_{n}:0 \"opt\""),
        )?;
        source.insert_text(ProjectMod,format!("interface/s{n:02}.gfx"),format!("spriteTypes = {{ spriteType = {{ name = GFX_n{n} texturefile = \"gfx/{n}.dds\" }} }}"))?;
        source.insert_text(ProjectMod, format!("gfx/{n}.dds"), "short")?;
    }
    let run = |threads| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| -> EngineResult<_> {
                let c = &NeverCancel;
                let root = ModRootResolution {
                    input: ".".into(),
                    root: ".".into(),
                    input_kind: "mod_root".into(),
                };
                let index = build_mod_index_overlay(&source, c)?;
                assert!(index
                    .symbols
                    .iter()
                    .any(|s| s.kind == "event" && s.title.as_deref() == Some("title 39")));
                let ir = import_mod_ir_overlay(&source, 8, true, c)?;
                assert_eq!(ir.events_total, 40);
                let game = GameIndex::from_overlay(&source, GameIndexProfile::Full, c)?;
                let report = validate_overlay(
                    &source,
                    &game,
                    ValidationOptions::default(),
                    ValidationPurpose::ProjectCheck,
                    c,
                )?;
                Ok((
                    serde_json::to_string(&index.symbols).unwrap(),
                    serde_json::to_string(&ir.events).unwrap(),
                    serde_json::to_string(&knowledge_base_refresh_overlay(
                        &source,
                        &BTreeMap::new(),
                        62,
                        c,
                    )?)
                    .unwrap(),
                    serde_json::to_string(&event_chain_graph_overlay(&source, 10, c)?.nodes)
                        .unwrap(),
                    loc_audit_json(&root, &loc_audit_overlay(&source, false, &[], c)?, &[], 500),
                    gfx_audit_json(&root, &gfx_audit_overlay(&source, false, &[], c)?, &[], 500),
                    logic_audit_json(&root, &audit_logic_overlay(&source, c)?, &[], 500),
                    serde_json::to_string(&report.effective_diagnostics()).unwrap(),
                ))
            })
    };
    assert_eq!(run(1)?, run(4)?);
    Ok(())
}

#[test]
fn mod_index_reads_each_winner_once() -> EngineResult<()> {
    let mut source = observed();
    source.inner.insert_text(
        ProjectMod,
        "localisation/l_simp_chinese.yml",
        "l_simp_chinese:\n foo:0 \"名字\"",
    )?;
    source.inner.insert_text(
        ProjectMod,
        "common/national_focus/foo.txt",
        "focus = { id = foo }",
    )?;
    source.inner.insert_text(
        ProjectMod,
        "common/decisions/categories/c.txt",
        "category = { }",
    )?;
    let index = build_mod_index_overlay(&source, &NeverCancel)?;
    assert_eq!(source.reads.load(Ordering::Relaxed), 7);
    assert!(index
        .symbols
        .iter()
        .any(|s| s.kind == "focus" && s.title.as_deref() == Some("名字")));
    Ok(())
}
