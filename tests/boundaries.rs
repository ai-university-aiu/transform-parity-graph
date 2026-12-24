// Declare the shared helper module - Purpose: Reuse graph builders and the capture sink
mod common;
// Import cell types - Purpose: Hold a fake file system and a call log
use std::cell::RefCell;
// Import the map type - Purpose: Hold fake files by location
use std::collections::HashMap;
// Import the library boundaries - Purpose: Replace each boundary with a hand-written fake
use transform_parity_graph::clock::{Clock, FixedClock};
// Import the command line runner - Purpose: Drive the program through its edge
use transform_parity_graph::command_line::command_line_run;
// Import the data model helper - Purpose: Write a graph as the fake file content
use transform_parity_graph::data_model::data_model_to_canonical_json;
// Import the error types - Purpose: Make the fake storage fail on demand
use transform_parity_graph::error_model::{error_model_new, ErrorKind, ToolResult};
// Import the storage traits - Purpose: Implement the boundary under test
use transform_parity_graph::storage_adapter::{StorageAdapter, RoutingStorage};
// Import the observability function - Purpose: Test logging through the sink boundary
use transform_parity_graph::observability::observability_log_event;
// Import the JSON macro - Purpose: Write test data inline
use serde_json::json;

// Derive a default value for the fake - Purpose: Let tests start from an empty fake
#[derive(Default)]
// Define the fake storage record - Purpose: Hold files and the call log
struct FakeStorage {
    // Declare the files - Purpose: Hold fake file contents by location
    files: RefCell<HashMap<String, Vec<u8>>>,
    // Declare the call log - Purpose: Let tests check the conversation with the boundary
    calls: RefCell<Vec<String>>,
    // Declare the failing flag - Purpose: Make every read fail like an unreadable location
    fail_reads: bool,
}

// Implement StorageAdapter for FakeStorage - Purpose: Let the program use the fake wherever storage is expected
impl StorageAdapter for FakeStorage {
    // Define the read method - Purpose: Log the call and return fake content
    fn read_bytes(&self, location: &str) -> ToolResult<Vec<u8>> {
        // Log the call - Purpose: Record that a read happened
        self.calls.borrow_mut().push(format!("read {}", location));
        // Conditional block: If reads should fail, then fail - Purpose: Simulate an unreadable location
        if self.fail_reads {
            // Return a storage error - Purpose: Exercise the exit code three path
            return Err(error_model_new(ErrorKind::StorageError, "simulated failure"));
        }
        // Return the content or an error - Purpose: Behave like a file system
        self.files.borrow().get(location).cloned().ok_or_else(|| error_model_new(ErrorKind::StorageError, "no such fake file"))
    }
    // Define the write method - Purpose: Log the call and keep the bytes
    fn write_bytes(&self, location: &str, bytes: &[u8]) -> ToolResult<()> {
        // Log the call - Purpose: Record that a write happened
        self.calls.borrow_mut().push(format!("write {}", location));
        // Keep the bytes - Purpose: Let tests read them back
        self.files.borrow_mut().insert(location.to_string(), bytes.to_vec());
        // Return success - Purpose: The write worked
        Ok(())
    }
    // Define the exists method - Purpose: Report fake presence
    fn exists(&self, location: &str) -> bool {
        // Return whether the fake holds the location - Purpose: Answer the caller
        self.files.borrow().contains_key(location)
    }
}

// Define a record called CountingClock - Purpose: Replace the clock with one that counts how often it is asked
struct CountingClock {
    // Declare the number of asks - Purpose: Let tests check the conversation with the clock
    asks: RefCell<u32>,
}

// Implement Clock for CountingClock - Purpose: Let the program use the counting clock
impl Clock for CountingClock {
    // Define the method - Purpose: Count and return a fixed instant
    fn now_seconds(&self) -> i64 {
        // Add one to the count - Purpose: Record the call
        *self.asks.borrow_mut() += 1;
        // Return the instant 2026-12-23T12:00:00Z - Purpose: Give a fixed time
        1798027200
    }
}

// Define a function called arguments_of with words - Purpose: Build the argument list the program expects
fn arguments_of(words: &[&str]) -> Vec<String> {
    // Return the program name followed by the words - Purpose: Mimic a real command line
    std::iter::once("transform_parity_graph").chain(words.iter().copied()).map(String::from).collect()
}

