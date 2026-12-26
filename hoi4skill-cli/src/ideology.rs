use crate::*;
mod reports;

pub(crate) fn cmd_ideology_intent_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = require_value(&map, "text")?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let mod_paths = if game_root.is_some() {
        dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), true)?
    } else {
        Vec::new()
    };
    let index = game_root
        .as_deref()
        .map(|root| build_game_index_with_mod_paths(root, &mod_paths))
        .transpose()?;
    let parent = value(&map, "parent")
        .map(str::to_string)
        .unwrap_or_else(|| infer_parent_ideology(&text).to_string());
    let title = value(&map, "title")
        .map(str::to_string)
        .unwrap_or_else(|| infer_ideology_title(&text));
    let id = value(&map, "id")
        .map(str::to_string)
        .unwrap_or_else(|| slugify(&title, "sub_ideology"));
    let mut blockers = Vec::new();
    if let Some(index) = &index {
        if !index.ideologies.contains(&parent) {
            blockers.push(format!(
                "parent ideology `{parent}` is not present in indexed game/mod code"
            ));
        }
        if index.ideologies.contains(&id) {
            blockers.push(format!(
                "ideology id `{id}` already exists as a root ideology"
            ));
        }
    } else {
        blockers.push("missing --game-root; parent ideology cannot be verified".to_string());
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::IdeologyIntentPlan {
        schema: "hoi4skill.ideology_intent_plan.v1",
        ok,
        status: if ok { "ideology_plan_ready" } else { "blocked" },
        text: &text,
        parent_ideology: &parent,
        sub_ideology_id: &id,
        display_name: &title,
        indexed_roots: IndexedRoots(index.as_ref()),
        planned_files: &[
            "common/ideologies/generated_ideologies.txt",
            "localisation/simp_chinese/generated_ideologies_l_simp_chinese.yml",
        ],
        operations: &[
            format!("add `{id}` under `{parent}.types`"),
            format!("add localisation `{id}:0 \"{title}\"`"),
            "do not create country tags, flags, or cosmetic tags unless the user \
            also requested them"
                .to_string(),
        ],
        blockers: &blockers,
        rule: "AI may name and explain the ideology; Rust must verify the parent \
            ideology against game plus explicit parent-mod indexes and assemble \
            final code",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_ideology_batch_copy_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = require_value(&map, "text")?;
    let game_root = normalize_path(&require_value(&map, "game-root")?)?;
    let mod_root = value(&map, "mod-root").map(normalize_path).transpose()?;
    let mod_paths = dependency_mod_roots_for_optional_edited_mod(&map, mod_root.as_deref(), true)?;
    let index = build_game_index_with_mod_paths(&game_root, &mod_paths)?;
    let new_ideology = value(&map, "new-ideology")
        .map(str::to_string)
        .unwrap_or_else(|| infer_new_ideology(&text));
    let source_def = value(&map, "source-def")
        .map(str::to_string)
        .or_else(|| infer_source_ideology_after(&text, "def"))
        .unwrap_or_default();
    let source_name = value(&map, "source-name")
        .map(str::to_string)
        .or_else(|| infer_source_ideology_after(&text, "显示名称"))
        .unwrap_or_default();
    let source_flag = value(&map, "source-flag")
        .map(str::to_string)
        .unwrap_or_else(|| {
            infer_source_ideology_after(&text, "国旗").unwrap_or_else(|| source_name.clone())
        });
    let tags = &index.country_tags;
    let mut blockers = Vec::new();
    if source_def.is_empty() {
        blockers.push(
            "source DEF ideology is not explicit; provide --source-def or name one in --text"
                .to_string(),
        );
    }
    if source_name.is_empty() {
        blockers.push(
            "source display-name ideology is not explicit; provide --source-name or name one in --text"
                .to_string(),
        );
    }
    if source_flag.is_empty() {
        blockers.push(
            "source flag ideology is not explicit; provide --source-flag or name one in --text"
                .to_string(),
        );
    }
    for ideology in [&source_def, &source_name, &source_flag] {
        if !ideology.is_empty() && !index.ideologies.contains(ideology) {
            blockers.push(format!(
                "source ideology `{ideology}` is not present in indexed code"
            ));
        }
    }
    if tags.is_empty() {
        blockers
            .push("no country tags were indexed; cannot plan all-tag ideology copies".to_string());
    }
    let ok = blockers.is_empty();
    let examples = tags
        .iter()
        .take(8)
        .map(|tag| reports::IdeologyExample {
            tag,
            target_name_key: format!("{tag}_{new_ideology}"),
            source_name_key: format!("{tag}_{source_name}"),
            target_def_key: format!("{tag}_{new_ideology}_DEF"),
            source_def_key: format!("{tag}_{source_def}_DEF"),
            target_flag: format!("gfx/flags/{}_{}.tga", tag, new_ideology),
            source_flag: format!("gfx/flags/{}_{}.tga", tag, source_flag),
        })
        .collect::<Vec<_>>();
    let json = json::report_json(&reports::IdeologyBatchCopyPlan {
        schema: "hoi4skill.ideology_batch_copy_plan.v1",
        ok,
        status: if ok {
            "batch_copy_plan_ready"
        } else {
            "blocked"
        },
        text: &text,
        new_ideology: &new_ideology,
        tag_count: tags.len(),
        source_def_ideology: &source_def,
        source_name_ideology: &source_name,
        source_flag_ideology: &source_flag,
        example_count: examples.len(),
        examples: &examples,
        planned_files: &[
            "localisation/simp_chinese/generated_ideology_country_names_l_simp_chinese.yml",
            "gfx/flags/<TAG>_<new_ideology>.tga or generated flag aliases",
        ],
        blockers: &blockers,
        rule: "batch copy plans must use indexed source ideologies and country \
            tags; ask the user before copying flags when a source flag file is \
            missing",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_politics_intent_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = require_value(&map, "text")?;
    let index = ideology_game_index(&map)?;
    let tag = value(&map, "tag").map(str::to_string);
    let ruling_party = value(&map, "ruling-party")
        .map(str::to_string)
        .unwrap_or_else(|| infer_ruling_party(&text).to_string());
    let election_allowed = if text.contains("禁止选举") || text.contains("取消选举") {
        Some(false)
    } else if text.contains("选举") || text.contains("民主") {
        Some(true)
    } else {
        None
    };
    let mut blockers = Vec::new();
    if let Some(tag) = &tag {
        if !index.country_tags.contains(tag) {
            blockers.push(format!(
                "country tag `{tag}` is not present in indexed game/mod code"
            ));
        }
    }
    if !index.ideologies.contains(&ruling_party) {
        blockers.push(format!(
            "ruling party ideology `{ruling_party}` is not present in indexed game/mod code"
        ));
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::PoliticsIntentPlan {
        schema: "hoi4skill.politics_intent_plan.v1",
        ok,
        status: if ok { "politics_plan_ready" } else { "blocked" },
        text: &text,
        tag: tag.as_deref(),
        ruling_party: &ruling_party,
        elections_allowed: election_allowed,
        indexed_roots: IndexedRoots(Some(&index)),
        operations: &[
            format!("set_politics.ruling_party = {ruling_party}"),
            "apply only in country/tag scope".to_string(),
            "ask before changing elections if the user did not specify election \
            behavior"
                .to_string(),
        ],
        blockers: &blockers,
        rule: "politics plans must use indexed ideologies and country tags; Rust \
            writers assemble set_politics or set_ruling_party only after scope \
            checks",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_party_popularity_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let index = ideology_game_index(&map)?;
    let tag = require_value(&map, "tag")?;
    let ruling_party = require_value(&map, "ruling-party")?;
    let popularities = repeated_values(&map, "popularity")
        .into_iter()
        .map(parse_popularity_pair)
        .collect::<Result<Vec<_>, _>>()?;
    let mut blockers = Vec::new();
    if !index.country_tags.contains(&tag) {
        blockers.push(format!(
            "country tag `{tag}` is not present in indexed game/mod code"
        ));
    }
    if !index.ideologies.contains(&ruling_party) {
        blockers.push(format!(
            "ruling party ideology `{ruling_party}` is not present in indexed game/mod code"
        ));
    }
    let total = popularities.iter().map(|(_, value)| *value).sum::<i64>();
    for (ideology, value) in &popularities {
        if !index.ideologies.contains(ideology) {
            blockers.push(format!("popularity ideology `{ideology}` is not indexed"));
        }
        if *value < 0 || *value > 100 {
            blockers.push(format!(
                "popularity `{ideology}={value}` must be between 0 and 100"
            ));
        }
    }
    if !popularities.is_empty() && total > 100 {
        blockers.push(format!("party popularity total {total} exceeds 100"));
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::PartyPopularityPlan {
        schema: "hoi4skill.party_popularity_plan.v1",
        ok,
        status: if ok { "party_plan_ready" } else { "blocked" },
        tag: &tag,
        ruling_party: &ruling_party,
        popularity_total: total,
        popularities: popularity_rows(&popularities),
        operations: &[
            format!("set_politics.ruling_party = {ruling_party}"),
            "set_popularities with indexed ideology keys".to_string(),
            "country/tag scope only".to_string(),
        ],
        blockers: &blockers,
        rule: "set_politics, set_popularities, add_popularity, and set_ruling_party \
            are country/tag-scope operations",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_cosmetic_tag_batch_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let index = ideology_game_index(&map)?;
    let new_ideology = require_value(&map, "new-ideology")?;
    let source_name = value(&map, "source-name").unwrap_or("");
    let source_def = value(&map, "source-def").unwrap_or("");
    let source_flag = value(&map, "source-flag").unwrap_or(source_name);
    let mut tags = repeated_values(&map, "tag");
    if tags.is_empty() {
        tags.extend(index.country_tags.iter().map(String::as_str));
    }
    let mut blockers = Vec::new();
    if source_name.is_empty() {
        blockers.push("missing --source-name; do not default to any official ideology".to_string());
    }
    if source_def.is_empty() {
        blockers.push("missing --source-def; do not default to any official ideology".to_string());
    }
    if source_flag.is_empty() {
        blockers.push("missing --source-flag; do not default to any official ideology".to_string());
    }
    for ideology in [source_name, source_def, source_flag] {
        if !ideology.is_empty() && !index.ideologies.contains(ideology) {
            blockers.push(format!("source ideology `{ideology}` is not indexed"));
        }
    }
    for &tag in &tags {
        if !index.country_tags.contains(tag) {
            blockers.push(format!("country tag `{tag}` is not indexed"));
        }
    }
    if tags.is_empty() {
        blockers.push("no country tags selected for cosmetic tag batch plan".to_string());
    }
    let ok = blockers.is_empty();
    let examples = tags
        .iter()
        .take(8)
        .map(|tag| {
            let cosmetic = format!("{tag}_{new_ideology}");
            reports::CosmeticExample {
                tag,
                cosmetic_tag: cosmetic.clone(),
                def_key: format!("{cosmetic}_DEF"),
                adj_key: format!("{cosmetic}_ADJ"),
                name_key: cosmetic,
                source_name_key: format!("{tag}_{source_name}"),
                source_def_key: format!("{tag}_{source_def}_DEF"),
                source_flag: format!("gfx/flags/{}_{}.tga", tag, source_flag),
            }
        })
        .collect::<Vec<_>>();
    let json = json::report_json(&reports::CosmeticTagBatchPlan {
        schema: "hoi4skill.cosmetic_tag_batch_plan.v1",
        ok,
        status: if ok {
            "cosmetic_batch_plan_ready"
        } else {
            "blocked"
        },
        new_ideology: &new_ideology,
        tag_count: tags.len(),
        source_name,
        source_def,
        source_flag,
        examples: &examples,
        planned_files: &[
            "localisation/simp_chinese/generated_cosmetic_tags_l_simp_chinese.yml",
            "interface/generated_cosmetic_flags.gfx or flag copy manifest",
            "common/scripted_effects/generated_cosmetic_transitions.txt when \
            transitions are requested",
        ],
        blockers: &blockers,
        questions: &[
            "If a source flag file is missing, ask whether to generate a \
            placeholder, copy another ideology flag, or skip that tag.",
            "If the target cosmetic tag already exists, ask whether to reuse, \
            overwrite, or create a new suffix.",
        ],
        rule: "cosmetic tag batches copy indexed names/DEF/ADJ/flags by plan; final \
            writes must validate localisation, flag assets, and set_cosmetic_tag \
            usage",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_cosmetic_transition_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = require_value(&map, "text")?;
    let index = ideology_game_index(&map)?;
    let tag = require_value(&map, "tag")?;
    let cosmetic = require_value(&map, "cosmetic")?;
    let ruling_party = value(&map, "ruling-party").map(str::to_string).or_else(|| {
        let inferred = infer_ruling_party(&text);
        index
            .ideologies
            .contains(inferred)
            .then(|| inferred.to_string())
    });
    let leader = value(&map, "leader-character").map(str::to_string);
    let loc_state = cosmetic_localisation_state(&index, &cosmetic);
    let flag_state = flag_triplet_state(&index.game_root, &cosmetic);
    let cosmetic_exists = loc_state.iter().any(|(_, exists)| *exists)
        || flag_state.iter().any(|(_, exists)| *exists)
        || index
            .country_name_tags
            .values()
            .any(|tags| tags.contains(&cosmetic));
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if !index.country_tags.contains(&tag) {
        blockers.push(format!("country tag `{tag}` is not indexed"));
    }
    if let Some(party) = &ruling_party {
        if !index.ideologies.contains(party) {
            blockers.push(format!("ruling party ideology `{party}` is not indexed"));
        }
    }
    if !effect_available_or_unknown(&index, "set_cosmetic_tag") {
        blockers.push("effect `set_cosmetic_tag` is not indexed".to_string());
    }
    if ruling_party.is_some() && !effect_available_or_unknown(&index, "set_politics") {
        blockers.push("effect `set_politics` is not indexed".to_string());
    }
    if leader.is_some() && !effect_available_or_unknown(&index, "recruit_character") {
        blockers.push("effect `recruit_character` is not indexed".to_string());
    }
    for (key, exists) in &loc_state {
        if !exists {
            questions.push(format!(
                "localisation key `{key}` is missing; create it or choose an existing cosmetic tag"
            ));
        }
    }
    for (path, exists) in &flag_state {
        if !exists {
            questions.push(format!(
                "flag asset `{}` is missing; copy, generate, or select another flag source",
                path.display()
            ));
        }
    }
    if text.contains("领导人") && leader.is_none() {
        questions.push("which indexed character should be recruited or set as leader?".to_string());
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::CosmeticTransitionPlan {
        schema: "hoi4skill.cosmetic_transition_plan.v1",
        ok,
        status: if ok {
            "cosmetic_transition_plan_ready"
        } else {
            "blocked"
        },
        text: &text,
        tag: &tag,
        cosmetic_tag: &cosmetic,
        cosmetic_exists,
        ruling_party: ruling_party.as_deref(),
        leader_character: leader.as_deref(),
        localisation_state: key_state_rows(&loc_state),
        flag_state: path_state_rows(&flag_state),
        planned_files: &[
            "localisation/simp_chinese/generated_cosmetic_tags_l_simp_chinese.yml",
            "gfx/flags/<cosmetic>.tga plus medium/small variants when needed",
            "common/scripted_effects/generated_cosmetic_transitions.txt",
        ],
        formation_transaction: &formation_operations(
            &cosmetic,
            ruling_party.as_deref(),
            leader.as_deref(),
        ),
        blockers: &blockers,
        questions: &questions,
        rule: "cosmetic transitions must prove or create localisation and flag \
            assets; set_cosmetic_tag stays in country/tag scope and formation \
            order is explicit",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_flag_copy_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let index = ideology_game_index(&map)?;
    let tag = require_value(&map, "tag")?;
    let from_ideology = require_value(&map, "from-ideology")?;
    let target_flag = value(&map, "target-flag-id")
        .map(str::to_string)
        .unwrap_or_else(|| require_value(&map, "to-cosmetic").unwrap_or_else(|_| tag.clone()));
    let source_flag = format!("{tag}_{from_ideology}");
    let source_state = flag_triplet_state(&index.game_root, &source_flag);
    let target_state = flag_triplet_state(&index.game_root, &target_flag);
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if !index.country_tags.contains(&tag) {
        blockers.push(format!("country tag `{tag}` is not indexed"));
    }
    if !index.ideologies.contains(&from_ideology) {
        blockers.push(format!("source ideology `{from_ideology}` is not indexed"));
    }
    for (path, exists) in &source_state {
        if !exists {
            blockers.push(format!("source flag asset `{}` is missing", path.display()));
        }
    }
    for (path, exists) in &target_state {
        if *exists {
            questions.push(format!(
                "target flag asset `{}` already exists; reuse, overwrite, or choose a new cosmetic flag id?",
                path.display()
            ));
        }
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::FlagCopyPlan {
        schema: "hoi4skill.flag_copy_plan.v1",
        ok,
        status: if ok {
            "flag_copy_plan_ready"
        } else {
            "blocked"
        },
        tag: &tag,
        from_ideology: &from_ideology,
        source_flag_id: &source_flag,
        target_flag_id: &target_flag,
        source_state: path_state_rows(&source_state),
        target_state: path_state_rows(&target_state),
        operations: &[
            format!("copy normal/medium/small `{source_flag}` flag triplet to `{target_flag}`"),
            "do not reference a cosmetic flag until all three variants are \
            present or explicitly generated"
                .to_string(),
        ],
        blockers: &blockers,
        questions: &questions,
        rule: "flag copy plans require indexed tags, indexed ideologies, and a \
            complete source flag triplet",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_country_name_batch_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let index = ideology_game_index(&map)?;
    let tag = require_value(&map, "tag")?;
    let cosmetic = require_value(&map, "cosmetic")?;
    let name = require_value(&map, "name")?;
    let def = value(&map, "def").unwrap_or(&name);
    let adj = require_value(&map, "adj")?;
    let loc_state = cosmetic_localisation_state(&index, &cosmetic);
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if !index.country_tags.contains(&tag) {
        blockers.push(format!("country tag `{tag}` is not indexed"));
    }
    for (key, exists) in &loc_state {
        if *exists {
            questions.push(format!(
                "localisation key `{key}` already exists; reuse or overwrite?"
            ));
        }
    }
    let ok = blockers.is_empty();
    let json = json::report_json(&reports::CountryNameBatchPlan {
        schema: "hoi4skill.country_name_batch_plan.v1",
        ok,
        status: if ok {
            "country_name_plan_ready"
        } else {
            "blocked"
        },
        tag: &tag,
        cosmetic_tag: &cosmetic,
        entries: BTreeMap::from([
            (cosmetic.clone(), name.as_str()),
            (format!("{cosmetic}_DEF"), def),
            (format!("{cosmetic}_ADJ"), adj.as_str()),
        ]),
        existing_keys: key_state_rows(&loc_state),
        planned_files: &["localisation/simp_chinese/generated_cosmetic_tags_l_simp_chinese.yml"],
        blockers: &blockers,
        questions: &questions,
        rule: "country name plans register cosmetic, DEF, and ADJ keys together so \
            localisation placeholders can resolve them later",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

pub(crate) fn cmd_formation_chain_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let text = require_value(&map, "text")?;
    let index = ideology_game_index(&map)?;
    let tag = require_value(&map, "tag")?;
    let cosmetic = value(&map, "cosmetic")
        .map(str::to_string)
        .or_else(|| infer_unique_country_or_cosmetic_from_text(&index, &text));
    let ruling_party = value(&map, "ruling-party").map(str::to_string).or_else(|| {
        let inferred = infer_ruling_party(&text);
        index
            .ideologies
            .contains(inferred)
            .then(|| inferred.to_string())
    });
    let leader = value(&map, "leader-character").map(str::to_string);
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if !index.country_tags.contains(&tag) {
        blockers.push(format!("country tag `{tag}` is not indexed"));
    }
    if cosmetic.is_none() {
        questions.push(
            "which cosmetic tag should formation use? provide --cosmetic or indexed country-name evidence"
                .to_string(),
        );
    }
    if let Some(party) = &ruling_party {
        if !index.ideologies.contains(party) {
            blockers.push(format!("ruling party ideology `{party}` is not indexed"));
        }
    }
    if text.contains("领导人") && leader.is_none() {
        questions.push("which indexed character should become leader after formation?".to_string());
    }
    let mut required_effects = vec!["set_cosmetic_tag"];
    if ruling_party.is_some() {
        required_effects.push("set_politics");
    }
    if leader.is_some() {
        required_effects.push("recruit_character");
    }
    for effect in required_effects {
        if !effect_available_or_unknown(&index, effect) {
            blockers.push(format!("effect `{effect}` is not indexed"));
        }
    }
    let ok = blockers.is_empty();
    let cosmetic_for_ops = cosmetic.as_deref().unwrap_or("<cosmetic>");
    let json = json::report_json(&reports::FormationChainPlan {
        schema: "hoi4skill.formation_chain_plan.v1",
        ok,
        status: if ok {
            "formation_chain_plan_ready"
        } else {
            "blocked"
        },
        text: &text,
        tag: &tag,
        cosmetic_tag: cosmetic.as_deref(),
        ruling_party: ruling_party.as_deref(),
        leader_character: leader.as_deref(),
        formation_transaction: &formation_operations(
            cosmetic_for_ops,
            ruling_party.as_deref(),
            leader.as_deref(),
        ),
        trigger_links: &[
            "focus completion_reward or event option calls one generated \
            scripted_effect",
            "generated scripted_effect applies set_cosmetic_tag before politics \
            and character recruitment",
            "route graph must later prove which focus/event/decision triggers the \
            formation",
        ],
        blockers: &blockers,
        questions: &questions,
        rule: "formation chains are ordered transactions; AI may describe the \
            route, but Rust validates effect symbols and trigger links before \
            final code",
    }) + "\n";
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

fn ideology_game_index(map: &ArgMap) -> EngineResult<GameIndex> {
    let game_root = normalize_path(&require_value(map, "game-root")?)?;
    let mod_root = value(map, "mod-root").map(normalize_path).transpose()?;
    let mod_paths = dependency_mod_roots_for_optional_edited_mod(map, mod_root.as_deref(), true)?;
    build_game_index_with_mod_paths(&game_root, &mod_paths)
}
