// Declare the shared helper module - Purpose: Reuse node and graph builders
mod common;
// Import the JSON macro - Purpose: Write test data inline
use serde_json::json;
// Import the library pieces under test - Purpose: Test the real code with real collaborators
use transform_parity_graph::canonical_form::{canonical_form_compute_specification_hash, canonical_form_normalize_value};
// Import the configuration - Purpose: Use default tolerances
use transform_parity_graph::configuration::configuration_default;
// Import the cross tier functions - Purpose: Test duplicate finding
use transform_parity_graph::cross_tier_ownership::{cross_tier_ownership_find_pairs, cross_tier_ownership_is_exported};
// Import the data model - Purpose: Name the tier and the edges
use transform_parity_graph::data_model::{Tier, Waiver};
// Import the equivalence resolution - Purpose: Test comparisons
use transform_parity_graph::equivalence_resolution::{equivalence_resolution_resolve_pair, ResolutionContext};
// Import the operation numeric functions - Purpose: Test catalog arithmetic against hand-computed values
use transform_parity_graph::operation_numeric::operation_numeric_evaluate_step;
// Import the promotion verdict - Purpose: Test verification combinations
use transform_parity_graph::promotion_verdict::{promotion_verdict_decide, promotion_verdict_is_promotion_pair, promotion_verdict_is_verified};
// Import the report model - Purpose: Name statuses
use transform_parity_graph::report_model::{AssertionStatus, EvaluationMode, Verdict};
// Import the sample types - Purpose: Build columns
use transform_parity_graph::sample_reader::SampleValue;
// Import the timestamp parser - Purpose: Test date reading
use transform_parity_graph::timestamp::timestamp_parse_rfc3339;
// Import the waiver registry - Purpose: Test waiver rules
use transform_parity_graph::waiver_registry::{waiver_registry_audit, waiver_registry_classify, WaiverState};

// Define a function called numbers_of with a column - Purpose: Read a column of sample values as plain numbers
fn numbers_of(column: &[SampleValue]) -> Vec<f64> {
    // Return each value as a number - Purpose: Make assertions simple
    column.iter().map(|value| if let SampleValue::Number(number) = value { *number } else { f64::NAN }).collect()
}

