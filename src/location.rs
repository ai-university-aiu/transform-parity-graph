// Import the error types - Purpose: Report a malformed location in the tool's own storage class
use crate::error_model::{error_model_new, ErrorKind, ToolError, ToolResult};

// Derive debug, clone, copy, and comparison for the platform names - Purpose: Let tests print and compare platforms cheaply
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Define the platforms that can hold a file - Purpose: Name each place a location can point to so routing never guesses
pub enum LocationPlatform {
    // Declare the local platform - Purpose: Stand for a plain path on the computer running the tool
    Local,
    // Declare the Google Cloud platform - Purpose: Stand for a gs:// location
    GoogleCloud,
    // Declare the Amazon Web Services platform - Purpose: Stand for an s3:// location
    AmazonWebServices,
    // Declare the Microsoft Azure platform - Purpose: Stand for an abfss:// location
    MicrosoftAzure,
}

// Derive debug, clone, and comparison for the parsed location - Purpose: Let tests print and compare parsed results
#[derive(Debug, Clone, PartialEq, Eq)]
// Define a record called ParsedLocation - Purpose: Hold the platform, the container, the account, and the object path found in one location text
pub struct ParsedLocation {
    // Declare the platform field - Purpose: Choose the adapter that serves this location
    pub platform: LocationPlatform,
    // Declare the container field - Purpose: Hold the bucket or container name, empty for a local path
    pub container: String,
    // Declare the account field - Purpose: Hold the storage account name for Azure, empty for every other platform
    pub account: String,
    // Declare the path field - Purpose: Hold the object path inside the container, or the whole local path
    pub path: String,
}

// Define a function called location_error with the location and the reason - Purpose: Build one consistent storage error that names the bad location
fn location_error(location: &str, reason: &str) -> ToolError {
    // Return a storage error naming the location - Purpose: Let the user find and fix the text they typed
    error_model_new(ErrorKind::StorageError, &format!("bad location {}: {}", location, reason))
}

// Define a function called location_check_path with the location and the object path - Purpose: Reject empty, directory-like, and dotted object paths
fn location_check_path(location: &str, path: &str) -> ToolResult<()> {
    // Conditional block: If the path is empty, then fail - Purpose: A cloud location must name one object
    if path.is_empty() {
        // Return the error - Purpose: Explain the missing object name
        return Err(location_error(location, "the object path is empty"));
    }
    // Conditional block: If the path ends with a slash, then fail - Purpose: A trailing slash names a folder prefix, never one object
    if path.ends_with('/') {
        // Return the error - Purpose: Explain the trailing slash
        return Err(location_error(location, "the object path ends with a slash"));
    }
    // Loop over each segment of the path - Purpose: Inspect every part between slashes
    for segment in path.split('/') {
        // Conditional block: If the segment is empty, a single dot, or a double dot, then fail - Purpose: Block path traversal out of the named container
        if segment.is_empty() || segment == "." || segment == ".." {
            // Return the error - Purpose: Explain the unsafe segment
            return Err(location_error(location, "the object path has an empty or dotted segment"));
        }
        // Conditional block: If the segment holds a backslash or control character, then fail - Purpose: Refuse characters that mean different things on different platforms
        if segment.chars().any(|character| character == '\\' || character.is_control()) {
            // Return the error - Purpose: Explain the unsafe character
            return Err(location_error(location, "the object path has a backslash or control character"));
        }
    }
    // Return success - Purpose: Tell the caller the path is safe
    Ok(())
}

// Define a function called location_split_container with the location and the text after the scheme - Purpose: Cut container and path at the first slash
fn location_split_container<'a>(location: &str, rest: &'a str) -> ToolResult<(&'a str, &'a str)> {
    // Split at the first slash and store in container and path - Purpose: Separate the bucket from the object path
    let (container, path): (&str, &str) = rest.split_once('/').unwrap_or((rest, ""));
    // Conditional block: If the container is empty, then fail - Purpose: A cloud location must name a bucket or container
    if container.is_empty() {
        // Return the error - Purpose: Explain the missing container
        return Err(location_error(location, "the container name is empty"));
    }
    // Return the two pieces - Purpose: Hand them to the caller
    Ok((container, path))
}

