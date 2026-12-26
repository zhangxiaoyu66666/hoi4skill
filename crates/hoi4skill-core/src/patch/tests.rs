use super::*;
use crate::*;
use std::sync::atomic::{AtomicBool, Ordering};

fn request() -> AuthoringIr {
    serde_json::from_str(
        r#"{
        "tag":"TST","prefix":"test",
        "scripted_effects":[{"id":"test_launch","body":[]}]
    }"#,
    )
    .unwrap()
}

#[test]
fn authoring_round_trip_without_disk() {
    let base = MemorySourceOverlay::new();
    let old = IndexSnapshot::build(&base, GameIndexProfile::Full, &NeverCancel).unwrap();
    let options = ValidationOptions {
        strict_code_index: true,
    };
    let patch = plan_authoring_ir(
        &base,
        &request(),
        Some(&old.index()),
        options,
        true,
        &NeverCancel,
    )
    .unwrap();
    assert_eq!(patch.edits.len(), 1);
    let json = serde_json::to_string(&patch).unwrap();
    assert_eq!(patch, serde_json::from_str::<PatchSet>(&json).unwrap());
    let new = patch.apply_to_overlay(&base, &NeverCancel).unwrap();
    let snapshot = old
        .updated(&new, &patch.changed_paths().unwrap(), &NeverCancel)
        .unwrap();
    assert!(!old.index().effects.contains("test_launch"));
    assert!(snapshot.index().effects.contains("test_launch"));
    let report = validate_overlay(
        &new,
        &snapshot.index(),
        options,
        ValidationPurpose::ProjectCheck,
        &NeverCancel,
    )
    .unwrap();
    assert!(report.errors.is_empty(), "{report:?}");
    assert!(patch.apply_to_overlay(&new, &NeverCancel).is_err());
    assert!(plan_authoring_ir(
        &new,
        &request(),
        Some(&snapshot.index()),
        options,
        true,
        &NeverCancel
    )
    .unwrap()
    .edits
    .is_empty());
    assert!(base.files(&NeverCancel).unwrap().is_empty());
    assert!(matches!(
        patch.apply_to_overlay(&new, &AtomicBool::new(true)),
        Err(EngineError::Cancelled)
    ));
}

fn create(path: &str) -> FileEdit {
    FileEdit::Create {
        path: path.into(),
        bytes: b"\xef\xbb\xbfheader\n".to_vec(),
        summary: "create".into(),
    }
}

#[test]
fn normalized_paths_diff_and_source_ownership() {
    let mut patch = PatchSet {
        edits: vec![create("z.txt"), create("a.yml")],
    };
    let diff = patch.unified_diff().unwrap();
    assert!(diff.starts_with("--- /dev/null\n+++ b/a.yml\n"), "{diff}");
    assert!(diff.contains("+\u{feff}header"));
    patch.edits.reverse();
    assert_eq!(patch.unified_diff().unwrap(), diff);
    let mut memory = MemorySourceOverlay::new();
    memory
        .insert_text(SourceLayer::ParentMod, "z.txt", "protected")
        .unwrap();
    assert!(patch.apply_to_overlay(&memory, &NeverCancel).is_err());
    for bad in [
        "../escape",
        "C:evil",
        "/abs",
        "z.txt/sub",
        "Z.TXT",
        "a.yml.",
        "aux.txt",
    ] {
        let mut rejected = patch.clone();
        rejected.edits.push(create(bad));
        assert!(rejected.changed_paths().is_err(), "{bad}");
    }
}

