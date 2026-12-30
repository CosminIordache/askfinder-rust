mod index;
mod remove;
mod search;
mod skill;
mod update;

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about)]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Index {
        path: PathBuf,
    },
    Remove {
        path: PathBuf,
    },
    Search {
        query: String,

        #[arg(short, long, default_value_t = 5)]
        limit: usize,
    },
    Skill {
        target: skill::Target,
    },
    Update,
}

impl Cli {
    /// Runs the subcommand the user selected.
    pub fn run(self) -> Result<()> {
        let data_dir = data_dir()?;
        match self.command {
            Commands::Index { path } => index::run(&path, &data_dir),
            Commands::Remove { path } => remove::run(&path, &data_dir),
            Commands::Search { query, limit } => search::run(&query, limit, &data_dir),
            Commands::Skill { target } => skill::run(target),
            Commands::Update => update::run(),
        }
    }
}

/// Returns the directory where askfinder keeps its database and index.
fn data_dir() -> Result<PathBuf> {
    let base = dirs::data_dir().context("Could not find the user data directory")?;
    Ok(base.join("askfinder"))
}
