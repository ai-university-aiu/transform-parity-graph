// Import reference counting - Purpose: Share one store between the open call and the async work
use std::sync::Arc;
// Import the object store traits and types - Purpose: Talk to any store through one vendor-neutral interface
use object_store::{path::Path, Error as StoreError, ObjectStore, ObjectStoreExt, PutPayload};
// Import the error types - Purpose: Report cloud failures in the tool's own classes
use crate::error_model::{error_model_new, ErrorKind, ToolError, ToolResult};
// Import the location parser - Purpose: Split a location into container and path
use crate::location::{location_parse, ParsedLocation};
// Import the storage trait and size message - Purpose: Implement the shared interface
use crate::storage_adapter::{storage_adapter_size_error, StorageAdapter};

// Define a type called StoreOpener - Purpose: Name the function that opens a store for one parsed location, so tests can swap in a simulated store
pub type StoreOpener = Box<dyn Fn(&ParsedLocation) -> ToolResult<Arc<dyn ObjectStore>>>;

// Define a record called CloudStorage - Purpose: Serve any cloud location through any object store without knowing the vendor
pub struct CloudStorage {
    // Declare the opener field - Purpose: Hold the one place where a vendor store is created
    opener: StoreOpener,
}

// Define a function called cloud_storage_new with the opener - Purpose: Build a cloud adapter around a store opener
pub fn cloud_storage_new(opener: StoreOpener) -> CloudStorage {
    // Return the adapter - Purpose: Hand it to the router or a test
    CloudStorage { opener }
}

// Define a function called cloud_storage_map_error with the location, the action, and the store error - Purpose: Translate a store error into a storage error that never repeats the service's own text
fn cloud_storage_map_error(location: &str, action: &str, problem: &StoreError) -> ToolError {
    // Choose the sentence from the kind of error and store in message - Purpose: Use only the category so no secret or signed address can leak
    let message: String = match problem {
        // Map a missing object - Purpose: Say plainly that the object is absent
        StoreError::NotFound { .. } => format!("{} was not found", location),
        // Map denied or unauthenticated - Purpose: Say that access or credentials are the problem
        StoreError::PermissionDenied { .. } | StoreError::Unauthenticated { .. } => format!("access to {} was denied or credentials are missing", location),
        // Map every other error - Purpose: Name the action and location without the service text
        _ => format!("cannot {} {}: the storage service reported a failure", action, location),
    };
    // Return the storage error - Purpose: Give the caller exit code three
    error_model_new(ErrorKind::StorageError, &message)
}

// Define a function called cloud_storage_run with the future - Purpose: Drive one asynchronous call to its end on a small current-thread runtime
fn cloud_storage_run<T>(location: &str, work: impl std::future::Future<Output = ToolResult<T>>) -> ToolResult<T> {
    // Build the runtime and store in runtime - Purpose: Keep the tool synchronous and need no global runtime
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|_| error_model_new(ErrorKind::InternalError, &format!("cannot start the network runtime for {}", location)))?;
    // Run the work to completion - Purpose: Return its result to the synchronous caller
    runtime.block_on(work)
}

// Define a function called cloud_storage_prepare with the adapter and location - Purpose: Parse the location, open its store, and build the object path in one place
fn cloud_storage_prepare(adapter: &CloudStorage, location: &str) -> ToolResult<(Arc<dyn ObjectStore>, Path)> {
    // Parse the location and store in parsed - Purpose: Reject bad forms before any store is opened
    let parsed: ParsedLocation = location_parse(location)?;
    // Open the store and store in store - Purpose: Fetch the vendor store, which reads credentials from the environment
    let store: Arc<dyn ObjectStore> = (adapter.opener)(&parsed)?;
    // Build the object path and store in path - Purpose: Validate the path again with the store's own rules
    let path: Path = Path::parse(&parsed.path).map_err(|_| error_model_new(ErrorKind::StorageError, &format!("bad location {}: the object path is not valid", location)))?;
    // Return the pair - Purpose: Hand both to the operation
    Ok((store, path))
}

