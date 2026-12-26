use super::*;

pub(super) fn gui_style_runtime_source(
    map: &ArgMap,
    path: Option<&str>,
    template: Option<&GuiStyleRuntimeTemplate>,
) -> String {
    if path.is_some() {
        return "style_template_file".to_string();
    }
    if template.is_some() {
        if !repeated_values(map, "style-mod").is_empty() {
            return "style_mod_auto_learned".to_string();
        }
        return "mod_root_auto_learned".to_string();
    }
    "writer_defaults".to_string()
}

pub(super) fn run_apply_gui_intent_final_checks(
    map: &ArgMap,
    mod_root: &Path,
    input: &Path,
    intent: &GuiIntentFields,
    plan: &GuiIntentWritePlan,
    output_audit: Option<&GuiOutputAudit>,
    execute: bool,
    write_error: Option<&str>,
    extra_mod_paths: &[PathBuf],
) -> EngineResult<Option<GuiFinalCheckReport>> {
    if !map.flags.contains("final-check") {
        return Ok(None);
    }
    let changed_files = plan
        .files
        .iter()
        .map(|file| file.relative_path.clone())
        .collect::<Vec<_>>();
    let reports_dir = apply_gui_intent_final_check_reports_dir(map, mod_root, intent)?;
    fs::create_dir_all(&reports_dir)
        .map_err(|e| format!("create {}: {e}", reports_dir.display()))?;
    let mut blockers = Vec::new();
    let mut artifacts = Vec::new();
    let gui_output_ok = output_audit.is_some_and(|audit| audit.ok);
    if !execute {
        blockers.push("final_check_requires_execute".to_string());
    }
    if let Some(error) = write_error {
        blockers.push(format!("write_failed_before_final_check:{error}"));
    }
    if !gui_output_ok {
        blockers.push("gui_output_audit_failed_or_missing".to_string());
    }

    let gfx_report = reports_dir.join("gfx_audit.json");
    let gfx_audit_ok = if execute && write_error.is_none() {
        let mut args = vec![
            mod_root.display().to_string(),
            "--changed-only".to_string(),
            "--output".to_string(),
            gfx_report.display().to_string(),
        ];
        for changed in &changed_files {
            args.push("--changed".to_string());
            args.push(changed.clone());
        }
        let result = cmd_gfx_audit(&args);
        artifacts.push(gfx_report.display().to_string());
        if let Err(error) = &result {
            blockers.push(format!("gfx_audit_command_failed:{error}"));
        }
        result.is_ok()
    } else {
        false
    };

    let text_report = reports_dir.join("text_alignment.json");
    let expected_texts = gui_intent_expected_visible_texts(intent);
    let text_source = value(map, "text-source")
        .or_else(|| value(map, "source-file"))
        .or_else(|| value(map, "user-text-source"))
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| input.to_path_buf());
    let mut text_alignment_missing_count = 0;
    let text_alignment_ok = if execute && write_error.is_none() {
        let mut args = vec![
            "--mod-root".to_string(),
            mod_root.display().to_string(),
            "--input".to_string(),
            text_source.display().to_string(),
            "--output".to_string(),
            text_report.display().to_string(),
        ];
        for text in expected_texts {
            args.push("--expect-text".to_string());
            args.push(text);
        }
        let result = cmd_check_text_alignment(&args);
        artifacts.push(text_report.display().to_string());
        if let Err(error) = &result {
            blockers.push(format!("text_alignment_failed:{error}"));
        }
        if let Ok(text) = try_read_utf8_lossy(&text_report) {
            text_alignment_missing_count =
                status_json_i64_field(&text, "missing_count").unwrap_or(0);
            if text_alignment_missing_count > 0 {
                blockers.push(format!(
                    "text_alignment_missing_user_visible_text:{text_alignment_missing_count}"
                ));
            }
        }
        result.is_ok()
    } else {
        false
    };

    let game_root = value(map, "game-root")
        .or_else(|| value(map, "hoi4-path"))
        .map(normalize_path)
        .transpose()?;
    let validation_report = reports_dir.join("validation_strict_code_index.json");
    let strict_validation_ok = if execute && write_error.is_none() {
        if let Some(game_root) = game_root.as_ref() {
            if !game_root.is_dir() {
                blockers.push(format!("game_root_does_not_exist:{}", game_root.display()));
                false
            } else {
                let mut args = vec![
                    mod_root.display().to_string(),
                    "--game-root".to_string(),
                    game_root.display().to_string(),
                    "--strict-code-index".to_string(),
                    "--changed-only".to_string(),
                    "--output".to_string(),
                    validation_report.display().to_string(),
                ];
                let mut dependency_roots = extra_mod_paths.to_vec();
                dependency_roots.extend(
                    repeated_values(map, "style-mod")
                        .into_iter()
                        .map(normalize_path)
                        .collect::<Result<Vec<_>, _>>()?,
                );
                dependency_roots.sort();
                dependency_roots.dedup();
                for style_mod in dependency_roots {
                    if style_mod != mod_root && style_mod != *game_root {
                        args.push("--mod-path".to_string());
                        args.push(style_mod.display().to_string());
                    }
                }
                for changed in &changed_files {
                    args.push("--changed".to_string());
                    args.push(changed.clone());
                }
                let result = if map.flags.contains("full-validate-final-check") {
                    run_validate_with_optional_timeout(map, &args)
                } else {
                    run_gui_final_strict_validation_report(
                        map,
                        mod_root,
                        game_root,
                        &changed_files,
                        output_audit,
                        extra_mod_paths,
                        &validation_report,
                    )
                };
                artifacts.push(validation_report.display().to_string());
                if let Err(error) = &result {
                    blockers.push(format!("strict_code_index_validation_failed:{error}"));
                }
                result.is_ok()
            }
        } else {
            blockers.push("final_check_requires_game_root_for_strict_code_index".to_string());
            false
        }
    } else {
        false
    };
    let error_log_report = reports_dir.join("error_log_report.json");
    let mut error_log_gui_diagnostics = Vec::new();
    let error_log_ok = if execute && write_error.is_none() {
        if let Some(error_log) = value(map, "error-log").or_else(|| value(map, "error-log-input")) {
            let error_log = normalize_path(error_log)?;
            let mut args = vec![
                "--input".to_string(),
                error_log.display().to_string(),
                "--mod-root".to_string(),
                mod_root.display().to_string(),
                "--changed-only".to_string(),
                "--output".to_string(),
                error_log_report.display().to_string(),
            ];
            if let Some(baseline) = value(map, "error-log-baseline") {
                args.push("--baseline".to_string());
                args.push(baseline.to_string());
            }
            for changed in &changed_files {
                args.push("--changed".to_string());
                args.push(changed.clone());
            }
            let result = cmd_analyze_error_log(&args);
            artifacts.push(error_log_report.display().to_string());
            if let Err(error) = &result {
                blockers.push(format!("error_log_analysis_failed:{error}"));
                false
            } else {
                let text = try_read_utf8_lossy(&error_log_report)?;
                let effective = status_json_i64_field(&text, "diagnostics_effective").unwrap_or(0);
                error_log_gui_diagnostics = gui_error_log_diagnostic_summaries(&text);
                if !error_log_gui_diagnostics.is_empty() {
                    blockers.push(format!(
                        "error_log_gui_diagnostics_effective:{}",
                        error_log_gui_diagnostics.len()
                    ));
                }
                if effective == 0 {
                    true
                } else {
                    blockers.push(format!("error_log_diagnostics_effective:{effective}"));
                    false
                }
            }
        } else {
            true
        }
    } else {
        value(map, "error-log")
            .or_else(|| value(map, "error-log-input"))
            .is_none()
    };
    let ok = blockers.is_empty()
        && gui_output_ok
        && text_alignment_ok
        && strict_validation_ok
        && error_log_ok;
    Ok(Some(GuiFinalCheckReport {
        ok,
        required: true,
        reports_dir,
        game_root,
        changed_files,
        gui_output_ok,
        gfx_audit_ok,
        text_alignment_ok,
        text_source,
        expected_visible_texts: gui_intent_expected_visible_texts(intent),
        text_alignment_missing_count,
        strict_validation_ok,
        error_log_ok,
        error_log_gui_diagnostic_count: error_log_gui_diagnostics.len(),
        error_log_gui_diagnostics,
        blockers,
        artifacts,
    }))
}

