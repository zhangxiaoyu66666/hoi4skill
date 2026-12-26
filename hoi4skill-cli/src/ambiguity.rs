use crate::*;
mod reports;

pub(crate) fn cmd_ambiguity_report(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = require_value(&map, "text")?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let dependency_roots =
        dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), true)?;
    let index = build_game_index_with_mod_paths(&game_root, &dependency_roots)?;
    let mut roots = vec![game_root.clone()];
    roots.extend(dependency_roots.iter().cloned());
    if let Some(root) = &mod_root {
        roots.push(root.clone());
    }

    let questions = build_ambiguity_questions(&text, &index, &roots);
    let ok = questions.is_empty();
    let json = ambiguity_report_json(&game_root, mod_root.as_deref(), &text, &questions);
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(
            questions
                .iter()
                .map(|question| question.prompt.clone())
                .collect::<Vec<_>>()
                .join("; "),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_answer_ambiguity(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let answers = normalize_path(&require_value(&map, "answers")?)?;
    let report = try_read_utf8_lossy(&input)?;
    let answers_text = try_read_utf8_lossy(&answers)?;
    if json_schema_name(&report).as_deref() != Some("hoi4skill.ambiguity_report.v1") {
        return Err(EngineError::Analysis(
            "input is not an ambiguity-report JSON".to_string(),
        ));
    }
    let question_ids = json_question_ids(&report);
    let unresolved = question_ids
        .iter()
        .filter(|id| !answers_text.contains(&format!("\"{id}\"")))
        .cloned()
        .collect::<Vec<_>>();
    let ok = unresolved.is_empty();
    let json = json::report_json(&reports::ResolvedIntent {
        schema: "hoi4skill.resolved_intent.v1",
        ok,
        status: if ok {
            "ambiguity_resolved"
        } else {
            "questions_unanswered"
        },
        input: &input.to_string_lossy(),
        answers: &answers.to_string_lossy(),
        question_ids: &question_ids,
        unresolved_question_ids: &unresolved,
        rule: "every ambiguity-report question id must be answered explicitly \
            before any writer receives the intent",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(format!(
            "unanswered ambiguity question id(s): {}",
            unresolved.join(", ")
        )));
    }
    Ok(())
}

pub(crate) fn cmd_ambiguity_gate(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let text = try_read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    let evidence = report_status(&text);
    if evidence.schema.as_deref() != Some("hoi4skill.resolved_intent.v1") {
        blockers.push("input is not an answer-ambiguity resolved intent".to_string());
    }
    if evidence.ok != Some(true) {
        blockers.push("resolved intent still has unanswered ambiguity questions".to_string());
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::AmbiguityGate {
        schema: "hoi4skill.ambiguity_gate.v1",
        ok,
        status: if ok {
            "ambiguity_gate_passed"
        } else {
            "blocked"
        },
        input: &input.to_string_lossy(),
        blockers: &blockers,
        rule: "ambiguous tag, cosmetic, icon, flag, unit, and map references must \
            be resolved before Rust writers assemble code",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}
