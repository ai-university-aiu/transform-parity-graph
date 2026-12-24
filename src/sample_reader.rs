// Import the ordered map type - Purpose: Keep columns sorted so evaluation order never varies
use std::collections::BTreeMap;
// Import the error types - Purpose: Report malformed sample files with their line number
use crate::error_model::{error_model_new, ErrorKind, ToolResult};

// Derive traits for sample values - Purpose: Allow cloning, comparing, and printing in tests
#[derive(Debug, Clone, PartialEq)]
// Define one cell of sample data - Purpose: Hold the few kinds of value the operation catalog understands
pub enum SampleValue {
    // Declare a missing cell - Purpose: Represent an empty or null value
    Missing,
    // Declare a number - Purpose: Represent numeric data including not-a-number and infinities
    Number(f64),
    // Declare text - Purpose: Represent strings for vocabularies and hashing
    Text(String),
    // Declare a vector of numbers - Purpose: Represent one-hot outputs
    Vector(Vec<f64>),
}

// Derive traits for the sample table - Purpose: Allow cloning and printing in tests
#[derive(Debug, Clone)]
// Define a table of sample rows stored by column - Purpose: Give the shadow evaluation whole columns to work on
pub struct SampleTable {
    // Declare the row count - Purpose: Report how many rows were kept
    pub row_count: usize,
    // Declare the columns - Purpose: Hold every column by name
    pub columns: BTreeMap<String, Vec<SampleValue>>,
}

// Define a function called sample_reader_cell with the text and a quoted flag - Purpose: Turn one raw cell into a sample value
fn sample_reader_cell(text: &str, quoted: bool) -> SampleValue {
    // Trim the text and store in trimmed - Purpose: Ignore stray spaces around numbers
    let trimmed: &str = text.trim();
    // Conditional block: If the cell is empty and unquoted, then it is missing - Purpose: Treat blank cells as absent data
    if trimmed.is_empty() && !quoted {
        // Return the missing value - Purpose: Mark the gap
        return SampleValue::Missing;
    }
    // Conditional block: If the cell is unquoted and parses as a number, then it is a number - Purpose: Read numeric columns as numbers
    if let (false, Ok(number)) = (quoted, trimmed.parse::<f64>()) {
        // Return the number - Purpose: Pass the parsed value on
        return SampleValue::Number(number);
    }
    // Return the original text as a text value - Purpose: Keep strings exactly as written
    SampleValue::Text(text.to_string())
}

// Define a function called sample_reader_split_line with parameter line - Purpose: Split one comma separated line honoring double quotes
fn sample_reader_split_line(line: &str) -> Vec<(String, bool)> {
    // Create an empty list called cells - Purpose: Collect the cells
    let mut cells: Vec<(String, bool)> = Vec::new();
    // Create a text variable called current - Purpose: Build the cell being read
    let mut current: String = String::new();
    // Create a flag called inside_quotes - Purpose: Remember whether commas are literal
    let mut inside_quotes: bool = false;
    // Create a flag called was_quoted - Purpose: Remember whether the cell used quotes
    let mut was_quoted: bool = false;
    // Create a character iterator called characters - Purpose: Allow looking ahead for doubled quotes
    let mut characters = line.chars().peekable();
    // Loop block: While characters remain, perform the following operations - Purpose: Visit every character once
    while let Some(character) = characters.next() {
        // Conditional block: Match the character and quote state - Purpose: Apply the comma separated value rules
        match (character, inside_quotes) {
            // Handle a doubled quote inside quotes - Purpose: Read it as one literal quote
            ('"', true) if characters.peek() == Some(&'"') => { characters.next(); current.push('"'); }
            // Handle a closing quote - Purpose: Leave quoted mode
            ('"', true) => inside_quotes = false,
            // Handle an opening quote - Purpose: Enter quoted mode and remember it
            ('"', false) => { inside_quotes = true; was_quoted = true; }
            // Handle a separator outside quotes - Purpose: Finish the current cell
            (',', false) => { cells.push((std::mem::take(&mut current), was_quoted)); was_quoted = false; }
            // Handle any other character - Purpose: Add it to the current cell
            (other, _) => current.push(other),
        }
    }
    // Add the last cell - Purpose: The line ends without a separator
    cells.push((current, was_quoted));
    // Return the cells - Purpose: Hand back the split line
    cells
}

