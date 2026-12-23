// Import the ordered map type - Purpose: Group nodes by canonical output in sorted order
use std::collections::BTreeMap;
// Import the node and edge records - Purpose: Read tiers, outputs, and declared exports
use crate::data_model::{ParityEdge, Relation, TransformNode};

// Define a record called DuplicatePair - Purpose: Name two nodes in different tiers that write the same canonical output
pub struct DuplicatePair<'a> {
    // Declare the canonical identifier - Purpose: Name the shared output
    pub canonical_identifier: String,
    // Declare the first node - Purpose: Hold one node of the pair
    pub first: &'a TransformNode,
    // Declare the second node - Purpose: Hold the other node of the pair
    pub second: &'a TransformNode,
}

// Define a function called cross_tier_ownership_find_pairs with parameter nodes - Purpose: Find every pair of nodes in different tiers that write the same canonical output
pub fn cross_tier_ownership_find_pairs(nodes: &[TransformNode]) -> Vec<DuplicatePair<'_>> {
    // Create an empty map called groups - Purpose: Group nodes by the output they write
    let mut groups: BTreeMap<String, BTreeMap<String, &TransformNode>> = BTreeMap::new();
    // Loop block: For each node and each of its outputs, perform the following operations - Purpose: Fill the groups
    for node in nodes {
        // Loop block: For each output of the node - Purpose: A node may write several outputs
        for output in &node.outputs {
            // Add the node to the group, keyed by node identifier - Purpose: Count a node once per output and keep a stable order
            groups.entry(output.canonical_identifier.clone()).or_default().insert(node.node_identifier.clone(), node);
        }
    }
    // Create an empty list called pairs - Purpose: Collect the duplicates
    let mut pairs: Vec<DuplicatePair> = Vec::new();
    // Loop block: For each group, perform the following operations - Purpose: Pair up the members
    for (canonical_identifier, members) in &groups {
        // Collect the members and store in list - Purpose: Index them by position
        let list: Vec<&&TransformNode> = members.values().collect();
        // Loop block: For each earlier position and each later position, perform the following operations - Purpose: Visit every unordered pair once
        for (first_position, first) in list.iter().enumerate() {
            // Loop block: For each later member - Purpose: Complete the pair
            for second in list.iter().skip(first_position + 1) {
                // Conditional block: If the tiers differ, then record the pair - Purpose: Only cross-tier sharing counts as a duplicate
                if first.tier != second.tier {
                    // Add the pair to pairs - Purpose: Record the duplicate
                    pairs.push(DuplicatePair { canonical_identifier: canonical_identifier.clone(), first, second });
                }
            }
        }
    }
    // Return the pairs - Purpose: Hand back the duplicates in a stable order
    pairs
}

// Define a function called cross_tier_ownership_is_exported with the edges and two node identifiers - Purpose: Tell whether an exports_to edge links two nodes in either direction
pub fn cross_tier_ownership_is_exported(edges: &[ParityEdge], first: &str, second: &str) -> bool {
    // Return true when any exports_to edge joins the two nodes - Purpose: A declared export means the sharing is intended
    edges.iter().any(|edge| edge.relation == Relation::ExportsTo && ((edge.source_node_identifier == first && edge.target_node_identifier == second) || (edge.source_node_identifier == second && edge.target_node_identifier == first)))
}
