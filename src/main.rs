mod cli;

use clap::Parser;

use cli::{Cli, Command};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Fetch { source } => todo!("fetch {source}"),
        Command::Backfill { source } => todo!("backfill {source}"),
        Command::Status => todo!("status"),
        Command::Serve => todo!("serve"),
    }
}
