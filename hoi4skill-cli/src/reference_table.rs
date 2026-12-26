use crate::*;

pub(crate) fn cmd_clausewitz_reference(args: &[String]) -> Result<(), String> {
    cmd_clausewitz_reference_options(parse_args(args))
}

pub(crate) fn cmd_clausewitz_reference_options(map: crate::args::ArgMap) -> Result<(), String> {
    let dependency_roots = dependency_mod_roots(&map)?;
    let game_root = value(&map, "game-root").map(normalize_path).transpose()?;
    let index = game_root
        .as_ref()
        .map(|path| {
            build_game_index_with_profile(
                path,
                &dependency_roots,
                GameIndexProfile::ClausewitzReference,
            )
        })
        .transpose()?;
    let markdown = render_clausewitz_reference_table(index.as_ref());
    write_or_print(&markdown, value(&map, "output"))
}
