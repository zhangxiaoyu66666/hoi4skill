//! Ordered v1 diplomacy reports.

#[derive(serde::Serialize)]
pub(super) struct DiplomaticEffectPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub text: &'a str,
    pub iterator: &'a str,
    pub condition: &'a str,
    pub scope: &'a str,
    pub target: &'a str,
    pub wargoal_type: &'a str,
    pub ai_strategy_type: &'a str,
    pub clausewitz_shape: &'a str,
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct IteratorDiplomacyPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub iterator: &'a str,
    pub condition: &'a str,
    pub effect: &'a str,
    pub scope: &'a str,
    pub target: &'a str,
    pub wargoal_type: &'a str,
    pub scope_stack: &'static [&'static str],
    pub clausewitz_shape: &'a str,
    pub blockers: &'a [String],
    pub rules: &'static [&'static str],
}

#[derive(serde::Serialize)]
pub(super) struct AiStrategyAudit<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub r#type: &'a str,
    pub scope: &'a str,
    pub target: &'a str,
    pub value: &'a str,
    pub clausewitz_shape: &'a str,
    pub blockers: &'a [String],
    pub rule: &'static str,
}

#[derive(serde::Serialize)]
pub(super) struct WarGoalPlan<'a> {
    pub schema: &'static str,
    pub ok: bool,
    pub status: &'a str,
    pub target_filter: &'a str,
    pub r#type: &'a str,
    pub target: &'a str,
    pub clausewitz_shape: &'a str,
    pub blockers: &'a [String],
    pub rule: &'static str,
}
