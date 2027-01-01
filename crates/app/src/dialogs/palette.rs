//! Go anywhere and do anything by typing a few letters.

use crate::app::keys::{ZOOM_IN, ZOOM_OUT};
use crate::tree::{self, Titled, titles};
use crate::{
    cx::{Command, Cx, View},
    editor::{self, NOTE_KEY, SIGN, place::ask, remarks},
    i18n::{fill, tr},
    icons, playback,
    theme::ThemeKind,
    views::{
        publish::books::{Shelved, shelf, spine},
        write::{changes, comments},
    },
    widgets::{self, line, paint_line, text},
};
use eframe::egui::*;
use loom_core::{Language, NodeId, NodeKind, SheetId, SheetKind, lang};

const HEIGHT: f32 = 38.0;
/// How many actions are remembered.
const RECENT: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Go(View),
    Add(NodeKind),
    AddCharacter,
    Find,
    Import,
    BringIn,
    Changes,
    AcceptAll,
    Names,
    Snapshots,
    Settings,
    Password,
    Theme(ThemeKind),
    Focus,
    /// The text larger or smaller, or as large as usual.
    Zoom(Option<bool>),
    Footnote,
    Table,
    NextRemark,
    PreviousRemark,
    KeepScene,
    KeepBook,
    Undo,
    Redo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Do(Action),
    Node(NodeId),
    Sheet(SheetId),
}

struct Entry {
    icon: &'static str,
    name: String,
    /// Where it is or what it is, on the right.
    detail: String,
    shortcut: Option<KeyboardShortcut>,
    target: Target,
    /// The book of the series it is in, or is.
    book: Option<Shelved>,
    /// The name as [`plain`] writes it, and other words for it.
    plain: String,
    also: String,
}

#[derive(Default)]
pub struct Palette {
    query: String,
    /// Everything there is; the book does not change while the palette is open.
    entries: Vec<Entry>,
    /// Indices into `entries`, best first.
    shown: Vec<usize>,
    /// How many of them are actions used recently.
    recent: usize,
    at: usize,
    opened: bool,
}

impl Palette {
    pub fn ui(&mut self, ctx: &Context, cx: &mut Cx) -> bool {
        let first = !std::mem::replace(&mut self.opened, true);
        let used: Vec<Action> = ctx.data(|d| d.get_temp(Id::unique("recent actions"))).unwrap_or_default();
        if first {
            self.entries = entries(cx);
            self.search(cx.book.language, &used);
        }
        let height = (ctx.content_rect().height() * 0.6).clamp(200.0, 440.0);
        let picked =
            widgets::dialog(ctx, "palette", widgets::DIALOG, |ui| self.content(ui, cx, first, height, &used));
        let Some(Some(target)) = picked else { return picked.is_some() };
        if let Target::Do(action) = target {
            let mut used = used;
            used.retain(|a| *a != action);
            used.insert(0, action);
            used.truncate(RECENT);
            ctx.data_mut(|d| d.insert_temp(Id::unique("recent actions"), used));
        }
        run(ctx, cx, target);
        false
    }

