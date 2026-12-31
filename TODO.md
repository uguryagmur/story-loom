# Later work

Not promised and not in order. Each item says what is known already. How to add things is in [AGENTS.md](AGENTS.md).

## Import of Scrivener projects

A new module in `io/src/import` that fills `Manuscript`, like the one for Word. What we know about the format, to be checked against real projects before any code is written:

- A project is a folder `Name.scriv`, not a file. The dialog and drag and drop have to accept a folder (or a zip of it).
- `Name.scrivx` inside it is XML: the binder, a tree of `BinderItem` with `Type` (`DraftFolder`, `ResearchFolder`, `TrashFolder`, `Folder`, `Text` …), `Title`, `MetaData` and `Children`. The draft folder is the manuscript, the trash is left out.
- Version 3 keeps texts by `UUID` in `Files/Data/<UUID>/content.rtf`, with `synopsis.txt` and `notes.rtf` beside it. Version 2 keeps them by number in `Files/Docs/<ID>.rtf`, `<ID>_synopsis.txt` and `<ID>_notes.rtf`.
- The texts are RTF, so a small RTF reader is needed: paragraphs, bold, italic, Unicode and code pages (Turkish is 1254), pictures. Comments and footnotes are stored apart from the text.
- Labels, status and keywords are lists in the `.scrivx` with ids; they map to labels, status and keywords here.
- It must only read. A project that is open in the other program has a lock file; ask her to close it first.

## Turkish interface

Every text goes through `tr("…")` already. Missing: the table of Turkish texts, plural and suffix forms where a number or name is put into a sentence, a switch in Settings, and a look at every screen, since Turkish words are longer. Then the website and the guide in Turkish.

## Text

- **Footnotes and tables** in the editor and in all exports. Today an import turns them into text and says so.
- **Reading Word comments** and tracked changes of an editor, as comments in the text. Today tracked changes are accepted on import.
- **Screenplay**: paragraph styles for scene heading, action, character and dialogue, and a page layout for them.

- **"Bölüm 3 Deniz"** without a mark between number and title keeps all its words as the title on import, so the printed chapter may say "Chapter 3: Bölüm 3 Deniz".
- **Two comments on one heading** of a Word file: only the first stays attached to the text.

## The series

- **Series bible**: export characters, places, relations, maps and notes as one document, with or without secrets.
- **Map with changing territories**: areas with a colour that belong to somebody from one scene to another, like the relations do.

## The window

- **Emoji picker of macOS and Windows**: winit, the library under egui, drops some of the text such panels insert. Look again when egui moves to a newer winit; pasting an emoji works.
- **wgpu** in `Cargo.toml` must have the version egui uses, or the packaged apps for macOS and Windows have no graphics. The rule `there_is_only_one_wgpu` says so when an update forgets it.
- **Two running programs** share `settings.json`: the lists of recent books are merged, all other settings are those of the program that wrote last.

## Release

- **Try by hand on a real Mac**, because no machine of GitHub can: Cmd+Q with unsaved words, closing the window, a trackpad pinch on the loom, dictation and the accent menu, and the message box when the graphics do not start.

- **Signed installers**: a developer certificate and notarisation for macOS, a code-signing certificate for Windows. Without them both systems warn before the first start. The build needs the network for this, the app does not.
- When the first release is out, delete the line with `class="soon"` in `site/index.html` and the sentence about it in `README.md`.
