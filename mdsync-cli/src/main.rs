mod commands;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "mdsync", about = "Bidirectional markdown sync with GitHub")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Enable verbose (debug-level) logging
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Suppress all output except errors
    #[arg(short, long, global = true)]
    quiet: bool,

    /// Path to config file (default: mdsync.yaml in current directory)
    #[arg(short, long, global = true)]
    config: Option<std::path::PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize mdsync in the current directory
    Init {
        /// Repository URL (HTTPS recommended)
        repo_url: String,
    },
    /// Start watching and syncing files
    Watch,
    /// Show current sync status
    Status,
    /// Trigger a one-shot sync (pull + push)
    Sync,
    /// Print resolved configuration
    Config,
    /// List pending conflicts
    Conflicts,
    /// Resolve a conflict interactively
    Resolve {
        /// Stash timestamp to resolve (optional, resolves all if omitted)
        stash: Option<String>,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Set up tracing
    let filter = if cli.verbose {
        "debug"
    } else if cli.quiet {
        "error"
    } else {
        "info"
    };
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();

    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        match cli.command {
            Commands::Init { repo_url } => commands::init::run(&repo_url).await,
            Commands::Watch => commands::watch::run(cli.config.as_deref()).await,
            Commands::Status => commands::status::run(cli.config.as_deref()).await,
            Commands::Sync => commands::sync::run(cli.config.as_deref()).await,
            Commands::Config => commands::config::run(cli.config.as_deref()).await,
            Commands::Conflicts => commands::conflicts::run().await,
            Commands::Resolve { stash } => commands::resolve::run(stash.as_deref()).await,
        }
    })
}