    fn content(&mut self, ui: &mut Ui, cx: &Cx, first: bool, height: f32, used: &[Action]) -> Option<Target> {
        let t = cx.theme;
        let (up, down, enter) = ui.input_mut(|i| {
            let mut key = |k| i.count_and_consume_key(Modifiers::NONE, k);
            (key(Key::ArrowUp), key(Key::ArrowDown), key(Key::Enter))
        });
        let hint = tr("Find a scene, a character, a place or an action");
        let field = widgets::search(ui, &t, tr("Go to or do"), hint, &mut self.query);
        if first {
            field.request_focus();
        }
        if field.changed() {
            self.search(cx.book.language, used);
        }
        let last = self.shown.len().saturating_sub(1);
        self.at = (self.at + down).saturating_sub(up).min(last);
        let mut picked = (enter > 0).then(|| self.shown.get(self.at)).flatten().copied();

        if self.shown.is_empty() {
            let size = vec2(ui.available_width(), height);
            ui.allocate_ui(size, |ui| {
                ui.set_min_size(size);
                let body = tr("Try fewer letters. To look inside your text, use Find.");
                widgets::empty(ui, &t, icons::SEARCH, tr("Nothing by that name"), body, None);
            });
            return None;
        }
        let mut area =
            ScrollArea::vertical().auto_shrink(false).max_height(height).min_scrolled_height(height);
        if field.changed() {
            area = area.vertical_scroll_offset(0.0);
        }
        area.show_viewport(ui, |ui, view| {
            let all = ui.max_rect();
            ui.set_height(HEIGHT * self.shown.len() as f32);
            let place = |i: usize| {
                let min = all.min + vec2(0.0, HEIGHT * i as f32);
                Rect::from_min_size(min, vec2(all.width(), HEIGHT))
            };
            if up + down > 0 {
                ui.scroll_to_rect_animation(place(self.at), None, style::ScrollAnimation::none());
            }
            let from = (view.top() / HEIGHT).max(0.0) as usize;
            for i in from..self.shown.len().min(from + (view.height() / HEIGHT) as usize + 2) {
                let entry = &self.entries[self.shown[i]];
                let r = ui.interact(place(i), ui.scope_id().with(i), Sense::click());
                // Only a mouse that moves takes the choice from the arrow keys.
                if r.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
                    self.at = i;
                }
                self.row(ui, cx, place(i), entry, i);
                r.widget_info(|| WidgetInfo::selected(Role::ListItem, true, i == self.at, &entry.name));
                if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    picked = Some(self.shown[i]);
                }
            }
        });
        picked.map(|i| self.entries[i].target)
    }

    fn row(&self, ui: &Ui, cx: &Cx, rect: Rect, entry: &Entry, i: usize) {
        let (t, y) = (cx.theme, rect.center().y);
        let on = i == self.at;
        if on {
            ui.painter().rect_filled(rect.shrink2(vec2(0.0, 1.0)), 8.0, t.selection);
        }
        let color = if on { t.accent } else { t.muted };
        let at = pos2(rect.left() + 20.0, y);
        match (&entry.book, entry.icon) {
            (Some(book), icons::BOOK_UP) => {
                spine(ui, ui.painter(), &t, at.x - 8.5, y, book);
            }
            _ => {
                _ = ui.painter().text(
                    at,
                    Align2::CENTER_CENTER,
                    entry.icon,
                    FontId::proportional(15.5),
                    color,
                )
            }
        }
        let faint = if on { t.muted } else { t.faint };
        let mut right = rect.right() - 12.0;
        if let Some(s) = &entry.shortcut {
            let keys = line(ui, text(widgets::keys(ui.ctx(), s), 12.0, 500.0, faint), 120.0);
            right -= keys.size().x;
            paint_line(ui, right, y, keys);
            right -= 14.0;
        }
        if let Some(book) = entry.book.as_ref().filter(|_| entry.icon != icons::BOOK_UP) {
            right -= 17.0;
            spine(ui, ui.painter(), &t, right, y, book);
            right -= 8.0;
        }
        let detail = if i < self.recent { tr("Used recently") } else { &entry.detail };
        let detail = line(ui, text(detail, 12.0, 450.0, faint), rect.width() * 0.4);
        right -= detail.size().x;
        paint_line(ui, right, y, detail);
        let left = rect.left() + 42.0;
        let weight = if on { 600.0 } else { 500.0 };
        paint_line(ui, left, y, line(ui, text(&entry.name, 13.5, weight, t.text), right - 14.0 - left));
    }

    /// Without a query: the actions, the ones used last on top.
    fn search(&mut self, language: Language, used: &[Action]) {
        (self.at, self.recent) = (0, 0);
        let words = plain(&self.query);
        if words.trim().is_empty() {
            let place = |target| used.iter().position(|a| Target::Do(*a) == target).unwrap_or(RECENT);
            let actions = |i: &usize| matches!(self.entries[*i].target, Target::Do(_));
            self.shown = (0..self.entries.len()).filter(actions).collect();
            self.shown.sort_by_key(|i| place(self.entries[*i].target));
            let recent = |i: &&usize| place(self.entries[**i].target) < RECENT;
            self.recent = self.shown.iter().take_while(recent).count();
            return;
        }
        let rank = |(i, e): (usize, &Entry)| Some((rank(e, &words)?, i));
        let mut found: Vec<_> = self.entries.iter().enumerate().filter_map(rank).collect();
        found.sort_by(|a, b| {
            let (x, y) = (&self.entries[a.1].name, &self.entries[b.1].name);
            // Equally good ones by book, the books themselves first.
            let book = |i: usize| {
                let e = &self.entries[i];
                (e.book.is_none() || e.icon != icons::BOOK_UP, e.book.as_ref().map(|b| b.number))
            };
            a.0.cmp(&b.0)
                .then_with(|| book(a.1).cmp(&book(b.1)))
                .then_with(|| lang::compare(language, x, y))
                .then(a.1.cmp(&b.1))
        });
        self.shown = found.into_iter().map(|f| f.1).collect();
    }
}

