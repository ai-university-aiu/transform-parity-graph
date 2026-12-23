// Import serde derive traits - Purpose: Turn every record into and out of JSON automatically
use serde::{Deserialize, Serialize};
// Import the tolerance record - Purpose: Store the tolerance used by each assertion
use crate::data_model::Tolerance;

// Derive traits for the evaluation modes - Purpose: Allow copying, comparing, and JSON conversion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
// Write mode names in snake_case - Purpose: Match the Specification
#[serde(rename_all = "snake_case")]
// Define how two nodes were compared - Purpose: Record whether the answer came from structure or from numbers
pub enum EvaluationMode {
    // Declare the static mode - Purpose: Two canonical forms were compared
    StaticIntermediateRepresentation,
    // Declare the shadow mode - Purpose: Both nodes were run on sample rows
    ShadowEvaluation,
}

// Derive traits for the assertion status - Purpose: Allow copying, comparing, and JSON conversion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
// Write status names in snake_case - Purpose: Match the Specification
#[serde(rename_all = "snake_case")]
// Define the outcome of one comparison - Purpose: Say whether two nodes agree
pub enum AssertionStatus {
    // Declare pass - Purpose: The nodes agree
    Pass,
    // Declare warning - Purpose: The comparison could not be completed
    Warning,
    // Declare fail - Purpose: The nodes disagree
    Fail,
}

// Derive traits for evidence - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define the proof behind an assertion - Purpose: Let a reader see how big the difference was and what was left out
pub struct Evidence {
    // Declare the maximum observed difference - Purpose: Report the biggest gap seen between the two nodes
    pub maximum_observed_difference: f64,
    // Declare the sample count - Purpose: Report how many rows were compared
    pub sample_count: u64,
    // Declare the random seed - Purpose: Report the seed that chose the rows
    pub random_seed: u64,
    // Declare the unsupported operation types - Purpose: List operations that could be compared statically only
    pub unsupported_operation_types: Vec<String>,
}

// Derive traits for a parity assertion - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define one recorded comparison of two nodes - Purpose: Keep the evidence that a duplicate pair agrees or disagrees
pub struct ParityAssertion {
    // Declare the assertion identifier - Purpose: Name the assertion deterministically
    pub assertion_identifier: String,
    // Declare the first node identifier - Purpose: Name one compared node
    pub first_node_identifier: String,
    // Declare the second node identifier - Purpose: Name the other compared node
    pub second_node_identifier: String,
    // Declare the canonical identifier - Purpose: Name the output both nodes write
    pub canonical_identifier: String,
    // Declare the tolerance - Purpose: Record how much difference counted as equal
    pub tolerance: Tolerance,
    // Declare the evaluation mode - Purpose: Record how the comparison was made
    pub evaluation_mode: EvaluationMode,
    // Declare the status - Purpose: Record the outcome
    pub status: AssertionStatus,
    // Declare the evidence - Purpose: Record the numbers behind the outcome
    pub evidence: Evidence,
}

// Derive traits for severity - Purpose: Allow copying, comparing, and JSON conversion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
// Write severity names in snake_case - Purpose: Match the Specification
#[serde(rename_all = "snake_case")]
// Define how serious a finding is - Purpose: Let only errors fail a check
pub enum Severity {
    // Declare error - Purpose: A finding that fails the check
    Error,
    // Declare warning - Purpose: A finding worth reading that does not fail the check
    Warning,
    // Declare note - Purpose: A finding for information only
    Note,
}

// Derive traits for the rule names - Purpose: Allow copying, comparing, and JSON conversion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
// Write rule names in snake_case - Purpose: Match the Specification
#[serde(rename_all = "snake_case")]
// Define the rules that produce findings - Purpose: Name why each finding exists
pub enum Rule {
    // Declare undeclared_shared_output - Purpose: Two tiers write one output without a declared export
    UndeclaredSharedOutput,
    // Declare unverified_duplicate - Purpose: A promotion duplicate has no evidence of agreement
    UnverifiedDuplicate,
    // Declare numeric_mismatch - Purpose: Two nodes gave different numbers
    NumericMismatch,
    // Declare opaque_user_defined_function - Purpose: A node's inside cannot be seen
    OpaqueUserDefinedFunction,
    // Declare expired_waiver - Purpose: A waiver has passed its end date
    ExpiredWaiver,
    // Declare waiver_incomplete - Purpose: A waiver lacks an owner, reason, or valid date
    WaiverIncomplete,
    // Declare waiver_too_long - Purpose: A waiver ends later than the maximum allowed
    WaiverTooLong,
    // Declare dangling_edge - Purpose: An edge names a node that does not exist
    DanglingEdge,
    // Declare cycle_detected - Purpose: The graph loops back on itself
    CycleDetected,
    // Declare insufficient_sample - Purpose: Too few sample rows to compare numbers
    InsufficientSample,
}

// Derive traits for a finding - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define one result of a check - Purpose: Point at the exact nodes and the exact rule behind a problem
pub struct Finding {
    // Declare the finding identifier - Purpose: Build a stable name from the rule and the nodes
    pub finding_identifier: String,
    // Declare the rule - Purpose: Say which rule produced the finding
    pub rule: Rule,
    // Declare the severity - Purpose: Say how serious the finding is
    pub severity: Severity,
    // Declare the message - Purpose: Explain the finding in a plain sentence
    pub message: String,
    // Declare the node identifiers - Purpose: List the nodes involved
    pub node_identifiers: Vec<String>,
    // Declare the canonical identifier - Purpose: Name the output involved, or leave blank
    pub canonical_identifier: String,
    // Declare the waived flag - Purpose: Say whether a waiver covers the finding
    pub waived: bool,
}

