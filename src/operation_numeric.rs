// Import the ordered map type - Purpose: Read parameters by name
use std::collections::BTreeMap;
// Import the JSON value type - Purpose: Read constants of varying type
use serde_json::Value;
// Import the sample value type - Purpose: Work on columns of sample data
use crate::sample_reader::SampleValue;

// Define a type called Column - Purpose: Shorten the type of one column of sample values
pub type Column = Vec<SampleValue>;

// Define a function called operation_numeric_as_number with parameter value - Purpose: Read a sample value as a number, using not-a-number for anything else
pub fn operation_numeric_as_number(value: &SampleValue) -> f64 {
    // Conditional block: Match the value kind - Purpose: Convert only numbers and numeric text
    match value {
        // Return the number itself - Purpose: Numbers pass through
        SampleValue::Number(number) => *number,
        // Parse numeric text - Purpose: Let cast read text columns
        SampleValue::Text(text) => text.trim().parse::<f64>().unwrap_or(f64::NAN),
        // Return not-a-number for missing and vector values - Purpose: They have no single number
        _ => f64::NAN,
    }
}

// Define a function called operation_numeric_text_of with parameter value - Purpose: Write a sample value as text for hashing and vocabulary lookups
fn operation_numeric_text_of(value: &SampleValue) -> String {
    // Conditional block: Match the value kind - Purpose: Give each kind one stable text form
    match value {
        // Return the text itself - Purpose: Strings are already text
        SampleValue::Text(text) => text.clone(),
        // Write the number in its shortest form - Purpose: Make three and three point zero the same word
        SampleValue::Number(number) => if number.fract() == 0.0 && number.abs() < 1e15 { format!("{}", *number as i64) } else { format!("{}", number) },
        // Return empty text for the rest - Purpose: Missing values have no word
        _ => String::new(),
    }
}

// Define a function called operation_numeric_parameter with the parameters and a name - Purpose: Read an optional number parameter
fn operation_numeric_parameter(parameters: &BTreeMap<String, Value>, name: &str) -> Option<f64> {
    // Return the parameter as a number when present - Purpose: Hide the JSON detail
    parameters.get(name).and_then(Value::as_f64)
}

// Define a function called operation_numeric_required with the parameters and a name - Purpose: Read a mandatory number parameter or explain what is missing
fn operation_numeric_required(parameters: &BTreeMap<String, Value>, name: &str) -> Result<f64, String> {
    // Return the number or an error naming the parameter - Purpose: Tell the user which constant is missing
    operation_numeric_parameter(parameters, name).ok_or_else(|| format!("required parameter {} is missing or not a number", name))
}

// Define a function called operation_numeric_map with a column and a function - Purpose: Apply a number to number function to every value, keeping gaps as not-a-number
fn operation_numeric_map(input: &Column, function: impl Fn(f64) -> f64) -> Column {
    // Return the mapped column - Purpose: Apply the function row by row
    input.iter().map(|value| SampleValue::Number(function(operation_numeric_as_number(value)))).collect()
}

// Define a function called operation_numeric_statistics with the numbers and divisor name - Purpose: Compute the mean and standard deviation with a fixed summing order
fn operation_numeric_statistics(numbers: &[f64], divisor: &str) -> (f64, f64) {
    // Keep only the usable numbers and store in usable - Purpose: Ignore gaps and not-a-number values
    let usable: Vec<f64> = numbers.iter().copied().filter(|number| number.is_finite()).collect();
    // Conditional block: If nothing is usable, then return zero statistics - Purpose: Avoid dividing by zero
    if usable.is_empty() {
        // Return zero mean and zero deviation - Purpose: Make an empty column harmless
        return (0.0, 0.0);
    }
    // Create the count and store in count - Purpose: Know how many values there are
    let count: f64 = usable.len() as f64;
    // Sum the values in file order and divide to get the mean - Purpose: Fix the summing order so results are repeatable
    let mean: f64 = usable.iter().sum::<f64>() / count;
    // Sum the squared distances from the mean and store in squares - Purpose: Prepare the variance
    let squares: f64 = usable.iter().map(|number| (number - mean) * (number - mean)).sum();
    // Choose the divisor and store in divide_by - Purpose: Sample statistics divide by one less than the count
    let divide_by: f64 = if divisor == "sample" { (count - 1.0).max(1.0) } else { count };
    // Return the mean and the square root of the variance - Purpose: Hand back both statistics
    (mean, (squares / divide_by).sqrt())
}

