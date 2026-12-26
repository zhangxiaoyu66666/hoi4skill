//! Shared focus fields with each importer's original coordinate contract.
use super::*;
use serde::Serialize;

#[cfg(feature = "cli-workflows")]
#[derive(Serialize)]
struct ScopeMinimums {
    events: Option<usize>,
    national_spirits: Option<usize>,
}

#[cfg(feature = "cli-workflows")]
pub fn requirement_scope_contract_json(scope: &RequirementScopeContract) -> String {
    #[derive(Serialize)]
    struct Scope<'a> {
        minimal_modification: bool,
        authorized_systems: &'a [String],
        minimums: ScopeMinimums,
        planned_files: &'a [String],
        forbidden_without_explicit_request: &'a [String],
        rules: &'a [String],
    }

    json::report_json(&Scope {
        minimal_modification: true,
        authorized_systems: &scope.authorized_systems,
        minimums: ScopeMinimums {
            events: scope.minimum_events,
            national_spirits: scope.minimum_ideas,
        },
        planned_files: &scope.planned_files,
        forbidden_without_explicit_request: &scope.forbidden_without_explicit_request,
        rules: &scope.rules,
    })
}

#[derive(Serialize)]
struct Safety<'a> {
    status: &'static str,
    final_code_allowed: bool,
    blockers: &'a [String],
}

impl<'a> Safety<'a> {
    fn new(blockers: &'a [String]) -> Self {
        Self {
            status: if blockers.is_empty() {
                "verified_shape"
            } else {
                "blocked"
            },
            final_code_allowed: blockers.is_empty(),
            blockers,
        }
    }
}

#[cfg(feature = "cli-workflows")]
pub fn focus_layout_safety_json(layout: &FocusLayout) -> String {
    focus_safety_json_from_blockers(&focus_node_safety_blockers_for_layout(layout))
}

#[cfg(feature = "cli-workflows")]
pub fn focus_node_safety_json(focus: &FocusNode) -> String {
    focus_safety_json_from_blockers(&focus_node_safety_blockers(focus))
}

#[cfg(feature = "cli-workflows")]
pub fn focus_safety_json_from_blockers(blockers: &[String]) -> String {
    json::report_json(&Safety::new(blockers))
}

#[derive(Serialize)]
struct Node<'a> {
    title: &'a str,
    id: &'a str,
    icon: Option<&'a str>,
    x: i32,
    y: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    worksheet_x: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    worksheet_y: Option<i32>,
    relative_position_id: Option<&'a str>,
    #[serde(flatten)]
    position: Position,
    prerequisite: &'a [String],
    mutually_exclusive: &'a [String],
    completion_reward: &'a [String],
    safety: Safety<'a>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Position {
    Text {
        row: usize,
        column: usize,
    },
    #[cfg(feature = "excel")]
    Excel {
        relative_x: Option<i32>,
        relative_y: Option<i32>,
    },
}

#[derive(Serialize)]
struct Mutual<'a> {
    left: &'a str,
    right: &'a str,
    row: usize,
}

#[derive(Serialize)]
struct Row<'a> {
    y: usize,
    tokens: &'a [String],
    focuses: &'a [String],
}

#[derive(Serialize)]
struct Layout<'a> {
    schema: &'static str,
    #[cfg(feature = "excel")]
    #[serde(flatten)]
    workbook: Option<Workbook<'a>>,
    tag: &'a str,
    prefix: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    focus_blocking_safety_count: Option<usize>,
    tree_id: &'a str,
    safety: Safety<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rows: Option<Vec<Row<'a>>>,
    focuses: Vec<Node<'a>>,
    mutually_exclusive: Vec<Mutual<'a>>,
    #[cfg(feature = "excel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    focus_tree: Option<String>,
}

#[cfg(feature = "excel")]
#[derive(Serialize)]
struct Workbook<'a> {
    source: std::borrow::Cow<'a, str>,
    sheet: Option<&'a str>,
}

pub fn focus_layout_json(layout: &FocusLayout, tag: &str, prefix: &str) -> String {
    render(layout, tag, prefix, None)
}

#[cfg(feature = "excel")]
pub fn focus_excel_layout_json(
    layout: &FocusLayout,
    input: &Path,
    sheet: Option<&str>,
    tag: &str,
    prefix: &str,
) -> String {
    render(layout, tag, prefix, Some((input, sheet)))
}

fn render(
    layout: &FocusLayout,
    tag: &str,
    prefix: &str,
    workbook: Option<(&Path, Option<&str>)>,
) -> String {
    let text = workbook.is_none();
    let mut blockers = Vec::new();
    let mut ranges = Vec::with_capacity(layout.focuses.len());
    for node in &layout.focuses {
        let first = blockers.len();
        blockers.extend(focus_node_safety_blockers(node));
        ranges.push(first..blockers.len());
    }
    let focuses = layout
        .focuses
        .iter()
        .zip(ranges)
        .map(|(node, range)| {
            let position = match workbook {
                #[cfg(feature = "excel")]
                Some(_) => Position::Excel {
                    relative_x: node.relative_x,
                    relative_y: node.relative_y,
                },
                _ => Position::Text {
                    row: node.row,
                    column: node.column,
                },
            };
            Node {
                title: &node.title,
                id: &node.id,
                icon: node.icon.as_deref(),
                x: if text {
                    node.relative_x.unwrap_or(node.x)
                } else {
                    node.x
                },
                y: if text {
                    node.relative_y.unwrap_or(node.y)
                } else {
                    node.y
                },
                worksheet_x: text.then_some(node.x),
                worksheet_y: text.then_some(node.y),
                relative_position_id: node.relative_position_id.as_deref(),
                position,
                prerequisite: &node.prerequisite,
                mutually_exclusive: &node.mutually_exclusive,
                completion_reward: &node.completion_reward,
                safety: Safety::new(&blockers[range]),
            }
        })
        .collect();
    json::report_json(&Layout {
        schema: if text {
            "hoi4skill.focus_layout.v1"
        } else {
            "hoi4skill.focus_excel.v1"
        },
        #[cfg(feature = "excel")]
        workbook: workbook.map(|(input, sheet)| Workbook {
            source: input.to_string_lossy(),
            sheet,
        }),
        tag,
        prefix,
        focus_blocking_safety_count: text.then_some(blockers.len()),
        tree_id: &layout.tree_id,
        safety: Safety::new(&blockers),
        rows: text.then(|| {
            layout
                .rows
                .iter()
                .map(|r| Row {
                    y: r.y,
                    tokens: &r.tokens,
                    focuses: &r.focus_ids,
                })
                .collect()
        }),
        focuses,
        mutually_exclusive: layout
            .mutuals
            .iter()
            .map(|(left, right, row)| Mutual {
                left,
                right,
                row: *row,
            })
            .collect(),
        #[cfg(feature = "excel")]
        focus_tree: (!text).then(|| render_focus_tree(layout, tag)),
    })
}
