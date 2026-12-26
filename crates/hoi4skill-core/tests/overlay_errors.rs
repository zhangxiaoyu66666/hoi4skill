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
