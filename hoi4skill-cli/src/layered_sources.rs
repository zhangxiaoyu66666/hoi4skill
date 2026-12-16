use crate::*;

pub(crate) fn layered_scan_options_from_args(map: &ArgMap) -> Result<LayeredScanOptions, String> {
    Ok(LayeredScanOptions {
        replace_path_diagnostics: map.flags.contains("replace-path-diagnostics"),
        max_replaced_files: parse_usize_option(
            map,
            "max-replaced-files",
            DEFAULT_REPLACED_DIAGNOSTIC_FILES,
        )?,
        use_index_cache: !map.flags.contains("no-index-cache"),
    })
}
