// Import collection types - Purpose: Detect duplicate identifiers and run the cycle search
use std::collections::{BTreeMap, BTreeSet};
// Import the data records - Purpose: Build the graph file
use crate::data_model::{CanonicalOutput, ParityEdge, Relation, TransformGraph, TransformNode, Waiver};
// Import the canonical form functions - Purpose: Fill each specification hash
use crate::canonical_form::canonical_form_compute_specification_hash;
// Import the pairing function - Purpose: Derive duplicate edges
use crate::cross_tier_ownership::cross_tier_ownership_find_pairs;
// Import the error types - Purpose: Report bad manifests
use crate::error_model::{error_model_new, ErrorKind, ToolResult};
// Import the manifest reader result - Purpose: Read the parsed manifest
use crate::manifest_reader::ManifestRead;
// Import the opaque marker - Purpose: Fail closed on unseen nodes
use crate::opaque_function::opaque_function_mark_unknown;

// Define the schema version written into every graph - Purpose: Let readers detect format changes
pub const GRAPH_SCHEMA_VERSION: &str = "1.0.0";

// Define a function called graph_builder_line_index with parameter text - Purpose: Map each node identifier written in the manifest to the first line that declares it, in one pass
fn graph_builder_line_index(text: &str) -> BTreeMap<String, u64> {
    // Create an empty map called index - Purpose: Collect identifiers and lines
    let mut index: BTreeMap<String, u64> = BTreeMap::new();
    // Loop block: For each line with its position, perform the following operations - Purpose: Visit every line once
    for (position, line) in text.lines().enumerate() {
        // Loop block: For each place the key appears on the line, perform the following operations - Purpose: Handle several nodes written on one line
        for (offset, _) in line.match_indices("node_identifier") {
            // Take the text after the key and store in rest - Purpose: Read the value that follows
            let rest: &str = &line[offset + "node_identifier".len()..];
            // Skip to the value and store in value - Purpose: Pass the quote, colon, and spaces
            let value: &str = rest.trim_start_matches(|character: char| character == '"' || character == '\'' || character == ':' || character.is_whitespace());
            // Cut the value at the first closing character and store in name - Purpose: Read just the identifier
            let name: &str = value.split(|character: char| character == '"' || character == '\'' || character == ',' || character == '}' || character.is_whitespace()).next().unwrap_or("");
            // Conditional block: If the name is not empty, then record its first line - Purpose: Keep the first declaration
            if !name.is_empty() {
                // Insert the line number unless one exists - Purpose: Lines start at one
                index.entry(name.to_string()).or_insert(position as u64 + 1);
            }
        }
    }
    // Return the map - Purpose: Hand back the index
    index
}

