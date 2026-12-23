// Declare the check engine module - Purpose: Run every gate on a graph
pub mod check_engine;
// Declare the canonical form module - Purpose: Normalize recipes and compute fingerprints
pub mod canonical_form;
// Declare the clock module - Purpose: Hide the source of the current time
pub mod clock;
// Declare the command arguments module - Purpose: Describe the command line
pub mod command_arguments;
// Declare the command handlers module - Purpose: Run each command
pub mod command_handlers;
// Declare the command line module - Purpose: Parse arguments and map results to exit codes
pub mod command_line;
// Declare the command support module - Purpose: Share file reading helpers between commands
pub mod command_support;
// Declare the configuration module - Purpose: Hold tunable constants
pub mod configuration;
// Declare the cross tier ownership module - Purpose: Find nodes in different tiers that write the same output
pub mod cross_tier_ownership;
// Declare the data model module - Purpose: Hold the record types of the Specification
pub mod data_model;
// Declare the equivalence resolution module - Purpose: Decide whether two nodes agree
pub mod equivalence_resolution;
// Declare the error model module - Purpose: Name every failure class and its exit code
pub mod error_model;
// Declare the finding explainer module - Purpose: Show the chain behind a finding
pub mod finding_explainer;
// Declare the graph builder module - Purpose: Assemble the graph and detect cycles
pub mod graph_builder;
// Declare the graph difference module - Purpose: Compare two graphs
pub mod graph_difference;
// Declare the local storage module - Purpose: Serve plain local paths
pub mod local_storage;
// Declare the manifest reader module - Purpose: Read and validate manifests
pub mod manifest_reader;
// Declare the node evaluation module - Purpose: Run a node's recipe on sample columns
pub mod node_evaluation;
// Declare the observability module - Purpose: Write structured logs and print results
pub mod observability;
// Declare the opaque function module - Purpose: Mark nodes that cannot be seen inside
pub mod opaque_function;
// Declare the operation catalog module - Purpose: List the supported operations and their defaults
pub mod operation_catalog;
// Declare the operation numeric module - Purpose: Compute each catalog operation on columns
pub mod operation_numeric;
// Declare the promotion verdict module - Purpose: Decide pass or fail
pub mod promotion_verdict;
// Declare the report model module - Purpose: Hold findings, assertions, and reports
pub mod report_model;
// Declare the report writer module - Purpose: Write DOT, Markdown, and text
pub mod report_writer;
// Declare the sample reader module - Purpose: Read and sample the sample data
pub mod sample_reader;
// Declare the SARIF writer module - Purpose: Write code review annotations
pub mod sarif_writer;
// Declare the schema registry module - Purpose: Hold and apply the published JSON schemas
pub mod schema_registry;
// Declare the schema validator module - Purpose: Check a document against a schema
pub mod schema_validator;
// Declare the storage adapter module - Purpose: Hide which platform holds a file
pub mod storage_adapter;
// Declare the timestamp module - Purpose: Read RFC 3339 times
pub mod timestamp;
// Declare the waiver registry module - Purpose: Judge waivers
pub mod waiver_registry;
