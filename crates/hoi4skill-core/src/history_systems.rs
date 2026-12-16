//! P12 country history, OOB, technology, and equipment planning gates.

use crate::*;

#[derive(Clone)]
pub struct OobStateProvinceSet {
    pub id: i64,
    pub file: String,
    pub provinces: Vec<i64>,
}

#[derive(Clone)]
pub struct OobRegimentSpec {
    pub sub_unit: String,
    pub count: i64,
}

#[derive(Clone)]
pub struct OobSourceFile {
    pub file: PathBuf,
    pub rel: String,
    pub source: String,
}

pub struct OobRelocationPlanView<'a> {
    pub ok: bool,
    pub tag: &'a str,
    pub text: &'a str,
    pub target_root: &'a Path,
    pub oob_id: &'a str,
    pub oob_source: Option<&'a OobSourceFile>,
    pub target_oob_file: &'a Path,
    pub target_state: Option<&'a OobStateProvinceSet>,
    pub source_state: Option<&'a OobStateProvinceSet>,
    pub division_name: &'a str,
    pub division_count: i64,
    pub regiments: &'a [OobRegimentSpec],
    pub blockers: &'a [String],
    pub questions: &'a [String],
}

pub struct OobApplyReport {
    pub changed_files: Vec<String>,
    pub backup_file: Option<String>,
}

pub fn oob_relocation_plan_json(view: OobRelocationPlanView<'_>) -> String {
    let source_file_abs = view
        .oob_source
        .map(|source| source.file.display().to_string());
    format!(
        "{{\n  \"schema\": {},\n  \"ok\": {},\n  \"status\": {},\n  \"tag\": {},\n  \"text\": {},\n  \"target_root\": {},\n  \"oob_id\": {},\n  \"source_file\": {},\n  \"source_file_abs\": {},\n  \"source_kind\": {},\n  \"target_file_abs\": {},\n  \"target_state_id\": {},\n  \"target_state_file\": {},\n  \"target_provinces\": {},\n  \"source_state_id\": {},\n  \"source_provinces\": {},\n  \"division_name\": {},\n  \"division_count\": {},\n  \"regiments\": {},\n  \"operations\": {},\n  \"blockers\": {},\n  \"questions\": {},\n  \"rules\": {}\n}}\n",
        json_str("hoi4skill.oob_relocation_plan.v1"),
        json_bool(view.ok),
        json_str(if view.ok { "oob_relocation_ready" } else { "blocked" }),
        json_str(view.tag),
        json_str(view.text),
        json_str(&view.target_root.display().to_string()),
        json_str(view.oob_id),
        json_optional_str(view.oob_source.map(|source| source.rel.as_str())),
        json_optional_str(source_file_abs.as_deref()),
        json_optional_str(view.oob_source.map(|source| source.source.as_str())),
        json_str(&view.target_oob_file.display().to_string()),
        json_optional_i64(view.target_state.map(|state| state.id)),
        json_optional_str(view.target_state.map(|state| state.file.as_str())),
        json_i64_array(
            &view
                .target_state
                .map(|state| state.provinces.clone())
                .unwrap_or_default()
        ),
        json_optional_i64(view.source_state.map(|state| state.id)),
        json_i64_array(
            &view
                .source_state
                .map(|state| state.provinces.clone())
                .unwrap_or_default()
        ),
        json_str(view.division_name),
        view.division_count,
        oob_regiments_json(view.regiments),
        json_array(&[
            "rewrite existing division location = <province> values to target province IDs".to_string(),
            "append or preserve a verified division_template for the requested structure".to_string(),
            "append requested division instances using the verified template and target provinces".to_string(),
        ]),
        json_array(view.blockers),
        json_array(view.questions),
        json_array(&[
            "target_provinces must come from the verified target state".to_string(),
            "source_provinces narrows replacement; if omitted, every location in the OOB file is rewritten".to_string(),
            "regiment sub-units must be indexed before division_template code can be written".to_string(),
            "apply writes only under the target mod history/units path and saves a backup for existing target files".to_string(),
        ])
    )
}

