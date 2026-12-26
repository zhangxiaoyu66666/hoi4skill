use super::*;

#[cfg(feature = "cli-workflows")]
pub fn mod_index_json(
    resolved: &ModRootResolution,
    index: &ModIndex,
    max_symbols: usize,
) -> String {
    let returned = index.symbols.len().min(max_symbols);
    let mut by_kind = BTreeMap::<String, i64>::new();
    for symbol in &index.symbols {
        *by_kind.entry(symbol.kind.clone()).or_default() += 1;
    }
    json::report_object! {
        "schema" => "hoi4skill.mod_index.v1",
        "mod_root" => resolved.root.to_string_lossy(),
        "input" => resolved.input.to_string_lossy(),
        "input_kind" => resolved.input_kind,
        "files_total" => index.files_total,
        "symbols_total" => index.symbols.len(),
        "symbols_returned" => returned,
        "symbols_truncated" => index.symbols.len() > max_symbols,
        "localisation_keys_total" => index.localisation_keys_total,
        "sprite_total" => index.sprite_total,
        "by_kind" => by_kind,
        "symbols" => &index.symbols[..returned],
    }
}

#[cfg(feature = "cli-workflows")]
pub fn query_symbol_json(
    resolved: &ModRootResolution,
    query: &str,
    kind_filter: Option<&str>,
    contains: bool,
    index: &ModIndex,
    results: &[&ModSymbol],
) -> String {
    let mut by_kind = BTreeMap::<String, i64>::new();
    for symbol in results {
        *by_kind.entry(symbol.kind.clone()).or_default() += 1;
    }
    json::report_object! {
        "schema" => "hoi4skill.query_symbol.v1",
        "mod_root" => resolved.root.to_string_lossy(),
        "input" => resolved.input.to_string_lossy(),
        "input_kind" => resolved.input_kind,
        "query" => query,
        "kind_filter" => kind_filter,
        "contains" => contains,
        "matches" => results.len(),
        "indexed_symbols_total" => index.symbols.len(),
        "by_kind" => by_kind,
        "definitions" => results,
    }
}

pub fn impact_report_json(resolved: &ModRootResolution, report: &ImpactReport<'_>) -> String {
    json::report_object! {
        "schema" => "hoi4skill.impact.v1",
        "mod_root" => resolved.root.to_string_lossy(),
        "input" => resolved.input.to_string_lossy(),
        "input_kind" => resolved.input_kind,
        "query_symbol" => report.query_symbol,
        "changed_file" => report.changed_file,
        "seed_symbol_count" => report.seed_symbols.len(),
        "related_symbol_count" => report.related_symbols.len(),
        "reference_count" => report.references.len(),
        "affected_files" => report.affected_files,
        "seed_symbols" => report.seed_symbols,
        "related_symbols" => report.related_symbols,
        "references" => report.references,
        "validation_steps" => report.validation_steps,
    }
}

#[cfg(feature = "cli-workflows")]
pub fn reserve_id_json(resolved: &ModRootResolution, reservation: &IdReservation) -> String {
    json::report_object! {
        "schema" => "hoi4skill.reserve_id.v1",
        "mod_root" => resolved.root.to_string_lossy(),
        "input" => resolved.input.to_string_lossy(),
        "input_kind" => resolved.input_kind,
        "kind" => reservation.kind,
        "namespace" => reservation.namespace,
        "prefix" => reservation.prefix,
        "count" => reservation.count,
        "ids" => reservation.ids,
        "collisions_skipped" => reservation.collisions_skipped,
        "existing_event_max" => reservation.existing_event_max,
        "notes" => reservation.notes,
    }
}

#[cfg(feature = "cli-workflows")]
pub fn namespace_check_json(
    resolved: &ModRootResolution,
    namespace_filter: Option<&str>,
    report: &NamespaceCheckReport,
) -> String {
    json::report_object! {
        "schema" => "hoi4skill.namespace_check.v1",
        "mod_root" => resolved.root.to_string_lossy(),
        "input" => resolved.input.to_string_lossy(),
        "input_kind" => resolved.input_kind,
        "namespace_filter" => namespace_filter,
        "ok" => report.ok,
        "namespace_count" => report.namespaces.len(),
        "duplicate_event_id_count" => report.duplicate_event_ids.len(),
        "warning_count" => report.warnings.len(),
        "namespaces" => report.namespaces,
        "duplicate_event_ids" => report.duplicate_event_ids,
        "warnings" => report.warnings,
        "suggested_commands" => report.suggested_commands,
    }
}
