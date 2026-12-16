//! P19 country and start-date setup gates.
//!
//! Creating a country is a high-blast-radius operation. The command here is a
//! plan gate: it proves the user explicitly asked for a new TAG or a reuse-only
//! setup before later writers can touch country tags, country definitions,
//! history, states, OOB, or flags.

use crate::*;

pub fn country_setup_roots(
    target_root: &Path,
    parent_roots: &[PathBuf],
    game_root: Option<&Path>,
) -> Vec<(&'static str, PathBuf)> {
    let mut roots = vec![("target", target_root.to_path_buf())];
    for root in parent_roots {
        roots.push(("parent", root.clone()));
    }
    if let Some(root) = game_root {
        roots.push(("game", root.to_path_buf()));
    }
    roots
}

pub fn find_tag_matches(
    roots: &[(&'static str, PathBuf)],
    tag: &str,
) -> Result<Vec<String>, String> {
    let needle = format!("{tag} =");
    find_text_matches(roots, &["common/country_tags"], &needle)
}

pub fn find_country_file_matches(
    roots: &[(&'static str, PathBuf)],
    tag: &str,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (role, root) in roots {
        let dir = root.join("common").join("countries");
        if !dir.is_dir() {
            continue;
        }
        for file in collect_files(&dir)? {
            if file
                .file_stem()
                .and_then(OsStr::to_str)
                .is_some_and(|stem| stem.eq_ignore_ascii_case(tag) || stem.starts_with(tag))
            {
                out.push(format!("{role}:{}", relative_slash_path(root, &file)));
            }
        }
    }
    Ok(out)
}

pub fn find_history_country_matches(
    roots: &[(&'static str, PathBuf)],
    tag: &str,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (role, root) in roots {
        let dir = root.join("history").join("countries");
        if !dir.is_dir() {
            continue;
        }
        for file in collect_files(&dir)? {
            if file
                .file_name()
                .and_then(OsStr::to_str)
                .is_some_and(|name| name.to_ascii_uppercase().starts_with(tag))
            {
                out.push(format!("{role}:{}", relative_slash_path(root, &file)));
            }
        }
    }
    Ok(out)
}

fn find_text_matches(
    roots: &[(&'static str, PathBuf)],
    dirs: &[&str],
    needle: &str,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (role, root) in roots {
        for dir in dirs {
            let dir = root.join(dir);
            if !dir.is_dir() {
                continue;
            }
            for file in collect_files(&dir)? {
                if file.extension().and_then(OsStr::to_str) != Some("txt") {
                    continue;
                }
                if read_utf8_lossy(&file)?.contains(needle) {
                    out.push(format!("{role}:{}", relative_slash_path(root, &file)));
                }
            }
        }
    }
    Ok(out)
}

pub fn flag_triplet_status(root: &Path, tag: &str) -> Vec<(String, bool)> {
    [
        format!("gfx/flags/{tag}.tga"),
        format!("gfx/flags/medium/{tag}.tga"),
        format!("gfx/flags/small/{tag}.tga"),
    ]
    .into_iter()
    .map(|relative| {
        let exists = root.join(&relative).is_file();
        (relative, exists)
    })
    .collect()
}

pub struct CountrySetupReport<'a> {
    pub ok: bool,
    pub target_root: &'a Path,
    pub tag: &'a str,
    pub create_new: bool,
    pub reuse_existing: bool,
    pub tag_matches: &'a [String],
    pub country_file_matches: &'a [String],
    pub history_matches: &'a [String],
    pub flag_status: &'a [(String, bool)],
    pub operations: &'a [String],
    pub blockers: &'a [String],
}

pub fn country_setup_plan_json(report: CountrySetupReport<'_>) -> String {
    let mut map = BTreeMap::new();
    map.insert(
        "schema".to_string(),
        json_str("hoi4skill.country_setup_plan.v1"),
    );
    map.insert("ok".to_string(), json_bool(report.ok).to_string());
    map.insert(
        "status".to_string(),
        json_str(if report.ok {
            "country_setup_plan_ready"
        } else {
            "country_setup_plan_blocked"
        }),
    );
    map.insert("tag".to_string(), json_str(report.tag));
    map.insert(
        "target_root".to_string(),
        json_str(&report.target_root.display().to_string()),
    );
    map.insert(
        "create_new_tag".to_string(),
        json_bool(report.create_new).to_string(),
    );
    map.insert(
        "reuse_existing".to_string(),
        json_bool(report.reuse_existing).to_string(),
    );
    map.insert("tag_matches".to_string(), json_array(report.tag_matches));
    map.insert(
        "country_file_matches".to_string(),
        json_array(report.country_file_matches),
    );
    map.insert(
        "history_country_matches".to_string(),
        json_array(report.history_matches),
    );
    map.insert(
        "flag_triplet".to_string(),
        flag_status_json(report.flag_status),
    );
    map.insert("operations".to_string(), json_array(report.operations));
    map.insert(
        "rules".to_string(),
        json_array(&[
            "new country setup requires explicit --create-new-tag".to_string(),
            "reuse existing tag forbids country tag/country/history writes".to_string(),
            "state ownership changes need original owner/controller impact list".to_string(),
            "leader system must follow parent-mod character style".to_string(),
        ]),
    );
    map.insert("blockers".to_string(), json_array(report.blockers));
    json_raw_object(&map) + "\n"
}

fn flag_status_json(values: &[(String, bool)]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|(path, exists)| format!(
                "{{\"path\": {}, \"exists\": {}}}",
                json_str(path),
                json_bool(*exists)
            ))
            .collect::<Vec<_>>()
            .join(", ")
    )
}

pub fn country_setup_skeleton_files(tag: &str, capital: &str) -> Vec<(String, String)> {
    vec![
        (
            format!("common/country_tags/zzz_hoi4skill_{tag}.txt"),
            format!("{tag} = \"countries/{tag} - Generated.txt\"\n"),
        ),
        (
            format!("common/countries/{tag} - Generated.txt"),
            "# Generated by hoi4skill P19 country-setup-apply.\ncolor = { 120 120 120 }\ncolor_ui = { 120 120 120 }\ngraphical_culture = western_european_gfx\ngraphical_culture_2d = western_european_2d\n".to_string(),
        ),
        (
            format!("history/countries/{tag} - Generated.txt"),
            format!("# Generated by hoi4skill P19 country-setup-apply.\ncapital = {capital}\nset_politics = {{\n\truling_party = neutrality\n\telections_allowed = no\n}}\nset_popularities = {{\n\tneutrality = 100\n}}\n"),
        ),
        (
            format!("localisation/simp_chinese/hoi4skill_{tag}_countries_l_simp_chinese.yml"),
            format!("\u{feff}l_simp_chinese:\n {tag}:0 \"{tag}\"\n {tag}_DEF:0 \"{tag}\"\n {tag}_ADJ:0 \"{tag}\"\n"),
        ),
    ]
}

pub fn write_country_setup_transaction(
    write_plan: &[(String, PathBuf, String)],
) -> Result<Vec<String>, (String, Vec<PathBuf>)> {
    let mut changed = Vec::new();
    for (_, path, content) in write_plan {
        if let Some(parent) = path.parent() {
            if let Err(err) = fs::create_dir_all(parent) {
                return Err((format!("create {}: {err}", parent.display()), changed));
            }
        }
        if let Err(err) = fs::write(path, content) {
            return Err((format!("write {}: {err}", path.display()), changed));
        }
        changed.push(path.clone());
    }
    Ok(changed
        .iter()
        .map(|path| path.display().to_string())
        .collect())
}

pub fn rollback_country_setup_files(changed: &[PathBuf]) -> Vec<String> {
    let mut blockers = Vec::new();
    for path in changed.iter().rev() {
        if let Err(err) = fs::remove_file(path) {
            blockers.push(format!("rollback remove {}: {err}", path.display()));
        }
    }
    blockers
}

pub fn country_setup_apply_json(
    input: &Path,
    ok: bool,
    tag: &str,
    capital: &str,
    changed_files: &[String],
    blockers: &[String],
    rollback_blockers: &[String],
) -> String {
    let mut map = BTreeMap::new();
    map.insert(
        "schema".to_string(),
        json_str("hoi4skill.country_setup_apply.v1"),
    );
    map.insert("ok".to_string(), json_bool(ok).to_string());
    map.insert(
        "status".to_string(),
        json_str(if ok {
            "country_setup_applied"
        } else {
            "country_setup_apply_blocked"
        }),
    );
    map.insert("input".to_string(), json_str(&input.display().to_string()));
    map.insert("tag".to_string(), json_str(tag));
    map.insert("capital".to_string(), json_str(capital));
    map.insert(
        "transaction".to_string(),
        json_str(if ok {
            "committed_country_skeleton_files"
        } else if changed_files.is_empty() {
            "not_started_no_files_changed"
        } else {
            "rollback_attempted"
        }),
    );
    map.insert("changed_files".to_string(), json_array(changed_files));
    map.insert(
        "rollback_ok".to_string(),
        json_bool(rollback_blockers.is_empty()).to_string(),
    );
    map.insert(
        "rollback_blockers".to_string(),
        json_array(rollback_blockers),
    );
    map.insert("blockers".to_string(), json_array(blockers));
    map.insert(
        "final_check".to_string(),
        json_str("run hoi4skill validate <mod> --game-root <hoi4> --strict-code-index after country skeleton review"),
    );
    json_raw_object(&map) + "\n"
}
