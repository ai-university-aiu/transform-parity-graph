// Import reference counting - Purpose: Share the opened store
use std::sync::Arc;
// Import the Amazon store builder and the store trait - Purpose: Build the Amazon client from the standard environment
use object_store::{aws::AmazonS3Builder, ObjectStore};
// Import the error types - Purpose: Report a store that cannot be opened
use crate::error_model::{error_model_new, ErrorKind, ToolResult};
// Import the parsed location - Purpose: Read the bucket name
use crate::location::ParsedLocation;

// Define a function called amazon_s3_storage_open with the parsed location - Purpose: Open the Amazon bucket using the platform's standard credential search, so the core never sees a credential
pub fn amazon_s3_storage_open(parsed: &ParsedLocation) -> ToolResult<Arc<dyn ObjectStore>> {
    // Build the store from the environment and bucket and map the result - Purpose: Name the location but never print the underlying error, which could hold settings
    AmazonS3Builder::from_env().with_bucket_name(&parsed.container).build().map(|store| Arc::new(store) as Arc<dyn ObjectStore>).map_err(|_| error_model_new(ErrorKind::StorageError, &format!("cannot open Amazon S3 bucket {}: credentials or settings are missing or invalid", parsed.container)))
}
