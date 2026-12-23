// Import the JSON value type - Purpose: Walk documents and schemas as generic trees
use serde_json::Value;

// Define a function called schema_validator_validate with the document, schema, root schema, and path - Purpose: Check one document against one schema and name the first offending field path
pub fn schema_validator_validate(document: &Value, schema: &Value, root: &Value, path: &str) -> Result<(), String> {
    // Conditional block: If the schema holds a reference, then follow it - Purpose: Let shared definitions be written once
    if let Some(target) = schema.get("$ref").and_then(Value::as_str) {
        // Look up the referenced definition and store in resolved - Purpose: Find the schema the reference points at
        let resolved: &Value = root.pointer(target.trim_start_matches('#')).ok_or_else(|| format!("{}: unknown schema reference {}", path, target))?;
        // Return the result of validating against resolved to the calling function - Purpose: Continue the check with the real schema
        return schema_validator_validate(document, resolved, root, path);
    }
    // Check the type of the document and propagate any problem - Purpose: Reject a value of the wrong kind first
    schema_validator_check_type(document, schema, path)?;
    // Check the allowed values and propagate any problem - Purpose: Reject a value outside a fixed list
    schema_validator_check_enum(document, schema, path)?;
    // Check the minimum and propagate any problem - Purpose: Reject numbers that are too small
    schema_validator_check_minimum(document, schema, path)?;
    // Conditional block: If the document is an object, then check its fields - Purpose: Apply required and property rules
    if let Some(map) = document.as_object() {
        // Check the object fields and propagate any problem - Purpose: Name the exact bad field
        schema_validator_check_object(map, schema, root, path)?;
    }
    // Conditional block: If the document is an array, then check each item - Purpose: Apply the item rule to every element
    if let (Some(items), Some(item_schema)) = (document.as_array(), schema.get("items")) {
        // Loop block: For each position and item, perform the following operations - Purpose: Validate every element with its index in the path
        for (position, item) in items.iter().enumerate() {
            // Validate the item and propagate any problem - Purpose: Report the index of the bad element
            schema_validator_validate(item, item_schema, root, &format!("{}[{}]", path, position))?;
        }
    }
    // Return success to the calling function - Purpose: Tell the caller the document is valid
    Ok(())
}

// Define a function called schema_validator_check_type with the document, schema, and path - Purpose: Compare the JSON type of a value with the declared type
fn schema_validator_check_type(document: &Value, schema: &Value, path: &str) -> Result<(), String> {
    // Read the declared type and store in declared - Purpose: Find out what kind of value is required
    let declared: &str = match schema.get("type").and_then(Value::as_str) {
        // Use the declared type when present - Purpose: Apply the rule
        Some(text) => text,
        // Return success when no type is declared - Purpose: Leave untyped schemas unchecked
        None => return Ok(()),
    };
    // Decide whether the document matches and store in matches - Purpose: Test the value against the declared kind
    let matches: bool = match declared {
        // Accept a JSON object - Purpose: Objects must be maps
        "object" => document.is_object(),
        // Accept a JSON array - Purpose: Arrays must be lists
        "array" => document.is_array(),
        // Accept a JSON string - Purpose: Strings must be text
        "string" => document.is_string(),
        // Accept a JSON boolean - Purpose: Booleans must be true or false
        "boolean" => document.is_boolean(),
        // Accept any JSON number - Purpose: Numbers may be whole or decimal
        "number" => document.is_number(),
        // Accept a whole number only - Purpose: Integers must have no fraction
        "integer" => document.is_i64() || document.is_u64(),
        // Accept anything for an unknown type name - Purpose: Never reject because of a schema typo
        _ => true,
    };
    // Conditional block: If the document does not match, then report it - Purpose: Name the field and the expected type
    if !matches {
        // Return an error naming the path and the type - Purpose: Tell the user which field is wrong
        return Err(format!("{}: expected {}", path, declared));
    }
    // Return success to the calling function - Purpose: Tell the caller the type is right
    Ok(())
}

