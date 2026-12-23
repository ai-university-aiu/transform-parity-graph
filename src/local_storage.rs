// Import the filesystem module - Purpose: Read and write local files
use std::fs;
// Import the path type - Purpose: Find the parent folder of an output
use std::path::Path;
// Import the error types - Purpose: Report filesystem failures in the tool's own classes
use crate::error_model::{error_model_new, ErrorKind, ToolResult};
// Import the storage trait - Purpose: Implement the shared interface
use crate::storage_adapter::StorageAdapter;

// Define a record called LocalStorage - Purpose: Serve plain local file paths with no account or network
pub struct LocalStorage;

// Implement StorageAdapter for LocalStorage - Purpose: Make local files usable wherever a StorageAdapter is expected
impl StorageAdapter for LocalStorage {
    // Define the read method - Purpose: Load a whole file
    fn read_bytes(&self, location: &str) -> ToolResult<Vec<u8>> {
        // Read the file and convert failures to storage errors - Purpose: Report an unreadable location with exit code three
        fs::read(location).map_err(|problem| error_model_new(ErrorKind::StorageError, &format!("cannot read {}: {}", location, problem)))
    }
    // Define the write method - Purpose: Save a whole file so readers see the old or the new file and never half of one
    fn write_bytes(&self, location: &str, bytes: &[u8]) -> ToolResult<()> {
        // Conditional block: If the location has a parent folder, then create it - Purpose: Let outputs go into new folders
        if let Some(parent) = Path::new(location).parent().filter(|folder| !folder.as_os_str().is_empty()) {
            // Create the folder and any missing parents - Purpose: Avoid a failure for a missing folder
            fs::create_dir_all(parent).map_err(|problem| error_model_new(ErrorKind::StorageError, &format!("cannot create folder for {}: {}", location, problem)))?;
        }
        // Create the temporary file name and store in temporary_location - Purpose: Write beside the target so the rename stays on one disk
        let temporary_location: String = format!("{}.partial{}", location, std::process::id());
        // Write the bytes to the temporary file - Purpose: Stage the complete content first
        fs::write(&temporary_location, bytes).map_err(|problem| error_model_new(ErrorKind::StorageError, &format!("cannot write {}: {}", location, problem)))?;
        // Rename the temporary file over the target - Purpose: Make the swap atomic
        fs::rename(&temporary_location, location).map_err(|problem| error_model_new(ErrorKind::StorageError, &format!("cannot finish writing {}: {}", location, problem)))
    }
    // Define the exists method - Purpose: Report whether a local path exists
    fn exists(&self, location: &str) -> bool {
        // Return whether the path exists - Purpose: Answer the caller
        Path::new(location).exists()
    }
}
