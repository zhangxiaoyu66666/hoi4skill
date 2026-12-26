use crate::*;

#[derive(Clone)]
pub struct CountryGuess {
    pub tag: String,
    pub name: String,
    pub source: String,
}

#[derive(Clone)]
pub struct CountryTagResolution {
    pub tag: String,
    pub name: String,
    pub source: String,
    pub exists_in_index: Option<bool>,
    pub new_tag_authorized: bool,
    pub decision: &'static str,
}

pub fn resolve_country_tag(
    request: &str,
    explicit_tag: Option<&str>,
    inferred: Option<CountryGuess>,
    game_index: Option<&GameIndex>,
    allow_new_tag: bool,
) -> EngineResult<CountryTagResolution> {
    let explicit_tag = explicit_tag
        .map(|tag| sanitize_identifier_part(tag, "TAG").to_ascii_uppercase())
        .filter(|tag| tag != "TAG");
    let new_tag_authorized = request_explicitly_creates_country_tag(request) && allow_new_tag;

    if let (Some(explicit), Some(guess)) = (explicit_tag.as_ref(), inferred.as_ref()) {
        if explicit != &guess.tag && !new_tag_authorized {
            return Err(EngineError::Analysis(format!(
                "country TAG conflict: request resolves to existing {} ({}) from {}, but --tag {} was supplied. Reuse {}. A prefix, faction, committee, government, or revolutionary organisation name is not authorization to create a country TAG",
                guess.tag, guess.name, guess.source, explicit, guess.tag
            )));
        }
    }

    let (tag, name, source) = if new_tag_authorized {
        let tag = explicit_tag.ok_or_else(|| {
            "--allow-new-tag requires an explicit --tag and a literal request to create a new country/TAG"
                .to_string()
        })?;
        let name = inferred
            .as_ref()
            .map(|guess| guess.name.clone())
            .unwrap_or_else(|| tag.clone());
        (
            tag,
            name,
            "explicit user request plus --allow-new-tag".to_string(),
        )
    } else if let Some(guess) = inferred {
        (guess.tag, guess.name, guess.source)
    } else if let Some(tag) = explicit_tag {
        (tag.clone(), tag, "explicit --tag".to_string())
    } else {
        return Err(
            EngineError::Analysis("country TAG is unknown. Build/read the local game or mod knowledge base and resolve an existing TAG; do not invent one from the mod name or prefix"
                .to_string()),
        );
    };

    let exists_in_index = game_index.map(|index| index.country_tags.contains(&tag));
    if exists_in_index.is_none() && source == "explicit --tag" && !new_tag_authorized {
        return Err(EngineError::Analysis(format!(
            "country TAG {tag} was supplied without local game/dependency/source-mod evidence. Run resolve-country-tag with --game-root first; a bare --tag is not proof that the country exists"
        )));
    }
    if exists_in_index == Some(false) && !new_tag_authorized {
        return Err(EngineError::Analysis(format!(
            "country TAG {tag} is not present in the indexed game/dependency knowledge base. Creating common/country_tags, common/countries, or history/countries is forbidden unless the user literally requests a new country/TAG and --allow-new-tag is supplied"
        )));
    }

    Ok(CountryTagResolution {
        tag,
        name,
        source,
        exists_in_index,
        new_tag_authorized,
        decision: if new_tag_authorized {
            "create_new_tag"
        } else {
            "reuse_existing_tag"
        },
    })
}

pub fn country_tag_resolution_json(request: &str, resolution: &CountryTagResolution) -> String {
    let indexed = resolution.exists_in_index.map(json_bool).unwrap_or("null");
    format!(
        "{{\n  \"request\": {},\n  \"resolved_tag\": {},\n  \"country_name\": {},\n  \"source\": {},\n  \"exists_in_index\": {},\n  \"new_tag_authorized\": {},\n  \"decision\": {},\n  \"forbidden_files_when_reusing\": [\"common/country_tags/*\", \"common/countries/*\", \"history/countries/*\"]\n}}\n",
        json_str(request),
        json_str(&resolution.tag),
        json_str(&resolution.name),
        json_str(&resolution.source),
        indexed,
        json_bool(resolution.new_tag_authorized),
        json_str(resolution.decision),
    )
}

