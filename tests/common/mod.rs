// Allow helpers that some test files do not use - Purpose: Keep the build free of warnings when a file uses only part of the helpers
#![allow(dead_code)]
// Import the shared records - Purpose: Build graphs and nodes for tests
use serde_json::{json, Value};
// Import the cell types - Purpose: Build sample tables
use std::collections::BTreeMap;
// Import the library pieces used by the helpers - Purpose: Fill hashes and implement the output boundary
use transform_parity_graph::canonical_form::canonical_form_compute_specification_hash;
// Import the data records - Purpose: Name the types the helpers return
use transform_parity_graph::data_model::{TransformGraph, TransformNode};
// Import the output sink trait - Purpose: Capture printed text in tests
use transform_parity_graph::observability::OutputSink;
// Import the sample types - Purpose: Build sample tables
use transform_parity_graph::sample_reader::{SampleTable, SampleValue};

// Derive a default value for the sink - Purpose: Let tests start from an empty capture
#[derive(Default)]
// Define a record called CaptureSink - Purpose: Record everything the program prints so tests can read it
pub struct CaptureSink {
    // Declare the standard output text - Purpose: Hold printed results
    pub standard: String,
    // Declare the error lines - Purpose: Hold printed messages
    pub errors: Vec<String>,
}

// Implement OutputSink for CaptureSink - Purpose: Let the program print into the capture
impl OutputSink for CaptureSink {
    // Define the results method - Purpose: Append printed results
    fn write_standard(&mut self, text: &str) {
        // Append the text - Purpose: Keep every printed result
        self.standard.push_str(text);
    }
    // Define the message method - Purpose: Append printed messages
    fn write_error(&mut self, text: &str) {
        // Append the line - Purpose: Keep every printed message
        self.errors.push(text.to_string());
    }
}

// Define a function called common_node with a JSON description - Purpose: Build a node from JSON and fill its fingerprint
pub fn common_node(description: Value) -> TransformNode {
    // Convert the JSON into a node and store in node - Purpose: Use the real record type
    let mut node: TransformNode = serde_json::from_value(description).expect("test node description is valid");
    // Fill the specification hash - Purpose: Make the node look like a built one
    node.specification_hash = canonical_form_compute_specification_hash(&node);
    // Return the node - Purpose: Hand it to the test
    node
}

// Define a function called common_scaler with identifier, tier, and divisor - Purpose: Build a z-score node that writes income_scaled
pub fn common_scaler(identifier: &str, tier: &str, divisor: &str) -> TransformNode {
    // Return a node built from JSON - Purpose: Reuse the one standard recipe
    common_node(json!({"node_identifier": identifier, "owner": format!("{}_owner", identifier), "tier": tier, "inputs": [{"canonical_identifier": "income", "data_type": "float64"}], "outputs": [{"canonical_identifier": "income_scaled", "data_type": "float64"}], "operation_graph": [{"step_identifier": "income_scaled", "operation_type": "scale_to_z_score", "input_references": ["income"], "parameters": {"divisor": divisor}}]}))
}

// Define a function called common_graph with nodes, edges, and waivers - Purpose: Build a graph value for tests
pub fn common_graph(nodes: Vec<TransformNode>, edges: Value, waivers: Value) -> TransformGraph {
    // Convert JSON into a graph and return it - Purpose: Use the real record type
    serde_json::from_value(json!({"schema_version": "1.0.0", "tool_version": "0.1.0", "manifest_digest": "test", "nodes": nodes, "edges": edges, "waivers": waivers, "canonical_outputs": [{"canonical_identifier": "income_scaled", "data_type": "float64"}]})).expect("test graph is valid")
}

// Define a function called common_table with named number columns - Purpose: Build a sample table from plain numbers
pub fn common_table(columns: &[(&str, Vec<f64>)]) -> SampleTable {
    // Create the column map and store in map - Purpose: Convert each list of numbers into sample values
    let map: BTreeMap<String, Vec<SampleValue>> = columns.iter().map(|(name, numbers)| (name.to_string(), numbers.iter().map(|number| SampleValue::Number(*number)).collect())).collect();
    // Return the table - Purpose: Hand it to the test
    SampleTable { row_count: columns.first().map(|(_, numbers)| numbers.len()).unwrap_or(0), columns: map }
}

// Define a function called common_income_table with a row count - Purpose: Build a deterministic income column with a spread of values
pub fn common_income_table(rows: usize) -> SampleTable {
    // Build the numbers and store in numbers - Purpose: Use a simple repeatable formula
    let numbers: Vec<f64> = (0..rows).map(|row| 1000.0 + ((row * 37) % 101) as f64 * 13.5).collect();
    // Return the table - Purpose: Hand it to the test
    common_table(&[("income", numbers)])
}
