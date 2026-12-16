//! P13 MIO, technology, equipment, and modifier-family scope gates.

use crate::*;

pub fn validate_modifier_family(
    index: &GameIndex,
    modifier: &str,
    expected: &str,
    blockers: &mut Vec<String>,
) {
    if !index.modifiers.contains(modifier) {
        blockers.push(format!("modifier `{modifier}` is not indexed"));
        return;
    }
    let family = modifier_family(modifier);
    if family != expected && family != "shared" {
        blockers.push(format!(
            "modifier `{modifier}` is `{family}`, not `{expected}`"
        ));
    }
}

pub fn modifier_family(modifier: &str) -> &'static str {
    let lower = modifier.to_ascii_lowercase();
    if lower.contains("mio") || lower.contains("industrial_organization") {
        "mio"
    } else if lower.contains("state")
        || lower.contains("local_")
        || lower.contains("resistance")
        || lower.contains("compliance")
        || lower.contains("building")
    {
        "state"
    } else if lower.contains("character") || lower.contains("operative") || lower.contains("leader")
    {
        "character"
    } else if lower.contains("technology") || lower.contains("research") || lower.contains("tech_")
    {
        "technology"
    } else if lower.contains("equipment")
        || lower.contains("armor")
        || lower.contains("aircraft")
        || lower.contains("ship")
        || lower.contains("weapon")
    {
        "equipment"
    } else if lower.contains("stability")
        || lower.contains("political_power")
        || lower.contains("war_support")
        || lower.contains("production")
        || lower.contains("consumer_goods")
        || lower.contains("justify_war_goal")
    {
        "country"
    } else {
        "shared"
    }
}

pub fn modifier_family_rule(family: &str) -> &'static str {
    match family {
        "country" => {
            "country/tag modifier; allowed in national spirits and country-scope dynamic modifiers"
        }
        "state" => "state/local modifier; keep in state containers",
        "mio" => "MIO modifier; keep in military industrial organization containers",
        "character" => "character modifier; keep in character/advisor/commander containers",
        "technology" => "technology modifier; keep in technology bonus or research contexts",
        "equipment" => {
            "equipment modifier; keep in equipment, designer, MIO, or technology contexts"
        }
        "shared" => "shared modifier; require local evidence before final write",
        _ => "unknown modifier family",
    }
}

pub fn technology_effect_compatible(effect: &str) -> bool {
    matches!(
        effect,
        "set_technology" | "add_tech_bonus" | "add_research_slot" | "add_doctrine_cost_reduction"
    ) || effect.contains("technology")
        || effect.contains("tech")
        || effect.contains("research")
}

pub fn equipment_container_compatible(container: &str) -> bool {
    matches!(
        container,
        "equipment" | "technology" | "mio" | "stockpile_effect" | "production_line" | "designer"
    )
}
