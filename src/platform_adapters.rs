// Import the error types - Purpose: Report an adapter that is not built
use crate::error_model::ToolResult;
// Import the cloud adapter - Purpose: Wrap each platform's store opener in the shared cloud adapter
use crate::cloud_storage::{cloud_storage_new, StoreOpener};
// Import the location platform - Purpose: Choose the opener by platform
use crate::location::LocationPlatform;
// Import the storage trait and refusal - Purpose: Return a boxed adapter or an honest refusal
use crate::storage_adapter::{storage_adapter_not_built_error, StorageAdapter};

// Define a function called platform_adapters_opener with the platform - Purpose: Find the vendor store opener compiled into this build, if any
fn platform_adapters_opener(platform: LocationPlatform) -> Option<StoreOpener> {
    // Conditional block: Match the platform to its compiled opener - Purpose: Keep every platform choice in this one file
    match platform {
        // Compile the next arm only with the Google feature - Purpose: Keep the Google code out of other builds
        #[cfg(feature = "google_cloud")]
        // Choose the Google opener - Purpose: Serve gs:// locations
        LocationPlatform::GoogleCloud => Some(Box::new(crate::google_cloud_storage::google_cloud_storage_open)),
        // Compile the next arm only with the Amazon feature - Purpose: Keep the Amazon code out of other builds
        #[cfg(feature = "amazon_web_services")]
        // Choose the Amazon opener - Purpose: Serve s3:// locations
        LocationPlatform::AmazonWebServices => Some(Box::new(crate::amazon_s3_storage::amazon_s3_storage_open)),
        // Compile the next arm only with the Azure feature - Purpose: Keep the Azure code out of other builds
        #[cfg(feature = "microsoft_azure")]
        // Choose the Azure opener - Purpose: Serve abfss:// locations
        LocationPlatform::MicrosoftAzure => Some(Box::new(crate::azure_blob_storage::azure_blob_storage_open)),
        // Match everything else - Purpose: A platform whose feature is off has no opener
        _ => None,
    }
}

// Define a function called platform_adapters_choose with the platform - Purpose: Give the router the cloud adapter for a platform or an honest refusal
pub fn platform_adapters_choose(platform: LocationPlatform) -> ToolResult<Box<dyn StorageAdapter>> {
    // Look up the opener and choose by result - Purpose: Never guess at an adapter that is not built
    match platform_adapters_opener(platform) {
        // Wrap the opener in the shared cloud adapter - Purpose: One code path serves every platform
        Some(opener) => Ok(Box::new(cloud_storage_new(opener))),
        // Refuse naming the feature - Purpose: Tell the user how to rebuild
        None => Err(storage_adapter_not_built_error(platform)),
    }
}
