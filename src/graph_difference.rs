// Import the data records - Purpose: Compare nodes
use crate::data_model::{TransformGraph, TransformNode};
// Import the report records - Purpose: Build the difference report
use crate::report_model::{ChangedNode, DifferenceReport, Finding, Severity};

// Define a function called graph_difference_changed_fields with two nodes - Purpose: List the names of the fields whose values differ
pub fn graph_difference_changed_fields(base: &TransformNode, head: &TransformNode) -> Vec<String> {
    // Convert both nodes to JSON and store in pair - Purpose: Compare field by field without a long list of names
    let pair: (serde_json::Value, serde_json::Value) = (serde_json::to_value(base).unwrap_or_default(), serde_json::to_value(head).unwrap_or_default());
    // Collect the field names of both nodes and store in names - Purpose: Cover fields present on only one side
    let names: std::collections::BTreeSet<String> = [&pair.0, &pair.1].iter().filter_map(|value| value.as_object()).flat_map(|map| map.keys().cloned()).collect();
    // Return the names whose values differ, ignoring where the node was declared - Purpose: Report only real changes, since moving a node to another line changes nothing about its behavior
    names.into_iter().filter(|name| name != "source_location" && pair.0.get(name) != pair.1.get(name)).collect()
}

// Define a function called graph_difference_compare with two graphs, their digests, and their findings - Purpose: Report added, removed, and changed nodes and any regression
pub fn graph_difference_compare(base: &TransformGraph, head: &TransformGraph, digests: (&str, &str), findings: (&[Finding], &[Finding])) -> DifferenceReport {
    // Collect the base node identifiers and store in base_names - Purpose: Know which nodes the base has
    let base_names: std::collections::BTreeSet<&str> = base.nodes.iter().map(|node| node.node_identifier.as_str()).collect();
    // Collect the head node identifiers and store in head_names - Purpose: Know which nodes the head has
    let head_names: std::collections::BTreeSet<&str> = head.nodes.iter().map(|node| node.node_identifier.as_str()).collect();
    // Collect the changed nodes and store in changed_nodes - Purpose: Compare nodes present on both sides
    let mut changed_nodes: Vec<ChangedNode> = head.nodes.iter().filter_map(|head_node| base.nodes.iter().find(|base_node| base_node.node_identifier == head_node.node_identifier).map(|base_node| ChangedNode { node_identifier: head_node.node_identifier.clone(), changed_fields: graph_difference_changed_fields(base_node, head_node) })).filter(|changed| !changed.changed_fields.is_empty()).collect();
    // Sort the changed nodes - Purpose: Give one stable order
    changed_nodes.sort_by(|left, right| left.node_identifier.cmp(&right.node_identifier));
    // Collect the findings only the head has and store in new_findings - Purpose: Show what the change introduced
    let new_findings: Vec<Finding> = findings.1.iter().filter(|finding| !findings.0.iter().any(|old| old.finding_identifier == finding.finding_identifier)).cloned().collect();
    // Collect the findings only the base has and store in resolved_findings - Purpose: Show what the change fixed
    let resolved_findings: Vec<Finding> = findings.0.iter().filter(|finding| !findings.1.iter().any(|new| new.finding_identifier == finding.finding_identifier)).cloned().collect();
    // Decide the regression flag and store in regression - Purpose: A new error finding is a regression
    let regression: bool = new_findings.iter().any(|finding| finding.severity == Severity::Error);
    // Return the report - Purpose: Hand back the difference
    DifferenceReport { schema_version: "1.0.0".to_string(), base_digest: digests.0.to_string(), head_digest: digests.1.to_string(), added_nodes: head_names.difference(&base_names).map(|name| name.to_string()).collect(), removed_nodes: base_names.difference(&head_names).map(|name| name.to_string()).collect(), changed_nodes, new_findings, resolved_findings, regression }
}
