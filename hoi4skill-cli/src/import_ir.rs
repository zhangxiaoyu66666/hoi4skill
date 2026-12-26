use crate::*;

pub(crate) fn cmd_import_mod_ir(args: &[String]) -> EngineResult<()> {
    let map = parse_args(args);
    let input = map
        .positionals
        .first()
        .cloned()
        .or_else(|| value(&map, "mod-root").map(str::to_string))
        .ok_or_else(|| "missing mod root or launcher .mod file".to_string())?;
    let input = normalize_path(&input)?;
    let max_items = parse_usize_option(&map, "max-items", 1000)?;
    let resolved = resolve_mod_root(&input)?;
    let json = if map.flags.contains("skip-localisation") {
        import_mod_ir_json_with_options(&resolved, max_items, false)?
    } else {
        import_mod_ir_json(&resolved, max_items)?
    };
    write_or_print(&json, value(&map, "output"))
}

#[cfg(test)]
mod import_ir_option_tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn skip_localisation_avoids_loading_and_returning_localisation() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("hoi4skill-import-skip-loc-{stamp}"));
        let output = root.join("report.json");
        fs::create_dir_all(root.join("common/national_focus")).unwrap();
        fs::create_dir_all(root.join("localisation/simp_chinese")).unwrap();
        fs::write(
            root.join("common/national_focus/test.txt"),
            "focus_tree = { id = test focus = { id = TEST_focus } }",
        )
        .unwrap();
        fs::write(
            root.join("localisation/simp_chinese/test_l_simp_chinese.yml"),
            "l_simp_chinese:\n TEST_focus:0 \"测试国策\"\n",
        )
        .unwrap();

        cmd_import_mod_ir(&[
            root.to_string_lossy().to_string(),
            "--skip-localisation".to_string(),
            "--output".to_string(),
            output.to_string_lossy().to_string(),
        ])
        .unwrap();
        let report = try_read_utf8_lossy(&output).unwrap();
        fs::remove_dir_all(&root).unwrap();

        assert!(report.contains("\"included\": false"));
        assert!(report.contains("\"localisation_keys_total\": 0"));
        assert!(report.contains("\"title\": null"));
    }
}
