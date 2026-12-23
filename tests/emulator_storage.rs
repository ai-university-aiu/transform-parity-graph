// Compile this file only when at least one cloud feature is on - Purpose: Keep the default build and test run free of cloud code
#![cfg(feature = "cloud_common")]
// Import the file system module - Purpose: Read the conformance fixtures
use std::fs;
// Import the process module - Purpose: Run the administration helper that creates and deletes buckets
use std::io::Write;
// Import the process types - Purpose: Run the helper and feed it bytes
use std::process::{Command, Stdio};
// Import the one-time guard - Purpose: Set the emulator environment variables only once for the whole test process
use std::sync::Once;
// Import the shared test helpers - Purpose: Capture printed output
mod common;
// Import the clock, command runner, error mapping, storage trait, and real routing adapter - Purpose: Exercise the same code paths the program uses
// Import the fixed clock - Purpose: Keep report text deterministic
use transform_parity_graph::clock::FixedClock;
// Import the command runner - Purpose: Run the real command line
use transform_parity_graph::command_line::command_line_run;
// Import the error mapping - Purpose: Check the exit code of storage errors
use transform_parity_graph::error_model::{error_model_exit_code, ErrorKind};
// Import the routing adapter and trait - Purpose: Use the real adapter the program uses
use transform_parity_graph::storage_adapter::{RoutingStorage, StorageAdapter};

// Declare the one-time guard - Purpose: Make the environment setup run exactly once even with parallel tests
static ENVIRONMENT: Once = Once::new();

// Define a function called emulators_enabled with no parameters - Purpose: Skip cleanly unless the person asked for emulator tests, so cargo test stays hermetic
fn emulators_enabled(name: &str) -> bool {
    // Read the switch variable - Purpose: Decide whether to talk to the emulators
    let enabled: bool = std::env::var("EMULATOR_TESTS").map(|value| value == "1").unwrap_or(false);
    // Conditional block: If the switch is off, then print a note - Purpose: Tell the reader why nothing ran
    if !enabled {
        // Print the skip note - Purpose: Make the skip visible instead of silent
        println!("skipping {}: set EMULATOR_TESTS=1 to run against the local emulators", name);
    }
    // Return the decision - Purpose: Let the caller stop early
    enabled
}

// Define a function called prepare_environment with no parameters - Purpose: Point the three real adapters at the local emulators using each platform's own standard variables
fn prepare_environment() {
    // Run the setup once - Purpose: Environment variables are shared by every test thread
    ENVIRONMENT.call_once(|| {
        // Point the Amazon adapter at the local look-alike with dummy keys, path-style addressing, and plain http - Purpose: The look-alike accepts any key
        for (key, value) in [("AWS_ENDPOINT", "http://127.0.0.1:5001"), ("AWS_ACCESS_KEY_ID", "testing"), ("AWS_SECRET_ACCESS_KEY", "testing"), ("AWS_REGION", "us-east-1"), ("AWS_ALLOW_HTTP", "true"), ("AWS_VIRTUAL_HOSTED_STYLE_REQUEST", "false")] {
            // Set the variable - Purpose: The adapter reads it through from_env
            std::env::set_var(key, value);
        }
        // Point the Google adapter at the local look-alike with the standard emulator variable - Purpose: Exercise the documented emulator convention
        std::env::set_var("STORAGE_EMULATOR_HOST", "127.0.0.1:4443");
        // Switch the Azure adapter to the standard emulator setting - Purpose: Use the published development account and key against the local blob service
        std::env::set_var("AZURE_STORAGE_USE_EMULATOR", "true");
    });
}

// Define a record called Bucket - Purpose: Own one uniquely named bucket or container and delete it when the test ends
struct Bucket {
    // Declare the helper platform word - Purpose: Tell the administration helper which emulator to call
    platform: &'static str,
    // Declare the bucket name - Purpose: Build location strings
    name: String,
}