// Define a function called graph_builder_prepare_nodes with the read manifest, location, and text - Purpose: Check, mark, hash, locate, and sort the nodes
fn graph_builder_prepare_nodes(read: &ManifestRead, location: &str, text: &str) -> ToolResult<Vec<TransformNode>> {
    // Conditional block: If the manifest asks for an importer, then fail honestly - Purpose: Importers are not built in version 0.1.0
    if let Some(import) = read.manifest.imports.first() {
        // Return an importer error naming the importer - Purpose: Tell the user to declare the nodes directly
        return Err(error_model_new(ErrorKind::ImporterError, &format!("imports[0].importer: importer {} is not built in version 0.1.0; declare the nodes in the manifest instead", import.importer)));
    }
    // Copy the nodes and store in nodes - Purpose: Work on our own list
    let mut nodes: Vec<TransformNode> = read.manifest.nodes.clone();
    // Index the declaration lines and store in lines - Purpose: Locate every node in one pass instead of one search per node
    let lines: BTreeMap<String, u64> = graph_builder_line_index(text);
    // Create an empty set called seen - Purpose: Detect repeated identifiers
    let mut seen: BTreeSet<String> = BTreeSet::new();
    // Loop block: For each node, perform the following operations - Purpose: Prepare every node
    for (position, node) in nodes.iter_mut().enumerate() {
        // Conditional block: If the identifier was seen before, then fail - Purpose: Identifiers must be unique inside a graph
        if !seen.insert(node.node_identifier.clone()) {
            // Return a manifest error naming the field path - Purpose: Tell the user which node repeats
            return Err(error_model_new(ErrorKind::ManifestError, &format!("nodes[{}].node_identifier: {} is declared twice", position, node.node_identifier)));
        }
        // Mark the node unknown when its inside cannot be seen - Purpose: Fail closed
        opaque_function_mark_unknown(node);
        // Fill the specification hash - Purpose: Fingerprint the normalized recipe
        node.specification_hash = canonical_form_compute_specification_hash(node);
        // Conditional block: If the node declares no line, then locate it - Purpose: Let findings point at the manifest
        if node.source_location.line_number == 0 {
            // Set the location to the manifest file and found line - Purpose: Support annotations
            node.source_location.file_location = location.to_string();
            // Set the line number - Purpose: Support annotations
            node.source_location.line_number = lines.get(&node.node_identifier).copied().unwrap_or(0);
        }
    }
    // Sort the nodes by identifier - Purpose: Make node order in the manifest irrelevant
    nodes.sort_by(|left, right| left.node_identifier.cmp(&right.node_identifier));
    // Return the nodes - Purpose: Hand back the prepared list
    Ok(nodes)
}

// Define a function called graph_builder_derive_edges with the nodes and declared edges - Purpose: Combine declared edges with duplicates_feature edges found by the ownership check
fn graph_builder_derive_edges(nodes: &[TransformNode], declared: &[ParityEdge]) -> Vec<ParityEdge> {
    // Create a map called edges keyed by edge identifier - Purpose: Remove repeated edges and sort them
    let mut edges: BTreeMap<String, ParityEdge> = BTreeMap::new();
    // Loop block: For each declared edge, perform the following operations - Purpose: Keep what the author wrote
    for declared_edge in declared {
        // Copy the edge and store in edge - Purpose: Fill in blanks
        let mut edge: ParityEdge = declared_edge.clone();
        // Conditional block: If the identifier is blank, then build one - Purpose: Name every edge deterministically
        if edge.edge_identifier.is_empty() {
            // Set the identifier from relation and endpoints - Purpose: Give a stable name
            edge.edge_identifier = format!("{}:{}:{}", serde_json::to_value(edge.relation).ok().and_then(|value| value.as_str().map(String::from)).unwrap_or_default(), edge.source_node_identifier, edge.target_node_identifier);
        }
        // Mark a declared export as verified - Purpose: A declared export is the author's evidence
        edge.verified = edge.verified || edge.relation == Relation::ExportsTo;
        // Insert the edge - Purpose: Keep it
        edges.insert(edge.edge_identifier.clone(), edge);
    }
    // Loop block: For each duplicate pair, perform the following operations - Purpose: Draw the duplicates
    for pair in cross_tier_ownership_find_pairs(nodes) {
        // Create the identifier and store in identifier - Purpose: Name the duplicate edge
        let identifier: String = format!("duplicates_feature:{}:{}:{}", pair.first.node_identifier, pair.second.node_identifier, pair.canonical_identifier);
        // Decide whether the recipes are identical and store in verified - Purpose: Equal fingerprints of visible recipes are static evidence
        let verified: bool = pair.first.specification_hash == pair.second.specification_hash && !pair.first.operation_graph.is_empty() && !pair.second.operation_graph.is_empty();
        // Insert the duplicate edge - Purpose: Show the duplicate on the map
        edges.insert(identifier.clone(), ParityEdge { edge_identifier: identifier, source_node_identifier: pair.first.node_identifier.clone(), target_node_identifier: pair.second.node_identifier.clone(), relation: Relation::DuplicatesFeature, verified });
    }
    // Return the edges in key order - Purpose: Hand back a sorted list
    edges.into_values().collect()
}

