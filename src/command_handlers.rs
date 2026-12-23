// Import the argument records - Purpose: Read each command's flags
use crate::command_arguments::{BuildArguments, CheckArguments, DiffArguments, ExplainArguments, RenderArguments, SchemaArguments, WaiverAuditArguments};
// Import the shared helpers - Purpose: Reuse file reading and checking
use crate::command_support::{command_support_load_configuration, command_support_load_sample, command_support_read_graph, command_support_read_waivers, command_support_run_check, command_support_write_json};
// Import the clock - Purpose: Judge waiver expiry
use crate::clock::Clock;
// Import the data model helpers - Purpose: Write canonical JSON
use crate::data_model::data_model_to_canonical_json;
// Import the error types - Purpose: Report failures with exit codes
use crate::error_model::{error_model_new, ErrorKind, ToolError, ToolResult};
// Import the finding explainer - Purpose: Serve the explain command
use crate::finding_explainer::finding_explainer_explain;
// Import the graph builder and reader - Purpose: Serve the build command
use crate::graph_builder::graph_builder_build_graph;
// Import the difference function - Purpose: Serve the diff command
use crate::graph_difference::graph_difference_compare;
// Import the manifest reader - Purpose: Read manifests
use crate::manifest_reader::manifest_reader_read_manifest;
// Import the output sink - Purpose: Print results through a replaceable boundary
use crate::observability::OutputSink;
// Import the report writers - Purpose: Write DOT, Markdown, text, and SARIF
use crate::report_writer::{report_writer_to_dot, report_writer_to_markdown, report_writer_to_text};
// Import the SARIF writer - Purpose: Write annotations
use crate::sarif_writer::sarif_writer_write;
// Import the schema registry - Purpose: Serve the schema command
use crate::schema_registry::{schema_registry_names, schema_registry_text};
// Import the storage trait and limit reader - Purpose: Read and write through an adapter
use crate::storage_adapter::{storage_adapter_read_limited, StorageAdapter};
// Import the waiver audit - Purpose: Serve the waiver_audit command
use crate::waiver_registry::waiver_registry_audit;
// Import the canonical hash - Purpose: Fingerprint graph files
use crate::canonical_form::canonical_form_hex_digest;
// Import the configuration type - Purpose: Pass settings to handlers
use crate::configuration::ToolConfiguration;

// Define a record called HandlerContext - Purpose: Bundle the boundaries every command uses
pub struct HandlerContext<'a> {
    // Declare the storage - Purpose: Read and write files through an adapter
    pub storage: &'a dyn StorageAdapter,
    // Declare the clock - Purpose: Provide the current time
    pub clock: &'a dyn Clock,
    // Declare the sink - Purpose: Print results
    pub sink: &'a mut dyn OutputSink,
    // Declare the configuration - Purpose: Provide tunable constants
    pub configuration: ToolConfiguration,
}

// Define a function called command_handlers_build with the context and arguments - Purpose: Read a manifest, build the graph, and write it
pub fn command_handlers_build(context: &mut HandlerContext, arguments: &BuildArguments) -> ToolResult<i32> {
    // Conditional block: If a fingerprints file was named, then fail honestly - Purpose: The optional input is not built in version 0.1.0
    if arguments.fingerprints.is_some() {
        // Return a configuration error - Purpose: Never pretend to compare fingerprints
        return Err(error_model_new(ErrorKind::ManifestError, "--fingerprints is not built in version 0.1.0"));
    }
    // Read the manifest bytes and store in bytes - Purpose: Fetch the file within the size limit
    let bytes: Vec<u8> = storage_adapter_read_limited(context.storage, &arguments.manifest, context.configuration.maximum_input_bytes)?;
    // Parse and validate the manifest and store in read - Purpose: Get typed records or a field path error
    let read = manifest_reader_read_manifest(&bytes)?;
    // Build the graph and store in graph - Purpose: Assemble nodes, edges, and hashes
    let graph = graph_builder_build_graph(&read, &arguments.manifest, &bytes)?;
    // Write the graph and store its text in text - Purpose: Save the contract between build and check
    let text: String = data_model_to_canonical_json(&graph)?;
    // Write the file - Purpose: Save the graph atomically
    context.storage.write_bytes(&arguments.output, text.as_bytes())?;
    // Conditional block: If JSON output was asked for, then print the graph - Purpose: Let programs read the result
    if arguments.format == "json" {
        // Print the graph text - Purpose: Give the JSON
        context.sink.write_standard(&text);
    // Conditional block: Otherwise, perform the following actions - Purpose: Give a person a short summary instead of JSON
    } else {
        // Print a one-line summary - Purpose: Tell a person what happened
        context.sink.write_standard(&format!("built graph with {} nodes and {} edges at {} (digest {})\n", graph.nodes.len(), graph.edges.len(), arguments.output, canonical_form_hex_digest(text.as_bytes())));
    }
    // Return exit code zero - Purpose: The graph was built
    Ok(0)
}