// --- what can be found ---------------------------------------------------------------------

/// The title of a part, chapter or scene, and of the chapter it is in.
fn entries(cx: &Cx) -> Vec<Entry> {
    let mut out = actions(cx);
    let mut push = |icon, name: &str, detail: String, target, book: Option<&Shelved>| {
        out.push(Entry {
            book: book.cloned(),
            icon,
            name: name.into(),
            detail,
            shortcut: None,
            target,
            plain: plain(name),
            also: String::new(),
        });
    };
    let titles = titles(cx.book);
    let shelf = if cx.book.is_series() { shelf(cx.book) } else { vec![] };
    let mut book = None;
    for (_, id) in cx.book.outline() {
        book = shelf.iter().find(|b| b.id == id).or(book);
        let kind = cx.book.node(id).kind;
        let icon = match kind {
            NodeKind::Volume => icons::BOOK_UP,
            NodeKind::Part => icons::BOOKMARK,
            NodeKind::Chapter => icons::BOOK_OPEN,
            NodeKind::Scene => icons::FILE_TEXT,
        };
        let kind = tree::kind_name(kind);
        let Titled { name, up } = &titles[&id];
        // The book has its own sign.
        let above = !up.is_empty() && book.is_none_or(|b| b.name != *up);
        let detail =
            if above { fill("{kind} · {up}", &[("kind", &kind), ("up", &up)]) } else { kind.into() };
        push(icon, name, detail, Target::Node(id), book);
    }
    for (id, s) in &cx.book.sheets {
        let (icon, kind) = match s.kind {
            SheetKind::Character => (icons::USER, tr("Character##person in the story")),
            SheetKind::Place => (icons::MAP_PIN, tr("Place##in the story")),
            SheetKind::Note => (icons::STICKY_NOTE, tr("Note##on the story")),
        };
        let name = if s.name.trim().is_empty() { tr("Without a name") } else { &s.name };
        push(icon, name, kind.into(), Target::Sheet(*id), None);
    }
    out
}

