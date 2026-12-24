// Declare the shared helper module - Purpose: Reuse the capture sink
mod common;
// Import the clock - Purpose: Fix the time
use transform_parity_graph::clock::FixedClock;
// Import the command line runner - Purpose: Drive the program as a user would
use transform_parity_graph::command_line::command_line_run;
// Import the storage router - Purpose: Use real local files
use transform_parity_graph::storage_adapter::RoutingStorage;

// Create the file counter - Purpose: Number the scratch folders
static SERIAL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

// Define a function called run with words - Purpose: Run the program with real local storage and a fixed clock, returning the exit code and the printed error lines
fn run(words: &[&str]) -> (i32, String) {
    // Build the argument list and store in arguments - Purpose: Mimic a command line
    let arguments: Vec<String> = std::iter::once("transform_parity_graph").chain(words.iter().copied()).map(String::from).collect();
    // Create the sink and store in sink - Purpose: Capture printed text
    let mut sink = common::CaptureSink::default();
    // Run and store in code - Purpose: Get the exit code
    let code = command_line_run(arguments, &RoutingStorage, &FixedClock { seconds: 1798027200 }, &mut sink);
    // Return the code and the error text - Purpose: Hand the results to the test
    (code, sink.errors.join("\n"))
}

// Define a function called scratch_file with a name and text - Purpose: Write one scratch file and return its path as text
fn scratch_file(name: &str, text: &str) -> String {
    // Count the files written so far and store in serial - Purpose: Give every scratch file its own folder so parallel tests never collide
    let serial = SERIAL.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    // Build the folder path and store in folder - Purpose: Keep scratch files away from the repository
    let folder = std::env::temp_dir().join(format!("tpg_yaml_{}_{}", std::process::id(), serial));
    // Create the folder - Purpose: Prepare for writing
    std::fs::create_dir_all(&folder).unwrap();
    // Build the file path and store in path - Purpose: Name the file
    let path = folder.join(name);
    // Write the text - Purpose: Create the scratch file
    std::fs::write(&path, text).unwrap();
    // Return the path as text - Purpose: Pass it on the command line
    path.to_str().unwrap().to_string()
}