// Implement Bucket - Purpose: Group creation and location building
impl Bucket {
    // Define a function called create with a platform word - Purpose: Make a fresh uniquely named bucket for this test run
    fn create(platform: &'static str) -> Bucket {
        // Prepare the environment - Purpose: Make the adapters see the emulators
        prepare_environment();
        // Build a unique name that starts with the tool name - Purpose: Share the emulators safely with other builders
        let name: String = format!("transform-parity-graph-{}-{}", platform, std::process::id());
        // Create the bucket through the helper - Purpose: The tool itself never creates buckets
        let status = Command::new("python3").args(["-I", "tests/support/emulator_admin.py", "create", platform, &name]).output().expect("python3 must be available to run the emulator tests");
        // Check the helper succeeded - Purpose: Fail loudly if an emulator does not answer
        assert!(status.status.success(), "could not create {} {}: is the emulator running?", platform, name);
        // Return the owned bucket - Purpose: Let the test use it
        Bucket { platform, name }
    }
    // Define a function called writable with no parameters - Purpose: Say whether the tool's own write path can be tested against this emulator
    fn writable(&self) -> bool {
        // Return false only for Google - Purpose: fake-gcs-server does not accept the XML upload request the adapter sends, so seeding uses its JSON interface instead
        self.platform != "gs"
    }
    // Define a function called seed with a path and bytes - Purpose: Put test input into the bucket, through the tool when it can write and through the emulator's own interface when it cannot
    fn seed(&self, path: &str, bytes: &[u8]) {
        // Conditional block: If the tool can write here, then use its own adapter - Purpose: Exercise the real write path wherever the emulator allows
        if self.writable() {
            // Write through the adapter - Purpose: Test the real write path
            RoutingStorage.write_bytes(&self.location(path), bytes).unwrap();
            // Return early - Purpose: Nothing more to do
            return;
        }
        // Start the helper with the bytes on standard input - Purpose: Upload through the emulator's JSON interface
        let mut child = Command::new("python3").args(["-I", "tests/support/emulator_admin.py", "put", self.platform, &self.name, path]).stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
        // Send the bytes - Purpose: Provide the object body
        child.stdin.take().unwrap().write_all(bytes).unwrap();
        // Wait and check success - Purpose: Fail loudly if the seed did not land
        assert!(child.wait().unwrap().success(), "could not seed {}", path);
    }
    // Define a function called location with a path - Purpose: Build the tool's own location text for an object in this bucket
    fn location(&self, path: &str) -> String {
        // Conditional block: Choose the scheme form for the platform - Purpose: Use the exact forms the tool accepts
        match self.platform {
            // Build the Google form - Purpose: gs://bucket/path
            "gs" => format!("gs://{}/{}", self.name, path),
            // Build the Amazon form - Purpose: s3://bucket/path
            "s3" => format!("s3://{}/{}", self.name, path),
            // Build the Azure form with the development account - Purpose: abfss://container@account.dfs.core.windows.net/path
            _ => format!("abfss://{}@devstoreaccount1.dfs.core.windows.net/{}", self.name, path),
        }
    }
}

// Implement Drop for Bucket - Purpose: Delete what the test created even when an assertion fails
impl Drop for Bucket {
    // Define the drop method - Purpose: Clean up the shared emulator
    fn drop(&mut self) {
        // Delete the bucket and ignore the outcome - Purpose: Cleanup must never hide the real test result
        let _ = Command::new("python3").args(["-I", "tests/support/emulator_admin.py", "delete", self.platform, &self.name]).output();
    }
}

// Define a function called run_tool with arguments - Purpose: Run the real command line through the real routing adapter and return the exit code
fn run_tool(arguments: &[&str]) -> i32 {
    // Create a capture sink - Purpose: Keep printed output out of the test log
    let mut sink = common::CaptureSink::default();
    // Build the argument list with the program name first - Purpose: Match what the operating system passes
    let words: Vec<String> = std::iter::once("transform_parity_graph").chain(arguments.iter().copied()).map(|word| word.to_string()).collect();
    // Run the command line - Purpose: Exercise the real adapter end to end
    command_line_run(words, &RoutingStorage, &FixedClock { seconds: 1798027200 }, &mut sink)
}

// Define a function called digest_hex with bytes - Purpose: Compute the digest the report records for a graph
fn digest_hex(bytes: &[u8]) -> String {
    // Import the hashing trait - Purpose: Use the same hash the tool uses
    use sha2::{Digest, Sha256};
    // Return the lowercase hexadecimal digest - Purpose: Match the report text
    Sha256::digest(bytes).iter().map(|byte| format!("{:02x}", byte)).collect()
}

