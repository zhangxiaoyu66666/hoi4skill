//! Plain-text national-focus tree layout parsing and application.

#[allow(unused_imports)]
use crate::*;

pub(crate) fn cmd_parse_focus_layout(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("focus");
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_mods = dependency_mod_roots_for_optional_edited_mod(
        &map,
        mod_root.as_deref(),
        game_root.is_some(),
    )?;
    let game_index = game_root
        .as_ref()
        .map(|path| build_game_index_with_mod_paths(path, &dependency_mods))
        .transpose()?;
    enforce_tag_request_contract(&map, tag, game_index.as_ref())?;
    if game_index.is_none() && !dependency_mods.is_empty() {
        return Err("--mod-path requires --game-root during focus layout parsing".to_string());
    }
    let text = read_utf8_lossy(&input)?;
    let mut layout = parse_focus_layout_with_rewards(&text, tag, prefix);
    if let Some(tree_id) = value(&map, "tree-id") {
        layout.tree_id = tree_id.to_string();
    }
    let local_root = mod_root
        .or_else(|| input.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    enforce_strict_focus_layout_gate(&map, &local_root, &layout, tag, game_index.as_ref())?;
    let rendered = match value(&map, "format").unwrap_or("json") {
        "json" | "plan" if value(&map, "tree-id").is_none() => {
            parse_focus_layout_json(&text, tag, prefix)
        }
        "json" | "plan" => focus_layout_json(&layout, tag, prefix),
        "focus-tree" | "focus_tree" | "script" | "code" | "txt" => render_focus_tree(&layout, tag),
        other => {
            return Err(format!(
                "unknown focus layout format: {other}; use json or focus-tree"
            ))
        }
    };
    write_or_print(&rendered, value(&map, "output"))
}

pub(crate) fn cmd_render_focus_code(args: &[String]) -> Result<(), String> {
    let mut forwarded = args.to_vec();
    if !forwarded
        .iter()
        .any(|arg| arg == "--format" || arg.starts_with("--format="))
    {
        forwarded.push("--format".to_string());
        forwarded.push("focus-tree".to_string());
    }
    cmd_parse_focus_layout(&forwarded)
}

pub(crate) fn parse_focus_layout_json(text: &str, tag: &str, prefix: &str) -> String {
    let layout = parse_focus_layout_with_rewards(text, tag, prefix);
    focus_layout_json(&layout, tag, prefix)
}

#[derive(Clone)]
pub(crate) struct FocusNode {
    pub(crate) title: String,
    pub(crate) description: Option<String>,
    pub(crate) id: String,
    pub(crate) icon: Option<String>,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) cost: Option<String>,
    pub(crate) relative_position_id: Option<String>,
    pub(crate) relative_x: Option<i32>,
    pub(crate) relative_y: Option<i32>,
    pub(crate) row: usize,
    pub(crate) column: usize,
    pub(crate) prerequisite: Vec<String>,
    pub(crate) prerequisite_groups: Vec<Vec<String>>,
    pub(crate) mutually_exclusive: Vec<String>,
    pub(crate) available: Vec<String>,
    pub(crate) bypass: Vec<String>,
    pub(crate) allow_branch: Vec<String>,
    pub(crate) cancel_if_invalid: Option<String>,
    pub(crate) continue_if_invalid: Option<String>,
    pub(crate) available_if_capitulated: Option<String>,
    pub(crate) select_effect: Vec<String>,
    pub(crate) completion_reward: Vec<String>,
}

#[derive(Clone)]
pub(crate) struct FocusRow {
    pub(crate) y: usize,
    pub(crate) tokens: Vec<String>,
    pub(crate) focus_ids: Vec<String>,
}

#[derive(Clone)]
pub(crate) struct FocusLayout {
    pub(crate) tree_id: String,
    pub(crate) rows: Vec<FocusRow>,
    pub(crate) focuses: Vec<FocusNode>,
    pub(crate) mutuals: Vec<(String, String, usize)>,
}

pub(crate) fn parse_focus_layout(text: &str, tag: &str, prefix: &str) -> FocusLayout {
    let mut rows: Vec<(usize, Vec<String>, Vec<String>)> = Vec::new();
    let mut focuses: Vec<FocusNode> = Vec::new();
    let mut mutuals: Vec<(String, String, usize)> = Vec::new();
    let mut used = BTreeSet::new();
    let mut id_aliases = BTreeMap::new();
    let mut row_index = 0usize;
    let tag_part = sanitize_identifier_part(tag, "TAG").to_ascii_uppercase();

    for line in text.lines() {
        let line = line.trim_end();
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let tokens = split_focus_line(line);
        let focus_tokens: Vec<_> = tokens
            .iter()
            .filter(|t| !is_mutual_token(t))
            .cloned()
            .collect();
        let count = focus_tokens.len().max(1);
        let mut row_focus_ids = Vec::new();
        let mut col = 0usize;
        for token in &tokens {
            if is_mutual_token(token) {
                continue;
            }
            let attrs = parse_focus_token_attributes(token);
            let fallback = generated_focus_fallback_fragment(focuses.len());
            let mut id =
                focus_identifier(&tag_part, &attrs.title, attrs.id_hint.as_deref(), &fallback);
            let base = id.clone();
            let mut n = 2;
            while used.contains(&id) {
                id = format!("{base}_{n}");
                n += 1;
            }
            used.insert(id.clone());
            if let Some(hint) = attrs.id_hint.as_ref() {
                id_aliases.insert(hint.clone(), id.clone());
            }
            id_aliases.insert(attrs.title.clone(), id.clone());
            let x = attrs
                .x
                .unwrap_or_else(|| (col as i32 * 2) - (count as i32 - 1));
            let y = attrs.y.unwrap_or(row_index as i32);
            focuses.push(FocusNode {
                title: attrs.title,
                description: attrs.description,
                id: id.clone(),
                icon: attrs.icon,
                x,
                y,
                cost: attrs.cost,
                relative_position_id: None,
                relative_x: None,
                relative_y: None,
                row: row_index,
                column: col,
                prerequisite: attrs.prerequisite,
                prerequisite_groups: attrs.prerequisite_groups,
                mutually_exclusive: Vec::new(),
                available: attrs.available,
                bypass: attrs.bypass,
                allow_branch: attrs.allow_branch,
                cancel_if_invalid: attrs.cancel_if_invalid,
                continue_if_invalid: attrs.continue_if_invalid,
                available_if_capitulated: attrs.available_if_capitulated,
                select_effect: attrs.select_effect,
                completion_reward: attrs.completion_reward,
            });
            row_focus_ids.push(id);
            col += 1;
        }
        for (i, token) in tokens.iter().enumerate() {
            if !is_mutual_token(token) {
                continue;
            }
            let left_count = tokens[..i].iter().filter(|t| !is_mutual_token(t)).count();
            if left_count > 0 && left_count < row_focus_ids.len() {
                let left = row_focus_ids[left_count - 1].clone();
                let right = row_focus_ids[left_count].clone();
                link_mutual(&mut focuses, &left, &right);
                mutuals.push((left, right, row_index));
            }
        }
        rows.push((row_index, tokens, row_focus_ids));
        row_index += 1;
    }

    ensure_focus_row_x_spacing(&mut focuses, 2);
    for focus in &mut focuses {
        for prerequisite in &mut focus.prerequisite {
            if let Some(mapped) = id_aliases.get(prerequisite) {
                *prerequisite = mapped.clone();
            }
        }
        for group in &mut focus.prerequisite_groups {
            for prerequisite in group {
                if let Some(mapped) = id_aliases.get(prerequisite) {
                    *prerequisite = mapped.clone();
                }
            }
        }
    }
    infer_focus_prerequisites_with_mutuals(&mut focuses, &mutuals);
    anchor_focus_positions_to_start(&mut focuses);

    FocusLayout {
        tree_id: format!(
            "{}_{}_focus_tree",
            sanitize_identifier_part(prefix, "focus"),
            tag_part
        ),
        rows: rows
            .into_iter()
            .map(|(y, tokens, focus_ids)| FocusRow {
                y,
                tokens,
                focus_ids,
            })
            .collect(),
        focuses,
        mutuals,
    }
}

pub(crate) fn parse_focus_layout_with_rewards(text: &str, tag: &str, prefix: &str) -> FocusLayout {
    let mut layout = parse_focus_layout(text, tag, prefix);
    let reward_lines = focus_layout_reward_lines(text);
    if !reward_lines.is_empty() {
        if let Some(first) = layout.focuses.first_mut() {
            first.completion_reward = reward_lines;
        }
    }
    layout
}

pub(crate) fn focus_layout_reward_lines(text: &str) -> Vec<String> {
    for line in text.lines() {
        let trimmed = line.trim_start();
        let Some(comment) = trimmed.strip_prefix('#') else {
            continue;
        };
        let comment = comment.trim_start();
        let effects = comment
            .strip_prefix("completion_reward:")
            .or_else(|| comment.strip_prefix("completion_reward："))
            .or_else(|| comment.strip_prefix("国策效果:"))
            .or_else(|| comment.strip_prefix("国策效果："))
            .map(str::trim);
        if let Some(effects) = effects {
            return focus_reward_lines_from_effects(effects);
        }
    }
    Vec::new()
}