#[test]
fn journal_rejects_drift_and_rolls_back_a_partially_installed_set() {
    let root = std::env::temp_dir().join(format!("hoi4skill-patch-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let a = root.join("a");
    let b = root.join("b");
    let c = root.join("new/c");
    fs::write(&a, b"old").unwrap();
    fs::write(&b, b"prior").unwrap();
    let patch = PatchSet {
        edits: vec![
            FileEdit::Replace {
                path: "a".into(),
                before: b"old".to_vec(),
                bytes: b"new".to_vec(),
                summary: "replace".into(),
            },
            FileEdit::Delete {
                path: "b".into(),
                before: b"prior".to_vec(),
                summary: "remove".into(),
            },
            create("new/c"),
        ],
    };
    struct StopAfterWrites(PathBuf, AtomicBool);
    impl CancelProbe for StopAfterWrites {
        fn is_cancelled(&self) -> bool {
            let stop = self.0.exists();
            self.1.store(stop, Ordering::Relaxed);
            stop
        }
    }
    let cancel = StopAfterWrites(c.clone(), AtomicBool::new(false));
    assert_eq!(
        patch.commit_to_disk(&root, &cancel),
        Err(EngineError::Cancelled)
    );
    assert!(cancel.1.load(Ordering::Relaxed));
    assert_eq!(fs::read(&a).unwrap(), b"old");
    assert_eq!(fs::read(&b).unwrap(), b"prior");
    assert!(!root.join("new").exists());
    fs::write(&b, b"updated").unwrap();
    assert!(patch.commit_to_disk(&root, &NeverCancel).is_err());
    assert_eq!(fs::read(&a).unwrap(), b"old");
    fs::write(&b, b"prior").unwrap();
    patch.commit_to_disk(&root, &NeverCancel).unwrap();
    assert_eq!(fs::read(&a).unwrap(), b"new");
    assert!(!b.exists());
    assert_eq!(fs::read(&c).unwrap(), b"\xef\xbb\xbfheader\n");
    fs::remove_file(a).unwrap();
    fs::remove_file(c).unwrap();
    fs::remove_dir(root.join("new")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn all_card_plans_share_the_same_localisation_draft() {
    let mut files = MemorySourceOverlay::new();
    let loc = "localisation/simp_chinese/TST_l_simp_chinese.yml";
    files
        .insert_text(SourceLayer::ParentMod, loc, "l_simp_chinese:\n")
        .unwrap();
    let layout = parse_focus_layout_with_rewards("整训舰队\n", "TST", "demo");
    let focus = plan_focus_layout(&files, &layout, "TST", "demo", None, &NeverCancel).unwrap();
    let next = focus.apply_to_overlay(&files, &NeverCancel).unwrap();
    let cards = parse_cards("事件：军港开放\n描述：开放港口\n选项：确认\n", &["事件"]);
    let events = plan_event_cards(&next, &cards, "TST", "demo", None, &NeverCancel).unwrap();
    let next = events.apply_to_overlay(&next, &NeverCancel).unwrap();
    let cards = parse_cards("民族精神：航海传统\n描述：保留训练\n", &["民族精神"]);
    let ideas = plan_feature_cards(&next, &cards, "TST", "demo", None, &NeverCancel).unwrap();
    let next = ideas.apply_to_overlay(&next, &NeverCancel).unwrap();
    let path = Path::new("localisation/simp_chinese/demo_TST_l_simp_chinese.yml");
    let contents = next.read(path, &NeverCancel).unwrap();
    let text = std::str::from_utf8(&contents).unwrap();
    assert!(text.starts_with('\u{feff}'));
    for title in ["整训舰队", "军港开放", "航海传统"] {
        assert!(text.contains(title), "{text}")
    }
    assert_eq!(
        files.read(Path::new(loc), &NeverCancel).unwrap(),
        next.read(Path::new(loc), &NeverCancel).unwrap()
    );
}

#[test]
fn asset_preview_and_rejected_ir_do_not_publish_changes() {
    let mut files = MemorySourceOverlay::new();
    files
        .insert_bytes(
            SourceLayer::ProjectMod,
            "gfx/interface/原图.dds",
            vec![255, 1, 2],
        )
        .unwrap();
    let mut ir = request();
    ir.asset_renames.insert("原图".into(), "harbor".into());
    let index = IndexSnapshot::build(&files, GameIndexProfile::Full, &NeverCancel).unwrap();
    let patch = plan_authoring_ir(
        &files,
        &ir,
        Some(&index.index()),
        ValidationOptions::default(),
        true,
        &NeverCancel,
    )
    .unwrap();
    let preview = patch
        .preview(
            &files,
            &index,
            ValidationOptions::default(),
            ValidationPurpose::ProjectCheck,
            &NeverCancel,
        )
        .unwrap();
    assert_eq!(
        &*preview
            .overlay
            .read(Path::new("gfx/interface/harbor.dds"), &NeverCancel)
            .unwrap(),
        &[255, 1, 2]
    );
    assert!(preview
        .overlay
        .read(Path::new("gfx/interface/原图.dds"), &NeverCancel)
        .is_err());
    assert!(files
        .read(Path::new("gfx/interface/原图.dds"), &NeverCancel)
        .is_ok());
    assert!(patch.unified_diff().unwrap().contains("Binary files"));
    ir.schema = "unknown".into();
    assert!(plan_authoring_ir(
        &files,
        &ir,
        None,
        ValidationOptions::default(),
        true,
        &NeverCancel
    )
    .is_err());
}

#[test]
fn legacy_writers_create_missing_subdirectories_in_the_transaction() {
    let root = std::env::temp_dir().join(format!("hoi4skill-legacy-writer-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("common/dynamic_modifiers/new.txt");
    assert!(append_unique_blocks(
        &path,
        "",
        &[(
            "tst_bonus".into(),
            "tst_bonus = { }
"
            .into()
        )]
    )
    .unwrap());
    assert!(fs::read_to_string(&path).unwrap().contains("tst_bonus"));
    fs::remove_file(path).unwrap();
    fs::remove_dir(root.join("common/dynamic_modifiers")).unwrap();
    fs::remove_dir(root.join("common")).unwrap();
    fs::remove_dir(&root).unwrap();
}
