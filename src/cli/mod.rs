mod index;
mod search;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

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
    Search {
        query: String,
        
        #[arg(short, long, default_value_t = 10)]
        limit: usize,
    },
}

impl Cli {
    pub fn run(self) {
        match self.command {
            Commands::Index { path } => index::run(&path),
            Commands::Search { query, limit } => search::run(&query, limit),
        }
    }
}