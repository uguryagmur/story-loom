# Later work

Not promised and not in order. Each item says what is known already. How to add things is in [AGENTS.md](AGENTS.md).

User requested features:

1. Is it possible to understand which character is in which scenes and automatically fills the character features or missing features if the story is written somewhere and imported? My wife wrote the story in word, the first book is completed and now she needs to fill them manually. Even if that's the case, if somebody writes the story, while writing, we should automate to fill the missing information in the loom, characters, maps, etc. without AI usage as much as possible. What could be done? Maybe you can understand the place names in the scenes, and then character names and will the place names in character tab, etc. Think about what you can do, what could be implemented with high accuracy (we don't want to do something if we sure it's accurate).

2. For the map, I want you to add pre-drawn vectorized visuals for different sized islands, filling some areas with sea, forests, rivers, lakes, oceans, continents, volcanos, mountains, deserts, etc. For all the different things you can see on earth as a geographical feature, we have different sized cartoon like examples and each one of them has different shapes. For each category you can add 5-10 vector images. I want our users to create maps similar to what you did in our web page by using internally shared visuals by drag and drop and placing them on the map. Improve the map feature.

3. I want to add an editorial mode. An author can share her/his book with the editor but editor cannot run it without the given password. The book should be fully encrypted and no details other than the main story. This should be an export method, and editorial export should have an encryption. When it's opened, it should open that book with limited features. It should enable only the track changes mode (similar to Microsoft Word) to change modifications on the file, and those tracked changes should be saved (similar interface to Microsoft Word with outdated changes are crossed with a line and new ones are red etc.) and it should be able to send back to the user author with saved modifications. In this way, authors can share their book with editors safely. No screenshots, no export of the file, the author can add the tracking changes back to original book as editoral changes and accept / reject them, etc. But the editor should not be able to extract, copy, cut text or take a screenshot. We should prevent them all and save it and use a very safe, unbreakable encryption.

## Import of Scrivener projects

A new module in `io/src/import` that fills `Manuscript`, like the one for Word. What we know about the format, to be checked against real projects before any code is written:

- A project is a folder `Name.scriv`, not a file. The dialog and drag and drop have to accept a folder (or a zip of it).
- `Name.scrivx` inside it is XML: the binder, a tree of `BinderItem` with `Type` (`DraftFolder`, `ResearchFolder`, `TrashFolder`, `Folder`, `Text` …), `Title`, `MetaData` and `Children`. The draft folder is the manuscript, the trash is left out.
- Version 3 keeps texts by `UUID` in `Files/Data/<UUID>/content.rtf`, with `synopsis.txt` and `notes.rtf` beside it. Version 2 keeps them by number in `Files/Docs/<ID>.rtf`, `<ID>_synopsis.txt` and `<ID>_notes.rtf`.
- The texts are RTF, so a small RTF reader is needed: paragraphs, bold, italic, Unicode and code pages (Turkish is 1254), pictures. Comments and footnotes are stored apart from the text.
- Labels, status and keywords are lists in the `.scrivx` with ids; they map to labels, status and keywords here.
- It must only read. A project that is open in the other program has a lock file; ask her to close it first.

## Languages

- **Native readers for the translations.** The menus are in 24 languages, but nobody who grew up with them has read the 23 translations in `crates/app/lang`. What sounds wrong is changed in `<code>.json` there, nowhere else.
- **The website and the guide in Turkish.**
- **Hyphenation for Romanian and Indonesian.** `hypher` has no patterns for them. Those of hyph-utf8 cannot simply be taken: the Romanian ones have no licence, the Indonesian ones are under the GPL 2.
- **Spelling for Japanese and Chinese.** They write no spaces between words, and a wrong character is a right one in the wrong place, so a list of words finds nothing. It needs a way to divide a sentence into words, and a free dictionary for that.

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
