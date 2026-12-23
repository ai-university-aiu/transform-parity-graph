// Import the library pieces - Purpose: Run the tool with the real clock, storage, and console
use transform_parity_graph::clock::SystemClock;
// Import the command line runner - Purpose: Run the commands
use transform_parity_graph::command_line::command_line_run;
// Import the console sink - Purpose: Print to the real streams
use transform_parity_graph::observability::ConsoleSink;
// Import the routing storage - Purpose: Read and write real files
use transform_parity_graph::storage_adapter::RoutingStorage;

// Define the main function - Purpose: Be the only place that touches the process arguments and exit code
fn main() {
    // Collect the arguments and store in arguments - Purpose: Hand them to the library
    let arguments: Vec<String> = std::env::args().collect();
    // Run the tool and store in code - Purpose: Get the exit code
    let code: i32 = command_line_run(arguments, &RoutingStorage, &SystemClock, &mut ConsoleSink);
    // Exit with the code - Purpose: Let continuous integration act on it
    std::process::exit(code);
}