pub(crate) fn focus_reward_lines_from_effects(effects: &str) -> Vec<String> {
    let suggestions = suggest_common("focus", effects, None, None, None, None);
    let (lines, comments) = decision_effect_lines(&suggestions);
    let mut out = lines;
    out.extend(comments.into_iter().map(|comment| format!("# {comment}")));
    if out.is_empty() {
        vec!["add_political_power = 50".to_string()]
    } else {
        out
    }
}

pub(crate) fn fallback_focus_description(focus: &FocusNode) -> String {
    let title = focus.title.trim();
    let (pressure, direction) = if title.contains("宪法")
        || title.contains("法制")
        || title.contains("制度")
    {
        (
            "旧秩序留下的合法性裂缝仍在国家机器内部回响。",
            "新的制度安排必须把革命、行政与社会动员重新编织在一起，使国家权威拥有可以被群众承认的形式。",
        )
    } else if title.contains("工业")
        || title.contains("工厂")
        || title.contains("五年计划")
        || title.contains("生产")
        || title.contains("铁路")
    {
        (
            "分散的工厂、铁路与计划机关无法独自承担时代的重压。",
            "围绕生产与运输体系的整顿将把资源调度、地方干部和劳动群众纳入同一条国家建设路线。",
        )
    } else if title.contains("农业")
        || title.contains("农民")
        || title.contains("土地")
        || title.contains("乡村")
    {
        (
            "乡村问题从来不是单纯的粮食账本，而是国家与群众关系的根基。",
            "新的政策必须回应农民的现实利益，同时把乡村重新纳入国家能够组织和保护的政治秩序。",
        )
    } else if title.contains("军")
        || title.contains("舰队")
        || title.contains("防务")
        || title.contains("护路")
    {
        (
            "军队的旧习、派系与物资短缺仍在削弱国家意志。",
            "只有把纪律、指挥和后方支援重新统一起来，武装力量才能真正成为政策路线的可靠支柱。",
        )
    } else if title.contains("经济")
        || title.contains("市场")
        || title.contains("贸易")
        || title.contains("投资")
    {
        (
            "经济恢复带来的活力与不安正在同时扩散。",
            "国家必须为市场、工人和基层机关划出新的边界，让有限的活力服务于更长远的政治目标。",
        )
    } else if title.contains("党")
        || title.contains("委员会")
        || title.contains("国家")
        || title.contains("强化")
    {
        (
            "路线分歧与行政惰性正在消耗国家的行动能力。",
            "党和国家机关必须重新确认自己的组织原则，把分散的命令、干部和群众期待收束为清晰的政治方向。",
        )
    } else {
        (
            "现实的压力已经越过了旧办法能够承受的边界。",
            "围绕这一政策的推进将重新整理国家资源、地方力量与社会期待，为下一阶段的路线选择奠定基础。",
        )
    };
    format!("{pressure}{title}不应只是纸面上的口号，而应成为国家重新组织自身的契机。{direction}")
}

pub(crate) fn fallback_decision_description(card: &Card) -> String {
    let title = card.title.trim();
    if let Some(effect) = card
        .fields
        .get("效果")
        .filter(|value| !value.trim().is_empty())
    {
        let effect = prose_effect_hint(effect);
        format!("围绕{title}的专项措施将由有关机关推动。{effect}这项决议意在把零散的行政命令转化为可以持续执行的国家行动。")
    } else {
        format!("围绕{title}的专项措施将由有关机关推动。它不是临时口号，而是把地方执行、资源调配与政治目标连接起来的行政安排。")
    }
}

pub(crate) fn fallback_idea_description(card: &Card) -> String {
    let title = card.title.trim();
    let origin = card
        .fields
        .get("来源")
        .or_else(|| card.fields.get("获得"))
        .map(String::as_str)
        .unwrap_or("长期的制度变动");
    if let Some(effect) = card
        .fields
        .get("效果")
        .filter(|value| !value.trim().is_empty())
    {
        let effect = prose_effect_hint(effect);
        format!("{title}源自{origin}，已经沉入国家机器与社会关系之中。{effect}它表现为一种持续存在的政治状态，而不是一次新的政策动员。")
    } else {
        format!("{title}源自{origin}，已经沉入国家机器与社会关系之中。它塑造着干部、群众与各级机关面对危机时的判断，也限制着国家调整路线的空间。")
    }
}

pub(crate) fn prose_effect_hint(effect: &str) -> String {
    let mut hints = Vec::new();
    if effect.contains("稳定") {
        hints.push("社会秩序与基层服从因此出现新的变化");
    }
    if effect.contains("战争支持") || effect.contains("动员") {
        hints.push("战争动员与公共情绪也被重新牵引");
    }
    if effect.contains("军工") || effect.contains("民工") || effect.contains("工厂") {
        hints.push("生产体系和地方资源调配受到直接影响");
    }
    if effect.contains("政治点") || effect.contains("权力") {
        hints.push("中央机关获得了更大的政策周转空间");
    }
    if effect.contains("消费品") || effect.contains("经济") || effect.contains("市场") {
        hints.push("经济生活与国家管制之间的平衡被重新调整");
    }
    if effect.contains("海军")
        || effect.contains("陆军")
        || effect.contains("空军")
        || effect.contains("经验")
    {
        hints.push("军队的训练、组织和专业化程度随之改变");
    }
    if hints.is_empty() {
        "这会改变国家内部若干关键制度的运转方式。".to_string()
    } else {
        format!("{}。", hints.join("，"))
    }
}

pub(crate) fn cmd_apply_focus_layout(args: &[String]) -> Result<(), String> {
    let map = parse_args(args);
    let input = normalize_path(&require_value(&map, "input")?)?;
    let mod_root = normalize_path(&require_value(&map, "mod-root")?)?;
    let tag = value(&map, "tag").unwrap_or("TAG");
    let prefix = value(&map, "prefix").unwrap_or("focus");
    let tree_id = value(&map, "tree-id");
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let dependency_mods =
        dependency_mod_roots_for_edited_mod(&map, &mod_root, game_root.is_some())?;
    let game_index = game_root
        .as_ref()
        .map(|path| build_game_index_with_mod_paths(path, &dependency_mods))
        .transpose()?;
    enforce_tag_request_contract(&map, tag, game_index.as_ref())?;
    if game_index.is_none() && !dependency_mods.is_empty() {
        return Err("--mod-path requires --game-root during focus layout application".to_string());
    }
    let text = read_utf8_lossy(&input)?;
    let mut layout = parse_focus_layout_with_rewards(&text, tag, prefix);
    if let Some(tree_id) = tree_id {
        layout.tree_id = tree_id.to_string();
    }
    enforce_strict_focus_layout_gate(&map, &mod_root, &layout, tag, game_index.as_ref())?;
    let changed =
        apply_focus_layout_to_mod_with_index(&mod_root, &layout, tag, prefix, game_index.as_ref())?;

    println!("Applied focus layout: {} focuses", layout.focuses.len());
    if changed.is_empty() {
        println!("No file changes were needed.");
    } else {
        println!("Changed:");
        for path in &changed {
            println!("  {}", path.display());
        }
    }
    run_post_apply_checks(&mod_root, &map, game_index.as_ref(), Some(&input))?;
    if let Some(output) = value(&map, "output") {
        let report = apply_writer_report_json(
            "hoi4skill.focus_layout_apply.v1",
            &input,
            &mod_root,
            tag,
            prefix,
            "focus_count",
            layout.focuses.len(),
            &changed,
        );
        write_or_print(&report, Some(output))?;
    }
    Ok(())
}

pub(crate) fn enforce_strict_focus_layout_gate(
    map: &ArgMap,
    mod_root: &Path,
    layout: &FocusLayout,
    tag: &str,
    game_index: Option<&GameIndex>,
) -> Result<(), String> {
    let options = validation_options_from_args(map);
    enforce_strict_focus_layout_gate_with_options(options, mod_root, layout, tag, game_index)
}

pub(crate) fn enforce_strict_focus_layout_gate_with_options(
    options: ValidationOptions,
    mod_root: &Path,
    layout: &FocusLayout,
    tag: &str,
    game_index: Option<&GameIndex>,
) -> Result<(), String> {
    if !options.strict_code_index {
        return Ok(());
    }
    let Some(index) = game_index else {
        return Err(
            "strict focus layout generation requires --game-root before writing files".to_string(),
        );
    };
    let icon_catalog = collect_focus_goal_icon_catalog(mod_root, Some(index))?;
    let mut checked = layout.clone();
    assign_indexed_focus_icons(&mut checked, mod_root, Some(index), tag)?;
    let mut errors = Vec::new();
    for focus in &checked.focuses {
        let icon = focus.icon.as_deref().unwrap_or("GFX_goal_unknown");
        if icon == "GFX_goal_unknown" || !icon_catalog.contains(icon) {
            errors.push(format!(
                "focus `{}` uses unresolved focus icon `{icon}`; index a real GFX_goal/GFX_focus sprite or provide a verified icon before final generation",
                focus.title
            ));
        }
        for line in &focus.completion_reward {
            if let Some(marker) = unresolved_generation_marker(line) {
                errors.push(format!(
                    "focus `{}` completion_reward contains unresolved marker `{marker}`: {}",
                    focus.title, line
                ));
            }
            let trimmed = line.trim();
            if trimmed.starts_with('#') || trimmed.is_empty() {
                continue;
            }
            if let Some(key) = assignment_key(trimmed) {
                if index.effects.is_empty() {
                    errors.push(format!(
                        "focus `{}` completion_reward uses effect-like key `{key}`, but strict code index has no indexed effects; rebuild the index from `documentation/effects_documentation.md` or load the required game/dependency code before final generation",
                        focus.title
                    ));
                } else if !index.effects.contains(key) {
                    let related = related_code_symbols_text(index, key, Some("effect"));
                    errors.push(format!(
                        "focus `{}` completion_reward maps to unindexed effect `{key}`; verify it with `check-code-symbol --kind effect` before final generation{}",
                        focus.title, related
                    ));
                }
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "strict focus layout generation blocked unresolved AI mappings:\n{}",
            errors.join("\n")
        ))
    }
}

