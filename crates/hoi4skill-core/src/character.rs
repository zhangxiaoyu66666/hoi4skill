//! Character, advisor, commander, and portrait authoring plans.

use crate::*;

pub struct CharacterTemplate {
    pub role: &'static str,
    pub id: &'static str,
    pub required_fields: Vec<&'static str>,
}

pub fn infer_character_role(text: &str) -> &'static str {
    if text.contains("顾问") || text.contains("内阁") {
        "advisor"
    } else if text.contains("将领") || text.contains("元帅") || text.contains("司令") {
        "commander"
    } else {
        "leader"
    }
}

pub fn infer_character_name(text: &str) -> String {
    for marker in ["加", "创建", "新增"] {
        if let Some(after) = text.split(marker).nth(1) {
            let name = after
                .split(['，', ',', '。', '\n', ' '])
                .next()
                .unwrap_or("")
                .trim();
            if !name.is_empty() {
                return name.to_string();
            }
        }
    }
    "新角色".to_string()
}

pub fn character_text_requests_ideology(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    text.contains("意识形态")
        || text.contains("主义")
        || text.contains("共产")
        || text.contains("民主")
        || text.contains("中立")
        || text.contains("法西斯")
        || lower.contains("ideology")
        || lower.contains("commun")
        || lower.contains("democrat")
        || lower.contains("neutral")
        || lower.contains("fasc")
}

pub fn known_character_role(role: &str) -> bool {
    matches!(
        role,
        "leader" | "advisor" | "commander" | "field_marshal" | "corps_commander" | "navy_leader"
    )
}

pub fn known_character_usage(usage: &str) -> bool {
    matches!(
        usage,
        "recruit_character"
            | "create_country_leader"
            | "promote_character"
            | "advisor_slot"
            | "corps_commander"
            | "field_marshal"
            | "navy_leader"
    )
}

pub fn character_usage_compatible(role: &str, usage: &str) -> bool {
    match role {
        "leader" => matches!(usage, "recruit_character" | "create_country_leader"),
        "advisor" => matches!(usage, "recruit_character" | "advisor_slot"),
        "commander" | "field_marshal" | "corps_commander" => {
            matches!(
                usage,
                "recruit_character" | "promote_character" | "field_marshal" | "corps_commander"
            )
        }
        "navy_leader" => matches!(
            usage,
            "recruit_character" | "promote_character" | "navy_leader"
        ),
        _ => false,
    }
}

pub fn portrait_reference_exists(value: &str, index: &GameIndex) -> bool {
    let path = PathBuf::from(value);
    path.exists() || index.leader_portraits.contains(value) || index.sprites.contains(value)
}

pub fn character_operations(role: &str, id: &str, tag: Option<&str>) -> Vec<String> {
    let mut out = vec![format!("create common/characters entry `{id}` as {role}")];
    if let Some(tag) = tag {
        out.push(format!(
            "add `recruit_character = {id}` to history/countries for {tag}"
        ));
    }
    out
}

pub fn character_templates() -> Vec<CharacterTemplate> {
    vec![
        CharacterTemplate {
            role: "leader",
            id: "country_leader_character",
            required_fields: vec!["id", "name", "ideology", "traits", "portrait"],
        },
        CharacterTemplate {
            role: "advisor",
            id: "political_advisor_character",
            required_fields: vec!["id", "name", "advisor_slot", "traits", "portrait"],
        },
        CharacterTemplate {
            role: "commander",
            id: "unit_leader_character",
            required_fields: vec!["id", "name", "unit_leader_role", "traits", "portrait"],
        },
    ]
}

pub fn render_character_templates(templates: &[CharacterTemplate]) -> String {
    templates
        .iter()
        .map(|template| {
            let fields = template
                .required_fields
                .iter()
                .map(|value| (*value).to_string())
                .collect::<Vec<_>>();
            format!(
                "{{\"id\": {}, \"role\": {}, \"required_fields\": {}}}",
                json_str(template.id),
                json_str(template.role),
                json_array(&fields)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn file_stem_string(path: &Path) -> String {
    path.file_stem()
        .and_then(OsStr::to_str)
        .unwrap_or("portrait")
        .to_string()
}
