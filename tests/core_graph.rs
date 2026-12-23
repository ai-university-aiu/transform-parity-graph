// Declare the shared helper module - Purpose: Reuse node and graph builders
mod common;
// Import the JSON macro - Purpose: Write test data inline
use serde_json::json;
// Import the check engine - Purpose: Test the gates end to end on real graphs
use transform_parity_graph::check_engine::{check_engine_build_report, check_engine_run, CheckOptions};
// Import the configuration - Purpose: Use default settings
use transform_parity_graph::configuration::configuration_default;
// Import the data model - Purpose: Name records
use transform_parity_graph::data_model::{data_model_to_canonical_json, Manifest};
// Import the error types - Purpose: Check error kinds
use transform_parity_graph::error_model::ErrorKind;
// Import the graph builder - Purpose: Test building
use transform_parity_graph::graph_builder::graph_builder_build_graph;
// Import the graph difference - Purpose: Test comparisons
use transform_parity_graph::graph_difference::graph_difference_compare;
// Import the manifest reader - Purpose: Build ManifestRead values
use transform_parity_graph::manifest_reader::{manifest_reader_read_manifest, ManifestRead};
// Import the report model - Purpose: Name rules and verdicts
use transform_parity_graph::report_model::{Rule, Severity, Verdict};
// Import the report writer - Purpose: Test drawings and summaries
use transform_parity_graph::report_writer::{report_writer_to_dot, report_writer_to_markdown};
// Import the sample reader - Purpose: Test reading and sampling
use transform_parity_graph::sample_reader::{sample_reader_choose_rows, sample_reader_parse, SampleValue};
// Import the SARIF writer - Purpose: Test annotations
use transform_parity_graph::sarif_writer::sarif_writer_write;
// Import the schema registry - Purpose: Test validation and published schemas
use transform_parity_graph::schema_registry::{schema_registry_names, schema_registry_text, schema_registry_validate};

// Define a function called manifest_with with nodes and edges JSON - Purpose: Build a ManifestRead for the builder
fn manifest_with(nodes: serde_json::Value, edges: serde_json::Value) -> ManifestRead {
    // Convert JSON into a manifest and store in manifest - Purpose: Use the real record type
    let manifest: Manifest = serde_json::from_value(json!({"manifest_version": "1", "pipeline_name": "test", "nodes": nodes, "edges": edges})).unwrap();
    // Return the read result - Purpose: Hand it to the test
    ManifestRead { manifest, comment_waivers: Vec::new(), manifest_digest: "digest".to_string() }
}

