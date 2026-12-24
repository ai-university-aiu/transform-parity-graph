// Import the manifest and waiver records - Purpose: Hold the parsed input
use crate::data_model::{Manifest, Waiver};
// Import the hash helper - Purpose: Fingerprint the manifest bytes
use crate::canonical_form::canonical_form_hex_digest;
// Import the error types - Purpose: Report bad manifests with their field path
use crate::error_model::{error_model_new, ErrorKind, ToolResult};
// Import the schema registry - Purpose: Validate the manifest before use
use crate::schema_registry::schema_registry_validate;

// Define the marker that starts a comment waiver - Purpose: Keep the directive text in one place
const DIRECTIVE: &str = "transform_parity_graph:allow_duplicate";

// Derive traits for the read result - Purpose: Allow cloning and printing in tests
#[derive(Debug, Clone)]
// Define everything read from a manifest file - Purpose: Hand the parsed manifest, its comment waivers, and its digest to the builder
pub struct ManifestRead {
    // Declare the manifest - Purpose: Hold the parsed and validated document
    pub manifest: Manifest,
    // Declare the comment waivers - Purpose: Hold waivers written as comment directives
    pub comment_waivers: Vec<Waiver>,
    // Declare the digest - Purpose: Hold the SHA-256 hash of the manifest bytes
    pub manifest_digest: String,
}

// Define a function called manifest_reader_parse_directive with parameter line - Purpose: Read one comment waiver of the form first=a second=b owner=x expires_at=t reason=r
fn manifest_reader_parse_directive(line: &str) -> Option<Waiver> {
    // Find the text after the marker and store in rest - Purpose: Ignore the comment mark and spaces before it
    let rest: &str = line.trim().trim_start_matches('#').trim().strip_prefix(DIRECTIVE)?;
    // Create a waiver with its kind set and store in waiver - Purpose: Start from an empty waiver
    let mut waiver: Waiver = Waiver { kind: "allow_duplicate".to_string(), ..Waiver::default() };
    // Loop block: For each word of the form key=value, perform the following operations - Purpose: Read every field written in the comment
    for word in rest.split_whitespace() {
        // Split the word at the equals sign and store in pair - Purpose: Separate the key from the value
        if let Some((key, value)) = word.split_once('=') {
            // Conditional block: Match the key - Purpose: Store the value in the right field
            match key {
                // Store the first node - Purpose: Name one covered node
                "first" => waiver.first_node_identifier = value.to_string(),
                // Store the second node - Purpose: Name the other covered node
                "second" => waiver.second_node_identifier = value.to_string(),
                // Store the owner - Purpose: Name who answers for the waiver
                "owner" => waiver.owner = value.to_string(),
                // Store the expiry - Purpose: Say when the waiver ends
                "expires_at" => waiver.expires_at = value.to_string(),
                // Store the reason with underscores read as spaces - Purpose: Allow a reason without quoting
                "reason" => waiver.reason = value.replace('_', " "),
                // Ignore other keys - Purpose: Stay forgiving of extra words
                _ => {}
            }
        }
    }
    // Return the waiver - Purpose: Hand back the parsed directive
    Some(waiver)
}

// Define a function called manifest_reader_read_manifest with parameter bytes - Purpose: Parse a JSON or YAML manifest, validate it against its schema, and find its comment waivers
pub fn manifest_reader_read_manifest(bytes: &[u8]) -> ToolResult<ManifestRead> {
    // Convert the bytes to text and store in text - Purpose: Manifests must be valid text
    let text: &str = std::str::from_utf8(bytes).map_err(|_| error_model_new(ErrorKind::ManifestError, "manifest is not valid UTF-8 text"))?;
    // Parse the text as YAML, which also reads JSON, and store in document - Purpose: Accept both formats with one reader
    let document: serde_json::Value = crate::strict_yaml::strict_yaml_parse_value(text).map_err(|problem| error_model_new(ErrorKind::ManifestError, &format!("manifest cannot be parsed: {}", problem)))?;
    // Validate the document and name the first bad field path - Purpose: Report malformed input as a schema error
    schema_registry_validate("manifest", &document)?;
    // Convert the document into a manifest and store in manifest - Purpose: Get typed records
    let manifest: Manifest = serde_json::from_value(document).map_err(|problem| error_model_new(ErrorKind::SchemaError, &problem.to_string()))?;
    // Collect the comment waivers and store in comment_waivers - Purpose: Support waivers written as comments
    let comment_waivers: Vec<Waiver> = text.lines().filter_map(manifest_reader_parse_directive).collect();
    // Return the manifest, waivers, and digest - Purpose: Hand everything to the builder
    Ok(ManifestRead { manifest, comment_waivers, manifest_digest: canonical_form_hex_digest(bytes) })
}
