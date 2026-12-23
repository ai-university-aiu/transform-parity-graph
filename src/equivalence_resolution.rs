// Import the ordered map type - Purpose: Read evaluated outputs by name
use std::collections::BTreeMap;
// Import the tolerance record - Purpose: Know how much difference counts as equal
use crate::data_model::{FrozenState, Tolerance};
// Import the pair record - Purpose: Read the two nodes being compared
use crate::cross_tier_ownership::DuplicatePair;
// Import the node evaluation - Purpose: Run both nodes on the sample
use crate::node_evaluation::{node_evaluation_evaluate, node_evaluation_unsupported_types};
// Import the numeric column type - Purpose: Compare evaluated columns
use crate::operation_numeric::Column;
// Import the report records - Purpose: Build the assertion
use crate::report_model::{AssertionStatus, Evidence, EvaluationMode, ParityAssertion};
// Import the sample types - Purpose: Read the sample table and values
use crate::sample_reader::{SampleTable, SampleValue};

// Define a type called OutputMap - Purpose: Shorten the type of a node's evaluated outputs by canonical identifier
type OutputMap = BTreeMap<String, Column>;

// Define a record called ResolutionContext - Purpose: Carry the settings of one comparison
pub struct ResolutionContext<'a> {
    // Declare the sample table - Purpose: Hold the rows for shadow evaluation, if any
    pub sample: Option<&'a SampleTable>,
    // Declare the minimum sample count - Purpose: Require enough rows to trust a numeric result
    pub minimum_sample_count: u64,
    // Declare the random seed - Purpose: Record the seed used to pick rows
    pub random_seed: u64,
    // Declare the tolerance - Purpose: Say how much difference counts as equal
    pub tolerance: Tolerance,
}

// Define a record called Resolution - Purpose: Return the assertion together with the facts the check needs to explain it
pub struct Resolution {
    // Declare the assertion - Purpose: Hold the recorded comparison
    pub assertion: ParityAssertion,
    // Declare the insufficient sample flag - Purpose: Tell the check to raise insufficient_sample
    pub insufficient_sample: bool,
    // Declare the detail - Purpose: Hold a plain sentence that explains the status
    pub detail: String,
}

// Define a function called equivalence_resolution_gap with two sample values and a tolerance - Purpose: Measure how far apart two values are and whether that exceeds the tolerance
fn equivalence_resolution_gap(first: &SampleValue, second: &SampleValue, tolerance: &Tolerance) -> (f64, bool) {
    // Conditional block: Match the pair of value kinds - Purpose: Compare numbers numerically and everything else exactly
    match (first, second) {
        // Compare two numbers - Purpose: Apply the absolute plus relative tolerance
        (SampleValue::Number(left), SampleValue::Number(right)) => equivalence_resolution_number_gap(*left, *right, tolerance),
        // Compare two vectors element by element - Purpose: Compare one-hot outputs
        (SampleValue::Vector(left), SampleValue::Vector(right)) if left.len() == right.len() => left.iter().zip(right.iter()).map(|(left_item, right_item)| equivalence_resolution_number_gap(*left_item, *right_item, tolerance)).fold((0.0, false), |total, next| (total.0.max(next.0), total.1 || next.1)),
        // Treat two equal non-number values as no gap - Purpose: Equal text and equal gaps agree
        (left, right) if left == right => (0.0, false),
        // Treat anything else as infinitely far apart - Purpose: Different kinds of value never agree
        _ => (f64::INFINITY, true),
    }
}

// Define a function called equivalence_resolution_number_gap with two numbers and a tolerance - Purpose: Compare two numbers treating matching not-a-number and matching infinities as equal
fn equivalence_resolution_number_gap(first: f64, second: f64, tolerance: &Tolerance) -> (f64, bool) {
    // Conditional block: If both are not-a-number or exactly equal, then there is no gap - Purpose: Handle infinities and gaps in the data
    if (first.is_nan() && second.is_nan()) || first == second {
        // Return no gap - Purpose: The values agree
        return (0.0, false);
    }
    // Conditional block: If exactly one is not-a-number or infinite, then the gap is infinite - Purpose: Never call a number equal to a missing value
    if !first.is_finite() || !second.is_finite() {
        // Return an infinite gap that exceeds the tolerance - Purpose: Report disagreement
        return (f64::INFINITY, true);
    }
    // Create the gap and store in gap - Purpose: Measure the difference
    let gap: f64 = (first - second).abs();
    // Return the gap and whether it exceeds the absolute plus relative allowance - Purpose: Apply the tolerance
    (gap, gap > tolerance.absolute_difference + tolerance.relative_difference * second.abs())
}

// Define a function called equivalence_resolution_new_assertion with the pair, context, mode, status, and evidence - Purpose: Build the assertion record in one place
fn equivalence_resolution_new_assertion(pair: &DuplicatePair, context: &ResolutionContext, mode: EvaluationMode, status: AssertionStatus, evidence: Evidence) -> ParityAssertion {
    // Return the record to the calling function - Purpose: Hand back the finished assertion
    ParityAssertion { assertion_identifier: format!("assertion:{}:{}:{}", pair.canonical_identifier, pair.first.node_identifier, pair.second.node_identifier), first_node_identifier: pair.first.node_identifier.clone(), second_node_identifier: pair.second.node_identifier.clone(), canonical_identifier: pair.canonical_identifier.clone(), tolerance: context.tolerance, evaluation_mode: mode, status, evidence }
}