#[allow(dead_code)]
pub(crate) fn apply_focus_layout_to_mod(
    mod_root: &Path,
    layout: &FocusLayout,
    tag: &str,
    prefix: &str,
) -> Result<Vec<PathBuf>, String> {
    apply_focus_layout_to_mod_with_index(mod_root, layout, tag, prefix, None)
}

pub(crate) fn apply_focus_layout_to_mod_with_index(
    mod_root: &Path,
    layout: &FocusLayout,
    tag: &str,
    prefix: &str,
    game_index: Option<&GameIndex>,
) -> Result<Vec<PathBuf>, String> {
    let mut layout = layout.clone();
    assign_indexed_focus_icons(&mut layout, mod_root, game_index, tag)?;
    let existing_target = find_country_focus_tree_target(mod_root, tag)?;
    let localisation = collect_focus_localisation_map(mod_root)?;
    let (focus_path, focus_changed) = if let Some(target) = existing_target {
        offset_layout_y(&mut layout, target.max_y + 1);
        let existing_ids = focus_ids_to_avoid(mod_root, Some(&target), &layout, &localisation)?;
        dedupe_layout_focus_ids(&mut layout, &existing_ids);
        append_focus_layout_to_existing_tree(&target, &layout, &localisation)?
    } else {
        let existing_ids = focus_ids_to_avoid(mod_root, None, &layout, &localisation)?;
        dedupe_layout_focus_ids(&mut layout, &existing_ids);
        let focus_path = mod_root
            .join("common")
            .join("national_focus")
            .join(format!("{prefix}_{tag}_focus.txt"));
        let focus_block = render_focus_tree(&layout, tag);
        let focus_changed = append_unique_blocks(
            &focus_path,
            "# Generated national focus tree by hoi4skill\n",
            &[(layout.tree_id.clone(), focus_block)],
        )?;
        (focus_path, focus_changed)
    };

    let loc_entries = layout
        .focuses
        .iter()
        .flat_map(|focus| {
            [
                (focus.id.clone(), focus.title.clone()),
                (
                    format!("{}_desc", focus.id),
                    focus
                        .description
                        .as_deref()
                        .filter(|value| !value.trim().is_empty())
                        .map(str::to_string)
                        .unwrap_or_else(|| fallback_focus_description(focus)),
                ),
            ]
        })
        .collect::<BTreeMap<_, _>>();
    let loc_path = resolve_safe_localisation_path(mod_root, tag, Some(prefix), game_index);
    let loc_changed = append_localisation_entries(&loc_path, &loc_entries)?;

    let mut changed = Vec::new();
    if focus_changed {
        changed.push(focus_path);
    }
    if loc_changed {
        changed.push(loc_path);
    }
    Ok(changed)
}

pub(crate) fn assign_indexed_focus_icons(
    layout: &mut FocusLayout,
    mod_root: &Path,
    game_index: Option<&GameIndex>,
    tag: &str,
) -> Result<(), String> {
    let catalog = collect_focus_goal_icon_catalog(mod_root, game_index)?;
    if catalog.is_empty() {
        return Ok(());
    }
    for focus in &mut layout.focuses {
        if focus.icon.is_none() {
            let semantic_title = focus_icon_semantic_title(tag, &focus.title);
            focus.icon = choose_focus_icon_from_catalog(&semantic_title, &catalog);
        }
    }
    Ok(())
}

pub(crate) fn collect_focus_goal_icon_catalog(
    mod_root: &Path,
    game_index: Option<&GameIndex>,
) -> Result<BTreeSet<String>, String> {
    let mut icons = BTreeSet::new();
    collect_focus_goal_icons_from_interface(mod_root, &mut icons)?;
    if let Some(index) = game_index {
        icons.extend(index.focus_goal_sprites.iter().cloned());
    }
    Ok(icons)
}

pub(crate) fn collect_focus_goal_icons_from_interface(
    root: &Path,
    icons: &mut BTreeSet<String>,
) -> Result<(), String> {
    let interface_root = root.join("interface");
    if !interface_root.exists() {
        return Ok(());
    }
    for file in collect_files(&interface_root)? {
        if file.extension().and_then(OsStr::to_str).unwrap_or("") != "gfx" {
            continue;
        }
        let text = read_utf8_lossy(&file)?;
        collect_focus_goal_icons_from_gfx_file(&file, &text, icons);
    }
    Ok(())
}

#[derive(Copy, Clone)]
enum FocusGoalGfxFileKind {
    Goals,
    GoalsShine,
}

pub(crate) fn collect_focus_goal_icons_from_gfx_file(
    file: &Path,
    text: &str,
    icons: &mut BTreeSet<String>,
) {
    let Some(kind) = focus_goal_gfx_file_kind(file) else {
        return;
    };
    let mut sprites = BTreeSet::new();
    collect_sprite_names(text, &mut sprites);
    for sprite in sprites {
        if let Some(icon) = focus_goal_catalog_icon_name(&sprite, kind) {
            icons.insert(icon);
        }
    }
}

fn focus_goal_gfx_file_kind(file: &Path) -> Option<FocusGoalGfxFileKind> {
    let stem = file.file_stem().and_then(OsStr::to_str)?;
    let stem = stem.to_ascii_lowercase();
    if stem == "goals_shine" || stem.ends_with("_goals_shine") {
        Some(FocusGoalGfxFileKind::GoalsShine)
    } else if stem == "goals" || stem.ends_with("_goals") {
        Some(FocusGoalGfxFileKind::Goals)
    } else {
        None
    }
}

fn focus_goal_catalog_icon_name(sprite: &str, kind: FocusGoalGfxFileKind) -> Option<String> {
    if sprite == "GFX_goal_unknown" {
        return Some(sprite.to_string());
    }
    if !sprite.starts_with("GFX_") {
        return None;
    }
    match kind {
        FocusGoalGfxFileKind::Goals => (!sprite.ends_with("_shine")).then(|| sprite.to_string()),
        FocusGoalGfxFileKind::GoalsShine => sprite.strip_suffix("_shine").map(str::to_string),
    }
}

#[derive(Clone)]
pub(crate) struct FocusTreeInsertionTarget {
    pub(crate) path: PathBuf,
    pub(crate) range: NamedBlockRange,
    pub(crate) existing_ids: BTreeSet<String>,
    pub(crate) max_y: i32,
    pub(crate) focus_count: usize,
}

#[derive(Clone)]
pub(crate) struct NamedBlockRange {
    pub(crate) close: usize,
    pub(crate) end: usize,
    pub(crate) content: String,
}

pub(crate) fn find_country_focus_tree_target(
    mod_root: &Path,
    tag: &str,
) -> Result<Option<FocusTreeInsertionTarget>, String> {
    let focus_root = mod_root.join("common").join("national_focus");
    if !focus_root.exists() {
        return Ok(None);
    }
    let wanted = sanitize_identifier_part(tag, "TAG").to_ascii_uppercase();
    let mut best: Option<FocusTreeInsertionTarget> = None;
    for file in collect_files(&focus_root)? {
        if file.extension().and_then(OsStr::to_str).unwrap_or("") != "txt" {
            continue;
        }
        let text = read_utf8_lossy(&file)?;
        for range in named_block_ranges(&text, "focus_tree") {
            let country_tag = focus_tree_country_tag(&range.content);
            if country_tag.as_deref() != Some(wanted.as_str()) {
                continue;
            }
            let existing_ids = focus_tree_existing_ids(&range.content);
            let max_y = focus_tree_max_y(&range.content);
            let focus_count = existing_ids.len();
            let candidate = FocusTreeInsertionTarget {
                path: file.clone(),
                range,
                existing_ids,
                max_y,
                focus_count,
            };
            if best
                .as_ref()
                .is_none_or(|current| candidate.focus_count > current.focus_count)
            {
                best = Some(candidate);
            }
        }
    }
    Ok(best)
}

pub(crate) fn append_focus_layout_to_existing_tree(
    target: &FocusTreeInsertionTarget,
    layout: &FocusLayout,
    localisation: &BTreeMap<String, String>,
) -> Result<(PathBuf, bool), String> {
    let append_focuses = layout
        .focuses
        .iter()
        .filter(|focus| !focus_matches_existing_title(target, focus, localisation))
        .collect::<Vec<_>>();

    let text = read_utf8_lossy(&target.path)?;
    if target.range.close >= text.len() || target.range.end > text.len() {
        return Err(format!(
            "{}: focus tree insertion range is out of date",
            target.path.display()
        ));
    }

    let mut rendered = String::new();
    for focus in append_focuses {
        rendered.push('\n');
        rendered.push_str(&render_focus_block(focus));
    }
    if rendered.is_empty() {
        return Ok((target.path.clone(), false));
    }
    let mut updated = String::new();
    updated.push_str(&text[..target.range.close]);
    if !text[..target.range.close].ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&rendered);
    updated.push_str(&text[target.range.close..]);
    fs::write(&target.path, updated)
        .map_err(|e| format!("write {}: {e}", target.path.display()))?;
    Ok((target.path.clone(), true))
}