pub(super) fn run_gui_final_strict_validation_report(
    map: &ArgMap,
    mod_root: &Path,
    game_root: &Path,
    changed_files: &[String],
    output_audit: Option<&GuiOutputAudit>,
    extra_mod_paths: &[PathBuf],
    output: &Path,
) -> EngineResult<()> {
    let mut dependency_roots = extra_mod_paths.to_vec();
    dependency_roots.extend(
        repeated_values(map, "style-mod")
            .into_iter()
            .map(normalize_path)
            .collect::<Result<Vec<_>, _>>()?,
    );
    dependency_roots.sort();
    dependency_roots.dedup();
    let code_index_roots = gui_request_workflow_code_index_roots(mod_root, &dependency_roots);
    let code_index = build_gui_request_game_index_with_mod_paths(game_root, &code_index_roots)?;
    let mut reporter = Reporter::default();
    let options = ValidationOptions {
        strict_code_index: true,
    };
    if changed_files.is_empty() {
        reporter
            .error("GUI final strict validation requires at least one changed file".to_string());
    }
    for changed in changed_files {
        let path = mod_root.join(slash_path_to_native(changed));
        let ext = path
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if !path.is_file() {
            reporter.error(format!(
                "{}: changed GUI final-check file does not exist",
                path.display()
            ));
            continue;
        }
        let text = try_read_utf8_lossy(&path)?;
        if matches!(ext.as_str(), "txt" | "mod" | "gfx" | "gui" | "asset") {
            check_braces(&path, &text, &mut reporter);
            check_script_semantics_with_options(
                &path,
                &text,
                Some(&code_index),
                options,
                &mut reporter,
            );
            check_unresolved_generation_markers(&path, &text, options, &mut reporter);
        } else if matches!(ext.as_str(), "yml" | "yaml") {
            check_localisation(&path, &mut reporter);
            check_localisation_tokens(&path, &text, &mut reporter);
            check_indexed_localisation_tokens(
                &path,
                &text,
                Some(&code_index),
                options,
                &mut reporter,
            );
        } else {
            reporter.warn(format!(
                "{}: changed GUI final-check file has unclassified extension `{ext}`",
                path.display()
            ));
        }
    }
    match output_audit {
        Some(audit) => {
            if !audit.strict_code_index {
                reporter.error(
                    "GUI output audit did not run with strict code index; final GUI write is blocked"
                        .to_string(),
                );
            }
            for blocker in &audit.blockers {
                reporter.error(format!("gui_output_audit:{blocker}"));
            }
            for warning in &audit.warnings {
                reporter.warn(format!("gui_output_audit:{warning}"));
            }
        }
        None => reporter.error(
            "GUI final strict validation requires a GUI output audit before final write"
                .to_string(),
        ),
    }
    let dependency_strings = dependency_roots
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>();
    let report = gui_fast_validation_report_json(
        mod_root,
        Some(game_root),
        &dependency_strings,
        changed_files,
        &reporter,
    );
    fs::write(output, report).map_err(|e| format!("write {}: {e}", output.display()))?;
    if reporter.errors.is_empty() {
        Ok(())
    } else {
        Err(EngineError::Analysis(
            "GUI final strict validation failed".to_string(),
        ))
    }
}

