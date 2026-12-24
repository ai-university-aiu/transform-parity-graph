// Import reference counting - Purpose: Share the opened store
use std::sync::Arc;
// Import the Google store builder and the store trait - Purpose: Build the Google client from the standard environment
use object_store::gcp::{GcpCredential, GoogleCloudStorageBuilder};
// Import the client options, static credential provider, and store trait - Purpose: Allow plain http and send an empty credential so no real credential service is ever asked
use object_store::{ClientOptions, ObjectStore, StaticCredentialProvider};
// Import the error types - Purpose: Report a store that cannot be opened
use crate::error_model::{error_model_new, ErrorKind, ToolResult};
// Import the parsed location - Purpose: Read the bucket name
use crate::location::ParsedLocation;

// Define a function called google_cloud_storage_endpoint with no parameters - Purpose: Read the standard emulator variable so the tool can be pointed at a local look-alike without any new setting of its own
fn google_cloud_storage_endpoint() -> Option<String> {
    // Read the standard emulator host variable and drop empty values - Purpose: Treat an empty variable the same as an unset one
    let host: String = std::env::var("STORAGE_EMULATOR_HOST").ok().filter(|value| !value.trim().is_empty())?;
    // Conditional block: If the host already names a scheme, keep it as written - Purpose: Accept both host:port and full URL forms of the convention
    if host.contains("://") {
        // Return the host unchanged - Purpose: Respect the scheme the user wrote
        return Some(host);
    }
    // Return the host with the plain web scheme in front - Purpose: Follow the Google convention that a bare host:port means plain http
    Some(format!("http://{}", host))
}

// Define a function called google_cloud_storage_open with the parsed location - Purpose: Open the Google bucket using the platform's standard credential search, so the core never sees a credential
pub fn google_cloud_storage_open(parsed: &ParsedLocation) -> ToolResult<Arc<dyn ObjectStore>> {
    // Create a builder from the environment with the bucket name - Purpose: Use the platform's standard settings
    let mut builder: GoogleCloudStorageBuilder = GoogleCloudStorageBuilder::from_env().with_bucket_name(&parsed.container);
    // Conditional block: If an emulator host is named, then point the builder at it without signing - Purpose: Let tests use a local look-alike that has no credentials
    if let Some(endpoint) = google_cloud_storage_endpoint() {
        // Point the builder at the emulator with an empty credential and plain http allowed - Purpose: The emulator needs no secret, and the platform credential search (which would ask a real metadata service) is never started
        builder = builder.with_base_url(&endpoint).with_credentials(Arc::new(StaticCredentialProvider::new(GcpCredential { bearer: String::new() }))).with_client_options(ClientOptions::new().with_allow_http(true));
    }
    // Build the store and map the result - Purpose: Name the location but never print the underlying error, which could hold settings
    builder.build().map(|store| Arc::new(store) as Arc<dyn ObjectStore>).map_err(|_| error_model_new(ErrorKind::StorageError, &format!("cannot open Google Cloud bucket {}: credentials or settings are missing or invalid", parsed.container)))
}