// Define a function called operation_numeric_z_score with the input and parameters - Purpose: Scale a column to zero mean and unit spread using pinned or computed statistics
fn operation_numeric_z_score(input: &Column, parameters: &BTreeMap<String, Value>) -> Column {
    // Read every value as a number and store in numbers - Purpose: Work on plain numbers
    let numbers: Vec<f64> = input.iter().map(operation_numeric_as_number).collect();
    // Read the divisor name and store in divisor - Purpose: Choose population or sample statistics
    let divisor: &str = parameters.get("divisor").and_then(Value::as_str).unwrap_or("population");
    // Compute the data statistics and store in computed - Purpose: Use them when none are pinned
    let computed: (f64, f64) = operation_numeric_statistics(&numbers, divisor);
    // Choose the mean and store in mean - Purpose: Prefer a pinned constant over the data
    let mean: f64 = operation_numeric_parameter(parameters, "mean").unwrap_or(computed.0);
    // Choose the deviation and store in deviation - Purpose: Prefer a pinned constant over the data
    let deviation: f64 = operation_numeric_parameter(parameters, "standard_deviation").unwrap_or(computed.1);
    // Return each value minus the mean divided by the deviation, or zero when the deviation is zero - Purpose: Avoid dividing by zero
    operation_numeric_map(input, |number| if deviation == 0.0 { 0.0 } else { (number - mean) / deviation })
}

// Define a function called operation_numeric_range with the input and parameters - Purpose: Rescale a column linearly into an output range
fn operation_numeric_range(input: &Column, parameters: &BTreeMap<String, Value>) -> Column {
    // Collect the finite numbers and store in finite - Purpose: Find the observed range
    let finite: Vec<f64> = input.iter().map(operation_numeric_as_number).filter(|number| number.is_finite()).collect();
    // Choose the input minimum and store in input_minimum - Purpose: Prefer a pinned constant over the data
    let input_minimum: f64 = operation_numeric_parameter(parameters, "input_minimum").unwrap_or_else(|| finite.iter().copied().fold(f64::INFINITY, f64::min));
    // Choose the input maximum and store in input_maximum - Purpose: Prefer a pinned constant over the data
    let input_maximum: f64 = operation_numeric_parameter(parameters, "input_maximum").unwrap_or_else(|| finite.iter().copied().fold(f64::NEG_INFINITY, f64::max));
    // Read the output minimum and store in output_minimum - Purpose: Know where the range starts
    let output_minimum: f64 = operation_numeric_parameter(parameters, "minimum").unwrap_or(0.0);
    // Read the output maximum and store in output_maximum - Purpose: Know where the range ends
    let output_maximum: f64 = operation_numeric_parameter(parameters, "maximum").unwrap_or(1.0);
    // Return the rescaled values, or the output minimum when the input range is empty - Purpose: Avoid dividing by zero
    operation_numeric_map(input, |number| if input_maximum > input_minimum { output_minimum + (number - input_minimum) / (input_maximum - input_minimum) * (output_maximum - output_minimum) } else { output_minimum })
}

