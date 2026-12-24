// Import the ordered map type - Purpose: Keep default tolerances sorted by data type
use std::collections::BTreeMap;
// Import serde derive traits - Purpose: Read the configuration file as JSON or YAML
use serde::{Deserialize, Serialize};
// Import the tolerance record - Purpose: Hold default tolerances
use crate::data_model::Tolerance;
// Import the error types - Purpose: Report bad configuration files
use crate::error_model::{error_model_new, ErrorKind, ToolResult};
// Import the schema registry - Purpose: Validate the configuration file
use crate::schema_registry::schema_registry_validate;

// Derive traits for the configuration - Purpose: Allow cloning, comparing, and file conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define the tool configuration - Purpose: Hold every tunable constant in one place
pub struct ToolConfiguration {
    // Fill this field by calling a named default function when the input omits it - Purpose: Let shorter files load with the documented default
    #[serde(default = "configuration_default_waiver_days")]
    // Declare the maximum waiver days - Purpose: Limit how far in the future a waiver may end
    pub maximum_waiver_days: u64,
    // Fill this field by calling a named default function when the input omits it - Purpose: Let shorter files load with the documented default
    #[serde(default = "configuration_default_sample_count")]
    // Declare the minimum sample count - Purpose: Require enough rows before trusting a numeric comparison
    pub minimum_sample_count: u64,
    // Fill this field by calling a named default function when the input omits it - Purpose: Let shorter files load with the documented default
    #[serde(default = "configuration_default_input_bytes")]
    // Declare the maximum input bytes - Purpose: Refuse oversized files before parsing them
    pub maximum_input_bytes: u64,
    // Fill this field by calling a named default function when the input omits it - Purpose: Let shorter files load with the documented default
    #[serde(default = "configuration_default_tolerances")]
    // Declare the default tolerances - Purpose: Choose a tolerance by data type when the manifest gives none
    pub default_tolerances: BTreeMap<String, Tolerance>,
}

// Define a function called configuration_default_waiver_days - Purpose: Supply ninety as the Specification requires
fn configuration_default_waiver_days() -> u64 {
    // Return ninety - Purpose: Hand back the default
    90
}

// Define a function called configuration_default_sample_count - Purpose: Supply one hundred as the Pseudocode requires
fn configuration_default_sample_count() -> u64 {
    // Return one hundred - Purpose: Hand back the default
    100
}

// Define a function called configuration_default_input_bytes - Purpose: Supply a sixty-four mebibyte ceiling for input files
fn configuration_default_input_bytes() -> u64 {
    // Return sixty-four mebibytes in bytes - Purpose: Hand back the default
    64 * 1024 * 1024
}

// Define a function called configuration_default_tolerances - Purpose: Supply starting tolerances for float32 and float64 pending real measurements
fn configuration_default_tolerances() -> BTreeMap<String, Tolerance> {
    // Create an empty map called tolerances - Purpose: Collect the defaults
    let mut tolerances: BTreeMap<String, Tolerance> = BTreeMap::new();
    // Add the float32 default - Purpose: Single precision numbers carry about seven digits
    tolerances.insert("float32".to_string(), Tolerance { absolute_difference: 1e-6, relative_difference: 1e-5 });
    // Add the float64 default - Purpose: Double precision numbers carry about fifteen digits
    tolerances.insert("float64".to_string(), Tolerance { absolute_difference: 1e-12, relative_difference: 1e-9 });
    // Return the map - Purpose: Hand back the defaults
    tolerances
}

// Define a function called configuration_default - Purpose: Build the configuration used when no file is given
pub fn configuration_default() -> ToolConfiguration {
    // Return a configuration filled with every default - Purpose: Give the tool a complete starting point
    ToolConfiguration { maximum_waiver_days: 90, minimum_sample_count: 100, maximum_input_bytes: configuration_default_input_bytes(), default_tolerances: configuration_default_tolerances() }
}

// Define a function called configuration_parse with parameter bytes - Purpose: Read a configuration file in JSON or YAML and validate it against its schema
pub fn configuration_parse(bytes: &[u8]) -> ToolResult<ToolConfiguration> {
    // Parse the bytes as YAML, which also reads JSON, and store in document - Purpose: Accept both formats with one reader
    let document: serde_json::Value = crate::strict_yaml::strict_yaml_parse_bytes_value(bytes).map_err(|problem| error_model_new(ErrorKind::SchemaError, &format!("configuration is not valid text: {}", problem)))?;
    // Validate the document against the configuration schema - Purpose: Name the offending field path
    schema_registry_validate("tool_configuration", &document)?;
    // Convert the document into a configuration and return it - Purpose: Fill defaults for omitted fields
    serde_json::from_value(document).map_err(|problem| error_model_new(ErrorKind::SchemaError, &problem.to_string()))
}

// Define a function called configuration_tolerance_for with the configuration, overrides, and data type - Purpose: Choose the tolerance for one canonical output
pub fn configuration_tolerance_for(configuration: &ToolConfiguration, overrides: &BTreeMap<String, Tolerance>, data_type: &str) -> Tolerance {
    // Conditional block: If the manifest overrides this type, then use it - Purpose: Let teams tune one type
    if let Some(found) = overrides.get(data_type) {
        // Return the override - Purpose: The manifest wins
        return *found;
    }
    // Conditional block: If the configuration has this type, then use it - Purpose: Use the tool default
    if let Some(found) = configuration.default_tolerances.get(data_type) {
        // Return the configured default - Purpose: Apply the type-specific default
        return *found;
    }
    // Return the float64 default or a tight fallback - Purpose: Treat unknown types strictly
    configuration.default_tolerances.get("float64").copied().unwrap_or(Tolerance { absolute_difference: 1e-12, relative_difference: 1e-9 })
}
