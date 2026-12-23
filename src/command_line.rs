// Import clap's parser trait - Purpose: Parse the argument list
use clap::Parser;
// Import the argument records - Purpose: Read the parsed commands
use crate::command_arguments::{Command, CommandLine};
// Import the handlers - Purpose: Run the chosen command
use crate::command_handlers::{command_handlers_build, command_handlers_check, command_handlers_diff, command_handlers_explain, command_handlers_load_configuration, command_handlers_render, command_handlers_schema, command_handlers_serve, command_handlers_waiver_audit, HandlerContext};
// Import the clock trait - Purpose: Pass the time boundary through
use crate::clock::Clock;
// Import the error mapping - Purpose: Turn failures into exit codes
use crate::error_model::{error_model_exit_code, ToolResult};
// Import the observability pieces - Purpose: Log and print through a replaceable sink
use crate::observability::{observability_log_event, OutputSink};
// Import the storage trait - Purpose: Pass the storage boundary through
use crate::storage_adapter::StorageAdapter;

// Define a function called command_line_command_name with parameter command - Purpose: Name the chosen command for log lines
fn command_line_command_name(command: &Command) -> &'static str {
    // Conditional block: Match the command - Purpose: Give each one its Specification name
    match command {
        // Name build - Purpose: Log the command
        Command::Build(_) => "build",
        // Name check - Purpose: Log the command
        Command::Check(_) => "check",
        // Name diff - Purpose: Log the command
        Command::Diff(_) => "diff",
        // Name render - Purpose: Log the command
        Command::Render(_) => "render",
        // Name explain - Purpose: Log the command
        Command::Explain(_) => "explain",
        // Name serve - Purpose: Log the command
        Command::Serve(_) => "serve",
        // Name schema - Purpose: Log the command
        Command::Schema(_) => "schema",
        // Name waiver_audit - Purpose: Log the command
        Command::WaiverAudit(_) => "waiver_audit",
    }
}

// Define a function called command_line_dispatch with the context and command - Purpose: Run the handler that matches the command
fn command_line_dispatch(context: &mut HandlerContext, command: &Command) -> ToolResult<i32> {
    // Conditional block: Match the command - Purpose: Call the right handler
    match command {
        // Run build - Purpose: Serve the build command
        Command::Build(arguments) => command_handlers_build(context, arguments),
        // Run check - Purpose: Serve the check command
        Command::Check(arguments) => command_handlers_check(context, arguments),
        // Run diff - Purpose: Serve the diff command
        Command::Diff(arguments) => command_handlers_diff(context, arguments),
        // Run render - Purpose: Serve the render command
        Command::Render(arguments) => command_handlers_render(context, arguments),
        // Run explain - Purpose: Serve the explain command
        Command::Explain(arguments) => command_handlers_explain(context, arguments),
        // Run serve - Purpose: Serve the serve command, which reports that it is not built
        Command::Serve(_) => command_handlers_serve(),
        // Run schema - Purpose: Serve the schema command
        Command::Schema(arguments) => command_handlers_schema(context, arguments),
        // Run waiver_audit - Purpose: Serve the waiver_audit command
        Command::WaiverAudit(arguments) => command_handlers_waiver_audit(context, arguments),
    }
}

// Define a function called command_line_parse with the arguments and sink - Purpose: Parse the arguments, printing help or a usage error and returning the exit code when parsing does not yield a command
fn command_line_parse(arguments: Vec<String>, sink: &mut dyn OutputSink) -> Result<CommandLine, i32> {
    // Conditional block: Match the parse result - Purpose: Separate a valid command from help and usage errors
    match CommandLine::try_parse_from(arguments) {
        // Return the parsed arguments - Purpose: Continue with a valid command line
        Ok(value) => Ok(value),
        // Handle a usage error - Purpose: Print clap's message to standard error with exit code two
        Err(problem) if problem.use_stderr() => {
            // Print the message to standard error - Purpose: Tell the user what was wrong
            sink.write_error(problem.to_string().trim_end());
            // Return the configuration error code - Purpose: Exit code two means a configuration error
            Err(2)
        }
        // Handle a help or version request - Purpose: Print it to standard output with exit code zero
        Err(problem) => {
            // Print the help text to standard output - Purpose: Show usage
            sink.write_standard(&problem.to_string());
            // Return zero - Purpose: Help is a success
            Err(0)
        }
    }
}

// Define a function called command_line_run with the arguments, storage, clock, and sink - Purpose: Parse arguments, run the command, print any error, and return the exit code
pub fn command_line_run(arguments: Vec<String>, storage: &dyn StorageAdapter, clock: &dyn Clock, sink: &mut dyn OutputSink) -> i32 {
    // Parse the arguments and store in parsed - Purpose: Read flags and the command, or stop with the right exit code
    let parsed: CommandLine = match command_line_parse(arguments, sink) {
        // Use the parsed arguments - Purpose: Continue with a valid command line
        Ok(value) => value,
        // Return the exit code for help or a usage error - Purpose: Stop before running anything
        Err(code) => return code,
    };
    // Load the configuration and store in loaded - Purpose: Apply the user's settings or the defaults
    let configuration = match command_handlers_load_configuration(&parsed.configuration, storage) {
        // Use the configuration - Purpose: Continue
        Ok(value) => value,
        // Report the failure and stop - Purpose: A bad configuration file is a configuration error
        Err(problem) => {
            // Print the message - Purpose: Tell the user what was wrong
            sink.write_error(&format!("error: {}", problem.message));
            // Return the mapped code - Purpose: Exit with the right class
            return error_model_exit_code(problem.kind);
        }
    };
    // Name the command and store in name - Purpose: Label the log lines
    let name: &str = command_line_command_name(&parsed.command);
    // Log the start - Purpose: Give one structured line per event
    observability_log_event(&parsed.log_format, parsed.quiet, clock.now_seconds(), name, "info", "started", sink);
    // Create the handler context and store in context - Purpose: Bundle the boundaries
    let mut context: HandlerContext = HandlerContext { storage, clock, sink: &mut *sink, configuration };
    // Run the command and store in result - Purpose: Get an exit code or an error
    let result: ToolResult<i32> = command_line_dispatch(&mut context, &parsed.command);
    // Conditional block: Match the result - Purpose: Print any error and map it to an exit code
    let code: i32 = match result {
        // Use the exit code the command chose - Purpose: Zero or one for normal results
        Ok(value) => value,
        // Print the error and map it - Purpose: Short message, no stack trace
        Err(problem) => {
            // Print the message - Purpose: Tell the user what was wrong
            sink.write_error(&format!("error: {}", problem.message));
            // Map the kind to a code - Purpose: Exit with the right class
            error_model_exit_code(problem.kind)
        }
    };
    // Log the finish - Purpose: Record the exit code
    observability_log_event(&parsed.log_format, parsed.quiet, clock.now_seconds(), name, "info", &format!("finished with exit code {}", code), sink);
    // Return the code - Purpose: Hand it to main
    code
}
