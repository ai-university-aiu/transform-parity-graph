// Import the filesystem module - Purpose: Read case folders and expected files
use std::fs;
// Import the path type - Purpose: Build case paths
use std::path::Path;
// Declare the shared helper module - Purpose: Reuse the capture sink
mod common;
// Import the clock - Purpose: Fix the time of each case
use transform_parity_graph::clock::FixedClock;
// Import the command line runner - Purpose: Replay each case exactly as a user would run it
use transform_parity_graph::command_line::command_line_run;
// Import the storage router - Purpose: Use real local files
use transform_parity_graph::storage_adapter::RoutingStorage;
// Import the timestamp parser - Purpose: Read the time file of a case
use transform_parity_graph::timestamp::timestamp_parse_rfc3339;

// Define a function called read_text with a path - Purpose: Read a case file as text, or empty text when absent
fn read_text(path: &Path) -> String {
    // Return the text or empty - Purpose: Make optional files easy
    fs::read_to_string(path).unwrap_or_default()
}

// Define a function called replay_case with a case folder and a scratch folder - Purpose: Run build and check for one case and return the exit code, graph bytes, report bytes, and error text
fn replay_case(case: &Path, scratch: &Path) -> (i32, String, String, String) {
    // Read the case time and store in now - Purpose: Pin the clock
    let now: i64 = timestamp_parse_rfc3339(read_text(&case.join("now.txt")).trim()).unwrap_or(1798027200);
    // Choose the manifest and store in manifest - Purpose: A case holds JSON or YAML
    let manifest = if case.join("manifest.json").exists() { case.join("manifest.json") } else { case.join("manifest.yaml") };
    // Name the output files and store in names - Purpose: Write into the scratch folder
    let (graph_path, report_path) = (scratch.join("graph.json"), scratch.join("report.json"));
    // Create the sink and store in sink - Purpose: Capture messages
    let mut sink = common::CaptureSink::default();
    // Build the arguments and store in build_arguments - Purpose: Run the build command
    let build_arguments: Vec<String> = ["transform_parity_graph", "build", "--manifest", manifest.to_str().unwrap(), "--output", graph_path.to_str().unwrap()].iter().map(|word| word.to_string()).collect();
    // Run build and store in code - Purpose: Replay the first step
    let code = command_line_run(build_arguments, &RoutingStorage, &FixedClock { seconds: now }, &mut sink);
    // Conditional block: If build failed, then return the error text - Purpose: Failing builds are part of the suite
    if code != 0 {
        // Return the code and messages - Purpose: Compare with the expected error file
        return (code, String::new(), String::new(), sink.errors.join("\n") + "\n");
    }
    // Build the check arguments and store in check_arguments - Purpose: Run the check command
    let mut check_arguments: Vec<String> = ["transform_parity_graph", "check", "--graph", graph_path.to_str().unwrap(), "--report_output", report_path.to_str().unwrap(), "--format", "json"].iter().map(|word| word.to_string()).collect();
    // Conditional block: If the case is strict, then add the flag - Purpose: Replay strict cases
    if case.join("strict.txt").exists() {
        // Add the flag - Purpose: Turn on strict mode
        check_arguments.push("--strict".to_string());
    }
    // Run check and store in check_code - Purpose: Replay the second step
    let check_code = command_line_run(check_arguments, &RoutingStorage, &FixedClock { seconds: now }, &mut sink);
    // Return the results - Purpose: Compare with the expected files
    (check_code, read_text(&graph_path), read_text(&report_path), String::new())
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the replay test - Purpose: Prove every committed case reproduces its expected bytes and exit code, twice
fn every_conformance_case_replays_byte_for_byte() {
    // Create the list of cases and store in cases - Purpose: Visit every folder
    let mut cases: Vec<_> = fs::read_dir("conformance").unwrap().map(|entry| entry.unwrap().path()).filter(|path| path.is_dir()).collect();
    // Sort the cases - Purpose: Give one stable order
    cases.sort();
    // Check there are cases - Purpose: An empty suite would pass for the wrong reason
    assert!(cases.len() >= 14, "the conformance suite must hold at least fourteen cases");
    // Loop block: For each case, perform the following operations - Purpose: Replay every one
    for case in cases {
        // Create the scratch folder and store in scratch - Purpose: Keep outputs away from the repository
        let scratch = std::env::temp_dir().join(format!("tpg_conformance_{}_{}", std::process::id(), case.file_name().unwrap().to_str().unwrap()));
        // Create the folder - Purpose: Prepare for writing
        fs::create_dir_all(&scratch).unwrap();
        // Replay twice and store in first and second - Purpose: Prove repeatability
        let (first, second) = (replay_case(&case, &scratch), replay_case(&case, &scratch));
        // Check the two runs are identical - Purpose: Same inputs, same bytes
        assert!(first == second, "case {:?} is not repeatable", case);
        // Check the exit code - Purpose: Match the committed expectation
        assert_eq!(first.0.to_string(), read_text(&case.join("expected_exit_code.txt")).trim(), "exit code of {:?}", case);
        // Check the committed error text for failing builds - Purpose: Failing builds must name the problem
        assert_eq!(first.3, read_text(&case.join("expected_error.txt")), "error text of {:?}", case);
        // Check the committed graph and report - Purpose: Byte-exact outputs
        assert!(first.1 == read_text(&case.join("expected_graph.json")) && first.2 == read_text(&case.join("expected_report.json")), "bytes of {:?} differ from the committed expectation", case);
        // Remove the scratch folder - Purpose: Leave no trace
        fs::remove_dir_all(&scratch).unwrap();
    }
}
