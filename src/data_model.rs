// Import the ordered map type - Purpose: Keep parameters and overrides sorted so output is deterministic
use std::collections::BTreeMap;
// Import serde derive traits - Purpose: Turn every record into and out of JSON automatically
use serde::{Deserialize, Serialize};
// Import the JSON value type - Purpose: Hold parameter constants whose type varies
use serde_json::Value;
// Import the error types - Purpose: Report serialization failures in the tool's own classes
use crate::error_model::{error_model_new, ErrorKind, ToolResult};

// Derive traits for the tier names - Purpose: Allow sorting, comparing, copying, and JSON conversion
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
// Write tier names in snake_case - Purpose: Match the names in the Specification exactly
#[serde(rename_all = "snake_case")]
// Define the five places a transformation can live - Purpose: Let the tool tell training paths from serving paths
pub enum Tier {
    // Declare the batch tier - Purpose: Name offline extract-transform-load jobs
    BatchExtractTransformLoad,
    // Declare the streaming tier - Purpose: Name streaming extract-transform-load jobs
    StreamingExtractTransformLoad,
    // Declare the input pipeline tier - Purpose: Name TensorFlow input pipelines
    TensorflowInputPipeline,
    // Declare the model tier - Purpose: Name transformations inside a model graph
    ModelGraph,
    // Declare the serving tier - Purpose: Name transformations inside a serving graph
    ServingGraph,
}

// Derive traits for the modality names - Purpose: Allow defaults, copying, and JSON conversion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
// Write modality names in snake_case - Purpose: Match the Specification
#[serde(rename_all = "snake_case")]
// Define the kind of data a node handles - Purpose: Record the modality field of a node
pub enum Modality {
    // Mark this variant as the default choice - Purpose: Give a record a sensible value when none is written
    #[default]
    // Declare tabular data, the default - Purpose: Most pipelines handle tables
    Tabular,
    // Declare text data - Purpose: Name text pipelines
    Text,
    // Declare audio data - Purpose: Name audio pipelines
    Audio,
    // Declare image data - Purpose: Name image pipelines
    Image,
    // Declare video data - Purpose: Name video pipelines
    Video,
    // Declare mixed data - Purpose: Name pipelines that mix kinds
    Multimodal,
}

// Derive traits for the frozen state - Purpose: Allow defaults, copying, and JSON conversion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
// Write state names in snake_case - Purpose: Match the Specification
#[serde(rename_all = "snake_case")]
// Define whether learned constants are pinned - Purpose: Let the tool fail closed on nodes it cannot see inside
pub enum FrozenState {
    // Declare frozen - Purpose: Every learned constant is pinned to a stored value
    Frozen,
    // Mark this variant as the default choice - Purpose: Give a record a sensible value when none is written
    #[default]
    // Declare dynamic, the default - Purpose: Statistics are recomputed from the data in front of the node
    Dynamic,
    // Declare unknown - Purpose: Mark a node whose inside cannot be seen
    Unknown,
}

// Derive traits for a column reference - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define a column or tensor reference - Purpose: Name one input or output of a node by its canonical name
pub struct ColumnReference {
    // Declare the canonical identifier - Purpose: Give the agreed name that links duplicates across tiers
    pub canonical_identifier: String,
    // Declare the data type - Purpose: Record the standard tensor type name
    pub data_type: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the shape - Purpose: Record the dimensions, where an empty list means a single value
    pub shape: Vec<u64>,
}

// Derive traits for an operation step - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define one operation inside a node - Purpose: Describe a single step of a recipe
pub struct OperationStep {
    // Declare the step identifier - Purpose: Name the step so later steps can refer to it
    pub step_identifier: String,
    // Declare the operation type - Purpose: Pick an entry of the operation catalog
    pub operation_type: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the parameters - Purpose: Hold the constants of the step
    pub parameters: BTreeMap<String, Value>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the input references - Purpose: Name earlier steps or input columns this step reads
    pub input_references: Vec<String>,
    // Fill this field with its default when omitted and leave it out of written output when empty - Purpose: Keep written files free of empty optional fields
    #[serde(default, skip_serializing_if = "Option::is_none")]
    // Declare the optional state asset location - Purpose: Point at the stored file holding a pinned constant
    pub state_asset_location: Option<String>,
}

