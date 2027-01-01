# StoryLoom

Offline desktop studio for authors (macOS, Windows, Linux) in native Rust with egui. It is made for one author who writes a series of novels in Turkish and English on a MacBook M1 and comes from Word and Excel; other authors follow, in 24 languages for the book and, separately, for the menus. Design for her: calm, elegant, obvious, quick.

This file is the architecture and style guide. `crates/app/tests/rules.rs` checks the rules marked ✓.

## Rules that never bend

1. **No network.** ✓ No crate or call that talks to a network, no update check, no web fonts. `tools/check-offline.sh` checks the dependencies, too.
2. **Never lose a word.** Saves are atomic. Nothing the author made is removed without undo, trash or a question. Unreadable input gives an error she understands, never a panic.
3. **Everything exists once.** A scene is one `Node`; board, timeline, map and loom show it and never keep a copy. What can be computed is not stored.
4. **Every change of the book can be undone.** ✓ Only through `cx.edit` or `cx.edit_run`.

## Architecture

```
app    window, screens, dialogs      knows all others, and is the only one with egui ✓
 ├ io     import and export             bytes in, bytes out; no files, no dialogs
 ├ spell  spelling                      Turkish and English in the program, 20 languages in files beside it
 └ core   the project and its rules     no screen, no clock, no files except in store/
```

**The project** (`core/src/book.rs`, `model.rs`). `Book` is one project: a series with at least one volume. Volume > part > chapter > scene are `Node`s in a tree; `Volume` holds what belongs to one printed book (title, pages, deadline). Characters, places, plotlines, links, notes, charts and maps belong to the whole series and point to nodes by id. Nodes are in `Arc`s: copying a book is cheap, undo is a list of copies, and `Arc::ptr_eq` tells whether something changed.

**Derived data** lives in core as plain structs made from a `&Book`: `Story` (all scenes on one line with their threads), `Counts`, `Filter`, `moment`, `progress`. Make them when `cx.revision` changes and keep them in the view. Never compute them in every frame.

**One frame.** `App::ui` draws the rail and bars, then the current view gets a `Cx`: the book, shared state (`nav`: selection, playhead, open volume), theme, preferences. A view draws from it, changes the book with `cx.edit("What it says in Undo", |b| …)`, and asks the app for everything else with `cx.commands.push(Command::…)`. Views do not know each other; they meet in `nav`.

**Where things are**

| Need | Use |
|---|---|
| lists, names, numbers and moves of books, parts, chapters, scenes | `app/src/tree.rs`, nothing else |
| buttons, fields, chips, menus, dialogs, side panels, empty states | `widgets.rs` |
| colours, shadows, the families of fonts | `Theme` from `theme.rs` ✓ |
| font files, those of the system for Chinese, Japanese, Korean | `fonts.rs`; tests fix them with `fonts::fix` |
| Arabic, and the window from right to left | draw from left to right as always: `mirror.rs` mirrors the picture, brings all texts into order and turns the pointer back. Text fields with `widgets::input` ✓, shortcuts with `widgets::keys` ✓. What must not be mirrored (a map, a printed page) asks `mirror::on`, `mirror::same`, `mirror::on_page` |
| choosing scenes by text, label, person … | `filter_bar.rs` |
| playing the story | `playback.rs` |
| people, places and facts from the text | `core/src/cast.rs`: fixed rules, no guesses. Only what is certain is filled in by itself |
| drawings on a map | `views/map/drawings.rs` (what there is), `views/map/desk.rs` (placing and changing them) |
| changes of an editor inside a text | `core/src/text/tracked.rs`; counts and exports read the text without undecided changes |
| what a copy for an editor may do | the lists in `app/editorial.rs`. They name what is allowed: a new `Command` or shortcut is forbidden there until somebody adds it |
| dates | `clock.rs` (tests fix it with `clock::fix`) |
| case, comparing, sorting of words, names of files as titles | `loom_core::lang` ✓, because İ/i and I/ı differ in Turkish, and macOS spells "ş" in file names as two characters |
| settings of the app | `Prefs`; whatever is about a book is in the book |

## How to add …

**a layer of the loom** (the series on one line: `views/loom.rs`). The screen does zoom, scrolling, hover, selection, dimming, cards and the overview; a layer says what it draws and where.
1. `views/loom/layers/<name>.rs` with a struct that implements `Layer` (`loom/layer.rs`). `layers/books.rs` is the example.
2. Compute in `prepare`, called once per change. `paint` draws only `stage.shown` and what is inside `stage.clip`, in fewer shapes than there are points on the screen, and takes its colours through `stage.at_scene` or `stage.of_thread`, so that it dims with the others.
3. `brief` gives the marks of the one line a folded layer becomes. `hit` and `place` say where things are; `click`, `menu`, `grab` and `pull` are for editing.
4. Add it to `layers::all()`. Its switch, tooltip and setting come by themselves. A new kind of thing to select is a new `Target`: the compiler shows where it needs a name.
5. Tests: logic in the module, use in `tests/loom/<name>.rs`, and `tools/test.py --speed -p storyloom -- loom` must stay below 4 ms.

**a screen**: a variant of `cx::View`, a module in `views/` with a struct that has `ui(&mut self, &mut Ui, &mut Cx)`, a line in `Views`, in `app/bars.rs::VIEWS`, in `keys.rs` and in `dialogs/palette.rs`, and `tests/<view>.rs` or `tests/<view>/` ✓.

**a dialog**: a module in `dialogs/` with a struct whose `ui` returns `false` when it wants to close, a variant of `dialogs::Dialog`, and a `Command` that opens it.

