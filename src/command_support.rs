// Import the data records - Purpose: Read graphs and waivers
use crate::data_model::{data_model_to_canonical_json, TransformGraph, Waiver};
// Import the hash helper - Purpose: Fingerprint graph files
use crate::canonical_form::canonical_form_hex_digest;
// Import the check pieces - Purpose: Run a check
use crate::check_engine::{check_engine_build_report, check_engine_run, CheckOptions, CheckOutcome};
// Import the clock - Purpose: Judge waiver expiry
use crate::clock::Clock;
// Import the configuration - Purpose: Load tunable constants
use crate::configuration::{configuration_default, configuration_parse, ToolConfiguration};
// Import the error types - Purpose: Report bad files
use crate::error_model::{error_model_new, ErrorKind, ToolResult};
// Import the report record - Purpose: Return reports
use crate::report_model::CheckReport;
// Import the sample reader - Purpose: Load sample rows
use crate::sample_reader::{sample_reader_parse, SampleTable};
// Import the schema registry - Purpose: Validate graph files
use crate::schema_registry::schema_registry_validate;
// Import the storage trait - Purpose: Read and write through an adapter
use crate::storage_adapter::{storage_adapter_read_limited, StorageAdapter};

// Define a function called command_support_load_configuration with the optional location and storage - Purpose: Read the configuration file or fall back to the defaults
pub fn command_support_load_configuration(location: &Option<String>, storage: &dyn StorageAdapter) -> ToolResult<ToolConfiguration> {
    // Conditional block: Match the optional location - Purpose: Use a file only when one is named
    match location {
        // Read and parse the file - Purpose: Apply the user's settings
        Some(path) => configuration_parse(&storage.read_bytes(path)?),
        // Use the defaults - Purpose: Work with no configuration file
        None => Ok(configuration_default()),
    }
}

// Define a function called command_support_read_graph with the storage, location, and byte limit - Purpose: Read a graph file, validate it against its schema, and return it with its digest
pub fn command_support_read_graph(storage: &dyn StorageAdapter, location: &str, limit: u64) -> ToolResult<(TransformGraph, String)> {
    // Read the bytes and store in bytes - Purpose: Fetch the file within the size limit
    let bytes: Vec<u8> = storage_adapter_read_limited(storage, location, limit)?;
    // Refuse a repeated key before parsing - Purpose: A graph that repeats a key in one object is refused as invalid JSON, with the key, line, and column
    crate::repeated_json_key_checker::repeated_json_key_checker_check_bytes(&bytes).map_err(|problem| error_model_new(ErrorKind::SchemaError, &format!("{} is not valid JSON: {}", location, problem)))?;
    // Parse the bytes as JSON and store in document - Purpose: Graph files are JSON
    let document: serde_json::Value = serde_json::from_slice(&bytes).map_err(|problem| error_model_new(ErrorKind::SchemaError, &format!("{} is not valid JSON: {}", location, problem)))?;
    // Validate the document and name any bad field path - Purpose: Reject malformed graphs with exit code two
    schema_registry_validate("transform_graph", &document)?;
    // Convert the document into a graph and store in graph - Purpose: Get typed records
    let graph: TransformGraph = serde_json::from_value(document).map_err(|problem| error_model_new(ErrorKind::SchemaError, &problem.to_string()))?;
    // Return the graph and its digest - Purpose: Hand both to the caller
    Ok((graph, canonical_form_hex_digest(&bytes)))
}

// Define a function called command_support_load_sample with the graph, optional override, storage, and limit - Purpose: Read the sample rows named by the override or by the graph
pub fn command_support_load_sample(graph: &TransformGraph, override_location: &Option<String>, storage: &dyn StorageAdapter, limit: u64) -> ToolResult<Option<SampleTable>> {
    // Choose the location and store in location - Purpose: The flag wins over the graph
    let location: Option<String> = override_location.clone().or_else(|| graph.sample_data.as_ref().map(|sample| sample.location.clone()));
    // Conditional block: If no location exists, then there is no sample - Purpose: Without samples only static comparison is possible
    let Some(location) = location else {
        // Return no sample - Purpose: Continue with static comparison only
        return Ok(None);
    };
    // Choose the format and store in format - Purpose: Use the declared format, or guess from the extension
    let format: String = graph.sample_data.as_ref().map(|sample| sample.format.clone()).unwrap_or_else(|| if location.ends_with(".csv") { "csv".to_string() } else { "json_lines".to_string() });
    // Read the bytes and store in bytes - Purpose: Fetch the file within the size limit
    let bytes: Vec<u8> = storage_adapter_read_limited(storage, &location, limit)?;
    // Read the limit and seed and store in settings - Purpose: Apply the declared sampling
    let settings: (u64, u64) = graph.sample_data.as_ref().map(|sample| (sample.row_limit, sample.random_seed)).unwrap_or((0, 0));
    // Parse the table and return it - Purpose: Hand back the rows
    Ok(Some(sample_reader_parse(&bytes, &format, settings.0, settings.1)?))
}

// Define a function called command_support_read_waivers with the optional location and storage - Purpose: Read a separate waiver file, a JSON or YAML list of waivers
pub fn command_support_read_waivers(location: &Option<String>, storage: &dyn StorageAdapter) -> ToolResult<Vec<Waiver>> {
    // Conditional block: If no file is named, then there are no extra waivers - Purpose: The flag is optional
    let Some(path) = location else {
        // Return an empty list - Purpose: Add nothing
        return Ok(Vec::new());
    };
    // Read the bytes and store in bytes - Purpose: Fetch the file
    let bytes: Vec<u8> = storage.read_bytes(path)?;
    // Parse the list and return it - Purpose: Convert the file to waivers
    crate::strict_yaml::strict_yaml_parse_bytes_value(&bytes).and_then(|document| serde_json::from_value::<Vec<Waiver>>(document).map_err(|problem| problem.to_string())).map_err(|problem| error_model_new(ErrorKind::SchemaError, &format!("{} is not a list of waivers: {}", path, problem)))
}

// Define a function called command_support_run_check with the graph, digest, strict flag, sample, configuration, and clock - Purpose: Run the check and build its report
pub fn command_support_run_check(graph: &TransformGraph, digest: &str, strict: bool, sample: Option<&SampleTable>, configuration: &ToolConfiguration, clock: &dyn Clock) -> ToolResult<(CheckReport, CheckOutcome)> {
    // Create the options and store in options - Purpose: Pass the settings
    let options: CheckOptions = CheckOptions { strict, sample, now_seconds: clock.now_seconds(), configuration };
    // Run the check and store in outcome - Purpose: Apply every gate
    let outcome: CheckOutcome = check_engine_run(graph, &options)?;
    // Build the report and return both - Purpose: Hand back the report and the raw outcome
    Ok((check_engine_build_report(digest, strict, outcome.clone()), outcome))
}

// Define a function called command_support_write_json with the storage, location, and a serializable value - Purpose: Write a record as canonical JSON through the storage adapter
pub fn command_support_write_json<T: serde::Serialize>(storage: &dyn StorageAdapter, location: &str, value: &T) -> ToolResult<()> {
    // Write the canonical text - Purpose: Save byte-identical output
    storage.write_bytes(location, data_model_to_canonical_json(value)?.as_bytes())
}
