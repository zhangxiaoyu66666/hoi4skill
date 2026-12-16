use crate::*;

pub(crate) fn cmd_ambiguity_report(args: &[String]) -> Result<(), String> {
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
        return Err(questions
            .iter()
            .map(|question| question.prompt.clone())
            .collect::<Vec<_>>()
            .join("; "));
    }
    Ok(())
}

pub(crate) fn cmd_answer_ambiguity(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let answers = normalize_path(&require_value(&map, "answers")?)?;
    let report = read_utf8_lossy(&input)?;
    let answers_text = read_utf8_lossy(&answers)?;
    if !report.contains("\"schema\": \"hoi4skill.ambiguity_report.v1\"") {
        return Err("input is not an ambiguity-report JSON".to_string());
    }
    let question_ids = json_question_ids(&report);
    let unresolved = question_ids
        .iter()
        .filter(|id| !answers_text.contains(&format!("\"{id}\"")))
        .cloned()
        .collect::<Vec<_>>();
    let ok = unresolved.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"input\": {},\n  \"answers\": {},\n  \"question_ids\": {},\n  \"unresolved_question_ids\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.resolved_intent.v1"),
        json_bool(ok),
        json_str(if ok { "ambiguity_resolved" } else { "questions_unanswered" }),
        json_str(&input.display().to_string()),
        json_str(&answers.display().to_string()),
        json_array(&question_ids),
        json_array(&unresolved),
        json_str("every ambiguity-report question id must be answered explicitly before any writer receives the intent")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(format!(
            "unanswered ambiguity question id(s): {}",
            unresolved.join(", ")
        ));
    }
    Ok(())
}

pub(crate) fn cmd_ambiguity_gate(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let text = read_utf8_lossy(&input)?;
    let mut blockers = Vec::new();
    if !text.contains("\"schema\": \"hoi4skill.resolved_intent.v1\"") {
        blockers.push("input is not an answer-ambiguity resolved intent".to_string());
    }
    if !text.contains("\"ok\": true") {
        blockers.push("resolved intent still has unanswered ambiguity questions".to_string());
    }
    let ok = blockers.is_empty();
    let json = format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"input\": {},\n  \"blockers\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.ambiguity_gate.v1"),
        json_bool(ok),
        json_str(if ok { "ambiguity_gate_passed" } else { "blocked" }),
        json_str(&input.display().to_string()),
        json_array(&blockers),
        json_str("ambiguous tag, cosmetic, icon, flag, unit, and map references must be resolved before Rust writers assemble code")
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(blockers.join("; "));
    }
    Ok(())
}