// Define a function called operation_numeric_hash_text with parameter text - Purpose: Compute a 64-bit FNV-1a hash that is identical on every platform
fn operation_numeric_hash_text(text: &str) -> u64 {
    // Create the hash state and store in state - Purpose: Start from the standard FNV offset
    let mut state: u64 = 0xcbf2_9ce4_8422_2325;
    // Loop block: For each byte of the text, perform the following operations - Purpose: Mix every byte into the state
    for byte in text.bytes() {
        // Exclusive-or the byte into the state and multiply, wrapping on overflow - Purpose: Apply the FNV-1a step without overflow errors
        state = (state ^ byte as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    // Return the state - Purpose: Hand back the hash
    state
}

// Define a function called operation_numeric_lookup with the input and parameters - Purpose: Replace each word with its position in a vocabulary
fn operation_numeric_lookup(input: &Column, parameters: &BTreeMap<String, Value>) -> Result<Column, String> {
    // Read the vocabulary list and store in vocabulary - Purpose: Know the known words
    let vocabulary: &Vec<Value> = parameters.get("vocabulary").and_then(Value::as_array).ok_or("required parameter vocabulary is missing or not a list")?;
    // Read the default and store in default_value - Purpose: Know what unknown words become
    let default_value: f64 = operation_numeric_parameter(parameters, "default_value").unwrap_or(-1.0);
    // Return the position of each word, using the first position for duplicates - Purpose: Make a duplicated vocabulary entry harmless and repeatable
    Ok(input.iter().map(|value| SampleValue::Number(vocabulary.iter().position(|word| word.as_str() == Some(operation_numeric_text_of(value).as_str())).map(|position| position as f64).unwrap_or(default_value))).collect())
}

// Define a function called operation_numeric_cast with the input and parameters - Purpose: Convert values to another data type with the rounding that type implies
fn operation_numeric_cast(input: &Column, parameters: &BTreeMap<String, Value>) -> Result<Column, String> {
    // Read the target type and store in target - Purpose: Know which conversion to apply
    let target: &str = parameters.get("target_type").and_then(Value::as_str).ok_or("required parameter target_type is missing or not text")?;
    // Conditional block: Match the target type - Purpose: Apply the matching conversion
    match target {
        // Round to single precision - Purpose: Mimic a float32 column
        "float32" => Ok(operation_numeric_map(input, |number| number as f32 as f64)),
        // Keep double precision - Purpose: A float64 cast changes nothing
        "float64" => Ok(operation_numeric_map(input, |number| number)),
        // Truncate toward zero within 32 bits - Purpose: Mimic an int32 column
        "int32" => Ok(operation_numeric_map(input, |number| number as i32 as f64)),
        // Truncate toward zero within 64 bits - Purpose: Mimic an int64 column
        "int64" => Ok(operation_numeric_map(input, |number| number as i64 as f64)),
        // Map nonzero to one and zero to zero - Purpose: Mimic a boolean column
        "boolean" => Ok(operation_numeric_map(input, |number| if number != 0.0 && !number.is_nan() { 1.0 } else { 0.0 })),
        // Write values as text - Purpose: Mimic a string column
        "string" => Ok(input.iter().map(|value| SampleValue::Text(operation_numeric_text_of(value))).collect()),
        // Reject any other target - Purpose: Never guess at an unknown type
        other => Err(format!("cast target_type {} is not supported", other)),
    }
}

// Define a function called operation_numeric_clip with the input and parameters - Purpose: Clamp every value between the optional bounds
fn operation_numeric_clip(input: &Column, parameters: &BTreeMap<String, Value>) -> Column {
    // Read the lower bound and store in lower - Purpose: Use negative infinity when no bound is given
    let lower: f64 = operation_numeric_parameter(parameters, "minimum").unwrap_or(f64::NEG_INFINITY);
    // Read the upper bound and store in upper - Purpose: Use positive infinity when no bound is given
    let upper: f64 = operation_numeric_parameter(parameters, "maximum").unwrap_or(f64::INFINITY);
    // Return each value held between the bounds - Purpose: Apply the clamp
    operation_numeric_map(input, |number| number.max(lower).min(upper))
}

// Define a function called operation_numeric_logarithm with the input and parameters - Purpose: Take the logarithm of value plus offset, giving not-a-number for non-positive results
fn operation_numeric_logarithm(input: &Column, parameters: &BTreeMap<String, Value>) -> Column {
    // Read the offset and store in offset - Purpose: Shift values so zeros can be handled
    let offset: f64 = operation_numeric_parameter(parameters, "offset").unwrap_or(0.0);
    // Read the base and store in base - Purpose: Choose the logarithm base
    let base: f64 = operation_numeric_parameter(parameters, "base").unwrap_or(std::f64::consts::E);
    // Return the logarithm of each shifted value - Purpose: Apply the formula ln(value) divided by ln(base)
    operation_numeric_map(input, |number| if number + offset > 0.0 { (number + offset).ln() / base.ln() } else { f64::NAN })
}

// Define a function called operation_numeric_bucketize with the input and parameters - Purpose: Replace each value with the count of boundaries at or below it
fn operation_numeric_bucketize(input: &Column, parameters: &BTreeMap<String, Value>) -> Result<Column, String> {
    // Read the boundary list and store in list - Purpose: Fail clearly when it is missing
    let list: &Vec<Value> = parameters.get("boundaries").and_then(Value::as_array).ok_or("required parameter boundaries is missing or not a list")?;
    // Convert the boundaries to numbers and store in boundaries - Purpose: Compare numerically
    let boundaries: Vec<f64> = list.iter().filter_map(Value::as_f64).collect();
    // Return the bucket of each value, keeping gaps as not-a-number - Purpose: Apply the rule
    Ok(operation_numeric_map(input, |number| if number.is_nan() { f64::NAN } else { boundaries.iter().filter(|boundary| number >= **boundary).count() as f64 }))
}

// Define a function called operation_numeric_hash_bucket with the input and parameters - Purpose: Hash each value into one of a fixed number of buckets
fn operation_numeric_hash_bucket(input: &Column, parameters: &BTreeMap<String, Value>) -> Result<Column, String> {
    // Read the bucket count and store in buckets - Purpose: Know the modulus
    let buckets: f64 = operation_numeric_required(parameters, "bucket_count")?;
    // Conditional block: If the count is below one, then fail - Purpose: Avoid dividing by zero
    if buckets < 1.0 {
        // Return an error - Purpose: Tell the user the constant is wrong
        return Err("bucket_count must be at least one".to_string());
    }
    // Return the bucket of each value using wrapping arithmetic - Purpose: Make large inputs repeatable on every platform
    Ok(input.iter().map(|value| SampleValue::Number((operation_numeric_hash_text(&operation_numeric_text_of(value)) % buckets as u64) as f64)).collect())
}

// Define a function called operation_numeric_one_hot with the input and parameters - Purpose: Turn each index into a vector with a single one
fn operation_numeric_one_hot(input: &Column, parameters: &BTreeMap<String, Value>) -> Result<Column, String> {
    // Read the depth and store in depth - Purpose: Know the vector length
    let depth: usize = operation_numeric_required(parameters, "depth")? as usize;
    // Return a vector per value, all zeros when the index is out of range - Purpose: Apply the rule
    Ok(input.iter().map(|value| SampleValue::Vector((0..depth).map(|slot| if operation_numeric_as_number(value) == slot as f64 { 1.0 } else { 0.0 }).collect())).collect())
}

// Define a function called operation_numeric_evaluate_step with the operation type, parameters, and inputs - Purpose: Compute one catalog operation on whole columns of sample values
pub fn operation_numeric_evaluate_step(operation_type: &str, parameters: &BTreeMap<String, Value>, inputs: &[Column]) -> Result<Column, String> {
    // Take the first input column and store in input - Purpose: Every catalog operation reads one column
    let input: &Column = inputs.first().ok_or("the step has no input column")?;
    // Conditional block: Match the operation type - Purpose: Run the matching computation
    match operation_type {
        // Run the z-score - Purpose: Evaluate scale_to_z_score
        "scale_to_z_score" => Ok(operation_numeric_z_score(input, parameters)),
        // Run the range scaling - Purpose: Evaluate scale_to_range
        "scale_to_range" => Ok(operation_numeric_range(input, parameters)),
        // Clamp values between the optional bounds - Purpose: Evaluate clip
        "clip" => Ok(operation_numeric_clip(input, parameters)),
        // Take the logarithm - Purpose: Evaluate logarithm
        "logarithm" => Ok(operation_numeric_logarithm(input, parameters)),
        // Raise each value to the exponent - Purpose: Evaluate power
        "power" => operation_numeric_required(parameters, "exponent").map(|exponent| operation_numeric_map(input, |number| number.powf(exponent))),
        // Count the boundaries at or below each value - Purpose: Evaluate bucketize
        "bucketize" => operation_numeric_bucketize(input, parameters),
        // Look each word up in the vocabulary - Purpose: Evaluate vocabulary_lookup
        "vocabulary_lookup" => operation_numeric_lookup(input, parameters),
        // Hash each word into a bucket - Purpose: Evaluate hash_bucket
        "hash_bucket" => operation_numeric_hash_bucket(input, parameters),
        // Convert to another data type - Purpose: Evaluate cast
        "cast" => operation_numeric_cast(input, parameters),
        // Replace gaps with a constant - Purpose: Evaluate fill_missing
        "fill_missing" => Ok(operation_numeric_fill(input, parameters)),
        // Turn each index into a vector - Purpose: Evaluate one_hot
        "one_hot" => operation_numeric_one_hot(input, parameters),
        // Explain that the operation cannot be computed - Purpose: Keep resize_image static-only and say so
        other => Err(format!("operation {} has no numeric evaluation", other)),
    }
}

// Define a function called operation_numeric_fill with the input and parameters - Purpose: Replace missing and not-a-number values with the fill constant
fn operation_numeric_fill(input: &Column, parameters: &BTreeMap<String, Value>) -> Column {
    // Read the fill value and store in fill - Purpose: Know what replaces a gap
    let fill: SampleValue = match parameters.get("value") {
        // Use text when the constant is text - Purpose: Support filling string columns
        Some(Value::String(text)) => SampleValue::Text(text.clone()),
        // Use the number otherwise - Purpose: Fill numeric columns
        other => SampleValue::Number(other.and_then(Value::as_f64).unwrap_or(0.0)),
    };
    // Return each value, or the fill value where the value is a gap - Purpose: Apply the replacement
    input.iter().map(|value| match value { SampleValue::Missing => fill.clone(), SampleValue::Number(number) if number.is_nan() => fill.clone(), other => other.clone() }).collect()
}