// Define a function called sample_reader_parse_csv with parameter text - Purpose: Read comma separated text with a header row into row records
fn sample_reader_parse_csv(text: &str) -> ToolResult<Vec<BTreeMap<String, SampleValue>>> {
    // Create an iterator over non-empty lines and store in lines - Purpose: Skip blank lines
    let mut lines = text.trim_start_matches('\u{feff}').lines().filter(|line| !line.trim().is_empty());
    // Read the header line and store in header - Purpose: Learn the column names
    let header: Vec<String> = match lines.next() {
        // Split the header into names - Purpose: Use the first line as names
        Some(line) => sample_reader_split_line(line).into_iter().map(|(name, _)| name.trim().to_string()).collect(),
        // Return no rows for an empty file - Purpose: An empty sample file is allowed and reported later as too small
        None => return Ok(Vec::new()),
    };
    // Create an empty list called rows - Purpose: Collect the row records
    let mut rows: Vec<BTreeMap<String, SampleValue>> = Vec::new();
    // Loop block: For each data line with its position, perform the following operations - Purpose: Convert every row
    for (position, line) in lines.enumerate() {
        // Split the line and store in cells - Purpose: Read the row cells
        let cells: Vec<(String, bool)> = sample_reader_split_line(line);
        // Conditional block: If the row has more cells than the header, then fail - Purpose: Reject malformed rows with a line number
        if cells.len() > header.len() {
            // Return a schema error naming the row - Purpose: Tell the user which row is broken
            return Err(error_model_new(ErrorKind::SchemaError, &format!("sample data row {} has more cells than the header", position + 1)));
        }
        // Build the row record and add it to rows - Purpose: Pair each name with its cell and leave short rows missing
        rows.push(header.iter().enumerate().map(|(column, name)| (name.clone(), cells.get(column).map(|(text, quoted)| sample_reader_cell(text, *quoted)).unwrap_or(SampleValue::Missing))).collect());
    }
    // Return the rows - Purpose: Hand back the parsed table
    Ok(rows)
}

// Define a function called sample_reader_json_value with parameter value - Purpose: Convert one JSON value into a sample value
fn sample_reader_json_value(value: &serde_json::Value) -> SampleValue {
    // Conditional block: Match the JSON kind - Purpose: Map each kind to a sample value
    match value {
        // Map numbers to numbers - Purpose: Keep numeric data numeric
        serde_json::Value::Number(number) => SampleValue::Number(number.as_f64().unwrap_or(f64::NAN)),
        // Map strings to text - Purpose: Keep strings as text
        serde_json::Value::String(text) => SampleValue::Text(text.clone()),
        // Map booleans to one or zero - Purpose: Let boolean columns feed numeric operations
        serde_json::Value::Bool(flag) => SampleValue::Number(if *flag { 1.0 } else { 0.0 }),
        // Map everything else to missing - Purpose: Treat null and structures as absent
        _ => SampleValue::Missing,
    }
}

// Define a function called sample_reader_parse_json_lines with parameter text - Purpose: Read one JSON object per line into row records
fn sample_reader_parse_json_lines(text: &str) -> ToolResult<Vec<BTreeMap<String, SampleValue>>> {
    // Create an empty list called rows - Purpose: Collect the row records
    let mut rows: Vec<BTreeMap<String, SampleValue>> = Vec::new();
    // Loop block: For each non-empty line with its position, perform the following operations - Purpose: Convert every row
    for (position, line) in text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()) {
        // Refuse a repeated key on this line before parsing - Purpose: Check each line separately and name the line
        crate::repeated_json_key_checker::repeated_json_key_checker_check_text(line).map_err(|problem| error_model_new(ErrorKind::SchemaError, &format!("sample data line {} is not valid JSON: {}", position + 1, problem)))?;
        // Parse the line and store in parsed - Purpose: Read the JSON object
        let parsed: serde_json::Value = serde_json::from_str(line).map_err(|problem| error_model_new(ErrorKind::SchemaError, &format!("sample data line {} is not valid JSON: {}", position + 1, problem)))?;
        // Conditional block: Match the parsed value to an object - Purpose: Require an object per line
        match parsed.as_object() {
            // Convert the object fields and add the row - Purpose: Keep every field as a column
            Some(map) => rows.push(map.iter().map(|(name, value)| (name.clone(), sample_reader_json_value(value))).collect()),
            // Return a schema error for a non-object line - Purpose: Tell the user which line is wrong
            None => return Err(error_model_new(ErrorKind::SchemaError, &format!("sample data line {} is not a JSON object", position + 1))),
        }
    }
    // Return the rows - Purpose: Hand back the parsed table
    Ok(rows)
}

