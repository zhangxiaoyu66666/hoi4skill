use super::*;

pub fn render_clausewitz_stmts(stmts: &[ClausewitzStmt], indent: &str) -> String {
    let mut out = String::new();
    for stmt in stmts {
        match stmt {
            ClausewitzStmt::Assign { key, cmp, value } => {
                let op = if cmp.trim().is_empty() {
                    "="
                } else {
                    cmp.trim()
                };
                out.push_str(&format!(
                    "{indent}{key} {op} {}\n",
                    render_clausewitz_json_value(value, indent)
                ));
            }
            ClausewitzStmt::Block { key, body } => {
                out.push_str(&format!("{indent}{key} = {{\n"));
                let child_indent = format!("{indent}\t");
                out.push_str(&render_clausewitz_stmts(body, &child_indent));
                out.push_str(&format!("{indent}}}\n"));
            }
        }
    }
    out
}

fn render_clausewitz_json_value(value: &serde_json::Value, indent: &str) -> String {
    match value {
        serde_json::Value::Null => "no".to_string(),
        serde_json::Value::Bool(b) => {
            if *b {
                "yes".to_string()
            } else {
                "no".to_string()
            }
        }
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() || trimmed.contains(char::is_whitespace) || trimmed.contains('"')
            {
                format!("\"{}\"", trimmed.replace('"', "\\\""))
            } else {
                trimmed.to_string()
            }
        }
        serde_json::Value::Array(items) => {
            let rendered: Vec<String> = items
                .iter()
                .map(|item| render_clausewitz_json_value(item, indent))
                .collect();
            format!("{{ {} }}", rendered.join(" "))
        }
        serde_json::Value::Object(map) => {
            let mut out = String::from("{\n");
            let child = format!("{indent}\t");
            for (k, v) in map {
                out.push_str(&format!(
                    "{child}{k} = {}\n",
                    render_clausewitz_json_value(v, &child)
                ));
            }
            out.push_str(&format!("{indent}}}"));
            out
        }
    }
}

