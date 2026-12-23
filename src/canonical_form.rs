// Import the ordered map type - Purpose: Memoize step digests by step identifier
use std::collections::{BTreeMap, BTreeSet};
// Import the JSON value type and macro - Purpose: Write normalized recipes as sorted-key JSON
use serde_json::{json, Value};
// Import the SHA-256 hasher - Purpose: Fingerprint the normalized recipe
use sha2::{Digest, Sha256};
// Import the node records - Purpose: Read the operation graph
use crate::data_model::{OperationStep, TransformNode};
// Import the catalog helpers - Purpose: Write defaults out and sort commutative operands
use crate::operation_catalog::{operation_catalog_defaults, operation_catalog_is_commutative};
// Import the output step chooser - Purpose: Hash the same steps the evaluation would compute
use crate::node_evaluation::node_evaluation_output_step;

// Define a function called canonical_form_hex_digest with parameter text - Purpose: Compute the lowercase hexadecimal SHA-256 hash of some text
pub fn canonical_form_hex_digest(bytes: &[u8]) -> String {
    // Hash the bytes and store in digest - Purpose: Compute the fingerprint
    let digest = Sha256::digest(bytes);
    // Return each byte as two lowercase hexadecimal digits joined together - Purpose: Write the fingerprint as text
    digest.iter().map(|byte| format!("{:02x}", byte)).collect()
}

// Define a function called canonical_form_normalize_number with parameter number - Purpose: Give every number one spelling
fn canonical_form_normalize_number(number: &serde_json::Number) -> Value {
    // Conditional block: Match the number as a decimal - Purpose: Choose integer or decimal spelling
    match number.as_f64() {
        // Write whole numbers as integers - Purpose: Give whole numbers one spelling
        Some(float) if float.fract() == 0.0 && float.abs() < 1e15 => json!(float as i64),
        // Write other numbers as decimals - Purpose: Use the shortest exact decimal form
        Some(float) => json!(float),
        // Keep anything else unchanged - Purpose: Never lose a value
        None => Value::Number(number.clone()),
    }
}

// Define a function called canonical_form_normalize_value with parameter value - Purpose: Write constants in one canonical decimal form so equal numbers look equal
pub fn canonical_form_normalize_value(value: &Value) -> Value {
    // Conditional block: Match the kind of value - Purpose: Normalize numbers and recurse into containers
    match value {
        // Rewrite a number - Purpose: Make 1 and 1.0 the same constant
        Value::Number(number) => canonical_form_normalize_number(number),
        // Normalize every item of a list - Purpose: Reach nested constants
        Value::Array(items) => Value::Array(items.iter().map(canonical_form_normalize_value).collect()),
        // Normalize every value of an object - Purpose: Reach nested constants
        Value::Object(map) => Value::Object(map.iter().map(|(key, inner)| (key.clone(), canonical_form_normalize_value(inner))).collect()),
        // Keep strings, booleans, and null unchanged - Purpose: They already have one form
        other => other.clone(),
    }
}

// Define a function called canonical_form_normalize_parameters with a step - Purpose: Merge defaults under the given parameters and normalize every constant
pub fn canonical_form_normalize_parameters(step: &OperationStep) -> Value {
    // Start from the catalog defaults and store in merged - Purpose: Write omitted defaults out explicitly
    let mut merged: BTreeMap<String, Value> = operation_catalog_defaults(&step.operation_type);
    // Add the given parameters over the defaults - Purpose: Let the recipe win
    merged.extend(step.parameters.clone());
    // Conditional block: If the step has a state asset, then record it - Purpose: Make a different pinned file a different recipe
    if let Some(location) = &step.state_asset_location {
        // Insert the location as a parameter - Purpose: Include it in the fingerprint
        merged.insert("state_asset_location".to_string(), json!(location));
    }
    // Return the normalized object - Purpose: Hand back sorted, canonical constants
    canonical_form_normalize_value(&json!(merged))
}

// Define a function called canonical_form_step_digest with the steps, the step name, the memo, and the active set - Purpose: Fingerprint one step from its operation, constants, and the fingerprints of its inputs, ignoring all intermediate names
fn canonical_form_step_digest(steps: &BTreeMap<String, &OperationStep>, name: &str, memo: &mut BTreeMap<String, String>, active: &mut BTreeSet<String>) -> String {
    // Conditional block: If the digest is already known, then reuse it - Purpose: Keep the walk linear in the number of steps
    if let Some(known) = memo.get(name) {
        // Return the remembered digest - Purpose: Avoid repeating work
        return known.clone();
    }
    // Conditional block: If the name is not a step or is already being walked, then it is an outside column - Purpose: Treat input columns and loops as plain named columns
    if !steps.contains_key(name) || active.contains(name) {
        // Return the column marker - Purpose: Column names are part of the recipe
        return format!("column:{}", name);
    }
    // Mark the step as being walked - Purpose: Break accidental loops
    active.insert(name.to_string());
    // Look up the step and store in step - Purpose: Read its fields
    let step: &OperationStep = steps[name];
    // Digest every input and store in inputs - Purpose: Replace names by fingerprints
    let mut inputs: Vec<String> = step.input_references.iter().map(|reference| canonical_form_step_digest(steps, reference, memo, active)).collect();
    // Conditional block: If the operation is commutative, then sort its operands - Purpose: Make operand order irrelevant
    if operation_catalog_is_commutative(&step.operation_type) {
        // Sort the input digests - Purpose: Give one order
        inputs.sort();
    }
    // Hash the operation, constants, and inputs and store in digest - Purpose: Fingerprint this step
    let digest: String = canonical_form_hex_digest(json!([step.operation_type, canonical_form_normalize_parameters(step), inputs]).to_string().as_bytes());
    // Unmark the step - Purpose: Finish walking it
    active.remove(name);
    // Remember the digest - Purpose: Reuse it for other steps that read this one
    memo.insert(name.to_string(), digest.clone());
    // Return the digest - Purpose: Hand back the fingerprint
    digest
}

// Define a function called canonical_form_compute_specification_hash with parameter node - Purpose: Fingerprint the whole normalized operation graph of a node
pub fn canonical_form_compute_specification_hash(node: &TransformNode) -> String {
    // Index the steps by identifier and store in steps - Purpose: Let references be followed by name
    let steps: BTreeMap<String, &OperationStep> = node.operation_graph.iter().map(|step| (step.step_identifier.clone(), step)).collect();
    // Create the memo and store in memo - Purpose: Remember digests already computed
    let mut memo: BTreeMap<String, String> = BTreeMap::new();
    // Create the active set and store in active - Purpose: Detect loops
    let mut active: BTreeSet<String> = BTreeSet::new();
    // Digest the producing step of every output and store in outputs - Purpose: The node is whatever its outputs compute
    let mut outputs: Vec<(String, String)> = node.outputs.iter().map(|output| { let step_name: String = node_evaluation_output_step(node, &output.canonical_identifier).unwrap_or("").to_string(); (output.canonical_identifier.clone(), canonical_form_step_digest(&steps, &step_name, &mut memo, &mut active)) }).collect();
    // Sort the output pairs - Purpose: Make output order irrelevant
    outputs.sort();
    // Hash the sorted pairs and return the digest - Purpose: Produce the specification hash
    canonical_form_hex_digest(json!(outputs).to_string().as_bytes())
}
