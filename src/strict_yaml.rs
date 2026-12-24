// Import the deserializer pieces - Purpose: Build a reader that sees every key of every mapping
use serde::de::{Deserialize, DeserializeOwned, Deserializer, MapAccess, SeqAccess, Visitor};
// Import the generic value and map types - Purpose: Hold the parsed document
use serde_json::{Map, Number, Value};

// Define a record called StrictValue wrapping a generic value - Purpose: Give serde a type whose reading refuses repeated keys
struct StrictValue(Value);

// Define a visitor with no fields - Purpose: Build the generic value piece by piece while checking keys
struct StrictVisitor;

// Implement the visitor for the strict value - Purpose: Describe how each kind of YAML item becomes a generic value
impl<'de> Visitor<'de> for StrictVisitor {
    // Name the output type - Purpose: Tell serde what the visitor produces
    type Value = Value;

    // Define the expectation text - Purpose: Give serde a sentence for its own error messages
    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        // Write the sentence - Purpose: Describe what the reader accepts
        formatter.write_str("any YAML value")
    }

    // Define the boolean case - Purpose: Keep true and false as they are
    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        // Return the boolean value - Purpose: Hand the item back unchanged
        Ok(Value::Bool(value))
    }

    // Define the signed integer case - Purpose: Keep whole numbers as they are
    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        // Return the number value - Purpose: Hand the item back unchanged
        Ok(Value::Number(value.into()))
    }

    // Define the unsigned integer case - Purpose: Keep large whole numbers as they are
    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        // Return the number value - Purpose: Hand the item back unchanged
        Ok(Value::Number(value.into()))
    }

    // Define the decimal case - Purpose: Keep decimal numbers, and read a non-finite one as null as the plain reader does
    fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
        // Return the number or null - Purpose: Match the plain reader for infinity and not-a-number
        Ok(Number::from_f64(value).map(Value::Number).unwrap_or(Value::Null))
    }

    // Define the text case - Purpose: Keep text as it is
    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        // Return the text value - Purpose: Hand the item back unchanged
        Ok(Value::String(value.to_string()))
    }

    // Define the owned text case - Purpose: Keep text as it is without a second copy
    fn visit_string<E>(self, value: String) -> Result<Value, E> {
        // Return the text value - Purpose: Hand the item back unchanged
        Ok(Value::String(value))
    }

    // Define the null case - Purpose: Keep null as it is
    fn visit_unit<E>(self) -> Result<Value, E> {
        // Return the null value - Purpose: Hand the item back unchanged
        Ok(Value::Null)
    }

    // Define the absent case - Purpose: Read an absent value as null
    fn visit_none<E>(self) -> Result<Value, E> {
        // Return the null value - Purpose: Hand the item back unchanged
        Ok(Value::Null)
    }

    // Define the present case - Purpose: Read the inner value
    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        // Read the inner value and return it - Purpose: Hand back what was wrapped
        StrictValue::deserialize(deserializer).map(|strict| strict.0)
    }

    // Define the list case - Purpose: Read every item with the same strict rule so mappings inside lists are checked
    fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        // Create the item list and store in items - Purpose: Collect the list
        let mut items: Vec<Value> = Vec::new();
        // Loop block: While another item exists, read it - Purpose: Visit every item
        while let Some(item) = access.next_element::<StrictValue>()? {
            // Add the item - Purpose: Keep the order of the list
            items.push(item.0);
        }
        // Return the list - Purpose: Hand the list back
        Ok(Value::Array(items))
    }

    // Define the mapping case - Purpose: Read every pair and refuse a key that already appeared in this mapping
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        // Create the empty mapping and store in map - Purpose: Collect the pairs
        let mut map: Map<String, Value> = Map::new();
        // Loop block: While another key exists, read it - Purpose: Visit every pair
        while let Some(key) = access.next_key::<String>()? {
            // Conditional block: If the key is already present, then refuse - Purpose: A repeated key is nearly always a mistake and silently taking the last one can hide it
            if map.contains_key(&key) {
                // Return the refusal naming the key exactly as parsed - Purpose: Help the author find the repeat, printing nothing else of the file
                return Err(serde::de::Error::custom(format!("repeated key \"{}\"", key)));
            }
            // Read the value with the strict rule and store in value - Purpose: Check nested mappings too
            let value: StrictValue = access.next_value()?;
            // Add the pair - Purpose: Build the mapping
            map.insert(key, value.0);
        }
        // Return the mapping - Purpose: Hand the mapping back
        Ok(Value::Object(map))
    }
}

// Implement reading for the strict value - Purpose: Let serde read any item through the strict visitor
impl<'de> Deserialize<'de> for StrictValue {
    // Define the reading function - Purpose: Ask the deserializer to describe whatever item comes next
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Read any item with the strict visitor and return it wrapped - Purpose: Share one rule for every nesting level
        deserializer.deserialize_any(StrictVisitor).map(StrictValue)
    }
}

// Define a function called strict_yaml_parse_value with the text - Purpose: Read YAML text (JSON is also YAML) into a generic value, refusing any repeated key in any mapping
pub fn strict_yaml_parse_value(text: &str) -> Result<Value, String> {
    // Read the text with the strict value and map the error to text - Purpose: Report the library message, which carries the line and column
    serde_yaml_ng::from_str::<StrictValue>(text).map(|strict| strict.0).map_err(|problem| problem.to_string())
}

// Define a function called strict_yaml_parse with the text - Purpose: Read YAML text with the repeated key rule into any type that serde can build from a generic value
pub fn strict_yaml_parse<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    // Read the strict value and store in value - Purpose: Refuse repeats before anything else happens
    let value: Value = strict_yaml_parse_value(text)?;
    // Convert the value into the requested type and return it - Purpose: Share the typed result with the callers
    serde_json::from_value(value).map_err(|problem| problem.to_string())
}

// Define a function called strict_yaml_parse_bytes_value with the bytes - Purpose: Read YAML bytes with the repeated key rule, refusing bytes that are not valid text
pub fn strict_yaml_parse_bytes_value(bytes: &[u8]) -> Result<Value, String> {
    // Convert the bytes to text and store in text - Purpose: The strict reader works on text
    let text: &str = std::str::from_utf8(bytes).map_err(|problem| problem.to_string())?;
    // Read the text and return the value - Purpose: Apply the one rule
    strict_yaml_parse_value(text)
}
