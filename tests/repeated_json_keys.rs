// Declare the shared helper module - Purpose: Reuse the capture sink
mod common;
// Import the property testing macros - Purpose: Generate many random documents
use proptest::prelude::*;
// Import the clock - Purpose: Fix the time
use transform_parity_graph::clock::FixedClock;
// Import the command line runner - Purpose: Drive the program as a user would
use transform_parity_graph::command_line::command_line_run;
// Import the error record - Purpose: Check kinds and messages of refusals
use transform_parity_graph::error_model::{error_model_exit_code, ErrorKind};
// Import the checker - Purpose: The code under test
use transform_parity_graph::repeated_json_key_checker::{repeated_json_key_checker_check_bytes, repeated_json_key_checker_check_text};
// Import the sample reader - Purpose: Test the JSON Lines entry point directly
use transform_parity_graph::sample_reader::sample_reader_parse;
// Import the graph reader - Purpose: Test it through a hand-written fake store
use transform_parity_graph::command_support::command_support_read_graph;
// Import the storage trait and result type - Purpose: Write the fake store
use transform_parity_graph::error_model::ToolResult;
// Import the storage trait - Purpose: Write the fake store
use transform_parity_graph::storage_adapter::{RoutingStorage, StorageAdapter};

// Create the file counter - Purpose: Number the scratch folders
static SERIAL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

// Define a function called run with words - Purpose: Run the program with real local storage and a fixed clock, returning the exit code, printed results, and printed error lines
fn run(words: &[&str]) -> (i32, String, String) {
    // Build the argument list and store in arguments - Purpose: Mimic a command line
    let arguments: Vec<String> = std::iter::once("transform_parity_graph").chain(words.iter().copied()).map(String::from).collect();
    // Create the sink and store in sink - Purpose: Capture printed text
    let mut sink = common::CaptureSink::default();
    // Run and store in code - Purpose: Get the exit code
    let code = command_line_run(arguments, &RoutingStorage, &FixedClock { seconds: 1798027200 }, &mut sink);
    // Return the code and the text - Purpose: Hand the results to the test
    (code, sink.standard, sink.errors.join("\n"))
}

// Define a function called scratch_file with a name and text - Purpose: Write one scratch file in its own folder and return its path as text
fn scratch_file(name: &str, text: &str) -> String {
    // Count the files written so far and store in serial - Purpose: Give every scratch file its own folder so parallel tests never collide
    let serial = SERIAL.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    // Build the folder path and store in folder - Purpose: Keep scratch files away from the repository
    let folder = std::env::temp_dir().join(format!("tpg_json_{}_{}", std::process::id(), serial));
    // Create the folder - Purpose: Prepare for writing
    std::fs::create_dir_all(&folder).unwrap();
    // Build the file path and store in path - Purpose: Name the file
    let path = folder.join(name);
    // Write the text - Purpose: Create the scratch file
    std::fs::write(&path, text).unwrap();
    // Return the path as text - Purpose: Pass it on the command line
    path.to_str().unwrap().to_string()
}

// Define a function called committed with a case and file - Purpose: Read one committed conformance file as text
fn committed(case: &str, file: &str) -> String {
    // Read the file and return it - Purpose: Reuse the recorded graphs and reports as known good inputs
    std::fs::read_to_string(format!("conformance/{}/{}", case, file)).unwrap()
}

// Define a function called check_graph_text with graph text - Purpose: Write the graph to a scratch file, run check on it, and return the result with the report path
fn check_graph_text(text: &str) -> ((i32, String, String), String) {
    // Write the graph and store in graph - Purpose: Give check a file
    let graph = scratch_file("graph.json", text);
    // Name the report file and store in report - Purpose: Check writes its report here
    let report = scratch_file("report.json", "");
    // Run check and store in result - Purpose: Observe the outcome
    let result = run(&["check", "--graph", &graph, "--report_output", &report, "--format", "json"]);
    // Return the result and the report path - Purpose: Let tests read the report
    (result, report)
}

