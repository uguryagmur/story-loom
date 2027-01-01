//! Settings of the app on this computer. Nothing about the content of books is stored here.

use crate::{cx::View, folder, theme::ThemeKind};
use loom_core::{Language, NodeId, lang};
use serde::{Deserialize, Deserializer, Serialize};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, Write},
    ops::RangeInclusive,
    path::{Path, PathBuf},
};

const FILE: &str = "settings.json";
/// How many books the list keeps.
const RECENT: usize = 24;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: ThemeKind,
    pub scale: f32,
    pub author: String,
    /// Of the menus. The program fills it at the first start; see [`Prefs::interface_language`].
    pub interface: Option<Language>,
    /// Of the last new book.
    pub language: Language,
    pub recent: Vec<Recent>,
    pub editor: EditorPrefs,
    pub loom: LoomPrefs,
    /// Size of the window in points, without the interface size.
    pub window: Option<[f32; 2]>,
    pub maximized: bool,
}
/// What the first screen shows of a book, and where the author was in it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Recent {
    pub path: PathBuf,
    /// Names the folder with the backups, also when the file itself is gone.
    pub uid: String,
    /// Title, author and words stay empty for a book with a password.
    pub title: String,
    pub author: String,
    pub words: usize,
    /// `words` are characters, as authors count in Chinese and Japanese.
    pub characters: bool,
    /// The colours of the books of a series, in order; empty for a single book.
    pub colors: Vec<loom_core::Rgb>,
    /// `2027-01-31T18:20`
    pub opened: String,
    pub locked: bool,
    /// The last changes did not get into the file; they are among the earlier versions.
    pub rescued: bool,
    pub view: View,
    pub node: Option<NodeId>,
}
impl Recent {
    /// The title, or the name of the file if there is none or it is a secret.
    pub fn name(&self) -> String {
        if self.title.is_empty() { file_name(&self.path) } else { self.title.clone() }
    }
}
/// The name of a book file as the author knows it, without the ending.
pub fn file_name(path: &Path) -> String {
    lang::stem(path)
}
/// Whether both lead to one file: macOS spells the letters of a path in two ways.
fn same(a: &Path, b: &Path) -> bool {
    a == b
        || cfg!(target_os = "macos")
            && lang::composed(&a.to_string_lossy()) == lang::composed(&b.to_string_lossy())
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EditorPrefs {
    /// Serif or sans.
    pub serif: bool,
    pub size: f32,
    /// How large the page is looked at; 1 is the size above. Only for the eye: books and exports do
    /// not know it. See [`EditorPrefs::scale`].
    #[serde(deserialize_with = "zoom")]
    pub zoom: f32,
    pub line_height: f32,
    /// Width of the text column in points.
    pub width: f32,
    /// First-line indent like a book; otherwise space between paragraphs.
    pub indent: bool,
    pub justify: bool,
    /// Keeps the line being written in the middle of the window.
    pub typewriter: bool,
    pub spelling: bool,
    /// Puts characters and places into a scene while it is written.
    pub fill_in: bool,
}
/// The smallest and the largest page.
pub const ZOOM: RangeInclusive<f32> = 0.5..=3.0;

/// Whatever stands in the file, the page can be read, and the other settings are kept.
fn zoom<'de, D: Deserializer<'de>>(file: D) -> Result<f32, D::Error> {
    let zoom = serde_json::Value::deserialize(file)?.as_f64().unwrap_or(1.0);
    Ok(possible(zoom as f32))
}
fn possible(zoom: f32) -> f32 {
    if zoom.is_finite() { zoom.clamp(*ZOOM.start(), *ZOOM.end()) } else { 1.0 }
}
impl EditorPrefs {
    /// The zoom in whole percents. The wheel goes in smaller steps, but letters of ever new sizes
    /// would fill the memory of the graphics card.
    pub fn percent(&self) -> usize {
        (possible(self.zoom) * 100.0).round() as usize
    }
    /// How many times as large as usual the page is.
    pub fn scale(&self) -> f32 {
        self.percent() as f32 / 100.0
    }
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = possible(zoom);
    }
    /// Whether the page can become larger or smaller still.
    pub fn can_step(&self, larger: bool) -> bool {
        self.scale() != if larger { *ZOOM.end() } else { *ZOOM.start() }
    }
    /// To the next ten percent.
    pub fn step_zoom(&mut self, larger: bool) {
        let now = self.percent();
        let to = if larger { now / 10 + 1 } else { now.div_ceil(10) - 1 };
        self.set_zoom(to as f32 / 10.0);
    }
}
/// How the author likes the loom, for all projects.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LoomPrefs {
    /// Layers that are switched off, by their id. Here and below, ids that no layer has any more
    /// do no harm.
    pub hidden: BTreeSet<String>,
    /// Layers that are folded to one line.
    pub folded: BTreeSet<String>,
    /// The layers from top to bottom, once one of them was moved.
    pub order: Vec<String>,
    /// Layers that show everything and not only what is largest.
    pub all: BTreeSet<String>,
    /// Characters have rows instead of being woven.
    pub rows: bool,
    /// What the colours of the rhythm stand for, by its id. Empty until she chooses.
    pub rhythm: String,
    /// Long scenes are drawn wider.
    pub by_length: bool,
}
impl LoomPrefs {
    /// Whether a layer shows everything from now on.
    pub fn set_all(&mut self, layer: &str, all: bool) {
        if all {
            self.all.insert(layer.to_owned());
        } else {
            self.all.remove(layer);
        }
    }
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemeKind::default(),
            scale: 1.0,
            author: String::new(),
            interface: None,
            language: Language::default(),
            recent: vec![],
            editor: EditorPrefs::default(),
            loom: LoomPrefs::default(),
            window: None,
            maximized: false,
        }
    }
}
impl Default for EditorPrefs {
    fn default() -> Self {
        Self {
            serif: true,
            size: 18.0,
            zoom: 1.0,
            line_height: 1.65,
            width: 660.0,
            indent: true,
            justify: false,
            typewriter: false,
            spelling: true,
            fill_in: true,
        }
    }
}