// Define a function called equivalence_resolution_evidence with the largest gap, sample count, seed, and unsupported types - Purpose: Build evidence with a finite maximum difference so it can be written as JSON
fn equivalence_resolution_evidence(maximum: f64, count: u64, seed: u64, unsupported: Vec<String>) -> Evidence {
    // Return the evidence with infinite gaps capped at the largest decimal - Purpose: JSON cannot hold infinity
    Evidence { maximum_observed_difference: if maximum.is_finite() { maximum } else { f64::MAX }, sample_count: count, random_seed: seed, unsupported_operation_types: unsupported }
}

// Define a function called equivalence_resolution_compare_columns with the two columns and tolerance - Purpose: Find the largest gap and whether any row exceeds the tolerance
fn equivalence_resolution_compare_columns(first: &Column, second: &Column, tolerance: &Tolerance) -> (f64, bool) {
    // Create the running result and store in result - Purpose: Start from no gap
    let mut result: (f64, bool) = (0.0, false);
    // Loop block: For each pair of values in row order, perform the following operations - Purpose: Compare every row
    for (left, right) in first.iter().zip(second.iter()) {
        // Measure this row and store in row_gap - Purpose: Compare one pair
        let row_gap: (f64, bool) = equivalence_resolution_gap(left, right, tolerance);
        // Keep the larger gap and remember any exceedance - Purpose: Track the maximum observed difference
        result = (result.0.max(row_gap.0), result.1 || row_gap.1);
    }
    // Return the result - Purpose: Hand back the comparison
    result
}

// Define a function called equivalence_resolution_shadow_evaluate with the pair and context - Purpose: Run both nodes on the sample and compare the numbers within the tolerance
fn equivalence_resolution_shadow_evaluate(pair: &DuplicatePair, context: &ResolutionContext) -> Resolution {
    // Collect the unsupported types of both nodes and store in unsupported - Purpose: Say which operations were compared statically only
    let mut unsupported: Vec<String> = node_evaluation_unsupported_types(pair.first);
    // Add the other node's types - Purpose: Cover both nodes
    unsupported.extend(node_evaluation_unsupported_types(pair.second));
    // Sort the types - Purpose: Give one stable order
    unsupported.sort();
    // Remove repeated types - Purpose: List each type once
    unsupported.dedup();
    // Read the sample row count and store in rows - Purpose: Know how much data there is
    let rows: u64 = context.sample.map(|table| table.row_count as u64).unwrap_or(0);
    // Create a closure-free warning builder input and store in warning_reason - Purpose: Decide whether the comparison can run at all
    let warning_reason: Option<(String, bool)> = if !unsupported.is_empty() { Some((format!("operations {} have no numeric evaluation, so only the recipes could be compared", unsupported.join(", ")), false)) } else if context.sample.is_none() || rows < context.minimum_sample_count { Some((format!("only {} sample rows are available and at least {} are needed to compare numbers", rows, context.minimum_sample_count), true)) } else { None };
    // Conditional block: If a warning applies, then return a warning assertion - Purpose: Never claim a pass the tool could not check
    if let Some((detail, insufficient)) = warning_reason {
        // Return the warning resolution - Purpose: Report the limit honestly
        return Resolution { assertion: equivalence_resolution_new_assertion(pair, context, EvaluationMode::ShadowEvaluation, AssertionStatus::Warning, equivalence_resolution_evidence(0.0, rows, context.random_seed, unsupported)), insufficient_sample: insufficient, detail };
    }
    // Run the comparison and store in outcome - Purpose: Compute both nodes on the sample
    equivalence_resolution_run_comparison(pair, context, unsupported, rows)
}

// Define a function called equivalence_resolution_run_comparison with the pair, context, unsupported types, and rows - Purpose: Evaluate both nodes and turn the largest gap into a status
fn equivalence_resolution_run_comparison(pair: &DuplicatePair, context: &ResolutionContext, unsupported: Vec<String>, rows: u64) -> Resolution {
    // Evaluate both nodes and store in evaluated - Purpose: Compute the outputs
    let evaluated: Result<(OutputMap, OutputMap), String> = match context.sample {
        // Evaluate on the sample - Purpose: Run each recipe
        Some(table) => node_evaluation_evaluate(pair.first, table).and_then(|first| node_evaluation_evaluate(pair.second, table).map(|second| (first, second))),
        // Report a missing sample - Purpose: The caller already checked, so this is defensive
        None => Err("no sample data".to_string()),
    };
    // Conditional block: Match the evaluation result - Purpose: Turn problems into warnings and gaps into statuses
    match evaluated {
        // Compare the shared output when both nodes were evaluated - Purpose: Measure the difference
        Ok((first, second)) => equivalence_resolution_compare_outputs(pair, context, unsupported, rows, first, second),
        // Report an evaluation problem - Purpose: Name the missing column or bad constant
        Err(problem) => equivalence_resolution_problem(pair, context, unsupported, rows, problem),
    }
}