// Define a function called command_handlers_write_outputs with the context, arguments, graph, report, and outcome - Purpose: Write the optional report, SARIF, and DOT files
fn command_handlers_write_outputs(context: &mut HandlerContext, arguments: &CheckArguments, graph: &crate::data_model::TransformGraph, report: &crate::report_model::CheckReport) -> ToolResult<()> {
    // Conditional block: If a report location was given, then write the report - Purpose: Save the CheckReport file
    if let Some(location) = &arguments.report_output {
        // Write the report - Purpose: Save it as canonical JSON
        command_support_write_json(context.storage, location, report)?;
    }
    // Conditional block: If a SARIF location was given, then write the annotations - Purpose: Feed code review views
    if let Some(location) = &arguments.sarif_output {
        // Write the SARIF document - Purpose: Save it as canonical JSON
        command_support_write_json(context.storage, location, &sarif_writer_write(&report.findings, graph))?;
    }
    // Conditional block: If a DOT location was given, then write the drawing - Purpose: Let people see the graph
    if let Some(location) = &arguments.dot_output {
        // Write the DOT text - Purpose: Save the drawing
        context.storage.write_bytes(location, report_writer_to_dot(graph).as_bytes())?;
    }
    // Return success - Purpose: All requested files were written
    Ok(())
}

// Define a function called command_handlers_check with the context and arguments - Purpose: Check a graph and return exit code zero or one
pub fn command_handlers_check(context: &mut HandlerContext, arguments: &CheckArguments) -> ToolResult<i32> {
    // Read the graph and its digest and store in loaded - Purpose: Validate the file first
    let (mut graph, digest) = command_support_read_graph(context.storage, &arguments.graph, context.configuration.maximum_input_bytes)?;
    // Add waivers from the optional file - Purpose: Support the --waivers flag
    graph.waivers.extend(command_support_read_waivers(&arguments.waivers, context.storage)?);
    // Load the sample and store in sample - Purpose: Enable shadow evaluation when rows exist
    let sample = command_support_load_sample(&graph, &arguments.sample_data, context.storage, context.configuration.maximum_input_bytes)?;
    // Run the check and store in result - Purpose: Apply every gate
    let (report, _outcome) = command_support_run_check(&graph, &digest, arguments.strict, sample.as_ref(), &context.configuration, context.clock)?;
    // Write the optional output files - Purpose: Save reports before printing
    command_handlers_write_outputs(context, arguments, &graph, &report)?;
    // Print the report in the requested format - Purpose: Show the result
    context.sink.write_standard(&if arguments.format == "json" { data_model_to_canonical_json(&report)? } else { report_writer_to_text(&report) });
    // Return the exit code from the report - Purpose: Let continuous integration act on it
    Ok(report.exit_code)
}

// Define a function called command_handlers_diff with the context and arguments - Purpose: Compare two graphs and report any regression
pub fn command_handlers_diff(context: &mut HandlerContext, arguments: &DiffArguments) -> ToolResult<i32> {
    // Read the base graph and store in base - Purpose: Load the earlier graph
    let (base, base_digest) = command_support_read_graph(context.storage, &arguments.base, context.configuration.maximum_input_bytes)?;
    // Read the head graph and store in head - Purpose: Load the later graph
    let (head, head_digest) = command_support_read_graph(context.storage, &arguments.head, context.configuration.maximum_input_bytes)?;
    // Load the base sample and store in base_sample - Purpose: Check the base the same way as the head
    let base_sample = command_support_load_sample(&base, &None, context.storage, context.configuration.maximum_input_bytes)?;
    // Load the head sample and store in head_sample - Purpose: Check the head
    let head_sample = command_support_load_sample(&head, &None, context.storage, context.configuration.maximum_input_bytes)?;
    // Check the base and store in base_result - Purpose: Find the base findings
    let (base_report, _) = command_support_run_check(&base, &base_digest, false, base_sample.as_ref(), &context.configuration, context.clock)?;
    // Check the head and store in head_result - Purpose: Find the head findings
    let (head_report, _) = command_support_run_check(&head, &head_digest, false, head_sample.as_ref(), &context.configuration, context.clock)?;
    // Compare the graphs and store in difference - Purpose: Build the difference report
    let difference = graph_difference_compare(&base, &head, (&base_digest, &head_digest), (&base_report.findings, &head_report.findings));
    // Print the difference in the requested format - Purpose: Show the result
    let text: String = match arguments.format.as_str() {
        // Print JSON - Purpose: Let programs read the result
        "json" => data_model_to_canonical_json(&difference)?,
        // Print SARIF of the new findings - Purpose: Annotate only what the change introduced
        "sarif" => data_model_to_canonical_json(&sarif_writer_write(&difference.new_findings, &head))?,
        // Print Markdown for every other format name - Purpose: Give a pull request summary
        _ => report_writer_to_markdown(&difference),
    };
    // Print the text - Purpose: Show the result
    context.sink.write_standard(&text);
    // Return one for a regression and zero otherwise - Purpose: Let continuous integration block regressions
    Ok(if difference.regression { 1 } else { 0 })
}