pub(crate) fn focus_ids_to_avoid(
    mod_root: &Path,
    target: Option<&FocusTreeInsertionTarget>,
    layout: &FocusLayout,
    localisation: &BTreeMap<String, String>,
) -> Result<BTreeSet<String>, String> {
    let mut ids = collect_existing_focus_ids(mod_root)?;
    if let Some(target) = target {
        for focus in &layout.focuses {
            if focus_matches_existing_title(target, focus, localisation) {
                ids.remove(&focus.id);
            }
            for existing_id in &target.existing_ids {
                if localisation
                    .get(existing_id)
                    .is_some_and(|title| title == &focus.title)
                {
                    ids.remove(existing_id);
                }
            }
        }
    }
    Ok(ids)
}

pub(crate) fn focus_matches_existing_title(
    target: &FocusTreeInsertionTarget,
    focus: &FocusNode,
    localisation: &BTreeMap<String, String>,
) -> bool {
    target.existing_ids.contains(&focus.id)
        && localisation
            .get(&focus.id)
            .is_some_and(|title| title == &focus.title)
}

pub(crate) fn collect_existing_focus_ids(mod_root: &Path) -> Result<BTreeSet<String>, String> {
    let focus_root = mod_root.join("common").join("national_focus");
    let mut ids = BTreeSet::new();
    if !focus_root.exists() {
        return Ok(ids);
    }
    for file in collect_files(&focus_root)? {
        if file.extension().and_then(OsStr::to_str).unwrap_or("") != "txt" {
            continue;
        }
        let text = strip_comments(&read_utf8_lossy(&file)?);
        ids.extend(focus_tree_existing_ids(&text));
    }
    Ok(ids)
}

pub(crate) fn offset_layout_y(layout: &mut FocusLayout, offset: i32) {
    if offset <= 0 {
        return;
    }
    for focus in &mut layout.focuses {
        focus.y += offset;
    }
    for row in &mut layout.rows {
        row.y += offset as usize;
    }
    for (_, _, row) in &mut layout.mutuals {
        *row += offset as usize;
    }
}

pub(crate) fn ensure_focus_row_x_spacing(focuses: &mut [FocusNode], min_gap: i32) {
    if min_gap <= 0 {
        return;
    }
    let mut rows: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (idx, focus) in focuses.iter().enumerate() {
        rows.entry(focus.row).or_default().push(idx);
    }
    for indexes in rows.values_mut() {
        indexes.sort_by_key(|idx| (focuses[*idx].x, focuses[*idx].column));
        let mut previous_x: Option<i32> = None;
        for idx in indexes {
            if let Some(previous_x) = previous_x {
                let wanted = previous_x + min_gap;
                if focuses[*idx].x < wanted {
                    focuses[*idx].x = wanted;
                }
            }
            previous_x = Some(focuses[*idx].x);
        }
    }
}

pub(crate) fn anchor_focus_positions_to_start(focuses: &mut [FocusNode]) {
    let Some(anchor) = focuses
        .iter()
        .min_by_key(|focus| (focus.row, focus.column, focus.y, focus.x))
        .map(|focus| (focus.id.clone(), focus.x, focus.y))
    else {
        return;
    };
    for focus in focuses {
        if focus.id == anchor.0 {
            focus.relative_position_id = None;
            focus.relative_x = None;
            focus.relative_y = None;
            continue;
        }
        focus.relative_position_id = Some(anchor.0.clone());
        focus.relative_x = Some(focus.x - anchor.1);
        focus.relative_y = Some(focus.y - anchor.2);
    }
}

pub(crate) fn dedupe_layout_focus_ids(layout: &mut FocusLayout, existing_ids: &BTreeSet<String>) {
    let mut used = existing_ids.clone();
    let mut id_map = BTreeMap::new();
    for focus in &mut layout.focuses {
        let original = focus.id.clone();
        let mut id = original.clone();
        let mut n = 2;
        while used.contains(&id) {
            id = format!("{original}_{n}");
            n += 1;
        }
        used.insert(id.clone());
        if id != original {
            id_map.insert(original, id.clone());
            focus.id = id;
        }
    }
    if id_map.is_empty() {
        return;
    }
    for focus in &mut layout.focuses {
        if let Some(relative_id) = &mut focus.relative_position_id {
            if let Some(new_id) = id_map.get(relative_id) {
                *relative_id = new_id.clone();
            }
        }
        for value in focus
            .prerequisite
            .iter_mut()
            .chain(focus.mutually_exclusive.iter_mut())
        {
            if let Some(mapped) = id_map.get(value) {
                *value = mapped.clone();
            }
        }
        for group in &mut focus.prerequisite_groups {
            for value in group {
                if let Some(mapped) = id_map.get(value) {
                    *value = mapped.clone();
                }
            }
        }
    }
    for row in &mut layout.rows {
        for id in &mut row.focus_ids {
            if let Some(mapped) = id_map.get(id) {
                *id = mapped.clone();
            }
        }
    }
    for (left, right, _) in &mut layout.mutuals {
        if let Some(mapped) = id_map.get(left) {
            *left = mapped.clone();
        }
        if let Some(mapped) = id_map.get(right) {
            *right = mapped.clone();
        }
    }
}

pub(crate) fn focus_tree_country_tag(tree: &str) -> Option<String> {
    blocks_named(tree, "country")
        .first()
        .and_then(|block| block_assignment(block, "tag"))
}

pub(crate) fn focus_tree_existing_ids(tree: &str) -> BTreeSet<String> {
    blocks_named(tree, "focus")
        .into_iter()
        .filter_map(|block| block_assignment(&block, "id"))
        .collect()
}

pub(crate) fn focus_tree_max_y(tree: &str) -> i32 {
    let nodes: Vec<(Option<String>, i32, Option<String>)> = blocks_named(tree, "focus")
        .into_iter()
        .filter_map(|block| {
            let y = block_assignment(&block, "y")?.parse::<i32>().ok()?;
            let id = block_assignment(&block, "id");
            let rel = block_assignment(&block, "relative_position_id");
            Some((id, y, rel))
        })
        .collect();
    if nodes.is_empty() {
        return -1;
    }
    let mut by_id: HashMap<&str, (i32, Option<&str>)> = HashMap::new();
    for (id, y, rel) in &nodes {
        if let Some(id) = id.as_deref() {
            by_id.insert(id, (*y, rel.as_deref()));
        }
    }
    fn resolve_y(
        id: &str,
        by_id: &HashMap<&str, (i32, Option<&str>)>,
        memo: &mut HashMap<String, i32>,
        visiting: &mut BTreeSet<String>,
    ) -> i32 {
        if let Some(&cached) = memo.get(id) {
            return cached;
        }
        let Some(&(local_y, rel)) = by_id.get(id) else {
            return 0;
        };
        if !visiting.insert(id.to_string()) {
            return local_y;
        }
        let resolved = match rel {
            Some(parent_id) => local_y + resolve_y(parent_id, by_id, memo, visiting),
            None => local_y,
        };
        visiting.remove(id);
        memo.insert(id.to_string(), resolved);
        resolved
    }
    let mut memo: HashMap<String, i32> = HashMap::new();
    let mut visiting = BTreeSet::new();
    let mut max_y = -1;
    for (id, y, rel) in &nodes {
        let abs_y = match id.as_deref() {
            Some(id) => resolve_y(id, &by_id, &mut memo, &mut visiting),
            None => match rel.as_deref() {
                Some(parent_id) => y + resolve_y(parent_id, &by_id, &mut memo, &mut visiting),
                None => *y,
            },
        };
        if abs_y > max_y {
            max_y = abs_y;
        }
    }
    max_y
}

pub(crate) fn named_block_ranges(text: &str, name: &str) -> Vec<NamedBlockRange> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut in_quote = false;
    let mut escape = false;
    let mut in_comment = false;
    while i < bytes.len() {
        let ch = bytes[i];
        if in_comment {
            if ch == b'\n' || ch == b'\r' {
                in_comment = false;
            }
            i += 1;
            continue;
        }
        if in_quote {
            if ch == b'"' && !escape {
                in_quote = false;
            }
            escape = ch == b'\\' && !escape;
            i += 1;
            continue;
        }
        if ch == b'#' {
            in_comment = true;
            i += 1;
            continue;
        }
        if ch == b'"' {
            in_quote = true;
            escape = false;
            i += 1;
            continue;
        }
        if !is_identifier_byte(ch) {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && is_identifier_byte(bytes[i]) {
            i += 1;
        }
        if &text[start..i] != name {
            continue;
        }
        let mut open = i;
        while open < bytes.len() && bytes[open].is_ascii_whitespace() {
            open += 1;
        }
        if open < bytes.len() && bytes[open] == b'=' {
            open += 1;
            while open < bytes.len() && bytes[open].is_ascii_whitespace() {
                open += 1;
            }
        }
        if open < bytes.len() && bytes[open] == b'{' {
            if let Some((content, close)) = braced_content_at(text, open) {
                out.push(NamedBlockRange {
                    close,
                    end: close + 1,
                    content,
                });
                i = close + 1;
                continue;
            }
            break;
        }
    }
    out
}