fn actions(cx: &Cx) -> Vec<Entry> {
    use Action::*;
    let tracked = tr("accept word tracked##more words to find it by: changes and comments of an editor");
    let key = |key| Some(KeyboardShortcut::new(Modifiers::COMMAND, key));
    let shift = |key| Some(KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, key));
    let (undo, redo) = (cx.history.undo_label(), cx.history.redo_label());
    let mut all = vec![
        (
            Add(NodeKind::Scene),
            icons::FILE_PLUS,
            tr("New scene"),
            key(Key::N),
            tr("add##more words to find it by: New scene"),
        ),
        (
            Add(NodeKind::Chapter),
            icons::PLUS,
            tr("New chapter"),
            shift(Key::N),
            tr("add##more words to find it by: New scene"),
        ),
        (
            Add(NodeKind::Volume),
            icons::LIBRARY,
            tr("New book in this series"),
            None,
            tr("add volume##more words to find it by: New book in this series"),
        ),
        (
            AddCharacter,
            icons::USER_PLUS,
            tr("New character"),
            None,
            tr("add person##more words to find it by: New character"),
        ),
        (
            Find,
            icons::SEARCH,
            tr("Find and replace"),
            key(Key::F),
            tr("search##more words to find it by: Find and replace"),
        ),
        (
            Snapshots,
            icons::HISTORY,
            tr("Kept versions"),
            None,
            tr("snapshots compare restore##more words to find it by: Kept versions"),
        ),
        (
            Focus,
            icons::MAXIMIZE_2,
            tr("Focus mode"),
            None,
            tr("full screen##more words to find it by: Focus mode"),
        ),
        (
            Zoom(Some(true)),
            icons::ZOOM_IN,
            tr("Larger text"),
            Some(ZOOM_IN),
            tr("zoom page size##more words to find it by: Larger text"),
        ),
        (
            Zoom(Some(false)),
            icons::ZOOM_OUT,
            tr("Smaller text"),
            Some(ZOOM_OUT),
            tr("zoom page size##more words to find it by: Larger text"),
        ),
        (
            Zoom(None),
            icons::SEARCH,
            tr("Text in its usual size"),
            None,
            tr("zoom page size##more words to find it by: Larger text"),
        ),
        (
            Footnote,
            SIGN,
            tr("Footnote##button that adds one"),
            Some(NOTE_KEY),
            tr("add note##more words to find it by: Footnote"),
        ),
        (
            Table,
            icons::TABLE_2,
            tr("Table##button that adds one"),
            None,
            tr("add rows columns##more words to find it by: Table"),
        ),
        (Undo, icons::UNDO_2, tr("Undo"), key(Key::Z), ""),
        (Redo, icons::REDO_2, tr("Redo"), shift(Key::Z), ""),
        (Names, icons::WAND_SPARKLES, tr("Characters and places from the text…"), None, ""),
        (Import, icons::IMPORT, tr("Import…"), None, tr("word excel open##more words to find it by: Import")),
        (BringIn, icons::FILE_DOWN, tr("Bring in the changes of an editor…"), None, tracked),
        (Changes, icons::LIST, tr("Look at the changes of an editor"), None, tracked),
        (AcceptAll, icons::CHECK, tr("Accept all changes of an editor"), None, tracked),
        (
            Go(View::Publish),
            icons::BOOK_UP,
            tr("Publish and export"),
            None,
            tr("word pdf epub print##more words to find it by: Publish and export"),
        ),
        (
            Go(View::Write),
            icons::PEN_LINE,
            tr("Write##verb: a screen"),
            None,
            tr("editor text##more words to find it by: Write"),
        ),
        (
            Go(View::Loom),
            icons::SPOOL,
            tr("Loom"),
            None,
            tr("series books overview threads##more words to find it by: Loom"),
        ),
        (
            Go(View::Board),
            icons::LAYOUT_GRID,
            tr("Board##with cards"),
            None,
            tr("cards outline##more words to find it by: Board"),
        ),
        (
            Go(View::Timeline),
            icons::CHART_GANTT,
            tr("Timeline"),
            None,
            tr("plot##more words to find it by: Timeline"),
        ),
        (
            Go(View::World),
            icons::USERS,
            tr("World##of the story"),
            None,
            tr("characters places notes##more words to find it by: World"),
        ),
        (
            Go(View::Relations),
            icons::WAYPOINTS,
            tr("Relations##between characters"),
            None,
            tr("chart family##more words to find it by: Relations"),
        ),
        (Go(View::Map), icons::MAP, tr("Map"), None, tr("places##more words to find it by: Map")),
        (
            Go(View::Progress),
            icons::TARGET,
            tr("Progress"),
            None,
            tr("goals words statistics##more words to find it by: Progress"),
        ),
        (
            Theme(ThemeKind::Light),
            icons::SUN,
            tr("Light colours"),
            None,
            tr("theme##more words to find it by: Light colours"),
        ),
        (
            Theme(ThemeKind::Parchment),
            icons::SCROLL,
            tr("Parchment colours"),
            None,
            tr("theme##more words to find it by: Light colours"),
        ),
        (
            Theme(ThemeKind::Dark),
            icons::MOON,
            tr("Dark colours"),
            None,
            tr("theme night##more words to find it by: Dark colours"),
        ),
        (
            Settings,
            icons::SETTINGS,
            tr("Settings"),
            None,
            tr("font size language preferences##more words to find it by: Settings"),
        ),
        (
            Password,
            icons::LOCK,
            tr("Password…"),
            None,
            tr("lock protect##more words to find it by: Password"),
        ),
        (NextRemark, icons::CHEVRON_DOWN, tr("Next change or comment of an editor"), None, tracked),
        (PreviousRemark, icons::CHEVRON_UP, tr("Previous change or comment of an editor"), None, tracked),
        (KeepScene, icons::CHECK, tr("Keep all changes in this scene"), None, tracked),
        (KeepBook, icons::CHECK, tr("Keep all changes in the book"), None, tracked),
    ];
    let remarks = remarks::from_editors(cx.book);
    let changed = |scene: Option<NodeId>| {
        remarks.iter().any(|f| {
            remarks::is_change(cx.book, f.id) && scene.is_none_or(|s| remarks::scene_of(f.at) == Some(s))
        })
    };
    let waiting = changes::wait(cx.book);
    all.retain(|a| match a.0 {
        BringIn => cx.book.editorial.is_none(),
        Changes | AcceptAll => waiting,
        Undo => undo.is_some(),
        Redo => redo.is_some(),
        Go(view) => view != cx.nav.view,
        Theme(kind) => kind != cx.theme.kind,
        // Only a scene in front of her can get a footnote or a table.
        Footnote | Table => cx.nav.view == View::Write,
        Zoom(Some(larger)) => cx.nav.view == View::Write && cx.prefs.editor.can_step(larger),
        Zoom(None) => cx.nav.view == View::Write && cx.prefs.editor.percent() != 100,
        NextRemark | PreviousRemark => !remarks.is_empty(),
        KeepScene => cx.nav.node.is_some_and(|id| changed(Some(id))),
        KeepBook => changed(None),
        _ => true,
    });
    let entry = |(action, icon, name, shortcut, also): (Action, _, &str, _, &str)| Entry {
        icon,
        name: name.into(),
        detail: match action {
            Undo => undo.map(tr).unwrap_or_default().into(),
            Redo => redo.map(tr).unwrap_or_default().into(),
            Go(_) => tr("Go to##a screen").into(),
            _ => String::new(),
        },
        shortcut,
        target: Target::Do(action),
        book: None,
        plain: plain(name),
        also: plain(also),
    };
    all.into_iter().map(entry).collect()
}

