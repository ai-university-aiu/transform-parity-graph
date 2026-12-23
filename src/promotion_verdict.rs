// Import the tier type - Purpose: Recognize training-side and serving-side tiers
use crate::data_model::Tier;
// Import the report records - Purpose: Read findings and return a verdict
use crate::report_model::{AssertionStatus, Finding, Severity, Verdict};

// Define a function called promotion_verdict_is_promotion_pair with two tiers - Purpose: Tell whether a pair joins a training-side tier to the serving graph
pub fn promotion_verdict_is_promotion_pair(first: Tier, second: Tier) -> bool {
    // Define a helper meaning training-side and store in training_side - Purpose: Name the two tiers the Specification lists
    let training_side = |tier: Tier| tier == Tier::TensorflowInputPipeline || tier == Tier::BatchExtractTransformLoad;
    // Return true when one side is training-side and the other is serving - Purpose: Apply the promotion rule in either order
    (training_side(first) && second == Tier::ServingGraph) || (training_side(second) && first == Tier::ServingGraph)
}

// Define a function called promotion_verdict_is_verified with the assertion status, the export flag, and the waiver flag - Purpose: Decide whether a duplicate has evidence of agreement
pub fn promotion_verdict_is_verified(status: AssertionStatus, exported: bool, waived: bool) -> bool {
    // Return true when the assertion passed, an export is declared, or a valid waiver covers the pair - Purpose: Apply the three ways a duplicate becomes verified
    status == AssertionStatus::Pass || exported || waived
}

// Define a function called promotion_verdict_decide with parameter findings - Purpose: Give the overall verdict, fail while any error finding remains
pub fn promotion_verdict_decide(findings: &[Finding]) -> Verdict {
    // Conditional block: If any finding is an error, then fail - Purpose: Only errors block a promotion
    if findings.iter().any(|finding| finding.severity == Severity::Error) {
        // Return fail - Purpose: Block the promotion
        return Verdict::Fail;
    }
    // Return pass - Purpose: Allow the promotion
    Verdict::Pass
}
