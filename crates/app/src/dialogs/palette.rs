//! Go anywhere and do anything by typing a few letters.

use crate::{
    cx::{Command, Cx, View},
    i18n::tr,
    icons,
    theme::ThemeKind,
    widgets::{self, line, paint_line, text},
};
use eframe::egui::*;
use loom_core::{Book, Language, NodeId, NodeKind, SheetId, SheetKind, lang};
use std::collections::HashMap;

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
    Snapshots,
    Settings,
    Password,
    Theme(ThemeKind),
    Focus,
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
    /// The name as [`plain`] writes it, and other words for it.
    plain: String,
    also: &'static str,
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
        let picked = widgets::dialog(ctx, "palette", 580.0, |ui| self.content(ui, cx, first, height, &used));
        let Some(Some(target)) = picked else { return picked.is_some() };
        if let Target::Do(action) = target {
            let mut used = used;
            used.retain(|a| *a != action);
            used.insert(0, action);
            used.truncate(RECENT);
            ctx.data_mut(|d| d.insert_temp(Id::unique("recent actions"), used));
        }
        run(cx, target);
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
        ui.painter().text(at, Align2::CENTER_CENTER, entry.icon, FontId::proportional(15.5), color);
        let faint = if on { t.muted } else { t.faint };
        let mut right = rect.right() - 12.0;
        if let Some(s) = &entry.shortcut {
            let keys = line(ui, text(ui.ctx().format_shortcut(s), 12.0, 500.0, faint), 120.0);
            right -= keys.size().x;
            paint_line(ui, right, y, keys);
            right -= 14.0;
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
            a.0.cmp(&b.0).then_with(|| lang::compare(language, x, y)).then(a.1.cmp(&b.1))
        });
        self.shown = found.into_iter().map(|f| f.1).collect();
    }
}

// --- what can be found ---------------------------------------------------------------------

/// The title of a part, chapter or scene, and of the chapter it is in.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Titled {
    /// The title, or what stands for it: "Chapter 3", "Untitled scene".
    pub name: String,
    /// The chapter around a scene; the part, if it is in none. Empty at the top.
    pub up: String,
}

/// The titles of everything in the manuscript, chapters numbered as the reader sees them.
pub(crate) fn titles(book: &Book) -> HashMap<NodeId, Titled> {
    let mut out = HashMap::new();
    let mut path: Vec<(bool, String)> = vec![];
    let (mut parts, mut chapters) = (0, 0);
    for (depth, id) in book.walk() {
        let n = book.node(id);
        path.truncate(depth);
        let hidden = n.exclude || path.last().is_some_and(|p| p.0);
        let number = |count: &mut usize, name, without: &str| {
            if hidden {
                return without.to_owned();
            }
            *count += 1;
            format!("{name} {count}")
        };
        let stands = match n.kind {
            NodeKind::Part => number(&mut parts, tr("Part"), tr("Untitled part")),
            NodeKind::Chapter if book.is_numbered(id) => {
                number(&mut chapters, tr("Chapter"), tr("Untitled chapter"))
            }
            NodeKind::Chapter => tr("Untitled chapter").into(),
            NodeKind::Scene => tr("Untitled scene").into(),
        };
        let name = if n.title.trim().is_empty() { stands } else { n.title.clone() };
        let up = path.last().map(|p| p.1.clone()).unwrap_or_default();
        path.push((hidden, name.clone()));
        out.insert(id, Titled { name, up });
    }
    out
}

fn entries(cx: &Cx) -> Vec<Entry> {
    let mut out = actions(cx);
    let mut push = |icon, name: &str, detail: String, target| {
        out.push(Entry {
            icon,
            name: name.into(),
            detail,
            shortcut: None,
            target,
            plain: plain(name),
            also: "",
        });
    };
    let titles = titles(cx.book);
    for (_, id) in cx.book.walk() {
        let (icon, kind) = match cx.book.node(id).kind {
            NodeKind::Part => (icons::BOOKMARK, tr("Part")),
            NodeKind::Chapter => (icons::BOOK_OPEN, tr("Chapter")),
            NodeKind::Scene => (icons::FILE_TEXT, tr("Scene")),
        };
        let Titled { name, up } = &titles[&id];
        let detail = if up.is_empty() { kind.into() } else { format!("{kind} · {up}") };
        push(icon, name, detail, Target::Node(id));
    }
    for (id, s) in &cx.book.sheets {
        let (icon, kind) = match s.kind {
            SheetKind::Character => (icons::USER, tr("Character")),
            SheetKind::Place => (icons::MAP_PIN, tr("Place")),
            SheetKind::Note => (icons::STICKY_NOTE, tr("Note")),
        };
        let name = if s.name.trim().is_empty() { tr("Without a name") } else { &s.name };
        push(icon, name, kind.into(), Target::Sheet(*id));
    }
    out
}