pub(crate) fn render_focus_tree(layout: &FocusLayout, tag: &str) -> String {
    let max_y = layout.focuses.iter().map(|f| f.y).max().unwrap_or(0);
    let continuous_y = ((max_y + 3).max(7) * 140).max(1200);
    let mut out = String::new();
    out.push_str("focus_tree = {\n");
    out.push_str(&format!("\tid = {}\n", layout.tree_id));
    out.push_str("\tcountry = {\n\t\tfactor = 0\n\t\tmodifier = {\n\t\t\tadd = 10\n");
    out.push_str(&format!("\t\t\ttag = {tag}\n"));
    out.push_str("\t\t}\n\t}\n");
    out.push_str("\tdefault = no\n");
    out.push_str(&format!(
        "\tcontinuous_focus_position = {{ x = 50 y = {continuous_y} }}\n"
    ));
    for focus in &layout.focuses {
        out.push('\n');
        out.push_str(&render_focus_block(focus));
    }
    out.push_str("}\n");
    out
}

pub(crate) fn render_focus_block(focus: &FocusNode) -> String {
    let mut out = String::new();
    out.push_str("\tfocus = {\n");
    out.push_str(&format!("\t\tid = {}\n", focus.id));
    let icon = focus.icon.as_deref().unwrap_or("GFX_goal_unknown");
    out.push_str(&format!("\t\ticon = {icon}\n"));
    out.push_str(&format!(
        "\t\tx = {}\n",
        focus.relative_x.unwrap_or(focus.x)
    ));
    out.push_str(&format!(
        "\t\ty = {}\n",
        focus.relative_y.unwrap_or(focus.y)
    ));
    if !focus.prerequisite_groups.is_empty() {
        for group in &focus.prerequisite_groups {
            if group.is_empty() {
                continue;
            }
            let inner = group
                .iter()
                .map(|parent| format!("focus = {parent}"))
                .collect::<Vec<_>>()
                .join(" ");
            out.push_str(&format!("\t\tprerequisite = {{ {inner} }}\n"));
        }
    } else {
        for parent in &focus.prerequisite {
            out.push_str(&format!("\t\tprerequisite = {{ focus = {parent} }}\n"));
        }
    }
    for other in &focus.mutually_exclusive {
        out.push_str(&format!("\t\tmutually_exclusive = {{ focus = {other} }}\n"));
    }
    if let Some(relative_id) = &focus.relative_position_id {
        out.push_str(&format!("\t\trelative_position_id = {relative_id}\n"));
    }
    out.push_str(&format!(
        "\t\tcost = {}\n",
        focus.cost.as_deref().unwrap_or("10")
    ));
    out.push_str("\t\tai_will_do = {\n\t\t\tfactor = 100\n\t\t}\n\n");
    render_focus_script_block(&mut out, "allow_branch", &focus.allow_branch, false);
    render_focus_script_block(&mut out, "available", &focus.available, true);
    out.push('\n');
    render_focus_script_block(&mut out, "bypass", &focus.bypass, true);
    out.push_str(&format!(
        "\t\tcancel_if_invalid = {}\n",
        focus.cancel_if_invalid.as_deref().unwrap_or("yes")
    ));
    out.push_str(&format!(
        "\t\tcontinue_if_invalid = {}\n",
        focus.continue_if_invalid.as_deref().unwrap_or("no")
    ));
    out.push_str(&format!(
        "\t\tavailable_if_capitulated = {}\n\n",
        focus.available_if_capitulated.as_deref().unwrap_or("no")
    ));
    render_focus_script_block(&mut out, "select_effect", &focus.select_effect, false);
    out.push_str("\t\tcompletion_reward = {\n");
    if !focus.completion_reward.is_empty() {
        for line in &focus.completion_reward {
            out.push_str(&indent_lines(line, "\t\t\t"));
        }
    }
    out.push_str("\t\t}\n");
    out.push_str("\t}\n");
    out
}

fn render_focus_script_block(out: &mut String, name: &str, lines: &[String], include_empty: bool) {
    if lines.is_empty() && !include_empty {
        return;
    }
    out.push_str(&format!("\t\t{name} = {{\n"));
    for line in lines {
        out.push_str(&indent_lines(line, "\t\t\t"));
    }
    out.push_str("\t\t}\n");
}

pub(crate) fn choose_focus_icon_from_catalog(
    title: &str,
    catalog: &BTreeSet<String>,
) -> Option<String> {
    if catalog.is_empty() {
        return None;
    }
    let mut best: Option<(i32, bool, String)> = None;
    for icon in catalog {
        let score = semantic_reference_score(title, icon, 5);
        let country_match = semantic_reference_country_match(title, icon);
        if best
            .as_ref()
            .is_none_or(|(best_score, best_country_match, best_icon)| {
                score > *best_score
                    || (score == *best_score && country_match && !*best_country_match)
                    || (score == *best_score
                        && country_match == *best_country_match
                        && icon < best_icon)
            })
        {
            best = Some((score, country_match, icon.clone()));
        }
    }
    best.map(|(_, _, icon)| icon)
}

pub(crate) fn focus_icon_semantic_title(tag: &str, title: &str) -> String {
    let tag = sanitize_identifier_part(tag, "").to_ascii_uppercase();
    if tag.is_empty() || title_has_country_context(title) {
        title.to_string()
    } else {
        format!("{tag} {title}")
    }
}

pub(crate) fn semantic_reference_score(
    title: &str,
    reference: &str,
    placeholder_penalty: i32,
) -> i32 {
    let keywords = focus_icon_keywords(title);
    let lower = reference.to_ascii_lowercase();
    let mut score = 1;
    for keyword in &keywords {
        if is_country_reference_term(keyword) {
            continue;
        }
        if reference_contains_semantic_term(&lower, keyword) {
            score += 10;
            if reference_contains_exact_token(&lower, keyword) {
                score += 3;
            }
        }
    }
    if lower.contains("_generic_") {
        score += 3;
    }
    if contains_ascii_any(&lower, &["attack_", "crush_", "counter_", "anti_", "ban_"]) {
        score -= 4;
    }
    for family in SEMANTIC_IDEOLOGY_FAMILIES {
        if reference_contains_semantic_any(&lower, family.reference_terms)
            && !contains_text_any(title, family.title_terms)
        {
            score -= family.mismatch_penalty;
        }
    }
    if reference_contains_semantic_any(
        &lower,
        &["armor", "armored", "air", "naval", "tank", "fleet"],
    ) && !contains_text_any(
        title,
        &[
            "军", "武装", "战争", "空军", "海军", "坦克", "装甲", "舰", "航空", "飞机",
        ],
    ) {
        score -= 6;
    }
    if contains_ascii_any(&lower, &["unknown", "placeholder"]) {
        score -= placeholder_penalty;
    }
    score
}

pub(crate) fn semantic_reference_country_match(title: &str, reference: &str) -> bool {
    let lower_ref = reference.to_ascii_lowercase();
    let ref_tokens: Vec<&str> = lower_ref
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    let mut tags: Vec<String> = Vec::new();
    for raw in title.split(|c: char| !c.is_ascii_alphanumeric()) {
        if raw.len() == 3 && raw.chars().all(|c| c.is_ascii_uppercase()) {
            tags.push(raw.to_ascii_lowercase());
        }
    }
    for (terms, tag) in [
        (&["苏联", "苏维埃", "俄国", "俄罗斯"][..], "sov"),
        (&["德国", "德意志"][..], "ger"),
        (&["美国"][..], "usa"),
        (&["英国", "不列颠"][..], "eng"),
        (&["法国", "法兰西"][..], "fra"),
        (&["意大利"][..], "ita"),
        (&["日本"][..], "jap"),
        (&["中国", "中华"][..], "chi"),
        (&["朝鲜", "韩国"][..], "kor"),
        (&["波兰"][..], "pol"),
        (&["西班牙"][..], "spa"),
    ] {
        if terms.iter().any(|term| title.contains(term)) {
            tags.push(tag.to_string());
        }
    }
    for tag_lower in tags {
        if ref_tokens.iter().any(|t| *t == tag_lower) {
            return true;
        }
        for alias in country_tag_sprite_aliases(&tag_lower) {
            if ref_tokens.iter().any(|t| t == alias) {
                return true;
            }
        }
    }
    false
}

fn country_tag_sprite_aliases(tag_lower: &str) -> &'static [&'static str] {
    match tag_lower {
        "sov" => &["soviet", "russia", "russian", "ussr"],
        "ger" => &["germany", "german", "reich"],
        "usa" => &["american", "america"],
        "eng" => &["britain", "british", "uk"],
        "fra" => &["france", "french"],
        "ita" => &["italy", "italian"],
        "jap" => &["japan", "japanese"],
        "chi" | "prc" => &["china", "chinese"],
        "kor" => &["korea", "korean"],
        "pol" => &["poland", "polish"],
        "spa" | "spr" => &["spain", "spanish"],
        _ => &[],
    }
}

