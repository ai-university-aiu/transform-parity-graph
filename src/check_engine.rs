// Import collection types - Purpose: Find missing nodes and remove repeated findings
use std::collections::BTreeSet;
// Import the data records - Purpose: Read the graph
use crate::data_model::{FrozenState, TransformGraph, TransformNode, Waiver};
// Import the canonical form hash - Purpose: Refresh hashes instead of trusting a hand-edited graph
use crate::canonical_form::canonical_form_compute_specification_hash;
// Import the opaque marker - Purpose: Re-mark nodes whose inside cannot be seen
use crate::opaque_function::opaque_function_mark_unknown;
// Import the configuration - Purpose: Read limits and tolerances
use crate::configuration::{configuration_tolerance_for, ToolConfiguration};
// Import the pair finder - Purpose: Find duplicates
use crate::cross_tier_ownership::{cross_tier_ownership_find_pairs, cross_tier_ownership_is_exported, DuplicatePair};
// Import the error types - Purpose: Report cycles and bad graphs
use crate::error_model::ToolResult;
// Import the equivalence resolution - Purpose: Compare each pair
use crate::equivalence_resolution::{equivalence_resolution_resolve_pair, Resolution, ResolutionContext};
// Import the graph builder cycle search - Purpose: Refuse graphs that loop
use crate::graph_builder::graph_builder_detect_cycle;
// Import the verdict helpers - Purpose: Decide verification and the overall answer
use crate::promotion_verdict::{promotion_verdict_decide, promotion_verdict_is_promotion_pair, promotion_verdict_is_verified};
// Import the report records - Purpose: Build findings and the report
use crate::report_model::{report_model_count_findings, report_model_new_finding, AssertionStatus, CheckReport, EvaluationMode, Finding, ParityAssertion, Rule, Severity, Verdict};
// Import the sample table - Purpose: Hold the rows for shadow evaluation
use crate::sample_reader::SampleTable;
// Import the waiver review - Purpose: Classify waivers
use crate::waiver_registry::{waiver_registry_covers, waiver_registry_review};

// Define a record called CheckOptions - Purpose: Carry the settings of one check run
pub struct CheckOptions<'a> {
    // Declare the strict flag - Purpose: Turn unknown into an error
    pub strict: bool,
    // Declare the sample table - Purpose: Provide rows for shadow evaluation
    pub sample: Option<&'a SampleTable>,
    // Declare the current time - Purpose: Judge waiver expiry
    pub now_seconds: i64,
    // Declare the configuration - Purpose: Read limits and tolerances
    pub configuration: &'a ToolConfiguration,
}

// Derive traits for the outcome - Purpose: Allow defaults, cloning, and printing in tests
#[derive(Debug, Clone, Default)]
// Define the raw results of a check - Purpose: Hold findings, assertions, and honored waivers before they become a report
pub struct CheckOutcome {
    // Declare the findings - Purpose: List every finding
    pub findings: Vec<Finding>,
    // Declare the assertions - Purpose: List every comparison made
    pub assertions: Vec<ParityAssertion>,
    // Declare the waivers used - Purpose: List waivers that covered a duplicate
    pub waivers_used: Vec<String>,
}

// Define a function called check_engine_name_of with a serializable value - Purpose: Write an enum such as a tier as its snake_case name for messages
fn check_engine_name_of<T: serde::Serialize>(value: &T) -> String {
    // Return the JSON text of the value without quotes - Purpose: Reuse the serde names
    serde_json::to_value(value).ok().and_then(|text| text.as_str().map(String::from)).unwrap_or_default()
}

// Define a function called check_engine_describe with a node - Purpose: Write a node as its identifier, tier, and owner for messages
fn check_engine_describe(node: &TransformNode) -> String {
    // Return the description - Purpose: Name the node and the team that owns it
    format!("{} (tier {}, owner {})", node.node_identifier, check_engine_name_of(&node.tier), node.owner)
}