// Define a function called command_handlers_render with the context and arguments - Purpose: Draw a graph as a DOT file
pub fn command_handlers_render(context: &mut HandlerContext, arguments: &RenderArguments) -> ToolResult<i32> {
    // Read the graph and store in graph - Purpose: Load and validate it
    let (graph, _digest) = command_support_read_graph(context.storage, &arguments.graph, context.configuration.maximum_input_bytes)?;
    // Write the DOT text - Purpose: Save the drawing
    context.storage.write_bytes(&arguments.output, report_writer_to_dot(&graph).as_bytes())?;
    // Print a confirmation in the requested format - Purpose: Tell the user where the drawing went
    context.sink.write_standard(&if arguments.format == "json" { format!("{{\"nodes\": {}, \"edges\": {}, \"output\": {:?}}}\n", graph.nodes.len(), graph.edges.len(), arguments.output) } else { format!("wrote DOT drawing of {} nodes and {} edges to {}\n", graph.nodes.len(), graph.edges.len(), arguments.output) });
    // Return zero - Purpose: The drawing was written
    Ok(0)
}

// Define a function called command_handlers_explain with the context and arguments - Purpose: Print the chain behind one finding as JSON
pub fn command_handlers_explain(context: &mut HandlerContext, arguments: &ExplainArguments) -> ToolResult<i32> {
    // Read the graph and store in graph - Purpose: Load and validate it
    let (graph, digest) = command_support_read_graph(context.storage, &arguments.graph, context.configuration.maximum_input_bytes)?;
    // Load the sample and store in sample - Purpose: Reproduce the same evidence the check saw
    let sample = command_support_load_sample(&graph, &arguments.sample_data, context.storage, context.configuration.maximum_input_bytes)?;
    // Run the check and store in outcome - Purpose: Find the finding again
    let (_report, outcome) = command_support_run_check(&graph, &digest, arguments.strict, sample.as_ref(), &context.configuration, context.clock)?;
    // Explain the finding and store in explanation - Purpose: Fail with exit code two when it does not exist
    let explanation = finding_explainer_explain(&graph, &outcome, &arguments.finding_identifier)?;
    // Print the explanation - Purpose: Show the chain
    context.sink.write_standard(&data_model_to_canonical_json(&explanation)?);
    // Return zero - Purpose: The explanation was printed
    Ok(0)
}

// Define a function called command_handlers_schema with the context and arguments - Purpose: Print one published JSON schema
pub fn command_handlers_schema(context: &mut HandlerContext, arguments: &SchemaArguments) -> ToolResult<i32> {
    // Look up the schema text and store in text - Purpose: Fail with exit code two for an unknown name
    let text: &str = schema_registry_text(&arguments.name).ok_or_else(|| error_model_new(ErrorKind::SchemaError, &format!("unknown schema name {}; choose one of {}", arguments.name, schema_registry_names().join(", "))))?;
    // Print the schema - Purpose: Show it
    context.sink.write_standard(text);
    // Return zero - Purpose: The schema was printed
    Ok(0)
}

// Define a function called command_handlers_waiver_audit with the context and arguments - Purpose: List waivers about to expire and fail when any has already expired
pub fn command_handlers_waiver_audit(context: &mut HandlerContext, arguments: &WaiverAuditArguments) -> ToolResult<i32> {
    // Read the graph and store in graph - Purpose: Load and validate it
    let (graph, _digest) = command_support_read_graph(context.storage, &arguments.graph, context.configuration.maximum_input_bytes)?;
    // Audit the waivers and store in entries - Purpose: List those ending soon or already ended
    let entries = waiver_registry_audit(&graph.waivers, context.clock.now_seconds(), arguments.within_days);
    // Print the entries in the requested format - Purpose: Show the result
    context.sink.write_standard(&if arguments.format == "json" { data_model_to_canonical_json(&entries)? } else { entries.iter().map(|entry| format!("{} ends {} ({} days{})\n", entry.waiver_identifier, entry.expires_at, entry.days_remaining, if entry.expired { ", already expired" } else { "" })).collect::<String>() });
    // Return one when any listed waiver has expired - Purpose: Let continuous integration fail on stale waivers
    Ok(if entries.iter().any(|entry| entry.expired) { 1 } else { 0 })
}

// Define a function called command_handlers_serve with no inputs - Purpose: Say honestly that the REST interface is not built in version 0.1.0
pub fn command_handlers_serve() -> ToolResult<i32> {
    // Return a configuration error - Purpose: Never pretend a server is running
    Err(ToolError { kind: ErrorKind::ManifestError, message: "the serve command is not built in version 0.1.0".to_string() })
}

// Define a function called command_handlers_load_configuration with the path and storage - Purpose: Re-export the configuration loader for the command line module
pub fn command_handlers_load_configuration(location: &Option<String>, storage: &dyn StorageAdapter) -> ToolResult<ToolConfiguration> {
    // Return the loaded configuration - Purpose: Keep one loader
    command_support_load_configuration(location, storage)
}
