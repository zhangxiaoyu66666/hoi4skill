# Large-Mod Authoring, Repair Bundles & Release Gates

Read this file only when working on multi-package large-mod authoring (`run-work-package`), strict edit-context gates (`prepare-edit-context`), automated weak-model repair loops (`ai-repair-bundle`), or release-gate checks (`large-mod-release-gate`).

## 1. Pre-Edit Context & Write Gate (`prepare-edit-context`)

`prepare-edit-context` packages:
- the literal user request & `Requirement Scope Contract`
- a machine-readable sidecar `.hoi4skill/ai_context_contract.json` (`schema: hoi4skill.ai_context_contract.v1`, override path via `--context-contract-output`, omit with `--no-context-contract-sidecar`)
- `mod-knowledge` `markdown_summary`, dry-run plan, validation status, unknown facts, blocked-until-verified items, and local code excerpts
- `hoi4skill.edit_context_repair_insurance.v1` for narrow retries

Read `Write Gate` and `final_code_allowed_by_context` before writing script:
- `BLOCKED` or `VERIFY_FIRST` (`final_code_allowed_by_context = false`): run the listed verification commands first (`resolve-country-tag`, `mod-knowledge`, `plan-history-edit`, `--mod-path` / `--auto-mod-paths`).
- `READY_FOR_NARROW_WRITE`: write only inside `allowed_edit_surface`.

## 2. Intent Compilation (`compile-intent`)

Run `compile-intent` with `--game-root "<HOI4 root>" --strict-code-index --require-final-code` (or `--fail-on-draft` / `--no-draft`) for final intent compilation:
- Do not copy candidate code if `safety.final_code_allowed = false`, `patch_plan.can_apply = false`, `status = blocked`, or any `blockers` / `errors` array is non-empty.
- Follow `effect_strategies`:
  - `replace_national_spirit_with_swap_ideas` for replacing spirits
  - `create_national_spirit_definition` + `add_existing_or_generated_national_spirit` for user-requested spirits
  - `dynamic_modifier_scripted_effect_protocol` for variable-driven dynamic modifiers
- Never pass a `dynamic_modifier` ID to `add_ideas`, `remove_ideas`, `has_idea`, or `swap_ideas` (reported as `dynamic_modifier_misuse`).

## 3. Work-Package Authoring & Boundary Gate

- Start package authoring with:
  `hoi4skill run-work-package --mod-root "<mod>" --package <package_id> --request "<literal request>" --game-root "<HOI4>" --output-dir .hoi4skill/work_package_runs/<package_id>`
- Enforce actual working-tree boundaries via Git:
  `hoi4skill check-work-package-boundary --from-git --strict-names --fail-on-violation`
  Use `identify-work-packages --from-git` or `split-changed-work-packages --from-git` for automatic routing.

## 4. Automated Repair Bundle (`ai-repair-bundle` / `repair-failed-output`)

Use `ai-repair-bundle` for one-shot failed-generation diagnostics:

```text
hoi4skill ai-repair-bundle "<mod>" --game-root "<HOI4>" --edit-context .hoi4skill/edit_context.md \
  [--mod-path "<dep>"] [--logic-audit --changed-only --changed <path>] \
  [--loc-audit --changed-only --changed <path>] [--gfx-audit --changed-only --changed <path>] \
  [--error-log "<HOI4 logs/error.log>"] [--package <id> --from-git]
```

Use `repair-failed-output --input <report.json|error.log> --output failed_output.md` and `ai-repair-prompt --edit-context edit_context.md --repair-context ai_repair_context.json --failed-patch failed_output.md` for targeted patch retries. Never resolve `localisation_token_mapping` or `dynamic_modifier_misuse` errors by deleting user text or inventing fake keys.

## 5. Large-Mod Release Gate Contract

Before running `hoi4skill large-mod-release-gate --mod-root "<mod>" --output .hoi4skill/release_gate.json`, generate clean evidence in `.hoi4skill/`:
1. `prepare-edit-context` -> `.hoi4skill/ai_context_contract.json` (`write_gate_status=READY_FOR_NARROW_WRITE`, `strict_code_index=true`, `final_code_allowed_by_context=true`, non-empty `allowed_edit_surface` and `verification_steps`, empty `unknown_facts` / `blocked_until_verified`)
2. `check-text-alignment` -> `.hoi4skill/text_alignment.json` (`schema=hoi4skill.text_alignment.v1`, `ok=true`, `missing_count=0`)
3. `large-mod-dependency-graph` -> `.hoi4skill/dependency_graph.json`
4. `validate --game-root "<HOI4>" --strict-code-index` -> `.hoi4skill/validation.json` (`schema=hoi4skill.validation_report.v1`, `strict_code_index=true`, non-null `game_root`)
5. `analyze-error-log` (post-launch) -> `.hoi4skill/error_log_report.json`
6. `large-mod-merge-gate` -> `.hoi4skill/merge_gate.json`
7. `large-mod-playtest-gate` -> `.hoi4skill/playtest_gate.json` (must embed `validation_report` and `error_log_report`)
8. For dependency-backed submods (`dependencies` in `descriptor.mod`): `resolve-mod-dependencies` -> `.hoi4skill/mod_dependencies.json` (`status=resolved`) and `mod-knowledge` -> `.hoi4skill/mod_knowledge.json`

Release-blocking conditions (parsed structurally via `serde_json` across all nested fields):
- Missing required reports, malformed JSON (`empty`, non-object, `unclosed_delimiter`, `unterminated_string`, `invalid_syntax`, `trailing_content`), or mismatched `hoi4skill.*` schemas
- Stale dry-run `plan_*.json` files (`final_code_allowed=false`)
- Any `ok=false`, `can_apply=false`, `playtest_complete=false`, blocking `status` (`blocked`, `missing`, `ambiguous`, `unresolved`, `needs_repair`, `skipped`, `draft`, `needs_input`, `questions_required`, `repair_prompt_ready`, `needs_review`), positive error/warning/skip counts, or non-empty `questions` / `repair_items` / `skipped_assets` / `unknown_facts` / `blocked_until_verified` / `blockers` / `errors` / `warnings`
