//! HOI4 mod scaffolding and descriptor writing.

use crate::*;

pub fn scaffold_mod(
    mod_root: &Path,
    name: &str,
    version: &str,
    supported_version: &str,
    tags: &str,
    launcher_file: bool,
) -> Result<Vec<PathBuf>, String> {
    fs::create_dir_all(mod_root).map_err(|e| format!("create {}: {e}", mod_root.display()))?;

    let mut created = Vec::new();
    let tag_values: Vec<String> = tags
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let descriptor = descriptor_content(name, version, supported_version, &tag_values, None);
    let descriptor_path = mod_root.join("descriptor.mod");
    if write_if_missing(&descriptor_path, descriptor.as_bytes())? {
        created.push(descriptor_path);
    }

    let mod_id = slugify(
        mod_root.file_name().and_then(OsStr::to_str).unwrap_or(name),
        "hoi4_mod",
    );

    if launcher_file {
        let launcher = descriptor_content(
            name,
            version,
            supported_version,
            &tag_values,
            Some(&mod_root.to_string_lossy().replace('\\', "/")),
        );
        let launcher_path = mod_root
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(format!("{mod_id}.mod"));
        if write_if_missing(&launcher_path, launcher.as_bytes())? {
            created.push(launcher_path);
        }
    }

    Ok(created)
}

pub fn descriptor_content(
    name: &str,
    version: &str,
    supported_version: &str,
    tags: &[String],
    path: Option<&str>,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("name={}\n", hoi4_quote(name)));
    if let Some(path) = path {
        out.push_str(&format!("path={}\n", hoi4_quote(path)));
    }
    out.push_str(&format!("version={}\n", hoi4_quote(version)));
    out.push_str(&format!(
        "supported_version={}\n",
        hoi4_quote(supported_version)
    ));
    out.push_str("tags={\n");
    for tag in tags {
        out.push_str(&format!("\t{}\n", hoi4_quote(tag)));
    }
    out.push_str("}\n");
    out
}