**an action**: a `Command` handled in `app.rs`, a line in the palette, a button or menu entry where one would look for it. A shortcut alone is not enough.

**something new in the book**: a field with `#[serde(default)]` in `model.rs`, so that older files open; its rules and clean-up in `book.rs` (what happens when the thing it points to is deleted?); `Book::check`; a test that an old file still opens. Never rename or reuse a stored name.

**an import or export format**: a module in `io/src/import` or `export` that works on bytes; for a manuscript it fills `Manuscript` or reads `Edition` and nothing else. Then the list in `dialogs/import.rs` or `views/publish/formats.rs`.

**a drawing for the map**: a function in `views/map/drawings/<kind>.rs` and its line in the collection. Its stored name never changes, because books point to it. It takes its colours from `theme::tone`.

**a text of the menus**: write it in English in `tr`, `tr!`, `count!` or, in a table, `msg!`; `##` after it explains it to translators. `UPDATE=1 cargo test -p storyloom --test languages` brings `crates/app/lang/messages.json` up to date, then the test names what is missing in `lang/<code>.json`. All 23 translations belong to the same commit.

**a language or a work of others**: `Language` in `core/src/language.rs`; the compiler and the tests show most places. Its dictionary: `tools/dict/README.md`. Its hyphenation: a feature of `hypher` in `io/Cargo.toml`, with its authors and licence in `assets/LICENSE-Hyphenation.txt`. Every work of others (font, dictionary, patterns) stands in `assets/LICENSES.md`, in `packaging/licences.py` and in `LICENCES` of `dialogs/settings.rs`.

**an icon**: its Lucide name in `tools/icons.txt`, then `tools/icons.py`.

## Code

- Small modules by topic, under 650 lines ✓. Few abstractions: a trait needs three users, an option needs somebody who wants it. No dead code.
- Names in plain words from the author's world (`scene`, `thread`, `stretch`), no abbreviations. Doc comments say what something is for or what surprises; no comments that repeat the code.
- No `unwrap`, `expect` or index on anything that comes from a file or the author. `expect("why it holds")` for what the code itself guarantees. `unsafe` only in `guard.rs`, `folder.rs`, `mac_open.rs` and `fonts.rs`.
- Rich text changes only through `Text::replace`, `insert`, `delete`, `format`, `para_mut`. Positions are `Pos { para, byte }`.
- A new dependency needs a reason in the commit, must be pure Rust (it has to cross-compile), MIT-like, and without network. Prefer what is in `Cargo.lock`.
- `cargo fmt`, and clippy without warnings.

## Look and feel

- Paper, ink and gold on dark green. Three themes, always all three. Serif (Literata) for the author's titles and text, Inter for the interface. Sizes: 11–12 small print, 12.5–13.5 interface, 15–17 headings, more only on empty states and the first screen.
- 8-point rhythm: 4, 6, 8, 12, 16, 24. Radius 5 for small, 9–12 for cards, round for switches and tags. One gold main action per screen.
- Colour means something: a plotline, person, place, label or book keeps its colour on every screen (`t.tint` for text and lines, `t.wash` for areas). Status has `widgets::status_color`. Never colour alone: a name, an icon or a shape as well.
- What the mouse is on reacts at once; what moves glides in 0.15–0.25 s and then stands still. Repaint only while something moves.
- First do it directly (drag, double-click, type in place), and always also with a button or a menu entry. Right click opens a menu wherever something is. Escape goes one step back. Two fingers scroll, pinch or Cmd + wheel zooms.
- Every icon-only button has a tooltip, with the shortcut if there is one. Every empty state says what the screen is for and offers the first step.
- `tr!` puts signs that are not seen around names in Arabic sentences; words for the book or a file name are made in `i18n::within`.
- Words ✓ go through `tr("…")`: plain, sentence case, no jargon, no exclamation marks; "…" only where a question follows. Errors say what happened and what to do.
- It must work at 820 × 560, with very long names, with nothing in the book, and with 3,000 scenes and 150 characters.
- Speed: under 4 ms per frame for any screen, 100 ms for anything a click starts; longer work runs in `app/jobs.rs`.

## Tests

Every feature has tests that would fail without it. Logic: unit tests in the module. Screens: `crates/app/tests/<view>.rs` with `egui_kittest`, used like the author does: find by label, click, drag, type, then check the book *and* one undo. Cover the empty book, deleted things that are still referenced, Turkish letters. No sleeping, no real clock, no network, no settings of the machine. A bug gets a failing test first.

```sh
tools/test.py                              # everything, in parallel; -p <crate>, -- <name>
tools/test.py --speed                      # timing tests, optimised, one at a time
tools/coverage.sh                          # fails below the agreed share
tools/check-offline.sh
cargo clippy --workspace --all-targets
SHOTS=loom cargo test -p storyloom --test shots -- --ignored   # pictures in target/shots
MENUS=de,ar,ja SHOTS=loom cargo test …                         # with the menus in other languages
cargo check -p storyloom --target aarch64-apple-darwin         # and x86_64-pc-windows-msvc
```

Crates: `loom-core`, `loom-io`, `loom-spell`, `storyloom`. Samples: `sample::book()`, `sample::series()`, `sample::huge(5)`. After a change of the interface look at the pictures in all three themes, with the eye of a designer.

## Branches and releases

- Work goes to `next`; `main` is what the next release is made from and what the website shows; `release` publishes.
- What authors will notice gets a line under `## Next` in `CHANGELOG.md`, in plain words, one line for each paragraph.
- The packages have no version in their names, because the website links to them. `.github/release/test.sh` checks the names and the scripts of the release.
- How to release, and what to do when it fails: `docs/releasing.md`.