pub(crate) fn folder_of(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute())
}
fn home() -> PathBuf {
    folder_of(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_else(std::env::temp_dir)
}

/// The folder for settings and backups on this system.
pub fn data_dir() -> PathBuf {
    if let Some(dir) = folder_of("STORYLOOM_DATA") {
        return dir;
    }
    if cfg!(target_os = "macos") {
        home().join("Library/Application Support/StoryLoom")
    } else if cfg!(windows) {
        folder_of("APPDATA").unwrap_or_else(home).join("StoryLoom")
    } else {
        folder_of("XDG_DATA_HOME").unwrap_or_else(|| home().join(".local/share")).join("storyloom")
    }
}
/// Where new books go unless the author chooses another folder.
pub fn books_dir() -> PathBuf {
    folder::documents(&home()).unwrap_or_else(|| home().join("Documents")).join("StoryLoom")
}

impl Prefs {
    /// Falls back to the defaults if there are none or they cannot be read.
    pub fn load(dir: &Path) -> Self {
        let Ok(text) = fs::read_to_string(dir.join(FILE)) else { return Self::default() };
        serde_json::from_str(&text).unwrap_or_else(|_| {
            // The next save would replace them for good.
            _ = fs::rename(dir.join(FILE), dir.join("settings damaged.json"));
            Self::default()
        })
    }
    /// `before` are the settings as this program has last read or written them. Books that another
    /// StoryLoom has added to the list since then, or knows better, stay.
    pub fn save(&self, dir: &Path, before: &Self) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        // One at a time; the system releases it when the file is closed.
        let alone = File::create(dir.join("settings.lock"))?;
        _ = alone.lock();
        let there =
            fs::read_to_string(dir.join(FILE)).ok().and_then(|s| serde_json::from_str::<Self>(&s).ok());
        let mut all = self.clone();
        if let Some(there) = there.filter(|t| t.recent != before.recent) {
            all.recent = merged(&self.recent, &before.recent, there.recent);
        }
        let new = dir.join("settings.json.new");
        let mut file = File::create(&new)?;
        file.write_all(&serde_json::to_vec_pretty(&all)?)?;
        file.sync_all()?;
        fs::rename(new, dir.join(FILE))
    }

    /// The language of the menus.
    pub fn interface_language(&self) -> Language {
        self.interface.unwrap_or(Language::EnglishUs)
    }

    pub fn recent(&self, path: &Path) -> Option<&Recent> {
        self.recent.iter().find(|r| same(&r.path, path))
    }
    pub fn recent_mut(&mut self, path: &Path) -> Option<&mut Recent> {
        self.recent.iter_mut().find(|r| same(&r.path, path))
    }
    /// Puts a book at the top of the list. What is known about it stays.
    pub fn opened(&mut self, path: &Path, now: String) {
        let known = self.recent.iter().position(|r| same(&r.path, path)).map(|i| self.recent.remove(i));
        let recent = Recent { path: path.into(), opened: now, ..known.unwrap_or_default() };
        self.recent.insert(0, recent);
        self.recent.truncate(RECENT);
    }
}

