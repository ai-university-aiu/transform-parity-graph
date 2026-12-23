// Import the JSON value type and macro - Purpose: Build the explanation as a tree
use serde_json::{json, Value};
// Import the check outcome - Purpose: Read findings and assertions
use crate::check_engine::CheckOutcome;
// Import the graph record - Purpose: Read nodes, edges, and waivers
use crate::data_model::TransformGraph;
// Import the error types - Purpose: Report an unknown finding with exit code two
use crate::error_model::{error_model_new, ErrorKind, ToolResult};

// Define a function called finding_explainer_explain with the graph, outcome, and finding identifier - Purpose: Show the chain of nodes, edges, and evidence behind one finding
pub fn finding_explainer_explain(graph: &TransformGraph, outcome: &CheckOutcome, finding_identifier: &str) -> ToolResult<Value> {
    // Find the finding and store in finding - Purpose: Fail clearly when the identifier is wrong
    let finding = outcome.findings.iter().find(|candidate| candidate.finding_identifier == finding_identifier).ok_or_else(|| error_model_new(ErrorKind::ManifestError, &format!("finding_identifier {} does not exist; run check to list the identifiers", finding_identifier)))?;
    // Collect the nodes involved and store in nodes - Purpose: Show the boxes
    let nodes: Vec<&crate::data_model::TransformNode> = graph.nodes.iter().filter(|node| finding.node_identifiers.contains(&node.node_identifier)).collect();
    // Collect the edges touching those nodes and store in edges - Purpose: Show the arrows
    let edges: Vec<&crate::data_model::ParityEdge> = graph.edges.iter().filter(|edge| finding.node_identifiers.contains(&edge.source_node_identifier) && finding.node_identifiers.contains(&edge.target_node_identifier)).collect();
    // Collect the assertions about those nodes and store in assertions - Purpose: Show the evidence
    let assertions: Vec<&crate::report_model::ParityAssertion> = outcome.assertions.iter().filter(|assertion| finding.node_identifiers.contains(&assertion.first_node_identifier) && finding.node_identifiers.contains(&assertion.second_node_identifier)).collect();
    // Collect the waivers about those nodes and store in waivers - Purpose: Show any permission involved
    let waivers: Vec<&crate::data_model::Waiver> = graph.waivers.iter().filter(|waiver| finding.node_identifiers.contains(&waiver.first_node_identifier) && finding.node_identifiers.contains(&waiver.second_node_identifier)).collect();
    // Return the explanation - Purpose: Hand back the chain
    Ok(json!({"finding": finding, "nodes": nodes, "edges": edges, "assertions": assertions, "waivers": waivers}))
}