fn oob_regiments_json(regiments: &[OobRegimentSpec]) -> String {
    format!(
        "[{}]",
        regiments
            .iter()
            .map(|regiment| {
                format!(
                    "{{\"sub_unit\": {}, \"count\": {}}}",
                    json_str(&regiment.sub_unit),
                    regiment.count
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub fn infer_oob_relocation_tag(text: &str, index: &GameIndex) -> Option<String> {
    if let Some(tag) = first_tag(text) {
        return Some(tag);
    }
    let normalized_text = normalize_history_name_for_oob(text);
    let mut candidates = BTreeSet::new();
    for (name, tags) in &index.country_name_tags {
        let normalized_name = normalize_history_name_for_oob(name);
        if normalized_name.is_empty() || !normalized_text.contains(&normalized_name) {
            continue;
        }
        for tag in tags {
            candidates.insert(tag.clone());
        }
    }
    if candidates.len() == 1 {
        candidates.into_iter().next()
    } else {
        None
    }
}

pub fn resolve_oob_state_id_by_text(text: &str, index: &GameIndex) -> Option<i64> {
    if let Some(id) = first_labeled_number(text, "state") {
        return Some(id);
    }
    let normalized_text = normalize_history_name_for_oob(text);
    for (key, id) in &index.state_names {
        if normalized_text.contains(&normalize_history_name_for_oob(key)) {
            return Some(*id);
        }
        if let Some(localized) = index.localisation_entries.get(key) {
            let localized = normalize_history_name_for_oob(localized);
            if !localized.is_empty() && normalized_text.contains(&localized) {
                return Some(*id);
            }
        }
    }
    None
}

pub fn oob_state_provinces_from_roots(
    roots: &[PathBuf],
    state_id: i64,
) -> Option<OobStateProvinceSet> {
    for root in roots {
        let states = scan_history_state_styles(root).ok()?;
        if let Some(state) = states.into_iter().find(|state| state.id == Some(state_id)) {
            return Some(OobStateProvinceSet {
                id: state_id,
                file: state.file,
                provinces: state.province_sample,
            });
        }
    }
    None
}

pub fn infer_oob_division_name(text: &str) -> Option<String> {
    for (left, right) in [('“', '”'), ('"', '"'), ('「', '」'), ('《', '》')] {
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
    if text.contains("红军装甲师") {
        Some("红军装甲师".to_string())
    } else {
        infer_oob_formation_name(text)
    }
}

fn infer_oob_formation_name(text: &str) -> Option<String> {
    for raw in text.split(|ch: char| {
        ch.is_whitespace()
            || matches!(
                ch,
                '，' | ',' | '。' | ';' | '；' | ':' | '：' | '\n' | '\r' | '\t'
            )
    }) {
        let value = raw
            .trim_matches(|ch: char| {
                matches!(ch, '“' | '”' | '"' | '\'' | '《' | '》' | '「' | '」')
            })
            .trim();
        if value.is_empty()
            || !value.contains('师')
            || value.contains("个师")
            || value.contains("几个师")
            || value.contains("共")
        {
            continue;
        }
        let cleaned = value
            .trim_start_matches("创建")
            .trim_start_matches("建立")
            .trim_start_matches("新增")
            .trim_start_matches("组建")
            .trim_start_matches("部署")
            .trim();
        if cleaned.chars().count() >= 2 && cleaned.chars().count() <= 32 {
            return Some(cleaned.to_string());
        }
    }
    None
}

pub fn infer_oob_division_count(text: &str) -> Option<i64> {
    if text.contains("两个师") || text.contains("两师") || text.contains("共两个") {
        Some(2)
    } else if text.contains("一个师") || text.contains("一师") {
        Some(1)
    } else {
        first_number_before_marker(text, "个师").or_else(|| first_number_before_marker(text, "师"))
    }
}

pub fn dynamic_oob_regiment_plan(index: &GameIndex, text: &str) -> Vec<OobRegimentSpec> {
    let mut inferred = Vec::new();
    for sub_unit in &index.sub_units {
        for marker in dynamic_oob_sub_unit_markers(index, sub_unit) {
            if let Some(count) = first_number_before_marker(text, &marker) {
                push_or_add_oob_regiment(&mut inferred, sub_unit.clone(), count);
                break;
            }
        }
    }
    inferred
}

fn dynamic_oob_sub_unit_markers(index: &GameIndex, sub_unit: &str) -> Vec<String> {
    let mut markers = Vec::new();
    push_unique_oob_marker(&mut markers, sub_unit);
    push_unique_oob_marker(&mut markers, &sub_unit.replace('_', " "));
    if let Some(localized) = index.localisation_entries.get(sub_unit) {
        let clean = clean_localisation_icon_label(localized);
        push_unique_oob_marker(&mut markers, localized);
        push_unique_oob_marker(&mut markers, &clean);
    }
    markers
}

fn push_unique_oob_marker(markers: &mut Vec<String>, value: &str) {
    let value = value.trim();
    if value.chars().count() < 2 {
        return;
    }
    if !markers.iter().any(|existing| existing == value) {
        markers.push(value.to_string());
    }
}

pub fn parse_oob_regiment_arg(value: &str) -> Option<OobRegimentSpec> {
    let (sub_unit, count) = value.split_once('=')?;
    let count = count.trim().parse::<i64>().ok()?;
    Some(OobRegimentSpec {
        sub_unit: sub_unit.trim().to_string(),
        count,
    })
}

fn push_or_add_oob_regiment(regiments: &mut Vec<OobRegimentSpec>, sub_unit: String, count: i64) {
    if let Some(existing) = regiments
        .iter_mut()
        .find(|regiment| regiment.sub_unit == sub_unit)
    {
        existing.count += count;
    } else {
        regiments.push(OobRegimentSpec { sub_unit, count });
    }
}

fn first_number_before_marker(text: &str, marker: &str) -> Option<i64> {
    let lower = text.to_ascii_lowercase();
    let marker = marker.to_ascii_lowercase();
    let mut offset = 0usize;
    while let Some(relative_idx) = lower[offset..].find(&marker) {
        let idx = offset + relative_idx;
        if let Some(count) = number_at_end_before_oob_marker(&text[..idx]) {
            return Some(count);
        }
        offset = idx + marker.len();
    }
    None
}

fn number_at_end_before_oob_marker(prefix: &str) -> Option<i64> {
    let trimmed = prefix.trim_end();
    let mut start = trimmed.len();
    for (idx, ch) in trimmed.char_indices().rev() {
        if ch.is_ascii_digit() || is_simple_chinese_number_char(ch) {
            start = idx;
        } else {
            break;
        }
    }
    if start == trimmed.len() {
        return None;
    }
    if trimmed[..start].ends_with('第') {
        return None;
    }
    let value = &trimmed[start..];
    value
        .parse::<i64>()
        .ok()
        .or_else(|| parse_simple_chinese_number(value))
}

fn is_simple_chinese_number_char(ch: char) -> bool {
    matches!(
        ch,
        '零' | '一' | '二' | '两' | '三' | '四' | '五' | '六' | '七' | '八' | '九' | '十'
    )
}

fn parse_simple_chinese_number(value: &str) -> Option<i64> {
    if value == "十" {
        return Some(10);
    }
    if let Some((left, right)) = value.split_once('十') {
        let tens = if left.is_empty() {
            1
        } else {
            chinese_digit(left.chars().next()?)?
        };
        let ones = if right.is_empty() {
            0
        } else {
            chinese_digit(right.chars().next()?)?
        };
        return Some(tens * 10 + ones);
    }
    if value.chars().count() == 1 {
        return chinese_digit(value.chars().next()?);
    }
    None
}

fn chinese_digit(ch: char) -> Option<i64> {
    match ch {
        '零' => Some(0),
        '一' => Some(1),
        '二' | '两' => Some(2),
        '三' => Some(3),
        '四' => Some(4),
        '五' => Some(5),
        '六' => Some(6),
        '七' => Some(7),
        '八' => Some(8),
        '九' => Some(9),
        _ => None,
    }
}

pub fn find_oob_source_file(
    roots: &[PathBuf],
    oob_id: &str,
) -> Result<Option<OobSourceFile>, String> {
    let expected = format!("{oob_id}.txt");
    for (idx, root) in roots.iter().enumerate() {
        for file in txt_files(root, "history/units")? {
            if file
                .file_name()
                .and_then(OsStr::to_str)
                .is_some_and(|name| name.eq_ignore_ascii_case(&expected))
            {
                return Ok(Some(OobSourceFile {
                    rel: rel_slash(root, &file),
                    file,
                    source: if idx == 0 {
                        "target_mod".to_string()
                    } else {
                        "dependency_or_game".to_string()
                    },
                }));
            }
        }
    }
    Ok(None)
}

pub fn apply_oob_relocation_file(
    source_file: &Path,
    target_file: &Path,
    target_root: &Path,
    target_provinces: &[i64],
    source_provinces: &[i64],
    division_name: &str,
    division_count: i64,
    regiments: &[OobRegimentSpec],
) -> Result<OobApplyReport, String> {
    let original = read_utf8_lossy(source_file)?;
    let mut rewritten = rewrite_oob_locations(&original, target_provinces, source_provinces)
        .ok_or_else(|| {
            "OOB file contains no location assignments eligible for rewrite".to_string()
        })?;
    if !oob_contains_division_template(&rewritten, division_name) {
        rewritten.push('\n');
        rewritten.push_str(&render_oob_division_template(division_name, regiments));
    }
    rewritten.push('\n');
    rewritten.push_str(&render_oob_divisions(
        division_name,
        division_count,
        target_provinces,
    ));
    if let Some(parent) = target_file.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
    }
    let mut backup_file = None;
    if target_file.exists() {
        let backup = target_root
            .join(".hoi4skill")
            .join("oob_relocation_backup")
            .join(
                target_file
                    .file_name()
                    .and_then(OsStr::to_str)
                    .unwrap_or("oob_backup.txt"),
            );
        if let Some(parent) = backup.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        fs::copy(target_file, &backup)
            .map_err(|e| format!("backup {}: {e}", target_file.display()))?;
        backup_file = Some(backup.display().to_string());
    }
    fs::write(target_file, rewritten)
        .map_err(|e| format!("write {}: {e}", target_file.display()))?;
    Ok(OobApplyReport {
        changed_files: vec![target_file.display().to_string()],
        backup_file,
    })
}

fn rewrite_oob_locations(
    text: &str,
    target_provinces: &[i64],
    source_provinces: &[i64],
) -> Option<String> {
    if target_provinces.is_empty() {
        return None;
    }
    let mut changed = false;
    let mut target_idx = 0usize;
    let mut out = String::new();
    for line in text.lines() {
        if let Some((prefix, old, suffix)) = split_location_assignment(line) {
            if source_provinces.is_empty() || source_provinces.contains(&old) {
                let new_location = target_provinces[target_idx % target_provinces.len()];
                target_idx += 1;
                out.push_str(prefix);
                out.push_str(&new_location.to_string());
                out.push_str(suffix);
                out.push('\n');
                changed = true;
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    changed.then_some(out)
}

fn split_location_assignment(line: &str) -> Option<(&str, i64, &str)> {
    let idx = line.find("location")?;
    let after_key = &line[idx + "location".len()..];
    let eq_rel = after_key.find('=')?;
    let value_start = idx + "location".len() + eq_rel + 1;
    let rest = &line[value_start..];
    let leading = rest.len() - rest.trim_start().len();
    let digits_start = value_start + leading;
    let digits = line[digits_start..]
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect::<String>();
    if digits.is_empty() {
        return None;
    }
    let digits_end = digits_start + digits.len();
    let value = digits.parse::<i64>().ok()?;
    Some((&line[..digits_start], value, &line[digits_end..]))
}

fn oob_contains_division_template(text: &str, division_name: &str) -> bool {
    text.contains(&format!("name = \"{division_name}\""))
        || text.contains(&format!("division_template = \"{division_name}\""))
}

fn render_oob_division_template(division_name: &str, regiments: &[OobRegimentSpec]) -> String {
    let mut out = String::new();
    out.push_str("division_template = {\n");
    out.push_str(&format!("\tname = \"{division_name}\"\n"));
    out.push_str("\tregiments = {\n");
    let mut slot = 0i64;
    for regiment in regiments {
        for _ in 0..regiment.count {
            let x = slot % 5;
            let y = slot / 5;
            out.push_str(&format!(
                "\t\t{} = {{ x = {} y = {} }}\n",
                regiment.sub_unit, x, y
            ));
            slot += 1;
        }
    }
    out.push_str("\t}\n");
    out.push_str("}\n");
    out
}

fn render_oob_divisions(
    division_name: &str,
    division_count: i64,
    target_provinces: &[i64],
) -> String {
    let mut out = String::new();
    for idx in 0..division_count {
        let province = target_provinces[idx as usize % target_provinces.len()];
        out.push_str("division = {\n");
        out.push_str(&format!("\tname = \"{} {}\"\n", division_name, idx + 1));
        out.push_str(&format!("\tlocation = {province}\n"));
        out.push_str(&format!("\tdivision_template = \"{division_name}\"\n"));
        out.push_str("}\n");
    }
    out
}

pub fn oob_json_i64_field(text: &str, key: &str) -> Option<i64> {
    let pattern = format!("\"{key}\":");
    let idx = text.find(&pattern)?;
    let rest = text[idx + pattern.len()..].trim_start();
    let mut value = String::new();
    for ch in rest.chars() {
        if ch.is_ascii_digit() || (value.is_empty() && ch == '-') {
            value.push(ch);
        } else if !value.is_empty() {
            break;
        } else {
            return None;
        }
    }
    value.parse::<i64>().ok()
}

pub fn oob_json_i64_array_field(text: &str, key: &str) -> Vec<i64> {
    let pattern = format!("\"{key}\":");
    let Some(idx) = text.find(&pattern) else {
        return Vec::new();
    };
    let rest = &text[idx + pattern.len()..];
    let Some(start) = rest.find('[') else {
        return Vec::new();
    };
    let Some(end) = rest[start + 1..].find(']') else {
        return Vec::new();
    };
    rest[start + 1..start + 1 + end]
        .split(',')
        .filter_map(|value| value.trim().parse::<i64>().ok())
        .collect()
}

pub fn oob_regiments_from_plan_json(plan: &str) -> Vec<OobRegimentSpec> {
    let Some(start) = plan.find("\"regiments\"") else {
        return Vec::new();
    };
    let Some(end) = plan[start..].find("\"operations\"").map(|idx| start + idx) else {
        return Vec::new();
    };
    let slice = &plan[start..end];
    let sub_units = json_string_array_like_values(slice, "sub_unit");
    let counts = oob_json_i64_values(slice, "count");
    sub_units
        .into_iter()
        .zip(counts)
        .map(|(sub_unit, count)| OobRegimentSpec { sub_unit, count })
        .collect()
}

fn json_string_array_like_values(text: &str, key: &str) -> Vec<String> {
    let mut out = Vec::new();
    let pattern = format!("\"{key}\":");
    let mut offset = 0usize;
    while let Some(idx) = text[offset..].find(&pattern) {
        let start = offset + idx + pattern.len();
        if let Some((value, consumed)) = parse_oob_json_string_after_colon(&text[start..]) {
            out.push(value);
            offset = start + consumed;
            continue;
        }
        offset = start;
    }
    out
}

fn parse_oob_json_string_after_colon(text: &str) -> Option<(String, usize)> {
    let text = text.trim_start();
    if !text.starts_with('"') {
        return None;
    }
    let mut escaped = false;
    let mut out = String::new();
    for (idx, ch) in text[1..].char_indices() {
        if escaped {
            out.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some((out, idx + 2));
        } else {
            out.push(ch);
        }
    }
    None
}

fn oob_json_i64_values(text: &str, key: &str) -> Vec<i64> {
    let mut out = Vec::new();
    let pattern = format!("\"{key}\":");
    let mut offset = 0usize;
    while let Some(idx) = text[offset..].find(&pattern) {
        let start = offset + idx + pattern.len();
        let rest = text[start..].trim_start();
        let digits = rest
            .chars()
            .take_while(|ch| ch.is_ascii_digit() || *ch == '-')
            .collect::<String>();
        if let Ok(value) = digits.parse::<i64>() {
            out.push(value);
        }
        offset = start + 1;
    }
    out
}

fn normalize_history_name_for_oob(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || ('\u{4e00}'..='\u{9fff}').contains(ch))
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn validate_country_tag(index: &GameIndex, tag: &str, blockers: &mut Vec<String>) {
    if !index.country_tags.contains(tag) {
        blockers.push(format!("country tag `{tag}` is not indexed"));
    }
}

pub fn tech_equipment_operations(technologies: &[String], equipment: &[String]) -> Vec<String> {
    let mut operations = Vec::new();
    for tech in technologies {
        operations.push(format!("set_technology = {{ {tech} = 1 }}"));
    }
    for item in equipment {
        operations.push(format!(
            "add_equipment_to_stockpile = {{ type = {item} amount = <user_value> }}"
        ));
    }
    operations
}

pub fn history_country_operations(
    capital: i64,
    ruling_party: Option<&str>,
    oob: Option<&str>,
) -> Vec<String> {
    let mut operations = vec![format!("capital = {capital}")];
    if let Some(party) = ruling_party {
        operations.push(format!("set_politics.ruling_party = {party}"));
    }
    if let Some(oob) = oob {
        operations.push(format!("load_oob = \"{oob}\""));
    }
    operations
}
