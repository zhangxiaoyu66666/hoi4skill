//! Verify the public embedding API from outside the crate.
use hoi4skill_core::{audit, engine, ir, overlay, patch, validation, EngineResult};

#[test]
fn host_uses_only_facades_and_root_exports() -> EngineResult<()> {
    let mut files = overlay::MemorySourceOverlay::new();
    let cancel = hoi4skill_core::NeverCancel;
    files.insert_text(
        overlay::SourceLayer::ProjectMod,
        "common/scripted_effects/demo.txt",
        "example = { }",
    )?;
    let snapshot = engine::IndexSnapshot::build(&files, engine::GameIndexProfile::Full, &cancel)?;
    let index: std::sync::Arc<hoi4skill_core::GameIndex> = snapshot.index();
    assert!(index.effects.contains("example"));
    let symbols = engine::build_mod_index_overlay(&files, &cancel)?;
    let impact =
        hoi4skill_core::impact_overlay(&files, &symbols, Some("example"), None, 10, 10, &cancel)?;
    assert_eq!(impact.seed_symbols.len(), 1);
    let mut report: hoi4skill_core::Reporter = validation::validate_overlay(
        &files,
        &index,
        validation::ValidationOptions::default(),
        validation::ValidationPurpose::ProjectCheck,
        &cancel,
    )?;
    report.errors.retain(|text| !text.is_empty());
    report.warnings.retain(|text| !text.is_empty());
    for diagnostic in report.effective_diagnostics() {
        let _: Option<validation::SourceSpan> = diagnostic.span;
    }
    let _: hoi4skill_core::GfxAuditReport = audit::gfx_audit_overlay(&files, false, &[], &cancel)?;
    let _: audit::LocAuditReport = hoi4skill_core::loc_audit_overlay(&files, false, &[], &cancel)?;
    let _: audit::LogicAuditReport = audit::audit_logic_overlay(&files, &cancel)?;
    let input: ir::AuthoringIr =
        serde_json::from_str(include_str!("golden/authoring_ir.v1.json")).unwrap();
    let plan: patch::PatchSet = hoi4skill_core::plan_authoring_ir(
        &files,
        &input,
        None,
        validation::ValidationOptions::default(),
        false,
        &cancel,
    )?;
    assert_eq!(
        plan.unified_diff()?,
        include_str!("golden/authoring_ir.v1.diff").replace("\r\n", "\n")
    );
    Ok(())
}