// Define a function called graph_builder_detect_cycle with the node identifiers and edges - Purpose: Fail when exports_to or consumes_raw edges loop back on themselves
pub fn graph_builder_detect_cycle(node_identifiers: &[String], edges: &[ParityEdge]) -> ToolResult<()> {
    // Create the incoming count map and store in incoming - Purpose: Count arrows entering each node
    let mut incoming: BTreeMap<&str, usize> = node_identifiers.iter().map(|identifier| (identifier.as_str(), 0)).collect();
    // Keep only the flow edges whose ends both exist and store in flow - Purpose: Duplicate and shadow edges are symmetric and cannot form flow loops
    let flow: Vec<&ParityEdge> = edges.iter().filter(|edge| matches!(edge.relation, Relation::ExportsTo | Relation::ConsumesRaw) && incoming.contains_key(edge.source_node_identifier.as_str()) && incoming.contains_key(edge.target_node_identifier.as_str())).collect();
    // Loop block: For each flow edge, perform the following operations - Purpose: Fill the incoming counts
    for edge in &flow {
        // Add one to the target count - Purpose: Count the arrow
        *incoming.entry(edge.target_node_identifier.as_str()).or_insert(0) += 1;
    }
    // Create the outgoing map and store in outgoing - Purpose: Find the arrows leaving a node without scanning every edge
    let mut outgoing: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    // Loop block: For each flow edge, perform the following operations - Purpose: Fill the outgoing map
    for edge in &flow {
        // Add the target to the source's list - Purpose: Record the arrow
        outgoing.entry(edge.source_node_identifier.as_str()).or_default().push(edge.target_node_identifier.as_str());
    }
    // Create the ready list and store in ready - Purpose: Start from nodes nothing points at
    let mut ready: Vec<&str> = incoming.iter().filter(|(_, count)| **count == 0).map(|(name, _)| *name).collect();
    // Create a number variable called visited with initial value zero - Purpose: Count nodes removed from the graph
    let mut visited: usize = 0;
    // Loop block: While ready is not empty, repeat the following steps - Purpose: Peel off nodes one at a time
    while let Some(name) = ready.pop() {
        // Add one to visited - Purpose: Count the removed node
        visited += 1;
        // Loop block: For each target of the node, perform the following operations - Purpose: Remove its arrows
        for target in outgoing.get(name).into_iter().flatten() {
            // Find the target count and store in count - Purpose: Remove the arrow
            let count: &mut usize = incoming.entry(target).or_insert(0);
            // Lower the count - Purpose: One fewer arrow enters the target
            *count -= 1;
            // Conditional block: If the target has no arrows left, then it is ready - Purpose: Continue the peeling
            if *count == 0 {
                // Add the target to ready - Purpose: Process it next
                ready.push(target);
            }
        }
    }
    // Conditional block: If some nodes were never removed, then a cycle exists - Purpose: Report cycle_detected
    if visited != node_identifiers.len() {
        // Return a manifest error - Purpose: Fail with exit code two as the Specification requires
        return Err(error_model_new(ErrorKind::ManifestError, "cycle_detected: the exports_to and consumes_raw edges loop back on themselves"));
    }
    // Return success - Purpose: The graph is acyclic
    Ok(())
}

