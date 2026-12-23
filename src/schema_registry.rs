// Import the JSON value type - Purpose: Hold parsed schemas and documents
use serde_json::Value;
// Import the error types - Purpose: Report schema problems in the tool's own classes
use crate::error_model::{error_model_new, ErrorKind, ToolResult};
// Import the validator - Purpose: Run the actual check
use crate::schema_validator::schema_validator_validate;

// Define a function called schema_registry_names - Purpose: List the schema names the schema command accepts
pub fn schema_registry_names() -> Vec<&'static str> {
    // Return the five names to the calling function - Purpose: Give one source of truth for valid names
    vec!["transform_graph", "check_report", "difference_report", "manifest", "tool_configuration"]
}

// Define a function called schema_registry_text with parameter name - Purpose: Return the published schema text compiled into the program
pub fn schema_registry_text(name: &str) -> Option<&'static str> {
    // Conditional block: Match the name to the embedded file - Purpose: Ship the schemas inside the program so no file lookup is needed
    match name {
        // Return the graph schema - Purpose: Serve transform_graph
        "transform_graph" => Some(include_str!("../schemas/transform_graph.json")),
        // Return the report schema - Purpose: Serve check_report
        "check_report" => Some(include_str!("../schemas/check_report.json")),
        // Return the difference schema - Purpose: Serve difference_report
        "difference_report" => Some(include_str!("../schemas/difference_report.json")),
        // Return the manifest schema - Purpose: Serve manifest
        "manifest" => Some(include_str!("../schemas/manifest.json")),
        // Return the configuration schema - Purpose: Serve tool_configuration
        "tool_configuration" => Some(include_str!("../schemas/tool_configuration.json")),
        // Return nothing for unknown names - Purpose: Let the caller report a configuration error
        _ => None,
    }
}

// Define a function called schema_registry_validate with the schema name and a document - Purpose: Validate any input or output file and name the offending field path
pub fn schema_registry_validate(name: &str, document: &Value) -> ToolResult<()> {
    // Look up the schema text and store in text - Purpose: Find the schema or fail clearly
    let text: &str = schema_registry_text(name).ok_or_else(|| error_model_new(ErrorKind::SchemaError, &format!("unknown schema name {}", name)))?;
    // Parse the schema text and store in schema - Purpose: Turn the embedded text into a tree
    let schema: Value = serde_json::from_str(text).map_err(|problem| error_model_new(ErrorKind::InternalError, &problem.to_string()))?;
    // Validate the document and convert any problem into a schema error - Purpose: Report the first bad field path
    schema_validator_validate(document, &schema, &schema, "$").map_err(|message| error_model_new(ErrorKind::SchemaError, &format!("{} schema violation at {}", name, message)))
}
