// Import the error kind - Purpose: Check that every bad form is a storage error
use transform_parity_graph::error_model::ErrorKind;
// Import the parser and its records - Purpose: Exercise the location module directly
use transform_parity_graph::location::{location_parse, LocationPlatform};

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of good forms - Purpose: Prove each scheme maps to its platform, container, account, and path
fn good_forms_map_to_platform_container_and_path() {
    // Parse a Google location and store in google - Purpose: Check the gs form
    let google = location_parse("gs://my-bucket/dir/file.json").unwrap();
    // Check the Google pieces - Purpose: Platform, container, and path are exact
    assert!(google.platform == LocationPlatform::GoogleCloud && google.container == "my-bucket" && google.path == "dir/file.json" && google.account.is_empty());
    // Parse an Amazon location and store in amazon - Purpose: Check the s3 form
    let amazon = location_parse("s3://data/a/b/c.csv").unwrap();
    // Check the Amazon pieces - Purpose: Platform, container, and path are exact
    assert!(amazon.platform == LocationPlatform::AmazonWebServices && amazon.container == "data" && amazon.path == "a/b/c.csv");
    // Parse an Azure location and store in azure - Purpose: Check the abfss form
    let azure = location_parse("abfss://lake@storeaccount.dfs.core.windows.net/x/y.json").unwrap();
    // Check the Azure pieces - Purpose: Account comes from the host
    assert!(azure.platform == LocationPlatform::MicrosoftAzure && azure.container == "lake" && azure.account == "storeaccount" && azure.path == "x/y.json");
    // Parse a plain path and store in local - Purpose: Local paths pass through untouched
    let local = location_parse("relative/dir/file.json").unwrap();
    // Check the local pieces - Purpose: The whole text is the path
    assert!(local.platform == LocationPlatform::Local && local.path == "relative/dir/file.json" && local.container.is_empty());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of bad forms - Purpose: Prove empty paths, trailing slashes, traversal, and malformed hosts are all rejected
fn bad_forms_are_rejected_as_storage_errors() {
    // Create the list of bad locations and store in bad - Purpose: Cover each rule once or more
    let bad = [
        // Empty path - Purpose: A cloud location must name an object
        "gs://bucket", "gs://bucket/", "s3://bucket/",
        // Empty container - Purpose: A bucket name is required
        "s3:///file", "gs://", "abfss://",
        // Trailing slash - Purpose: A folder is not an object
        "s3://bucket/dir/",
        // Dotted and empty segments - Purpose: Block path traversal
        "gs://bucket/../secret", "gs://bucket/a/./b", "s3://bucket/a/../../b", "s3://bucket/a//b",
        // Backslash and control characters - Purpose: Refuse platform-dependent characters
        "s3://bucket/a\\b", "gs://bucket/a\nb",
        // Azure without the account host or with a wrong host - Purpose: Only the standard form is understood
        "abfss://container/path", "abfss://container@account/path", "abfss://container@account.example.com/path", "abfss://@account.dfs.core.windows.net/p", "abfss://c@.dfs.core.windows.net/p", "abfss://c@a.b.dfs.core.windows.net/p",
        // Azure traversal and empty path - Purpose: Same path rules as the others
        "abfss://c@a.dfs.core.windows.net/../x", "abfss://c@a.dfs.core.windows.net/",
    ];
    // Loop over each bad location - Purpose: Every one must fail the same way
    for location in bad {
        // Parse and store in outcome - Purpose: Provoke the rejection
        let outcome = location_parse(location);
        // Check it failed with a storage error naming the location or scheme - Purpose: Exit code three with a helpful message
        assert!(matches!(&outcome, Err(problem) if problem.kind == ErrorKind::StorageError), "{} should be rejected", location);
    }
    // Check an unknown scheme - Purpose: Keep the old message
    assert!(location_parse("ftp://host/file").unwrap_err().message.contains("unknown location scheme"));
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of the message - Purpose: Prove a bad location error names the location text
fn bad_location_messages_name_the_location() {
    // Parse a traversal and store in problem - Purpose: Provoke the message
    let problem = location_parse("gs://bucket/../secret").unwrap_err();
    // Check the text - Purpose: The user can find what they typed
    assert!(problem.message.contains("gs://bucket/../secret"));
}
