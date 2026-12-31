# Dictionaries

`build-dict` makes `crates/spell/data/tr.dawg` and `en.dawg`. The same input gives the same files.

1. Download into one folder:
   - `tr_TR.aff` and `tr_TR.dic` from https://github.com/LibreOffice/dictionaries, folder `tr_TR` (hunspell-tr 1.1.1)
   - `hunspell-en_US-large-2026.02.25.zip` and `hunspell-en_GB-large-2026.02.25.zip` from
     https://github.com/en-wl/wordlist/releases/tag/rel-2026.02.25, and unpack the `.aff` and `.dic` files
2. Run it; it stops if a file is not the expected version (SHA-256 in `main.rs`):

   ```sh
   cargo run --release -p loom-spell --example build-dict -- <folder>
   ```

Our own lists, sorted, are in this folder:

| File | Holds |
|---|---|
| `tr-extra.txt`, `en-extra.txt` | words the sources lack |
| `tr-reject.txt`, `en-reject.txt` | misspellings the sources have |
| `tr-names.txt` | names from Wikidata |
| `tr-common.txt`, `en-common.txt` | the 25,000 most used words with a level from 4 to 1, to put the best suggestion first |

`lists.py` collected the last two kinds; it needs a network and gets newer data each time, so the results are kept here.

The Turkish source is a list of 5.75 million forms, cut into beginnings and endings by a program. `turkish.rs` finds
the real noun and verb stems in it; the endings they take are in `crates/spell/src/suffix.rs`. The file format is
described in `crates/spell/src/dawg.rs`, the marks of a word in `lexicon.rs`.