pub fn synthesize_one_sentence_workflow(text: &str, tag: &str, prefix: &str) -> String {
    if has_workflow_card_header(text) || !extract_focus_layout_text(text).trim().is_empty() {
        return text.to_string();
    }
    let title = infer_one_sentence_title(text);
    let effects = infer_one_sentence_effects(text);
    let lower = text.to_ascii_lowercase();
    let long_term_effect = one_sentence_requires_idea(text, &effects);
    let idea_title = infer_one_sentence_idea_title(text, &title);
    let wants_decision = text.contains("决议");
    let wants_idea = text.contains("民族精神")
        || lower.contains("buff")
        || lower.contains("debuff")
        || long_term_effect;
    let wants_event = text.contains("事件") || text.contains("新闻");
    let wants_event_chain = wants_event && one_sentence_wants_event_chain(text);
    let wants_technology = text.contains("科技") || text.contains("技术");
    let wants_gui = lower.contains("gui")
        || text.contains("界面")
        || text.contains("面板")
        || text.contains("按钮");
    let wants_focus = text.contains("国策")
        || (!wants_decision && !wants_idea && !wants_event && !wants_technology && !wants_gui);

    let mut out = String::new();
    if wants_focus {
        out.push_str("国策树：\n");
        if wants_default_focus_tree_template(text) {
            out.push_str(&default_focus_tree_template(&title));
        } else {
            out.push_str(&title);
            out.push('\n');
        }
        if !effects.trim().is_empty() {
            if long_term_effect {
                out.push_str(&format!("# completion_reward: 添加民族精神 {idea_title}\n"));
            } else {
                out.push_str(&format!("# completion_reward: {effects}\n"));
            }
        }
        out.push('\n');
    }
    if wants_decision
        || (!wants_focus && !wants_idea && !wants_event && !wants_technology && !wants_gui)
    {
        out.push_str(&format!(
            "决议：{}\n目标：{}\n分类：国家事务\n花费：50政治点\n效果：{}\n描述：{}\n\n",
            title,
            tag,
            effects,
            one_sentence_description(text)
        ));
    }
    if wants_idea {
        let removal = if long_term_effect
            && contains_any(text, &["临时", "暂时", "持续到", "结束", "移除"])
        {
            "需要在结束国策/事件/决议中移除"
        } else {
            "不可手动移除"
        };
        out.push_str(&format!(
            "民族精神：{}\n目标：{}\n效果：{}\n移除：{}\n描述：{}\n\n",
            idea_title,
            tag,
            effects,
            removal,
            one_sentence_description(text)
        ));
    }
    if wants_technology {
        out.push_str(&format!(
            "独有科技：{}\n目标：{}\n分类：special_forces\n效果：{}\n描述：{}\n\n",
            title,
            tag,
            effects,
            one_sentence_description(text)
        ));
    }
    if wants_gui {
        out.push_str(&format!(
            "特殊GUI：{}\n目标：{}\n用途：{}\n描述：{}\n\n",
            title,
            tag,
            one_sentence_description(text),
            one_sentence_description(text)
        ));
    }
    if wants_event {
        let event_type = if text.contains("新闻") {
            "新闻事件"
        } else {
            "国家事件"
        };
        let event_title = infer_one_sentence_event_title(text, &title);
        if wants_event_chain {
            let final_effect = if effects.trim().is_empty() {
                "增加政治权力25".to_string()
            } else {
                effects.clone()
            };
            let chain_key_base = sanitize_identifier_part(prefix, "event_chain");
            let opening_key = format!("{chain_key_base}_opening");
            let reaction_key = format!("{chain_key_base}_reaction");
            let resolution_key = format!("{chain_key_base}_resolution");
            out.push_str(&format!(
                "事件：{event_title}：序幕\n事件键：{opening_key}\n类型：{event_type}\n目标：{tag}\n命名空间：{prefix}\n标题：{event_title}：序幕\n描述：{}\n选项A：继续观察\n后续事件A：{reaction_key}\n延迟A：3\n\n",
                one_sentence_description(text)
            ));
            out.push_str(&format!(
                "事件：{event_title}：各方反应\n事件键：{reaction_key}\n类型：{event_type}\n目标：{tag}\n命名空间：{prefix}\n标题：{event_title}：各方反应\n描述：围绕“{}”的消息扩散后，各派力量开始重新估量局势。\n选项A：推动进程\n后续事件A：{resolution_key}\n延迟A：7\n\n",
                one_sentence_description(text)
            ));
            out.push_str(&format!(
                "事件：{event_title}：最终定局\n事件键：{resolution_key}\n类型：{event_type}\n目标：{tag}\n命名空间：{prefix}\n标题：{event_title}：最终定局\n描述：事态进入收束阶段，国家机器开始把临时应对转化为新的政治现实。\n选项A：确认结果\n效果A：{final_effect}\n\n"
            ));
        } else {
            out.push_str(&format!(
                "事件：{}\n类型：{}\n目标：{}\n命名空间：{}\n标题：{}\n描述：{}\n选项A：继续\n效果A：{}\n\n",
                event_title,
                event_type,
                tag,
                prefix,
                event_title,
                one_sentence_description(text),
                effects
            ));
        }
    }
    out
}