// Define a function called evaluate with the operation, parameters, and input numbers - Purpose: Run one catalog operation on a column of numbers
fn evaluate(operation: &str, parameters: serde_json::Value, input: &[f64]) -> Vec<f64> {
    // Convert the parameters into a map and store in map - Purpose: Match the function signature
    let map = parameters.as_object().unwrap().iter().map(|(key, value)| (key.clone(), value.clone())).collect();
    // Build the input column and store in column - Purpose: Wrap the numbers
    let column: Vec<SampleValue> = input.iter().map(|number| SampleValue::Number(*number)).collect();
    // Evaluate and return the numbers - Purpose: Hand back the result
    numbers_of(&operation_numeric_evaluate_step(operation, &map, &[column]).unwrap())
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of the timestamp parser - Purpose: Prove that dates are read correctly including offsets and mistakes
fn timestamp_parser_reads_known_instants() {
    // Check the epoch - Purpose: Zero is the start of 1970
    assert_eq!(timestamp_parse_rfc3339("1970-01-01T00:00:00Z"), Some(0));
    // Check a modern instant computed independently - Purpose: Guard the calendar arithmetic
    assert_eq!(timestamp_parse_rfc3339("2026-12-23T12:00:00Z"), Some(1798027200));
    // Check a leap day - Purpose: Guard leap year handling
    assert_eq!(timestamp_parse_rfc3339("2000-02-29T00:00:00Z"), Some(951782400));
    // Check an offset - Purpose: One hour east of UTC is one hour earlier in UTC
    assert_eq!(timestamp_parse_rfc3339("1970-01-01T01:00:00+01:00"), Some(0));
    // Check a second before the epoch - Purpose: Negative times work
    assert_eq!(timestamp_parse_rfc3339("1969-12-31T23:59:59Z"), Some(-1));
    // Check malformed text is refused - Purpose: A date in the wrong format is not a date
    assert_eq!(timestamp_parse_rfc3339("2026-12-23 12:00:00"), None);
    // Check an impossible month is refused - Purpose: Reject month thirteen
    assert_eq!(timestamp_parse_rfc3339("2026-13-23T12:00:00Z"), None);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of canonical form equality - Purpose: Prove that renaming steps and spelling defaults differently does not change the fingerprint
fn canonical_form_ignores_names_and_written_out_defaults() {
    // Build a node with default divisor omitted and store in plain - Purpose: The recipe without the default
    let plain = common::common_node(json!({"node_identifier": "a", "owner": "x", "tier": "serving_graph", "outputs": [{"canonical_identifier": "out", "data_type": "float64"}], "operation_graph": [{"step_identifier": "first_name", "operation_type": "scale_to_z_score", "input_references": ["income"]}]}));
    // Build the same node with a new step name and the default written out and store in spelled - Purpose: The recipe with every default spelled out
    let spelled = common::common_node(json!({"node_identifier": "b", "owner": "y", "tier": "model_graph", "outputs": [{"canonical_identifier": "out", "data_type": "float64"}], "operation_graph": [{"step_identifier": "other_name", "operation_type": "scale_to_z_score", "input_references": ["income"], "parameters": {"divisor": "population"}}]}));
    // Compare the fingerprints - Purpose: They must be equal
    assert_eq!(plain.specification_hash, spelled.specification_hash);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of canonical form difference - Purpose: Prove that a changed divisor, constant, or input changes the fingerprint
fn canonical_form_notices_real_differences() {
    // Build the baseline and store in baseline - Purpose: One reference recipe
    let baseline = common::common_scaler("a", "serving_graph", "population");
    // Build the sample divisor version and store in sample_version - Purpose: A changed divisor
    let sample_version = common::common_scaler("b", "serving_graph", "sample");
    // Check the hashes differ - Purpose: The divisor matters
    assert_ne!(baseline.specification_hash, sample_version.specification_hash);
    // Build a version with a different input and store in other_input - Purpose: A changed input column
    let other_input = common::common_node(json!({"node_identifier": "c", "owner": "z", "tier": "serving_graph", "outputs": [{"canonical_identifier": "income_scaled", "data_type": "float64"}], "operation_graph": [{"step_identifier": "income_scaled", "operation_type": "scale_to_z_score", "input_references": ["salary"]}]}));
    // Check the hashes differ - Purpose: Reading another column is another recipe
    assert_ne!(baseline.specification_hash, other_input.specification_hash);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of number spelling and operand order - Purpose: Prove that 1 and 1.0 match and that commutative operands are sorted
fn canonical_form_normalizes_numbers_and_commutative_operands() {
    // Check the normalized forms of one and one point zero - Purpose: Equal numbers need one spelling
    assert_eq!(canonical_form_normalize_value(&json!(1.0)), canonical_form_normalize_value(&json!(1)));
    // Build a node adding a then b and store in forward - Purpose: One operand order
    let forward = common::common_node(json!({"node_identifier": "f", "owner": "x", "tier": "serving_graph", "outputs": [{"canonical_identifier": "sum", "data_type": "float64"}], "operation_graph": [{"step_identifier": "sum", "operation_type": "add", "input_references": ["a", "b"]}]}));
    // Build a node adding b then a and store in backward - Purpose: The other operand order
    let backward = common::common_node(json!({"node_identifier": "g", "owner": "x", "tier": "model_graph", "outputs": [{"canonical_identifier": "sum", "data_type": "float64"}], "operation_graph": [{"step_identifier": "total", "operation_type": "add", "input_references": ["b", "a"]}]}));
    // Compare the fingerprints - Purpose: Order does not matter for addition
    assert_eq!(canonical_form_compute_specification_hash(&forward), canonical_form_compute_specification_hash(&backward));
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of z-score arithmetic - Purpose: Check population and sample results against hand-computed values
fn operation_numeric_z_score_matches_hand_computation() {
    // Compute the population version and store in population - Purpose: Divide by the count
    let population = evaluate("scale_to_z_score", json!({"divisor": "population"}), &[1.0, 2.0, 3.0, 4.0, 5.0]);
    // Check the first value is minus two over the square root of two - Purpose: Mean three, deviation square root of two
    assert!((population[0] - (-2.0 / 2.0_f64.sqrt())).abs() < 1e-12);
    // Compute the sample version and store in sample - Purpose: Divide by the count minus one
    let sample = evaluate("scale_to_z_score", json!({"divisor": "sample"}), &[1.0, 2.0, 3.0, 4.0, 5.0]);
    // Check the first value is minus two over the square root of two and a half - Purpose: Sample deviation is the square root of two and a half
    assert!((sample[0] - (-2.0 / 2.5_f64.sqrt())).abs() < 1e-12);
    // Check a pinned mean and deviation are used - Purpose: Frozen constants beat data statistics
    assert_eq!(evaluate("scale_to_z_score", json!({"mean": 10.0, "standard_deviation": 2.0}), &[14.0]), vec![2.0]);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of the other numeric operations - Purpose: Check each against a value computed by hand
fn operation_numeric_catalog_matches_hand_computation() {
    // Check range scaling - Purpose: Zero, five, ten map to zero, half, one
    assert_eq!(evaluate("scale_to_range", json!({}), &[0.0, 5.0, 10.0]), vec![0.0, 0.5, 1.0]);
    // Check clipping - Purpose: Values are held inside the bounds
    assert_eq!(evaluate("clip", json!({"minimum": 1.0, "maximum": 3.0}), &[0.0, 2.0, 9.0]), vec![1.0, 2.0, 3.0]);
    // Check the natural logarithm of e - Purpose: It is one
    assert!((evaluate("logarithm", json!({}), &[std::f64::consts::E])[0] - 1.0).abs() < 1e-12);
    // Check the logarithm of a non-positive number - Purpose: It is not-a-number
    assert!(evaluate("logarithm", json!({}), &[0.0])[0].is_nan());
    // Check power - Purpose: Three squared is nine
    assert_eq!(evaluate("power", json!({"exponent": 2.0}), &[3.0]), vec![9.0]);
    // Check bucketize - Purpose: Count boundaries at or below each value
    assert_eq!(evaluate("bucketize", json!({"boundaries": [10, 20]}), &[5.0, 10.0, 25.0]), vec![0.0, 1.0, 2.0]);
    // Check an integer cast - Purpose: Truncate toward zero
    assert_eq!(evaluate("cast", json!({"target_type": "int32"}), &[2.9, -2.9]), vec![2.0, -2.0]);
    // Check filling gaps - Purpose: Not-a-number becomes the fill value
    assert_eq!(evaluate("fill_missing", json!({"value": 7}), &[f64::NAN, 1.0]), vec![7.0, 1.0]);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of text operations and edge cases - Purpose: Check vocabulary duplicates, hashing stability, one-hot, and the static-only operation
fn operation_numeric_text_and_edge_cases() {
    // Build a vocabulary with a duplicate and store in parameters - Purpose: The first position must win
    let parameters = json!({"vocabulary": ["a", "b", "a"], "default_value": -1}).as_object().unwrap().iter().map(|(key, value)| (key.clone(), value.clone())).collect();
    // Look up words and store in found - Purpose: Evaluate the lookup
    let found = operation_numeric_evaluate_step("vocabulary_lookup", &parameters, &[vec![SampleValue::Text("a".into()), SampleValue::Text("b".into()), SampleValue::Text("zzz".into())]]).unwrap();
    // Check the positions - Purpose: Duplicate resolves to the first, unknown to the default
    assert_eq!(numbers_of(&found), vec![0.0, 1.0, -1.0]);
    // Hash twice and store in first and second - Purpose: Hashing must be repeatable
    let first = evaluate("hash_bucket", json!({"bucket_count": 1000}), &[12345.0, 777.0]);
    // Hash again - Purpose: Same input, same output
    let second = evaluate("hash_bucket", json!({"bucket_count": 1000}), &[12345.0, 777.0]);
    // Check the two runs agree and stay in range - Purpose: Determinism and bounds
    assert!(first == second && first.iter().all(|bucket| *bucket >= 0.0 && *bucket < 1000.0));
    // Check one-hot output - Purpose: Index one of depth three
    let hot = operation_numeric_evaluate_step("one_hot", &json!({"depth": 3}).as_object().unwrap().iter().map(|(key, value)| (key.clone(), value.clone())).collect(), &[vec![SampleValue::Number(1.0)]]).unwrap();
    // Compare the vector - Purpose: One in the middle slot
    assert_eq!(hot, vec![SampleValue::Vector(vec![0.0, 1.0, 0.0])]);
    // Check resize_image has no numeric evaluation - Purpose: It is compared statically only
    assert!(operation_numeric_evaluate_step("resize_image", &Default::default(), &[vec![SampleValue::Number(1.0)]]).is_err());
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of duplicate finding - Purpose: Prove that only cross-tier sharing counts and that exports are recognized
fn cross_tier_ownership_finds_only_cross_tier_pairs() {
    // Build three nodes and store in nodes - Purpose: Two tiers, one extra node in the same tier
    let nodes = vec![common::common_scaler("batch_one", "batch_extract_transform_load", "sample"), common::common_scaler("batch_two", "batch_extract_transform_load", "sample"), common::common_scaler("serving_one", "serving_graph", "population")];
    // Find the pairs and store in pairs - Purpose: Run the function under test
    let pairs = cross_tier_ownership_find_pairs(&nodes);
    // Check there are exactly two cross-tier pairs - Purpose: The two batch nodes do not pair with each other
    assert_eq!(pairs.len(), 2);
    // Check every pair involves the serving node - Purpose: Same-tier sharing is not a duplicate
    assert!(pairs.iter().all(|pair| pair.first.node_identifier == "serving_one" || pair.second.node_identifier == "serving_one"));
    // Build an edge list and store in graph - Purpose: Test export detection
    let graph = common::common_graph(Vec::new(), json!([{"source_node_identifier": "batch_one", "target_node_identifier": "serving_one", "relation": "exports_to"}]), json!([]));
    // Check the export is seen in both directions - Purpose: Order of the pair does not matter
    assert!(cross_tier_ownership_is_exported(&graph.edges, "serving_one", "batch_one") && cross_tier_ownership_is_exported(&graph.edges, "batch_one", "serving_one"));
}

// Define a function called resolve with two nodes and a table - Purpose: Resolve the one pair of two nodes with the default tolerance
fn resolve(first: &transform_parity_graph::data_model::TransformNode, second: &transform_parity_graph::data_model::TransformNode, rows: Option<&transform_parity_graph::sample_reader::SampleTable>) -> transform_parity_graph::equivalence_resolution::Resolution {
    // Create the pair and store in nodes - Purpose: Use the cross tier finder so the pair is real
    let nodes = vec![first.clone(), second.clone()];
    // Find the pairs and store in pairs - Purpose: Get the one pair
    let pairs = cross_tier_ownership_find_pairs(&nodes);
    // Create the context and store in context - Purpose: Pass the settings
    let context = ResolutionContext { sample: rows, minimum_sample_count: 100, random_seed: 7, tolerance: configuration_default().default_tolerances["float64"] };
    // Resolve and return - Purpose: Hand back the result
    equivalence_resolution_resolve_pair(&pairs[0], &context)
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of static and shadow resolution - Purpose: Prove equal recipes pass statically and a divisor difference fails with a measured gap
fn equivalence_resolution_static_and_shadow() {
    // Build two equal nodes and store in the pair - Purpose: Same recipe, different tiers
    let (training, serving) = (common::common_scaler("training", "tensorflow_input_pipeline", "population"), common::common_scaler("serving", "serving_graph", "population"));
    // Resolve and store in equal - Purpose: Static comparison
    let equal = resolve(&training, &serving, None);
    // Check a static pass - Purpose: Equal canonical forms pass
    assert!(equal.assertion.status == AssertionStatus::Pass && equal.assertion.evaluation_mode == EvaluationMode::StaticIntermediateRepresentation);
    // Build a node with the other divisor and store in sample_node - Purpose: A recipe that differs
    let sample_node = common::common_scaler("training", "tensorflow_input_pipeline", "sample");
    // Resolve on 200 rows and store in different - Purpose: Shadow evaluation
    let different = resolve(&sample_node, &serving, Some(&common::common_income_table(200)));
    // Check a shadow fail with a positive measured gap - Purpose: The divisor difference is detected
    assert!(different.assertion.status == AssertionStatus::Fail && different.assertion.evidence.maximum_observed_difference > 0.0 && different.assertion.evidence.sample_count == 200);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of warnings - Purpose: Prove too few rows and static-only operations give warnings instead of false passes
fn equivalence_resolution_warns_when_it_cannot_compare() {
    // Build two different nodes and store in the pair - Purpose: Recipes that need numbers to compare
    let (training, serving) = (common::common_scaler("training", "tensorflow_input_pipeline", "sample"), common::common_scaler("serving", "serving_graph", "population"));
    // Resolve on ten rows and store in small - Purpose: Fewer rows than the minimum
    let small = resolve(&training, &serving, Some(&common::common_income_table(10)));
    // Check a warning flagged as insufficient - Purpose: Never pass on too little data
    assert!(small.assertion.status == AssertionStatus::Warning && small.insufficient_sample);
    // Build a resize node and store in image_node - Purpose: An operation with no numeric evaluation
    let image_node = common::common_node(json!({"node_identifier": "img", "owner": "x", "tier": "serving_graph", "outputs": [{"canonical_identifier": "income_scaled", "data_type": "float64"}], "operation_graph": [{"step_identifier": "income_scaled", "operation_type": "resize_image", "input_references": ["income"], "parameters": {"height": 8, "width": 8}}]}));
    // Resolve and store in static_only - Purpose: Static-only comparison
    let static_only = resolve(&training, &image_node, Some(&common::common_income_table(200)));
    // Check the warning lists the unsupported type - Purpose: Say what could not be computed
    assert!(static_only.assertion.status == AssertionStatus::Warning && static_only.assertion.evidence.unsupported_operation_types == vec!["resize_image".to_string()]);
}

// Define a function called waiver with owner, reason, and expiry - Purpose: Build a waiver for tests
fn waiver(owner: &str, reason: &str, expires: &str) -> Waiver {
    // Return the waiver - Purpose: Hand it to the test
    Waiver { waiver_identifier: "w".into(), kind: "allow_duplicate".into(), first_node_identifier: "a".into(), second_node_identifier: "b".into(), owner: owner.into(), reason: reason.into(), expires_at: expires.into() }
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of every waiver rule - Purpose: Prove missing owner, missing reason, expired, too far, bad format, and a good waiver are each judged correctly
fn waiver_registry_judges_each_rule() {
    // Set the current time and store in now - Purpose: Fix the clock for the test
    let now: i64 = timestamp_parse_rfc3339("2026-12-23T12:00:00Z").unwrap();
    // Check a good waiver - Purpose: Ten days away is valid
    assert_eq!(waiver_registry_classify(&waiver("team", "migrating", "2027-01-02T12:00:00Z"), now, 90), WaiverState::Valid);
    // Check a missing owner - Purpose: Owner is mandatory
    assert_eq!(waiver_registry_classify(&waiver("", "migrating", "2027-01-02T12:00:00Z"), now, 90), WaiverState::Incomplete);
    // Check a missing reason - Purpose: Reason is mandatory
    assert_eq!(waiver_registry_classify(&waiver("team", "", "2027-01-02T12:00:00Z"), now, 90), WaiverState::Incomplete);
    // Check a bad date format - Purpose: A date in the wrong format is incomplete
    assert_eq!(waiver_registry_classify(&waiver("team", "x", "next tuesday"), now, 90), WaiverState::Incomplete);
    // Check an expired waiver - Purpose: A past date is void
    assert_eq!(waiver_registry_classify(&waiver("team", "x", "2026-01-01T00:00:00Z"), now, 90), WaiverState::Expired);
    // Check a waiver that expires exactly now - Purpose: The boundary counts as expired
    assert_eq!(waiver_registry_classify(&waiver("team", "x", "2026-12-23T12:00:00Z"), now, 90), WaiverState::Expired);
    // Check a waiver ninety-one days away - Purpose: Longer than the maximum is refused
    assert_eq!(waiver_registry_classify(&waiver("team", "x", "2027-03-24T12:00:00Z"), now, 90), WaiverState::TooLong);
    // Check the audit lists the expired and the soon-to-expire waivers and not the distant one - Purpose: The audit shows what needs attention
    let audit = waiver_registry_audit(&[waiver("t", "x", "2026-01-01T00:00:00Z"), waiver("t", "x", "2027-01-02T12:00:00Z")], now, 30);
    // Check the audit has two entries with one expired - Purpose: Match the exit code rule
    assert!(audit.len() == 2 && audit.iter().filter(|entry| entry.expired).count() == 1);
}

// Mark the test - Purpose: Let the test runner find it
#[test]
// Define a test of the promotion rules - Purpose: Check every combination of status, export, and waiver against the expected verdict
fn promotion_verdict_covers_every_combination() {
    // Define the statuses and store in statuses - Purpose: Enumerate one axis
    for status in [AssertionStatus::Pass, AssertionStatus::Warning, AssertionStatus::Fail] {
        // Loop over export flags - Purpose: Enumerate the second axis
        for exported in [false, true] {
            // Loop over waiver flags - Purpose: Enumerate the third axis
            for waived in [false, true] {
                // Check the rule - Purpose: Verified exactly when any one of the three holds
                assert_eq!(promotion_verdict_is_verified(status, exported, waived), status == AssertionStatus::Pass || exported || waived);
            }
        }
    }
    // Check the tier pairs - Purpose: Only training-side with serving counts
    assert!(promotion_verdict_is_promotion_pair(Tier::TensorflowInputPipeline, Tier::ServingGraph) && promotion_verdict_is_promotion_pair(Tier::ServingGraph, Tier::BatchExtractTransformLoad));
    // Check pairs that do not count - Purpose: Streaming and model tiers are outside the promotion rule
    assert!(!promotion_verdict_is_promotion_pair(Tier::StreamingExtractTransformLoad, Tier::ServingGraph) && !promotion_verdict_is_promotion_pair(Tier::ModelGraph, Tier::ServingGraph));
    // Check an empty finding list passes - Purpose: No errors means pass
    assert_eq!(promotion_verdict_decide(&[]), Verdict::Pass);
}
