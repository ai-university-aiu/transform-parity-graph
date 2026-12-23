// Import the JSON macro - Purpose: Write log lines as JSON
use serde_json::json;

// Define a trait called OutputSink - Purpose: Hide where text goes so tests can capture it
pub trait OutputSink {
    // Declare a method that writes one line of results - Purpose: Keep standard output clean for results
    fn write_standard(&mut self, text: &str);
    // Declare a method that writes one line of messages - Purpose: Send logs and errors to standard error
    fn write_error(&mut self, text: &str);
}

// Define a record called ConsoleSink - Purpose: Write to the real standard output and standard error streams
pub struct ConsoleSink;

// Implement OutputSink for ConsoleSink - Purpose: Make the console usable wherever a sink is expected
impl OutputSink for ConsoleSink {
    // Define the results method - Purpose: Print results
    fn write_standard(&mut self, text: &str) {
        // Write the text exactly and ignore a closed pipe - Purpose: Keep output byte-identical and never panic when a reader stops early
        let _ = std::io::Write::write_all(&mut std::io::stdout(), text.as_bytes());
    }
    // Define the message method - Purpose: Print messages
    fn write_error(&mut self, text: &str) {
        // Write the text and a newline to standard error and ignore a closed pipe - Purpose: Keep results separate from messages and never panic
        let _ = std::io::Write::write_all(&mut std::io::stderr(), format!("{}\n", text).as_bytes());
    }
}

// Define a function called observability_log_event with the format, quiet flag, time, command, level, message, and sink - Purpose: Write one structured JSON log line to standard error when asked
pub fn observability_log_event(log_format: &str, quiet: bool, now_seconds: i64, command: &str, level: &str, message: &str, sink: &mut dyn OutputSink) {
    // Conditional block: If logging is off or quiet, then write nothing - Purpose: Respect the --quiet and --log_format flags
    if quiet || log_format != "json" {
        // Stop here - Purpose: Write nothing
        return;
    }
    // Write the JSON line - Purpose: Give one event per line with a level, a time, a command, and a message
    sink.write_error(&json!({"command": command, "level": level, "message": message, "time_seconds": now_seconds}).to_string());
}