pub(crate) fn focus_icon_keywords(title: &str) -> Vec<&'static str> {
    let mut keywords = Vec::new();
    add_keywords_if(
        &mut keywords,
        title,
        &["社会主义", "社民", "社会民主"],
        &["socialism", "socialist", "social_democracy", "social"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["共产", "左翼", "马克思", "列宁", "布尔什维克"],
        &["communist", "communism", "communists", "left"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["民主", "选举", "议会", "宪政", "自由", "共和"],
        &[
            "democratic",
            "democracy",
            "election",
            "vote",
            "voter",
            "registration",
            "parliament",
            "constitution",
            "constitutional",
            "liberal",
            "liberty",
            "republic",
        ],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["保守", "传统", "秩序", "基督教民主"],
        &["conservative", "conservatism", "traditional", "order"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["法西斯", "纳粹", "极右", "黑衫", "国家社会主义"],
        &[
            "fascist",
            "fascism",
            "nazi",
            "national_socialist",
            "blackshirt",
        ],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["民族主义", "民族", "国家主义"],
        &["national", "nationalism", "nationalist"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["君主", "王室", "国王", "皇帝", "帝制", "复辟", "保皇"],
        &[
            "monarchist",
            "monarchy",
            "royal",
            "king",
            "emperor",
            "kaiser",
            "tsar",
        ],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["无政府", "安那其", "工团", "工团主义"],
        &["anarchist", "anarchism", "syndicalist", "syndicalism"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["不结盟", "中立", "军政府", "威权", "独裁"],
        &[
            "non_aligned",
            "neutrality",
            "junta",
            "authoritarian",
            "dictatorship",
        ],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["工人", "工农", "无产"],
        &["worker", "workers", "proletarian", "proletariat"],
    );
    add_keywords_if(&mut keywords, title, &["人民"], &["people", "peoples"]);
    add_keywords_if(&mut keywords, title, &["革命"], &["revolution"]);
    add_keywords_if(
        &mut keywords,
        title,
        &["红军"],
        &["red", "red_army", "army"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["起义", "暴动", "起事"],
        &["uprising", "revolt", "revolution"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["领袖", "领导人"],
        &["leader", "portrait"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["主席"],
        &["chairman", "leader", "portrait"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["总统"],
        &[
            "president",
            "leader",
            "portrait",
            "election",
            "vote",
            "voter",
            "registration",
            "act",
        ],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["总理", "首相"],
        &["prime_minister", "minister", "leader", "portrait"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["国王"],
        &["king", "royal", "leader", "portrait"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["皇帝"],
        &["emperor", "kaiser", "royal", "leader", "portrait"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["元帅"],
        &["marshal", "field_marshal", "leader", "portrait"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["将军"],
        &["general", "leader", "portrait"],
    );
    add_keywords_if(
        &mut keywords,
        title,
        &["部长", "顾问"],
        &["minister", "advisor", "leader", "portrait"],
    );
    if title.contains("海军") || title.contains("舰") || title.contains("港口") {
        keywords.extend(["navy", "naval", "fleet", "dockyard", "ship"]);
    }
    if title.contains("空军") || title.contains("航空") || title.contains("飞机") {
        keywords.extend(["air", "airforce", "aviation", "plane"]);
    }
    if title.contains("军") || title.contains("战争") || title.contains("武装") {
        keywords.extend(["army", "military", "war", "doctrine"]);
    }
    if title.contains("游击队") || title.contains("游击") {
        keywords.extend(["partisan", "partisans", "guerrilla", "resistance"]);
    }
    if title.contains("动员") || title.contains("市民") || title.contains("群众") {
        keywords.extend(["mobilization", "mobilize", "social", "people"]);
    }
    if title.contains("夺回") || title.contains("光复") || title.contains("解放") {
        keywords.extend([
            "liberation",
            "liberate",
            "reclaim",
            "recapture",
            "independence",
        ]);
    }
    if title.contains("调停")
        || title.contains("邀请")
        || title.contains("联系")
        || title.contains("联合")
    {
        keywords.extend(["diplomacy", "alliance", "cooperation", "befriend"]);
    }
    if title.contains("支持") || title.contains("援助") {
        keywords.extend(["support", "aid", "assistance"]);
    }
    if (title.contains("政府") && !title.contains("无政府")) || title.contains("共和国") {
        keywords.extend(["government", "republic", "political"]);
    }
    if title.contains("改革") || title.contains("改组") || title.contains("整顿") {
        keywords.extend(["reform", "political"]);
    }
    if title.contains("法案") || title.contains("立法") {
        keywords.extend(["act", "law"]);
    }
    if title.contains("独立") {
        keywords.extend(["independence"]);
    }
    if title.contains("工业")
        || title.contains("工厂")
        || title.contains("五年")
        || title.contains("建设")
        || title.contains("生产")
    {
        keywords.extend([
            "factory",
            "industry",
            "industrial",
            "construct",
            "construction",
            "production",
        ]);
    }
    if title.contains("农业") || title.contains("农民") || title.contains("土地") {
        keywords.extend(["agriculture", "farm", "peasant", "consumer"]);
    }
    if title.contains("铁路") || title.contains("交通") || title.contains("运输") {
        keywords.extend(["rail", "railway", "infrastructure", "transport"]);
    }
    if title.contains("经济") || title.contains("市场") || title.contains("贸易") {
        keywords.extend([
            "trade", "market", "economic", "economy", "planned", "consumer",
        ]);
    }
    if keywords.is_empty() {
        keywords.extend(["political", "reform"]);
    }
    keywords.sort();
    keywords.dedup();
    keywords
}

fn add_keywords_if(
    keywords: &mut Vec<&'static str>,
    title: &str,
    needles: &[&str],
    additions: &[&'static str],
) {
    if contains_text_any(title, needles) {
        keywords.extend(additions);
    }
}

fn contains_text_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| text.contains(needle))
}

pub(crate) fn contains_ascii_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| text.contains(needle))
}

fn reference_contains_semantic_any(reference: &str, terms: &[&str]) -> bool {
    terms
        .iter()
        .any(|term| reference_contains_semantic_term(reference, term))
}

fn reference_contains_semantic_term(reference: &str, term: &str) -> bool {
    if term.len() <= 4 {
        return reference
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|token| token == term);
    }
    reference.contains(term)
}

fn reference_contains_exact_token(reference: &str, term: &str) -> bool {
    reference
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|token| token == term)
}

fn title_has_country_context(title: &str) -> bool {
    let _ = title;
    false
}

fn is_country_reference_term(term: &str) -> bool {
    let _ = term;
    false
}

struct SemanticFamily {
    title_terms: &'static [&'static str],
    reference_terms: &'static [&'static str],
    mismatch_penalty: i32,
}

const SEMANTIC_IDEOLOGY_FAMILIES: &[SemanticFamily] = &[
    SemanticFamily {
        title_terms: &[
            "共产",
            "社会主义",
            "社民",
            "马克思",
            "列宁",
            "布尔什维克",
            "苏维埃",
            "工人",
            "无产",
        ],
        reference_terms: &["communist", "communism", "socialist", "socialism"],
        mismatch_penalty: 10,
    },
    SemanticFamily {
        title_terms: &["民主", "选举", "议会", "宪政", "自由", "共和"],
        reference_terms: &[
            "democratic",
            "democracy",
            "liberal",
            "election",
            "parliament",
        ],
        mismatch_penalty: 8,
    },
    SemanticFamily {
        title_terms: &["法西斯", "纳粹", "极右", "黑衫", "国家社会主义"],
        reference_terms: &["fascist", "fascism", "nazi", "blackshirt"],
        mismatch_penalty: 12,
    },
    SemanticFamily {
        title_terms: &["君主", "王室", "国王", "皇帝", "帝制", "复辟", "保皇"],
        reference_terms: &["monarchist", "monarchy", "royal", "kaiser", "tsar"],
        mismatch_penalty: 10,
    },
    SemanticFamily {
        title_terms: &["无政府", "安那其", "工团"],
        reference_terms: &["anarchist", "anarchism", "syndicalist", "syndicalism"],
        mismatch_penalty: 10,
    },
];

pub(crate) fn link_mutual(focuses: &mut [FocusNode], left: &str, right: &str) {
    for f in focuses {
        if f.id == left && !f.mutually_exclusive.iter().any(|x| x == right) {
            f.mutually_exclusive.push(right.to_string());
        }
        if f.id == right && !f.mutually_exclusive.iter().any(|x| x == left) {
            f.mutually_exclusive.push(left.to_string());
        }
    }
}

pub(crate) fn parse_focus_token(token: &str) -> (String, Option<String>) {
    let token = token.trim();
    if let Some((title, hint)) = token.rsplit_once('|') {
        let title = title.trim();
        let hint = sanitize_identifier_part(hint.trim(), "");
        if !title.is_empty() && !hint.is_empty() {
            return (title.to_string(), Some(hint));
        }
    }
    if let Some((title, hint)) = bracket_id_hint(token, '[', ']') {
        return (title, Some(hint));
    }
    if let Some((title, hint)) = paren_id_hint(token) {
        return (title, Some(hint));
    }
    (token.to_string(), None)
}

pub(crate) fn infer_focus_prerequisites_with_mutuals(
    focuses: &mut [FocusNode],
    mutuals: &[(String, String, usize)],
) {
    let mut row_counts: BTreeMap<usize, usize> = BTreeMap::new();
    for focus in focuses.iter() {
        *row_counts.entry(focus.row).or_default() += 1;
    }
    for idx in 0..focuses.len() {
        if focuses[idx].row == 0 {
            continue;
        }
        if !focuses[idx].prerequisite.is_empty() || !focuses[idx].prerequisite_groups.is_empty() {
            continue;
        }
        let current_row = focuses[idx].row;
        let Some(prev_row) = focuses
            .iter()
            .filter(|f| f.row < current_row)
            .map(|f| f.row)
            .max()
        else {
            continue;
        };
        let current_count = row_counts.get(&current_row).copied().unwrap_or(1);
        let prev_count = row_counts.get(&prev_row).copied().unwrap_or(1);
        let fx = focuses[idx].x;

        let mut converged_pair: Option<(String, String)> = None;
        for (left_id, right_id, m_row) in mutuals {
            if *m_row != prev_row {
                continue;
            }
            let Some(left_x) = focuses.iter().find(|f| f.id == *left_id).map(|f| f.x) else {
                continue;
            };
            let Some(right_x) = focuses.iter().find(|f| f.id == *right_id).map(|f| f.x) else {
                continue;
            };
            let (min_x, max_x) = (left_x.min(right_x), left_x.max(right_x));
            let strictly_between = min_x < fx && fx < max_x;
            let bracketed_convergence = current_count < prev_count && min_x <= fx && fx <= max_x;
            if strictly_between || bracketed_convergence {
                converged_pair = Some((left_id.clone(), right_id.clone()));
                break;
            }
        }

        if let Some((left_id, right_id)) = converged_pair {
            focuses[idx].prerequisite = vec![left_id.clone(), right_id.clone()];
            focuses[idx].prerequisite_groups = vec![vec![left_id, right_id]];
            continue;
        }

        let parent_id = focuses
            .iter()
            .filter(|f| f.row == prev_row)
            .min_by_key(|f| ((f.x - fx).abs(), f.y, f.x))
            .map(|f| f.id.clone());
        if let Some(parent_id) = parent_id {
            focuses[idx].prerequisite.push(parent_id.clone());
            focuses[idx].prerequisite_groups.push(vec![parent_id]);
        }
    }
}

pub(crate) fn parse_prerequisite_groups(value: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let mut flat = Vec::new();
    let mut groups = Vec::new();
    for and_part in value.split(['+', ';', '；']) {
        let mut or_group = Vec::new();
        for raw in and_part.split(['|', '/', '或']) {
            for item in split_cn_list(raw) {
                let item = item.trim();
                if !item.is_empty() {
                    if !flat.iter().any(|existing| existing == item) {
                        flat.push(item.to_string());
                    }
                    if !or_group.iter().any(|existing| existing == item) {
                        or_group.push(item.to_string());
                    }
                }
            }
        }
        if !or_group.is_empty() {
            groups.push(or_group);
        }
    }
    (flat, groups)
}

pub(crate) struct FocusTokenAttributes {
    pub(crate) title: String,
    pub(crate) description: Option<String>,
    pub(crate) id_hint: Option<String>,
    pub(crate) icon: Option<String>,
    pub(crate) x: Option<i32>,
    pub(crate) y: Option<i32>,
    pub(crate) cost: Option<String>,
    pub(crate) prerequisite: Vec<String>,
    pub(crate) prerequisite_groups: Vec<Vec<String>>,
    pub(crate) available: Vec<String>,
    pub(crate) bypass: Vec<String>,
    pub(crate) allow_branch: Vec<String>,
    pub(crate) cancel_if_invalid: Option<String>,
    pub(crate) continue_if_invalid: Option<String>,
    pub(crate) available_if_capitulated: Option<String>,
    pub(crate) select_effect: Vec<String>,
    pub(crate) completion_reward: Vec<String>,
}

pub(crate) fn parse_focus_token_attributes(token: &str) -> FocusTokenAttributes {
    let parts = token
        .split('|')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>();
    if parts.len() <= 1
        || parts[1..]
            .iter()
            .all(|part| split_focus_attribute(part).is_none())
    {
        let (title, id_hint) = parse_focus_token(token);
        return FocusTokenAttributes {
            title,
            description: None,
            id_hint,
            icon: None,
            x: None,
            y: None,
            cost: None,
            prerequisite: Vec::new(),
            prerequisite_groups: Vec::new(),
            available: Vec::new(),
            bypass: Vec::new(),
            allow_branch: Vec::new(),
            cancel_if_invalid: None,
            continue_if_invalid: None,
            available_if_capitulated: None,
            select_effect: Vec::new(),
            completion_reward: Vec::new(),
        };
    }
    let mut parts = parts.into_iter();
    let first = parts.next().unwrap_or(token.trim());
    let (title, mut id_hint) = parse_focus_token(first);
    let mut attrs = FocusTokenAttributes {
        title,
        description: None,
        id_hint: id_hint.take(),
        icon: None,
        x: None,
        y: None,
        cost: None,
        prerequisite: Vec::new(),
        prerequisite_groups: Vec::new(),
        available: Vec::new(),
        bypass: Vec::new(),
        allow_branch: Vec::new(),
        cancel_if_invalid: None,
        continue_if_invalid: None,
        available_if_capitulated: None,
        select_effect: Vec::new(),
        completion_reward: Vec::new(),
    };
    for part in parts {
        let Some((key, value)) = split_focus_attribute(part) else {
            continue;
        };
        let key_lower = key.to_ascii_lowercase();
        match key_lower.as_str() {
            "id" | "focus_id" => {
                let hint = sanitize_identifier_part(value, "");
                if !hint.is_empty() {
                    attrs.id_hint = Some(hint);
                }
            }
            "icon" | "gfx" => {
                let icon = value.trim();
                if !icon.is_empty() {
                    attrs.icon = Some(icon.to_string());
                }
            }
            "desc" | "description" => {
                let desc = value.trim();
                if !desc.is_empty() {
                    attrs.description = Some(desc.to_string());
                }
            }
            "x" => attrs.x = value.trim().parse::<i32>().ok(),
            "y" => attrs.y = value.trim().parse::<i32>().ok(),
            "cost" => {
                let cost = value.trim();
                if !cost.is_empty() {
                    attrs.cost = Some(cost.to_string());
                }
            }
            "days" | "duration" => {
                if let Ok(days) = value.trim().parse::<f64>() {
                    attrs.cost = Some(format_focus_cost(days / 7.0));
                }
            }
            "prerequisite" | "prereq" | "parent" => {
                let (flat, groups) = parse_prerequisite_groups(value);
                attrs.prerequisite.extend(flat);
                attrs.prerequisite_groups.extend(groups);
            }
            "available" => attrs.available = focus_script_lines_from_attribute(value),
            "bypass" => attrs.bypass = focus_script_lines_from_attribute(value),
            "allow_branch" | "allowbranch" => {
                attrs.allow_branch = focus_script_lines_from_attribute(value);
            }
            "cancel_if_invalid" => attrs.cancel_if_invalid = normalize_focus_bool(value),
            "continue_if_invalid" => attrs.continue_if_invalid = normalize_focus_bool(value),
            "available_if_capitulated" => {
                attrs.available_if_capitulated = normalize_focus_bool(value)
            }
            "select_effect" => attrs.select_effect = focus_script_lines_from_attribute(value),
            "reward" | "completion_reward" => {
                attrs.completion_reward = focus_reward_lines_from_effects(value);
            }
            _ if key == "图标" => {
                let icon = value.trim();
                if !icon.is_empty() {
                    attrs.icon = Some(icon.to_string());
                }
            }
            _ if key == "前置" || key == "前置国策" => {
                let (flat, groups) = parse_prerequisite_groups(value);
                attrs.prerequisite.extend(flat);
                attrs.prerequisite_groups.extend(groups);
            }
            _ if key == "描述" => {
                let desc = value.trim();
                if !desc.is_empty() {
                    attrs.description = Some(desc.to_string());
                }
            }
            _ if key == "可用条件" => {
                attrs.available = focus_script_lines_from_attribute(value)
            }
            _ if key == "跳过条件" => attrs.bypass = focus_script_lines_from_attribute(value),
            _ if key == "显示条件" || key == "按条件显示" => {
                attrs.allow_branch = focus_script_lines_from_attribute(value);
            }
            _ if key == "开始效果" || key == "开始时效果" => {
                attrs.select_effect = focus_script_lines_from_attribute(value);
            }
            _ if key == "奖励" || key == "国策效果" => {
                attrs.completion_reward = focus_reward_lines_from_effects(value);
            }
            _ => {}
        }
    }
    attrs
}

fn focus_script_lines_from_attribute(value: &str) -> Vec<String> {
    value
        .replace('\r', "\n")
        .split(['\n', ';'])
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

fn normalize_focus_bool(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let lower = value.to_ascii_lowercase();
    if matches!(lower.as_str(), "yes" | "true" | "1") {
        Some("yes".to_string())
    } else if matches!(lower.as_str(), "no" | "false" | "0") {
        Some("no".to_string())
    } else {
        Some(value.to_string())
    }
}

fn format_focus_cost(value: f64) -> String {
    if !value.is_finite() {
        return "10".to_string();
    }
    let rounded = (value * 1000.0).round() / 1000.0;
    if rounded.fract().abs() < f64::EPSILON {
        format!("{}", rounded as i64)
    } else {
        let mut out = format!("{rounded:.3}");
        while out.contains('.') && out.ends_with('0') {
            out.pop();
        }
        if out.ends_with('.') {
            out.pop();
        }
        out
    }
}

pub(crate) fn split_focus_attribute(part: &str) -> Option<(&str, &str)> {
    let (idx, sep) = part
        .char_indices()
        .find(|(_, ch)| matches!(*ch, '=' | ':' | '：' | '＝'))?;
    let value_start = idx + sep.len_utf8();
    Some((part[..idx].trim(), part[value_start..].trim()))
}

pub(crate) fn bracket_id_hint(token: &str, open: char, close: char) -> Option<(String, String)> {
    let trimmed = token.trim();
    let close_idx = trimmed.rfind(close)?;
    if close_idx + close.len_utf8() != trimmed.len() {
        return None;
    }
    let open_idx = trimmed[..close_idx].rfind(open)?;
    let title = trimmed[..open_idx].trim();
    let hint = trimmed[open_idx + open.len_utf8()..close_idx].trim();
    let hint = sanitize_identifier_part(hint, "");
    (!title.is_empty() && !hint.is_empty()).then(|| (title.to_string(), hint))
}

pub(crate) fn paren_id_hint(token: &str) -> Option<(String, String)> {
    let (title, raw_hint) = bracket_id_hint(token, '(', ')')?;
    let hint = raw_hint
        .strip_prefix("id_")
        .or_else(|| raw_hint.strip_prefix("id"))
        .unwrap_or(&raw_hint)
        .trim_start_matches('_');
    let hint = sanitize_identifier_part(hint, "");
    (!hint.is_empty()).then_some((title, hint))
}

pub(crate) fn focus_identifier(
    tag: &str,
    title: &str,
    id_hint: Option<&str>,
    fallback: &str,
) -> String {
    let tag = sanitize_identifier_part(tag, "TAG").to_ascii_uppercase();
    let mut fragment = id_hint
        .map(|hint| sanitize_identifier_part(hint, ""))
        .filter(|hint| !hint.is_empty())
        .or_else(|| english_focus_fragment(title))
        .unwrap_or_else(|| sanitize_identifier_part(fallback, "focus"));
    let tag_prefix = format!("{}_", tag.to_ascii_lowercase());
    if let Some(stripped) = fragment.strip_prefix(&tag_prefix) {
        fragment = stripped.to_string();
    }
    if is_position_fallback_focus_fragment(&fragment) {
        fragment = sanitize_identifier_part(fallback, "generated_focus");
        if is_position_fallback_focus_fragment(&fragment) {
            fragment = "generated_focus".to_string();
        }
    }
    let mut id = format!("{tag}_{fragment}");
    if is_position_fallback_focus_id(&id) {
        fragment = sanitize_identifier_part(fallback, "generated_focus");
        id = format!("{tag}_{fragment}");
        if is_position_fallback_focus_id(&id) {
            id = format!("{tag}_generated_focus");
        }
    }
    id
}

pub(crate) fn generated_focus_fallback_fragment(index: usize) -> String {
    format!("generated_focus_{}", index + 1)
}

pub(crate) fn is_position_fallback_focus_fragment(value: &str) -> bool {
    let Some(rest) = value.trim().strip_prefix("focus_") else {
        return false;
    };
    let mut parts = rest.split('_');
    let Some(row) = parts.next() else {
        return false;
    };
    let Some(column) = parts.next() else {
        return false;
    };
    parts.next().is_none()
        && !row.is_empty()
        && !column.is_empty()
        && row.chars().all(|ch| ch.is_ascii_digit())
        && column.chars().all(|ch| ch.is_ascii_digit())
}

pub(crate) fn is_position_fallback_focus_id(value: &str) -> bool {
    let parts = value.split('_').collect::<Vec<_>>();
    if parts.len() < 3 {
        return false;
    }
    let focus = parts[parts.len() - 3];
    let row = parts[parts.len() - 2];
    let column = parts[parts.len() - 1];
    focus == "focus"
        && !row.is_empty()
        && !column.is_empty()
        && row.chars().all(|ch| ch.is_ascii_digit())
        && column.chars().all(|ch| ch.is_ascii_digit())
}

pub(crate) fn english_focus_fragment(title: &str) -> Option<String> {
    let mut out = Vec::new();
    let mut rest = title.trim();
    while !rest.is_empty() {
        let mut matched = false;
        for (cn, en) in focus_phrase_dictionary() {
            if let Some(next) = rest.strip_prefix(cn) {
                push_identifier_words(&mut out, en);
                rest = next;
                matched = true;
                break;
            }
        }
        if matched {
            continue;
        }
        let mut chars = rest.chars();
        let Some(ch) = chars.next() else {
            break;
        };
        let ch_len = ch.len_utf8();
        if ch.is_ascii_alphanumeric() {
            let mut ascii = String::new();
            ascii.push(ch);
            rest = &rest[ch_len..];
            while let Some(next) = rest.chars().next() {
                if next.is_ascii_alphanumeric() {
                    ascii.push(next);
                    rest = &rest[next.len_utf8()..];
                } else {
                    break;
                }
            }
            push_identifier_words(&mut out, &ascii);
        } else if let Some(word) = focus_char_word(ch) {
            push_identifier_words(&mut out, word);
            rest = &rest[ch_len..];
        } else {
            rest = &rest[ch_len..];
        }
    }
    let joined = out.join("_");
    let sanitized = sanitize_identifier_part(&joined, "");
    (!sanitized.is_empty()).then_some(sanitized)
}

pub(crate) fn push_identifier_words(out: &mut Vec<String>, text: &str) {
    for part in text.split('_') {
        let part = sanitize_identifier_part(part, "");
        if !part.is_empty() && out.last().is_none_or(|last| last != &part) {
            out.push(part);
        }
    }
}

pub(crate) fn focus_phrase_dictionary() -> &'static [(&'static str, &'static str)] {
    &[
        ("新经济政策", "new_economic_policy"),
        ("第一个五年计划", "first_five_year_plan"),
        ("西伯利亚干线", "siberian_mainline"),
        ("远东铁路", "far_east_railway"),
        ("远东", "far_east"),
        ("铁路委员会", "railway_committee"),
        ("委员会", "committee"),
        ("重启", "reopen"),
        ("西伯利亚", "siberian"),
        ("干线", "mainline"),
        ("开放", "open"),
        ("太平洋", "pacific"),
        ("贸易", "trade"),
        ("整编", "reorganize"),
        ("护路军", "railway_guard"),
        ("工业移民", "industrial_migration"),
        ("移民计划", "migration_plan"),
        ("工业", "industry"),
        ("移民", "migration"),
        ("计划", "plan"),
        ("港口", "port"),
        ("自由区", "free_zone"),
        ("统一", "unify"),
        ("边疆", "frontier"),
        ("税制", "tax_system"),
        ("设立", "establish"),
        ("复兴", "revival"),
        ("政治", "political"),
        ("改革", "reform"),
        ("工厂", "factory"),
        ("招揽", "invite"),
        ("海外", "overseas"),
        ("资本", "capital"),
        ("东方", "eastern"),
        ("缓冲国", "buffer_state"),
        ("红色", "red"),
        ("铁路", "railway"),
        ("同盟", "alliance"),
        ("宪章", "charter"),
        ("斯大林", "stalin"),
        ("宪法", "constitution"),
        ("五年", "five_year"),
        ("快速", "rapid"),
        ("强化", "strengthen"),
        ("国家", "state"),
        ("继续", "continue"),
        ("奈普曼", "nepmen"),
        ("入党", "join_party"),
        ("发财", "prosper"),
        ("农民", "peasants"),
    ]
}

pub(crate) fn focus_char_word(ch: char) -> Option<&'static str> {
    match ch {
        '军' => Some("army"),
        '海' => Some("sea"),
        '空' => Some("air"),
        '党' => Some("party"),
        '国' => Some("country"),
        '工' => Some("industry"),
        '农' => Some("farm"),
        '资' => Some("capital"),
        '社' => Some("society"),
        '民' => Some("people"),
        '革' => Some("reform"),
        '命' => Some("revolution"),
        '改' => Some("reform"),
        '建' => Some("build"),
        '设' => Some("build"),
        _ => None,
    }
}

pub(crate) fn sanitize_identifier_part(value: &str, fallback: &str) -> String {
    let mut out = String::new();
    let mut last_us = false;
    for ch in value.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_us = false;
        } else if !out.is_empty() && !last_us {
            out.push('_');
            last_us = true;
        }
    }
    let mut out = out.trim_matches('_').to_string();
    if out.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
        out.insert_str(0, "f_");
    }
    if out.is_empty() {
        fallback.to_string()
    } else {
        out
    }
}

pub(crate) fn split_focus_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut ws = String::new();
    for ch in line.chars() {
        if ch == '\t' {
            if !cur.trim().is_empty() {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            ws.clear();
        } else if ch.is_whitespace() {
            ws.push(ch);
        } else {
            if ws.chars().count() >= 2 {
                if !cur.trim().is_empty() {
                    out.push(cur.trim().to_string());
                    cur.clear();
                }
            } else {
                cur.push_str(&ws);
            }
            ws.clear();
            cur.push(ch);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

pub(crate) fn is_mutual_token(s: &str) -> bool {
    matches!(s.trim(), "互斥" | "x" | "X")
}
