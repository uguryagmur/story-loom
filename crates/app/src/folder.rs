//! Shows a file in the file manager of the system.

use std::{
    io,
    path::Path,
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

#[cfg(all(test, not(any(target_os = "macos", windows))))]
mod tests {
    use super::*;

    #[test]
    fn a_path_becomes_one_address() {
        assert_eq!(address(Path::new("/home/a/Kış, 1.docx")), "file:///home/a/K%C4%B1%C5%9F%2C%201.docx");
    }
}