// Define a function called schema_validator_check_enum with the document, schema, and path - Purpose: Reject values outside a fixed list of choices
fn schema_validator_check_enum(document: &Value, schema: &Value, path: &str) -> Result<(), String> {
    // Conditional block: If the schema lists choices and the document is not one of them, then fail - Purpose: Enforce closed vocabularies such as tier names
    if let Some(choices) = schema.get("enum").and_then(Value::as_array) {
        // Conditional block: If no choice equals the document, then report it - Purpose: Name the field and show the allowed values
        if !choices.contains(document) {
            // Join the allowed choices into text and store in allowed - Purpose: Help the user fix the value
            let allowed: Vec<String> = choices.iter().map(|choice| choice.to_string()).collect();
            // Return an error naming the path and the choices - Purpose: Tell the user which value is not allowed
            return Err(format!("{}: value {} is not one of {}", path, document, allowed.join(", ")));
        }
    }
    // Return success to the calling function - Purpose: Tell the caller the value is allowed
    Ok(())
}

// Define a function called schema_validator_check_minimum with the document, schema, and path - Purpose: Reject numbers below the declared minimum
fn schema_validator_check_minimum(document: &Value, schema: &Value, path: &str) -> Result<(), String> {
    // Conditional block: If both a minimum and a number exist, then compare them - Purpose: Enforce non-negative sizes and tolerances
    if let (Some(minimum), Some(number)) = (schema.get("minimum").and_then(Value::as_f64), document.as_f64()) {
        // Conditional block: If the number is below the minimum, then report it - Purpose: Name the field that is too small
        if number < minimum {
            // Return an error naming the path and the minimum - Purpose: Tell the user the smallest allowed value
            return Err(format!("{}: value {} is below the minimum {}", path, number, minimum));
        }
    }
    // Return success to the calling function - Purpose: Tell the caller the number is large enough
    Ok(())
}

// Define a function called schema_validator_check_object with the map, schema, root, and path - Purpose: Check required fields, unknown fields, and each property
fn schema_validator_check_object(map: &serde_json::Map<String, Value>, schema: &Value, root: &Value, path: &str) -> Result<(), String> {
    // Loop block: For each required field name, perform the following operations - Purpose: Make sure every mandatory field is present
    for name in schema.get("required").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        // Conditional block: If the field is absent, then report it - Purpose: Name the missing field with its path
        if !map.contains_key(name) {
            // Return an error naming the missing field - Purpose: Tell the user what to add
            return Err(format!("{}.{}: required field is missing", path, name));
        }
    }
    // Read the property schemas and store in properties - Purpose: Know which fields are allowed and how to check them
    let properties: Option<&serde_json::Map<String, Value>> = schema.get("properties").and_then(Value::as_object);
    // Loop block: For each field in the document, perform the following operations - Purpose: Check every field present
    for (name, value) in map {
        // Conditional block: Match the field against the property list - Purpose: Choose between checking it and rejecting it
        match properties.and_then(|known| known.get(name)) {
            // Validate the field against its property schema - Purpose: Recurse into known fields
            Some(property_schema) => schema_validator_validate(value, property_schema, root, &format!("{}.{}", path, name))?,
            // Conditional block: Unknown field, so check additionalProperties - Purpose: Reject misspelled fields when the schema is closed
            None => schema_validator_check_additional(value, schema, root, path, name)?,
        }
    }
    // Return success to the calling function - Purpose: Tell the caller the object is valid
    Ok(())
}

// Define a function called schema_validator_check_additional with the value, schema, root, path, and field name - Purpose: Apply the rule for fields the schema does not list
fn schema_validator_check_additional(value: &Value, schema: &Value, root: &Value, path: &str, name: &str) -> Result<(), String> {
    // Conditional block: Match the additionalProperties rule - Purpose: Choose between reject, allow, and check
    match schema.get("additionalProperties") {
        // Reject the field when the rule is false - Purpose: Catch misspelled field names with their path
        Some(Value::Bool(false)) => Err(format!("{}.{}: unknown field", path, name)),
        // Validate the field against the given schema when the rule is a schema - Purpose: Support maps with typed values
        Some(extra_schema) if extra_schema.is_object() => schema_validator_validate(value, extra_schema, root, &format!("{}.{}", path, name)),
        // Allow the field in every other case - Purpose: Open objects accept extra fields
        _ => Ok(()),
    }
}