// Define a function called check_storage_basics with a bucket - Purpose: Test write and read back, exists, missing object, and oversized object against one emulator
fn check_storage_basics(bucket: &Bucket) {
    // Create the real routing adapter - Purpose: Test the same adapter the program uses
    let adapter = RoutingStorage;
    // Create a payload with every byte value - Purpose: Prove the round trip is byte for byte
    let payload: Vec<u8> = (0..=255u8).cycle().take(3000).collect();
    // Write the object - Purpose: Put bytes into the emulator
    bucket.seed("basics/payload.bin", &payload);
    // Read the object back and compare - Purpose: Prove a byte for byte round trip
    assert_eq!(adapter.read_bytes(&bucket.location("basics/payload.bin")).unwrap(), payload);
    // Check existence for a present and an absent object - Purpose: Prove exists answers true and false correctly
    assert!(adapter.exists(&bucket.location("basics/payload.bin")) && !adapter.exists(&bucket.location("basics/none.bin")));
    // Read a missing object - Purpose: Prove the tool's storage error with exit code three
    let missing = adapter.read_bytes(&bucket.location("basics/none.bin")).unwrap_err();
    // Check the error class, exit code, and that it names the location - Purpose: Match the tool's error contract
    assert!(missing.kind == ErrorKind::StorageError && error_model_exit_code(missing.kind) == 3 && missing.message.contains("basics/none.bin"));
    // Read the object with a limit smaller than its size - Purpose: Prove an oversized object is refused
    let oversized = adapter.read_bytes_limited(&bucket.location("basics/payload.bin"), 100).unwrap_err();
    // Check the refusal message and exit code - Purpose: Match the tool's size-limit contract
    assert!(oversized.message.contains("larger than maximum_input_bytes 100") && error_model_exit_code(oversized.kind) == 3);
    // Read it again with a generous limit - Purpose: Prove the limit does not refuse objects that fit
    assert_eq!(adapter.read_bytes_limited(&bucket.location("basics/payload.bin"), 10_000).unwrap().len(), 3000);
    // Run the command on a missing graph - Purpose: Prove the whole program exits with three
    assert_eq!(run_tool(&["check", "--graph", &bucket.location("basics/absent_graph.json"), "--format", "json"]), 3);
}

// Define a function called check_headline_parity with a bucket - Purpose: Run build and check on the emulator and compare with the local conformance expectations
fn check_headline_parity(bucket: &Bucket) {
    // Loop over three conformance cases - Purpose: Cover a pass, a finding, and the strict opaque case
    for case in ["clean_equal_recipes", "exports_to_edge", "opaque_strict"] {
        // Read the local fixtures - Purpose: Provide the manifest and the expected local outputs
        let manifest: String = fs::read_to_string(format!("conformance/{}/manifest.json", case)).unwrap();
        // Read the expected graph - Purpose: Compare the emulator graph against the local result
        let expected_graph: String = fs::read_to_string(format!("conformance/{}/expected_graph.json", case)).unwrap();
        // Read the expected report - Purpose: Compare the emulator report against the local result
        let expected_report: String = fs::read_to_string(format!("conformance/{}/expected_report.json", case)).unwrap();
        // Read the expected exit code - Purpose: Compare exit codes
        let expected_code: i32 = fs::read_to_string(format!("conformance/{}/expected_exit_code.txt", case)).unwrap().trim().parse().unwrap();
        // Find out whether the case runs strict - Purpose: Pass the same flags the local run used
        let strict: bool = std::path::Path::new(&format!("conformance/{}/strict.txt", case)).exists();
        // Choose where outputs go - Purpose: Use the bucket when the tool can write there, and a private local folder when the emulator cannot accept writes
        let scratch: String = format!("{}/transform_parity_graph_emulator_{}_{}", std::env::temp_dir().display(), std::process::id(), bucket.platform);
        // Create the private folder - Purpose: Hold outputs for platforms whose emulator cannot be written through the tool
        fs::create_dir_all(&scratch).unwrap();
        // Choose the input, graph, and report locations - Purpose: Keep cases apart inside one bucket
        let (input, bucket_graph, bucket_report) = (bucket.location(&format!("{}/in/manifest.json", case)), bucket.location(&format!("{}/out/graph.json", case)), bucket.location(&format!("{}/out/report.json", case)));
        // Pick the real output locations - Purpose: Local files stand in for writes the emulator cannot take
        let (graph, report) = if bucket.writable() { (bucket_graph.clone(), bucket_report) } else { (format!("{}/{}_graph.json", scratch, case), format!("{}/{}_report.json", scratch, case)) };
        // Upload the manifest - Purpose: Put the input into the emulator
        bucket.seed(&format!("{}/in/manifest.json", case), manifest.as_bytes());
        // Build the graph from the emulator manifest - Purpose: Run the first headline command
        assert_eq!(run_tool(&["build", "--manifest", &input, "--output", &graph]), 0);
        // Conditional block: If the graph is local, then seed it into the emulator and check from there - Purpose: Still read the graph through the emulator adapter
        let graph: String = if bucket.writable() { graph } else { bucket.seed(&format!("{}/out/graph.json", case), &fs::read(&graph).unwrap()); bucket_graph };
        // Assemble the check arguments - Purpose: Run the second headline command
        let mut words: Vec<&str> = vec!["check", "--graph", &graph, "--report_output", &report, "--format", "json"];
        // Conditional block: If the case is strict, then add the strict flag - Purpose: Match the local run
        if strict {
            // Add the flag - Purpose: Same behaviour as local
            words.push("--strict");
        }
        // Run the check and compare the exit code - Purpose: Exit codes must match the local result
        assert_eq!(run_tool(&words), expected_code, "case {} exit code", case);
        // Replace only the location text in the expected graph - Purpose: Compare modulo the location, as the earlier simulated tests do
        let expected_here: String = expected_graph.replace(&format!("conformance/{}/manifest.json", case), &input);
        // Replace the graph digest in the expected report - Purpose: The digest follows the changed location text
        let report_here: String = expected_report.replace(&digest_hex(expected_graph.as_bytes()), &digest_hex(expected_here.as_bytes()));
        // Read back the emulator outputs - Purpose: Compare byte for byte
        let got_graph: Vec<u8> = RoutingStorage.read_bytes(&graph).unwrap();
        // Read back the report - Purpose: Compare byte for byte
        let got_report: Vec<u8> = RoutingStorage.read_bytes(&report).unwrap();
        // Remove the private folder - Purpose: Leave nothing behind
        let _ = fs::remove_dir_all(&scratch);
        // Compare both outputs with the local expectation - Purpose: Prove the emulator result equals the local result
        assert!(got_graph == expected_here.as_bytes() && got_report == report_here.as_bytes(), "case {} differs from the local expectation", case);
    }
}

