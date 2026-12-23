// Import the error types - Purpose: Report storage failures in the tool's own classes
use crate::error_model::{error_model_new, ErrorKind, ToolError, ToolResult};
// Import the local adapter - Purpose: Serve plain local paths
use crate::local_storage::LocalStorage;

// Define a trait called StorageAdapter - Purpose: Hide which platform holds a file so the core only ever sees bytes
pub trait StorageAdapter {
    // Declare a method that reads all bytes at a location - Purpose: Let the core load manifests, graphs, and samples
    fn read_bytes(&self, location: &str) -> ToolResult<Vec<u8>>;
    // Declare a method that writes all bytes at a location atomically - Purpose: Let the core save outputs without half-written files
    fn write_bytes(&self, location: &str, bytes: &[u8]) -> ToolResult<()>;
    // Declare a method that tells whether a location exists - Purpose: Let callers check before reading
    fn exists(&self, location: &str) -> bool;
}

// Define a record called RoutingStorage - Purpose: Choose the adapter that matches the scheme of each location
pub struct RoutingStorage;

// Define a function called storage_adapter_scheme_error with the location - Purpose: Explain why a cloud or unknown scheme cannot be used in this release
fn storage_adapter_scheme_error(location: &str) -> ToolError {
    // Conditional block: If the location uses a known cloud scheme, then say it is not built - Purpose: Be honest that cloud adapters are absent in version 0.1.0
    if location.starts_with("gs://") || location.starts_with("s3://") || location.starts_with("abfss://") {
        // Return a storage error naming the scheme - Purpose: Tell the user to use a local path for now
        return error_model_new(ErrorKind::StorageError, "this location scheme has no adapter in version 0.1.0; use a local path");
    }
    // Return a storage error for an unknown scheme - Purpose: Reject locations nobody can serve
    error_model_new(ErrorKind::StorageError, "unknown location scheme; use a local path")
}

// Define a function called storage_adapter_is_local with the location - Purpose: Decide whether a location is a plain local path
pub fn storage_adapter_is_local(location: &str) -> bool {
    // Return true when the location has no scheme separator - Purpose: Treat everything without :// as local
    !location.contains("://")
}

// Implement StorageAdapter for RoutingStorage - Purpose: Let the program use one storage object for every location
impl StorageAdapter for RoutingStorage {
    // Define the read method - Purpose: Route reads by scheme
    fn read_bytes(&self, location: &str) -> ToolResult<Vec<u8>> {
        // Conditional block: If the location is not local, then fail - Purpose: Never guess at an adapter that does not exist
        if !storage_adapter_is_local(location) {
            // Return the scheme error - Purpose: Report the unsupported scheme
            return Err(storage_adapter_scheme_error(location));
        }
        // Delegate to the local adapter - Purpose: Serve the plain path
        LocalStorage.read_bytes(location)
    }
    // Define the write method - Purpose: Route writes by scheme
    fn write_bytes(&self, location: &str, bytes: &[u8]) -> ToolResult<()> {
        // Conditional block: If the location is not local, then fail - Purpose: Never guess at an adapter that does not exist
        if !storage_adapter_is_local(location) {
            // Return the scheme error - Purpose: Report the unsupported scheme
            return Err(storage_adapter_scheme_error(location));
        }
        // Delegate to the local adapter - Purpose: Serve the plain path
        LocalStorage.write_bytes(location, bytes)
    }
    // Define the exists method - Purpose: Route existence checks by scheme
    fn exists(&self, location: &str) -> bool {
        // Return true only for an existing local path - Purpose: Report false for locations with no adapter
        storage_adapter_is_local(location) && LocalStorage.exists(location)
    }
}

// Define a function called storage_adapter_read_limited with the adapter, location, and byte limit - Purpose: Read a file and refuse it when it is larger than the configured ceiling
pub fn storage_adapter_read_limited(adapter: &dyn StorageAdapter, location: &str, limit: u64) -> ToolResult<Vec<u8>> {
    // Read the bytes and store in bytes - Purpose: Fetch the file through the adapter
    let bytes: Vec<u8> = adapter.read_bytes(location)?;
    // Conditional block: If the file is larger than the limit, then fail - Purpose: Bound memory use on hostile input
    if bytes.len() as u64 > limit {
        // Return a storage error naming the limit - Purpose: Tell the user how to raise the ceiling
        return Err(error_model_new(ErrorKind::StorageError, &format!("{} is larger than maximum_input_bytes {}", location, limit)));
    }
    // Return the bytes - Purpose: Hand the file to the caller
    Ok(bytes)
}
