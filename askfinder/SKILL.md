---
name: askfinder
description: Find files on the user's computer by name using the local askf command (askfinder). Use when the user asks to find, locate or search for a file or document they have, or to index or remove a folder from the file search.
---

# askfinder

`askf` is a local command-line file finder. It indexes folders and searches file names only (PDF files), not folder names or contents. Use it through the shell.

## Commands

- `askf search <words>`: search indexed files. Shows up to 5 results, one per line, as `name<TAB>path`.
- `askf search <words> --limit <N>` (or `-l <N>`): show up to N results.
- `askf index <folder>`: sync a folder with the index. It adds new files, removes deleted ones and keeps files it cannot read. Run it again after adding or deleting files.
- `askf remove <folder>`: remove a folder from the index and from the saved list.
- `askf update`: update askf to the latest version. Run it only if the user asks.

## How to search

- Use only the key words from the user's request, without the file extension. Example: for "the Acme invoice from March", search `acme invoice march`.
- Every word must match, so fewer words give more results. If there are no results, retry with fewer words or a shorter word.
- Prefixes and small typos work (`alp` finds `alpha`). Matching ignores case and accents.
- Folder names are not searched: use words from the file name.
- Only folders that were indexed can be searched. If the search finds nothing and the user expects a file, check whether its folder was indexed.

## Rules

- Ask the user before running `remove`. It changes what is searchable.
- Single letters match many names because of typo tolerance. Use whole words.
- Files with the same name in different folders are all indexed, and `index` warns about them. Show the user every result, with its full path.
- If `askf` is not found, tell the user it must be installed first. Do not try to install it yourself.
- Report the paths exactly as the command prints them. Do not open or read the files unless the user asks.
