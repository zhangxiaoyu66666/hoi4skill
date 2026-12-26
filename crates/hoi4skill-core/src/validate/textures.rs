use super::*;

pub(super) struct TextureUse {
    source: PathBuf,
    texture: String,
    span: Option<SourceSpan>,
}

pub(super) type TextureUses = BTreeMap<PathBuf, Vec<TextureUse>>;

pub(super) fn check_sprite_textures_with_resolver(
    resolver: &ValidationTextureResolver,
    path: &Path,
    text: &str,
    cleaned: &str,
    sprites: &mut BTreeSet<String>,
    textures: &mut TextureUses,
    reporter: &mut Reporter,
) {
    // Map the borrowed values back to the original document. The same image
    // can be used by multiple sprites and lines can contain several fields.
    let mut spans = HashMap::<&str, std::collections::VecDeque<_>>::new();
    for (row, code) in source_lines(text).zip(cleaned.lines()) {
        let Some(line) = row.text.get(..code.len()) else {
            continue;
        };
        for spelling in ["texturefile", "textureFile"] {
            visit_assignment_values(line, spelling, |value| {
                spans.entry(value).or_default().push_back(row.span(value));
            });
        }
    }
    for block in named_gfx_type_blocks(text) {
        if let Some(name) = block_assignment(&block, "name") {
            sprites.insert(name);
        }
        let Some(texture) = gfx_texturefile_assignment(&block) else {
            continue;
        };
        let span = spans
            .get_mut(texture.as_str())
            .and_then(|items| items.pop_front());
        let Some(image) = resolver.resolve_from(path, &texture) else {
            let site = Site {
                span,
                ..Site::symbol(path, &texture)
            };
            reporter.emit(
                "warning",
                "gfx",
                site.explain("gfx_reference_missing", "找不到精灵引用的纹理文件"),
                format!(
                    "{}: sprite texturefile not found in this mod or indexed roots: {}",
                    path.display(),
                    texture
                ),
            );
            continue;
        };
        if image
            .extension()
            .and_then(OsStr::to_str)
            .is_some_and(|ext| {
                ["dds", "png", "tga"]
                    .iter()
                    .any(|e| ext.eq_ignore_ascii_case(e))
            })
        {
            textures.entry(image).or_default().push(TextureUse {
                source: path.to_owned(),
                texture,
                span,
            });
        }
    }
}

pub(super) fn check_headers(
    overlay: Option<&dyn SourceOverlay>,
    cancel: &dyn CancelProbe,
    textures: TextureUses,
    reporter: &mut Reporter,
) -> EngineResult<()> {
    let textures = textures.into_iter().collect::<Vec<_>>();
    let mut cursor = 0;
    ordered_slices(
        &textures,
        cancel,
        |_| 128,
        |batch| {
            let mut problems = Vec::with_capacity(batch.len());
            for (path, _) in batch {
                cancel.check()?;
                let problem = match overlay {
                    Some(source) => {
                        let bytes = source.read_prefix(path, 128, cancel)?;
                        texture_header_problem(path, &bytes)
                    }
                    None => {
                        let bytes = crate::source::read_disk_limited(path, 128, cancel)?;
                        texture_header_problem(path, &bytes)
                    }
                };
                problems.push(problem);
            }
            Ok(problems)
        },
        |problems| {
            for problem in problems {
                cancel.check()?;
                let uses = &textures[cursor].1;
                cursor += 1;
                if let Some(problem) = problem {
                    for item in uses {
                        cancel.check()?;
                        let site = Site {
                            span: item.span,
                            ..Site::symbol(&item.source, &item.texture)
                        };
                        reporter.emit(
                            "warning",
                            "gfx",
                            site.explain("gfx_texture_invalid", "精灵引用的纹理文件头无效"),
                            format!(
                                "{}: invalid sprite texturefile {}: {problem}",
                                item.source.display(),
                                item.texture
                            ),
                        );
                    }
                }
            }
            cancel.check()
        },
    )
}
