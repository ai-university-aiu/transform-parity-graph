// Import the JSON value type and macro - Purpose: Build the SARIF document as a tree
use serde_json::{json, Value};
// Import the graph record - Purpose: Find each node's manifest file and line
use crate::data_model::TransformGraph;
// Import the report records - Purpose: Read findings
use crate::report_model::{report_model_rule_name, Finding, Severity};

// Define a function called sarif_writer_level with parameter severity - Purpose: Map a severity to the SARIF level word
fn sarif_writer_level(severity: Severity) -> &'static str {
    // Conditional block: Match the severity - Purpose: Use the three SARIF levels
    match severity {
        // Map error to error - Purpose: Fail the code review annotation
        Severity::Error => "error",
        // Map warning to warning - Purpose: Show a caution
        Severity::Warning => "warning",
        // Map note to note - Purpose: Show information only
        Severity::Note => "note",
    }
}

// Define a function called sarif_writer_result with a finding and the graph - Purpose: Turn one finding into a SARIF result located at the manifest file and line
fn sarif_writer_result(finding: &Finding, graph: &TransformGraph) -> Value {
    // Find the first node of the finding in the graph and store in node - Purpose: Use its manifest location
    let node = finding.node_identifiers.first().and_then(|name| graph.nodes.iter().find(|candidate| &candidate.node_identifier == name));
    // Read the file location and store in uri - Purpose: Name the manifest file
    let uri: String = node.map(|found| found.source_location.file_location.clone()).filter(|text| !text.is_empty()).unwrap_or_else(|| "manifest".to_string());
    // Read the line and store in line - Purpose: SARIF lines start at one
    let line: u64 = node.map(|found| found.source_location.line_number).unwrap_or(0).max(1);
    // Return the result object - Purpose: Hand back the annotation
    json!({"ruleId": report_model_rule_name(finding.rule), "level": sarif_writer_level(finding.severity), "message": {"text": finding.message}, "locations": [{"physicalLocation": {"artifactLocation": {"uri": uri}, "region": {"startLine": line}}}]})
}

// Define a function called sarif_writer_write with the findings and the graph - Purpose: Write a SARIF 2.1.0 document with one result per finding
pub fn sarif_writer_write(findings: &[Finding], graph: &TransformGraph) -> Value {
    // Collect the distinct rule names and store in rules - Purpose: Declare each rule once
    let rules: std::collections::BTreeSet<String> = findings.iter().map(|finding| report_model_rule_name(finding.rule)).collect();
    // Return the document - Purpose: Hand back the SARIF tree
    json!({"$schema": "https://json.schemastore.org/sarif-2.1.0.json", "version": "2.1.0", "runs": [{"tool": {"driver": {"name": "transform_parity_graph", "version": env!("CARGO_PKG_VERSION"), "rules": rules.iter().map(|name| json!({"id": name})).collect::<Vec<Value>>()}}, "results": findings.iter().map(|finding| sarif_writer_result(finding, graph)).collect::<Vec<Value>>()}]})
}
