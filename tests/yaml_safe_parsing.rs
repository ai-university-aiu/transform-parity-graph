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
// Define the test - Purpose: Pin the recorded behaviour for a repeated mapping key, which the reader accepts, so a library change cannot alter it unnoticed
fn duplicate_keys_keep_their_recorded_behaviour() {
    // Build with the same key twice and store in result - Purpose: Feed a document with a repeated key
    let result = build_with_manifest("manifest_version: \"1\"\npipeline_name: p\nmanifest_version: \"1\"\nnodes: []\n");
    // Check the build succeeded - Purpose: The recorded behaviour is acceptance with exit code zero
    assert!(result.0 == 0, "{:?}", result);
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
