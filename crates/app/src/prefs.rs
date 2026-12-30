//! Settings of the app on this computer. Nothing about the content of books is stored here.

use crate::theme::ThemeKind;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: ThemeKind,
    pub scale: f32,
    pub author: String,
    pub recent: Vec<PathBuf>,
    pub editor: EditorPrefs,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EditorPrefs {
    /// Serif or sans.
    pub serif: bool,
    pub size: f32,
    pub line_height: f32,
    /// Width of the text column in points.
    pub width: f32,
    /// First-line indent like a book; otherwise space between paragraphs.
    pub indent: bool,
    pub justify: bool,
    /// Keeps the line being written in the middle of the window.
    pub typewriter: bool,
    pub spelling: bool,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemeKind::default(),
            scale: 1.0,
            author: String::new(),
            recent: vec![],
            editor: EditorPrefs::default(),
        }
    }
}
impl Default for EditorPrefs {
    fn default() -> Self {
        Self {
            serif: true,
            size: 18.0,
            line_height: 1.65,
            width: 660.0,
            indent: true,
            justify: false,
            typewriter: false,
            spelling: true,
        }
    }
}

/// The folder for settings and backups on this system.
pub fn data_dir() -> PathBuf {
    let var = |name| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    if let Some(dir) = var("STORYLOOM_DATA") {
        return dir;
    }
    let home = var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_else(std::env::temp_dir);
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/StoryLoom")
    } else if cfg!(windows) {
        var("APPDATA").unwrap_or(home).join("StoryLoom")
    } else {
        var("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share")).join("storyloom")
    }
}

impl Prefs {
    /// Falls back to the defaults if there are none or they cannot be read.
    pub fn load() -> Self {
        let text = fs::read_to_string(data_dir().join("settings.json")).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }
    pub fn save(&self) -> std::io::Result<()> {
        let dir = data_dir();
        fs::create_dir_all(&dir)?;
        let tmp = dir.join("settings.json.new");
        fs::write(&tmp, serde_json::to_string_pretty(self).expect("settings are plain data"))?;
        fs::rename(tmp, dir.join("settings.json"))
    }
    pub fn opened(&mut self, path: PathBuf) {
        self.recent.retain(|p| *p != path);
        self.recent.insert(0, path);
        self.recent.truncate(12);
    }
}
