// Import the clap derive traits - Purpose: Let clap build the parser from these records
use clap::{Args, Parser, Subcommand};

// Derive the parser for the whole program - Purpose: Read the global flags and the chosen command
#[derive(Debug, Parser)]
// Name the program and describe it - Purpose: Show a helpful usage message
#[command(name = "transform_parity_graph", version, about = "Draws one map of every place a pipeline changes data and proves duplicate transforms agree")]
// Define the global command line - Purpose: Hold the flags every command accepts
pub struct CommandLine {
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "configuration", global = true)]
    // Declare the configuration location - Purpose: Let the user override defaults from a file
    pub configuration: Option<String>,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "log_format", global = true, default_value = "text")]
    // Declare the log format - Purpose: Choose text or JSON log lines
    pub log_format: String,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "quiet", global = true)]
    // Declare the quiet flag - Purpose: Suppress log lines
    pub quiet: bool,
    // Mark this field as the subcommand slot - Purpose: Let the parser read the command name after the global flags
    #[command(subcommand)]
    // Declare the chosen command - Purpose: Hold the subcommand and its arguments
    pub command: Command,
}

// Derive the subcommand list - Purpose: Let clap parse one command name
#[derive(Debug, Subcommand)]
// Define the commands of the tool - Purpose: Match The Commands section of the Specification
pub enum Command {
    // Declare the build command - Purpose: Turn a manifest into a graph file
    Build(BuildArguments),
    // Declare the check command - Purpose: Run the parity gates on a graph file
    Check(CheckArguments),
    // Declare the diff command - Purpose: Compare two graph files
    Diff(DiffArguments),
    // Declare the render command - Purpose: Draw a graph as DOT
    Render(RenderArguments),
    // Declare the explain command - Purpose: Show the chain behind one finding
    Explain(ExplainArguments),
    // Declare the serve command - Purpose: Reserve the REST command, not built in version 0.1.0
    Serve(ServeArguments),
    // Declare the schema command - Purpose: Print a published JSON schema
    Schema(SchemaArguments),
    // Name the command waiver_audit - Purpose: Keep the underscore spelling of the Specification
    #[command(name = "waiver_audit")]
    // Declare the waiver audit command - Purpose: List waivers that are about to expire
    WaiverAudit(WaiverAuditArguments),
}

// Derive clap arguments for the build command - Purpose: Let clap parse its flags
#[derive(Debug, Args)]
// Define the build arguments - Purpose: Hold what the build command needs
pub struct BuildArguments {
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "manifest")]
    // Declare the manifest location - Purpose: Say which manifest to read
    pub manifest: String,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "output")]
    // Declare the output location - Purpose: Say where to write the graph
    pub output: String,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "fingerprints")]
    // Declare the fingerprints location - Purpose: Reserve the optional precomputed hash file, not built in version 0.1.0
    pub fingerprints: Option<String>,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "importer_directory")]
    // Declare the importer directory - Purpose: Reserve the optional importer folder, not built in version 0.1.0
    pub importer_directory: Option<String>,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "format", default_value = "text")]
    // Declare the output format - Purpose: Choose text or JSON on standard output
    pub format: String,
}

// Derive clap arguments for the check command - Purpose: Let clap parse its flags
#[derive(Debug, Args)]
// Define the check arguments - Purpose: Hold what the check command needs
pub struct CheckArguments {
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "graph")]
    // Declare the graph location - Purpose: Say which graph to check
    pub graph: String,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "strict")]
    // Declare the strict flag - Purpose: Make unknown mean unsafe
    pub strict: bool,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "sample_data")]
    // Declare the sample data location - Purpose: Override the sample file named in the graph
    pub sample_data: Option<String>,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "waivers")]
    // Declare the waivers location - Purpose: Add waivers from a separate file
    pub waivers: Option<String>,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "report_output")]
    // Declare the report output location - Purpose: Write the CheckReport file
    pub report_output: Option<String>,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "sarif_output")]
    // Declare the SARIF output location - Purpose: Write code review annotations
    pub sarif_output: Option<String>,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "dot_output")]
    // Declare the DOT output location - Purpose: Write the drawing
    pub dot_output: Option<String>,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "format", default_value = "text")]
    // Declare the output format - Purpose: Choose text or JSON on standard output
    pub format: String,
}

// Derive clap arguments for the diff command - Purpose: Let clap parse its flags
#[derive(Debug, Args)]
// Define the diff arguments - Purpose: Hold what the diff command needs
pub struct DiffArguments {
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "base")]
    // Declare the base graph location - Purpose: Name the earlier graph
    pub base: String,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "head")]
    // Declare the head graph location - Purpose: Name the later graph
    pub head: String,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "format", default_value = "markdown")]
    // Declare the output format - Purpose: Choose markdown, json, or sarif
    pub format: String,
}

// Derive clap arguments for the render command - Purpose: Let clap parse its flags
#[derive(Debug, Args)]
// Define the render arguments - Purpose: Hold what the render command needs
pub struct RenderArguments {
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "graph")]
    // Declare the graph location - Purpose: Say which graph to draw
    pub graph: String,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "output")]
    // Declare the output location - Purpose: Say where to write the DOT file
    pub output: String,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "format", default_value = "text")]
    // Declare the output format - Purpose: Choose text or JSON on standard output
    pub format: String,
}

// Derive clap arguments for the explain command - Purpose: Let clap parse its flags
#[derive(Debug, Args)]
// Define the explain arguments - Purpose: Hold what the explain command needs
pub struct ExplainArguments {
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "graph")]
    // Declare the graph location - Purpose: Say which graph to explain
    pub graph: String,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "finding_identifier")]
    // Declare the finding identifier - Purpose: Say which finding to explain
    pub finding_identifier: String,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "strict")]
    // Declare the strict flag - Purpose: Explain findings that only exist under strict mode
    pub strict: bool,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "sample_data")]
    // Declare the sample data location - Purpose: Override the sample file named in the graph
    pub sample_data: Option<String>,
}

// Derive clap arguments for the serve command - Purpose: Let clap parse its flags
#[derive(Debug, Args)]
// Define the serve arguments - Purpose: Accept the flags the Specification names even though the command is not built
pub struct ServeArguments {
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "listen_address")]
    // Declare the listen address - Purpose: Reserve the address flag
    pub listen_address: Option<String>,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "authentication_token_source")]
    // Declare the authentication token source - Purpose: Reserve the secret source flag
    pub authentication_token_source: Option<String>,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "maximum_request_bytes")]
    // Declare the maximum request bytes - Purpose: Reserve the size limit flag
    pub maximum_request_bytes: Option<u64>,
}

// Derive clap arguments for the schema command - Purpose: Let clap parse its flags
#[derive(Debug, Args)]
// Define the schema arguments - Purpose: Hold what the schema command needs
pub struct SchemaArguments {
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "name")]
    // Declare the schema name - Purpose: Say which schema to print
    pub name: String,
}

// Derive clap arguments for the waiver audit command - Purpose: Let clap parse its flags
#[derive(Debug, Args)]
// Define the waiver audit arguments - Purpose: Hold what the waiver audit command needs
pub struct WaiverAuditArguments {
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "graph")]
    // Declare the graph location - Purpose: Say which graph holds the waivers
    pub graph: String,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "within_days", default_value_t = 30)]
    // Declare the day window - Purpose: Say how soon an expiry counts as about to expire
    pub within_days: u64,
    // Describe this command line flag to the parser - Purpose: Let the parser read the flag from the command line
    #[arg(long = "format", default_value = "text")]
    // Declare the output format - Purpose: Choose text or JSON on standard output
    pub format: String,
}