/// The list of this program with what another one has changed in it, the last opened book first.
fn merged(mine: &[Recent], before: &[Recent], theirs: Vec<Recent>) -> Vec<Recent> {
    let find = |list: &[Recent], path: &Path| list.iter().find(|r| same(&r.path, path)).cloned();
    let mut all: Vec<Recent> = mine
        .iter()
        .filter_map(|r| {
            let changed_here = find(before, &r.path).as_ref() != Some(r);
            if changed_here { Some(r.clone()) } else { find(&theirs, &r.path) }
        })
        .collect();
    let added = |r: &Recent| find(mine, &r.path).is_none() && find(before, &r.path).is_none();
    all.extend(theirs.iter().filter(|r| added(r)).cloned());
    all.sort_by(|a, b| b.opened.cmp(&a.opened));
    all.truncate(RECENT);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_come_back_and_damaged_ones_are_kept_aside() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("new folder");
        assert_eq!(Prefs::load(&data), Prefs::default());
        let interface = Some(Language::Turkish);
        let mut prefs = Prefs { author: "Işıl".into(), scale: 1.2, interface, ..Prefs::default() };
        prefs.opened(Path::new("/books/Kış.loom"), "2027-01-31T18:20".into());
        prefs.save(&data, &Prefs::default()).unwrap();
        assert_eq!(Prefs::load(&data), prefs);
        fs::write(data.join(FILE), "{ \"author\": ").unwrap();
        assert_eq!(Prefs::load(&data), Prefs::default());
        assert!(data.join("settings damaged.json").exists());
    }

    #[test]
    fn a_broken_zoom_is_corrected_and_nothing_else_is_lost() {
        let dir = tempfile::tempdir().unwrap();
        for (written, read) in [
            ("1.8", 1.8),
            ("0", 0.5),
            ("-4", 0.5),
            ("1e300", 1.0),
            ("99", 3.0),
            ("null", 1.0),
            ("\"big\"", 1.0),
        ] {
            let file = format!(r#"{{ "author": "Işıl", "editor": {{ "size": 20, "zoom": {written} }} }}"#);
            fs::write(dir.path().join(FILE), file).unwrap();
            let prefs = Prefs::load(dir.path());
            assert_eq!((prefs.editor.zoom, prefs.editor.size), (read, 20.0), "{written}");
            assert_eq!(prefs.author, "Işıl");
        }
        let old: EditorPrefs = serde_json::from_str(r#"{ "size": 20 }"#).unwrap();
        assert_eq!(old.percent(), 100, "a file from before there was a zoom");
    }

    #[test]
    fn steps_of_the_zoom_end_at_whole_tens() {
        let mut p = EditorPrefs::default();
        let mut step = |from: f32, larger| {
            p.set_zoom(from);
            p.step_zoom(larger);
            p.percent()
        };
        assert_eq!([step(1.0, true), step(1.0, false)], [110, 90]);
        assert_eq!([step(1.034, true), step(1.034, false)], [110, 100]);
        assert_eq!([step(3.0, true), step(0.5, false)], [300, 50]);
    }

    #[test]
    fn two_programs_keep_the_books_of_each_other() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path();
        let mut start = Prefs::default();
        for (name, when) in [("a", "2027-01-01T10:00"), ("b", "2027-01-02T10:00"), ("c", "2027-01-03T10:00")]
        {
            start.opened(Path::new(name), when.into());
            start.recent_mut(Path::new(name)).unwrap().title = format!("title of {name}");
        }
        start.save(data, &Prefs::default()).unwrap();
        let (mut one, mut two) = (start.clone(), start.clone());
        // One opens a book, forgets another and learns that the third is a secret now.
        one.opened(Path::new("new"), "2027-01-04T10:00".into());
        one.recent.retain(|r| r.path != Path::new("a"));
        one.recent_mut(Path::new("b")).unwrap().title.clear();
        one.save(data, &start).unwrap();
        two.opened(Path::new("c"), "2027-01-05T10:00".into());
        two.save(data, &start).unwrap();
        let shown = || Prefs::load(data).recent.iter().map(Recent::name).collect::<Vec<_>>();
        assert_eq!(shown(), ["title of c", "new", "b"]);
        // What this program forgets is gone, although the other one had it.
        let before = two.clone();
        two.recent.retain(|r| r.path != Path::new("c"));
        two.save(data, &before).unwrap();
        assert_eq!(shown(), ["new", "b"]);
    }

    #[test]
    fn two_programs_never_write_half_a_file() {
        let dir = tempfile::tempdir().unwrap();
        std::thread::scope(|scope| {
            for author in ["a", "b", "c", "d"] {
                let prefs = Prefs { author: author.repeat(20_000), ..Prefs::default() };
                let dir = dir.path();
                scope.spawn(move || {
                    for _ in 0..20 {
                        prefs.save(dir, &prefs).unwrap();
                        assert_eq!(Prefs::load(dir).author.len(), 20_000);
                    }
                });
            }
        });
        assert!(!dir.path().join("settings damaged.json").exists());
    }

    #[test]
    fn settings_of_another_version_of_the_loom_are_read() {
        let old: Prefs =
            serde_json::from_str(r#"{ "loom": { "hidden": ["notes"], "by_length": true } }"#).unwrap();
        assert_eq!((old.interface, old.interface_language()), (None, Language::EnglishUs));
        assert!(old.loom.by_length && old.loom.hidden.contains("notes") && old.loom.order.is_empty());
        let new =
            r#"{ "loom": { "order": ["weather"], "folded": ["weather"], "rhythm": "moon", "sky": 3 } }"#;
        let new: Prefs = serde_json::from_str(new).unwrap();
        assert_eq!((new.loom.order, new.loom.rhythm), (vec!["weather".to_owned()], "moon".to_owned()));
    }

    #[test]
    fn the_last_opened_book_comes_first_and_keeps_what_is_known() {
        let mut prefs = Prefs::default();
        for name in ["a", "b", "a"] {
            prefs.opened(Path::new(name), format!("opened {name}"));
            prefs.recent_mut(Path::new(name)).unwrap().words += 1;
        }
        let seen: Vec<_> = prefs.recent.iter().map(|r| (r.name(), r.words)).collect();
        assert_eq!(seen, [("a".into(), 2), ("b".into(), 1)]);
        (0..99).for_each(|i| prefs.opened(Path::new(&i.to_string()), String::new()));
        assert_eq!(prefs.recent.len(), 24);
    }
}
