//! CLI workflow reports keep typed evidence until the outer document is serialized.
use super::*;

#[derive(serde::Serialize)]
pub struct DispatchLane<'a> {
    package: String,
    package_exists: bool,
    lanes: BTreeSet<String>,
    missing_lanes: Vec<&'a str>,
    six_lane_package_ready: bool,
}

pub fn dispatch_lanes<'a>(
    requests: &[AuthorWorkPackageRequest],
    valid_packages: &BTreeSet<String>,
    required: &'a [String],
) -> Vec<DispatchLane<'a>> {
    let mut packages = BTreeMap::<&str, BTreeSet<String>>::new();
    let mut unknown = BTreeSet::new();
    for request in requests {
        if valid_packages.contains(&request.package) {
            packages
                .entry(&request.package)
                .or_default()
                .extend(large_mod_semiauto_request_lanes(
                    &request.package,
                    &request.text,
                ));
        } else {
            unknown.insert(request.package.as_str());
        }
    }
    // v1 orders known packages before unknown ones, sorting each group by ID.
    packages
        .into_iter()
        .map(|(id, lanes)| (id, true, lanes))
        .chain(unknown.into_iter().map(|id| (id, false, BTreeSet::new())))
        .map(|(id, exists, lanes)| {
            let missing_lanes: Vec<_> = required
                .iter()
                .filter(|lane| !lanes.contains(*lane))
                .map(String::as_str)
                .collect();
            DispatchLane {
                package: id.to_owned(),
                package_exists: exists,
                lanes,
                six_lane_package_ready: exists && missing_lanes.is_empty(),
                missing_lanes,
            }
        })
        .collect()
}

/// Different packages can supply different parts of the requested coverage.
pub fn dispatch_ready(rows: &[DispatchLane<'_>], required: &[String]) -> bool {
    required
        .iter()
        .all(|lane| rows.iter().any(|row| row.lanes.contains(lane)))
}

#[derive(serde::Serialize)]
pub struct AuthorPackageEntry {
    package: String,
    status: String,
    #[serde(serialize_with = "json::display_path")]
    manifest: PathBuf,
    repair_bundle: Option<String>,
    input_repair_prompt: Option<String>,
    apply_command: Option<String>,
    error: Option<String>,
}

impl AuthorPackageEntry {
    pub fn new(
        package: String,
        status: String,
        manifest: PathBuf,
        repair_bundle: Option<String>,
        error: Option<String>,
    ) -> Self {
        let input_repair_prompt = repair_bundle.as_deref().map(|bundle| {
            Path::new(bundle)
                .parent()
                .map(|dir| dir.join("input_repair_prompt.md"))
                .unwrap_or_else(|| PathBuf::from("input_repair_prompt.md"))
                .display()
                .to_string()
        });
        let apply_command = repair_bundle.as_deref().map(|bundle| {
        format!(
            "hoi4skill apply-work-package-repair --repair-bundle {bundle} --input <ai_repair_inputs.md> --execute --game-root <HOI4 root>"
        )
    });

        Self {
            package,
            status,
            manifest,
            repair_bundle,
            input_repair_prompt,
            apply_command,
            error,
        }
    }
}

#[derive(serde::Serialize)]
pub struct ProductionEvidenceStep<'a> {
    id: String,
    pub ok: bool,
    path: String,
    exists: bool,
    command: &'a str,
    error: Option<String>,
}

impl<'a> ProductionEvidenceStep<'a> {
    pub fn new(id: &str, path: &Path, command: &'a str, result: EngineResult<()>) -> Self {
        Self {
            id: id.to_owned(),
            ok: result.is_ok(),
            path: path.display().to_string(),
            exists: path.exists(),
            command,
            error: result.err().map(String::from),
        }
    }
}