pub(super) fn render_ir_focus_tree(tree_id: &str, tag: &str, focuses: &[FocusIr]) -> String {
    let max_y = focuses.iter().map(|f| f.y).max().unwrap_or(0);
    let continuous_y = ((max_y + 3).max(7) * 140).max(1200);
    let mut out = String::new();
    out.push_str("focus_tree = {\n");
    out.push_str(&format!("\tid = {tree_id}\n"));
    out.push_str("\tcountry = {\n\t\tfactor = 0\n\t\tmodifier = {\n\t\t\tadd = 10\n");
    out.push_str(&format!("\t\t\ttag = {tag}\n"));
    out.push_str("\t\t}\n\t}\n");
    out.push_str("\tdefault = no\n");
    out.push_str(&format!(
        "\tcontinuous_focus_position = {{ x = 50 y = {continuous_y} }}\n"
    ));
    for f in focuses {
        out.push('\n');
        out.push_str("\tfocus = {\n");
        out.push_str(&format!("\t\tid = {}\n", f.id));
        out.push_str(&format!("\t\ticon = {}\n", f.icon));
        out.push_str(&format!("\t\tx = {}\n", f.x));
        out.push_str(&format!("\t\ty = {}\n", f.y));
        if let Some(rel) = &f.relative_position_id {
            out.push_str(&format!("\t\trelative_position_id = {rel}\n"));
        }
        for group in &f.prerequisites {
            if group.is_empty() {
                continue;
            }
            let inner = group
                .iter()
                .map(|p| format!("focus = {p}"))
                .collect::<Vec<_>>()
                .join(" ");
            out.push_str(&format!("\t\tprerequisite = {{ {inner} }}\n"));
        }
        for m in &f.mutually_exclusive {
            out.push_str(&format!("\t\tmutually_exclusive = {{ focus = {m} }}\n"));
        }
        out.push_str(&format!("\t\tcost = {}\n", fmt_float(f.cost)));
        let factor = f.ai_factor.unwrap_or(1.0);
        out.push_str(&format!(
            "\t\tai_will_do = {{\n\t\t\tfactor = {}\n\t\t}}\n",
            fmt_float(factor)
        ));
        if !f.allow_branch.is_empty() {
            out.push_str("\t\tallow_branch = {\n");
            out.push_str(&render_clausewitz_stmts(&f.allow_branch, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !f.available.is_empty() {
            out.push_str("\t\tavailable = {\n");
            out.push_str(&render_clausewitz_stmts(&f.available, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !f.bypass.is_empty() {
            out.push_str("\t\tbypass = {\n");
            out.push_str(&render_clausewitz_stmts(&f.bypass, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        out.push_str(&format!(
            "\t\tcancel_if_invalid = {}\n",
            if f.cancel_if_invalid { "yes" } else { "no" }
        ));
        out.push_str(&format!(
            "\t\tcontinue_if_invalid = {}\n",
            if f.continue_if_invalid { "yes" } else { "no" }
        ));
        out.push_str(&format!(
            "\t\tavailable_if_capitulated = {}\n",
            if f.available_if_capitulated {
                "yes"
            } else {
                "no"
            }
        ));
        if !f.select_effect.is_empty() {
            out.push_str("\t\tselect_effect = {\n");
            out.push_str(&render_clausewitz_stmts(&f.select_effect, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        out.push_str("\t\tcompletion_reward = {\n");
        out.push_str(&render_clausewitz_stmts(&f.completion_reward, "\t\t\t"));
        out.push_str("\t\t}\n");
        out.push_str("\t}\n");
    }
    out.push_str("}\n");
    out
}

pub(super) fn render_ir_idea_inner(idea: &IdeaIr, id: &str) -> String {
    let bare_picture = idea
        .picture
        .strip_prefix("GFX_idea_")
        .unwrap_or(&idea.picture);
    let mut out = String::new();
    out.push_str(&format!("\t\t{id} = {{\n"));
    out.push_str(&format!("\t\t\tpicture = {bare_picture}\n"));
    if let Some(rc) = idea.removal_cost {
        out.push_str(&format!("\t\t\tremoval_cost = {rc}\n"));
    }
    if !idea.allowed.is_empty() {
        out.push_str("\t\t\tallowed = {\n");
        out.push_str(&render_clausewitz_stmts(&idea.allowed, "\t\t\t\t"));
        out.push_str("\t\t\t}\n");
    }
    if !idea.allowed_civil_war.is_empty() {
        out.push_str("\t\t\tallowed_civil_war = {\n");
        out.push_str(&render_clausewitz_stmts(
            &idea.allowed_civil_war,
            "\t\t\t\t",
        ));
        out.push_str("\t\t\t}\n");
    }
    if !idea.cancel.is_empty() {
        out.push_str("\t\t\tcancel = {\n");
        out.push_str(&render_clausewitz_stmts(&idea.cancel, "\t\t\t\t"));
        out.push_str("\t\t\t}\n");
    }
    if !idea.modifier.is_empty() {
        out.push_str("\t\t\tmodifier = {\n");
        for (k, v) in &idea.modifier {
            out.push_str(&format!("\t\t\t\t{k} = {}\n", fmt_float(*v)));
        }
        out.push_str("\t\t\t}\n");
    }
    for tm in &idea.targeted_modifier {
        out.push_str("\t\t\ttargeted_modifier = {\n");
        out.push_str(&format!("\t\t\t\ttag = {}\n", tm.tag));
        for (k, v) in &tm.modifiers {
            out.push_str(&format!("\t\t\t\t{k} = {}\n", fmt_float(*v)));
        }
        out.push_str("\t\t\t}\n");
    }
    if !idea.on_add.is_empty() {
        out.push_str("\t\t\ton_add = {\n");
        out.push_str(&render_clausewitz_stmts(&idea.on_add, "\t\t\t\t"));
        out.push_str("\t\t\t}\n");
    }
    if !idea.on_remove.is_empty() {
        out.push_str("\t\t\ton_remove = {\n");
        out.push_str(&render_clausewitz_stmts(&idea.on_remove, "\t\t\t\t"));
        out.push_str("\t\t\t}\n");
    }
    out.push_str("\t\t}\n");
    out
}

pub(super) fn render_ir_decision_category(cat: &DecisionCategoryIr) -> String {
    let mut out = String::new();
    out.push_str(&format!("{} = {{\n", cat.id));
    if let Some(icon) = &cat.icon {
        out.push_str(&format!("\ticon = {icon}\n"));
    }
    if let Some(pic) = &cat.picture {
        out.push_str(&format!("\tpicture = {pic}\n"));
    }
    if let Some(priority) = cat.priority {
        out.push_str(&format!("\tpriority = {priority}\n"));
    }
    if !cat.allowed.is_empty() {
        out.push_str("\tallowed = {\n");
        out.push_str(&render_clausewitz_stmts(&cat.allowed, "\t\t"));
        out.push_str("\t}\n");
    }
    if !cat.visible.is_empty() {
        out.push_str("\tvisible = {\n");
        out.push_str(&render_clausewitz_stmts(&cat.visible, "\t\t"));
        out.push_str("\t}\n");
    }
    out.push_str("}\n");
    out
}

pub(super) fn render_ir_decision_category_decisions(cat: &DecisionCategoryIr) -> String {
    let mut out = String::new();
    out.push_str(&format!("{} = {{\n", cat.id));
    for dec in &cat.decisions {
        out.push_str(&format!("\t{} = {{\n", dec.id));
        if let Some(icon) = &dec.icon {
            out.push_str(&format!("\t\ticon = {icon}\n"));
        }
        if let Some(cost) = dec.cost {
            out.push_str(&format!("\t\tcost = {cost}\n"));
        }
        if let Some(days) = dec.days_remove {
            out.push_str(&format!("\t\tdays_remove = {days}\n"));
        }
        if let Some(days) = dec.days_re_enable {
            out.push_str(&format!("\t\tdays_re_enable = {days}\n"));
        }
        if let Some(once) = dec.fire_only_once {
            out.push_str(&format!(
                "\t\tfire_only_once = {}\n",
                if once { "yes" } else { "no" }
            ));
        }
        if !dec.allowed.is_empty() {
            out.push_str("\t\tallowed = {\n");
            out.push_str(&render_clausewitz_stmts(&dec.allowed, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !dec.visible.is_empty() {
            out.push_str("\t\tvisible = {\n");
            out.push_str(&render_clausewitz_stmts(&dec.visible, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !dec.available.is_empty() {
            out.push_str("\t\tavailable = {\n");
            out.push_str(&render_clausewitz_stmts(&dec.available, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !dec.modifier.is_empty() {
            out.push_str("\t\tmodifier = {\n");
            for (k, v) in &dec.modifier {
                out.push_str(&format!("\t\t\t{k} = {}\n", fmt_float(*v)));
            }
            out.push_str("\t\t}\n");
        }
        if !dec.complete_effect.is_empty() {
            out.push_str("\t\tcomplete_effect = {\n");
            out.push_str(&render_clausewitz_stmts(&dec.complete_effect, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !dec.remove_effect.is_empty() {
            out.push_str("\t\tremove_effect = {\n");
            out.push_str(&render_clausewitz_stmts(&dec.remove_effect, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        let factor = dec.ai_factor.unwrap_or(1.0);
        out.push_str(&format!(
            "\t\tai_will_do = {{\n\t\t\tfactor = {}\n\t\t}}\n",
            fmt_float(factor)
        ));
        out.push_str("\t}\n");
    }
    out.push_str("}\n");
    out
}

pub(super) fn event_ir_option_key(event_id: &str, idx: usize) -> String {
    let letter = (b'a' + (idx.min(25) as u8)) as char;
    if idx < 26 {
        format!("{event_id}.{letter}")
    } else {
        format!("{event_id}.opt_{}", idx + 1)
    }
}

pub(super) fn render_ir_event(ev: &EventIr) -> String {
    let mut out = String::new();
    out.push_str(&format!("{} = {{\n", ev.kind));
    out.push_str(&format!("\tid = {}\n", ev.id));
    out.push_str(&format!("\ttitle = {}.t\n", ev.id));
    out.push_str(&format!("\tdesc = {}.d\n", ev.id));
    if let Some(pic) = &ev.picture {
        out.push_str(&format!("\tpicture = {pic}\n"));
    }
    out.push_str(&format!(
        "\tis_triggered_only = {}\n",
        if ev.is_triggered_only { "yes" } else { "no" }
    ));
    if ev.fire_only_once {
        out.push_str("\tfire_only_once = yes\n");
    }
    if ev.hidden {
        out.push_str("\thidden = yes\n");
    }
    if ev.major {
        out.push_str("\tmajor = yes\n");
    }
    if !ev.trigger.is_empty() {
        out.push_str("\ttrigger = {\n");
        out.push_str(&render_clausewitz_stmts(&ev.trigger, "\t\t"));
        out.push_str("\t}\n");
    }
    if !ev.immediate.is_empty() {
        out.push_str("\timmediate = {\n");
        out.push_str(&render_clausewitz_stmts(&ev.immediate, "\t\t"));
        out.push_str("\t}\n");
    }
    for (opt_idx, opt) in ev.options.iter().enumerate() {
        let opt_key = event_ir_option_key(&ev.id, opt_idx);
        out.push_str("\toption = {\n");
        out.push_str(&format!("\t\tname = {opt_key}\n"));
        if !opt.trigger.is_empty() {
            out.push_str("\t\ttrigger = {\n");
            out.push_str(&render_clausewitz_stmts(&opt.trigger, "\t\t\t"));
            out.push_str("\t\t}\n");
        }
        if !opt.effects.is_empty() {
            out.push_str(&render_clausewitz_stmts(&opt.effects, "\t\t"));
        }
        if let Some(factor) = opt.ai_chance_factor {
            out.push_str(&format!(
                "\t\tai_chance = {{\n\t\t\tfactor = {}\n\t\t}}\n",
                fmt_float(factor)
            ));
        }
        out.push_str("\t}\n");
    }
    out.push_str("}\n");
    out
}
