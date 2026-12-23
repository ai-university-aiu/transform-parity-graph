// Declare the shared helper module - Purpose: Reuse node builders
mod common;
// Import the property testing macros - Purpose: Generate many random inputs for each rule
use proptest::prelude::*;
// Import the JSON macro - Purpose: Write test data inline
use serde_json::json;
// Import the library pieces under test - Purpose: Check rules that must always hold
use transform_parity_graph::canonical_form::{canonical_form_compute_specification_hash, canonical_form_normalize_value};
// Import the configuration - Purpose: Use default tolerances
use transform_parity_graph::configuration::configuration_default;
// Import the cross tier finder - Purpose: Build pairs
use transform_parity_graph::cross_tier_ownership::cross_tier_ownership_find_pairs;
// Import the data model helpers - Purpose: Write graphs as text
use transform_parity_graph::data_model::{data_model_to_canonical_json, Manifest};
// Import the equivalence resolution - Purpose: Compare a node with itself
use transform_parity_graph::equivalence_resolution::{equivalence_resolution_resolve_pair, ResolutionContext};
// Import the graph builder - Purpose: Build graphs from shuffled manifests
use transform_parity_graph::graph_builder::graph_builder_build_graph;
// Import the manifest reader result - Purpose: Wrap a manifest
use transform_parity_graph::manifest_reader::ManifestRead;
// Import the report model - Purpose: Name statuses
use transform_parity_graph::report_model::AssertionStatus;
// Import the sample chooser - Purpose: Check sampling rules
use transform_parity_graph::sample_reader::sample_reader_choose_rows;