// Define a function called check_engine_dangling_findings with the graph - Purpose: Report edges that point at nodes that do not exist
fn check_engine_dangling_findings(graph: &TransformGraph) -> Vec<Finding> {
    // Collect the node identifiers and store in known - Purpose: Know which names exist
    let known: BTreeSet<&str> = graph.nodes.iter().map(|node| node.node_identifier.as_str()).collect();
    // Return a finding for each edge with a missing end - Purpose: Name the edge and its ends
    graph.edges.iter().filter(|edge| !known.contains(edge.source_node_identifier.as_str()) || !known.contains(edge.target_node_identifier.as_str())).map(|edge| report_model_new_finding(Rule::DanglingEdge, Severity::Error, &format!("edge {} joins {} and {} but at least one of them is not a node of the graph", edge.edge_identifier, edge.source_node_identifier, edge.target_node_identifier), &[edge.source_node_identifier.clone(), edge.target_node_identifier.clone()], "")).collect()
}

// Define a function called check_engine_pair_findings with the pair, the resolution, and the waiver verdict - Purpose: Turn one resolved duplicate into its findings
fn check_engine_pair_findings(pair: &DuplicatePair, resolution: &Resolution, waived: bool) -> Vec<Finding> {
    // Collect the node names and store in nodes - Purpose: Name both nodes in every finding
    let nodes: Vec<String> = vec![pair.first.node_identifier.clone(), pair.second.node_identifier.clone()];
    // Choose the error severity and store in severity - Purpose: A waiver turns errors into notes
    let severity: Severity = if waived { Severity::Note } else { Severity::Error };
    // Create the empty list and store in findings - Purpose: Collect the findings
    let mut findings: Vec<Finding> = Vec::new();
    // Describe the pair and store in who - Purpose: Name nodes, tiers, and owners
    let who: String = format!("{} and {}", check_engine_describe(pair.first), check_engine_describe(pair.second));
    // Conditional block: If the shadow evaluation failed, then add numeric_mismatch - Purpose: Report the maximum observed difference
    if resolution.assertion.status == AssertionStatus::Fail && resolution.assertion.evaluation_mode == EvaluationMode::ShadowEvaluation {
        // Add the finding - Purpose: Name the two boxes and the size of the gap
        findings.push(report_model_new_finding(Rule::NumericMismatch, severity, &format!("{} give different numbers for {}: {}", who, pair.canonical_identifier, resolution.detail), &nodes, &pair.canonical_identifier));
    }
    // Conditional block: If the sample was too small, then add insufficient_sample - Purpose: Say why the numbers could not be compared
    if resolution.insufficient_sample {
        // Add the warning - Purpose: Explain the missing evidence
        findings.push(report_model_new_finding(Rule::InsufficientSample, Severity::Warning, &format!("{} could not be compared on {}: {}", who, pair.canonical_identifier, resolution.detail), &nodes, &pair.canonical_identifier));
    }
    // Conditional block: If the pair is not verified, then add the ownership error - Purpose: Report duplicated output without evidence
    if resolution.assertion.status != AssertionStatus::Pass {
        // Add the finding, marked waived when a waiver covers it - Purpose: Name both boxes and both owners
        findings.push(report_model_new_finding(Rule::UndeclaredSharedOutput, severity, &format!("{} both write {} with no exports_to edge between them and no proof that they agree", who, pair.canonical_identifier), &nodes, &pair.canonical_identifier));
        // Conditional block: If the pair joins training to serving, then add the promotion error - Purpose: Block promotion while the duplicate is unverified
        if promotion_verdict_is_promotion_pair(pair.first.tier, pair.second.tier) {
            // Add the finding - Purpose: Tell the release engineer why promotion is blocked
            findings.push(report_model_new_finding(Rule::UnverifiedDuplicate, severity, &format!("{} duplicate {} between a training-side tier and the serving graph without verification", who, pair.canonical_identifier), &nodes, &pair.canonical_identifier));
        }
    }
    // Mark every finding waived when a waiver applies - Purpose: Show that the finding was accepted on purpose
    findings.iter_mut().for_each(|finding| finding.waived = waived && finding.severity == Severity::Note);
    // Return the findings - Purpose: Hand back the pair's findings
    findings
}