pub fn one_sentence_wants_event_chain(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    contains_any(
        text,
        &[
            "事件链",
            "连续事件",
            "连锁事件",
            "系列事件",
            "多段事件",
            "多事件",
            "一串事件",
            "后续事件",
            "链式事件",
            "三段事件",
        ],
    ) || lower.contains("event chain")
        || lower.contains("chain of events")
}

pub fn wants_default_focus_tree_template(text: &str) -> bool {
    contains_any(
        text,
        &[
            "国策树",
            "一套国策",
            "一条国策",
            "一条路线",
            "路线国策",
            "多个国策",
            "系列国策",
            "完整国策",
        ],
    )
}

pub fn default_focus_tree_template(title: &str) -> String {
    let title = title.trim();
    let opening = if title.is_empty() {
        "确立路线"
    } else {
        title
    };
    format!(
        "{opening} | opening_focus\n整顿行政机关 | reorganize_administration    扩大工业基础 | expand_industry    稳定社会秩序 | stabilize_society\n第一阶段成果 | first_phase_result\n深化制度建设 | deepen_institutions    强化动员体系 | strengthen_mobilisation    巩固地方执行 | consolidate_local_execution\n完成路线收束 | complete_route\n"
    )
}

#[derive(Clone)]
pub struct CountryTagRecord {
    pub tag_file: PathBuf,
    pub country_path: String,
}

pub struct CountryVerification {
    pub tag_file: PathBuf,
    pub country_file: PathBuf,
}

#[derive(Clone)]
pub struct CountryLocCandidate {
    pub tag: String,
    pub name: String,
    pub key: String,
    pub file: PathBuf,
    pub rank: u8,
}

pub fn infer_country_from_sources(
    text: &str,
    roots: &[PathBuf],
) -> EngineResult<Option<CountryGuess>> {
    for root in roots {
        let tag_records = collect_country_tag_records(root)?;
        if tag_records.is_empty() {
            continue;
        }

        if let Some(alias_guess) = infer_country_alias_from_text(text, root, &tag_records) {
            return Ok(Some(alias_guess));
        }

        let loc_candidates = collect_country_localisation_candidates(root)?;
        let mut best_match: Option<(i64, CountryLocCandidate, CountryVerification)> = None;
        for candidate in &loc_candidates {
            let Some(score) = country_target_match_score(text, &candidate.name, candidate.rank)
            else {
                continue;
            };
            let Some(record) = tag_records.get(&candidate.tag) else {
                continue;
            };
            let Some(verification) = verify_country_record(root, record) else {
                continue;
            };
            let replace = best_match.as_ref().is_none_or(|(old_score, old, _)| {
                score > *old_score
                    || (score == *old_score
                        && candidate.name.chars().count() > old.name.chars().count())
            });
            if replace {
                best_match = Some((score, candidate.clone(), verification));
            }
        }

        if let Some((_, candidate, verification)) = best_match {
            return Ok(Some(CountryGuess {
                tag: candidate.tag.clone(),
                name: candidate.name.clone(),
                source: format_country_localisation_source(root, &candidate, &verification),
            }));
        }

        let preferred_names = preferred_country_names(&loc_candidates);
        for (tag, record) in &tag_records {
            if !contains_ascii_token(text, tag) {
                continue;
            }
            let Some(verification) = verify_country_record(root, record) else {
                continue;
            };
            let name = preferred_names
                .get(tag)
                .cloned()
                .unwrap_or_else(|| tag.clone());
            return Ok(Some(CountryGuess {
                tag: tag.clone(),
                name: name.clone(),
                source: format_country_tag_source(root, tag, &name, &verification),
            }));
        }
    }
    Ok(None)
}