// Define a function called scaler_json with identifier, tier, and divisor - Purpose: Write one scaler node as JSON
fn scaler_json(identifier: &str, tier: &str, divisor: &str) -> serde_json::Value {
    // Return the JSON - Purpose: Reuse one recipe
    json!({"node_identifier": identifier, "owner": "team", "tier": tier, "inputs": [{"canonical_identifier": "income", "data_type": "float64"}], "outputs": [{"canonical_identifier": "income_scaled", "data_type": "float64"}], "operation_graph": [{"step_identifier": "income_scaled", "operation_type": "scale_to_z_score", "input_references": ["income"], "parameters": {"divisor": divisor}}]})
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test that node order does not change the graph - Purpose: Prove deterministic output regardless of manifest order
fn graph_builder_output_does_not_depend_on_node_order() {
    // Build with one order and store in forward - Purpose: First arrangement
    let forward = manifest_with(json!([scaler_json("a", "serving_graph", "sample"), scaler_json("b", "model_graph", "sample")]), json!([]));
    // Build with the other order and store in backward - Purpose: Second arrangement
    let backward = manifest_with(json!([scaler_json("b", "model_graph", "sample"), scaler_json("a", "serving_graph", "sample")]), json!([]));
    // Write both graphs and store in texts - Purpose: Compare bytes
    let texts: Vec<String> = [forward, backward].iter().map(|read| data_model_to_canonical_json(&graph_builder_build_graph(read, "m.json", b"").unwrap()).unwrap()).collect();
    // Check the texts are byte-identical - Purpose: Order must not matter
    assert_eq!(texts[0], texts[1]);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of builder refusals - Purpose: Prove cycles, repeated identifiers, and importers are refused with the right class
fn graph_builder_refuses_bad_input() {
    // Build a cycle and store in cycle - Purpose: Two edges that loop
    let cycle = manifest_with(json!([scaler_json("a", "serving_graph", "sample"), scaler_json("b", "model_graph", "sample")]), json!([{"source_node_identifier": "a", "target_node_identifier": "b", "relation": "exports_to"}, {"source_node_identifier": "b", "target_node_identifier": "a", "relation": "exports_to"}]));
    // Check the build fails with a manifest error naming the cycle - Purpose: cycle_detected leads to exit code two
    let problem = graph_builder_build_graph(&cycle, "m.json", b"").unwrap_err();
    // Check the message and kind - Purpose: Name the cause
    assert!(problem.kind == ErrorKind::ManifestError && problem.message.contains("cycle_detected"));
    // Build a repeated identifier and store in repeated - Purpose: Two nodes with one name
    let repeated = manifest_with(json!([scaler_json("a", "serving_graph", "sample"), scaler_json("a", "model_graph", "sample")]), json!([]));
    // Check the build fails and names the field - Purpose: Unique identifiers are required
    assert!(graph_builder_build_graph(&repeated, "m.json", b"").unwrap_err().message.contains("nodes[1].node_identifier"));
    // Build a single node graph and store in single - Purpose: A graph with one node is legal
    assert!(graph_builder_build_graph(&manifest_with(json!([scaler_json("a", "serving_graph", "sample")]), json!([])), "m.json", b"").is_ok());
    // Build a graph with an import and store in imported - Purpose: Importers are not built
    let mut imported = manifest_with(json!([]), json!([]));
    // Add the import - Purpose: Ask for an importer
    imported.manifest.imports.push(serde_json::from_value(json!({"importer": "onnx", "location": "m.onnx", "tier": "model_graph", "owner": "t"})).unwrap());
    // Check an importer error - Purpose: Be honest about what is not built
    assert_eq!(graph_builder_build_graph(&imported, "m.json", b"").unwrap_err().kind, ErrorKind::ImporterError);
}

// Define a function called run_check with a graph, strict flag, and optional rows - Purpose: Run the check with the default configuration at a fixed time
fn run_check(graph: &transform_parity_graph::data_model::TransformGraph, strict: bool, rows: Option<&transform_parity_graph::sample_reader::SampleTable>) -> transform_parity_graph::report_model::CheckReport {
    // Create the configuration and store in configuration - Purpose: Use the defaults
    let configuration = configuration_default();
    // Create the options and store in options - Purpose: Fix the time to 2026-12-23T12:00:00Z
    let options = CheckOptions { strict, sample: rows, now_seconds: 1798027200, configuration: &configuration };
    // Run the check and return the report - Purpose: Hand it to the test
    check_engine_build_report("digest", strict, check_engine_run(graph, &options).unwrap())
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of the cross-tier gate - Purpose: Prove that an undeclared shared output fails and an exports_to edge or a passing recipe clears it
fn check_engine_gates_duplicates() {
    // Build two different nodes and store in nodes - Purpose: A planted duplicate
    let nodes = vec![common::common_scaler("training", "tensorflow_input_pipeline", "sample"), common::common_scaler("serving", "serving_graph", "population")];
    // Check without samples and store in report - Purpose: No proof of agreement
    let report = run_check(&common::common_graph(nodes.clone(), json!([]), json!([])), false, None);
    // Check the verdict and the two named rules - Purpose: The planted duplicate is caught
    assert!(report.verdict == Verdict::Fail && report.exit_code == 1 && report.findings.iter().any(|finding| finding.rule == Rule::UndeclaredSharedOutput && finding.node_identifiers.len() == 2) && report.findings.iter().any(|finding| finding.rule == Rule::UnverifiedDuplicate));
    // Check with an export edge and store in exported - Purpose: Declared sharing is fine
    let exported = run_check(&common::common_graph(nodes.clone(), json!([{"source_node_identifier": "training", "target_node_identifier": "serving", "relation": "exports_to"}]), json!([])), false, None);
    // Check it passes with no findings - Purpose: The edge clears the pair
    assert!(exported.verdict == Verdict::Pass && exported.findings.is_empty());
    // Check equal recipes and store in equal - Purpose: Static equality passes
    let equal = run_check(&common::common_graph(vec![common::common_scaler("training", "tensorflow_input_pipeline", "sample"), common::common_scaler("serving", "serving_graph", "sample")], json!([]), json!([])), false, None);
    // Check it passes - Purpose: Equal canonical forms verify the duplicate
    assert_eq!(equal.verdict, Verdict::Pass);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of fail-closed behavior - Purpose: Prove an opaque node is a warning normally and an error under strict mode
fn check_engine_fails_closed_on_opaque_nodes() {
    // Build an opaque node and store in graph - Purpose: A node with no visible steps
    let graph = common::common_graph(vec![common::common_node(json!({"node_identifier": "legacy", "owner": "team", "tier": "model_graph", "outputs": [{"canonical_identifier": "score", "data_type": "float64"}]}))], json!([]), json!([]));
    // Check non-strict and store in lenient - Purpose: Warning only
    let lenient = run_check(&graph, false, None);
    // Check the warning - Purpose: Pass with one warning
    assert!(lenient.verdict == Verdict::Pass && lenient.counts.warning_count == 1);
    // Check strict and store in strict - Purpose: Error
    let strict = run_check(&graph, true, None);
    // Check the error - Purpose: Fail with exit code one
    assert!(strict.verdict == Verdict::Fail && strict.findings[0].rule == Rule::OpaqueUserDefinedFunction && strict.findings[0].severity == Severity::Error);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of waivers inside the check - Purpose: Prove a valid waiver passes the check and an expired one fails with expired_waiver
fn check_engine_honors_valid_waivers_only() {
    // Build the nodes and store in nodes - Purpose: A numeric mismatch needing a waiver
    let nodes = vec![common::common_scaler("training", "tensorflow_input_pipeline", "sample"), common::common_scaler("serving", "serving_graph", "population")];
    // Build the rows and store in rows - Purpose: Enough rows to compare
    let rows = common::common_income_table(200);
    // Build a good waiver and store in good - Purpose: Owner, reason, and an end date forty days away
    let good = json!([{"waiver_identifier": "w1", "kind": "allow_duplicate", "first_node_identifier": "training", "second_node_identifier": "serving", "owner": "team", "reason": "migrating", "expires_at": "2027-02-01T00:00:00Z"}]);
    // Check with the good waiver and store in honored - Purpose: It should pass
    let honored = run_check(&common::common_graph(nodes.clone(), json!([]), good), false, Some(&rows));
    // Check the pass and the listed waiver - Purpose: The waiver was used
    assert!(honored.verdict == Verdict::Pass && honored.waivers_used == vec!["w1".to_string()] && honored.findings.iter().all(|finding| finding.waived));
    // Build an expired waiver and store in stale - Purpose: A waiver in the past
    let stale = json!([{"waiver_identifier": "w1", "kind": "allow_duplicate", "first_node_identifier": "training", "second_node_identifier": "serving", "owner": "team", "reason": "migrating", "expires_at": "2026-01-01T00:00:00Z"}]);
    // Check with the stale waiver and store in refused - Purpose: It should fail
    let refused = run_check(&common::common_graph(nodes, json!([]), stale), false, Some(&rows));
    // Check the failure and the finding - Purpose: expired_waiver is reported and the duplicate is unverified again
    assert!(refused.verdict == Verdict::Fail && refused.findings.iter().any(|finding| finding.rule == Rule::ExpiredWaiver) && refused.waivers_used.is_empty());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of dangling edges and duplicate paths - Purpose: Prove a dangling edge is an error and one duplicate gives one finding
fn check_engine_reports_dangling_edges_and_one_finding_per_duplicate() {
    // Build a graph with an edge to nowhere and store in graph - Purpose: A dangling edge
    let graph = common::common_graph(vec![common::common_scaler("a", "serving_graph", "sample")], json!([{"source_node_identifier": "a", "target_node_identifier": "ghost", "relation": "consumes_raw"}]), json!([]));
    // Check and store in report - Purpose: Run the gate
    let report = run_check(&graph, false, None);
    // Check the finding - Purpose: dangling_edge is an error
    assert!(report.findings.iter().any(|finding| finding.rule == Rule::DanglingEdge && finding.severity == Severity::Error));
    // Build two duplicates of one output and store in duplicated - Purpose: One pair, many paths
    let duplicated = common::common_graph(vec![common::common_scaler("t", "tensorflow_input_pipeline", "sample"), common::common_scaler("s", "serving_graph", "population")], json!([{"source_node_identifier": "t", "target_node_identifier": "s", "relation": "duplicates_feature"}, {"source_node_identifier": "s", "target_node_identifier": "t", "relation": "shadows_statistics"}]), json!([]));
    // Check and count the ownership findings and store in count - Purpose: Exactly one
    let count = run_check(&duplicated, false, None).findings.iter().filter(|finding| finding.rule == Rule::UndeclaredSharedOutput).count();
    // Assert one finding - Purpose: Two paths must not double count
    assert_eq!(count, 1);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of drawings and summaries - Purpose: Prove DOT draws verified edges solid and unverified edges dashed, and SARIF locates findings
fn writers_draw_edges_and_annotate_findings() {
    // Build a graph with one verified and one unverified duplicate and store in graph - Purpose: Two edges to draw
    let mut graph = common::common_graph(vec![common::common_scaler("a", "serving_graph", "sample"), common::common_scaler("b", "tensorflow_input_pipeline", "sample")], json!([{"edge_identifier": "e1", "source_node_identifier": "a", "target_node_identifier": "b", "relation": "duplicates_feature", "verified": true}, {"edge_identifier": "e2", "source_node_identifier": "b", "target_node_identifier": "a", "relation": "shadows_statistics", "verified": false}]), json!([]));
    // Name the pipeline - Purpose: Make the header predictable
    graph.pipeline_name = "demo".to_string();
    // Draw the graph and store in dot - Purpose: Run the writer
    let dot = report_writer_to_dot(&graph);
    // Check the solid and dashed edges - Purpose: Verified is solid and unverified is dashed
    assert!(dot.contains("\"a\" -> \"b\" [label=\"duplicates_feature\", style=solid];") && dot.contains("\"b\" -> \"a\" [label=\"shadows_statistics\", style=dashed];") && dot.starts_with("digraph \"demo\" {"));
    // Run a failing check and store in report - Purpose: Get findings to annotate
    let report = run_check(&common::common_graph(vec![common::common_scaler("t", "tensorflow_input_pipeline", "sample"), common::common_scaler("s", "serving_graph", "population")], json!([]), json!([])), false, None);
    // Write SARIF and store in sarif - Purpose: Run the writer
    let sarif = sarif_writer_write(&report.findings, &graph);
    // Check the SARIF version and result count - Purpose: One result per finding
    assert!(sarif["version"] == "2.1.0" && sarif["runs"][0]["results"].as_array().unwrap().len() == report.findings.len());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of graph differences - Purpose: Prove added, removed, and changed nodes are listed and a new error is a regression
fn graph_difference_reports_changes_and_regressions() {
    // Build the base and store in base - Purpose: Two equal nodes, which pass
    let base = common::common_graph(vec![common::common_scaler("t", "tensorflow_input_pipeline", "sample"), common::common_scaler("s", "serving_graph", "sample")], json!([]), json!([]));
    // Build the head and store in head - Purpose: One node changed, so the pair now differs, and one node added
    let head = common::common_graph(vec![common::common_scaler("t", "tensorflow_input_pipeline", "sample"), common::common_scaler("s", "serving_graph", "population"), common::common_node(json!({"node_identifier": "extra", "owner": "x", "tier": "model_graph", "outputs": [{"canonical_identifier": "other", "data_type": "float64"}]}))], json!([]), json!([]));
    // Check both and store in the reports - Purpose: Get findings
    let (base_report, head_report) = (run_check(&base, false, None), run_check(&head, false, None));
    // Compare and store in difference - Purpose: Run the function under test
    let difference = graph_difference_compare(&base, &head, ("b", "h"), (&base_report.findings, &head_report.findings));
    // Check the lists and flag - Purpose: Added, changed, and regression
    assert!(difference.added_nodes == vec!["extra".to_string()] && difference.removed_nodes.is_empty() && difference.changed_nodes[0].node_identifier == "s" && difference.changed_nodes[0].changed_fields.contains(&"specification_hash".to_string()) && difference.regression);
    // Check the summary mentions the regression - Purpose: The Markdown is short and clear
    assert!(report_writer_to_markdown(&difference).contains("Regression: yes"));
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of schema validation - Purpose: Prove field paths are named and every published schema loads
fn schema_registry_names_the_offending_field() {
    // Check every published schema parses as JSON - Purpose: Published schemas must be valid JSON
    assert!(schema_registry_names().iter().all(|name| serde_json::from_str::<serde_json::Value>(schema_registry_text(name).unwrap()).is_ok()));
    // Validate a manifest with a bad tier and store in problem - Purpose: Name the field path
    let problem = schema_registry_validate("manifest", &json!({"manifest_version": "1", "pipeline_name": "p", "nodes": [{"node_identifier": "a", "owner": "o", "tier": "nope"}]})).unwrap_err();
    // Check the path - Purpose: The user sees exactly where
    assert!(problem.message.contains("$.nodes[0].tier"));
    // Validate a manifest with an unknown field and store in unknown - Purpose: Closed schemas catch typos
    assert!(schema_registry_validate("manifest", &json!({"manifest_version": "1", "pipeline_name": "p", "nodes": [], "nodez": []})).unwrap_err().message.contains("$.nodez"));
    // Validate a manifest missing a field and store in missing - Purpose: Required fields are enforced
    assert!(schema_registry_validate("manifest", &json!({"manifest_version": "1", "nodes": []})).unwrap_err().message.contains("pipeline_name"));
    // Check a good manifest passes - Purpose: Valid input is accepted
    assert!(schema_registry_validate("manifest", &json!({"manifest_version": "1", "pipeline_name": "p", "nodes": []})).is_ok());
    // Check a manifest read from text with a bad type is refused - Purpose: The reader uses the same check
    assert!(manifest_reader_read_manifest(b"manifest_version: 1\npipeline_name: p\nnodes: []\n").is_err());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of sample reading - Purpose: Prove quotes, gaps, JSON lines, empty files, and seeded sampling work
fn sample_reader_handles_formats_and_sampling() {
    // Read a small CSV and store in table - Purpose: Quotes and a gap
    let table = sample_reader_parse(b"a,b\n1,\"x,y\"\n,2\n", "csv", 0, 0).unwrap();
    // Check the cells - Purpose: Numbers, quoted text, and a missing value
    assert!(table.row_count == 2 && table.columns["a"] == vec![SampleValue::Number(1.0), SampleValue::Missing] && table.columns["b"][0] == SampleValue::Text("x,y".into()));
    // Read JSON lines and store in lines - Purpose: Objects per line
    let lines = sample_reader_parse(b"{\"a\": 1}\n{\"a\": null, \"b\": \"t\"}\n", "json_lines", 0, 0).unwrap();
    // Check the cells - Purpose: Missing fields become gaps
    assert!(lines.columns["a"][1] == SampleValue::Missing && lines.columns["b"][0] == SampleValue::Missing);
    // Read an empty file and store in empty - Purpose: Empty input is allowed
    assert_eq!(sample_reader_parse(b"", "csv", 0, 0).unwrap().row_count, 0);
    // Check not-a-number and infinity cells parse - Purpose: Odd values do not crash
    assert!(matches!(sample_reader_parse(b"a\nNaN\ninf\n", "csv", 0, 0).unwrap().columns["a"][0], SampleValue::Number(number) if number.is_nan()));
    // Check seeded sampling is repeatable and ordered - Purpose: The same seed picks the same rows
    assert!(sample_reader_choose_rows(1000, 50, 7) == sample_reader_choose_rows(1000, 50, 7) && sample_reader_choose_rows(1000, 50, 7).len() == 50 && sample_reader_choose_rows(1000, 50, 7).windows(2).all(|pair| pair[0] < pair[1]));
    // Check a broken JSON line is a schema error - Purpose: Malformed input never crashes
    assert!(sample_reader_parse(b"{oops\n", "json_lines", 0, 0).is_err());
}
