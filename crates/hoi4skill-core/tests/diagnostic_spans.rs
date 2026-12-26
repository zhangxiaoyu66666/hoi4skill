use hoi4skill_core::{
    overlay::{
        CancelProbe, EngineResult, MemorySourceOverlay, NeverCancel, SourceFile, SourceLayer,
        SourceOverlay,
    },
    validation::{
        validate_overlay, Diagnostic, Reporter, SourceSpan, ValidationOptions, ValidationPurpose,
    },
    GameIndex,
};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};

fn run(source: &dyn SourceOverlay, purpose: ValidationPurpose) -> Reporter {
    let mut index = GameIndex::default();
    index.ideas.insert("known_idea".into());
    index.dynamic_modifiers.insert("known_mod".into());
    index.modifiers.insert("known_modifier".into());
    index.event_ids.insert("test.1".into());
    validate_overlay(
        source,
        &index,
        ValidationOptions {
            strict_code_index: true,
        },
        purpose,
        &NeverCancel,
    )
    .unwrap()
}

fn validate(file: &str, text: &str) -> Reporter {
    let mut source = MemorySourceOverlay::new();
    source
        .insert_text(SourceLayer::ProjectMod, file, text)
        .unwrap();
    run(&source, ValidationPurpose::Authoring)
}

fn check<'a>(
    report: &'a Reporter,
    text: &str,
    line: usize,
    token: &str,
    category: &str,
    code: &str,
) -> &'a Diagnostic {
    let prior = text
        .split_inclusive('\n')
        .take(line - 1)
        .map(str::len)
        .sum::<usize>();
    let row = text.lines().nth(line - 1).unwrap();
    let start = row.find(token).unwrap();
    let column = row[..start].trim_start_matches('\u{feff}').chars().count() + 1;
    let span = SourceSpan {
        line,
        column,
        byte_start: prior + start,
        byte_end: prior + start + token.len(),
    };
    let d = report
        .effective_diagnostics()
        .into_iter()
        .find(|d| d.span == Some(span) && d.code == code)
        .unwrap_or_else(|| panic!("expected {token} at {span:?} with {code}, got {report:#?}"));
    assert_eq!((d.line, d.column), (Some(line), Some(column)));
    assert_eq!(d.category, category);
    assert!(!d.message_zh.is_empty() && !d.classification.is_empty() && !d.raw_evidence.is_empty());
    assert!(d.path.as_ref().is_some_and(|path| !path.is_empty()));
    d
}

const LOC: &str = "localisation/simp_chinese/test_l_simp_chinese.yml";

#[test]
fn localisation_header_bom_duplicate_and_mod_name() {
    let text =
        "\r\n# 跳过注释\r\n   key:0 \"甲\"\r\n   key:0 \"乙\"\r\n   test_mod_name:0 \"模组\"";
    let out = validate(LOC, text);
    let bom = check(
        &out,
        text,
        1,
        "",
        "localisation",
        "localisation_bom_missing",
    );
    assert_eq!(bom.message_zh, "本地化文件缺少 UTF-8 BOM");
    check(
        &out,
        text,
        3,
        "key:0 \"甲\"",
        "localisation",
        "localisation_header_missing",
    );
    check(
        &out,
        text,
        4,
        "key",
        "localisation",
        "localisation_duplicate_key",
    );
    check(
        &out,
        text,
        5,
        "test_mod_name",
        "localisation",
        "localisation_mod_name",
    );
}

#[test]
fn localisation_token_ranges_refer_to_source_before_unescaping() {
    let text="\u{feff}l_simp_chinese:\r\n key:0 \"汉😀\\n\\\"【人名】 §Y颜色\"\r\n tag:0 \"汉 [ZZZ.GetName] £foo\"\r\n var:0 \"值 $\"";
    let out = validate(LOC, text);
    for (line, token) in [(2, "【人名】"), (2, "§Y"), (4, "$")] {
        let d = check(
            &out,
            text,
            line,
            token,
            "localisation",
            "localisation_token_invalid",
        );
        assert_eq!(d.raw_evidence, token);
    }
    check(
        &out,
        text,
        3,
        "[ZZZ.GetName]",
        "localisation",
        "country_tag_missing",
    );
    check(
        &out,
        text,
        3,
        "£foo",
        "localisation",
        "localisation_reference_missing",
    );
}