pub fn infer_country_alias_from_text(
    text: &str,
    root: &Path,
    tag_records: &BTreeMap<String, CountryTagRecord>,
) -> Option<CountryGuess> {
    for (tag, name, aliases) in [(
        "PRC",
        "中国共产党",
        &[
            "中国共产党",
            "中共",
            "共产党中国",
            "Chinese Communist Party",
            "CCP",
        ][..],
    )] {
        let matched = aliases.iter().any(|alias| {
            if alias.is_ascii() {
                contains_ascii_token(text, alias)
            } else {
                text.contains(alias)
            }
        });
        if !matched {
            continue;
        }
        let record = tag_records.get(tag)?;
        let verification = verify_country_record(root, record)?;
        return Some(CountryGuess {
            tag: tag.to_string(),
            name: name.to_string(),
            source: format_country_tag_source(root, tag, name, &verification),
        });
    }
    None
}

pub fn collect_country_tag_records(
    root: &Path,
) -> EngineResult<BTreeMap<String, CountryTagRecord>> {
    let mut records = BTreeMap::new();
    let tag_root = root.join("common").join("country_tags");
    if !tag_root.exists() {
        return Ok(records);
    }
    for file in collect_files(&tag_root)? {
        if file.extension().and_then(OsStr::to_str).unwrap_or("") != "txt" {
            continue;
        }
        let text = try_read_utf8_lossy(&file)?;
        for line in strip_comments(&text).lines() {
            let trimmed = line.trim();
            let Some(tag) = assignment_key(trimmed) else {
                continue;
            };
            if !looks_like_tag(tag) {
                continue;
            }
            let Some(country_path) = assignment_value(trimmed, tag) else {
                continue;
            };
            records.entry(tag.to_string()).or_insert(CountryTagRecord {
                tag_file: file.clone(),
                country_path: country_path.to_string(),
            });
        }
    }
    Ok(records)
}

pub fn collect_country_localisation_candidates(
    root: &Path,
) -> EngineResult<Vec<CountryLocCandidate>> {
    let mut candidates = Vec::new();
    let loc_root = root.join("localisation");
    if !loc_root.exists() {
        return Ok(candidates);
    }
    for file in collect_files(&loc_root)? {
        let ext = file
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        if !matches!(ext.as_str(), "yml" | "yaml") {
            continue;
        }
        if root.join("hoi4.exe").is_file() && !is_game_country_localisation_file(&file) {
            continue;
        }
        let text = try_read_utf8_lossy(&file)?;
        for line in text.lines() {
            let Some((key, value)) = parse_localisation_line(line) else {
                continue;
            };
            let Some((tag, rank)) = country_localisation_key_tag(&key) else {
                continue;
            };
            if !is_meaningful_country_name(&value) {
                continue;
            }
            candidates.push(CountryLocCandidate {
                tag,
                name: value,
                key,
                file: file.clone(),
                rank,
            });
        }
    }
    Ok(candidates)
}

pub fn is_game_country_localisation_file(file: &Path) -> bool {
    let name = file
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    name.contains("countries") || name.contains("country")
}

