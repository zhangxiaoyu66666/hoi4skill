use hoi4skill_core::{
    plan_authoring_ir, AuthoringIr, CancelProbe, EngineError, EngineResult, NeverCancel,
    SourceFile, SourceLayer, SourceOverlay, ValidationOptions,
};
use std::{path::Path, sync::Arc};

struct UnavailableScript;
const PATH: &str = "common/scripted_effects/test_scripted_effects.txt";

impl SourceOverlay for UnavailableScript {
    fn files(&self, _: &dyn CancelProbe) -> EngineResult<Vec<SourceFile>> {
        Ok(vec![SourceFile {
            path: PATH.into(),
            layer: SourceLayer::ProjectMod,
            bytes: 0,
        }])
    }

    fn read(&self, path: &Path, _: &dyn CancelProbe) -> EngineResult<Arc<[u8]>> {
        Err(EngineError::Read {
            path: path.to_owned(),
            message: "draft was closed".into(),
        })
    }
}

#[test]
fn authoring_preserves_host_read_failures() {
    let ir: AuthoringIr = serde_json::from_str(
        r#"{"tag":"TST","prefix":"test","scripted_effects":[{"id":"test_apply"}]}"#,
    )
    .unwrap();
    let result = plan_authoring_ir(
        &UnavailableScript,
        &ir,
        None,
        ValidationOptions::default(),
        false,
        &NeverCancel,
    );
    assert!(
        matches!(
            &result, Err(EngineError::Read { path, message })
                if path == Path::new(PATH) && message == "draft was closed"
        ),
        "{result:?}"
    );
}

#[test]
fn disk_index_keeps_the_read_path_and_legacy_message() {
    use hoi4skill_core::{game_index::collect_game_index_file, GameIndex, GameIndexProfile};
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
        hoi4skill_core::read_utf8_lossy(&file).unwrap_err()
    );
}

#[test]
fn parser_errors_remain_analysis_errors() {
    use hoi4skill_core::clausewitz_ast::ClausewitzAst;
    // Jomini tolerates one missing closing brace at EOF.
    assert!(ClausewitzAst::parse("broken = { value = 1").is_ok());
    let result = ClausewitzAst::parse("broken = \"unterminated");
    assert!(
        matches!(result, Err(EngineError::Analysis(message)) if message.starts_with("Clausewitz parse error:"))
    );
}