pub(super) fn run_validate_with_optional_timeout(
    map: &ArgMap,
    args: &[String],
) -> EngineResult<()> {
    let Some(seconds) =
        value(map, "final-check-timeout-seconds").or_else(|| value(map, "strict-timeout-seconds"))
    else {
        return cmd_validate(args);
    };
    let seconds = seconds
        .parse::<u64>()
        .map_err(|_| format!("invalid --final-check-timeout-seconds value `{seconds}`"))?;
    if seconds == 0 {
        return Err(EngineError::Analysis(
            "--final-check-timeout-seconds must be greater than 0".to_string(),
        ));
    }
    run_hoi4skill_subcommand_with_timeout("validate", args, Duration::from_secs(seconds))
}

pub(super) fn run_hoi4skill_subcommand_with_timeout(
    subcommand: &str,
    args: &[String],
    timeout: Duration,
) -> EngineResult<()> {
    let exe = std::env::current_exe().map_err(|e| format!("resolve current executable: {e}"))?;
    let mut child = Command::new(&exe)
        .arg(subcommand)
        .args(args)
        .spawn()
        .map_err(|e| format!("spawn {} {subcommand}: {e}", exe.display()))?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    return Ok(());
                }
                return Err(EngineError::Analysis(format!(
                    "{subcommand} exited with status {status}"
                )));
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(EngineError::Analysis(format!(
                        "{subcommand} timed out after {} seconds",
                        timeout.as_secs()
                    )));
                }
                thread::sleep(Duration::from_millis(100));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(EngineError::Analysis(format!("poll {subcommand}: {error}")));
            }
        }
    }
}

