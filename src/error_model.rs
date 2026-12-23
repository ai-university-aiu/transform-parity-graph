// Derive debug, clone, copy, and comparison for the error kinds - Purpose: Let tests and callers print and compare kinds cheaply
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Define the kinds of error the tool can report - Purpose: Give every failure one named class so exit codes and messages stay consistent
pub enum ErrorKind {
    // Declare the manifest error kind - Purpose: Report a manifest that is invalid or breaks a graph rule
    ManifestError,
    // Declare the schema error kind - Purpose: Report a file that does not match its published schema
    SchemaError,
    // Declare the importer error kind - Purpose: Report an importer that is missing or cannot read its input
    ImporterError,
    // Declare the storage error kind - Purpose: Report a location that cannot be read or written
    StorageError,
    // Declare the evaluation error kind - Purpose: Report a numeric evaluation that could not run
    EvaluationError,
    // Declare the internal error kind - Purpose: Report a fault inside the tool itself
    InternalError,
}

// Derive debug, clone, and comparison for the error record - Purpose: Let tests print and compare failures
#[derive(Debug, Clone, PartialEq)]
// Define a record called ToolError with a kind and a message - Purpose: Carry one failure from the place it happened to the program edge
pub struct ToolError {
    // Declare the kind field - Purpose: Let the caller choose the exit code from the class of failure
    pub kind: ErrorKind,
    // Declare the message field - Purpose: Hold the short human sentence that names the field path or location
    pub message: String,
}

// Define a result type called ToolResult - Purpose: Let every library function return either a value or a ToolError without a panic
pub type ToolResult<T> = Result<T, ToolError>;

// Define a function called error_model_new with parameters kind and message - Purpose: Build a ToolError in one short call
pub fn error_model_new(kind: ErrorKind, message: &str) -> ToolError {
    // Return a ToolError holding kind and message to the calling function - Purpose: Hand the failure record back to the caller
    ToolError { kind, message: message.to_string() }
}

// Define a function called error_model_exit_code with parameter kind - Purpose: Map a failure class to the process exit code the Specification names
pub fn error_model_exit_code(kind: ErrorKind) -> i32 {
    // Conditional block: Match the kind to its exit code - Purpose: Keep the mapping in exactly one place
    match kind {
        // Map manifest, schema, and importer errors to two - Purpose: Report configuration problems with the configuration exit code
        ErrorKind::ManifestError | ErrorKind::SchemaError | ErrorKind::ImporterError => 2,
        // Map storage errors to three - Purpose: Report unreadable input or location with its own exit code
        ErrorKind::StorageError => 3,
        // Map evaluation and internal errors to four - Purpose: Report faults inside the tool with the internal exit code
        ErrorKind::EvaluationError | ErrorKind::InternalError => 4,
    }
}

// Define a function called error_model_rest_status with parameter kind - Purpose: Record the web status that the future REST interface will use for each class
pub fn error_model_rest_status(kind: ErrorKind) -> u16 {
    // Conditional block: Match the kind to its status - Purpose: Keep the mapping next to the exit code mapping
    match kind {
        // Map configuration problems to four hundred - Purpose: Tell a web caller the request was wrong
        ErrorKind::ManifestError | ErrorKind::SchemaError | ErrorKind::ImporterError => 400,
        // Map storage errors to five hundred and two - Purpose: Tell a web caller that storage behind the tool failed
        ErrorKind::StorageError => 502,
        // Map the remaining kinds to five hundred - Purpose: Tell a web caller the tool itself failed
        ErrorKind::EvaluationError | ErrorKind::InternalError => 500,
    }
}
