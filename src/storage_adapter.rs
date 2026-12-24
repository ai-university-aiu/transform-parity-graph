// Import the error types - Purpose: Report storage failures in the tool's own classes
use crate::error_model::{error_model_new, ErrorKind, ToolError, ToolResult};
// Import the local adapter - Purpose: Serve plain local paths
use crate::local_storage::LocalStorage;
// Import the location parser - Purpose: Turn location text into a platform, container, and path once at the edge
use crate::location::{location_parse, location_platform_feature, LocationPlatform, ParsedLocation};

// Define a trait called StorageAdapter - Purpose: Hide which platform holds a file so the core only ever sees bytes
pub trait StorageAdapter {
    // Declare a method that reads all bytes at a location - Purpose: Let the core load manifests, graphs, and samples
    fn read_bytes(&self, location: &str) -> ToolResult<Vec<u8>>;
    // Declare a method that writes all bytes at a location atomically - Purpose: Let the core save outputs without half-written files
    fn write_bytes(&self, location: &str, bytes: &[u8]) -> ToolResult<()>;
    // Declare a method that tells whether a location exists - Purpose: Let callers check before reading
    fn exists(&self, location: &str) -> bool;
    // Declare a method that reads a location but refuses one larger than a limit - Purpose: Let an adapter check the size before it pulls a large object into memory
    fn read_bytes_limited(&self, location: &str, limit: u64) -> ToolResult<Vec<u8>> {
        // Read the bytes and store in bytes - Purpose: The default reads first because a plain adapter has nothing cheaper to ask
        let bytes: Vec<u8> = self.read_bytes(location)?;
        // Conditional block: If the file is larger than the limit, then fail - Purpose: Bound memory use on hostile input
        if bytes.len() as u64 > limit {
            // Return a storage error naming the limit - Purpose: Tell the user how to raise the ceiling
            return Err(storage_adapter_size_error(location, limit));
        }
        // Return the bytes - Purpose: Hand the file to the caller
        Ok(bytes)
    }
}

// Define a record called RoutingStorage - Purpose: Choose the adapter that matches the scheme of each location
pub struct RoutingStorage;

// Define a function called storage_adapter_size_error with the location and limit - Purpose: Build the one message used whenever an input is too large
pub fn storage_adapter_size_error(location: &str, limit: u64) -> ToolError {
    // Return a storage error naming the limit - Purpose: Tell the user how to raise the ceiling
    error_model_new(ErrorKind::StorageError, &format!("{} is larger than maximum_input_bytes {}", location, limit))
}

// Define a function called storage_adapter_not_built_error with the platform - Purpose: Say honestly that this build has no adapter for a platform
pub fn storage_adapter_not_built_error(platform: LocationPlatform) -> ToolError {
    // Return a storage error naming the feature - Purpose: Tell the user how to rebuild, and never guess at an adapter
    error_model_new(ErrorKind::StorageError, &format!("this location scheme has no adapter in this build; rebuild with the feature {} or use a local path", location_platform_feature(platform)))
}

// Define a function called storage_adapter_is_local with the location - Purpose: Decide whether a location is a plain local path
pub fn storage_adapter_is_local(location: &str) -> bool {
    // Return true when the location has no scheme separator - Purpose: Treat everything without :// as local
    !location.contains("://")
}

// Define a function called storage_adapter_choose with the location - Purpose: Pick the one adapter that serves a location, or explain why none can
fn storage_adapter_choose(location: &str) -> ToolResult<Box<dyn StorageAdapter>> {
    // Conditional block: If the location is a plain path, then use the local adapter - Purpose: Keep local behavior exactly as before
    if storage_adapter_is_local(location) {
        // Return the local adapter - Purpose: Serve the plain path
        return Ok(Box::new(LocalStorage));
    }
    // Parse the location and store in parsed - Purpose: Reject bad forms and unknown schemes before any adapter is built
    let parsed: ParsedLocation = location_parse(location)?;
    // Compile the next line only when a cloud feature is on - Purpose: Ask the platform area, which exists only when a cloud feature is built
    #[cfg(feature = "cloud_storage")]
    // Choose the cloud adapter and store in chosen - Purpose: Serve the platform or explain why this build cannot
    let chosen: ToolResult<Box<dyn StorageAdapter>> = crate::platform_adapters::platform_adapters_choose(parsed.platform);
    // Compile the next line only when no cloud feature is on - Purpose: The default build has no cloud code at all
    #[cfg(not(feature = "cloud_storage"))]
    // Refuse the cloud location and store in chosen - Purpose: Never fall back to guessing
    let chosen: ToolResult<Box<dyn StorageAdapter>> = Err(storage_adapter_not_built_error(parsed.platform));
    // Return the choice - Purpose: Hand the adapter or the refusal to the caller
    chosen
}

// Implement StorageAdapter for RoutingStorage - Purpose: Let the program use one storage object for every location
impl StorageAdapter for RoutingStorage {
    // Define the read method - Purpose: Route reads by scheme
    fn read_bytes(&self, location: &str) -> ToolResult<Vec<u8>> {
        // Choose the adapter and read - Purpose: Never guess at an adapter that does not exist
        storage_adapter_choose(location)?.read_bytes(location)
    }
    // Define the limited read method - Purpose: Route limited reads so a cloud adapter can check the size first
    fn read_bytes_limited(&self, location: &str, limit: u64) -> ToolResult<Vec<u8>> {
        // Choose the adapter and read with the limit - Purpose: Let each adapter apply the ceiling in the cheapest way it can
        storage_adapter_choose(location)?.read_bytes_limited(location, limit)
    }
    // Define the write method - Purpose: Route writes by scheme
    fn write_bytes(&self, location: &str, bytes: &[u8]) -> ToolResult<()> {
        // Choose the adapter and write - Purpose: Never guess at an adapter that does not exist
        storage_adapter_choose(location)?.write_bytes(location, bytes)
    }
    // Define the exists method - Purpose: Route existence checks by scheme
    fn exists(&self, location: &str) -> bool {
        // Return whether the chosen adapter says the location exists - Purpose: Report false for locations with no adapter
        storage_adapter_choose(location).map(|adapter| adapter.exists(location)).unwrap_or(false)
    }
}

// Define a function called storage_adapter_read_limited with the adapter, location, and byte limit - Purpose: Read a file and refuse it when it is larger than the configured ceiling
pub fn storage_adapter_read_limited(adapter: &dyn StorageAdapter, location: &str, limit: u64) -> ToolResult<Vec<u8>> {
    // Return the limited read from the adapter - Purpose: Let the adapter check the size before reading when it can
    adapter.read_bytes_limited(location, limit)
}
