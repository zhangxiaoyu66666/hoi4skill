//! P5/P6 planning utilities for idea sketches, export plans, batch state edits,
//! console help, and route guidance.

use crate::*;

pub fn default_export_mod_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Documents")
        .join("Paradox Interactive")
        .join("Hearts of Iron IV")
        .join("mod")
}

pub fn slugify_ascii(value: &str, fallback: &str) -> String {
    let slug = value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>();
    let slug = slug
        .split('_')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_");
    if slug.is_empty() {
        fallback.to_string()
    } else {
        slug
    }
}

pub fn export_runtime_release_gate_ready(path: &Path) -> Result<bool, String> {
    let text = read_utf8_lossy(path)?;
    Ok(export_json_report_contains_marker(
        &text,
        "\"schema\": \"hoi4skill.runtime_release_gate.v1\"",
    ) && export_json_report_contains_marker(&text, "\"ok\": true")
        && text.contains("runtime_release_ready"))
}

fn export_json_report_contains_marker(text: &str, marker: &str) -> bool {
    if text.contains(marker) {
        return true;
    }
    let compact_text = text
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>();
    let compact_marker = marker
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>();
    compact_text.contains(&compact_marker)
}

pub fn export_descriptor_scalar_value(text: &str, key: &str) -> Option<String> {
    let marker = format!("{key}=");
    text.lines().find_map(|line| {
        let line = line.trim();
        if line.starts_with('#') || !line.starts_with(&marker) {
            return None;
        }
        let value = line[marker.len()..].trim();
        Some(value.trim_matches('"').to_string()).filter(|value| !value.is_empty())
    })
}

pub fn export_mod_source_files(root: &Path) -> Result<Vec<String>, String> {
    let mut files = collect_files(root)?
        .into_iter()
        .filter(|path| path.is_file())
        .filter(|path| !path_has_component(path, ".git"))
        .map(|path| {
            path.strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect::<Vec<_>>();
    files.sort();
    Ok(files)
}

fn path_has_component(path: &Path, component: &str) -> bool {
    path.components().any(|part| {
        part.as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(component)
    })
}

pub fn copy_dir_recursive(src: &Path, dst: &Path, written: &mut Vec<String>) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("create {}: {e}", dst.display()))?;
    for entry in fs::read_dir(src).map_err(|e| format!("read dir {}: {e}", src.display()))? {
        let entry = entry.map_err(|e| format!("read dir entry {}: {e}", src.display()))?;
        let path = entry.path();
        if path_has_component(&path, ".git") {
            continue;
        }
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_recursive(&path, &target, written)?;
        } else if path.is_file() {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("create {}: {e}", parent.display()))?;
            }
            fs::copy(&path, &target)
                .map_err(|e| format!("copy {} to {}: {e}", path.display(), target.display()))?;
            written.push(target.display().to_string());
        }
    }
    Ok(())
}

pub fn export_launcher_descriptor(name: &str, destination_root: &Path) -> String {
    format!(
        "name=\"{}\"\npath=\"{}\"\nsupported_version=\"*\"\n",
        name.replace('"', "'"),
        destination_root.display().to_string().replace('\\', "/")
    )
}

pub fn export_mod_rollback_json(
    destination_root: &Path,
    launcher_descriptor: &Path,
    backup_dir: &Path,
    overwrite: bool,
) -> String {
    format!(
        "{{\n  \"schema\": {},\n  \"manual_rollback\": {},\n  \"destination_root\": {},\n  \"launcher_descriptor\": {},\n  \"backup_dir\": {},\n  \"overwrite_backup_created\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.export_mod_rollback.v1"),
        json_array(&[
            format!("disable the launcher descriptor {}", launcher_descriptor.display()),
            format!("remove exported folder {}", destination_root.display()),
            format!("if overwrite was used, restore files from {}", backup_dir.display()),
        ]),
        json_str(&destination_root.display().to_string()),
        json_str(&launcher_descriptor.display().to_string()),
        json_str(&backup_dir.display().to_string()),
        json_bool(overwrite),
        json_str("rollback is explicit and reviewable; export-mod never deletes user files automatically")
    )
}

pub fn export_mod_manifest_json(
    root: &Path,
    output_dir: &Path,
    destination_root: &Path,
    launcher_descriptor: &Path,
    runtime_release_gate: Option<&Path>,
    source_files: &[String],
    written_files: &[String],
    rollback: &Path,
) -> String {
    format!(
        "{{\n  \"schema\": {},\n  \"mod_root\": {},\n  \"output_dir\": {},\n  \"destination_root\": {},\n  \"launcher_descriptor\": {},\n  \"runtime_release_gate\": {},\n  \"source_files\": {},\n  \"written_files\": {},\n  \"rollback_plan\": {},\n  \"rule\": {}\n}}\n",
        json_str("hoi4skill.export_mod_manifest.v1"),
        json_str(&root.display().to_string()),
        json_str(&output_dir.display().to_string()),
        json_str(&destination_root.display().to_string()),
        json_str(&launcher_descriptor.display().to_string()),
        json_optional_str(runtime_release_gate.map(|path| path.display().to_string()).as_deref()),
        json_array(source_files),
        json_array(written_files),
        json_str(&rollback.display().to_string()),
        json_str("manifest records local paths and generated reports only; it does not embed game or parent-mod source code")
    )
}

pub fn focus_idea_titles(text: &str) -> Vec<String> {
    if text.contains("大明") || text.contains("明朝") {
        vec![
            "整顿锦衣卫".to_string(),
            "重启郑和下西洋".to_string(),
            "研发神机营火器".to_string(),
            "整饬江南税粮".to_string(),
            "重建辽东边防".to_string(),
        ]
    } else {
        vec![
            "确立新路线".to_string(),
            "整顿国家机器".to_string(),
            "动员工业基础".to_string(),
            "召开特别会议".to_string(),
            "宣布长期目标".to_string(),
        ]
    }
}