fn actions(cx: &Cx) -> Vec<Entry> {
    use Action::*;
    let key = |key| Some(KeyboardShortcut::new(Modifiers::COMMAND, key));
    let shift = |key| Some(KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, key));
    let (undo, redo) = (cx.history.undo_label(), cx.history.redo_label());
    let mut all = vec![
        (Add(NodeKind::Scene), icons::FILE_PLUS, tr("New scene"), key(Key::N), "add"),
        (Add(NodeKind::Chapter), icons::PLUS, tr("New chapter"), shift(Key::N), "add"),
        (AddCharacter, icons::USER_PLUS, tr("New character"), None, "add person"),
        (Find, icons::SEARCH, tr("Find and replace"), key(Key::F), "search"),
        (Snapshots, icons::HISTORY, tr("Kept versions"), None, "snapshots compare restore"),
        (Focus, icons::MAXIMIZE_2, tr("Focus mode"), None, "full screen"),
        (Undo, icons::UNDO_2, tr("Undo"), key(Key::Z), ""),
        (Redo, icons::REDO_2, tr("Redo"), shift(Key::Z), ""),
        (Import, icons::IMPORT, tr("Import…"), None, "word excel open"),
        (Go(View::Publish), icons::BOOK_UP, tr("Publish and export"), None, "word pdf epub print"),
        (Go(View::Write), icons::PEN_LINE, tr("Write"), None, "editor text"),
        (Go(View::Board), icons::LAYOUT_GRID, tr("Board"), None, "cards outline"),
        (Go(View::Timeline), icons::CHART_GANTT, tr("Timeline"), None, "plot"),
        (Go(View::World), icons::USERS, tr("World"), None, "characters places notes"),
        (Go(View::Relations), icons::WAYPOINTS, tr("Relations"), None, "chart family"),
        (Go(View::Map), icons::MAP, tr("Map"), None, "places"),
        (Go(View::Progress), icons::TARGET, tr("Progress"), None, "goals words statistics"),
        (Theme(ThemeKind::Light), icons::SUN, tr("Light colours"), None, "theme"),
        (Theme(ThemeKind::Parchment), icons::SCROLL, tr("Parchment colours"), None, "theme"),
        (Theme(ThemeKind::Dark), icons::MOON, tr("Dark colours"), None, "theme night"),
        (Settings, icons::SETTINGS, tr("Settings"), None, "font size preferences"),
        (Password, icons::LOCK, tr("Password…"), None, "lock protect"),
    ];
    all.retain(|a| match a.0 {
        Undo => undo.is_some(),
        Redo => redo.is_some(),
        Go(view) => view != cx.nav.view,
        Theme(kind) => kind != cx.theme.kind,
        _ => true,
    });
    let entry = |(action, icon, name, shortcut, also): (Action, _, &str, _, _)| Entry {
        icon,
        name: name.into(),
        detail: match action {
            Undo => undo.map(tr).unwrap_or_default().into(),
            Redo => redo.map(tr).unwrap_or_default().into(),
            Go(_) => tr("Go to").into(),
            _ => String::new(),
        },
        shortcut,
        target: Target::Do(action),
        plain: plain(name),
        also,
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

fn run(cx: &mut Cx, target: Target) {
    let action = match target {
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
        Action::Import => cx.commands.push(Command::Import),
        Action::Snapshots => cx.commands.push(Command::Snapshots(None)),
        Action::Settings => cx.commands.push(Command::Settings),
        Action::Password => cx.commands.push(Command::Password),
        Action::Theme(kind) => cx.prefs.theme = kind,
        Action::Focus => (cx.nav.focus, cx.nav.view) = (true, View::Write),
        Action::Undo => cx.commands.push(Command::Undo),
        Action::Redo => cx.commands.push(Command::Redo),
    }
}

/// Adds a chapter with a first scene, or a scene, after the selected one and opens it.
fn add(cx: &mut Cx, kind: NodeKind) {
    let (parent, index) = place(cx.book, cx.nav.node, kind);
    let label = if kind == NodeKind::Scene { "add scene" } else { "add chapter" };
    let new = cx.edit(label, |b| {
        let id = b.add_node(parent, index, kind, "").ok()?;
        if kind == NodeKind::Chapter {
            b.add_node(id, 0, NodeKind::Scene, "").ok()?;
        }
        Some(id)
    });
    if let Some(id) = new {
        cx.commands.push(Command::Write(id));
    }
}

/// Inside the selected part or chapter if it fits there, otherwise right after it.
fn place(book: &Book, selected: Option<NodeId>, kind: NodeKind) -> (Option<NodeId>, usize) {
    let last_chapter =
        |ids: &[NodeId]| ids.iter().rev().find(|c| book.node(**c).kind == NodeKind::Chapter).copied();
    let Some(mut at) = selected.filter(|id| book.is_live(*id)) else {
        let home = (kind == NodeKind::Scene).then(|| last_chapter(book.children(book.first()))).flatten();
        return (home, usize::MAX);
    };
    if book.node(at).kind < kind {
        let inner = (kind == NodeKind::Scene).then(|| last_chapter(&book.node(at).children)).flatten();
        return (inner.or(Some(at)), usize::MAX);
    }
    loop {
        match book.parent(at) {
            Some(up) if book.node(up).kind >= kind => at = up,
            up => {
                let index = book.children(up).iter().position(|c| *c == at);
                return (up, index.map_or(usize::MAX, |i| i + 1));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(names: &[&str], query: &str) -> Vec<String> {
        let entry = |(i, n): (usize, &&str)| Entry {
            icon: "",
            name: (*n).into(),
            detail: String::new(),
            shortcut: None,
            target: Target::Sheet(SheetId(i as u64)),
            plain: plain(n),
            also: "",
        };
        let entries = names.iter().enumerate().map(entry).collect();
        let mut p = Palette { query: query.into(), entries, ..Palette::default() };
        p.search(Language::Turkish, &[]);
        p.shown.iter().map(|i| p.entries[*i].name.clone()).collect()
    }

    #[test]
    fn accents_do_not_matter_in_either_direction() {
        let names = ["Çağla", "Cagla", "IŞIL", "Işıl", "İzmir", "Gül"];
        for query in ["cagla", "ÇAĞLA", "çağla", "c\u{327}ag\u{306}la"] {
            assert_eq!(found(&names, query), ["Cagla", "Çağla"], "{query}");
        }
        assert_eq!(found(&names, "isil").len(), 2);
        assert_eq!(found(&names, "ışıl").len(), 2);
        assert_eq!(found(&names, "izm"), ["İzmir"]);
        assert_eq!(found(&names, "ızmır"), ["İzmir"]);
    }

    #[test]
    fn the_best_match_comes_first() {
        let names = ["Akşam denizi", "Denizaltı", "Deniz", "Gece, deniz", "Bodeniz", "Kum"];
        let best = ["Deniz", "Denizaltı", "Akşam denizi", "Gece, deniz", "Bodeniz"];
        assert_eq!(found(&names, "deniz"), best);
        assert_eq!(found(&names, " gece  de "), ["Gece, deniz"]);
        assert_eq!(found(&names, "ad"), ["Akşam denizi"], "first letters");
        assert!(found(&names, "xyz").is_empty());
    }

    #[test]
    fn untitled_things_have_a_name() {
        let mut b = Book::new("", "", Language::Turkish);
        let (chapter, scene) = (b.children(b.first())[0], b.scenes()[0]);
        let part = b.add_node(b.first(), 1, NodeKind::Part, "Kış").unwrap();
        let hidden = b.add_node(part, 0, NodeKind::Chapter, " ").unwrap();
        b.node_mut(hidden).exclude = true;
        let last = b.add_node(part, 1, NodeKind::Chapter, "").unwrap();
        let t = titles(&b);
        let of = |id| (t[&id].name.as_str(), t[&id].up.as_str());
        assert_eq!(of(chapter), ("Chapter 1", ""));
        assert_eq!(of(scene), ("Untitled scene", "Chapter 1"));
        assert_eq!(of(hidden), ("Untitled chapter", "Kış"));
        assert_eq!(of(last), ("Chapter 2", "Kış"));
    }

    #[test]
    fn new_things_go_where_the_author_is() {
        let mut b = Book::new("", "", Language::Turkish);
        let (chapter, scene) = (b.children(b.first())[0], b.scenes()[0]);
        let part = b.add_node(b.first(), 1, NodeKind::Part, "").unwrap();
        assert_eq!(place(&b, Some(scene), NodeKind::Scene), (Some(chapter), 1));
        assert_eq!(place(&b, Some(scene), NodeKind::Chapter), (None, 1));
        assert_eq!(place(&b, Some(chapter), NodeKind::Scene), (Some(chapter), usize::MAX));
        assert_eq!(place(&b, Some(part), NodeKind::Chapter), (Some(part), usize::MAX));
        assert_eq!(place(&b, None, NodeKind::Scene), (Some(chapter), usize::MAX));
        assert_eq!(place(&Book::default(), None, NodeKind::Scene), (None, usize::MAX));
    }
}
