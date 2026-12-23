// Import the node and state records - Purpose: Read and change the frozen state
use crate::data_model::{FrozenState, TransformNode};
// Import the catalog check - Purpose: Spot operations the tool cannot see inside
use crate::operation_catalog::operation_catalog_contains;

// Define a function called opaque_function_is_opaque with parameter node - Purpose: Decide whether the inside of a node cannot be seen
pub fn opaque_function_is_opaque(node: &TransformNode) -> bool {
    // Return true when the recipe is empty or holds an operation outside the catalog - Purpose: Fail closed on anything not understood
    node.operation_graph.is_empty() || node.operation_graph.iter().any(|step| !operation_catalog_contains(&step.operation_type))
}

// Define a function called opaque_function_mark_unknown with parameter node - Purpose: Set frozen_state to unknown for every node whose inside cannot be seen
pub fn opaque_function_mark_unknown(node: &mut TransformNode) {
    // Conditional block: If the node is opaque, then mark it unknown - Purpose: Unknown means unsafe under strict mode
    if opaque_function_is_opaque(node) {
        // Set the frozen state to unknown - Purpose: Record that nobody can vouch for the node
        node.frozen_state = FrozenState::Unknown;
    }
}
