//! Folders as the system has them: shows a file in its file manager, and knows where documents are.

use std::{
    io,
    path::{Path, PathBuf},
    process::{Child, Command},
};

/// Opens the folder of a file, with the file selected where the system can do that. A folder is
/// opened itself.
pub fn show(path: &Path) -> io::Result<()> {
    let mut child = start(path)?;
    // Somebody has to wait for it, or it stays in the list of processes.
    std::thread::spawn(move || _ = child.wait());
    Ok(())
}

#[cfg(target_os = "macos")]
fn start(path: &Path) -> io::Result<Child> {
    let mut open = Command::new("open");
    if path.is_file() {
        open.arg("-R");
    }
    open.arg(path).spawn()
}

/// Explorer splits what it gets at commas unless the path itself is in quotes.
#[cfg(windows)]
fn start(path: &Path) -> io::Result<Child> {
    use std::os::windows::process::CommandExt;
    let select = if path.is_file() { "/select," } else { "" };
    Command::new("explorer").raw_arg(format!("{select}\"{}\"", path.display())).spawn()
}

/// Asks the desktop to start its file manager. Started by us it would inherit the guard, and
/// everything opened from it would be without internet. `xdg-open` is for desktops that do not
/// know the question.
#[cfg(not(any(target_os = "macos", windows)))]
fn start(path: &Path) -> io::Result<Child> {
    const ASK: &str = r#"dbus-send --session --print-reply --reply-timeout=5000 \
        --dest=org.freedesktop.FileManager1 /org/freedesktop/FileManager1 \
        "org.freedesktop.FileManager1.$1" "array:string:$2" string: >/dev/null 2>&1 || exec xdg-open "$3""#;
    let folder = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    let question = if path.is_dir() { "ShowFolders" } else { "ShowItems" };
    Command::new("sh").args(["-c", ASK, "sh", question, &address(path)]).arg(folder).spawn()
}

/// The path as a `file:` address. Commas are written as numbers too: `dbus-send` splits at them.
#[cfg(not(any(target_os = "macos", windows)))]
fn address(path: &Path) -> String {
    use std::{fmt::Write, os::unix::ffi::OsStrExt};
    let mut address = String::from("file://");
    for &byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            address.push(byte.into());
        } else {
            _ = write!(address, "%{byte:02X}");
        }
    }
    address
}

/// The folder the author knows as "Documents", if the system names one.
///
/// macOS shows its folder in her language, but the name on the disk is always the same.
#[cfg(target_os = "macos")]
pub fn documents(_home: &Path) -> Option<PathBuf> {
    None
}

/// With the backup of OneDrive it is not in the folder of the user.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn documents(_home: &Path) -> Option<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt, ptr};
    use windows_sys::Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{FOLDERID_Documents, KF_FLAG_DONT_VERIFY, SHGetKnownFolderPath},
    };
    let mut text = ptr::null_mut();
    // To verify the folder could take long if it is on another computer.
    let flags = KF_FLAG_DONT_VERIFY as u32;
    // SAFETY: as documented, `text` is null or ends with a zero, and is ours to free in any case.
    let path = unsafe {
        let result = SHGetKnownFolderPath(&FOLDERID_Documents, flags, ptr::null_mut(), &mut text);
        let path = (result >= 0 && !text.is_null()).then(|| {
            let length = (0..).take_while(|&i| *text.add(i) != 0).count();
            PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(text, length)))
        });
        CoTaskMemFree(text.cast());
        path
    };
    path.filter(|p| p.is_absolute())
}

/// Desktops name it in the language of the author, "Belgeler" or "Dokumente", and write that down.
#[cfg(not(any(target_os = "macos", windows)))]
pub fn documents(home: &Path) -> Option<PathBuf> {
    let settings = crate::prefs::folder_of("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
    named_documents(&std::fs::read_to_string(settings.join("user-dirs.dirs")).ok()?, home)
}

/// Reads `XDG_DOCUMENTS_DIR="$HOME/Belgeler"`. The file is made for a shell, where the last line
/// counts and a backslash stands before special signs.
#[cfg(not(any(target_os = "macos", windows)))]
fn named_documents(settings: &str, home: &Path) -> Option<PathBuf> {
    let named = settings.lines().filter_map(|l| l.trim().strip_prefix("XDG_DOCUMENTS_DIR=")).next_back()?;
    let named = named.strip_prefix('"')?.strip_suffix('"')?;
    let (in_home, rest) = match named.strip_prefix("$HOME") {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => (true, rest.trim_start_matches('/')),
        _ => (false, named),
    };
    let mut signs = rest.chars();
    let path: String =
        std::iter::from_fn(|| signs.next().and_then(|c| if c == '\\' { signs.next() } else { Some(c) }))
            .collect();
    let path = if in_home { home.join(path) } else { path.into() };
    path.is_absolute().then_some(path)
}

#[cfg(all(test, not(any(target_os = "macos", windows))))]
mod tests {
    use super::*;

    #[test]
    fn documents_have_the_name_the_desktop_gives_them() {
        let home = Path::new("/home/ışıl");
        let named = |settings: &str| named_documents(settings, home);
        let turkish = "# This file is written by xdg-user-dirs-update\n\
            XDG_DESKTOP_DIR=\"$HOME/Masaüstü\"\nXDG_DOCUMENTS_DIR=\"$HOME/Belgeler\"\n";
        assert_eq!(named(turkish), Some(home.join("Belgeler")));
        for (written, path) in [
            ("$HOME/Meine Dokumente/", "/home/ışıl/Meine Dokumente"),
            ("/data/Dokumente", "/data/Dokumente"),
            (r#"$HOME/5\$ \"x\" \\"#, r#"/home/ışıl/5$ "x" \"#),
            // So it says that there is no folder of its own.
            ("$HOME/", "/home/ışıl"),
            ("$HOME", "/home/ışıl"),
        ] {
            let line = format!("XDG_DOCUMENTS_DIR=\"/old\"\n  XDG_DOCUMENTS_DIR=\"{written}\"");
            assert_eq!(named(&line), Some(path.into()), "{written}");
        }
        for nothing in [
            "",
            "XDG_MUSIC_DIR=\"$HOME/Müzik\"",
            "#XDG_DOCUMENTS_DIR=\"/a\"",
            "XDG_DOCUMENTS_DIR=",
            "XDG_DOCUMENTS_DIR=\"",
            "XDG_DOCUMENTS_DIR=\"Belgeler\"",
            "XDG_DOCUMENTS_DIR=\"$HOMELAND/a\"",
        ] {
            assert_eq!(named(nothing), None, "{nothing}");
        }
    }

    #[test]
    fn a_path_becomes_one_address() {
        assert_eq!(address(Path::new("/home/a/Kış, 1.docx")), "file:///home/a/K%C4%B1%C5%9F%2C%201.docx");
    }
}