pub fn country_localisation_key_tag(key: &str) -> Option<(String, u8)> {
    if looks_like_tag(key) {
        return Some((key.to_string(), 0));
    }
    for (suffix, rank) in [("_DEF", 1), ("_ADJ", 2)] {
        if let Some(tag) = key.strip_suffix(suffix) {
            if looks_like_tag(tag) {
                return Some((tag.to_string(), rank));
            }
        }
    }
    let tag = key.split('_').next()?;
    if !looks_like_tag(tag) {
        return None;
    }
    let rank = if key.ends_with("_DEF") {
        4
    } else if key.ends_with("_ADJ") {
        5
    } else {
        3
    };
    Some((tag.to_string(), rank))
}

pub fn verify_country_record(
    root: &Path,
    record: &CountryTagRecord,
) -> Option<CountryVerification> {
    resolve_country_file(root, &record.country_path).map(|country_file| CountryVerification {
        tag_file: record.tag_file.clone(),
        country_file,
    })
}

pub fn resolve_country_file(root: &Path, country_path: &str) -> Option<PathBuf> {
    let cleaned = country_path.trim().replace('/', "\\");
    let rel_text = cleaned.trim_start_matches(['\\', '/']);
    if rel_text.is_empty() {
        return None;
    }
    let rel = PathBuf::from(rel_text);
    let mut candidates = Vec::new();
    if rel.is_absolute() {
        candidates.push(rel.clone());
    } else {
        candidates.push(root.join(&rel));
        candidates.push(root.join("common").join(&rel));
        if let Some(file_name) = rel.file_name() {
            candidates.push(root.join("common").join("countries").join(file_name));
        }
    }
    candidates.into_iter().find(|path| path.is_file())
}

pub fn preferred_country_names(candidates: &[CountryLocCandidate]) -> BTreeMap<String, String> {
    let mut names: BTreeMap<String, (u8, String)> = BTreeMap::new();
    for candidate in candidates {
        names
            .entry(candidate.tag.clone())
            .and_modify(|(rank, name)| {
                if candidate.rank < *rank
                    || (candidate.rank == *rank
                        && candidate.name.chars().count() > name.chars().count())
                {
                    *rank = candidate.rank;
                    *name = candidate.name.clone();
                }
            })
            .or_insert((candidate.rank, candidate.name.clone()));
    }
    names
        .into_iter()
        .map(|(tag, (_, name))| (tag, name))
        .collect()
}

pub fn country_target_match_score(text: &str, name: &str, rank: u8) -> Option<i64> {
    let text = searchable_country_text(text);
    let name = searchable_country_text(name);
    if !is_meaningful_country_name_norm(&name) {
        return None;
    }
    let mut best = None;
    for (position, _) in text.match_indices(&name) {
        let before_tail = char_tail(&text[..position], 12);
        let after_head = char_head(&text[position + name.len()..], 12);
        let mut score = 1_000i64 - position.min(800) as i64;
        score += (name.chars().count().min(20) * 8) as i64;
        score -= i64::from(rank) * 20;
        if ends_with_any(
            &before_tail,
            &["给", "为", "替", "让", "依据", "按照", "面向", "针对"],
        ) {
            score += 900;
        }
        if starts_with_any(
            &after_head,
            &[
                "制作",
                "生成",
                "创建",
                "建立",
                "添加",
                "设计",
                "写",
                "的mod",
                "mod",
                "国策",
                "事件",
                "民族精神",
            ],
        ) {
            score += 450;
        }
        if ends_with_any(
            &before_tail,
            &[
                "反抗", "抵抗", "对抗", "抗击", "击败", "进攻", "攻击", "入侵", "摆脱", "防御",
                "防范", "反对", "驱逐",
            ],
        ) {
            score -= 1_500;
        }
        best = Some(best.map_or(score, |old: i64| old.max(score)));
    }
    best
}