// Define a function called location_parse_azure with the location and the text after the scheme - Purpose: Read container@account.dfs.core.windows.net/path
fn location_parse_azure(location: &str, rest: &str) -> ToolResult<ParsedLocation> {
    // Split the authority from the path and store in authority and path - Purpose: Find the container and account part
    let (authority, path): (&str, &str) = location_split_container(location, rest)?;
    // Split the authority at the at sign and store in names - Purpose: Separate the container from the host
    let names: Option<(&str, &str)> = authority.split_once('@');
    // Take the container and host or fail when there is no at sign - Purpose: The Specification gives only the full form, so the account is never guessed from the environment
    let (container, host): (&str, &str) = match names {
        // Take the two names - Purpose: Continue with a well-formed authority
        Some(pair) => pair,
        // Fail with an explanation - Purpose: Tell the user the exact form to type
        None => return Err(location_error(location, "use abfss://container@account.dfs.core.windows.net/path")),
    };
    // Remove the standard suffix and store in account - Purpose: Recover the storage account name
    let account: &str = host.strip_suffix(".dfs.core.windows.net").unwrap_or("");
    // Conditional block: If the container or account is empty or the account has a dot, then fail - Purpose: Only the standard public endpoint is understood
    if container.is_empty() || account.is_empty() || account.contains('.') {
        // Return the error - Purpose: Explain the required host form
        return Err(location_error(location, "use abfss://container@account.dfs.core.windows.net/path"));
    }
    // Check the object path - Purpose: Reject empty and dotted paths
    location_check_path(location, path)?;
    // Return the parsed location - Purpose: Hand the pieces to the router
    Ok(ParsedLocation { platform: LocationPlatform::MicrosoftAzure, container: container.to_string(), account: account.to_string(), path: path.to_string() })
}

// Define a function called location_parse with the location text - Purpose: Turn the text of any location setting into platform, container, and path once at the edge
pub fn location_parse(location: &str) -> ToolResult<ParsedLocation> {
    // Split the text at the scheme separator and store in scheme and rest, or return a local path when there is none - Purpose: Keep every plain path working exactly as before
    let (scheme, rest): (&str, &str) = match location.split_once("://") {
        // Take the scheme and the remainder - Purpose: Continue with a cloud-style location
        Some(pair) => pair,
        // Return the whole text as a local path - Purpose: Local paths are never rewritten
        None => return Ok(ParsedLocation { platform: LocationPlatform::Local, container: String::new(), account: String::new(), path: location.to_string() }),
    };
    // Conditional block: If the scheme is abfss, then parse the Azure form - Purpose: Azure carries the account inside the address
    if scheme == "abfss" {
        // Return the Azure result - Purpose: Hand back the parsed Azure location
        return location_parse_azure(location, rest);
    }
    // Choose the platform from the scheme and store in platform - Purpose: Map each known scheme to its platform
    let platform: LocationPlatform = match scheme {
        // Map gs to Google Cloud - Purpose: Recognise Google Cloud Storage
        "gs" => LocationPlatform::GoogleCloud,
        // Map s3 to Amazon Web Services - Purpose: Recognise Amazon Simple Storage Service
        "s3" => LocationPlatform::AmazonWebServices,
        // Reject every other scheme - Purpose: Refuse locations nobody can serve
        _ => return Err(error_model_new(ErrorKind::StorageError, "unknown location scheme; use a local path")),
    };
    // Split the container from the path - Purpose: Find the bucket name
    let (container, path): (&str, &str) = location_split_container(location, rest)?;
    // Check the object path - Purpose: Reject empty and dotted paths
    location_check_path(location, path)?;
    // Return the parsed location - Purpose: Hand the pieces to the router
    Ok(ParsedLocation { platform, container: container.to_string(), account: String::new(), path: path.to_string() })
}

// Define a function called location_platform_feature with the platform - Purpose: Name the Cargo feature that builds the adapter, for messages
pub fn location_platform_feature(platform: LocationPlatform) -> &'static str {
    // Conditional block: Match the platform to its feature name - Purpose: Keep the names in one place
    match platform {
        // Name the local case - Purpose: Local needs no feature
        LocationPlatform::Local => "none",
        // Name the Google feature - Purpose: Tell the user what to enable
        LocationPlatform::GoogleCloud => "google_cloud",
        // Name the Amazon feature - Purpose: Tell the user what to enable
        LocationPlatform::AmazonWebServices => "amazon_web_services",
        // Name the Azure feature - Purpose: Tell the user what to enable
        LocationPlatform::MicrosoftAzure => "microsoft_azure",
    }
}