// Define a function called equivalence_resolution_compare_outputs with the pair, context, unsupported types, rows, and both output maps - Purpose: Compare the one output the two nodes share
fn equivalence_resolution_compare_outputs(pair: &DuplicatePair, context: &ResolutionContext, unsupported: Vec<String>, rows: u64, first: BTreeMap<String, Column>, second: BTreeMap<String, Column>) -> Resolution {
    // Conditional block: Match the two columns of the shared output - Purpose: Compare them or report that one is missing
    match (first.get(&pair.canonical_identifier), second.get(&pair.canonical_identifier)) {
        // Compare the two columns - Purpose: Find the maximum observed difference
        (Some(left), Some(right)) => equivalence_resolution_finish(pair, context, unsupported, rows, equivalence_resolution_compare_columns(left, right, &context.tolerance)),
        // Report a missing output - Purpose: Never pass without a comparison
        _ => equivalence_resolution_problem(pair, context, unsupported, rows, "one node produced no column for the shared output".to_string()),
    }
}

// Define a function called equivalence_resolution_problem with the pair, context, unsupported types, rows, and a sentence - Purpose: Build the warning for an evaluation that could not run
fn equivalence_resolution_problem(pair: &DuplicatePair, context: &ResolutionContext, unsupported: Vec<String>, rows: u64, detail: String) -> Resolution {
    // Return a warning resolution flagged as insufficient - Purpose: Treat a missing column like a missing sample
    Resolution { assertion: equivalence_resolution_new_assertion(pair, context, EvaluationMode::ShadowEvaluation, AssertionStatus::Warning, equivalence_resolution_evidence(0.0, rows, context.random_seed, unsupported)), insufficient_sample: true, detail }
}

// Define a function called equivalence_resolution_finish with the pair, context, unsupported types, rows, and the largest gap and exceedance - Purpose: Turn the measured gap into a pass or a fail
fn equivalence_resolution_finish(pair: &DuplicatePair, context: &ResolutionContext, unsupported: Vec<String>, rows: u64, measured: (f64, bool)) -> Resolution {
    // Choose the status and store in status - Purpose: Fail only when some row exceeded the tolerance
    let status: AssertionStatus = if measured.1 { AssertionStatus::Fail } else { AssertionStatus::Pass };
    // Write the sentence and store in detail - Purpose: Explain the numbers
    let detail: String = if measured.1 { format!("the two nodes differ by up to {} on {} sample rows, more than the tolerance allows", measured.0, rows) } else { format!("the two nodes agree within the tolerance on {} sample rows, with a largest difference of {}", rows, measured.0) };
    // Return the resolution - Purpose: Hand back the shadow result
    Resolution { assertion: equivalence_resolution_new_assertion(pair, context, EvaluationMode::ShadowEvaluation, status, equivalence_resolution_evidence(measured.0, rows, context.random_seed, unsupported)), insufficient_sample: false, detail }
}

// Define a function called equivalence_resolution_resolve_pair with the pair and context - Purpose: Decide whether two nodes agree, first by comparing recipes and then by comparing numbers
pub fn equivalence_resolution_resolve_pair(pair: &DuplicatePair, context: &ResolutionContext) -> Resolution {
    // Decide whether the recipes are visible and identical and store in identical - Purpose: Equal fingerprints of visible recipes prove equality statically
    let identical: bool = pair.first.specification_hash == pair.second.specification_hash && !pair.first.operation_graph.is_empty() && !pair.second.operation_graph.is_empty();
    // Conditional block: If the recipes are identical, then pass statically - Purpose: Skip the sample run when structure settles it
    if identical {
        // Return a static pass - Purpose: Report agreement by structure
        return Resolution { assertion: equivalence_resolution_new_assertion(pair, context, EvaluationMode::StaticIntermediateRepresentation, AssertionStatus::Pass, equivalence_resolution_evidence(0.0, 0, 0, Vec::new())), insufficient_sample: false, detail: "the two nodes have identical normalized recipes".to_string() };
    }
    // Conditional block: If either node cannot be seen inside, then fail closed - Purpose: Unknown means unsafe
    if pair.first.frozen_state == FrozenState::Unknown || pair.second.frozen_state == FrozenState::Unknown {
        // Return a static fail - Purpose: Refuse to vouch for a node nobody can see inside
        return Resolution { assertion: equivalence_resolution_new_assertion(pair, context, EvaluationMode::StaticIntermediateRepresentation, AssertionStatus::Fail, equivalence_resolution_evidence(0.0, 0, 0, Vec::new())), insufficient_sample: false, detail: "at least one node cannot be seen inside, so the pair cannot be proven equal".to_string() };
    }
    // Run the shadow evaluation and return it - Purpose: Settle the doubtful case with numbers
    equivalence_resolution_shadow_evaluate(pair, context)
}