// Derive traits for a source location - Purpose: Allow defaults, cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
// Define where a node was declared - Purpose: Let reports point at the manifest file and line
pub struct SourceLocation {
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the file location - Purpose: Name the file that declared the node
    pub file_location: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the line number - Purpose: Name the line, where zero means unknown
    pub line_number: u64,
}

// Derive traits for a transform node - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define one transformation box of the graph - Purpose: Hold everything the checks need to know about one transformation
pub struct TransformNode {
    // Declare the node identifier - Purpose: Give the node a stable name unique inside the graph
    pub node_identifier: String,
    // Declare the owner - Purpose: Name the team or service responsible for the node
    pub owner: String,
    // Declare the tier - Purpose: Say where the transformation lives
    pub tier: Tier,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the modality - Purpose: Say what kind of data the node handles
    pub modality: Modality,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the inputs - Purpose: List the columns the node reads
    pub inputs: Vec<ColumnReference>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the outputs - Purpose: List the canonical outputs the node writes
    pub outputs: Vec<ColumnReference>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the frozen state - Purpose: Say whether learned constants are pinned
    pub frozen_state: FrozenState,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the specification hash - Purpose: Hold the fingerprint of the canonical operation graph
    pub specification_hash: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the operation graph - Purpose: List the steps of the recipe, empty when the inside cannot be seen
    pub operation_graph: Vec<OperationStep>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the source location - Purpose: Let findings point back at the manifest
    pub source_location: SourceLocation,
}

// Derive traits for relation names - Purpose: Allow copying, comparing, and JSON conversion
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
// Write relation names in snake_case - Purpose: Match the Specification
#[serde(rename_all = "snake_case")]
// Define the kinds of edge - Purpose: Say why two nodes are joined
pub enum Relation {
    // Declare exports_to - Purpose: One node hands its output to another on purpose
    ExportsTo,
    // Declare consumes_raw - Purpose: One node reads the raw data of another
    ConsumesRaw,
    // Declare duplicates_feature - Purpose: Two nodes write the same canonical output
    DuplicatesFeature,
    // Declare shadows_statistics - Purpose: One node mirrors the statistics of another
    ShadowsStatistics,
}

// Derive traits for a parity edge - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define one arrow of the graph - Purpose: Join two nodes with a named relation
pub struct ParityEdge {
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the edge identifier - Purpose: Name the edge, filled in by the builder when blank
    pub edge_identifier: String,
    // Declare the source node identifier - Purpose: Name the node the arrow leaves
    pub source_node_identifier: String,
    // Declare the target node identifier - Purpose: Name the node the arrow enters
    pub target_node_identifier: String,
    // Declare the relation - Purpose: Say why the nodes are joined
    pub relation: Relation,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the verified flag - Purpose: Say whether evidence supports the edge
    pub verified: bool,
}

// Derive traits for a tolerance - Purpose: Allow copying, comparing, and JSON conversion
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
// Define how far two numbers may differ - Purpose: Hold the absolute and relative limits of a comparison
pub struct Tolerance {
    // Declare the absolute difference - Purpose: Allow a fixed gap
    pub absolute_difference: f64,
    // Declare the relative difference - Purpose: Allow a gap proportional to the second value
    pub relative_difference: f64,
}

// Derive traits for a waiver - Purpose: Allow defaults, cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
// Define a written permission to allow one known duplicate - Purpose: Let teams accept a duplicate for a limited time
pub struct Waiver {
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the waiver identifier - Purpose: Name the waiver, filled in by the builder when blank
    pub waiver_identifier: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the kind - Purpose: Record the only kind, allow_duplicate
    pub kind: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the first node identifier - Purpose: Name one node of the covered pair
    pub first_node_identifier: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the second node identifier - Purpose: Name the other node of the covered pair
    pub second_node_identifier: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the owner - Purpose: Name who answers for the waiver
    pub owner: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the reason - Purpose: Say why the duplicate is accepted
    pub reason: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the expiry - Purpose: Hold the RFC 3339 time when the waiver ends
    pub expires_at: String,
}

// Derive traits for a canonical output - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define one agreed output name with its type - Purpose: List every canonical output of the graph
pub struct CanonicalOutput {
    // Declare the canonical identifier - Purpose: Give the agreed name
    pub canonical_identifier: String,
    // Declare the data type - Purpose: Give the agreed type
    pub data_type: String,
}

