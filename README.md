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
 
## License
 
MIT
