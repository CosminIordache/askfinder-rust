mod commands;

use anyhow::Result;
use clap::Parser;

/// Entry point: parses the command line and runs the selected command.
fn main() -> Result<()> {
    commands::Cli::parse().run()
}
