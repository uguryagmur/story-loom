//! Names and places of book files.

use crate::{
    i18n::{self, tr},
    prefs::Recent,
    session::Session,
    tree,
};
use loom_core::{
    Book, Language,
    store::{BookFile, Key, StoreError},
};
use std::{
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    process::Command,
};

/// The longest name in bytes. Leaves room for " (other version …)" within the 255 of most systems.
const LONGEST: usize = 150;

/// A title as a file name that works on every system.
pub fn safe_name(title: &str) -> String {
    let sign = |c: char| if c.is_control() || r#"/\:*?"<>|"#.contains(c) { ' ' } else { c };
    let clean: String = title.chars().map(sign).collect();
    let words: Vec<_> = clean.split_whitespace().collect();
    let name = words.join(" ");
    let name = name[..name.floor_char_boundary(LONGEST)].trim_matches([' ', '.']);
    let device = |n: &str| {
        let n = n.split('.').next().unwrap_or(n).trim_end().to_ascii_uppercase();
        ["CON", "PRN", "AUX", "NUL"].contains(&n.as_str())
            || (n.len() == 4
                && (n.starts_with("COM") || n.starts_with("LPT"))
                && n.ends_with(|c: char| c.is_ascii_digit()))
    };
    match name {
        "" => tr("Untitled book").into(),
        name if device(name) => format!("{name}_"),
        name => name.into(),
    }
}

/// The first of "name.loom", "name 2.loom", … that does not exist.
fn free(folder: &Path, name: &str, from: u32) -> (u32, PathBuf) {
    let mut n = from;
    loop {
        let path = folder.join(if n == 1 { format!("{name}.loom") } else { format!("{name} {n}.loom") });
        if fs::symlink_metadata(&path).is_err() {
            return (n, path);
        }
        n += 1;
    }
}
pub fn free_path(folder: &Path, name: &str) -> PathBuf {
    free(folder, name, 1).1
}

/// "2027-03-04 0930": a time that may stand in the name of a file.
pub fn stamp(when: &str) -> String {
    when.replace('T', " ").replace(':', "")
}
/// Words that do not only stand in the window, so without signs around an English title.
fn kept(say: impl FnOnce() -> String) -> String {
    i18n::within(i18n::language(), say)
}
/// The name of the file with her changes, beside a version from outside.
pub fn mine(book: &str, when: &str) -> String {
    kept(|| tr!("{book} (my version {when})##name of a file, without / and :", book = book, when = when))
}
/// The name of the file made from an earlier version.
pub fn earlier(book: &str, when: &str) -> String {
    kept(|| tr!("{book} (version {when})##name of a file, without / and :", book = book, when = when))
}
/// Whether [`mine`] or [`earlier`] gave this name, in whatever language the menus were then.
pub fn is_version(name: &str, book: &str) -> bool {
    let now = i18n::language();
    let found = Language::ALL.into_iter().any(|language| {
        i18n::set(language);
        [mine, earlier].iter().any(|named| {
            let pattern = named(book, "\n");
            let (before, after) = pattern.split_once('\n').unwrap_or((&pattern, ""));
            name.strip_prefix(before).is_some_and(|rest| rest.contains(after))
        })
    });
    i18n::set(now);
    found
}

/// Writes a book to a new file. Never replaces anything: a taken name gets a number.
pub fn create(folder: &Path, name: &str, book: &mut Book, key: Option<Key>) -> Result<BookFile, StoreError> {
    fs::create_dir_all(folder)?;
    let mut from = 1;
    loop {
        let (n, path) = free(folder, name, from);
        match BookFile::create(&path, book, key.clone(), false) {
            // Another program was quicker.
            Err(StoreError::Io(e)) if e.kind() == ErrorKind::AlreadyExists => from = n + 1,
            Err(StoreError::AlreadyOpen) => from = n + 1,
            result => return result,
        }
    }
}

/// The name of the project. Unlike [`Book::name`] it is the series also while that has only its
/// first book.
fn project(book: &Book) -> &str {
    tree::series(book).filter(|s| !s.is_empty()).unwrap_or(book.name())
}
/// The name of the file for a project.
pub fn file_for(book: &Book) -> String {
    safe_name(project(book))
}

