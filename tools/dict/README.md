# Dictionaries

`build-dict` makes `crates/spell/data/tr.dawg` and `en.dawg`, which go into the program, and
`assets/dictionaries/<language>.dawg.gz`, which lie beside it. The same input gives the same files.

1. `sources.sh <folder>` downloads the sources of the other languages. For Turkish and English put into the same folder:
   - `tr_TR.aff` and `tr_TR.dic` from https://github.com/LibreOffice/dictionaries, folder `tr_TR` (hunspell-tr 1.1.1)
   - `hunspell-en_US-large-2026.02.25.zip` and `hunspell-en_GB-large-2026.02.25.zip` from
     https://github.com/en-wl/wordlist/releases/tag/rel-2026.02.25, and unpack the `.aff` and `.dic` files
2. Run it; it stops if a file is not the expected version (SHA-256 in `main.rs`):

   ```sh
   cargo run --release -p loom-spell --example build-dict -- <folder>          # all; about a minute
   cargo run --release -p loom-spell --example build-dict -- <folder> nl fi    # only these
   ```

Our own lists, sorted, are in this folder:

| File | Holds |
|---|---|
| `*-extra.txt` | words the sources lack; `word other` gives a word the endings of another one |
| `*-reject.txt` | misspellings the sources have |
| `tr-names.txt` | names from Wikidata |
| `tr-common.txt`, `en-common.txt` | the 25,000 most used words with a level from 4 to 1, to put the best suggestion first |
| the other `*-common.txt` | the same for 10,000 words |

`lists.py` collected the names and the common words of Turkish and English, `common.py` those of the other languages.
Both need a network and get newer data each time, so the results are kept here.

The Turkish source is a list of 5.75 million forms, cut into beginnings and endings by a program. `turkish.rs` finds
the real noun and verb stems in it; the endings they take are in `crates/spell/src/suffix.rs`. The file format is
described in `crates/spell/src/dawg.rs`, the marks of a word in `lexicon.rs`.

The other sources are Hunspell dictionaries. `hunspell.rs` reads them, `compile.rs` puts all their forms into one file.
What a language needs beyond words, such as l’homme, compounds and the endings of names, is in
`crates/spell/src/grammar.rs`; forms that no dictionary lists are in `forms.rs`. Korean gets more nouns from another
list, see `korean.rs`. `crates/spell/tests/world.rs` measures each language with a page of prose and common slips.

To replace or add a language: its source in `sources.sh` and `WORLD` in `main.rs`, a page and slips in
`crates/spell/tests`, its place in `loom_spell::place`, and its licence in `assets/LICENSES.md` and
`assets/dictionaries/LICENSES.md`.
