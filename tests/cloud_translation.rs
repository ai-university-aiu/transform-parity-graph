// Compile this file only when a cloud feature is on - Purpose: The default build has no cloud code to test
#![cfg(feature = "cloud_storage")]
// Import the filesystem module - Purpose: Read the committed conformance files
use std::fs;
// Import shared pointers and locks - Purpose: Share simulated stores with the opener
use std::sync::{Arc, Mutex};
// Declare the shared helper module - Purpose: Reuse the capture sink
mod common;
// Import the async trait macro - Purpose: Implement the store trait by hand
use async_trait::async_trait;
// Import the boxed stream type - Purpose: Match the store trait's list signature
use futures::stream::BoxStream;
// Import the object store pieces - Purpose: Build a simulated store and a recording fake
use object_store::{memory::InMemory, path::Path, CopyOptions, Error as StoreError, GetOptions, GetResult, ListResult, MultipartUpload, ObjectMeta, ObjectStore, ObjectStoreExt, PutMultipartOptions, PutOptions, PutPayload, PutResult};
// Import the clock - Purpose: Pin the time as the conformance replay does
use transform_parity_graph::clock::FixedClock;
// Import the command line runner - Purpose: Run the whole tool over simulated cloud locations
use transform_parity_graph::command_line::command_line_run;
// Import the cloud adapter - Purpose: The code under test
use transform_parity_graph::cloud_storage::{cloud_storage_new, CloudStorage};
// Import the error kind - Purpose: Check error mapping
use transform_parity_graph::error_model::{error_model_exit_code, ErrorKind};
// Import the location platform - Purpose: Choose a store by platform
use transform_parity_graph::location::LocationPlatform;
// Import the storage trait - Purpose: Call the adapter through the shared interface
use transform_parity_graph::storage_adapter::StorageAdapter;

// Derive debug for the fake - Purpose: The store trait requires it
#[derive(Debug)]
// Define a record called RecordingStore - Purpose: A hand-written fake that logs each request and can refuse them
struct RecordingStore {
    // Declare the inner store - Purpose: Hold the simulated objects
    inner: InMemory,
    // Declare the request log - Purpose: Remember exactly which paths were requested
    log: Mutex<Vec<String>>,
    // Declare the refusal flag - Purpose: Simulate denied access
    deny: bool,
}

// Implement Display for the fake - Purpose: The store trait requires it
impl std::fmt::Display for RecordingStore {
    // Define the format method - Purpose: Print a fixed name
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Write the name - Purpose: Satisfy the trait
        write!(formatter, "RecordingStore")
    }
}

// Define a function called refusal with a path - Purpose: Build the denied error the real services report
fn refusal(path: &Path) -> StoreError {
    // Return the denied error - Purpose: Let tests check the mapping
    StoreError::PermissionDenied { path: path.to_string(), source: "secret-token-should-never-be-printed".into() }
}