pub(super) fn apply_gui_intent_final_check_reports_dir(
    map: &ArgMap,
    mod_root: &Path,
    intent: &GuiIntentFields,
) -> EngineResult<PathBuf> {
    if let Some(dir) = value(map, "final-check-dir").or_else(|| value(map, "check-dir")) {
        return normalize_path(dir);
    }
    let id = intent
        .scripted_gui_id
        .as_deref()
        .filter(|value| !gui_intent_value_missing(Some(value)))
        .unwrap_or("gui_intent");
    Ok(mod_root
        .join(".hoi4skill")
        .join("gui_final_checks")
        .join(sanitize_file_stem(id)))
}

pub(super) fn large_mod_gui_authoring_request_text(map: &ArgMap) -> EngineResult<String> {
    if let Some(text) = value(map, "text").or_else(|| value(map, "request")) {
        return Ok(text.to_string());
    }
    if let Some(input) = value(map, "input") {
        return try_read_utf8_lossy(&normalize_path(input)?);
    }
    Ok(String::new())
}

pub(super) fn gui_mount_audit_scope_from_args(map: &ArgMap) -> EngineResult<GuiMountAuditScope> {
    let mut scope = GuiMountAuditScope::default();
    for id in repeated_values(map, "scripted-gui-id")
        .into_iter()
        .chain(repeated_values(map, "scripted-gui"))
    {
        scope.scripted_gui_ids.insert(id.to_string());
    }
    for window in repeated_values(map, "window-name") {
        scope.window_names.insert(window.to_string());
    }
    if let Some(apply_report) = value(map, "apply-report") {
        let apply_report = normalize_path(apply_report)?;
        let text = try_read_utf8_lossy(&apply_report)?;
        if let Some(id) = top_level_json_string_field(&text, "scripted_gui_id") {
            if !id.trim().is_empty() {
                scope.scripted_gui_ids.insert(id);
            }
        }
        if let Some(window) = top_level_json_string_field(&text, "window_name") {
            if !window.trim().is_empty() {
                scope.window_names.insert(window);
            }
        }
    }
    Ok(scope)
}

