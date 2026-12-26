//! Query construction shared by package repair and AI output review.
use super::*;

pub fn work_package_run_repair_queries(
    package: &WorkPackage,
    steps: &[WorkPackageRunStep],
    error: &str,
    request: Option<&str>,
    inputs: impl IntoIterator<Item = String>,
) -> Vec<String> {
    let mut queries = Vec::new();
    push_work_package_repair_query(&mut queries, &package.title);
    push_work_package_repair_query(&mut queries, error);
    if let Some(request) = request {
        push_work_package_repair_query(&mut queries, request);
    }
    for step in steps {
        push_work_package_repair_query(&mut queries, &step.name);
        push_work_package_repair_query(&mut queries, &step.command);
        if let Some(error) = &step.error {
            push_work_package_repair_query(&mut queries, error);
        }
    }
    for text in inputs {
        for line in text.lines() {
            push_work_package_repair_query(&mut queries, line);
        }
    }
    queries.truncate(40);
    queries
}

pub fn plan_ai_output_insurance_queries(
    package: &WorkPackage,
    source: &str,
    request: Option<&str>,
) -> Vec<String> {
    let mut queries = Vec::new();
    push_work_package_repair_query(&mut queries, &package.title);
    if let Some(request) = request {
        push_work_package_repair_query(&mut queries, request);
    }
    let analysis = analyze_large_mod_ai_output_insurance_source(source);
    if analysis.direct_clausewitz_code {
        push_work_package_repair_query(&mut queries, "compile-intent strict-code-index");
        push_work_package_repair_query(&mut queries, "structured work package inputs");
    }
    if analysis.dynamic_modifier_as_national_spirit {
        push_work_package_repair_query(&mut queries, "dynamic modifier scripted_effect protocol");
        push_work_package_repair_query(&mut queries, "custom_effect_tooltip set_temp_variable");
        push_work_package_repair_query(&mut queries, "add_dynamic_modifier dynamic_modifier");
    }
    if ai_output_mentions_localisation_placeholder_or_icon(source) {
        push_work_package_repair_query(&mut queries, "localisation placeholders icon spriteType");
        push_work_package_repair_query(&mut queries, "author-placeholder-plan localisation");
    }
    for line in source.lines() {
        for query in ai_output_insurance_error_queries(line) {
            push_work_package_repair_query(&mut queries, &query);
        }
        push_work_package_repair_query(&mut queries, line);
        for token in ai_output_insurance_code_tokens(line) {
            push_work_package_repair_query(&mut queries, &token);
        }
    }
    queries.truncate(60);
    queries
}