#[test]
fn script_references_preserve_bom_crlf_and_all_filtered_sites() {
    let text =
        concat!("\u{feff}# ZZZ 与 missing_idea 不在这里\r\n",
        "focus_tree = {\r\n focus = {\r\n  id = my_test\r\n  icon = GFX_missing_demo\r\n",
        "  prerequisite = { focus = missing_focus }\r\n",
        "  completion_reward = {\r\n   other = missing_idea tag = ZZZ\r\n   add_ideas = missing_idea\r\n",
        "   add_dynamic_modifier = { modifier = missing_dynamic }\r\n",
        "   country_event = { id = test.42 }\r\n   remove_ideas = missing_idea\r\n  }\r\n }\r\n}");
    let out = validate("common/national_focus/test.txt", text);
    check(&out, text, 4, "my_test", "focus", "focus_field_required");
    check(
        &out,
        text,
        5,
        "GFX_missing_demo",
        "gfx",
        "gfx_reference_missing",
    );
    check(
        &out,
        text,
        6,
        "missing_focus",
        "reference",
        "definition_reference_missing",
    );
    check(&out, text, 8, "ZZZ", "country_tag", "country_tag_missing");
    check(
        &out,
        text,
        10,
        "missing_dynamic",
        "reference",
        "definition_reference_missing",
    );
    check(
        &out,
        text,
        11,
        "test.42",
        "reference",
        "definition_reference_missing",
    );
    let mut filtered = out.filtered(out.errors.to_vec(), out.warnings.to_vec());
    filtered.errors.retain(|s| s.contains("missing_idea"));
    filtered.warnings.clear();
    assert_eq!(filtered.errors.len(), 1);
    assert_eq!(filtered.effective_diagnostics().len(), 2);
    for line in [9, 12] {
        check(
            &filtered,
            text,
            line,
            "missing_idea",
            "idea",
            "idea_reference_missing",
        );
    }
    let empty = filtered.filtered(vec!["foreign".into()], vec![]);
    assert!(empty.errors.is_empty() && empty.effective_diagnostics().is_empty());
}

#[test]
fn dynamic_modifier_key_and_generation_marker_use_the_original_line() {
    let text="\u{feff}# unknown_modifier\r\nmy_dynamic = {\r\n  unknown_modifier = 1\r\n}\r\n# TODO unmapped line";
    let out = validate("common/dynamic_modifiers/demo.txt", text);
    check(
        &out,
        text,
        3,
        "unknown_modifier",
        "reference",
        "definition_reference_missing",
    );
    check(
        &out,
        text,
        5,
        "TODO unmapped line",
        "general",
        "generation_marker_unresolved",
    );
}

#[derive(Default)]
struct CountedSource {
    files: MemorySourceOverlay,
    headers: AtomicUsize,
    reads: AtomicUsize,
}

impl SourceOverlay for CountedSource {
    fn files(&self, cancel: &dyn CancelProbe) -> EngineResult<Vec<SourceFile>> {
        self.files.files(cancel)
    }
    fn read(&self, path: &Path, cancel: &dyn CancelProbe) -> EngineResult<Arc<[u8]>> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.files.read(path, cancel)
    }
    fn read_prefix(
        &self,
        path: &Path,
        limit: usize,
        cancel: &dyn CancelProbe,
    ) -> EngineResult<Vec<u8>> {
        assert_eq!(limit, 128);
        self.headers.fetch_add(1, Ordering::Relaxed);
        self.files.read_prefix(path, limit, cancel)
    }
}

#[test]
fn texture_fields_keep_locations_and_share_one_header_read() {
    let text = concat!(
        "\u{feff}spriteTypes = {\r\n",
        " spriteType = { name = \"GFX_甲\" texturefile = \"gfx/missing.dds\" }\r\n",
        " spriteType = { name = GFX_b textureFile = \"gfx/broken.dds\" }\r\n",
        " spriteType = { name = GFX_c texturefile = \"gfx/broken.dds\" }\r\n}"
    );
    let mut source = CountedSource::default();
    source
        .files
        .insert_text(SourceLayer::ProjectMod, "interface/icons.gfx", text)
        .unwrap();
    source
        .files
        .insert_bytes(SourceLayer::ParentMod, "gfx/broken.dds", b"DDS ".as_slice())
        .unwrap();
    let out = run(&source, ValidationPurpose::ProjectCheck);
    check(
        &out,
        text,
        2,
        "gfx/missing.dds",
        "gfx",
        "gfx_reference_missing",
    );
    for line in [3, 4] {
        check(
            &out,
            text,
            line,
            "gfx/broken.dds",
            "gfx",
            "gfx_texture_invalid",
        );
    }
    assert_eq!(source.reads.load(Ordering::Relaxed), 1);
    assert_eq!(source.headers.load(Ordering::Relaxed), 1);
}
