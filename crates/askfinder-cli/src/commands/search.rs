use std::io::IsTerminal;
use std::path::Path;

use anyhow::Result;
use askfinder_core::search;

use super::index::open_index;

const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RESET: &str = "\x1b[0m";

/// Searches the index and prints the results: styled in a terminal, `name<TAB>path` lines otherwise.
pub fn run(query: &str, limit: usize, data_dir: &Path) -> Result<()> {
    let index = open_index(data_dir)?;
    let hits = search(&index, query, limit)?;

    if hits.is_empty() {
        println!("No results for '{query}'");
        return Ok(());
    }

    if !use_styles() {
        for hit in &hits {
            println!("{}\t{}", hit.name, hit.path.display());
        }
        return Ok(());
    }

    let home = dirs::home_dir();
    println!();
    for hit in &hits {
        println!("  {BOLD}{}{RESET}", hit.name);
        println!("  {DIM}{}{RESET}\n", shorten(&hit.path, home.as_deref()));
    }
    println!("  {DIM}{}{RESET}", summary(hits.len(), limit));
    Ok(())
}

/// Returns true if the output is a terminal and the user has not disabled colors with `NO_COLOR`.
fn use_styles() -> bool {
    std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty())
}

/// Returns the path as text, with the home folder written as `~`.
fn shorten(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|home| path.strip_prefix(home).ok()) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// Describes how many results were shown, and how to see more if the limit was reached.
fn summary(count: usize, limit: usize) -> String {
    let noun = if count == 1 { "result" } else { "results" };
    if count == limit {
        format!("{count} {noun} (limit reached, use -l <N> to see more)")
    } else {
        format!("{count} {noun}")
    }
}