// Start the property tests - Purpose: Group the generated tests under one macro
proptest! {
    // Set the number of cases - Purpose: Keep the run short but meaningful
    #![proptest_config(ProptestConfig::with_cases(48))]
    // Mark the test - Purpose: Let the test runner find it
    #[test]
    // Define the shuffle property - Purpose: Shuffling the nodes of a manifest never changes the graph bytes
    fn shuffling_nodes_never_changes_the_graph(order in Just(vec![0usize, 1, 2, 3, 4]).prop_shuffle()) {
        // Build the five node descriptions and store in pool - Purpose: A fixed pool to arrange
        let pool: Vec<serde_json::Value> = (0..5).map(|index| json!({"node_identifier": format!("node_{}", index), "owner": "team", "tier": if index % 2 == 0 { "serving_graph" } else { "model_graph" }, "outputs": [{"canonical_identifier": "shared", "data_type": "float64"}], "operation_graph": [{"step_identifier": "shared", "operation_type": "power", "input_references": ["x"], "parameters": {"exponent": index}}]})).collect();
        // Arrange the nodes in the generated order and store in arranged - Purpose: The shuffled manifest
        let arranged: Vec<serde_json::Value> = order.iter().map(|position| pool[*position].clone()).collect();
        // Build both manifests and store in the pair - Purpose: Shuffled and sorted
        let build = |nodes: Vec<serde_json::Value>| -> String { let manifest: Manifest = serde_json::from_value(json!({"manifest_version": "1", "pipeline_name": "p", "nodes": nodes})).unwrap(); data_model_to_canonical_json(&graph_builder_build_graph(&ManifestRead { manifest, comment_waivers: Vec::new(), manifest_digest: "d".to_string() }, "m", b"").unwrap()).unwrap() };
        // Check the bytes are equal - Purpose: Order must not matter
        prop_assert_eq!(build(arranged), build(pool));
    }
    // Mark the test - Purpose: Let the test runner find it
    #[test]
    // Define the renaming property - Purpose: Renaming a step never changes the specification hash
    fn renaming_a_step_never_changes_the_hash(name in "[a-z]{1,10}", exponent in 0.1f64..5.0) {
        // Build the baseline and store in baseline - Purpose: The reference node
        let baseline = common::common_node(json!({"node_identifier": "a", "owner": "t", "tier": "serving_graph", "outputs": [{"canonical_identifier": "out", "data_type": "float64"}], "operation_graph": [{"step_identifier": "out", "operation_type": "power", "input_references": ["x"], "parameters": {"exponent": exponent}}]}));
        // Build the renamed node and store in renamed - Purpose: The same recipe with another step name
        let renamed = common::common_node(json!({"node_identifier": "b", "owner": "t", "tier": "model_graph", "outputs": [{"canonical_identifier": "out", "data_type": "float64"}], "operation_graph": [{"step_identifier": name, "operation_type": "power", "input_references": ["x"], "parameters": {"exponent": exponent}}]}));
        // Check the hashes are equal - Purpose: Intermediate names are dropped
        prop_assert_eq!(canonical_form_compute_specification_hash(&baseline), canonical_form_compute_specification_hash(&renamed));
    }
    // Mark the test - Purpose: Let the test runner find it
    #[test]
    // Define the idempotence property - Purpose: Normalizing twice gives the same result as normalizing once
    fn normalizing_twice_equals_normalizing_once(number in -1.0e9f64..1.0e9, whole in -1000i64..1000) {
        // Check a decimal and a whole number - Purpose: Both spellings must settle after one pass
        for value in [json!(number), json!(whole), json!({"inner": [number, whole]})] {
            // Normalize once and store in once - Purpose: The first pass
            let once = canonical_form_normalize_value(&value);
            // Check a second pass changes nothing - Purpose: Idempotence
            prop_assert_eq!(canonical_form_normalize_value(&once), once);
        }
    }
    // Mark the test - Purpose: Let the test runner find it
    #[test]
    // Define the self comparison property - Purpose: Comparing a node with itself on any sample always passes
    fn a_node_compared_with_itself_always_passes(exponent in 0.1f64..4.0, values in proptest::collection::vec(0.0f64..1000.0, 100..150)) {
        // Build the node and store in first - Purpose: One recipe
        let first = common::common_node(json!({"node_identifier": "a", "owner": "t", "tier": "serving_graph", "outputs": [{"canonical_identifier": "out", "data_type": "float64"}], "operation_graph": [{"step_identifier": "out", "operation_type": "power", "input_references": ["x"], "parameters": {"exponent": exponent}}]}));
        // Copy it into another tier with a forged hash and store in second - Purpose: Force the shadow evaluation instead of the static shortcut
        let mut second = first.clone();
        // Rename the copy - Purpose: Make it a distinct node
        second.node_identifier = "b".to_string();
        // Move the copy to another tier - Purpose: Make the pair cross-tier
        second.tier = transform_parity_graph::data_model::Tier::ModelGraph;
        // Forge the hash - Purpose: Defeat the static shortcut
        second.specification_hash = "forged".to_string();
        // Build the pair list and store in nodes - Purpose: Use the real pair finder
        let nodes = vec![first, second];
        // Find the pairs and store in pairs - Purpose: Get the one pair
        let pairs = cross_tier_ownership_find_pairs(&nodes);
        // Build the sample table and store in table - Purpose: Generated rows
        let table = common::common_table(&[("x", values)]);
        // Create the context and store in context - Purpose: Pass the settings
        let context = ResolutionContext { sample: Some(&table), minimum_sample_count: 100, random_seed: 0, tolerance: configuration_default().default_tolerances["float64"] };
        // Resolve and check the status - Purpose: A node always agrees with itself
        prop_assert_eq!(equivalence_resolution_resolve_pair(&pairs[0], &context).assertion.status, AssertionStatus::Pass);
    }
    // Mark the test - Purpose: Let the test runner find it
    #[test]
    // Define the sampling property - Purpose: Chosen rows are unique, ordered, in range, and as many as the limit allows
    fn sampling_chooses_unique_ordered_rows(count in 0usize..500, limit in 0usize..600, seed in any::<u64>()) {
        // Choose the rows and store in chosen - Purpose: Run the function under test
        let chosen = sample_reader_choose_rows(count, limit, seed);
        // Check the length rule - Purpose: Never more than the limit unless the limit is zero
        prop_assert_eq!(chosen.len(), if limit == 0 { count } else { count.min(limit) });
        // Check strict ordering and range - Purpose: Unique, sorted, inside the file
        prop_assert!(chosen.windows(2).all(|pair| pair[0] < pair[1]) && chosen.iter().all(|row| *row < count));
    }
}
