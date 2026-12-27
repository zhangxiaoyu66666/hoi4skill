use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ModifierDefinitionIr {
    pub id: String,
    pub name: String,
    pub color_type: Option<String>,
    pub value_type: Option<String>,
    pub precision: Option<i32>,
    pub postfix: Option<String>,
    pub categories: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DynamicModifierIr {
    pub id: String,
    pub name: String,
    pub scripted_effect: String,
    pub entries: Vec<DynamicEntryIr>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DynamicEntryIr {
    pub modifier: String,
    pub variable: String,
    pub initial: f64,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OnActionIr {
    pub hook: String,
    pub event: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ScriptedLocalisationIr {
    pub name: String,
    pub texts: Vec<LocalisedTextIr>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LocalisedTextIr {
    pub key: String,
    pub text: String,
    pub trigger: Vec<ClausewitzStmt>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OpinionModifierIr {
    pub id: String,
    pub name: String,
    pub value: i32,
    pub months: Option<u32>,
    pub decay: Option<f64>,
    pub trade: bool,
}
