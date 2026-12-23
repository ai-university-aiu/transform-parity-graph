// Import the ordered map type - Purpose: Hold evaluated columns by name
use std::collections::BTreeMap;
// Import the node record - Purpose: Read each node's recipe
use crate::data_model::TransformNode;
// Import the catalog check - Purpose: Find operations that cannot be computed
use crate::operation_catalog::{operation_catalog_defaults, operation_catalog_has_numeric_evaluation};
// Import the numeric evaluator - Purpose: Compute each step
use crate::operation_numeric::{operation_numeric_evaluate_step, Column};
// Import the sample table - Purpose: Read the input columns
use crate::sample_reader::SampleTable;

// Define a function called node_evaluation_unsupported_types with parameter node - Purpose: List the operation types of a node that shadow evaluation cannot compute
pub fn node_evaluation_unsupported_types(node: &TransformNode) -> Vec<String> {
    // Collect the types that have no numeric evaluation and store in types - Purpose: Find the static-only operations
    let mut types: Vec<String> = node.operation_graph.iter().filter(|step| !operation_catalog_has_numeric_evaluation(&step.operation_type)).map(|step| step.operation_type.clone()).collect();
    // Sort the types - Purpose: Give one stable order
    types.sort();
    // Remove repeated types - Purpose: List each type once
    types.dedup();
    // Return the types - Purpose: Hand back the list
    types
}

// Define a function called node_evaluation_find_column with the computed map, table, and name - Purpose: Find a step result or an input column by name
fn node_evaluation_find_column(computed: &BTreeMap<String, Column>, table: &SampleTable, name: &str) -> Result<Column, String> {
    // Return the computed step result when one has that name - Purpose: Later steps may read earlier steps
    if let Some(column) = computed.get(name) {
        // Return a copy of the step result - Purpose: Give the step its own input
        return Ok(column.clone());
    }
    // Return the sample column or an error naming the missing column - Purpose: Tell the user which column the sample lacks
    table.columns.get(name).cloned().ok_or_else(|| format!("sample data has no column named {}", name))
}

// Define a function called node_evaluation_evaluate with the node and the sample table - Purpose: Run every step of a node on whole columns and return its outputs by canonical identifier
pub fn node_evaluation_evaluate(node: &TransformNode, table: &SampleTable) -> Result<BTreeMap<String, Column>, String> {
    // Create an empty map called computed - Purpose: Hold the result of each step by step identifier
    let mut computed: BTreeMap<String, Column> = BTreeMap::new();
    // Loop block: For each step of the node in order, perform the following operations - Purpose: Evaluate the recipe from first step to last
    for step in &node.operation_graph {
        // Gather the input columns and store in inputs - Purpose: Resolve every reference
        let inputs: Vec<Column> = step.input_references.iter().map(|name| node_evaluation_find_column(&computed, table, name)).collect::<Result<Vec<Column>, String>>()?;
        // Merge the defaults under the given parameters and store in parameters - Purpose: Evaluate with defaults written out
        let mut parameters = operation_catalog_defaults(&step.operation_type);
        // Add the given parameters over the defaults - Purpose: Let the recipe override defaults
        parameters.extend(step.parameters.clone());
        // Evaluate the step and store in result - Purpose: Compute the numbers
        let result: Column = operation_numeric_evaluate_step(&step.operation_type, &parameters, &inputs).map_err(|problem| format!("step {} of node {}: {}", step.step_identifier, node.node_identifier, problem))?;
        // Store the result under the step identifier - Purpose: Let later steps read it
        computed.insert(step.step_identifier.clone(), result);
    }
    // Return the outputs by canonical identifier - Purpose: Hand back what the node writes
    node_evaluation_collect_outputs(node, &computed)
}

// Define a function called node_evaluation_output_step with the node and an output name - Purpose: Choose which step produces an output, the step with the same name or else the last step
pub fn node_evaluation_output_step<'a>(node: &'a TransformNode, canonical_identifier: &str) -> Option<&'a str> {
    // Look for a step named like the output and store in named - Purpose: Prefer an explicit match
    let named: Option<&str> = node.operation_graph.iter().find(|step| step.step_identifier == canonical_identifier).map(|step| step.step_identifier.as_str());
    // Return the named step or the last step - Purpose: Fall back to the final step of the recipe
    named.or_else(|| node.operation_graph.last().map(|step| step.step_identifier.as_str()))
}

// Define a function called node_evaluation_collect_outputs with the node and the computed steps - Purpose: Map each declared output to the column its step produced
fn node_evaluation_collect_outputs(node: &TransformNode, computed: &BTreeMap<String, Column>) -> Result<BTreeMap<String, Column>, String> {
    // Create an empty map called outputs - Purpose: Hold the results by canonical identifier
    let mut outputs: BTreeMap<String, Column> = BTreeMap::new();
    // Loop block: For each declared output, perform the following operations - Purpose: Resolve every output
    for output in &node.outputs {
        // Find the producing step and store in step_name - Purpose: Know which result to use
        let step_name: &str = node_evaluation_output_step(node, &output.canonical_identifier).ok_or_else(|| format!("node {} has no steps to produce {}", node.node_identifier, output.canonical_identifier))?;
        // Copy the step result into outputs - Purpose: Expose it under the canonical name
        outputs.insert(output.canonical_identifier.clone(), computed.get(step_name).cloned().unwrap_or_default());
    }
    // Return the outputs - Purpose: Hand back the node result
    Ok(outputs)
}
