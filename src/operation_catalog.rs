// Import the ordered map type - Purpose: Return parameter defaults in sorted order
use std::collections::BTreeMap;
// Import the JSON value type and macro - Purpose: Write default constants as JSON values
use serde_json::{json, Value};

// Define a function called operation_catalog_names - Purpose: List every operation of the first release catalog
pub fn operation_catalog_names() -> Vec<&'static str> {
    // Return the twelve names to the calling function - Purpose: Give one source of truth for what the catalog holds
    vec!["scale_to_z_score", "scale_to_range", "clip", "logarithm", "power", "bucketize", "vocabulary_lookup", "hash_bucket", "cast", "fill_missing", "one_hot", "resize_image"]
}

// Define a function called operation_catalog_contains with parameter name - Purpose: Tell whether an operation is in the catalog
pub fn operation_catalog_contains(name: &str) -> bool {
    // Return whether the name is listed - Purpose: Decide if a step can be seen inside
    operation_catalog_names().contains(&name)
}

// Define a function called operation_catalog_has_numeric_evaluation with parameter name - Purpose: Tell whether the shadow evaluation can compute an operation
pub fn operation_catalog_has_numeric_evaluation(name: &str) -> bool {
    // Return true for catalog entries other than resize_image - Purpose: Image resizing is compared statically only in this release
    operation_catalog_contains(name) && name != "resize_image"
}

// Define a function called operation_catalog_is_commutative with parameter name - Purpose: Tell whether the order of an operation's operands does not matter
pub fn operation_catalog_is_commutative(name: &str) -> bool {
    // Return true for the four order-free operation names - Purpose: Let normalization sort their operands even though none is in the first catalog
    matches!(name, "add" | "multiply" | "minimum" | "maximum")
}

// Define a function called operation_catalog_defaults with parameter name - Purpose: Give the default parameters that normalization writes out explicitly
pub fn operation_catalog_defaults(name: &str) -> BTreeMap<String, Value> {
    // Choose the default parameters by name and store in defaults - Purpose: Make an omitted default equal to the same value written out
    let defaults: Value = match name {
        // Give the z-score defaults - Purpose: Divide by the count unless the recipe says sample
        "scale_to_z_score" => json!({"divisor": "population"}),
        // Give the range defaults - Purpose: Scale into zero to one unless told otherwise
        "scale_to_range" => json!({"minimum": 0, "maximum": 1}),
        // Give the logarithm defaults - Purpose: Use the natural logarithm with no offset
        "logarithm" => json!({"base": std::f64::consts::E, "offset": 0}),
        // Give the vocabulary defaults - Purpose: Return negative one for unknown words
        "vocabulary_lookup" => json!({"default_value": -1}),
        // Give the fill defaults - Purpose: Fill gaps with zero
        "fill_missing" => json!({"value": 0}),
        // Give the resize defaults - Purpose: Use bilinear interpolation
        "resize_image" => json!({"method": "bilinear"}),
        // Give no defaults for the others - Purpose: Their parameters are all required or optional with no value
        _ => json!({}),
    };
    // Convert the JSON object into a map and return it - Purpose: Hand back sorted defaults
    defaults.as_object().map(|map| map.iter().map(|(key, value)| (key.clone(), value.clone())).collect()).unwrap_or_default()
}