pub fn char_tail(value: &str, count: usize) -> String {
    value
        .chars()
        .rev()
        .take(count)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

pub fn char_head(value: &str, count: usize) -> String {
    value.chars().take(count).collect()
}

pub fn ends_with_any(value: &str, suffixes: &[&str]) -> bool {
    suffixes.iter().any(|suffix| value.ends_with(suffix))
}

pub fn starts_with_any(value: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|prefix| value.starts_with(prefix))
}

pub fn is_meaningful_country_name(value: &str) -> bool {
    is_meaningful_country_name_norm(&searchable_country_text(value))
}

pub fn is_meaningful_country_name_norm(value: &str) -> bool {
    let count = value.chars().count();
    if value.is_ascii() {
        count >= 3
    } else {
        count >= 2
    }
}

pub fn searchable_country_text(value: &str) -> String {
    let mut out = String::new();
    let mut skip_section_code = false;
    let mut in_variable = false;
    for ch in value.chars() {
        if skip_section_code {
            skip_section_code = false;
            continue;
        }
        if ch == '§' {
            skip_section_code = true;
            continue;
        }
        if ch == '$' {
            in_variable = !in_variable;
            continue;
        }
        if in_variable {
            continue;
        }
        if ch.is_whitespace()
            || matches!(
                ch,
                '，' | '。'
                    | '、'
                    | '：'
                    | ':'
                    | ';'
                    | '；'
                    | ','
                    | '.'
                    | '!'
                    | '！'
                    | '?'
                    | '？'
                    | '"'
                    | '\''
                    | '“'
                    | '”'
                    | '‘'
                    | '’'
                    | '「'
                    | '」'
                    | '『'
                    | '』'
                    | '('
                    | ')'
                    | '（'
                    | '）'
                    | '['
                    | ']'
                    | '【'
                    | '】'
            )
        {
            continue;
        }
        for lower in ch.to_lowercase() {
            out.push(lower);
        }
    }
    out
}

pub fn contains_ascii_token(text: &str, token: &str) -> bool {
    let mut rest = text;
    while let Some(idx) = rest.find(token) {
        let before_ok = idx == 0
            || rest[..idx]
                .chars()
                .last()
                .is_none_or(|ch| !(ch.is_ascii_alphanumeric() || ch == '_'));
        let after = &rest[idx + token.len()..];
        let after_ok = after
            .chars()
            .next()
            .is_none_or(|ch| !(ch.is_ascii_alphanumeric() || ch == '_'));
        if before_ok && after_ok {
            return true;
        }
        rest = after;
    }
    false
}

pub fn format_country_localisation_source(
    root: &Path,
    candidate: &CountryLocCandidate,
    verification: &CountryVerification,
) -> String {
    format!(
        "{}:{} '{}' -> {} via {} -> {}",
        relative_slash_path(root, &candidate.file),
        candidate.key,
        candidate.name,
        candidate.tag,
        relative_slash_path(root, &verification.tag_file),
        relative_slash_path(root, &verification.country_file)
    )
}

pub fn format_country_tag_source(
    root: &Path,
    tag: &str,
    name: &str,
    verification: &CountryVerification,
) -> String {
    format!(
        "text tag {} '{}' verified by {} -> {}",
        tag,
        name,
        relative_slash_path(root, &verification.tag_file),
        relative_slash_path(root, &verification.country_file)
    )
}

pub fn infer_country_from_text(text: &str) -> Option<CountryGuess> {
    text.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
        .find(|token| looks_like_tag(token))
        .map(|tag| CountryGuess {
            tag: tag.to_string(),
            name: tag.to_string(),
            source: "literal country TAG in request".to_string(),
        })
}

pub fn one_sentence_requires_idea(text: &str, effects: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let combined = format!("{text} {effects}");
    lower.contains("buff")
        || lower.contains("debuff")
        || contains_any(
            &combined,
            &[
                "长期",
                "长期有效",
                "持续",
                "永久",
                "常驻",
                "修正",
                "消费品",
                "建造速度",
                "建设速度",
                "工厂产出",
                "生产效率",
                "生产速度",
                "征兵人口",
                "适役人口",
                "科研速度",
                "研究速度",
                "每日",
                "每周",
            ],
        )
}

