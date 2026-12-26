use crate::*;

pub(crate) fn cmd_icon_preview(args: &[String]) -> EngineResult<()> {
    cmd_icon_preview_options(parse_args(args))
}

pub(crate) fn cmd_icon_preview_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let root = require_value(&map, "mod-root")?;
    let root = normalize_path(&root)?;
    let output = value(&map, "output")
        .map(normalize_path)
        .transpose()?
        .unwrap_or_else(|| {
            env::temp_dir().join("hoi4-icon-preview").join(slugify(
                root.file_name().and_then(OsStr::to_str).unwrap_or("mod"),
                "mod",
            ))
        });
    let max_icons = value(&map, "max-icons")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(800);
    fs::create_dir_all(output.join("assets"))
        .map_err(|e| format!("create {}: {e}", output.display()))?;

    let sprites = scan_sprites(&root)?;
    let limited: Vec<_> = sprites.into_iter().take(max_icons).collect();
    let mut rows = Vec::new();
    for (idx, sprite) in limited.iter().enumerate() {
        let status;
        let mut preview = String::new();
        if let Some(local) = resolve_texture(&root, &sprite.texturefile) {
            let ext = local
                .extension()
                .and_then(OsStr::to_str)
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext == "png" {
                let name = format!("{idx:04}_{}.png", slugify(&sprite.name, "icon"));
                let dest = output.join("assets").join(&name);
                fs::copy(&local, &dest).map_err(|e| format!("copy {}: {e}", local.display()))?;
                preview = format!("assets/{name}");
                status = "preview ok".to_string();
            } else if matches!(ext.as_str(), "dds" | "tga" | "jpg" | "jpeg" | "webp") {
                let name = format!("{idx:04}_{}.png", slugify(&sprite.name, "icon"));
                let dest = output.join("assets").join(&name);
                match image::open(&local) {
                    Ok(img) => {
                        let thumb = img.thumbnail(128, 128);
                        match thumb.save_with_format(&dest, image::ImageFormat::Png) {
                            Ok(()) => {
                                preview = format!("assets/{name}");
                                status = format!("{ext} converted to png preview");
                            }
                            Err(err) => {
                                status = format!("{ext} listed (png encode failed: {err})");
                            }
                        }
                    }
                    Err(err) => {
                        status = format!("{ext} listed (decode unavailable: {err})");
                    }
                }
            } else {
                status = "listed".to_string();
            }
            rows.push((sprite.clone(), local.display().to_string(), preview, status));
        } else {
            rows.push((
                sprite.clone(),
                String::new(),
                preview,
                "missing texture".to_string(),
            ));
        }
    }
    write_icon_preview(&output, &root, &rows)?;
    println!("Preview: {}", output.join("index.html").display());
    println!("Manifest: {}", output.join("icons.tsv").display());
    println!("Items: {}", rows.len());
    Ok(())
}

pub(crate) fn cmd_register_gfx_icons(args: &[String]) -> EngineResult<()> {
    cmd_register_gfx_icons_options(parse_args(args))
}

pub(crate) fn cmd_register_gfx_icons_options(map: crate::args::ArgMap) -> EngineResult<()> {
    let root = normalize_path(&require_value(&map, "mod-root")?)?;
    let raw_prefix = require_value(&map, "prefix")?;
    let prefix = sanitize_identifier_part(&raw_prefix, "mod");
    let categories = parse_gfx_registration_categories(value(&map, "category"))?;
    let renames = parse_asset_rename_overrides(&map)?;
    let report = register_gfx_icons_with_renames(&root, &prefix, &categories, &renames)?;
    write_or_print(
        &gfx_registration_report_json(&report),
        value(&map, "output"),
    )
}