// Define a function called with_top_repeat with graph text - Purpose: Insert two copies of one key at the start of the top level object
fn with_top_repeat(text: &str) -> String {
    // Insert the pair and return - Purpose: Make a repeat at the top level
    text.replacen("{\n", "{\n  \"zz\": 1,\n  \"zz\": 2,\n", 1)
}

// Define a function called with_nested_repeat with graph text - Purpose: Insert two copies of one key inside the first parameters object, which sits inside an object inside an array
fn with_nested_repeat(text: &str) -> String {
    // Insert the pair and return - Purpose: Make a repeat inside a nested object
    text.replacen("\"parameters\": {\n", "\"parameters\": {\n            \"zz\": 1,\n            \"zz\": 2,\n", 1)
}

// Define a function called with_array_repeat with graph text - Purpose: Insert two copies of one key inside the first node, which is an object inside an array
fn with_array_repeat(text: &str) -> String {
    // Insert the pair and return - Purpose: Make a repeat inside an object inside an array
    text.replacen("\"nodes\": [\n    {\n", "\"nodes\": [\n    {\n      \"zz\": 1,\n      \"zz\": 2,\n", 1)
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove the checker refuses a repeat at the top level and names the key, line, and column
fn checker_refuses_a_top_level_repeat_with_key_line_and_column() {
    // Check a document with a repeat and store in result - Purpose: Observe the refusal
    let result = repeated_json_key_checker_check_text("{\n  \"a\": 1,\n  \"a\": 2\n}");
    // Read the message and store in message - Purpose: Inspect it
    let message = result.unwrap_err();
    // Check the message - Purpose: Name the key and the position
    assert!(message.contains("repeated key \"a\"") && message.contains("line 3 column"), "{}", message);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove the checker refuses a repeat in a nested object and a repeat in an object inside an array
fn checker_refuses_nested_and_array_repeats() {
    // Check a nested repeat - Purpose: Depth must not hide a repeat
    assert!(repeated_json_key_checker_check_text("{\"outer\": {\"inner\": {\"k\": 1, \"k\": 2}}}").unwrap_err().contains("repeated key \"k\""));
    // Check a repeat inside an array - Purpose: Arrays must not hide a repeat
    assert!(repeated_json_key_checker_check_text("{\"list\": [1, {\"k\": 1}, [{\"k\": 1, \"k\": 2}]]}").unwrap_err().contains("repeated key \"k\""));
    // Check a document whose top level is an array - Purpose: A document need not be an object
    assert!(repeated_json_key_checker_check_text("[{\"k\": 1, \"k\": 2}]").is_err());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove the same key in two different objects is accepted, including siblings, parent and child, and array items
fn checker_accepts_the_same_key_in_different_objects() {
    // Check sibling objects - Purpose: Only repeats within one object count
    assert!(repeated_json_key_checker_check_text("{\"a\": {\"k\": 1}, \"b\": {\"k\": 2}}").is_ok());
    // Check parent and child sharing a key - Purpose: A key inside a child is not a repeat of the parent's
    assert!(repeated_json_key_checker_check_text("{\"k\": {\"k\": {\"k\": 1}}}").is_ok());
    // Check array items sharing keys - Purpose: Each array item is its own object
    assert!(repeated_json_key_checker_check_text("[{\"k\": 1}, {\"k\": 2}, {\"k\": 3}]").is_ok());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove two spellings of one key (plain and unicode escape) are refused as a repeat, and that the message prints the decoded key
fn checker_refuses_escaped_equal_keys() {
    // Check plain and escaped spellings and store in message - Purpose: Keys are compared as decoded text
    let message = repeated_json_key_checker_check_text("{\"a\": 1, \"\\u0061\": 2}").unwrap_err();
    // Check the message - Purpose: The key is named
    assert!(message.contains("repeated key \"a\""), "{}", message);
    // Check an escaped pair for a key with a quote in it - Purpose: Printing must stay on one safe line
    assert!(repeated_json_key_checker_check_text("{\"q\\\"\": 1, \"q\\u0022\": 2}").unwrap_err().contains("repeated key \"q\\\"\""));
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove malformed JSON passes through the checker so the existing parser reports its own error
fn checker_passes_malformed_json_through() {
    // Loop over several malformed texts - Purpose: Cover truncation, bad tokens, and trailing text
    for text in ["", "{", "{\"a\": ", "{\"a\" 1}", "[1, 2", "nul", "{\"a\": 1} trailing", "{'a': 1}"] {
        // Check that the checker accepts it - Purpose: Leave the error to the existing parser
        assert!(repeated_json_key_checker_check_text(text).is_ok(), "{:?}", text);
    }
    // Check bytes that are not valid UTF-8 - Purpose: The bytes entry point must not panic
    assert!(repeated_json_key_checker_check_bytes(&[0x7b, 0xff, 0xfe]).is_ok());
    // Check nesting deeper than the parser allows - Purpose: Deep nesting is refused by the parser, not by the checker, and must not crash
    assert!(repeated_json_key_checker_check_text(&format!("{}{}", "[".repeat(5000), "]".repeat(5000))).is_ok());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove every kind of scalar value is walked without error
fn checker_accepts_every_kind_of_value() {
    // Check a document with every kind of value - Purpose: The walker must handle all of them
    assert!(repeated_json_key_checker_check_text("{\"n\": null, \"t\": true, \"f\": false, \"i\": -5, \"u\": 18446744073709551615, \"d\": 1.5e300, \"s\": \"x\", \"l\": [], \"o\": {}}").is_ok());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove a graph file with a repeat at the top level is refused with exit code two, the existing message form, and no report
fn graph_with_a_top_level_repeat_is_refused() {
    // Check the damaged graph and store in outcome - Purpose: Observe the refusal
    let (result, report) = check_graph_text(&with_top_repeat(&committed("clean_equal_recipes", "expected_graph.json")));
    // Check the exit code and message - Purpose: Same class as other bad graphs
    assert!(result.0 == 2 && result.2.contains("is not valid JSON: repeated key \"zz\"") && result.2.contains("line 3 column"), "{:?}", result);
    // Check nothing was printed or written - Purpose: No partial output
    assert!(result.1.is_empty() && std::fs::read_to_string(report).unwrap().is_empty());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove a graph file with a repeat in a nested object is refused
fn graph_with_a_nested_repeat_is_refused() {
    // Check the damaged graph and store in outcome - Purpose: Observe the refusal
    let (result, _) = check_graph_text(&with_nested_repeat(&committed("clean_equal_recipes", "expected_graph.json")));
    // Check the exit code and message - Purpose: Depth must not hide a repeat
    assert!(result.0 == 2 && result.2.contains("is not valid JSON: repeated key \"zz\""), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove a graph file with a repeat in an object inside an array is refused
fn graph_with_a_repeat_inside_an_array_item_is_refused() {
    // Check the damaged graph and store in outcome - Purpose: Observe the refusal
    let (result, _) = check_graph_text(&with_array_repeat(&committed("clean_equal_recipes", "expected_graph.json")));
    // Check the exit code and message - Purpose: Arrays must not hide a repeat
    assert!(result.0 == 2 && result.2.contains("is not valid JSON: repeated key \"zz\""), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove an escaped-equal pair in a graph file is refused
fn graph_with_an_escaped_equal_pair_is_refused() {
    // Insert the pair and store in text - Purpose: One key plain, one key as a unicode escape
    let text = committed("clean_equal_recipes", "expected_graph.json").replacen("{\n", "{\n  \"zz\": 1,\n  \"z\\u007a\": 2,\n", 1);
    // Check the damaged graph and store in outcome - Purpose: Observe the refusal
    let (result, _) = check_graph_text(&text);
    // Check the exit code and message - Purpose: Escaped spellings are the same key
    assert!(result.0 == 2 && result.2.contains("repeated key \"zz\""), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove a graph with distinct keys is accepted and the report is byte-identical to the committed one (the graph itself shares key names across objects)
fn graph_with_distinct_keys_gives_the_committed_report() {
    // Check the good graph and store in outcome - Purpose: Observe the result
    let (result, report) = check_graph_text(&committed("clean_equal_recipes", "expected_graph.json"));
    // Check the exit code - Purpose: The committed case passes
    assert_eq!(result.0, 0, "{:?}", result);
    // Check the report bytes - Purpose: Output must be identical to before the rule
    assert_eq!(std::fs::read_to_string(report).unwrap(), committed("clean_equal_recipes", "expected_report.json"));
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove a malformed graph still reports exactly its original parser error text
fn malformed_graph_keeps_its_original_error() {
    // Check a truncated graph and store in outcome - Purpose: Observe the error
    let (result, _) = check_graph_text("{\"a\": ");
    // Compute the parser's own text and store in expected - Purpose: The message must be exactly what the parser says
    let expected = serde_json::from_slice::<serde_json::Value>(b"{\"a\": ").unwrap_err().to_string();
    // Check the exit code and message tail - Purpose: Unchanged error and code
    assert!(result.0 == 2 && result.2.ends_with(&format!("is not valid JSON: {}", expected)), "{:?}", result);
}

// Define a function called refused_as_repeat with a run result - Purpose: Tell whether a run ended with exit code two and the repeated key message
fn refused_as_repeat(result: (i32, String, String)) -> bool {
    // Return the verdict - Purpose: Share one strict check between the commands
    result.0 == 2 && result.2.contains("is not valid JSON: repeated key \"zz\"")
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove the other commands that read graphs (render, explain, diff, waiver audit) also refuse a repeat, since they share the one reader
fn every_graph_reading_command_refuses_a_repeat() {
    // Write the damaged graph and store in bad - Purpose: One shared input
    let bad = scratch_file("bad.json", &with_top_repeat(&committed("clean_equal_recipes", "expected_graph.json")));
    // Write the good graph and store in good - Purpose: The other side of the diff
    let good = scratch_file("good.json", &committed("clean_equal_recipes", "expected_graph.json"));
    // Name an output file and store in output - Purpose: Render needs one
    let output = scratch_file("out.dot", "");
    // Run render and check - Purpose: Render reads a graph
    assert!(refused_as_repeat(run(&["render", "--graph", &bad, "--output", &output, "--format", "dot"])));
    // Run explain and check - Purpose: Explain reads a graph
    assert!(refused_as_repeat(run(&["explain", "--graph", &bad, "--finding_identifier", "x"])));
    // Run diff with the damaged graph as base and check - Purpose: Diff reads two graphs
    assert!(refused_as_repeat(run(&["diff", "--base", &bad, "--head", &good])));
    // Run diff with the damaged graph as head and check - Purpose: Both sides are covered
    assert!(refused_as_repeat(run(&["diff", "--base", &good, "--head", &bad])));
    // Run waiver audit and check - Purpose: Waiver audit reads a graph
    assert!(refused_as_repeat(run(&["waiver_audit", "--graph", &bad])));
}

// Define a record called FakeStorage holding one stored file - Purpose: A hand-written fake of the storage boundary that counts reads
struct FakeStorage {
    // Declare the stored bytes - Purpose: What every read returns
    bytes: Vec<u8>,
    // Declare the read counter - Purpose: Prove the graph was read exactly once
    reads: std::cell::Cell<usize>,
}

// Implement the storage trait for the fake - Purpose: Let the reader use it
impl StorageAdapter for FakeStorage {
    // Define the read method - Purpose: Return the stored bytes and count the read
    fn read_bytes(&self, _location: &str) -> ToolResult<Vec<u8>> {
        // Count the read - Purpose: Record the call
        self.reads.set(self.reads.get() + 1);
        // Return the bytes - Purpose: Serve the file
        Ok(self.bytes.clone())
    }
    // Define the write method - Purpose: Satisfy the trait and refuse any write, since a refused read must write nothing
    fn write_bytes(&self, _location: &str, _bytes: &[u8]) -> ToolResult<()> {
        // Fail the test on any write - Purpose: No partial output
        panic!("a refused document must not cause a write");
    }
    // Define the existence method - Purpose: Satisfy the trait
    fn exists(&self, _location: &str) -> bool {
        // Report present - Purpose: The file exists
        true
    }
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the London-style test - Purpose: Prove the graph reader refuses a repeat through the storage boundary after one read, with the schema error kind and exit code two
fn graph_reader_refuses_a_repeat_from_a_fake_store() {
    // Build the fake and store in storage - Purpose: Hold the damaged graph
    let storage = FakeStorage { bytes: with_top_repeat(&committed("clean_equal_recipes", "expected_graph.json")).into_bytes(), reads: std::cell::Cell::new(0) };
    // Read the graph and store in outcome - Purpose: Observe the refusal
    let outcome = command_support_read_graph(&storage, "fake://graph.json", 10_000_000);
    // Take the error and store in error - Purpose: Inspect it
    let error = outcome.expect_err("the repeat must be refused");
    // Check the kind, exit code, and read count - Purpose: Existing category for bad graphs
    assert!(error.kind == ErrorKind::SchemaError && error_model_exit_code(error.kind) == 2 && storage.reads.get() == 1 && error.message.starts_with("fake://graph.json is not valid JSON: repeated key"), "{:?}", error);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove the size limit is still checked before any parsing, so an oversized graph with a repeat is refused for its size
fn size_limit_still_comes_before_parsing() {
    // Build the fake and store in storage - Purpose: Hold the damaged graph
    let storage = FakeStorage { bytes: with_top_repeat(&committed("clean_equal_recipes", "expected_graph.json")).into_bytes(), reads: std::cell::Cell::new(0) };
    // Read with a tiny limit and store in error - Purpose: Observe the refusal
    let error = command_support_read_graph(&storage, "fake://graph.json", 10).err().unwrap();
    // Check the kind and message - Purpose: Size comes first as before
    assert!(error.kind == ErrorKind::StorageError && error.message.contains("larger than maximum_input_bytes 10"), "{:?}", error);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove a JSON Lines sample with a repeated key on one line is refused, naming the line and key, while the same key on different lines is accepted
fn sample_json_lines_repeat_is_refused_per_line() {
    // Parse rows where line two repeats a key and store in outcome - Purpose: Observe the refusal
    let outcome = sample_reader_parse(b"{\"a\": 1, \"b\": 2}\n{\"a\": 1, \"a\": 3}\n", "json_lines", 0, 0);
    // Take the error and store in error - Purpose: Inspect it
    let error = outcome.expect_err("the repeat must be refused");
    // Check kind and message - Purpose: Schema error with the line number
    assert!(error.kind == ErrorKind::SchemaError && error.message.starts_with("sample data line 2 is not valid JSON: repeated key \"a\" at line 1 column"), "{:?}", error);
    // Parse rows that share keys across lines and store in table - Purpose: Only repeats within one line count
    let table = sample_reader_parse(b"{\"a\": 1}\n\n{\"a\": 2}\n", "json_lines", 0, 0).unwrap();
    // Check the table - Purpose: Output unchanged
    assert_eq!(table.row_count, 2);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove nested, array, and escaped repeats inside a JSON Lines row are refused, and a malformed line keeps its original error
fn sample_json_lines_nested_escaped_and_malformed() {
    // Check a nested repeat - Purpose: Depth must not hide a repeat
    assert!(sample_reader_parse(b"{\"a\": {\"k\": 1, \"k\": 2}}\n", "json_lines", 0, 0).is_err());
    // Check a repeat inside an array - Purpose: Arrays must not hide a repeat
    assert!(sample_reader_parse(b"{\"a\": [{\"k\": 1, \"k\": 2}]}\n", "json_lines", 0, 0).is_err());
    // Check an escaped-equal pair - Purpose: Spellings are the same key
    assert!(sample_reader_parse(b"{\"a\": 1, \"\\u0061\": 2}\n", "json_lines", 0, 0).is_err());
    // Check a malformed line and store in error - Purpose: The old message must survive
    let error = sample_reader_parse(b"{\"a\": 1}\n{\"a\": \n", "json_lines", 0, 0).err().unwrap();
    // Compute the parser's own text and store in expected - Purpose: Exact original text
    let expected = serde_json::from_str::<serde_json::Value>("{\"a\": ").unwrap_err().to_string();
    // Check the message - Purpose: Unchanged for malformed lines
    assert_eq!(error.message, format!("sample data line 2 is not valid JSON: {}", expected));
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove the check command refuses a JSON Lines sample file with a repeat, end to end, and accepts the same file without it
fn check_command_refuses_a_sample_file_with_a_repeat() {
    // Build the graph text with a JSON Lines sample and store in graph_text - Purpose: The committed graph names a comma separated sample, so switch its format
    let graph_text = committed("insufficient_sample", "expected_graph.json").replace("\"format\": \"csv\"", "\"format\": \"json_lines\"");
    // Write the graph and store in graph - Purpose: Give check a file
    let graph = scratch_file("graph.json", &graph_text);
    // Write the damaged sample and store in bad - Purpose: One repeated key on line two
    let bad = scratch_file("bad.jsonl", "{\"income\": 1}\n{\"income\": 2, \"income\": 3}\n");
    // Write the good sample and store in good - Purpose: The same file without the repeat
    let good = scratch_file("good.jsonl", "{\"income\": 1}\n{\"income\": 2}\n");
    // Run with the damaged sample and store in refused - Purpose: Observe the refusal
    let refused = run(&["check", "--graph", &graph, "--sample_data", &bad]);
    // Check the exit code and message - Purpose: Schema class refusal naming the line
    assert!(refused.0 == 2 && refused.2.contains("sample data line 2 is not valid JSON: repeated key \"income\""), "{:?}", refused);
    // Run with the good sample and store in accepted - Purpose: Observe acceptance
    let accepted = run(&["check", "--graph", &graph, "--sample_data", &good]);
    // Check it was not refused as invalid JSON - Purpose: Distinct keys go through
    assert!(!accepted.2.contains("is not valid JSON"), "{:?}", accepted);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove a JSON manifest with a repeat is refused through the strict YAML reader, at top level, nested, in an array, and as an escaped pair, and that a JSON manifest with distinct keys builds
fn json_manifest_repeats_are_refused_by_the_existing_reader() {
    // Read the committed good manifest and store in good - Purpose: A known good JSON manifest
    let good = committed("clean_equal_recipes", "manifest.json");
    // Name the output file and store in output - Purpose: Build writes a graph here
    let output = scratch_file("graph_out.json", "");
    // Build the good manifest and check - Purpose: Distinct keys are accepted
    assert_eq!(run(&["build", "--manifest", &scratch_file("good.json", &good), "--output", &output]).0, 0);
    // Loop over the damaged versions - Purpose: Cover the four placements
    for damaged in [with_top_repeat(&good), with_nested_repeat(&good), with_array_repeat(&good), good.replacen("{\n", "{\n  \"zz\": 1,\n  \"z\\u007a\": 2,\n", 1)] {
        // Build the damaged manifest and store in result - Purpose: Observe the refusal
        let result = run(&["build", "--manifest", &scratch_file("bad.json", &damaged), "--output", &output]);
        // Check the exit code and message - Purpose: Existing manifest error class
        assert!(result.0 == 2 && result.2.contains("manifest cannot be parsed: ") && result.2.contains("repeated key \"zz\""), "{:?}", result);
    }
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove a JSON waiver file and a JSON configuration file with a repeated key are refused through the strict YAML reader
fn json_waiver_and_configuration_repeats_are_refused() {
    // Write the good graph and store in graph - Purpose: Waivers are read by check
    let graph = scratch_file("graph.json", &committed("clean_equal_recipes", "expected_graph.json"));
    // Write a waiver list with a nested repeat and store in waivers - Purpose: Damaged waiver file
    let waivers = scratch_file("waivers.json", "[{\"reason\": \"a\", \"reason\": \"b\"}]");
    // Run check with it and store in result - Purpose: Observe the refusal
    let result = run(&["check", "--graph", &graph, "--waivers", &waivers]);
    // Check the exit code and message - Purpose: Existing waiver error class
    assert!(result.0 == 2 && result.2.contains("is not a list of waivers: ") && result.2.contains("repeated key \"reason\""), "{:?}", result);
    // Write a configuration with a repeat and store in configuration - Purpose: Damaged configuration file
    let configuration = scratch_file("configuration.json", "{\"minimum_sample_count\": 1, \"minimum_sample_count\": 2}");
    // Run a command with it and store in outcome - Purpose: Observe the refusal
    let outcome = run(&["--configuration", &configuration, "check", "--graph", &graph]);
    // Check the exit code and message - Purpose: Existing configuration error class
    assert!(outcome.0 == 2 && outcome.2.contains("configuration is not valid text: ") && outcome.2.contains("repeated key \"minimum_sample_count\""), "{:?}", outcome);
}

// Define a function called json_value_strategy - Purpose: Generate arbitrary JSON values whose objects have distinct keys by construction
fn json_value_strategy() -> impl Strategy<Value = serde_json::Value> {
    // Build the leaf strategy and store in leaf - Purpose: Scalars of every kind the checker meets, with arbitrary text including escapes
    let leaf = prop_oneof![Just(serde_json::Value::Null), any::<bool>().prop_map(serde_json::Value::Bool), any::<i64>().prop_map(|number| serde_json::json!(number)), any::<u64>().prop_map(|number| serde_json::json!(number)), ".*".prop_map(serde_json::Value::String)];
    // Return the recursive strategy - Purpose: Nest arrays and objects up to a modest depth
    leaf.prop_recursive(4, 48, 6, |inner| prop_oneof![prop::collection::vec(inner.clone(), 0..5).prop_map(serde_json::Value::Array), prop::collection::btree_map(".{0,6}", inner, 0..5).prop_map(|map| serde_json::Value::Object(map.into_iter().collect()))])
}

// Start the property tests - Purpose: Group the generated tests under one macro
proptest! {
    // Set the number of cases - Purpose: Keep the run short but meaningful
    #![proptest_config(ProptestConfig::with_cases(128))]
    // Mark the test - Purpose: Let the test runner find it
    #[test]
    // Define the property - Purpose: Any document with distinct keys passes the checker and parses to the same value as before, in compact and pretty forms
    fn distinct_key_documents_pass_and_parse_unchanged(value in json_value_strategy()) {
        // Loop over the compact and pretty texts - Purpose: Layout must not matter
        for text in [serde_json::to_string(&value).unwrap(), serde_json::to_string_pretty(&value).unwrap()] {
            // Check the checker accepts it - Purpose: No false refusals
            prop_assert!(repeated_json_key_checker_check_text(&text).is_ok());
            // Check the existing parser still gives the same value - Purpose: The checker changes nothing about parsing
            prop_assert_eq!(serde_json::from_str::<serde_json::Value>(&text).unwrap(), value.clone());
        }
    }
    // Mark the test - Purpose: Let the test runner find it
    #[test]
    // Define the property - Purpose: Writing any key twice in one object is always refused, wherever the object sits
    fn any_repeat_is_refused(value in json_value_strategy(), key in ".{0,8}") {
        // Encode the key and store in encoded - Purpose: Write it as valid JSON text
        let encoded = serde_json::to_string(&key).unwrap();
        // Build an object that repeats the key after a nested value and store in text - Purpose: Put the repeat at the end, behind arbitrary content
        let text = format!("[{{{}:{},{}:null}}]", encoded, serde_json::to_string(&value).unwrap(), encoded);
        // Check the refusal - Purpose: Every repeat is caught
        prop_assert!(repeated_json_key_checker_check_text(&text).is_err());
    }
}
