// Import reference counting - Purpose: Share the opened store
use std::sync::Arc;
// Import the Azure store builder and the store trait - Purpose: Build the Azure client from the standard environment
use object_store::{azure::MicrosoftAzureBuilder, ObjectStore};
// Import the error types - Purpose: Report a store that cannot be opened
use crate::error_model::{error_model_new, ErrorKind, ToolResult};
// Import the parsed location - Purpose: Read the container and account names
use crate::location::ParsedLocation;

// Define a function called azure_blob_storage_open with the parsed location - Purpose: Open the Azure container using the platform's standard credential search, so the core never sees a credential
pub fn azure_blob_storage_open(parsed: &ParsedLocation) -> ToolResult<Arc<dyn ObjectStore>> {
    // Build the store from the environment, account, and container and map the result - Purpose: Name the location but never print the underlying error, which could hold settings
    MicrosoftAzureBuilder::from_env().with_account(&parsed.account).with_container_name(&parsed.container).build().map(|store| Arc::new(store) as Arc<dyn ObjectStore>).map_err(|_| error_model_new(ErrorKind::StorageError, &format!("cannot open Azure container {}: credentials or settings are missing or invalid", parsed.container)))
}
