<p align="center">
  <img src="assets/askfinder-logo-dark.svg" alt="askfinder logo" width="160">
</p>
 
<p align="center">
  <b>100% local</b> and open source file search engine, written in Rust.
</p>
 
---
 
## About the project
 
**askfinder** (command `askf`) indexes your folders and lets you search inside your files from the terminal. Everything runs on your machine: no accounts, no servers, and no data sent to the cloud.
 
The goal is to find the **exact file** you are looking for, even when you have many similar documents, such as contracts from different clients.
 
## Installation

On Linux or macOS, run this in a terminal:

```sh
curl -LsSf https://github.com/CosminIordache/askfinder-rust/releases/latest/download/askfinder-cli-installer.sh | sh
```

Then open a new terminal and run `askf --version`.

To update later, run `askf update`. Version 0.1.0 does not have this command: run the install script once more to get it.

## Tech stack
 
- **[Rust](https://www.rust-lang.org)**: the project's language.
- **[tantivy](https://github.com/quickwit-oss/tantivy)**: full-text search engine used to index files and find candidates.
- **[clap](https://github.com/clap-rs/clap)**: command-line interface.
 
## Architecture

askfinder is a Cargo workspace with two crates:

- **`askfinder-core`** is the library. It knows nothing about the command line: it scans folders, stores the saved folders, and builds and queries the search index.
- **`askfinder-cli`** is the `askf` binary. It parses the command line with clap and calls the core.

```text
crates/
├── askfinder-core/src/
│   ├── lib.rs           # Public API re-exported to the CLI
│   ├── scanner.rs       # Walks a folder recursively and collects PDF files
│   ├── db.rs            # SQLite table `folders`: the list of saved folders
│   ├── schema.rs        # tantivy schema (name, path, folder) and tokenizer
│   ├── indexer.rs       # Opens the index, indexes a folder, deletes a folder
│   ├── searcher.rs      # Searches file names and returns `Hit`s
│   └── error.rs         # Error type shared by the crate
└── askfinder-cli/src/
    ├── main.rs          # Entry point: parses the CLI and runs the command
    └── commands/
        ├── mod.rs       # `Cli` and subcommands; computes the data directory
        ├── index.rs     # `askf index`: saves a folder and indexes it
        ├── remove.rs    # `askf remove`: unsaves a folder and deletes its documents
        ├── search.rs    # `askf search`: prints the matches
        ├── skill.rs     # `askf skill <tool>`: installs the askfinder skill for an AI tool
        └── update.rs    # `askf update`: installs the latest release
```

## Usage

```sh
askf index ~/Documents
askf search "contract" --limit 5
askf remove ~/Documents
askf skill claude
askf skill opencode
askf update
```

askf works with folders. You add a folder with `index`, and askf indexes every `.pdf` file inside it, including its subfolders. Only the **file names** (without the extension) are searched for now; folder names and the contents of the PDFs are not.

### Commands

**`askf index <path>`** adds the folder to the saved list and indexes its PDF files. If the folder was already saved, it is refreshed: new files are added, and files deleted from disk are removed from the index. Folders or subfolders that cannot be read (for example, without permissions) are reported as warnings.

**`askf search <query> [--limit <n>]`** searches file names and prints each match with its path. When the output is not a terminal, or `NO_COLOR` is set, each match is one plain `name<TAB>path` line. The limit defaults to 5. Matching ignores case and accents and allows prefixes and one typo per word: `info` finds `Informé_Final.pdf`. Every word in the query must match.

**`askf remove <path>`** removes the folder from the saved list and deletes its files from the index. Subfolders that were saved on their own stay in the index. You can remove a folder that no longer exists on disk by passing the same path.

**`askf skill <tool>`** installs the askfinder skill for an AI tool, so the assistant knows how to use `askf` to find your files. The supported tools are:

- `claude` (Claude Code): writes `~/.claude/skills/askfinder/SKILL.md`.
- `opencode` (OpenCode): writes `~/.config/opencode/skills/askfinder/SKILL.md`.

Running it again updates the file to the version included in your `askf` binary.

**`askf update`** installs the latest version published on GitHub. It only works if askf was installed with the install script. It is the only command that uses the network.

## License
 
MIT