/// Lower case without accents, so that "cagla" and "Çağla", "isil" and "IŞIL" are the same.
fn plain(s: &str) -> String {
    let letter = |c: char| match c {
        'ı' => 'i',
        'à'..='å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'č' => 'c',
        'è'..='ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
        'ğ' | 'ģ' => 'g',
        'ì'..='ï' | 'ī' | 'į' => 'i',
        'ł' => 'l',
        'ñ' | 'ń' | 'ň' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ő' => 'o',
        'ř' => 'r',
        'ş' | 'ś' | 'š' | 'ș' => 's',
        'ţ' | 'ț' | 'ť' => 't',
        'ù'..='ü' | 'ū' | 'ů' | 'ű' => 'u',
        'ý' | 'ÿ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        '’' => '\'',
        _ => c,
    };
    let accent = |c: &char| !('\u{300}'..='\u{36f}').contains(c);
    lang::lower(Language::EnglishUs, s).chars().filter(accent).map(letter).collect()
}

/// How well an entry fits, smaller is better: the whole name, its start, the start of a word,
/// the first letters of its words, somewhere inside, another word for it.
fn rank(e: &Entry, words: &str) -> Option<usize> {
    let wanted = words.trim();
    if e.plain == wanted {
        return Some(0);
    }
    if e.plain.starts_with(wanted) {
        return Some(1);
    }
    let name = || e.plain.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    let starts = |w: &str| name().any(|n| n.starts_with(w));
    if wanted.split_whitespace().all(starts) {
        return Some(2);
    }
    if wanted.chars().count() > 1 {
        let initials: String = name().filter_map(|w| w.chars().next()).collect();
        if initials.starts_with(wanted) {
            return Some(3);
        }
    }
    if wanted.split_whitespace().all(|w| e.plain.contains(w)) {
        return Some(4);
    }
    let also = |w: &str| starts(w) || e.also.split(' ').any(|a| a.starts_with(w));
    wanted.split_whitespace().all(also).then_some(5)
}