pub(super) fn write_large_mod_capability_smoke_inputs(
    docx: &Path,
    xlsx: &Path,
    text: &Path,
) -> EngineResult<()> {
    write_large_mod_smoke_docx(
        docx,
        &[
            "国策：没收资本家",
            "效果：增加民族精神：资本家的反抗：稳定度 -10%",
            "事件：建国宣言",
        ],
    )?;
    write_large_mod_smoke_xlsx(
        xlsx,
        &[
            "事件：建国宣言 标题：中华人民共和国成立 描述：【红色：人民站起来了】 选项：万岁",
            "决议：镇压资本家 花费25政治点数 效果：add_stability = 0.05",
            "本地化：【中共旗子】中华人民共和国成立。",
        ],
    )?;
    fs::write(
        text,
        "动态修正：中国制造 建造速度+10%\n生产效率上限+0.05\n本地化：【红色：【中共旗子】【中华人民共和国】领导人【中共领导人】】宣布中华人民共和国今天成立了\n",
    )
    .map_err(|e| EngineError::Analysis(format!("write {}: {e}", text.display())))
}

pub(super) fn write_large_mod_smoke_docx(path: &Path, paragraphs: &[&str]) -> EngineResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let file = fs::File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    let body = paragraphs
        .iter()
        .map(|paragraph| {
            format!(
                r#"<w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,
                large_mod_smoke_xml_escape(paragraph)
            )
        })
        .collect::<Vec<_>>()
        .join("");
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "word/document.xml",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>"#
        ),
    )?;
    zip.finish()
        .map(|_| ())
        .map_err(|e| EngineError::Analysis(format!("finish {}: {e}", path.display())))
}

pub(super) fn write_large_mod_smoke_xlsx(path: &Path, rows: &[&str]) -> EngineResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let file = fs::File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "[Content_Types].xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#,
    )?;
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "_rels/.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#,
    )?;
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "xl/workbook.xml",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Requests" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#,
    )?;
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "xl/_rels/workbook.xml.rels",
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#,
    )?;
    let sheet_rows = rows
        .iter()
        .enumerate()
        .map(|(idx, value)| {
            let row = idx + 1;
            format!(
                r#"<row r="{row}"><c r="A{row}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c></row>"#,
                large_mod_smoke_xml_escape(value)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    write_large_mod_smoke_zip_xml(
        &mut zip,
        options,
        "xl/worksheets/sheet1.xml",
        &format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <sheetData>
{sheet_rows}
  </sheetData>
</worksheet>"#
        ),
    )?;
    zip.finish()
        .map(|_| ())
        .map_err(|e| EngineError::Analysis(format!("finish {}: {e}", path.display())))
}

pub(super) fn write_large_mod_smoke_zip_xml(
    zip: &mut zip::ZipWriter<fs::File>,
    options: zip::write::SimpleFileOptions,
    path: &str,
    xml: &str,
) -> EngineResult<()> {
    use std::io::Write;

    zip.start_file(path, options)
        .map_err(|e| format!("start zip file {path}: {e}"))?;
    zip.write_all(xml.as_bytes())
        .map_err(|e| EngineError::Analysis(format!("write zip file {path}: {e}")))
}

pub(super) fn large_mod_source_text(map: &ArgMap) -> EngineResult<String> {
    if let Some(text) = value(map, "text") {
        return Ok(text.to_string());
    }
    if let Some(input) = value(map, "input") {
        let path = normalize_path(input)?;
        return try_read_utf8_lossy(&path);
    }
    Err(EngineError::Analysis(
        "missing --text or --input".to_string(),
    ))
}

pub(super) fn large_mod_blueprint_path_from_args(
    map: &ArgMap,
    mod_root: Option<&Path>,
) -> EngineResult<PathBuf> {
    if let Some(blueprint) = value(map, "blueprint") {
        return normalize_path(blueprint);
    }
    if let Some(root) = mod_root {
        return Ok(root.join(".hoi4skill").join("large_mod_blueprint.yml"));
    }
    Err(EngineError::Analysis(
        "missing --blueprint or --mod-root".to_string(),
    ))
}

pub(super) fn write_run_work_packages_manifest(
    map: &ArgMap,
    mod_root: &Path,
    json: &str,
) -> EngineResult<()> {
    let output = value(map, "output").map(str::to_string).unwrap_or_else(|| {
        mod_root
            .join(".hoi4skill")
            .join("run_queue.json")
            .display()
            .to_string()
    });
    write_or_print(json, Some(&output))
}