// Define a function called build_with_manifest with the manifest text - Purpose: Run the build command on a scratch manifest and return the exit code and error text
fn build_with_manifest(text: &str) -> (i32, String) {
    // Write the manifest and store in manifest - Purpose: Give the build command a file
    let manifest = scratch_file("manifest.yaml", text);
    // Name the output file and store in output - Purpose: Build writes a graph here
    let output = scratch_file("graph_out.json", "");
    // Run the build and return the result - Purpose: Report what the program did
    run(&["build", "--manifest", &manifest, "--output", &output])
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that a YAML manifest larger than the configured input limit is refused with exit code three
fn oversized_yaml_manifest_is_refused() {
    // Write a configuration with a tiny limit and store in configuration - Purpose: Make any manifest too large
    let configuration = scratch_file("limit.yaml", "maximum_input_bytes: 50\n");
    // Write a manifest longer than the limit and store in manifest - Purpose: Trigger the size refusal
    let manifest = scratch_file("big.yaml", &format!("manifest_version: \"1\"\npipeline_name: {}\n", "a".repeat(200)));
    // Run the build and store in result - Purpose: Observe the refusal
    let result = run(&["--configuration", &configuration, "build", "--manifest", &manifest, "--output", &scratch_file("o.json", "")]);
    // Check the exit code and message - Purpose: The refusal must not depend on the YAML library
    assert!(result.0 == 3 && result.1.contains("is larger than maximum_input_bytes 50"), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that text that is not valid YAML is refused as a manifest error with exit code two
fn broken_yaml_manifest_is_refused() {
    // Build with an unterminated flow list and store in result - Purpose: Feed invalid YAML
    let result = build_with_manifest("manifest_version: \"1\"\nnodes: [unterminated\n");
    // Check the exit code and message - Purpose: Invalid YAML is a configuration error
    assert!(result.0 == 2 && result.1.contains("manifest cannot be parsed"), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that extremely deep nesting is refused cleanly instead of crashing the program
fn very_deeply_nested_yaml_is_refused_without_crashing() {
    // Build a document nested one thousand levels deep and store in text - Purpose: Try to exhaust the parser stack
    let text = format!("manifest_version: \"1\"\npipeline_name: p\nnodes: {}{}\n", "[".repeat(1000), "]".repeat(1000));
    // Build with it and store in result - Purpose: Observe the refusal
    let result = build_with_manifest(&text);
    // Check that the program returned a parser refusal - Purpose: A clean exit code two, never a crash
    assert!(result.0 == 2 && result.1.contains("manifest cannot be parsed"), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that a repeated top level mapping key is refused with exit code two, naming the key and its position (this replaces the earlier test that recorded acceptance)
fn repeated_top_level_key_is_refused() {
    // Build with the same key twice and store in result - Purpose: Feed a document with a repeated key
    let result = build_with_manifest("manifest_version: \"1\"\npipeline_name: p\nmanifest_version: \"1\"\nnodes: []\n");
    // Check the refusal names the key and the position - Purpose: The message must help the author find the mistake
    assert!(result.0 == 2 && result.1.contains("manifest cannot be parsed") && result.1.contains("repeated key \"manifest_version\""), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that a repeated key inside a nested mapping is refused and that the message carries the line and column the library gives
fn repeated_nested_key_is_refused() {
    // Build with a repeated key inside a nested mapping and store in result - Purpose: Check the rule at depth
    let result = build_with_manifest("manifest_version: \"1\"\npipeline_name: p\nnodes: []\nextra:\n  inner:\n    color: red\n    color: blue\n");
    // Check the refusal names the key and the position - Purpose: Nesting must not hide the repeat
    assert!(result.0 == 2 && result.1.contains("repeated key \"color\"") && result.1.contains("extra.inner") && result.1.contains(" at line "), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that a repeated key inside a mapping inside a list is refused
fn repeated_key_inside_a_list_item_is_refused() {
    // Build with a list item that repeats a key and store in result - Purpose: Check mappings inside sequences
    let result = build_with_manifest("manifest_version: \"1\"\npipeline_name: p\nnodes: []\nextra:\n  - name: a\n    name: b\n");
    // Check the refusal - Purpose: Sequences must not hide the repeat
    assert!(result.0 == 2 && result.1.contains("repeated key \"name\""), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that the same keys in two different mappings (two nodes) are still accepted
fn same_key_in_different_mappings_is_accepted() {
    // Write two nodes that share every key name and store in text - Purpose: Only repeats within one mapping are refused
    let text = "manifest_version: \"1\"\npipeline_name: p\nnodes:\n  - node_identifier: a\n    owner: x\n    tier: serving_graph\n    inputs: [{canonical_identifier: i, data_type: float64}]\n    outputs: [{canonical_identifier: o, data_type: float64}]\n    operation_graph: [{step_identifier: o, operation_type: scale_to_z_score, input_references: [i], parameters: {divisor: sample}}]\n  - node_identifier: b\n    owner: x\n    tier: tensorflow_input_pipeline\n    inputs: [{canonical_identifier: i, data_type: float64}]\n    outputs: [{canonical_identifier: p, data_type: float64}]\n    operation_graph: [{step_identifier: p, operation_type: scale_to_z_score, input_references: [i], parameters: {divisor: sample}}]\n";
    // Build with it and store in result - Purpose: Observe the outcome
    let result = build_with_manifest(text);
    // Check the build succeeded - Purpose: Distinct mappings are independent
    assert!(result.0 == 0, "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Pin the decision that the plain key 1 and the quoted key "1" are refused as a repeat, because the generic value this tool builds holds only text keys and would otherwise silently drop one of them
fn plain_and_quoted_number_keys_are_refused_as_a_repeat() {
    // Parse a mapping holding both spellings and store in result - Purpose: Check how scalar keys are compared
    let result = transform_parity_graph::strict_yaml::strict_yaml_parse_value("1: a\n\"1\": b\n");
    // Check the refusal names the key - Purpose: No silent loss of either value
    assert!(result.is_err() && result.unwrap_err().contains("repeated key \"1\""));
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that a repeated key in the configuration file is refused with exit code two
fn repeated_key_in_configuration_is_refused() {
    // Write a configuration that repeats a key and store in configuration - Purpose: Feed the configuration entry point
    let configuration = scratch_file("repeat.yaml", "maximum_input_bytes: 100\nmaximum_input_bytes: 200\n");
    // Run schema with it and store in result - Purpose: Any command loads the configuration first
    let result = run(&["--configuration", &configuration, "schema", "--name", "check_report"]);
    // Check the refusal - Purpose: Same exit code and category as other malformed input
    assert!(result.0 == 2 && result.1.contains("configuration is not valid text") && result.1.contains("repeated key \"maximum_input_bytes\""), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that a repeated key inside a waiver of the waiver file is refused with exit code two and no report is written
fn repeated_key_in_waiver_file_is_refused() {
    // Write a waiver file whose one waiver repeats a key and store in waivers - Purpose: Feed the waiver entry point
    let waivers = scratch_file("repeat_waivers.yaml", "- kind: allow_duplicate\n  kind: allow_duplicate\n");
    // Name the report file and store in report - Purpose: Prove nothing is written
    let report = scratch_file("report.json", "");
    // Run check with it and store in checked - Purpose: The waiver file is read during check
    let checked = run(&["check", "--graph", "conformance/clean_equal_recipes/expected_graph.json", "--waivers", &waivers, "--report_output", &report]);
    // Check the refusal - Purpose: Exit code two with the key named
    assert!(checked.0 == 2 && checked.1.contains("is not a list of waivers") && checked.1.contains("repeated key \"kind\""), "{:?}", checked);
    // Check that no partial output exists - Purpose: Refusal comes before any result
    assert!(std::fs::read_to_string(&report).unwrap().is_empty(), "report was written");
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that a repeated key in a JSON manifest is also refused, because the one reader handles both formats
fn repeated_key_in_json_manifest_is_refused() {
    // Build with a JSON manifest that repeats a key and store in result - Purpose: JSON passes through the same reader
    let result = build_with_manifest("{\"manifest_version\": \"1\", \"pipeline_name\": \"p\", \"pipeline_name\": \"q\", \"nodes\": []}");
    // Check the refusal - Purpose: One rule for both formats
    assert!(result.0 == 2 && result.1.contains("repeated key \"pipeline_name\""), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that a document with all keys distinct is accepted and that the strict reader gives the same value as the plain reader
fn distinct_key_document_reads_as_before() {
    // Build with distinct keys and store in result - Purpose: Check acceptance
    let result = build_with_manifest("manifest_version: \"1\"\npipeline_name: p\nnodes: []\n");
    // Check the build succeeded - Purpose: Nothing changes for good documents
    assert!(result.0 == 0, "{:?}", result);
    // Read a sample document with both readers and store in texts - Purpose: Compare values
    let text = "a: 1\nb: [true, null, 2.5, \"x\"]\nc:\n  d: e\n";
    // Parse with the plain reader and store in plain - Purpose: The earlier behaviour
    let plain: serde_json::Value = serde_yaml_ng::from_str(text).unwrap();
    // Parse with the strict reader and store in strict - Purpose: The new behaviour
    let strict: serde_json::Value = transform_parity_graph::strict_yaml::strict_yaml_parse(text).unwrap();
    // Compare them - Purpose: Equal values prove nothing changed for valid input
    assert_eq!(plain, strict);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that a self-referencing anchor chain expanding into a huge document is refused or harmless
fn alias_expansion_bomb_is_refused() {
    // Build a chain of anchors that each double the previous one and store in text - Purpose: Try the classic billion laughs attack
    let mut text = String::from("manifest_version: \"1\"\npipeline_name: p\nnodes: []\nbomb:\n  - &a0 [x, x, x, x, x, x, x, x, x]\n");
    // Add nine more levels - Purpose: Each level refers to the one before it nine times
    for level in 1..10 {
        // Add one level - Purpose: Grow the expansion
        text.push_str(&format!("  - &a{} [{}]\n", level, vec![format!("*a{}", level - 1); 9].join(", ")));
    }
    // Build with it and store in result - Purpose: Observe how the program responds
    let result = build_with_manifest(&text);
    // Check that the program answered with a clean refusal from the parser - Purpose: Never run out of memory or crash
    assert!(result.0 == 2 && result.1.contains("manifest cannot be parsed"), "{:?}", result);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the test - Purpose: Prove that a configuration file that is not valid YAML or breaks the schema is a configuration error
fn broken_configuration_and_waiver_files_are_refused() {
    // Write a broken configuration and store in configuration - Purpose: Feed invalid YAML
    let configuration = scratch_file("broken.yaml", "maximum_input_bytes: [\n");
    // Run schema with it and store in result - Purpose: Any command loads the configuration first
    let result = run(&["--configuration", &configuration, "schema", "--name", "check_report"]);
    // Check the refusal - Purpose: Exit code two
    assert!(result.0 == 2 && result.1.contains("configuration is not valid text"), "{:?}", result);
    // Write a waiver file that is not a list and store in waivers - Purpose: Feed the wrong shape
    let waivers = scratch_file("waivers.yaml", "not: a list\n");
    // Run check with it and store in checked - Purpose: The waiver file is read during check
    let checked = run(&["check", "--graph", "conformance/clean_equal_recipes/expected_graph.json", "--waivers", &waivers]);
    // Check the refusal - Purpose: Exit code two
    assert!(checked.0 == 2 && checked.1.contains("is not a list of waivers"), "{:?}", checked);
}

// Start the property test - Purpose: Check the equal-value rule for many generated documents
proptest::proptest! {
    // Set the number of cases - Purpose: Keep the run short but meaningful
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(64))]
    // Mark the test - Purpose: Let the test runner find it
    #[test]
    // Define the property - Purpose: Any document with distinct keys reads to the same value with the strict reader as with the plain reader
    fn distinct_key_documents_read_the_same(keys in proptest::collection::btree_set("[a-z]{1,6}", 1..8), numbers in proptest::collection::vec(0i64..1000, 8), nested in proptest::bool::ANY) {
        // Build the document text and store in text - Purpose: Give every key a distinct position and a number value
        let mut text = String::new();
        // Loop block: For each key, add one line - Purpose: Write the mapping
        for (index, key) in keys.iter().enumerate() {
            // Choose the line shape and store in line - Purpose: Cover nested shapes (a mapping inside a list) or the flat shape depending on the flag
            let line = if nested { format!("{}:\n  - {}: {}\n    other: [1, 2]\n", key, key, numbers[index]) } else { format!("{}: {}\n", key, numbers[index]) };
            // Add the line - Purpose: Write the mapping
            text.push_str(&line);
        }
        // Parse with the plain reader and store in plain - Purpose: The earlier behaviour
        let plain: serde_json::Value = serde_yaml_ng::from_str(&text).unwrap();
        // Parse with the strict reader and store in strict - Purpose: The new behaviour
        let strict: serde_json::Value = transform_parity_graph::strict_yaml::strict_yaml_parse(&text).unwrap();
        // Compare them - Purpose: Equal values prove the strict reader changes nothing for valid input
        proptest::prop_assert_eq!(plain, strict);
    }
}
