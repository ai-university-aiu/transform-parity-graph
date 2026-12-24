// Declare the shared helper module - Purpose: Reuse the capture sink
mod common;
// Import the clock - Purpose: Fix the time
use transform_parity_graph::clock::FixedClock;
// Import the command line runner - Purpose: Drive the program as a user would
use transform_parity_graph::command_line::command_line_run;
// Import the schema registry - Purpose: Validate written files against their published schemas
use transform_parity_graph::schema_registry::schema_registry_validate;
// Import the storage router - Purpose: Use real local files
use transform_parity_graph::storage_adapter::RoutingStorage;

// Define a function called run with words - Purpose: Run the program with the real storage and a fixed clock, returning the code and captured output
fn run(words: &[&str]) -> (i32, common::CaptureSink) {
    // Build the argument list and store in arguments - Purpose: Mimic a command line
    let arguments: Vec<String> = std::iter::once("transform_parity_graph").chain(words.iter().copied()).map(String::from).collect();
    // Create the sink and store in sink - Purpose: Capture printed text
    let mut sink = common::CaptureSink::default();
    // Run and store in code - Purpose: Get the exit code
    let code = command_line_run(arguments, &RoutingStorage, &FixedClock { seconds: 1798027200 }, &mut sink);
    // Return both - Purpose: Hand the results to the test
    (code, sink)
}

// Define a function called compare_and_print_schema with the scratch folder and the broken graph - Purpose: Check the diff and schema commands against a clean graph
fn compare_and_print_schema(scratch: &std::path::Path, graph: &std::path::Path) {
    // Build the clean graph and store in clean_graph - Purpose: A base to compare with
    let clean = scratch.join("clean.json");
    // Build it - Purpose: Fourth command
    assert_eq!(run(&["build", "--manifest", "conformance/clean_equal_recipes/manifest.json", "--output", clean.to_str().unwrap()]).0, 0);
    // Compare clean to broken and store in regression - Purpose: A regression
    let regression = run(&["diff", "--base", clean.to_str().unwrap(), "--head", graph.to_str().unwrap(), "--format", "json"]);
    // Check exit one and the schema - Purpose: Regression is exit one and the output matches its schema
    assert!(regression.0 == 1 && schema_registry_validate("difference_report", &serde_json::from_str(&regression.1.standard).unwrap()).is_ok());
    // Compare the graph with itself and store in same - Purpose: No regression
    assert_eq!(run(&["diff", "--base", graph.to_str().unwrap(), "--head", graph.to_str().unwrap()]).0, 0);
    // Print a schema and store in printed - Purpose: Fifth command
    let printed = run(&["schema", "--name", "check_report"]);
    // Check it is valid JSON and that an unknown name is exit two - Purpose: The schema command works
    assert!(printed.0 == 0 && serde_json::from_str::<serde_json::Value>(&printed.1.standard).is_ok() && run(&["schema", "--name", "nope"]).0 == 2);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the end to end test - Purpose: Prove build, check, render, explain, diff, and schema work together and write files that match the published schemas
fn commands_work_together_and_outputs_match_the_published_schemas() {
    // Create the scratch folder and store in scratch - Purpose: Keep outputs away from the repository
    let scratch = std::env::temp_dir().join(format!("tpg_commands_{}", std::process::id()));
    // Create the folder - Purpose: Prepare for writing
    std::fs::create_dir_all(&scratch).unwrap();
    // Name the files and store in paths - Purpose: Use plain local paths
    let (graph, report, dot, sarif) = (scratch.join("graph.json"), scratch.join("report.json"), scratch.join("graph.dot"), scratch.join("report.sarif"));
    // Build the demonstration graph and store in built - Purpose: First command
    let built = run(&["build", "--manifest", "conformance/income_divisor_mismatch/manifest.json", "--output", graph.to_str().unwrap()]);
    // Check the build - Purpose: Exit code zero
    assert_eq!(built.0, 0);
    // Check with all outputs and store in checked - Purpose: Second command
    let checked = run(&["check", "--graph", graph.to_str().unwrap(), "--report_output", report.to_str().unwrap(), "--sarif_output", sarif.to_str().unwrap(), "--dot_output", dot.to_str().unwrap()]);
    // Check the planted duplicate was caught - Purpose: Exit code one
    assert_eq!(checked.0, 1);
    // Check the text summary names the verdict - Purpose: A person can read it
    assert!(checked.1.standard.starts_with("verdict: fail"));
    // Validate the graph and report against their published schemas - Purpose: Every file the tool writes has a schema
    for (name, path) in [("transform_graph", &graph), ("check_report", &report)] {
        // Parse the file and store in document - Purpose: Read what was written
        let document: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        // Validate it - Purpose: It must match
        schema_registry_validate(name, &document).unwrap();
    }
    // Check the DOT file has a dashed income edge and a solid age edge - Purpose: The demonstration expectation
    let drawing = std::fs::read_to_string(&dot).unwrap();
    // Assert both styles - Purpose: Verified is solid, unverified is dashed
    assert!(drawing.contains("style=dashed") && drawing.contains("style=solid"));
    // Check the SARIF file is valid JSON with results - Purpose: Code review views can load it
    assert!(serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(&sarif).unwrap()).unwrap()["runs"][0]["results"].as_array().unwrap().len() == 3);
    // Explain a finding and store in explained - Purpose: Third command
    let explained = run(&["explain", "--graph", graph.to_str().unwrap(), "--finding_identifier", "numeric_mismatch:serving_income_scaler+training_income_scaler:income_scaled"]);
    // Check it succeeds and names the nodes - Purpose: The chain is shown
    assert!(explained.0 == 0 && explained.1.standard.contains("training_income_scaler") && explained.1.standard.contains("maximum_observed_difference"));
    // Explain a finding that does not exist and store in missing - Purpose: Exit code two as the Specification says
    assert_eq!(run(&["explain", "--graph", graph.to_str().unwrap(), "--finding_identifier", "nothing"]).0, 2);
    // Run the comparison and schema checks - Purpose: Keep this test short by using a helper
    compare_and_print_schema(&scratch, &graph);
    // Remove the scratch folder - Purpose: Leave no trace
    std::fs::remove_dir_all(&scratch).unwrap();
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the unreadable location test - Purpose: Prove a missing file is exit code three and a cloud location is refused
fn unreadable_locations_give_exit_code_three() {
    // Check a missing local file - Purpose: Storage error
    assert_eq!(run(&["check", "--graph", "/nonexistent/graph.json"]).0, 3);
    // Check a malformed cloud location - Purpose: Refused by the parser in every build without touching any network
    assert_eq!(run(&["build", "--manifest", "gs://bucket/../manifest.json", "--output", "out.json"]).0, 3);
    // Compile the next check only in the default build - Purpose: With a cloud feature on, a well-formed location would reach the real service
    #[cfg(not(feature = "cloud_storage"))]
    // Check a well-formed cloud location - Purpose: The default build has no adapter for it
    assert_eq!(run(&["build", "--manifest", "gs://bucket/manifest.json", "--output", "out.json"]).0, 3);
}