// Define a function called check_engine_handle_pair with the outcome, pair, graph, valid waivers, and options - Purpose: Resolve one duplicate and record its assertion, waiver use, and findings
fn check_engine_handle_pair(outcome: &mut CheckOutcome, pair: &DuplicatePair, graph: &TransformGraph, valid: &[Waiver], options: &CheckOptions) {
    // Conditional block: If an exports_to edge links the pair, then the sharing is declared - Purpose: Declared exports need no further proof
    if cross_tier_ownership_is_exported(&graph.edges, &pair.first.node_identifier, &pair.second.node_identifier) {
        // Stop handling this pair - Purpose: Nothing to report
        return;
    }
    // Find the data type of the output and store in data_type - Purpose: Choose a tolerance for the type
    let data_type: String = graph.canonical_outputs.iter().find(|output| output.canonical_identifier == pair.canonical_identifier).map(|output| output.data_type.clone()).unwrap_or_else(|| "float64".to_string());
    // Create the settings and store in context - Purpose: Pass the sample, the minimum, the seed, and the tolerance
    let context: ResolutionContext = ResolutionContext { sample: options.sample, minimum_sample_count: options.configuration.minimum_sample_count, random_seed: graph.sample_data.as_ref().map(|sample| sample.random_seed).unwrap_or(0), tolerance: configuration_tolerance_for(options.configuration, &graph.tolerance_overrides, &data_type) };
    // Resolve the pair and store in resolution - Purpose: Compare the two nodes
    let resolution: Resolution = equivalence_resolution_resolve_pair(pair, &context);
    // Find a valid waiver for the pair and store in waiver - Purpose: Let a waiver accept a known duplicate
    let waiver: Option<&Waiver> = valid.iter().find(|candidate| waiver_registry_covers(candidate, &pair.first.node_identifier, &pair.second.node_identifier));
    // Decide whether the pair is verified and store in verified - Purpose: Apply the three ways of verification
    let verified: bool = promotion_verdict_is_verified(resolution.assertion.status, false, waiver.is_some());
    // Conditional block: If the waiver was needed, then record its use - Purpose: Report which waivers were honored
    if let (Some(found), false) = (waiver, resolution.assertion.status == AssertionStatus::Pass) {
        // Add the waiver identifier - Purpose: List it in the report
        outcome.waivers_used.push(found.waiver_identifier.clone());
    }
    // Add the findings - Purpose: Record what the check found for this pair
    outcome.findings.extend(check_engine_pair_findings(pair, &resolution, verified && resolution.assertion.status != AssertionStatus::Pass));
    // Add the assertion - Purpose: Keep the evidence
    outcome.assertions.push(resolution.assertion);
}

// Define a function called check_engine_opaque_findings with the nodes and strict flag - Purpose: Report nodes whose inside cannot be seen, as errors under strict mode
fn check_engine_opaque_findings(nodes: &[TransformNode], strict: bool) -> Vec<Finding> {
    // Choose the severity and store in severity - Purpose: Unknown means unsafe only under strict mode
    let severity: Severity = if strict { Severity::Error } else { Severity::Warning };
    // Return a finding for each unknown node - Purpose: Say why the node cannot be compared and how to fix it
    nodes.iter().filter(|node| node.frozen_state == FrozenState::Unknown).map(|node| report_model_new_finding(Rule::OpaqueUserDefinedFunction, severity, &format!("node {} (owner {}) cannot be seen inside, so it was not compared; describe its steps with operations from the operation catalog so it can be checked", node.node_identifier, node.owner), std::slice::from_ref(&node.node_identifier), "")).collect()
}

