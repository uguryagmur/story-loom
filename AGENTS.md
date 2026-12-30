# StoryLoom

Offline desktop studio for authors (macOS, Windows, Linux) in native Rust with egui. One user writes in Turkish and English on a MacBook M1; that is the machine and the person to design for.

## Rules that never bend

- **No network.** No crate that talks to the internet, no update check, no web fonts. `tools/check-offline.sh` enforces it.
- **Never lose a word.** Saves are atomic, nothing in user data is deleted without a way back, unreadable input gives an error and never a panic.
- **A scene exists once** (`Node`). Views show scenes; they never keep their own copy.

## Layout

| Crate | Holds | May depend on |
|---|---|---|
| `crates/core` | book model, rich text, undo, storage, find, compare, goals | std and small crates |
| `crates/io` | import and export, on bytes in memory | core |
| `crates/spell` | spell checking | core |
| `crates/app` | the window: `cx.rs` (what views get), `theme.rs`, `widgets.rs`, `views/` | all |

- Rich text changes only through `Text::replace`, `insert`, `delete`, `format`, `para_mut`. Positions are `Pos { para, byte }`.
- Views change the book only through `cx.edit(...)` or `cx.edit_run(...)`; that gives undo and saving for free. Things only the app can do go through `cx.commands`.
- Views use `widgets.rs` and the colours of `Theme`, never literal colours or fonts. Texts the author sees go through `tr("…")`: plain words, sentence case, no jargon, an ellipsis only for actions that ask something first.
- Turkish: use `loom_core::lang` for case, matching and sorting, never `to_lowercase()` on the author's text.

## Style

Small modules, few abstractions, comments only for why. No `unwrap` on anything that comes from a file or the author. `unsafe` only in `guard.rs`. A new dependency needs a reason, must be pure Rust (it has to cross-compile) and MIT/Apache-like; prefer the ones already in `Cargo.lock`.

## Commands

```sh
cargo test -p <crate>                 # crates: loom-core loom-io loom-spell storyloom
cargo clippy --workspace --all-targets
cargo fmt
SHOTS=board cargo test -p storyloom --test shots -- --ignored   # pictures in target/shots
cargo check -p storyloom --target aarch64-apple-darwin          # and x86_64-pc-windows-msvc
```

Every feature has tests: logic as unit tests in its module, screens with `egui_kittest` in `crates/app/tests/<view>.rs` (find widgets by their label, click, type, check the book). After a UI change look at the pictures in all three themes.