// Define a function called sample_reader_next_random with the state - Purpose: Produce the next number of a small seeded generator written inside the tool so every platform picks the same rows
fn sample_reader_next_random(state: &mut u64) -> u64 {
    // Advance the state by the golden ratio constant - Purpose: Step the splitmix64 sequence
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    // Create the mixed value and store in mixed - Purpose: Scramble the state into a random looking number
    let mut mixed: u64 = *state;
    // Mix the high bits down once - Purpose: Spread bits for quality
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    // Mix the high bits down again - Purpose: Spread bits for quality
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    // Return the final mix - Purpose: Hand back the random number
    mixed ^ (mixed >> 31)
}

// Define a function called sample_reader_choose_rows with the row count, limit, and seed - Purpose: Pick which rows to keep, the same rows for the same seed
pub fn sample_reader_choose_rows(count: usize, limit: usize, seed: u64) -> Vec<usize> {
    // Create the list of all positions and store in positions - Purpose: Start from every row
    let mut positions: Vec<usize> = (0..count).collect();
    // Conditional block: If no limit applies or the file is small, then keep everything - Purpose: Skip sampling when it is not needed
    if limit == 0 || count <= limit {
        // Return every position - Purpose: Keep all rows in file order
        return positions;
    }
    // Create the generator state and store in state - Purpose: Seed the generator
    let mut state: u64 = seed;
    // Loop block: For each of the first limit positions, perform the following operations - Purpose: Run a partial shuffle
    for index in 0..limit {
        // Pick a partner position and store in partner - Purpose: Choose a random item from the rest
        let partner: usize = index + (sample_reader_next_random(&mut state) % (count - index) as u64) as usize;
        // Swap the two positions - Purpose: Move the chosen row into the kept prefix
        positions.swap(index, partner);
    }
    // Keep only the prefix - Purpose: Drop the unchosen rows
    positions.truncate(limit);
    // Sort the kept positions - Purpose: Preserve file order so results do not depend on shuffle order
    positions.sort();
    // Return the kept positions - Purpose: Hand back the chosen rows
    positions
}

// Define a function called sample_reader_parse with bytes, format, row limit, and seed - Purpose: Read sample bytes into a table of at most row_limit seeded rows
pub fn sample_reader_parse(bytes: &[u8], format: &str, row_limit: u64, seed: u64) -> ToolResult<SampleTable> {
    // Convert the bytes to text and store in text - Purpose: Sample files must be valid text
    let text: &str = std::str::from_utf8(bytes).map_err(|_| error_model_new(ErrorKind::SchemaError, "sample data is not valid UTF-8 text"))?;
    // Parse the rows by format and store in rows - Purpose: Pick the reader that matches the format field
    let rows: Vec<BTreeMap<String, SampleValue>> = if format == "csv" { sample_reader_parse_csv(text)? } else { sample_reader_parse_json_lines(text)? };
    // Choose the rows to keep and store in chosen - Purpose: Apply the seeded row limit
    let chosen: Vec<usize> = sample_reader_choose_rows(rows.len(), row_limit as usize, seed);
    // Collect every column name and store in names - Purpose: Know which columns exist
    let names: std::collections::BTreeSet<String> = rows.iter().flat_map(|row| row.keys().cloned()).collect();
    // Create the column map and store in columns - Purpose: Pivot rows into columns
    let columns: BTreeMap<String, Vec<SampleValue>> = names.into_iter().map(|name| { let cells: Vec<SampleValue> = chosen.iter().map(|position| rows[*position].get(&name).cloned().unwrap_or(SampleValue::Missing)).collect(); (name, cells) }).collect();
    // Return the table - Purpose: Hand back the sample
    Ok(SampleTable { row_count: chosen.len(), columns })
}