// Define a function called manifest_bytes - Purpose: Write a small valid manifest as bytes
fn manifest_bytes() -> Vec<u8> {
    // Return the JSON text as bytes - Purpose: Give the fake storage a manifest
    json!({"manifest_version": "1", "pipeline_name": "fake", "nodes": [{"node_identifier": "only", "owner": "team", "tier": "model_graph", "outputs": [{"canonical_identifier": "x", "data_type": "float64"}], "operation_graph": [{"step_identifier": "x", "operation_type": "clip", "input_references": ["y"], "parameters": {"minimum": 0}}]}]}).to_string().into_bytes()
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of the build conversation - Purpose: Prove build reads the manifest location, then writes the graph location, and prints a summary
fn build_reads_the_manifest_then_writes_the_graph() {
    // Create the fake storage and store in storage - Purpose: Hold the manifest in memory
    let storage = FakeStorage::default();
    // Put the manifest in the fake - Purpose: Give build something to read
    storage.files.borrow_mut().insert("m.json".to_string(), manifest_bytes());
    // Create the sink and store in sink - Purpose: Capture printed text
    let mut sink = common::CaptureSink::default();
    // Run build and store in code - Purpose: Drive the program through its edge
    let code = command_line_run(arguments_of(&["build", "--manifest", "m.json", "--output", "g.json"]), &storage, &FixedClock { seconds: 0 }, &mut sink);
    // Check the exit code and the conversation - Purpose: One read then one write, in that order
    assert!(code == 0 && *storage.calls.borrow() == vec!["read m.json".to_string(), "write g.json".to_string()]);
    // Check the printed summary - Purpose: The user is told what happened
    assert!(sink.standard.contains("built graph with 1 nodes"));
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of the storage failure path - Purpose: Prove an unreadable location gives exit code three, a short message, and no write
fn storage_failure_maps_to_exit_code_three() {
    // Create a failing fake and store in storage - Purpose: Every read fails
    let storage = FakeStorage { fail_reads: true, ..FakeStorage::default() };
    // Create the sink and store in sink - Purpose: Capture printed text
    let mut sink = common::CaptureSink::default();
    // Run build and store in code - Purpose: Drive the program through its edge
    let code = command_line_run(arguments_of(&["build", "--manifest", "m.json", "--output", "g.json"]), &storage, &FixedClock { seconds: 0 }, &mut sink);
    // Check the code, the message, and the absence of writes - Purpose: Short message, no stack trace, nothing written
    assert!(code == 3 && sink.errors == vec!["error: simulated failure".to_string()] && !storage.calls.borrow().iter().any(|call| call.starts_with("write")));
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of the usage failure path - Purpose: Prove a bad command line gives exit code two and touches no storage
fn usage_error_maps_to_exit_code_two_without_touching_storage() {
    // Create the fake storage and store in storage - Purpose: Watch for any call
    let storage = FakeStorage::default();
    // Create the sink and store in sink - Purpose: Capture printed text
    let mut sink = common::CaptureSink::default();
    // Run with a missing required flag and store in code - Purpose: Provoke a usage error
    let code = command_line_run(arguments_of(&["build", "--manifest", "m.json"]), &storage, &FixedClock { seconds: 0 }, &mut sink);
    // Check the code and the silence of storage - Purpose: No calls were made
    assert!(code == 2 && storage.calls.borrow().is_empty() && !sink.errors.is_empty());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of the not built serve command - Purpose: Prove serve says plainly that it is not built
fn serve_reports_that_it_is_not_built() {
    // Create the fake storage and sink - Purpose: Watch for output
    let (storage, mut sink) = (FakeStorage::default(), common::CaptureSink::default());
    // Run serve and store in code - Purpose: Drive the program through its edge
    let code = command_line_run(arguments_of(&["serve"]), &storage, &FixedClock { seconds: 0 }, &mut sink);
    // Check the code and message - Purpose: Exit code two and an honest message
    assert!(code == 2 && sink.errors[0].contains("not built"));
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of the clock conversation - Purpose: Prove the waiver audit asks the clock for the time and fails on an expired waiver
fn waiver_audit_asks_the_clock_and_fails_on_expired_waivers() {
    // Build a graph with an expired waiver and store in graph - Purpose: Something for the audit to find
    let graph = common::common_graph(Vec::new(), json!([]), json!([{"waiver_identifier": "old", "kind": "allow_duplicate", "first_node_identifier": "a", "second_node_identifier": "b", "owner": "t", "reason": "r", "expires_at": "2026-01-01T00:00:00Z"}]));
    // Create the fake storage and store in storage - Purpose: Hold the graph in memory
    let storage = FakeStorage::default();
    // Put the graph in the fake - Purpose: Give the audit something to read
    storage.files.borrow_mut().insert("g.json".to_string(), data_model_to_canonical_json(&graph).unwrap().into_bytes());
    // Create the counting clock and store in clock - Purpose: Watch how it is used
    let clock = CountingClock { asks: RefCell::new(0) };
    // Create the sink and store in sink - Purpose: Capture printed text
    let mut sink = common::CaptureSink::default();
    // Run the audit and store in code - Purpose: Drive the program through its edge
    let code = command_line_run(arguments_of(&["waiver_audit", "--graph", "g.json", "--within_days", "30"]), &storage, &clock, &mut sink);
    // Check the exit code, the output, and that the clock was asked - Purpose: One for expired, and the time came from the clock
    assert!(code == 1 && sink.standard.contains("already expired") && *clock.asks.borrow() >= 1);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of structured logging - Purpose: Prove log lines go to the error sink only when asked and carry the fake clock time
fn observability_writes_json_log_lines_only_when_asked() {
    // Create the sink and store in sink - Purpose: Capture log lines
    let mut sink = common::CaptureSink::default();
    // Log with JSON format and store the line - Purpose: Should write one line
    observability_log_event("json", false, 42, "check", "info", "hello", &mut sink);
    // Log with the text format - Purpose: Should write nothing
    observability_log_event("text", false, 42, "check", "info", "hello", &mut sink);
    // Log while quiet - Purpose: Should write nothing
    observability_log_event("json", true, 42, "check", "info", "hello", &mut sink);
    // Check exactly one line with the time, and nothing on standard output - Purpose: Logs never pollute results
    assert!(sink.errors == vec![r#"{"command":"check","level":"info","message":"hello","time_seconds":42}"#.to_string()] && sink.standard.is_empty());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of storage routing - Purpose: Prove bad and unknown schemes are refused honestly and local paths reach the local adapter
fn routing_storage_refuses_bad_schemes_and_serves_local_paths() {
    // Check each malformed cloud location - Purpose: Bad forms fail at the parser in every build, before any network could be touched
    for location in ["gs://bucket/../file", "s3://bucket/", "abfss://container@account/file"] {
        // Read the location and store in problem - Purpose: Provoke the refusal
        let problem = RoutingStorage.read_bytes(location).unwrap_err();
        // Check the kind and message - Purpose: A storage error that names the bad location
        assert!(problem.kind == ErrorKind::StorageError && problem.message.contains("bad location"));
    }
    // Check an unknown scheme - Purpose: Reject locations nobody can serve
    assert!(RoutingStorage.read_bytes("ftp://host/file").unwrap_err().message.contains("unknown location scheme"));
    // Write and read a local file and store in path - Purpose: Prove the local adapter works through the router
    let path = std::env::temp_dir().join(format!("tpg_routing_{}.txt", std::process::id()));
    // Write through the router - Purpose: Use the atomic write
    RoutingStorage.write_bytes(path.to_str().unwrap(), b"hello").unwrap();
    // Check the content and existence - Purpose: The bytes round trip
    assert!(RoutingStorage.read_bytes(path.to_str().unwrap()).unwrap() == b"hello" && RoutingStorage.exists(path.to_str().unwrap()));
    // Remove the file - Purpose: Leave no trace
    std::fs::remove_file(path).unwrap();
}

// Compile the next line only in the default build - Purpose: With a cloud feature on, these locations would reach the real service
#[cfg(not(feature = "cloud_storage"))]
// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the default build refusal test - Purpose: Prove the default build refuses well-formed cloud locations and names the feature to enable
fn default_build_refuses_well_formed_cloud_locations() {
    // Check each well-formed cloud location with its feature name - Purpose: Never pretend an adapter exists
    for (location, feature) in [("gs://bucket/file", "google_cloud"), ("s3://bucket/file", "amazon_web_services"), ("abfss://container@account.dfs.core.windows.net/file", "microsoft_azure")] {
        // Read the location and store in problem - Purpose: Provoke the refusal
        let problem = RoutingStorage.read_bytes(location).unwrap_err();
        // Check the kind, message, and feature name - Purpose: A storage error that says what is missing
        assert!(problem.kind == ErrorKind::StorageError && problem.message.contains("no adapter") && problem.message.contains(feature));
        // Check writing and existence are refused too - Purpose: Every operation refuses the same way
        assert!(RoutingStorage.write_bytes(location, b"x").is_err() && !RoutingStorage.exists(location));
    }
}
