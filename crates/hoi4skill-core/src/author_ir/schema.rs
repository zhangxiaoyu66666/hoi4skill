use super::AUTHORING_IR_SCHEMA;

pub fn authoring_ir_schema_json() -> String {
    let payload = serde_json::json!({
        "schema": AUTHORING_IR_SCHEMA,
        "description": "Typed JSON Authoring IR for hoi4skill. AI models author structured IR; Rust validates every symbol/scope/sprite against GameIndex and emits formatted Clausewitz scripts and UTF-8 BOM localisation.",
        "rules": {
            "focus_prerequisites": "Vec<Vec<String>>: outer array = AND, inner array = OR (renders `prerequisite = { focus = A focus = B }`).",
            "idea_picture": "Provide `GFX_idea_<name>` or `<name>`; validated against indexed `GFX_idea_*` sprites and emitted as bare `picture = <name>`.",
            "modifier_definitions":"Optional. Declare a unique id and localized name before using the key in ideas or dynamic_modifiers. Optional color_type (good, neutral, bad), value_type (number, percentage, percentage_in_hundred, yes_no), non-negative precision, postfix (none, days, hours, daily) and ordered categories. Omit categories for unrestricted use.",
            "dynamic_modifiers":"Supply a unique helper and one variable with a finite initial value per indexed or locally declared modifier. Call the helper to initialize and attach it.",
            "on_actions":"One hook and event per entry. Reference a declared event or an effective indexed event. Existing files must match exactly.",
            "scripted_localisation":"Provide a name and ordered texts with unique keys and optional trigger statements. Use a final unconditional text for fallback.",
            "opinion_modifiers":"Provide an id, localized name and value. Reference the id from add_opinion_modifier with target and modifier.",
            "dynamic_modifier_safety": "Never pass a `dynamic_modifiers` ID to `add_ideas`, `remove_ideas`, `has_idea`, or `swap_ideas`; use `add_dynamic_modifier` / scripted effects.",
            "consumer_goods_1_13": "In HOI4 1.13+ AAT, `consumer_goods_factor` is multiplicative and `consumer_goods_expected_value` is additive percentage points.",
            "localisation_vfs": "Submods / layered mods emit `<prefix>_<TAG>_l_<lang>.yml` to avoid overwriting parent `<TAG>_l_<lang>.yml`."
        },
        "example": {
            "schema": AUTHORING_IR_SCHEMA,
            "tag": "SOV",
            "prefix": "sov_demo",
            "language": "simp_chinese",
            "preserve_idea_ids": false,
            "asset_renames": {
                "工业振兴": "industrial_revival"
            },
            "focus_tree": {
                "tree_id": "sov_demo_focus_tree",
                "focuses": [
                    {
                        "id": "SOV_demo_opening",
                        "title": "重组工业委员会",
                        "description": "混乱的物资调度必须结束，中央工业委员会将重新统筹全盘计划。",
                        "icon": "GFX_goal_generic_construct_civ_factory",
                        "x": 0,
                        "y": 0,
                        "cost": 10,
                        "prerequisites": [],
                        "completion_reward": [
                            { "op": "assign", "key": "add_political_power", "value": 50 },
                            {
                                "op": "block",
                                "key": "random_owned_controlled_state",
                                "body": [
                                    {
                                        "op": "block",
                                        "key": "add_building_construction",
                                        "body": [
                                            { "op": "assign", "key": "type", "value": "arms_factory" },
                                            { "op": "assign", "key": "level", "value": 1 },
                                            { "op": "assign", "key": "instant_build", "value": true }
                                        ]
                                    }
                                ]
                            }
                        ]
                    }
                ]
            },
            "modifier_definitions":[{"id":"sov_demo_coordination","name":"工业统筹度","color_type":"good","value_type":"percentage","precision":1,"postfix":"none","categories":["country"]}],
            "dynamic_modifiers":[{"id":"sov_demo_growth","name":"工业增长","scripted_effect":"sov_demo_init_growth","entries":[{"modifier":"production_speed_buildings_factor","variable":"sov_demo_rate","initial":0.05}]}],
            "events":[{"namespace":"sov_demo","id":"sov_demo.1","title":"工业会议","description":"代表团抵达。","options":[{"name":"开始会议"}]}],
            "on_actions":[{"hook":"on_startup","event":"sov_demo.1"}],
            "scripted_localisation":[{"name":"GetDemoIndustry","texts":[{"key":"sov_demo_industry","text":"工业部门"}]}],
            "opinion_modifiers":[{"id":"sov_demo_cooperation","name":"工业合作","value":10,"months":12}],
            "ideas": [
                {
                    "id": "SOV_planned_coordination_idea",
                    "name": "计划统筹体制",
                    "description": "各级工业部门已被纳入统一调度网络，资源分配效率明显提升。",
                    "picture": "generic_production_bonus",
                    "removal_cost": -1,
                    "modifier": {
                        "production_speed_buildings_factor": 0.05,
                        "sov_demo_coordination": 0.1
                    }
                }
            ]
        }
    });
    serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string()) + "\n"
}
