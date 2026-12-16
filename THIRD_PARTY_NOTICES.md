# Third-Party Notices

hoi4skill itself is licensed under GPL-3.0-only.

## Reference Material

This public repository does not vendor third-party research material. Keep private research notes and reference checkouts outside the published Git history.

If future work directly copies, translates, or adapts third-party code, documentation, examples, images, or data, add an entry here with:

- source project or author,
- source URL,
- license,
- files affected,
- whether the material is copied, adapted, or only referenced.

## Rust Dependencies

Cargo resolves the workspace dependencies in the root `Cargo.lock`. The source archive does not vendor them.

| Package | Direct dependencies | License declared in the locked crates |
| --- | --- | --- |
| Engine | `bincode`, `jomini` | MIT |
| Engine | `rayon` | MIT OR Apache-2.0 |
| Both | `serde`, `serde_json` | MIT OR Apache-2.0 |
| Engine with `excel` | `calamine`, `zip` | MIT |
| CLI | `zip` | MIT |
| CLI | `clap`, `image`, `png` | MIT OR Apache-2.0 |

The CLI enables the engine’s `excel` feature for workbook import. The engine uses calamine for worksheets and zip for drawing labels. The CLI also uses zip for Word documents and test fixtures.

## Game And Mod Assets

This repository must not redistribute Hearts of Iron IV game assets or third-party mod assets unless the relevant rights holder permits it.

Generated test data and tiny synthetic fixtures are acceptable when they are clearly original and not copied from the game or another mod.