// Implement the store trait for the fake - Purpose: Let the adapter use it like a real store
#[async_trait]
// Implement the store trait for the recording fake - Purpose: Let the adapter use it like a real store
impl ObjectStore for RecordingStore {
    // Define the put method - Purpose: Log the path and store the bytes
    async fn put_opts(&self, location: &Path, payload: PutPayload, options: PutOptions) -> object_store::Result<PutResult> {
        // Log the request - Purpose: London-style check of the calls
        self.log.lock().unwrap().push(format!("PUT {}", location));
        // Conditional block: If denial is on, then refuse - Purpose: Simulate missing permission
        if self.deny {
            // Return the refusal - Purpose: Provoke the mapping
            return Err(refusal(location));
        }
        // Delegate to the simulated store - Purpose: Keep the bytes
        self.inner.put_opts(location, payload, options).await
    }
    // Define the multipart method - Purpose: Required by the trait, not used by the adapter
    async fn put_multipart_opts(&self, location: &Path, options: PutMultipartOptions) -> object_store::Result<Box<dyn MultipartUpload>> {
        // Delegate to the simulated store - Purpose: Satisfy the trait
        self.inner.put_multipart_opts(location, options).await
    }
    // Define the get method - Purpose: Log the path and kind of request
    async fn get_opts(&self, location: &Path, options: GetOptions) -> object_store::Result<GetResult> {
        // Log the request - Purpose: Tell a size check from a download
        self.log.lock().unwrap().push(format!("{} {}", if options.head { "HEAD" } else { "GET" }, location));
        // Conditional block: If denial is on, then refuse - Purpose: Simulate missing permission
        if self.deny {
            // Return the refusal - Purpose: Provoke the mapping
            return Err(refusal(location));
        }
        // Delegate to the simulated store - Purpose: Serve the bytes
        self.inner.get_opts(location, options).await
    }
    // Define the delete method - Purpose: Required by the trait, not used by the adapter
    fn delete_stream(&self, locations: BoxStream<'static, object_store::Result<Path>>) -> BoxStream<'static, object_store::Result<Path>> {
        // Delegate to the simulated store - Purpose: Satisfy the trait
        self.inner.delete_stream(locations)
    }
    // Define the list method - Purpose: Required by the trait, not used by the adapter
    fn list(&self, prefix: Option<&Path>) -> BoxStream<'static, object_store::Result<ObjectMeta>> {
        // Delegate to the simulated store - Purpose: Satisfy the trait
        self.inner.list(prefix)
    }
    // Define the delimiter list method - Purpose: Required by the trait, not used by the adapter
    async fn list_with_delimiter(&self, prefix: Option<&Path>) -> object_store::Result<ListResult> {
        // Delegate to the simulated store - Purpose: Satisfy the trait
        self.inner.list_with_delimiter(prefix).await
    }
    // Define the copy method - Purpose: Required by the trait, not used by the adapter
    async fn copy_opts(&self, from: &Path, to: &Path, options: CopyOptions) -> object_store::Result<()> {
        // Delegate to the simulated store - Purpose: Satisfy the trait
        self.inner.copy_opts(from, to, options).await
    }
}

// Define a function called fake_store with the deny flag - Purpose: Build an empty recording store
fn fake_store(deny: bool) -> Arc<RecordingStore> {
    // Return the store - Purpose: Hand it to a test
    Arc::new(RecordingStore { inner: InMemory::new(), log: Mutex::new(Vec::new()), deny })
}

// Define a function called adapter_over with the stores - Purpose: Build a cloud adapter whose opener returns one given store per platform and records the container names asked for
fn adapter_over(google: Arc<RecordingStore>, amazon: Arc<RecordingStore>, azure: Arc<RecordingStore>, opened: Arc<Mutex<Vec<String>>>) -> CloudStorage {
    // Return the adapter - Purpose: Hand it to the test
    cloud_storage_new(Box::new(move |parsed| {
        // Record the container and account - Purpose: London-style check of what was opened
        opened.lock().unwrap().push(format!("{:?}:{}:{}", parsed.platform, parsed.container, parsed.account));
        // Choose the store by platform and store in chosen - Purpose: Each platform has its own simulated bucket
        let chosen: Arc<RecordingStore> = match parsed.platform { LocationPlatform::GoogleCloud => google.clone(), LocationPlatform::AmazonWebServices => amazon.clone(), _ => azure.clone() };
        // Return the store - Purpose: Satisfy the opener signature
        Ok(chosen as Arc<dyn ObjectStore>)
    }))
}

// Define a function called run_tool with the arguments and adapter - Purpose: Run the command line over the simulated cloud and return the exit code
fn run_tool(arguments: &[&str], adapter: &CloudStorage) -> i32 {
    // Create the sink and store in sink - Purpose: Capture messages
    let mut sink = common::CaptureSink::default();
    // Convert the arguments and store in words - Purpose: The runner wants owned text
    let words: Vec<String> = std::iter::once("transform_parity_graph").chain(arguments.iter().copied()).map(|word| word.to_string()).collect();
    // Run and return the code - Purpose: Report the exit code
    command_line_run(words, adapter, &FixedClock { seconds: 1798027200 }, &mut sink)
}