// Define a function called graph_builder_collect_outputs with the nodes and declared outputs - Purpose: List each canonical output once with its agreed data type
fn graph_builder_collect_outputs(nodes: &[TransformNode], declared: &[CanonicalOutput]) -> Vec<CanonicalOutput> {
    // Create a map called outputs - Purpose: Hold one type per canonical identifier
    let mut outputs: BTreeMap<String, String> = BTreeMap::new();
    // Loop block: For each output of each node, perform the following operations - Purpose: Learn types from the nodes first
    for output in nodes.iter().flat_map(|node| node.outputs.iter()) {
        // Insert the type only if none is known - Purpose: Let the first node in identifier order set the type
        outputs.entry(output.canonical_identifier.clone()).or_insert_with(|| output.data_type.clone());
    }
    // Loop block: For each declared output, perform the following operations - Purpose: Let the manifest override the agreed type
    for output in declared {
        // Insert or replace the type - Purpose: The manifest is the authority
        outputs.insert(output.canonical_identifier.clone(), output.data_type.clone());
    }
    // Return the outputs as records - Purpose: Hand back a sorted list
    outputs.into_iter().map(|(canonical_identifier, data_type)| CanonicalOutput { canonical_identifier, data_type }).collect()
}

// Define a function called graph_builder_collect_waivers with the read manifest - Purpose: Merge manifest waivers and comment waivers and name each one
fn graph_builder_collect_waivers(read: &ManifestRead) -> Vec<Waiver> {
    // Join the two lists and store in waivers - Purpose: Treat both forms alike
    let mut waivers: Vec<Waiver> = read.manifest.waivers.iter().chain(read.comment_waivers.iter()).cloned().collect();
    // Loop block: For each waiver, perform the following operations - Purpose: Fill in blanks
    for waiver in waivers.iter_mut() {
        // Conditional block: If the kind is blank, then set it - Purpose: There is only one kind
        if waiver.kind.is_empty() {
            // Set the kind - Purpose: Fill the default
            waiver.kind = "allow_duplicate".to_string();
        }
        // Conditional block: If the identifier is blank, then build one - Purpose: Name every waiver
        if waiver.waiver_identifier.is_empty() {
            // Set the identifier from the two nodes - Purpose: Give a stable name
            waiver.waiver_identifier = format!("waiver:{}:{}", waiver.first_node_identifier, waiver.second_node_identifier);
        }
    }
    // Sort the waivers by identifier - Purpose: Make waiver order irrelevant
    waivers.sort_by(|left, right| left.waiver_identifier.cmp(&right.waiver_identifier));
    // Return the waivers - Purpose: Hand back the list
    waivers
}

// Define a function called graph_builder_build_graph with the read manifest, its location, and its bytes - Purpose: Assemble the whole transform graph from a validated manifest
pub fn graph_builder_build_graph(read: &ManifestRead, location: &str, bytes: &[u8]) -> ToolResult<TransformGraph> {
    // Convert the bytes to text and store in text - Purpose: Search for line numbers
    let text: String = String::from_utf8_lossy(bytes).to_string();
    // Prepare the nodes and store in nodes - Purpose: Mark, hash, locate, and sort
    let nodes: Vec<TransformNode> = graph_builder_prepare_nodes(read, location, &text)?;
    // Derive the edges and store in edges - Purpose: Combine declared and duplicate edges
    let edges: Vec<ParityEdge> = graph_builder_derive_edges(&nodes, &read.manifest.edges);
    // Collect the identifiers and store in identifiers - Purpose: Prepare the cycle search
    let identifiers: Vec<String> = nodes.iter().map(|node| node.node_identifier.clone()).collect();
    // Search for a cycle - Purpose: Refuse graphs that loop
    graph_builder_detect_cycle(&identifiers, &edges)?;
    // Return the finished graph - Purpose: Hand the graph to the caller
    Ok(TransformGraph { schema_version: GRAPH_SCHEMA_VERSION.to_string(), tool_version: env!("CARGO_PKG_VERSION").to_string(), manifest_digest: read.manifest_digest.clone(), pipeline_name: read.manifest.pipeline_name.clone(), canonical_outputs: graph_builder_collect_outputs(&nodes, &read.manifest.canonical_outputs), nodes, edges, assertions: Vec::new(), waivers: graph_builder_collect_waivers(read), tolerance_overrides: read.manifest.tolerance_overrides.clone(), sample_data: read.manifest.sample_data.clone() })
}
