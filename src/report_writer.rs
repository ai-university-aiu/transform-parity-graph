// Import the data records - Purpose: Read the graph to draw it
use crate::data_model::{Relation, TransformGraph};
// Import the report records - Purpose: Write reports as text
use crate::report_model::{AssertionStatus, CheckReport, DifferenceReport, Verdict};

// Define a function called report_writer_escape with parameter text - Purpose: Make text safe inside a quoted DOT string
fn report_writer_escape(text: &str) -> String {
    // Return the text with backslashes and quotes escaped - Purpose: Keep the DOT file valid for any node name
    text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

// Define a function called report_writer_name_of with a serializable value - Purpose: Write an enum as its snake_case name
fn report_writer_name_of<T: serde::Serialize>(value: &T) -> String {
    // Return the JSON text without quotes - Purpose: Reuse the serde names
    serde_json::to_value(value).ok().and_then(|text| text.as_str().map(String::from)).unwrap_or_default()
}

// Define a function called report_writer_edge_is_verified with the graph and an edge - Purpose: Decide whether an edge is drawn solid because evidence supports it
fn report_writer_edge_is_verified(graph: &TransformGraph, source: &str, target: &str, verified: bool, relation: Relation) -> bool {
    // Conditional block: If the edge itself is verified, then it is solid - Purpose: Respect the stored flag
    if verified {
        // Return true - Purpose: Draw solid
        return true;
    }
    // Return true when a passing assertion covers the two ends of a duplicate edge - Purpose: A shadow pass is evidence too
    relation == Relation::DuplicatesFeature && graph.assertions.iter().any(|assertion| assertion.status == AssertionStatus::Pass && ((assertion.first_node_identifier == source && assertion.second_node_identifier == target) || (assertion.first_node_identifier == target && assertion.second_node_identifier == source)))
}

// Define a function called report_writer_to_dot with parameter graph - Purpose: Draw the graph in DOT with verified edges solid and unverified edges dashed
pub fn report_writer_to_dot(graph: &TransformGraph) -> String {
    // Create the output text and store in dot - Purpose: Build the file line by line
    let mut dot: String = format!("digraph \"{}\" {{\n  rankdir=LR;\n", report_writer_escape(&graph.pipeline_name));
    // Sort the nodes by identifier and store in nodes - Purpose: Give one stable order
    let mut nodes = graph.nodes.iter().collect::<Vec<_>>();
    // Sort in place - Purpose: Apply the order
    nodes.sort_by(|left, right| left.node_identifier.cmp(&right.node_identifier));
    // Loop block: For each node, perform the following operations - Purpose: Draw every box
    for node in nodes {
        // Add the node line - Purpose: Show identifier, tier, and owner
        dot.push_str(&format!("  \"{}\" [label=\"{}\\n{}\\n{}\"];\n", report_writer_escape(&node.node_identifier), report_writer_escape(&node.node_identifier), report_writer_name_of(&node.tier), report_writer_escape(&node.owner)));
    }
    // Sort the edges by identifier and store in edges - Purpose: Give one stable order
    let mut edges = graph.edges.iter().collect::<Vec<_>>();
    // Sort in place - Purpose: Apply the order
    edges.sort_by(|left, right| left.edge_identifier.cmp(&right.edge_identifier));
    // Loop block: For each edge, perform the following operations - Purpose: Draw every arrow
    for edge in edges {
        // Choose the style and store in style - Purpose: Solid when verified and dashed otherwise
        let style: &str = if report_writer_edge_is_verified(graph, &edge.source_node_identifier, &edge.target_node_identifier, edge.verified, edge.relation) { "solid" } else { "dashed" };
        // Add the edge line - Purpose: Show relation and style
        dot.push_str(&format!("  \"{}\" -> \"{}\" [label=\"{}\", style={}];\n", report_writer_escape(&edge.source_node_identifier), report_writer_escape(&edge.target_node_identifier), report_writer_name_of(&edge.relation), style));
    }
    // Close the graph - Purpose: Finish the DOT file
    dot.push_str("}\n");
    // Return the text - Purpose: Hand back the drawing
    dot
}

// Define a function called report_writer_to_markdown with parameter difference - Purpose: Write a short pull request summary of a difference report
pub fn report_writer_to_markdown(difference: &DifferenceReport) -> String {
    // Create the output text and store in text - Purpose: Build the summary line by line
    let mut text: String = String::from("## Transform Parity Graph difference\n\n");
    // Add the regression line - Purpose: Give the answer first
    text.push_str(&format!("Regression: {}\n\n", if difference.regression { "yes" } else { "no" }));
    // Add the node lines - Purpose: Show what changed
    text.push_str(&format!("- Added nodes: {}\n- Removed nodes: {}\n- Changed nodes: {}\n\n", difference.added_nodes.join(", "), difference.removed_nodes.join(", "), difference.changed_nodes.iter().map(|changed| format!("{} ({})", changed.node_identifier, changed.changed_fields.join(", "))).collect::<Vec<String>>().join("; ")));
    // Loop block: For each new finding, perform the following operations - Purpose: List what the change introduced
    for finding in &difference.new_findings {
        // Add the finding line - Purpose: Show severity, rule, and message
        text.push_str(&format!("- New {}: {} - {}\n", report_writer_name_of(&finding.severity), report_writer_name_of(&finding.rule), finding.message));
    }
    // Loop block: For each resolved finding, perform the following operations - Purpose: List what the change fixed
    for finding in &difference.resolved_findings {
        // Add the finding line - Purpose: Show what was resolved
        text.push_str(&format!("- Resolved: {} - {}\n", report_writer_name_of(&finding.rule), finding.finding_identifier));
    }
    // Return the text - Purpose: Hand back the summary
    text
}

// Define a function called report_writer_to_text with parameter report - Purpose: Write a short human summary of a check report
pub fn report_writer_to_text(report: &CheckReport) -> String {
    // Create the first line and store in text - Purpose: Give the verdict first
    let mut text: String = format!("verdict: {}\nerrors: {}, warnings: {}, notes: {}\n", if report.verdict == Verdict::Pass { "pass" } else { "fail" }, report.counts.error_count, report.counts.warning_count, report.counts.note_count);
    // Loop block: For each finding, perform the following operations - Purpose: List every finding
    for finding in &report.findings {
        // Add the finding line - Purpose: Show severity, identifier, and message
        text.push_str(&format!("{} {}: {}\n", report_writer_name_of(&finding.severity), finding.finding_identifier, finding.message));
    }
    // Return the text - Purpose: Hand back the summary
    text
}