// Define a function called digest_hex with bytes - Purpose: Compute the lowercase hexadecimal SHA-256 digest the report quotes
fn digest_hex(bytes: &[u8]) -> String {
    // Import the hashing trait - Purpose: Use the digest interface
    use sha2::{Digest, Sha256};
    // Return the digest as hexadecimal text - Purpose: Match the report format
    Sha256::digest(bytes).iter().map(|byte| format!("{:02x}", byte)).collect()
}

// Define a function called stored_text with the store and path - Purpose: Read an object out of a simulated store as text
fn stored_text(store: &RecordingStore, path: &str) -> String {
    // Build a small runtime and store in runtime - Purpose: The store is asynchronous
    let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    // Read the bytes and return the text - Purpose: Compare with expectations
    String::from_utf8(runtime.block_on(async { store.inner.get(&Path::from(path)).await.unwrap().bytes().await.unwrap().to_vec() })).unwrap()
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the simulated four location forms test - Purpose: Prove the same input through gs, s3, and abfss style locations gives output byte-identical to the committed local expectation
fn same_input_through_each_cloud_form_gives_identical_bytes() {
    // Loop over the cases that need no companion files - Purpose: Cover a passing case and a failing gate
    for case in ["clean_equal_recipes", "exports_to_edge", "opaque_strict"] {
        // Read the manifest and expectations and store in their names - Purpose: The committed local expectation is the reference
        let manifest: String = fs::read_to_string(format!("conformance/{}/manifest.json", case)).unwrap();
        // Read the expected graph and store in expected_graph - Purpose: Byte reference for the build output
        let expected_graph: String = fs::read_to_string(format!("conformance/{}/expected_graph.json", case)).unwrap();
        // Read the expected report and store in expected_report - Purpose: Byte reference for the check output
        let expected_report: String = fs::read_to_string(format!("conformance/{}/expected_report.json", case)).unwrap();
        // Read the expected exit code and store in expected_code - Purpose: The gate result must match too
        let expected_code: i32 = fs::read_to_string(format!("conformance/{}/expected_exit_code.txt", case)).unwrap().trim().parse().unwrap();
        // Decide strictness and store in strict - Purpose: A case folder with strict.txt is replayed with the strict flag
        let strict: bool = std::path::Path::new(&format!("conformance/{}/strict.txt", case)).exists();
        // Loop over the three location prefixes - Purpose: Run the identical flow through each platform form
        for (prefix, platform) in [("gs://bucket", 0), ("s3://bucket", 1), ("abfss://lake@account.dfs.core.windows.net", 2)] {
            // Create the three stores and the open log - Purpose: One simulated bucket per platform
            let stores = [fake_store(false), fake_store(false), fake_store(false)];
            // Create the open log and store in opened - Purpose: Remember what was opened
            let opened = Arc::new(Mutex::new(Vec::new()));
            // Build the adapter - Purpose: The code under test
            let adapter = adapter_over(stores[0].clone(), stores[1].clone(), stores[2].clone(), opened.clone());
            // Upload the manifest through the adapter - Purpose: Use the write path for setup
            adapter.write_bytes(&format!("{}/in/manifest.json", prefix), manifest.as_bytes()).unwrap();
            // Run build over cloud locations - Purpose: Read the manifest and write the graph through the adapter
            assert_eq!(run_tool(&["build", "--manifest", &format!("{}/in/manifest.json", prefix), "--output", &format!("{}/out/graph.json", prefix)], &adapter), 0);
            // Name the two check locations and store in graph_location and report_location - Purpose: Read the graph and write the report through the adapter
            let (graph_location, report_location) = (format!("{}/out/graph.json", prefix), format!("{}/out/report.json", prefix));
            // Build the check words and store in words - Purpose: Add the strict flag only for strict cases
            let mut words: Vec<&str> = vec!["check", "--graph", &graph_location, "--report_output", &report_location, "--format", "json"];
            // Conditional block: If the case is strict, then add the flag - Purpose: Replay strict cases like the local suite
            if strict {
                // Add the flag - Purpose: Turn on strict mode
                words.push("--strict");
            }
            // Run check and store in code - Purpose: Use the same words as the local replay
            let code = run_tool(&words, &adapter);
            // Check the gate exit code - Purpose: Same verdict as the local run
            assert_eq!(code, expected_code, "case {} via {}", case, prefix);
            // Swap the one recorded manifest location and store in expected_here - Purpose: The graph records where the manifest was read from, the only text that may differ
            let expected_here: String = expected_graph.replace(&format!("conformance/{}/manifest.json", case), &format!("{}/in/manifest.json", prefix));
            // Compute the old and new graph digests and store in digests - Purpose: The report quotes the digest of the graph bytes, which differ only by the recorded location
            let digests: (String, String) = (digest_hex(expected_graph.as_bytes()), digest_hex(expected_here.as_bytes()));
            // Swap the digest and store in report_here - Purpose: Derive the expected report for the cloud location
            let report_here: String = expected_report.replace(&digests.0, &digests.1);
            // Check both outputs byte for byte - Purpose: The cloud path changes nothing else
            assert!(stored_text(&stores[platform], "out/graph.json") == expected_here && stored_text(&stores[platform], "out/report.json") == report_here, "case {} via {} differs from the local expectation", case, prefix);
            // Check the right container and account were opened - Purpose: Translation of the location text
            assert!(opened.lock().unwrap().iter().any(|entry| entry.contains(if platform == 2 { "MicrosoftAzure:lake:account" } else { "bucket" })));
        }
    }
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the London-style request test - Purpose: Prove exactly which paths are requested, and that the size check comes before the download
fn requests_are_exactly_head_then_get_for_reads_and_put_for_writes() {
    // Create the stores - Purpose: Only the Google one is used
    let (google, amazon, azure) = (fake_store(false), fake_store(false), fake_store(false));
    // Build the adapter - Purpose: The code under test
    let adapter = adapter_over(google.clone(), amazon, azure, Arc::new(Mutex::new(Vec::new())));
    // Write an object - Purpose: One PUT
    adapter.write_bytes("gs://bucket/a/b.json", b"hello").unwrap();
    // Read it back with a limit - Purpose: One HEAD then one GET
    assert_eq!(adapter.read_bytes_limited("gs://bucket/a/b.json", 100).unwrap(), b"hello");
    // Ask whether it exists - Purpose: One HEAD
    assert!(adapter.exists("gs://bucket/a/b.json"));
    // Check the exact log - Purpose: No other path and no other call is made
    assert_eq!(*google.log.lock().unwrap(), vec!["PUT a/b.json", "HEAD a/b.json", "GET a/b.json", "HEAD a/b.json"]);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the error mapping test - Purpose: Prove missing, denied, oversized, and bad locations all become exit code three without leaking text
fn errors_map_to_storage_errors_with_exit_code_three() {
    // Create an allowing store and a denying store - Purpose: Provoke each error
    let (open, closed) = (fake_store(false), fake_store(true));
    // Build the two adapters - Purpose: One per behavior
    let allowed = adapter_over(open.clone(), fake_store(false), fake_store(false), Arc::new(Mutex::new(Vec::new())));
    // Build the denying adapter - Purpose: Simulate missing permission
    let denied = adapter_over(closed.clone(), fake_store(false), fake_store(false), Arc::new(Mutex::new(Vec::new())));
    // Read a missing object and store in missing - Purpose: Provoke not found
    let missing = allowed.read_bytes("gs://bucket/none.json").unwrap_err();
    // Check the message and kind - Purpose: Names the location and exits with three
    assert!(missing.kind == ErrorKind::StorageError && missing.message.contains("gs://bucket/none.json") && missing.message.contains("not found") && error_model_exit_code(missing.kind) == 3);
    // Read through the denying store and store in refused - Purpose: Provoke the denial mapping
    let refused = denied.read_bytes("gs://bucket/x.json").unwrap_err();
    // Check the message hides the service text - Purpose: No secret ever appears
    assert!(refused.kind == ErrorKind::StorageError && refused.message.contains("denied or credentials are missing") && !refused.message.contains("secret-token"));
    // Write through the denying store and store in write_refused - Purpose: Writes map the same way
    assert!(denied.write_bytes("gs://bucket/x.json", b"1").unwrap_err().message.contains("denied"));
    // Check exists is false on denial - Purpose: The trait can only answer false
    assert!(!denied.exists("gs://bucket/x.json"));
    // Write a large object and read with a small limit - Purpose: Provoke the size refusal
    allowed.write_bytes("gs://bucket/big.bin", &[7u8; 64]).unwrap();
    // Read with the limit and store in oversized - Purpose: Refused after the head only
    let oversized = allowed.read_bytes_limited("gs://bucket/big.bin", 10).unwrap_err();
    // Check the message and that no GET was made - Purpose: The body was never downloaded
    assert!(oversized.message.contains("larger than maximum_input_bytes 10") && !open.log.lock().unwrap().iter().any(|line| line == "GET big.bin"));
    // Check bad locations - Purpose: Rejected before any store is opened
    assert!(allowed.read_bytes("gs://bucket/../x").unwrap_err().message.contains("bad location") && !allowed.exists("s3://bucket/dir/"));
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define the simulated store test - Purpose: Prove a graph with a repeated key stored in a simulated cloud bucket is refused with exit code two and no report is written, while the same graph without the repeat is accepted
fn graph_with_a_repeated_key_is_refused_through_the_simulated_store() {
    // Read the good graph and store in good - Purpose: A known good graph
    let good: String = fs::read_to_string("conformance/clean_equal_recipes/expected_graph.json").unwrap();
    // Damage a copy and store in bad - Purpose: Repeat one key at the top level
    let bad: String = good.replacen("{\n", "{\n  \"zz\": 1,\n  \"zz\": 2,\n", 1);
    // Create the stores and the open log - Purpose: One simulated bucket per platform
    let stores = [fake_store(false), fake_store(false), fake_store(false)];
    // Build the adapter - Purpose: The code under test
    let adapter = adapter_over(stores[0].clone(), stores[1].clone(), stores[2].clone(), Arc::new(Mutex::new(Vec::new())));
    // Upload both graphs - Purpose: Setup through the write path
    adapter.write_bytes("gs://bucket/in/bad.json", bad.as_bytes()).unwrap();
    // Upload the good graph - Purpose: Setup through the write path
    adapter.write_bytes("gs://bucket/in/good.json", good.as_bytes()).unwrap();
    // Check the damaged graph and store in refused - Purpose: Observe the refusal
    let refused = run_tool(&["check", "--graph", "gs://bucket/in/bad.json", "--report_output", "gs://bucket/out/bad_report.json", "--format", "json"], &adapter);
    // Check the exit code and that no report exists - Purpose: Schema class refusal and no partial output
    assert!(refused == 2 && !adapter.exists("gs://bucket/out/bad_report.json"));
    // Check the good graph and store in accepted - Purpose: Observe acceptance
    let accepted = run_tool(&["check", "--graph", "gs://bucket/in/good.json", "--report_output", "gs://bucket/out/good_report.json", "--format", "json"], &adapter);
    // Check the exit code and report bytes - Purpose: Output identical to the committed report
    assert!(accepted == 0 && stored_text(&stores[0], "out/good_report.json") == fs::read_to_string("conformance/clean_equal_recipes/expected_report.json").unwrap());
}