// Derive traits for the verdict - Purpose: Allow copying, comparing, and JSON conversion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
// Write verdict names in snake_case - Purpose: Match the Specification
#[serde(rename_all = "snake_case")]
// Define the overall answer of a check - Purpose: Give continuous integration one word to act on
pub enum Verdict {
    // Declare pass - Purpose: Parity is verified
    Pass,
    // Declare fail - Purpose: A parity violation exists
    Fail,
}

// Derive traits for counts - Purpose: Allow defaults, cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
// Define how many findings of each severity exist - Purpose: Give a quick summary of a report
pub struct Counts {
    // Declare the error count - Purpose: Count findings that fail the check
    pub error_count: u64,
    // Declare the warning count - Purpose: Count findings worth reading
    pub warning_count: u64,
    // Declare the note count - Purpose: Count informational findings
    pub note_count: u64,
}

// Derive traits for the check report - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define the result file of the check command - Purpose: Record the verdict and every finding behind it
pub struct CheckReport {
    // Declare the schema version - Purpose: Let readers detect format changes
    pub schema_version: String,
    // Declare the graph digest - Purpose: Tie the report to the exact graph file
    pub graph_digest: String,
    // Declare the strict flag - Purpose: Record whether strict mode was on
    pub strict: bool,
    // Declare the verdict - Purpose: Give the overall answer
    pub verdict: Verdict,
    // Declare the exit code - Purpose: Record the code the program returned
    pub exit_code: i32,
    // Declare the findings - Purpose: List every finding in a stable order
    pub findings: Vec<Finding>,
    // Declare the counts - Purpose: Summarize the findings
    pub counts: Counts,
    // Declare the waivers used - Purpose: List the waivers that were honored
    pub waivers_used: Vec<String>,
    // Declare the assertions - Purpose: List the comparisons made during the check
    pub assertions: Vec<ParityAssertion>,
}

// Derive traits for a changed node - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define one node that differs between two graphs - Purpose: Say which fields changed
pub struct ChangedNode {
    // Declare the node identifier - Purpose: Name the changed node
    pub node_identifier: String,
    // Declare the changed fields - Purpose: List the names of the fields that differ
    pub changed_fields: Vec<String>,
}

// Derive traits for the difference report - Purpose: Allow cloning, comparing, and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define the result file of the diff command - Purpose: Show what a proposed change did to the graph
pub struct DifferenceReport {
    // Declare the schema version - Purpose: Let readers detect format changes
    pub schema_version: String,
    // Declare the base digest - Purpose: Name the earlier graph
    pub base_digest: String,
    // Declare the head digest - Purpose: Name the later graph
    pub head_digest: String,
    // Declare the added nodes - Purpose: List nodes only the head has
    pub added_nodes: Vec<String>,
    // Declare the removed nodes - Purpose: List nodes only the base has
    pub removed_nodes: Vec<String>,
    // Declare the changed nodes - Purpose: List nodes whose fields differ
    pub changed_nodes: Vec<ChangedNode>,
    // Declare the new findings - Purpose: List findings only the head has
    pub new_findings: Vec<Finding>,
    // Declare the resolved findings - Purpose: List findings only the base has
    pub resolved_findings: Vec<Finding>,
    // Declare the regression flag - Purpose: Say whether the head added an error finding
    pub regression: bool,
}

// Define a function called report_model_rule_name with parameter rule - Purpose: Give the snake_case text of a rule for identifiers and messages
pub fn report_model_rule_name(rule: Rule) -> String {
    // Convert rule to a JSON value and store in value - Purpose: Reuse the serde names so text and files agree
    let value: serde_json::Value = serde_json::to_value(rule).unwrap_or(serde_json::Value::Null);
    // Return the text of value to the calling function - Purpose: Hand back the rule name
    value.as_str().unwrap_or("unknown_rule").to_string()
}

// Define a function called report_model_new_finding with the rule, severity, message, node list, and canonical identifier - Purpose: Build a finding whose identifier is deterministic
pub fn report_model_new_finding(rule: Rule, severity: Severity, message: &str, node_identifiers: &[String], canonical_identifier: &str) -> Finding {
    // Copy node_identifiers into sorted_nodes - Purpose: Make the identifier independent of the order the nodes were given
    let mut sorted_nodes: Vec<String> = node_identifiers.to_vec();
    // Sort sorted_nodes in ascending order - Purpose: Give one stable order
    sorted_nodes.sort();
    // Create a text variable called finding_identifier from the rule, nodes, and output - Purpose: Name the finding so the same problem always has the same name
    let finding_identifier: String = format!("{}:{}:{}", report_model_rule_name(rule), sorted_nodes.join("+"), canonical_identifier);
    // Return the finding record to the calling function - Purpose: Hand back the finished finding
    Finding { finding_identifier, rule, severity, message: message.to_string(), node_identifiers: sorted_nodes, canonical_identifier: canonical_identifier.to_string(), waived: false }
}

// Define a function called report_model_count_findings with parameter findings - Purpose: Count findings by severity for the report summary
pub fn report_model_count_findings(findings: &[Finding]) -> Counts {
    // Create a counts record with every count zero - Purpose: Start the tally empty
    let mut counts: Counts = Counts::default();
    // Loop block: For each finding in findings, perform the following operations - Purpose: Visit every finding once
    for finding in findings {
        // Conditional block: Match the severity of the finding - Purpose: Add one to the matching count
        match finding.severity {
            // Add one to the error count - Purpose: Tally errors
            Severity::Error => counts.error_count += 1,
            // Add one to the warning count - Purpose: Tally warnings
            Severity::Warning => counts.warning_count += 1,
            // Add one to the note count - Purpose: Tally notes
            Severity::Note => counts.note_count += 1,
        }
    }
    // Return counts to the calling function - Purpose: Hand back the tally
    counts
}