// Define a function called run_platform with a platform word - Purpose: Run every check for one platform and clean up
fn run_platform(platform: &'static str) {
    // Create the bucket - Purpose: Own a unique bucket for this run
    let bucket: Bucket = Bucket::create(platform);
    // Run the basic storage checks - Purpose: Cover write, read, exists, missing, and oversized
    check_storage_basics(&bucket);
    // Run the headline parity checks - Purpose: Cover build and check against local expectations
    check_headline_parity(&bucket);
}

// Mark the test as Google-only - Purpose: Build only with the Google feature
#[cfg(feature = "google_cloud")]
// Declare a test - Purpose: Run the Google adapter against fake-gcs-server
#[test]
// Define the test function - Purpose: Name the test for the report
fn google_cloud_adapter_against_fake_gcs_server() {
    // Conditional block: If emulator tests are on, then run them - Purpose: Skip cleanly otherwise
    if emulators_enabled("google_cloud") {
        // Run the platform checks - Purpose: Exercise the real adapter
        run_platform("gs");
    }
}

// Mark the test as Amazon-only - Purpose: Build only with the Amazon feature
#[cfg(feature = "amazon_web_services")]
// Declare a test - Purpose: Run the Amazon adapter against moto
#[test]
// Define the test function - Purpose: Name the test for the report
fn amazon_s3_adapter_against_moto() {
    // Conditional block: If emulator tests are on, then run them - Purpose: Skip cleanly otherwise
    if emulators_enabled("amazon_web_services") {
        // Run the platform checks - Purpose: Exercise the real adapter
        run_platform("s3");
    }
}

// Mark the test as Azure-only - Purpose: Build only with the Azure feature
#[cfg(feature = "microsoft_azure")]
// Declare a test - Purpose: Run the Azure adapter against Azurite
#[test]
// Define the test function - Purpose: Name the test for the report
fn microsoft_azure_adapter_against_azurite() {
    // Conditional block: If emulator tests are on, then run them - Purpose: Skip cleanly otherwise
    if emulators_enabled("microsoft_azure") {
        // Run the platform checks - Purpose: Exercise the real adapter
        run_platform("azure");
    }
}
