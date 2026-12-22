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
 
## Tech stack
 
- **[Rust](https://www.rust-lang.org)**: the project's language.
- **[tantivy](https://github.com/quickwit-oss/tantivy)**: full-text search engine used to index files and find candidates.
- **[d3](https://ollama.com/library/d3)** (via [Ollama](https://ollama.com)): decision model that picks the exact file among tantivy's candidates.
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
        └── search.rs    # `askf search`: prints the matches
```

### Data flow

- **Index:** `index` saves the folder in SQLite, `scan` collects its PDF files, and `index_files` replaces that folder's documents in tantivy.
- **Remove:** `remove` deletes the folder from SQLite and every document with that `folder` value from tantivy. Other folders are not touched.
- **Search:** `search` parses the query against `name` and returns the best matches with their paths.

The index is stored apart from the database. If its schema changes, `open_or_create` detects it, rebuilds the index, and the commands reindex every saved folder.

## Usage

```sh
askf index ~/Documents
askf search "contract" --limit 5
askf remove ~/Documents
```

askf works with folders. You add a folder with `index`, and askf indexes every `.pdf` file inside it, including its subfolders. Only the **file names** (without the extension) are searched for now; the contents of the PDFs are not indexed.

### Commands

**`askf index <path>`** adds the folder to the saved list and indexes its PDF files. If the folder was already saved, it is refreshed: new files are added, and files deleted from disk are removed from the index. Folders or subfolders that cannot be read (for example, without permissions) are reported as warnings.

**`askf search <query> [--limit <n>]`** searches file names and prints each match as `name<TAB>path`. The limit defaults to 10. Matching works on whole words and ignores case and accents: `informe` finds `Informé_Final.pdf`, but `info` does not. A query with several words returns the files that match any of them, ranked by relevance.

**`askf remove <path>`** removes the folder from the saved list and deletes its files from the index. Subfolders that were saved on their own stay in the index. You can remove a folder that no longer exists on disk by passing the same path.

### Where the data lives

askf stores its data in `~/.local/share/askfinder/`, or in `$XDG_DATA_HOME/askfinder/` if that variable is set:

- `askfinder.db`: the list of saved folders (SQLite).
- `index/`: the search index (tantivy).

If a new version changes the index format, askf rebuilds the index automatically from the saved folders the next time it runs.

## License
 
MIT