// Define a function called check_engine_run with the graph and options - Purpose: Run every gate on a graph and return the raw outcome
pub fn check_engine_run(graph: &TransformGraph, options: &CheckOptions) -> ToolResult<CheckOutcome> {
    // Copy the nodes and store in nodes - Purpose: Refresh them without changing the input
    let mut nodes: Vec<TransformNode> = graph.nodes.clone();
    // Loop block: For each node, perform the following operations - Purpose: Never trust a hand-edited fingerprint
    for node in nodes.iter_mut() {
        // Mark the node unknown when opaque - Purpose: Fail closed
        opaque_function_mark_unknown(node);
        // Recompute the specification hash - Purpose: Use the true fingerprint
        node.specification_hash = canonical_form_compute_specification_hash(node);
    }
    // Collect the identifiers and store in identifiers - Purpose: Prepare the cycle search
    let identifiers: Vec<String> = nodes.iter().map(|node| node.node_identifier.clone()).collect();
    // Search for a cycle - Purpose: Refuse graphs that loop, with exit code two
    graph_builder_detect_cycle(&identifiers, &graph.edges)?;
    // Create the empty outcome and store in outcome - Purpose: Collect results
    let mut outcome: CheckOutcome = CheckOutcome::default();
    // Add the dangling edge findings - Purpose: Report broken edges
    outcome.findings.extend(check_engine_dangling_findings(graph));
    // Review the waivers and store in review - Purpose: Classify every waiver
    let review = waiver_registry_review(&graph.waivers, options.now_seconds, options.configuration.maximum_waiver_days);
    // Add the waiver findings - Purpose: Report expired and incomplete waivers
    outcome.findings.extend(review.findings.clone());
    // Loop block: For each duplicate pair, perform the following operations - Purpose: Resolve every cross-tier duplicate
    for pair in cross_tier_ownership_find_pairs(&nodes) {
        // Handle the pair - Purpose: Record its assertion and findings
        check_engine_handle_pair(&mut outcome, &pair, graph, &review.valid, options);
    }
    // Add the opaque findings - Purpose: Fail closed on unseen nodes
    outcome.findings.extend(check_engine_opaque_findings(&nodes, options.strict));
    // Conditional block: If strict, then raise sample warnings to errors - Purpose: Insufficient evidence is not acceptable in strict mode
    if options.strict {
        // Raise each insufficient_sample warning - Purpose: Apply the strict rule
        outcome.findings.iter_mut().filter(|finding| finding.rule == Rule::InsufficientSample).for_each(|finding| finding.severity = Severity::Error);
    }
    // Sort the findings by identifier - Purpose: Give one stable order
    outcome.findings.sort_by(|left, right| left.finding_identifier.cmp(&right.finding_identifier));
    // Remove repeated findings - Purpose: One duplicate reached by two paths gives one finding
    outcome.findings.dedup_by(|left, right| left.finding_identifier == right.finding_identifier);
    // Sort and deduplicate the used waivers - Purpose: Give one stable list
    outcome.waivers_used.sort();
    // Remove repeated waiver names - Purpose: List each once
    outcome.waivers_used.dedup();
    // Return the outcome - Purpose: Hand back the results
    Ok(outcome)
}

// Define a function called check_engine_build_report with the graph digest, strict flag, and outcome - Purpose: Turn a raw outcome into the CheckReport file
pub fn check_engine_build_report(graph_digest: &str, strict: bool, outcome: CheckOutcome) -> CheckReport {
    // Decide the verdict and store in verdict - Purpose: Fail while any error remains
    let verdict: Verdict = promotion_verdict_decide(&outcome.findings);
    // Return the report - Purpose: Hand back the finished file
    CheckReport { schema_version: "1.0.0".to_string(), graph_digest: graph_digest.to_string(), strict, verdict, exit_code: if verdict == Verdict::Fail { 1 } else { 0 }, counts: report_model_count_findings(&outcome.findings), findings: outcome.findings, waivers_used: outcome.waivers_used, assertions: outcome.assertions }
}