pub(crate) fn parse_asset_rename_overrides(map: &ArgMap) -> EngineResult<BTreeMap<String, String>> {
    let mut renames = BTreeMap::new();
    if let Some(map_path) = value(map, "rename-map") {
        let path = normalize_path(map_path)?;
        let raw = try_read_utf8_lossy(&path)?;
        let parsed: BTreeMap<String, String> = serde_json::from_str(&raw)
            .map_err(|e| format!("parse --rename-map {}: {e}", path.display()))?;
        for (k, v) in parsed {
            renames.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    for pair in repeated_values(map, "rename") {
        let Some((old, new_name)) = pair.split_once('=') else {
            return Err(EngineError::Analysis(format!(
                "--rename expects <old_stem>=<english_stem>, got `{pair}`"
            )));
        };
        renames.insert(old.trim().to_string(), new_name.trim().to_string());
    }
    Ok(renames)
}

pub(crate) fn cmd_register_gui_asset(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let root = normalize_path(&require_value(&map, "mod-root")?)?;
    if !root.is_dir() {
        return Err(EngineError::Analysis(format!(
            "mod root does not exist: {}",
            root.display()
        )));
    }
    let sprite = require_value(&map, "sprite")
        .or_else(|_| require_value(&map, "name"))
        .map(|value| value.trim().trim_matches('"').to_string())?;
    let texturefile = require_value(&map, "texturefile")
        .or_else(|_| require_value(&map, "texture"))
        .map(|value| value.replace('\\', "/").trim_matches('"').to_string())?;
    let gfx_file = value(&map, "gfx-file")
        .map(|value| value.replace('\\', "/"))
        .unwrap_or_else(|| "interface/generated_gui_assets.gfx".to_string());
    let execute = map.flags.contains("execute");
    let approved = map.flags.contains("approve-new-asset")
        || map.flags.contains("authorize-new-asset")
        || map.flags.contains("user-approved");
    let expected_dimensions = gui_asset_expected_dimensions(&map)?;
    let report = register_gui_asset(
        &root,
        &sprite,
        &texturefile,
        &gfx_file,
        execute,
        approved,
        expected_dimensions,
    )?;
    write_or_print(
        &gui_asset_registration_report_json(&report),
        value(&map, "output"),
    )?;
    if map.flags.contains("require-passed") && !report.ok {
        return Err(EngineError::Analysis(
            "register-gui-asset did not pass".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn cmd_asset_import_plan(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let root = normalize_path(&require_value(&map, "mod-root")?)?;
    let file = value(&map, "file")
        .or_else(|| value(&map, "input"))
        .map(normalize_path)
        .transpose()?;
    let kind = value(&map, "kind").unwrap_or("flag").to_ascii_lowercase();
    let tag = value(&map, "tag").map(str::to_string);
    let sprite = value(&map, "sprite")
        .map(str::to_string)
        .or_else(|| asset_import_default_sprite(&kind, &map));
    let extension = file
        .as_ref()
        .and_then(|path| path.extension().and_then(OsStr::to_str))
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut blockers = Vec::new();
    let mut questions = Vec::new();
    if !root.exists() {
        questions.push(format!(
            "mod root `{}` does not exist yet; asset writers will create target directories only after approval",
            root.display()
        ));
    }
    if let Some(file) = &file {
        if !file.is_file() {
            blockers.push(format!("asset source `{}` does not exist", file.display()));
        }
    } else {
        blockers.push("asset-import-plan requires --file or --input".to_string());
    }
    let supported = asset_import_supported(&kind, &extension);
    if !supported {
        blockers.push(format!(
            "unsupported asset source format `{extension}` for kind `{kind}`"
        ));
    }
    if kind == "flag" && tag.is_none() {
        blockers.push("flag asset import requires --tag or --flag-id".to_string());
    }
    if kind != "flag" && sprite.is_none() {
        blockers
            .push("sprite asset import requires --sprite or an inferrable kind/prefix".to_string());
    }
    let ok = blockers.is_empty();
    let json = asset_import_plan_json(
        ok,
        &root,
        file.as_deref(),
        &kind,
        &extension,
        tag.as_deref(),
        sprite.as_deref(),
        supported,
        &questions,
        &blockers,
    );
    write_or_print(&json, value(&map, "output"))?;
    if map.flags.contains("require-passed") && !ok {
        return Err(EngineError::Analysis(blockers.join("; ")));
    }
    Ok(())
}

fn asset_import_default_sprite(kind: &str, map: &ArgMap) -> Option<String> {
    let id = value(map, "id")
        .or_else(|| value(map, "name"))
        .or_else(|| value(map, "tag"))?;
    let slug = slugify(id, "asset");
    let prefix = match kind {
        "focus_icon" => "GFX_goal",
        "idea_icon" => "GFX_idea",
        "decision_icon" => "GFX_decision",
        "event_picture" => "GFX_report_event",
        "portrait" => "GFX_portrait",
        "gui_asset" => "GFX_gui",
        _ => return None,
    };
    Some(format!("{prefix}_{slug}"))
}

fn gui_asset_expected_dimensions(map: &ArgMap) -> EngineResult<Option<(u32, u32)>> {
    if let Some(value) = value(map, "dimensions")
        .or_else(|| value(map, "expected-dimensions"))
        .or_else(|| value(map, "size"))
    {
        let normalized = value
            .to_ascii_lowercase()
            .replace(['×', '*'], "x")
            .replace(' ', "");
        let Some((width, height)) = normalized.split_once('x') else {
            return Err(EngineError::Analysis(format!(
                "invalid --dimensions `{value}`; expected WxH"
            )));
        };
        let width = width
            .parse::<u32>()
            .map_err(|_| format!("invalid --dimensions width `{value}`"))?;
        let height = height
            .parse::<u32>()
            .map_err(|_| format!("invalid --dimensions height `{value}`"))?;
        return Ok(Some((width, height)));
    }
    match (value(map, "expected-width"), value(map, "expected-height")) {
        (Some(width), Some(height)) => Ok(Some((
            width
                .parse::<u32>()
                .map_err(|_| format!("invalid --expected-width `{width}`"))?,
            height
                .parse::<u32>()
                .map_err(|_| format!("invalid --expected-height `{height}`"))?,
        ))),
        (None, None) => Ok(None),
        _ => Err(EngineError::Analysis(
            "--expected-width and --expected-height must be supplied together".to_string(),
        )),
    }
}
