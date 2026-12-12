use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// Archive feeds locally.
#[derive(Parser, Debug)]
#[command(version)]
pub struct Cli {
    /// Path to the sources config file.
    #[arg(long, global = true, default_value = "sources.toml")]
    pub config: PathBuf,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Fetch a source's feed and archive new items.
    Fetch {
        /// Source id from config.
        source: String,
    },

    /// Archive a source's back catalogue from its sitemap.
    Backfill {
        /// Source id from config.
        source: String,
    },

    /// Show archive and schedule status.
    Status,

    /// Serve the web viewer.
    Serve,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }
}