// Derive traits for sample data settings - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define where sample rows come from - Purpose: Tell the shadow evaluation which file to read and how to sample it
pub struct SampleData {
    // Declare the location - Purpose: Name the sample file
    pub location: String,
    // Declare the format - Purpose: Say csv or json_lines
    pub format: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the row limit - Purpose: Cap how many rows are used, where zero means all
    pub row_limit: u64,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the random seed - Purpose: Make the row choice repeatable
    pub random_seed: u64,
}

// Derive traits for the graph - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define the whole transform graph file - Purpose: Be the contract between the build and check commands
pub struct TransformGraph {
    // Declare the schema version - Purpose: Let readers detect format changes
    pub schema_version: String,
    // Declare the tool version - Purpose: Record which release wrote the file
    pub tool_version: String,
    // Declare the manifest digest - Purpose: Tie the graph to the exact manifest bytes
    pub manifest_digest: String,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the pipeline name - Purpose: Name the pipeline the graph describes
    pub pipeline_name: String,
    // Declare the nodes - Purpose: List every transformation
    pub nodes: Vec<TransformNode>,
    // Declare the edges - Purpose: List every arrow
    pub edges: Vec<ParityEdge>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the assertions - Purpose: List recorded parity comparisons
    pub assertions: Vec<crate::report_model::ParityAssertion>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the waivers - Purpose: List permissions to allow known duplicates
    pub waivers: Vec<Waiver>,
    // Declare the canonical outputs - Purpose: List each agreed output name with its type
    pub canonical_outputs: Vec<CanonicalOutput>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the tolerance overrides - Purpose: Carry per data type tolerances from the manifest to the check
    pub tolerance_overrides: BTreeMap<String, Tolerance>,
    // Fill this field with its default when omitted and leave it out of written output when empty - Purpose: Keep written files free of empty optional fields
    #[serde(default, skip_serializing_if = "Option::is_none")]
    // Declare the sample data settings - Purpose: Carry the sample file settings from the manifest to the check
    pub sample_data: Option<SampleData>,
}

// Derive traits for an import declaration - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define one importer request in a manifest - Purpose: Name the exported file an importer should read
pub struct ImportDeclaration {
    // Declare the importer name - Purpose: Choose the importer
    pub importer: String,
    // Declare the location - Purpose: Name the exported file
    pub location: String,
    // Declare the tier - Purpose: Say which tier the imported nodes belong to
    pub tier: Tier,
    // Declare the owner - Purpose: Say who owns the imported nodes
    pub owner: String,
}

// Derive traits for a manifest - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define the manifest input file - Purpose: Describe the pipelines to compare
pub struct Manifest {
    // Declare the manifest version - Purpose: Let readers detect format changes
    pub manifest_version: String,
    // Declare the pipeline name - Purpose: Name the pipeline
    pub pipeline_name: String,
    // Declare the nodes - Purpose: List the declared transformations
    pub nodes: Vec<TransformNode>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the imports - Purpose: List exported descriptions to import
    pub imports: Vec<ImportDeclaration>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the canonical outputs - Purpose: List agreed output names and types
    pub canonical_outputs: Vec<CanonicalOutput>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the waivers - Purpose: List permissions to allow known duplicates
    pub waivers: Vec<Waiver>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the tolerance overrides - Purpose: Override default tolerances per data type
    pub tolerance_overrides: BTreeMap<String, Tolerance>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the sample data settings - Purpose: Say where the sample rows are
    pub sample_data: Option<SampleData>,
    // Fill this field with its default value when the input omits it - Purpose: Let shorter files still load without an error
    #[serde(default)]
    // Declare the declared edges - Purpose: Let authors state exports_to and other arrows directly
    pub edges: Vec<ParityEdge>,
}

// Define a function called data_model_to_canonical_json with parameter value - Purpose: Write any record as sorted-key JSON so output is byte-identical on every run
pub fn data_model_to_canonical_json<T: Serialize>(value: &T) -> ToolResult<String> {
    // Convert value into a JSON value tree and store in tree - Purpose: Pass through the ordered map type so keys come out sorted
    let tree: Value = serde_json::to_value(value).map_err(|problem| error_model_new(ErrorKind::InternalError, &problem.to_string()))?;
    // Write tree as indented text and store in text - Purpose: Produce the readable canonical form
    let text: String = serde_json::to_string_pretty(&tree).map_err(|problem| error_model_new(ErrorKind::InternalError, &problem.to_string()))?;
    // Return text followed by a newline to the calling function - Purpose: End the file with one newline like any text file
    Ok(format!("{}\n", text))
}