// Implement StorageAdapter for CloudStorage - Purpose: Make cloud objects usable wherever a StorageAdapter is expected
impl StorageAdapter for CloudStorage {
    // Define the read method - Purpose: Load a whole object with no size ceiling
    fn read_bytes(&self, location: &str) -> ToolResult<Vec<u8>> {
        // Return the limited read with the largest limit - Purpose: Share one code path
        self.read_bytes_limited(location, u64::MAX)
    }
    // Define the limited read method - Purpose: Ask the object's size first so a huge object is refused before it is downloaded
    fn read_bytes_limited(&self, location: &str, limit: u64) -> ToolResult<Vec<u8>> {
        // Prepare the store and path - Purpose: Parse and open once
        let (store, path): (Arc<dyn ObjectStore>, Path) = cloud_storage_prepare(self, location)?;
        // Run the head and the get - Purpose: Check the size, then fetch the bytes
        cloud_storage_run(location, async move {
            // Ask for the object's size and store in meta - Purpose: Learn the size without downloading the body
            let meta = store.head(&path).await.map_err(|problem| cloud_storage_map_error(location, "read", &problem))?;
            // Conditional block: If the object is larger than the limit, then fail - Purpose: Refuse before the large body enters memory
            if meta.size > limit {
                // Return the size error - Purpose: Tell the user how to raise the ceiling
                return Err(storage_adapter_size_error(location, limit));
            }
            // Fetch the object and store in fetched - Purpose: Download the body now that its size is acceptable
            let fetched = store.get(&path).await.map_err(|problem| cloud_storage_map_error(location, "read", &problem))?;
            // Collect the body and store in bytes - Purpose: Turn the stream into one buffer
            let bytes = fetched.bytes().await.map_err(|problem| cloud_storage_map_error(location, "read", &problem))?;
            // Conditional block: If the body is larger than the limit, then fail - Purpose: Guard against an object that grew after the size check
            if bytes.len() as u64 > limit {
                // Return the size error - Purpose: Never accept more than the ceiling
                return Err(storage_adapter_size_error(location, limit));
            }
            // Return the bytes as a vector - Purpose: Hand them to the caller
            Ok(bytes.to_vec())
        })
    }
    // Define the write method - Purpose: Save a whole object, which every cloud service replaces atomically
    fn write_bytes(&self, location: &str, bytes: &[u8]) -> ToolResult<()> {
        // Prepare the store and path - Purpose: Parse and open once
        let (store, path): (Arc<dyn ObjectStore>, Path) = cloud_storage_prepare(self, location)?;
        // Copy the bytes into a payload and store in payload - Purpose: The async call needs owned data
        let payload: PutPayload = PutPayload::from(bytes.to_vec());
        // Run the put - Purpose: Upload the object
        cloud_storage_run(location, async move {
            // Put the payload and map failures - Purpose: Report denied or unreachable storage with exit code three
            store.put(&path, payload).await.map(|_| ()).map_err(|problem| cloud_storage_map_error(location, "write", &problem))
        })
    }
    // Define the exists method - Purpose: Report whether an object exists
    fn exists(&self, location: &str) -> bool {
        // Prepare the store and path - Purpose: A bad location or missing credentials simply do not exist
        let prepared: ToolResult<(Arc<dyn ObjectStore>, Path)> = cloud_storage_prepare(self, location);
        // Conditional block: If preparation failed, then report false - Purpose: The trait can only answer yes or no
        let Ok((store, path)) = prepared else {
            // Return false - Purpose: Nothing reachable exists
            return false;
        };
        // Run the head and return whether it succeeded - Purpose: Only a found object counts as existing
        cloud_storage_run(location, async move { Ok(store.head(&path).await.is_ok()) }).unwrap_or(false)
    }
}