pub fn infer_one_sentence_idea_title(text: &str, focus_title: &str) -> String {
    if text.contains("工业")
        || text.contains("建造速度")
        || text.contains("建设速度")
        || text.contains("工厂")
    {
        "工业动员体系".to_string()
    } else if text.contains("消费品") || text.contains("市场") || text.contains("经济") {
        "经济管制调整".to_string()
    } else if text.contains("军") || text.contains("动员") || text.contains("战争") {
        "国家动员体制".to_string()
    } else {
        format!("{focus_title}的长期影响")
    }
}

pub fn infer_one_sentence_title(text: &str) -> String {
    if let Some(quoted) = first_quoted_phrase(text) {
        return quoted;
    }
    if text.contains("海军") || text.contains("舰队") {
        "整训舰队".to_string()
    } else if text.contains("军工") || text.contains("军用工厂") {
        "扩建军工体系".to_string()
    } else if text.contains("民用工厂") || text.contains("工业") || text.contains("工厂") {
        "推动工业建设".to_string()
    } else if text.contains("铁路") {
        "重整铁路网络".to_string()
    } else if text.contains("新经济政策") || text.contains("奈普") {
        "延续新经济政策".to_string()
    } else if text.contains("改革") {
        "推进国家改革".to_string()
    } else if text.contains("战争") || text.contains("动员") {
        "动员国家力量".to_string()
    } else {
        "新的国家方针".to_string()
    }
}

pub fn first_quoted_phrase(text: &str) -> Option<String> {
    for (left, right) in [('“', '”'), ('「', '」'), ('『', '』'), ('"', '"')] {
        let Some(start) = text.find(left) else {
            continue;
        };
        let rest = &text[start + left.len_utf8()..];
        let Some(end) = rest.find(right) else {
            continue;
        };
        let value = rest[..end].trim();
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}

pub fn infer_one_sentence_effects(text: &str) -> String {
    let mut effects = split_cn_list(text)
        .into_iter()
        .filter(|part| {
            part.contains("政治点")
                || part.contains("政治力量")
                || part.contains("稳定")
                || part.contains("战争支持")
                || part.contains("战争支援")
                || part.contains("海军经验")
                || part.contains("陆军经验")
                || part.contains("空军经验")
                || part.contains("军工")
                || part.contains("军用工厂")
                || part.contains("民工")
                || part.contains("民用工厂")
                || part.contains("消费品")
                || part.contains("建造速度")
                || part.contains("建设速度")
                || part.contains("设置旗标")
        })
        .map(clean_one_sentence_effect)
        .filter(|part| !part.trim().is_empty())
        .collect::<Vec<_>>();
    if effects.is_empty() {
        effects.push("政治点+50".to_string());
    }
    effects.join("，")
}

pub fn clean_one_sentence_effect(text: &str) -> String {
    let mut out = flatten_ws(text);
    for prefix in [
        "完成后",
        "并",
        "同时",
        "效果是",
        "效果为",
        "获得",
        "得到",
        "增加",
    ] {
        out = out.trim_start_matches(prefix).trim().to_string();
    }
    out
}

pub fn one_sentence_description(text: &str) -> String {
    let text = text.trim().trim_end_matches(['。', '.', '！', '!']);
    if text.is_empty() {
        "这项措施将为国家开辟新的政治方向。".to_string()
    } else {
        format!("{text}。")
    }
}

pub fn infer_one_sentence_event_title(text: &str, fallback: &str) -> String {
    if text.contains("新闻") {
        format!("{fallback}的消息")
    } else {
        fallback.to_string()
    }
}

pub fn infer_one_sentence_prefix(tag: &str, title: &str) -> String {
    let fragment = english_focus_fragment(title).unwrap_or_else(|| "feature".to_string());
    format!("{}_{}", tag.to_ascii_lowercase(), fragment)
}

pub fn infer_one_sentence_mod_name(country: Option<&CountryGuess>, title: &str) -> String {
    if let Some(country) = country {
        format!("{}：{}", country.name, title)
    } else {
        format!("HOI4 一句话 MOD：{title}")
    }
}
