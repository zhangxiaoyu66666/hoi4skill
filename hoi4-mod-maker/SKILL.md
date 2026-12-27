---
name: hoi4-mod-maker
description: Build, extend, and validate Hearts of Iron IV mod files from natural-language requests, workbooks, or Typed JSON Authoring IR (focuses, ideas, events, decisions, custom modifier definitions, dynamic modifiers, GFX, localisation, countries, states).
---

# HOI4 Mod Maker

Use bundled `bin/windows-x64/hoi4skill.exe` (or `cargo build --release` in `hoi4skill-cli`). **Never fall back to ad-hoc Python/PowerShell helper scripts.**

## 1. Preflight & Evidence Gate

1. **Install check (read-only)**: Run `hoi4skill doctor`. Separate tools (`.codex`, `.claude`, `.opencode`, `.agents`) are distinct ecosystems—**never run `--fix` unless the user asks to remove duplicates**.
2. **Locate HOI4 & TAG**: Run `hoi4skill detect-hoi4-path` and `hoi4skill resolve-country-tag --text "<request>" --game-root "<HOI4>" [--source-root "<src>"] [--mod-path "<dep>"]`. Never treat a mod name, route, party, faction, or prefix as a TAG; new tags require literal user request + `--tag <TAG> --allow-new-tag`.
3. **Inspect existing mods**: Run `hoi4skill mod-knowledge "<mod>" [--mod-path "<dep>"] --output mod_knowledge.json` before editing.

## 2. Scope & Template Ownership

- **Literal scope only**: Creating a new mod does **not** authorize `country_tags`, `common/countries`, `history/countries`, `history/states`, OOBs, characters, GUI, technologies, or unrequested English localisation.
- **Text & Excel fidelity**: Never rename, drop, split, merge, or recenter user titles or spreadsheet coordinates. Run `check-text-alignment` or `validate --text-source <file>` before answering.
- **Verified symbols & Rust writers**: Query `GameIndex` (`hoi4skill query`) first; let Rust writers emit `common/national_focus`, `common/ideas`, `common/decisions`, and `events` unless the user explicitly asks for manual script edits.

## 3. Primary Workflows

### A. Typed JSON Authoring IR (Recommended)
1. Schema: `hoi4skill schema` -> `hoi4skill.authoring_ir.v1` spec & example.
   The [IR field reference](references/authoring-ir.md) covers custom modifier definitions, dynamic modifiers with initializers, additive on-action hooks, scripted localisation, and opinion modifiers. Check existing modifier types and categories with `hoi4skill query --symbol <id> --game-root "<HOI4>" [--mod-path "<dep>"]`. Inspect the patch with `--dry-run` before writing.
2. Lookup: `hoi4skill query --game-root "<HOI4>" [--mod-path "<dep>"] --system focus --query "<meaning>"`
3. Compile & validate: `hoi4skill apply-ir --input ir.json --mod-root "<mod>" --game-root "<HOI4>" [--mod-path "<dep>"] --strict-code-index --output ir_report.json`

### B. Prose, Cards, Excel & Localisation
- **Prose / cards**: `hoi4skill run-workflow --input "<copy.txt>" --mod-root "<mod>" --tag <TAG> --prefix <prefix> --game-root "<HOI4>" --final-check` (`--dry-run` first).
- **Excel focus trees (`.xlsx/.xlsm/.ods`)**: `hoi4skill focus parse --input "<tree.xlsx>"` -> `hoi4skill focus apply-excel --input "<tree.xlsx>" --mod-root "<mod>" --tag <TAG> --prefix <prefix> --game-root "<HOI4>" --final-check`.
- **Icons (`.png/.dds/.tga/.jpg/.webp`)**: `hoi4skill gfx register --mod-root "<mod>" --prefix <prefix> [--rename "中文=english_name"]` -> `hoi4skill gfx preview --mod-root "<mod>" --output preview`.
- **Translation**: Lock recurring terms with `hoi4skill localisation-glossary`, extract with `hoi4skill loc translate --mod-root "<mod>" --from english --to simp_chinese --format prompt`, then apply via `--translated-input <yml> --apply --check`.

## 4. Critical HOI4 Engine Rules

- **VFS Localisation & UTF-8 BOM**: All `.yml` require UTF-8 BOM + `l_<lang>:`. Submods or layered mods must emit `<prefix>_<TAG>_l_<lang>.yml` to merge additively; full overrides go under `localisation/<lang>/replace/`. Standalone collision-free mods use `<TAG>_l_<lang>.yml`.
- **Focus Trees**: Header `country = { factor = 0 modifier = { add = 10 tag = <TAG> } }`, `default = no`, `continuous_focus_position = { x = 50 y = <below_tree> }`. Mutually-exclusive branch convergence uses one **OR** block `prerequisite = { focus = A focus = B }`; joint requirements use separate blocks. Never copy worksheet absolute `x/y` onto children that use `relative_position_id`.
- **Ideas, Dynamic Modifiers & Economy (1.13+ AAT)**: `.gfx` defines `name = "GFX_idea_<name>"`, while `common/ideas` references `picture = <name>` (no `GFX_idea_` prefix); spirit IDs end with `_idea` unless `preserve_idea_ids` / `--preserve-idea-ids` is set. Never pass a `dynamic_modifier` ID to `add_ideas`/`remove_ideas`/`has_idea`/`swap_ideas`. Under 1.13+ AAT, `consumer_goods_factor` is multiplicative and `consumer_goods_expected_value` is additive percentage points (`-0.05` = -5%).
- **Geography**: `state_id` (`history/states`) vs `province_id` (`capital`, `victory_points` via `map/definition.csv`); gate direct history edits with `hoi4skill plan-history-edit`.

## 5. Core CLI Commands & Final Gate

`doctor` · `scaffold` · `index` · `query` · `schema` · `apply-ir` · `context` (`prepare-edit-context` / `mod-knowledge`) · `focus` (`parse` / `apply` / `apply-excel`) · `loc` (glossary / translate / alignment) · `gfx` (register / preview) · `validate` · `repair` (`analyze-error-log` / repair bundles). Legacy subcommands also run directly (`hoi4skill --help-all`).

Always finish with:
`hoi4skill validate "<mod>" --game-root "<HOI4>" --strict-code-index [--mod-path "<dep>"] [--text-source "<input>"]`
and check in-game logs via `hoi4skill repair --input "<error.log>" --mod-root "<mod>"`.

## 6. Reference Map (Load On Demand)

- `references/file-map.md` · `references/mod-knowledge.md` — layout & submod dossiers
- `references/clausewitz-code-library.md` · `references/wiki-code-index.md` · `references/scopes-effects-triggers.md` — indexed syntax & scopes
- `references/copy-to-code-workflow.md` · `references/implementation-patterns.md` · `references/hoi4-script-snippets.md` — workflow & snippets
- `references/focus-tree-layout.md` · `references/focus-copywriting-prompt.md` — focus sketch syntax & prose
- `references/decision-idea-cards.md` · `references/event-cards.md` · `references/technology-trees.md` — cards & tech trees
- `references/country-creation-leaders.md` · `references/history-states-provinces.md` — tags, leaders & history
- `references/localisation-translation.md` · `references/gfx-icon-preview.md` — translation & icon previews
- `references/validation.md` · `references/large-mod-release-gates.md` — validation checklists & large-mod release gates
