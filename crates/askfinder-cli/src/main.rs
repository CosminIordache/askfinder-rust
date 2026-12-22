mod commands;

use anyhow::Result;
use clap::Parser;

fn main() -> Result<()> {
    commands::Cli::parse().run()
}