// --- doing it ------------------------------------------------------------------------------

fn run(ctx: &Context, cx: &mut Cx, target: Target) {
    let action = match target {
        Target::Node(id) if cx.book.get_volume(id).is_some() => return open_book(ctx, cx, id),
        Target::Node(id) => return cx.commands.push(Command::Write(id)),
        Target::Sheet(id) => return cx.commands.push(Command::OpenSheet(id)),
        Target::Do(action) => action,
    };
    match action {
        Action::Go(view) => cx.nav.view = view,
        Action::Add(kind) => add(cx, kind),
        Action::AddCharacter => {
            let id = cx.edit("add character", |b| b.add_sheet(SheetKind::Character, ""));
            cx.commands.push(Command::OpenSheet(id));
        }
        Action::Find => cx.commands.push(Command::Find),
        Action::Names => cx.commands.push(Command::Names),
        Action::Import => cx.commands.push(Command::Import),
        Action::BringIn => cx.commands.push(Command::BringIn(None)),
        Action::Changes => cx.commands.push(Command::Changes),
        Action::AcceptAll => changes::settle_all(cx, true),
        Action::Snapshots => cx.commands.push(Command::Snapshots(None)),
        Action::Settings => cx.commands.push(Command::Settings),
        Action::Password => cx.commands.push(Command::Password),
        Action::Theme(kind) => cx.prefs.theme = kind,
        Action::Footnote => ask(ctx, editor::Action::Footnote),
        Action::Table => ask(ctx, editor::Action::Table(3, 3)),
        Action::NextRemark => comments::go_on(ctx, cx, true),
        Action::PreviousRemark => comments::go_on(ctx, cx, false),
        Action::KeepScene => comments::keep_all(cx, cx.nav.node),
        Action::KeepBook => comments::keep_all(cx, None),
        Action::Focus => (cx.nav.focus, cx.nav.view) = (true, View::Write),
        Action::Zoom(Some(larger)) => cx.prefs.editor.step_zoom(larger),
        Action::Zoom(None) => cx.prefs.editor.set_zoom(1.0),
        Action::Undo => cx.commands.push(Command::Undo),
        Action::Redo => cx.commands.push(Command::Redo),
    }
}

/// Shows another book on the current screen if that is about one, otherwise opens it for writing.
fn open_book(ctx: &Context, cx: &mut Cx, volume: NodeId) {
    match cx.nav.view {
        View::Publish | View::Progress => cx.open_volume(volume),
        View::Timeline | View::Relations | View::Map => playback::limit(ctx, cx, Some(volume)),
        _ => cx.commands.push(Command::Write(volume)),
    }
}

/// Adds something after the selection and opens it.
fn add(cx: &mut Cx, kind: NodeKind) {
    if let Some((id, _)) = cx.add(cx.nav.node, kind) {
        cx.commands.push(Command::Write(id));
    }
}

#[cfg(test)]
mod tests;
