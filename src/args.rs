use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "cheguers")]
#[command(author, version, about = "Vector Graph DB CLI", long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    /// Global flag to disable color output
    #[arg(long, global = true, env = "NO_COLOR")]
    pub no_color: bool,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Initialize a new cheguers vector database
    Init(InitArgs),
    /// Add nodes or edges to the graph
    Add(AddArgs),
    /// Query the graph database
    Query(QueryArgs),
    /// Visualize the graph
    Viz(VizArgs),
    /// Manage configuration
    Config(ConfigArgs),
}

#[derive(Args, Debug)]
pub struct InitArgs {
    /// Directory to initialize the DB in
    #[arg(default_value = ".")]
    pub path: String,
}

#[derive(Args, Debug)]
pub struct AddArgs {
    /// JSON/TOML data to add
    #[arg(short, long)]
    pub data: String,
}

#[derive(Args, Debug)]
pub struct QueryArgs {
    /// Query string
    pub query: String,
}

#[derive(Args, Debug)]
pub struct VizArgs {
    /// Output format (e.g., dot, svg)
    #[arg(short, long, default_value = "dot")]
    pub format: String,
}

#[derive(Args, Debug)]
pub struct ConfigArgs {
    /// Configuration key
    pub key: Option<String>,
}
