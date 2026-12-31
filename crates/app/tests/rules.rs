//! The rules of AGENTS.md that a program can check.

use std::{
    fs,
    path::{Path, PathBuf},
};

const CRATES: [&str; 4] = ["app", "core", "io", "spell"];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}
fn sources(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).unwrap().map(Result::unwrap) {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let name = path.strip_prefix(root()).unwrap().to_string_lossy().replace('\\', "/");
            out.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
}
/// Every line of code of a crate with its place, without comments and test modules.
fn code(of: &str) -> Vec<(String, String)> {
    let mut files = vec![];
    sources(&root().join(of).join("src"), &mut files);
    let mut out = vec![];
    for (file, text) in files.iter().filter(|f| !f.0.ends_with("tests.rs")) {
        for (i, line) in text.lines().enumerate().take_while(|(_, l)| *l != "#[cfg(test)]") {
            if !line.trim_start().starts_with("//") {
                out.push((format!("{file}:{}", i + 1), line.to_owned()));
            }
        }
    }
    out
}
fn none(rule: &str, found: Vec<String>) {
    assert!(found.is_empty(), "{rule}\n  {}", found.join("\n  "));
}
/// The lines of `crates` with one of the words, except in the files that may have them.
fn lines_with(crates: &[&str], words: &[&str], allowed: &[&str]) -> Vec<String> {
    let lines = crates.iter().flat_map(|c| code(c));
    let bad = lines.filter(|(at, line)| {
        words.iter().any(|w| line.contains(w)) && !allowed.iter().any(|a| at.starts_with(a))
    });
    bad.map(|(at, line)| format!("{at}  {}", line.trim())).collect()
}

#[test]
fn nothing_talks_to_a_network() {
    let words = ["std::net", "TcpStream", "UdpSocket", "TcpListener", "http://", "https://"];
    // Names of file formats look like addresses.
    none("No network. Names of formats belong into io.", lines_with(&["app", "core", "spell"], &words, &[]));
    none("No network.", lines_with(&["io"], &words[..4], &[]));
}

#[test]
fn crates_depend_downwards_only() {
    for (of, not) in [
        ("core", &["loom-io", "loom-spell", "storyloom", "egui"][..]),
        ("io", &["loom-spell", "storyloom", "egui"]),
        ("spell", &["loom-io", "storyloom", "egui"]),
    ] {
        let manifest = fs::read_to_string(root().join(of).join("Cargo.toml")).unwrap();
        let named = manifest.lines().filter(|l| !l.starts_with("name"));
        let bad = named.filter(|l| not.iter().any(|n| l.contains(n))).map(|l| format!("{of}: {l}"));
        none("core < io, spell < app, and only app knows egui.", bad.collect());
    }
}

/// Cargo.toml chooses the features of wgpu for the one that egui uses. With another version the
/// program would have no graphics on macOS and Windows and end at the start; tests do not notice.
#[test]
fn there_is_only_one_wgpu() {
    let lock = fs::read_to_string(root().join("../Cargo.lock")).unwrap();
    assert_eq!(lock.matches("name = \"wgpu\"\n").count(), 1, "Cargo.toml must name the version egui uses");
}

#[test]
fn colours_come_from_the_theme() {
    let words = ["Color32::from_rgb(0x", "Color32::from_rgba", "from_hex(", "Color32::RED", "Color32::GRAY"];
    none("Colours come from Theme.", lines_with(&["app"], &words, &["app/src/theme.rs"]));
}

#[test]
fn the_book_changes_only_with_undo() {
    let words = ["cx.book.add_", "cx.book.remove_", "cx.book.move_", "cx.book.trash_", "cx.book.empty_"];
    let mut found = lines_with(&["app"], &words, &[]);
    let views = lines_with(&["app"], &["cx.book."], &[]);
    found.extend(views.into_iter().filter(|l| l.contains("_mut(")));
    found.extend(lines_with(&["app"], &["history.record"], &["app/src/cx.rs"]));
    none("Change the book through cx.edit or cx.edit_run.", found);
}

#[test]
fn turkish_letters_are_compared_with_lang() {
    let words = [".to_lowercase()", ".to_uppercase()"];
    // A password is not a word, and Word's codes are English.
    let allowed = ["app/src/dialogs/password.rs", "core/src/lang.rs"];
    none("Use loom_core::lang for case and sorting.", lines_with(&["app", "core"], &words, &allowed));
}

#[test]
fn texts_go_through_tr() {
    let words = [".label(\"", ".button(\"", ".heading(\"", ".on_hover_text(\"", ".hint_text(\""];
    let mut found = lines_with(&["app"], &words, &[]);
    found.retain(|l| !l.contains("(\"…\")"));
    none("Texts the author sees go through tr(\"…\").", found);
}

/// A field made by egui alone puts Arabic words from left to right, and it names the arrows of
/// shortcuts as if the window were not mirrored.
#[test]
fn arabic_can_be_written_and_read() {
    // The dots of a password have no direction.
    let own = ["app/src/editor/", "app/src/mirror", "app/src/dialogs/password.rs"];
    let fields =
        ["TextEdit::singleline", "TextEdit::multiline", "text_edit_singleline", "text_edit_multiline"];
    none("Make text fields with widgets::input.", lines_with(&["app"], &fields, &own));
    let keys = lines_with(&["app"], &["format_shortcut("], &["app/src/widgets/menus.rs"]);
    none("Write shortcuts with widgets::keys.", keys);
}

#[test]
fn files_stay_small() {
    /// Older files that are still too long. Shorten them, never add one.
    const LONG: [&str; 5] = [
        "core/src/templates.rs",
        "io/src/import/docx.rs",
        "io/src/export/pdf/layout.rs",
        "io/src/import/split.rs",
        "core/src/book.rs",
    ];
    let mut files = vec![];
    CRATES.iter().for_each(|c| sources(&root().join(c).join("src"), &mut files));
    let long = files.iter().filter(|(name, text)| {
        text.lines().count() > 650 && !name.ends_with("tests.rs") && !LONG.contains(&name.as_str())
    });
    none("Split files over 650 lines by topic.", long.map(|f| f.0.clone()).collect());
}

#[test]
fn every_view_has_tests() {
    let dir = root().join("app/src/views");
    let views = fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_file());
    let names = views.map(|p| p.file_stem().unwrap().to_string_lossy().into_owned());
    let tests = root().join("app/tests");
    let missing = names.filter(|n| {
        !["mod", "home"].contains(&&**n) && !tests.join(format!("{n}.rs")).exists() && !tests.join(n).exists()
    });
    // The first screen is about files; its tests are in files.rs.
    none("Every view has crates/app/tests/<view>.rs.", missing.collect());
}
