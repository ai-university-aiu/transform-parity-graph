// Import the deserializer pieces - Purpose: Build a walker that sees every key of every object
use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
// Import the set type - Purpose: Remember the keys already seen in one object
use std::collections::HashSet;

// Define the text that starts every refusal - Purpose: Tell a repeated key refusal apart from an ordinary parse error
const REFUSAL_START: &str = "repeated key ";

// Define a record called KeyWalker with no fields - Purpose: Give serde a type whose reading walks a whole document and keeps nothing
struct KeyWalker;

// Define a visitor with no fields - Purpose: Visit every item of the document and track the keys of each object
struct KeyWalkerVisitor;

// Implement the visitor for the walker - Purpose: Describe how each kind of JSON item is walked
impl<'de> Visitor<'de> for KeyWalkerVisitor {
    // Name the output type - Purpose: The walker keeps no value
    type Value = ();

    // Define the expectation text - Purpose: Give serde a sentence for its own error messages
    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        // Write the sentence - Purpose: Describe what the walker accepts
        formatter.write_str("any JSON value")
    }

    // Define the boolean case - Purpose: Nothing to check in a boolean
    fn visit_bool<E>(self, _value: bool) -> Result<(), E> {
        // Return success - Purpose: Accept the item
        Ok(())
    }

    // Define the signed integer case - Purpose: Nothing to check in a number
    fn visit_i64<E>(self, _value: i64) -> Result<(), E> {
        // Return success - Purpose: Accept the item
        Ok(())
    }

    // Define the unsigned integer case - Purpose: Nothing to check in a number
    fn visit_u64<E>(self, _value: u64) -> Result<(), E> {
        // Return success - Purpose: Accept the item
        Ok(())
    }

    // Define the decimal case - Purpose: Nothing to check in a number
    fn visit_f64<E>(self, _value: f64) -> Result<(), E> {
        // Return success - Purpose: Accept the item
        Ok(())
    }

    // Define the text case - Purpose: Nothing to check in a string value
    fn visit_str<E>(self, _value: &str) -> Result<(), E> {
        // Return success - Purpose: Accept the item
        Ok(())
    }

    // Define the null case - Purpose: Nothing to check in null
    fn visit_unit<E>(self) -> Result<(), E> {
        // Return success - Purpose: Accept the item
        Ok(())
    }

    // Define the list case - Purpose: Walk every item so objects inside lists are checked
    fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<(), A::Error> {
        // Loop block: While another item exists, walk it - Purpose: Visit every item
        while access.next_element::<KeyWalker>()?.is_some() {}
        // Return success - Purpose: Every item was walked
        Ok(())
    }

    // Define the object case - Purpose: Read every key, refuse a key already seen in this object, and walk every value
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<(), A::Error> {
        // Create the empty key set and store in seen - Purpose: Remember the decoded keys of this one object
        let mut seen: HashSet<String> = HashSet::new();
        // Loop block: While another key exists, read it - Purpose: Visit every pair
        while let Some(key) = access.next_key::<String>()? {
            // Conditional block: If the decoded key was already seen, then refuse - Purpose: A repeated key is nearly always a mistake or tampering and the last one would silently win
            if seen.contains(&key) {
                // Return the refusal naming the key, written as one safe JSON string - Purpose: Name only the key, on one line, whatever characters it holds
                return Err(serde::de::Error::custom(format!("{}{}", REFUSAL_START, serde_json::to_string(&key).unwrap_or_default())));
            }
            // Remember the key - Purpose: Catch a later repeat
            seen.insert(key);
            // Walk the value - Purpose: Check nested objects too
            access.next_value::<KeyWalker>()?;
        }
        // Return success - Purpose: No repeat in this object
        Ok(())
    }
}

// Implement reading for the walker - Purpose: Let serde read any item through the visitor
impl<'de> Deserialize<'de> for KeyWalker {
    // Define the reading function - Purpose: Ask the deserializer to describe whatever item comes next
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Walk the item and return the empty walker - Purpose: Share one rule for every nesting level
        deserializer.deserialize_any(KeyWalkerVisitor).map(|_| KeyWalker)
    }
}

// Define a function called repeated_json_key_checker_check_bytes with the bytes - Purpose: Return Ok when no object in the JSON document repeats a key, and an error naming the key with line and column when one does; anything malformed passes so the existing parser reports its usual error
pub fn repeated_json_key_checker_check_bytes(bytes: &[u8]) -> Result<(), String> {
    // Create the reader over the bytes and store in reader - Purpose: Walk the document with the same parser the tool uses
    let mut reader = serde_json::Deserializer::from_slice(bytes);
    // Walk the document and store in outcome - Purpose: Find the first repeated key
    let outcome = KeyWalker::deserialize(&mut reader);
    // Conditional block: Match the outcome - Purpose: Refuse only repeats and leave every other problem to the existing parser
    match outcome {
        // Accept a document with no repeat - Purpose: Distinct keys pass
        Ok(_) => Ok(()),
        // Refuse a repeat with its line and column - Purpose: Help the author find it
        Err(problem) if problem.to_string().starts_with(REFUSAL_START) => Err(problem.to_string()),
        // Pass anything else through - Purpose: Keep every existing error message and exit code unchanged
        Err(_) => Ok(()),
    }
}

// Define a function called repeated_json_key_checker_check_text with the text - Purpose: Check JSON text, the same as the bytes form
pub fn repeated_json_key_checker_check_text(text: &str) -> Result<(), String> {
    // Check the bytes of the text and return the result - Purpose: Share one rule
    repeated_json_key_checker_check_bytes(text.as_bytes())
}