/// What the first screen tells about a book. One with a password tells nothing but the name of
/// its file.
pub fn describe(recent: &mut Recent, s: &Session) {
    let book = &s.book;
    recent.locked = s.key.is_some();
    (recent.title, recent.author, recent.words, recent.colors) = Default::default();
    if recent.locked {
        return;
    }
    recent.title = project(book).into();
    recent.author.clone_from(&book.volume(book.first()).info.author);
    recent.words = s.words();
    if tree::series(book).is_some() {
        recent.colors = book.volumes().iter().map(|v| tree::color_of(book, *v)).collect();
    }
}

/// "Documents › StoryLoom › Kış.loom" instead of a path with slashes.
pub fn spoken(path: &Path) -> String {
    let home = std::env::home_dir().filter(|h| !h.as_os_str().is_empty());
    let short = home.and_then(|h| path.strip_prefix(h).ok()).filter(|p| !p.as_os_str().is_empty());
    let Some(short) = short else { return path.display().to_string() };
    short.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>().join(" › ")
}

/// Opens the folder of a file in the file manager of the system.
pub fn show_in_folder(path: &Path) -> io::Result<()> {
    let folder = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    let mut command = if cfg!(target_os = "macos") {
        let mut c = Command::new("open");
        if path.is_file() {
            c.arg("-R").arg(path);
        } else {
            c.arg(folder);
        }
        c
    } else {
        let mut c = Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" });
        c.arg(folder);
        c
    };
    let mut child = command.spawn()?;
    // Somebody has to wait for it, or it stays in the list of processes.
    std::thread::spawn(move || _ = child.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_become_file_names() {
        for (title, name) in [
            ("Kış Güneşi", "Kış Güneşi"),
            ("  Ne? / Nerede:  \"Işık\"\n", "Ne Nerede Işık"),
            ("../../etc/passwd", "etc passwd"),
            ("Bitti...", "Bitti"),
            ("con", "con_"),
            ("Com1.x", "Com1.x_"),
            ("Comet", "Comet"),
            ("???", "Untitled book"),
            ("", "Untitled book"),
        ] {
            assert_eq!(safe_name(title), name, "{title}");
        }
        let long = safe_name(&"ığ".repeat(400));
        assert!(long.len() <= LONGEST && long.starts_with("ığığ"));
    }

    #[test]
    fn names_of_files_have_no_signs_that_are_not_seen() {
        i18n::set(Language::Arabic);
        for name in [mine("Kül", "2027"), earlier("Kül", "2027")] {
            assert!(name.starts_with("Kül") && !name.contains(['\u{2068}', '\u{2069}']), "{name:?}");
            assert!(is_version(&name, "Kül"));
        }
        assert!(tr!("Select {name}##a character", name = "Kül").contains("\u{2068}Kül\u{2069}"));
    }

    #[test]
    fn a_series_gives_its_name_to_the_file_from_the_first_book_on() {
        let mut book = Book::new("Kül", "", Language::Turkish);
        assert_eq!(file_for(&book), "Kül");
        book.title = "Tuz Yolu".into();
        assert_eq!(file_for(&book), "Tuz Yolu");
        book.title = " ".into();
        assert_eq!(file_for(&book), "Kül");
    }

    #[test]
    fn versions_are_known_by_their_name() {
        for language in Language::ALL {
            i18n::set(language);
            for name in [mine("Kış", "2027-03-04 0930"), earlier("Kış", "2027-03-04 0930") + " 2"] {
                i18n::set(Language::EnglishUs);
                assert!(is_version(&name, "Kış") && !is_version(&name, "Yaz"), "{name}");
            }
        }
        assert!(!is_version("Kış", "Kış") && !is_version("Kış 2", "Kış"));
        assert_eq!(i18n::language(), Language::EnglishUs);
    }

    #[test]
    fn nothing_is_ever_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("new/folder");
        let mut names = vec![];
        for title in ["a", "b", "c"] {
            let mut book = Book::new(title, "", Language::Turkish);
            let file = create(&folder, "Kış", &mut book, None).unwrap();
            names.push(file.path().file_name().unwrap().to_str().unwrap().to_owned());
        }
        assert_eq!(names, ["Kış.loom", "Kış 2.loom", "Kış 3.loom"]);
        assert_eq!(BookFile::open(&folder.join("Kış.loom"), None).unwrap().1.name(), "a");
    }
}
