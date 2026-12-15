//! Concise human-facing CLI usage reference.

#[allow(unused_imports)]
use crate::*;

pub(crate) fn print_usage() {
    println!(
        r#"hoi4skill {} — Chinese-first HOI4 mod authoring, indexing, and strict validation CLI

Core Commands (run `hoi4skill <cmd> --help` for details):
  doctor       Check skill install copies safely (read-only unless --fix)
  scaffold     Create a minimal descriptor-only mod skeleton
  index        Build local HOI4 / dependency index or inspect mod knowledge
  query        Search indexed symbols (--symbol) or local Clausewitz library
  schema       Print the typed JSON Authoring IR schema and example
  apply-ir     Validate and compile typed JSON Authoring IR into HOI4 files
  context      Prepare pre-edit context, scope contract, and game evidence
  focus        Parse or apply plain-text or Excel (.xlsx) focus layouts
  loc          Translate, glossary-check, or audit localisation files
  gfx          Register GFX sprites (--rename), preview DDS/TGA/PNG, or audit
  validate     Run syntax, BOM, VFS shadowing, text-alignment, and strict checks
  repair       Build repair bundle/context or analyze HOI4 runtime error.log

Common Workflow:
  1. hoi4skill detect-hoi4-path
  2. hoi4skill resolve-country-tag --text "<request>" --game-root "<HOI4>"
  3. hoi4skill context --input req.txt --mod-root "<mod>" --tag TAG --prefix pfx --game-root "<HOI4>" --output edit_context.md
  4. hoi4skill schema --output ir_schema.json
  5. hoi4skill apply-ir --input mod_ir.json --mod-root "<mod>" --game-root "<HOI4>" --strict-code-index
  6. hoi4skill validate "<mod>" --game-root "<HOI4>" --strict-code-index --text-source req.txt

Legacy subcommands (run-workflow, parse-focus-excel, apply-focus-layout, translate-localisation, etc.)
remain available directly. Pass --help-all to list every legacy route.
This binary has no Python or PowerShell dependency.
"#,
        env!("CARGO_PKG_VERSION")
    );
}

pub(crate) fn print_full_legacy_usage() {
    print_usage();
    println!(
        r#"Legacy Direct Routes:
  detect-hoi4-path, resolve-country-tag, mod-knowledge, resolve-mod-dependencies
  build-game-index, code-catalog, check-code-symbol, documentation-catalog
  build-clausewitz-library, query-clausewitz-library, clausewitz-reference
  prepare-edit-context, run-workflow, generate-mod, author-compiler-plan
  parse-focus-layout, render-focus-code, apply-focus-layout, apply-focus-intent
  parse-focus-excel, apply-focus-excel
  parse-feature-cards, apply-feature-cards, parse-event-cards, apply-event-cards
  compile-intent, author-intent-plan, apply-intent-patch-plan
  icon-preview, register-gfx-icons, register-gui-asset, asset-import-plan, flag-image-import
  translate-localisation, localisation-glossary, country-localisation-template
  localisation-token-report, localisation-token-check, check-text-alignment
  validate, validate-repair-context, ai-repair-bundle, repair-failed-output, ai-repair-prompt
  logic-audit, loc-audit, gfx-audit, analyze-error-log, export-mod
"#
    );
}
