//! Finding the dictionaries that lie beside the program.

use crate::{Place, Speller, place};
use loom_core::Language;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

const FOLDER: &str = "dictionaries";

/// The first of these folders that exists. `variable` gives those of the system.
fn folder(program: Option<&Path>, variable: impl Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    let beside = program.and_then(Path::parent);
    let above = beside.and_then(Path::parent);
    let data = variable("XDG_DATA_HOME").or(variable("HOME").map(|home| home.join(".local/share")));
    let shared = Path::new("storyloom").join(FOLDER);
    let folders = [
        // Cargo sets this for the programs it starts, so that nothing has to be installed.
        variable("CARGO_MANIFEST_DIR").map(|package| package.join("../../assets").join(FOLDER)),
        cfg!(target_os = "macos").then(|| above.map(|a| a.join("Resources").join(FOLDER))).flatten(),
        cfg!(windows).then(|| beside.map(|b| b.join(FOLDER))).flatten(),
        cfg!(target_os = "linux").then(|| above.map(|a| a.join("share").join(&shared))).flatten(),
        // install.sh follows this variable.
        cfg!(target_os = "linux").then(|| data.map(|d| d.join(&shared))).flatten(),
    ];
    folders.into_iter().flatten().find(|folder| folder.is_dir())
}

impl Speller {
    /// With the dictionary, wherever that is. If its file is missing or damaged, it marks nothing.
    /// Reads and unpacks a file: not for the thread that draws.
    pub fn open(lang: Language) -> Self {
        let Place::File(name) = place(lang) else { return Self::new(lang) };
        let program = env::current_exe().ok();
        let folder = folder(program.as_deref(), |name| env::var_os(name).map(PathBuf::from));
        let file = folder.and_then(|folder| fs::read(folder.join(name)).ok());
        // No file reads like an empty one.
        Self::read(lang, &file.unwrap_or_default())
    }
}

/// One line for each dictionary file, for the tests of the packages: `de ready` or `de broken`.
pub fn survey() -> String {
    let with_file = Language::ALL.into_iter().filter(|&lang| matches!(place(lang), Place::File(_)));
    with_file
        .map(|lang| {
            let state = if Speller::open(lang).is_ready() { "ready" } else { "broken" };
            format!("{} {state}\n", lang.code())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionaries_are_found_beside_the_program() {
        let root = env::temp_dir().join(format!("storyloom-spell-{}", std::process::id()));
        let program = root.join("bin/storyloom");
        let there = if cfg!(target_os = "macos") {
            "Resources/dictionaries"
        } else if cfg!(windows) {
            "bin/dictionaries"
        } else {
            "share/storyloom/dictionaries"
        };
        assert_eq!(folder(Some(&program), |_| None), None);
        fs::create_dir_all(root.join(there)).unwrap();
        assert_eq!(folder(Some(&program), |_| None), Some(root.join(there)));
        let nowhere = |name: &str| (name == "HOME").then(|| root.join("nobody"));
        assert_eq!(folder(None, nowhere), None);
        #[cfg(target_os = "linux")]
        {
            let moved = |name: &str| (name == "XDG_DATA_HOME").then(|| root.join("share"));
            assert_eq!(folder(None, moved), Some(root.join(there)), "where install.sh puts them");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn every_language_opens() {
        assert_eq!(survey().lines().count(), 20);
        assert!(!survey().contains("broken"), "{}", survey());
        assert!(Speller::open(Language::German).check("Haustür"));
        assert!(!Speller::open(Language::German).check("Haustühr"));
        assert!(Speller::open(Language::Turkish).is_ready() && !Speller::open(Language::Japanese).is_ready());
    }
}
