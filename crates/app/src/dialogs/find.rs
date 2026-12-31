//! Find and replace in the whole book: a panel on the right, so that the page stays visible.

use super::palette::{Titled, titles};
use crate::{
    cx::{Cx, View},
    editor::Editor,
    i18n::tr,
    icons,
    widgets::{self, number, text},
};
use eframe::egui::{text::LayoutJob, *};
use loom_core::{
    Book, Node, NodeId, Para, Pos, Sheet, SheetKind, Text, TextRef,
    find::{self, Query},
    lang,
};
use std::{collections::HashMap, ops::Range, sync::Arc};

/// Seconds without typing before the book is searched.
const PAUSE: f64 = 0.2;

#[derive(Default)]
pub struct Find {
    query: Query,
    /// Search notes and sheets, too.
    more: bool,
    with: String,
    replacing: bool,
    results: Results,
    /// The match the author went to last.
    at: Option<usize>,
    /// What `results` are for.
    searched: Option<(Query, bool, u64)>,
    typed: Option<f64>,
    opened: bool,
    query_field: Option<Id>,
    with_field: Option<Id>,
    /// The match to select again if the view moved the cursor when it changed scenes.
    going: Option<(TextRef, Range<Pos>)>,
    /// A field that keeps the keyboard for some frames although the editor asks for it.
    hold: Option<(Id, u8)>,
    /// Bring the current match into view in the list.
    reveal: bool,
    /// Asking before replacing everywhere.
    ask: bool,
}

// --- results -------------------------------------------------------------------------------

/// A text that was searched, in the version that was searched.
enum Source {
    Scene(NodeId, Arc<Node>),
    Notes(NodeId, Arc<Node>),
    /// All of a sheet as one text.
    Sheet(loom_core::SheetId, Arc<Sheet>, Text),
}
impl Source {
    fn at(&self) -> TextRef {
        match self {
            Self::Scene(id, _) => TextRef::Scene(*id),
            Self::Notes(id, _) => TextRef::Notes(*id),
            Self::Sheet(id, ..) => TextRef::Sheet(*id),
        }
    }
    fn text(&self) -> &Text {
        match self {
            Self::Scene(_, n) => &n.text,
            Self::Notes(_, n) => &n.notes,
            Self::Sheet(_, _, t) => t,
        }
    }
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Scene(_, a), Self::Scene(_, b)) | (Self::Notes(_, a), Self::Notes(_, b)) => {
                Arc::ptr_eq(a, b)
            }
            (Self::Sheet(_, a, _), Self::Sheet(_, b, _)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

struct Searched {
    source: Source,
    hits: Vec<Range<Pos>>,
    /// Number of matches in all texts before this one.
    before: usize,
}

enum Row {
    Group(String),
    /// Index into the texts, and the title.
    Text(usize, String),
    /// Index into the texts and into its matches.
    Hit(usize, usize),
}
impl Row {
    fn height(&self) -> f32 {
        match self {
            Row::Group(_) => 32.0,
            Row::Text(..) => 28.0,
            Row::Hit(..) => 44.0,
        }
    }
}

#[derive(Default)]
struct Results {
    /// Every text in reading order, also those without a match.
    texts: Vec<Searched>,
    count: usize,
    /// What the list shows, each with its distance from the top.
    rows: Vec<(f32, Row)>,
    height: f32,
}

/// Name, tagline, fields and notes of a sheet, one below the other.
fn whole_sheet(s: &Sheet) -> Text {
    let lines = [&s.name, &s.tagline].into_iter().map(Para::plain);
    let fields = s.fields.iter().map(|f| Para::plain(format!("{}: {}", f.name, f.value)));
    lines.chain(fields).map(Arc::new).chain(s.notes.paras().iter().cloned()).collect::<Vec<_>>().into()
}

fn sources(book: &Book, more: bool) -> Vec<Source> {
    let mut out = vec![];
    for (_, id) in book.walk() {
        let Some(n) = book.get(id) else { continue };
        if n.kind == loom_core::NodeKind::Scene {
            out.push(Source::Scene(id, n.clone()));
        }
        if more && !n.notes.is_empty() {
            out.push(Source::Notes(id, n.clone()));
        }
    }
    if more {
        let mut sheets: Vec<_> = book.sheets.iter().collect();
        sheets.sort_by(|a, b| {
            a.1.kind.cmp(&b.1.kind).then_with(|| lang::compare(book.language, &a.1.name, &b.1.name))
        });
        out.extend(sheets.into_iter().map(|(id, s)| Source::Sheet(*id, s.clone(), whole_sheet(s))));
    }
    out
}

impl Results {
    /// Searches the texts that changed; with a new query, `self` has to be empty.
    fn update(&mut self, book: &Book, query: &Query, more: bool) {
        let mut old: HashMap<TextRef, Searched> =
            std::mem::take(&mut self.texts).into_iter().map(|s| (s.source.at(), s)).collect();
        (self.count, self.height) = (0, 0.0);
        self.rows.clear();
        if query.text.is_empty() {
            return;
        }
        let titles = titles(book);
        let mut group = String::new();
        for source in sources(book, more) {
            let hits = match old.remove(&source.at()) {
                Some(s) if s.source.same(&source) => s.hits,
                _ => find::find(source.text(), query, book.language),
            };
            if !hits.is_empty() {
                let (up, title) = heading(&source, &titles);
                if up != group {
                    group.clone_from(&up);
                    self.push(Row::Group(up));
                }
                self.push(Row::Text(self.texts.len(), title));
                for i in 0..hits.len() {
                    self.push(Row::Hit(self.texts.len(), i));
                }
            }
            let before = self.count;
            self.count += hits.len();
            self.texts.push(Searched { source, hits, before });
        }
    }
    fn push(&mut self, row: Row) {
        let height = row.height();
        self.rows.push((self.height, row));
        self.height += height;
    }

    fn get(&self, i: usize) -> Option<(TextRef, Range<Pos>)> {
        let s = &self.texts[self.texts.partition_point(|s| s.before <= i).checked_sub(1)?];
        Some((s.source.at(), s.hits.get(i - s.before)?.clone()))
    }
    fn index_of(&self, at: TextRef, range: &Range<Pos>) -> Option<usize> {
        let s = self.texts.iter().find(|s| s.source.at() == at)?;
        Some(s.before + s.hits.binary_search_by(|h| h.start.cmp(&range.start)).ok()?)
    }
    /// The next match from a place on, or the last one before it. Goes round at the ends.
    fn from(&self, at: TextRef, range: &Range<Pos>, forward: bool) -> Option<usize> {
        let s = self.texts.iter().find(|s| s.source.at() == at)?;
        let pos = if forward { range.end } else { range.start };
        let i = s.before + s.hits.partition_point(|h| h.start < pos);
        self.around(if forward { i } else { i + self.count - 1 })
    }
    fn around(&self, i: usize) -> Option<usize> {
        (self.count > 0).then(|| i % self.count)
    }
    fn hits_in(&self, scene: NodeId) -> usize {
        self.texts.iter().find(|s| s.source.at() == TextRef::Scene(scene)).map_or(0, |s| s.hits.len())
    }
    /// The scenes with matches and the number of matches in them.
    fn in_scenes(&self) -> (Vec<NodeId>, usize) {
        let (mut scenes, mut hits) = (vec![], 0);
        for s in self.texts.iter().filter(|s| !s.hits.is_empty()) {
            if let Source::Scene(id, _) = s.source {
                scenes.push(id);
                hits += s.hits.len();
            }
        }
        (scenes, hits)
    }
}

/// The chapter or kind of sheet above a text in the list, and its own title.
fn heading(source: &Source, titles: &HashMap<NodeId, Titled>) -> (String, String) {
    match source {
        Source::Scene(id, _) => {
            titles.get(id).map_or_else(Default::default, |t| (t.up.clone(), t.name.clone()))
        }
        Source::Notes(id, _) => {
            let (up, name) = titles.get(id).map_or_else(Default::default, |t| (t.up.clone(), t.name.clone()));
            (up, format!("{}  {} · {name}", icons::STICKY_NOTE, tr("Notes")))
        }
        Source::Sheet(_, s, _) => {
            let (kind, icon) = match s.kind {
                SheetKind::Character => (tr("Characters"), icons::USER),
                SheetKind::Place => (tr("Places"), icons::MAP_PIN),
                SheetKind::Note => (tr("Notes"), icons::STICKY_NOTE),
            };
            let name = if s.name.is_empty() { tr("Without a name") } else { &s.name };
            (kind.into(), format!("{icon}  {name}"))
        }
    }
}

/// The words before a match, starting with a whole word, and the ones after it.
fn around(text: &str, hit: Range<usize>) -> (String, &str) {
    const BEFORE: usize = 26;
    const AFTER: usize = 120;
    let before = &text[..hit.start];
    let mut from = before.char_indices().rev().take(BEFORE).last().map_or(hit.start, |(i, _)| i);
    if from > 0 {
        from += before[from..].find(' ').map_or(0, |i| i + 1);
    }
    let after = &text[hit.end..];
    let to = after.char_indices().nth(AFTER).map_or(after.len(), |(i, _)| i);
    (format!("{}{}", if from > 0 { "… " } else { "" }, &before[from..]), &after[..to])
}

// --- the panel -----------------------------------------------------------------------------

const LAST: &str = "last search";

impl Find {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) -> bool {
        let first = !std::mem::replace(&mut self.opened, true);
        if first && let Some((query, more)) = ui.data(|d| d.get_temp(Id::unique(LAST))) {
            (self.query, self.more) = (query, more);
        }
        if let Some((at, range)) = self.going.take()
            && editor.selection() != Some((at, range.clone()))
        {
            editor.select(at, range);
        }
        if let Some((id, _)) = self.hold {
            ui.memory_mut(|m| m.request_focus(id));
        }
        let t = cx.theme;
        let open = widgets::side(&t, Panel::right("find"), 340.0)
            .show(ui, |ui| self.panel(ui, cx, editor, first))
            .inner;
        if let Some((id, frames)) = self.hold.take() {
            // The field has read the keys; the editor must not type them over the match.
            ui.input_mut(|i| i.events.retain(|e| !is_typing(e)));
            self.hold = (frames > 0).then(|| (id, frames - 1));
            ui.ctx().request_repaint();
        }
        if self.ask {
            self.confirm(ui.ctx(), cx);
            return true;
        }
        let busy = Popup::is_any_open(ui.ctx()) || ui.memory(|m| m.top_modal_layer().is_some());
        if open && (busy || !ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))) {
            return true;
        }
        if cx.nav.view == View::Write
            && let Some((at, range)) = editor.selection()
        {
            editor.select(at, range); // go on writing there
        }
        false
    }

    fn panel(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, first: bool) -> bool {
        let t = cx.theme;
        let (mut open, mut turned) = (true, false);
        ui.horizontal(|ui| {
            let kinds = [(false, tr("Find")), (true, tr("Replace"))];
            let width = ui.available_width() - 38.0;
            ui.allocate_ui(vec2(width, 34.0), |ui| {
                turned = widgets::tabs(ui, &t, &mut self.replacing, &kinds);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                open = !widgets::icon_button(ui, &t, icons::X, tr("Close"), false).clicked();
            });
        });
        ui.add_space(4.0);

        let (back, on) = enter(ui, self.query_field);
        let hint = tr("Find in the book");
        let field = widgets::search(ui, &t, hint, hint, &mut self.query.text);
        self.query_field = Some(field.id);
        if first {
            field.request_focus();
            select_all(ui, field.id, &self.query.text);
        }
        if field.changed() {
            self.typed = Some(ui.input(|i| i.time));
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let q = &mut self.query;
            for (on, icon, name) in [
                (&mut q.match_case, icons::CASE_SENSITIVE, tr("Match capital letters")),
                (&mut q.whole_word, icons::WHOLE_WORD, tr("Whole words only")),
                (&mut self.more, icons::NOTEBOOK_PEN, tr("Search notes and sheets, too")),
            ] {
                let r = widgets::icon_button(ui, &t, icon, name, *on);
                if r.clicked() {
                    *on = !*on;
                    field.request_focus();
                }
            }
            self.search(ui, cx, editor, back || on);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| self.stepper(ui, cx, editor));
        });
        let [f3, g] = [Key::F3, Key::G].map(|key| {
            let m = if key == Key::G { Modifiers::COMMAND } else { Modifiers::NONE };
            ui.input_mut(|i| (i.consume_key(m | Modifiers::SHIFT, key), i.consume_key(m, key)))
        });
        let in_field = field.has_focus().then_some(field.id);
        if back || f3.0 || g.0 {
            self.step(ui, cx, editor, false, in_field);
        } else if on || f3.1 || g.1 {
            self.step(ui, cx, editor, true, in_field);
        }
        if self.replacing {
            self.replace_ui(ui, cx, editor);
        }
        if turned {
            // To what is still to be typed.
            let next = self.with_field.filter(|_| self.replacing && !self.query.text.is_empty());
            ui.memory_mut(|m| m.request_focus(next.unwrap_or(field.id)));
        }
        ui.add_space(2.0);
        self.list(ui, cx, editor);
        open
    }

    /// Brings the results up to date: at once after a change of the book, after a short pause
    /// while the author types what to look for.
    fn search(&mut self, ui: &Ui, cx: &Cx, editor: &mut Editor, now: bool) {
        if let Some(typed) = self.typed.filter(|_| !now) {
            let wait = PAUSE - (ui.input(|i| i.time) - typed);
            if wait > 0.0 {
                return ui.ctx().request_repaint_after_secs(wait as f32);
            }
        }
        self.typed = None;
        self.refresh(cx, editor);
        ui.data_mut(|d| d.insert_temp(Id::unique(LAST), (self.query.clone(), self.more)));
    }
    fn refresh(&mut self, cx: &Cx, editor: &mut Editor) {
        let wanted = (self.query.clone(), self.more, *cx.revision);
        if self.searched.as_ref() == Some(&wanted) {
            return;
        }
        let current = self.at.and_then(|i| self.results.get(i));
        if self.searched.as_ref().is_none_or(|s| s.0 != self.query) {
            self.results = Results::default();
        }
        self.results.update(cx.book, &self.query, self.more);
        self.at = current.and_then(|(at, range)| self.results.index_of(at, &range));
        self.searched = Some(wanted);
        editor.found.clear();
        for s in &self.results.texts {
            if let Source::Scene(id, _) = s.source {
                editor.found.extend(s.hits.iter().map(|h| (TextRef::Scene(id), h.clone())));
            }
        }
    }

    /// The match that is selected in the editor or was opened last, if it still is.
    fn current(&self, editor: &Editor) -> Option<usize> {
        let i = self.at?;
        let hit = self.results.get(i)?;
        (!matches!(hit.0, TextRef::Scene(_)) || editor.selection() == Some(hit)).then_some(i)
    }

    fn stepper(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        let t = cx.theme;
        let key = |m| Some(KeyboardShortcut::new(m, Key::G));
        ui.add_enabled_ui(self.results.count > 0, |ui| {
            let next = key(Modifiers::COMMAND);
            if widgets::tool(ui, &t, icons::CHEVRON_DOWN, tr("Next match"), next, false).clicked() {
                self.step(ui, cx, editor, true, None);
            }
            let previous = key(Modifiers::COMMAND | Modifiers::SHIFT);
            if widgets::tool(ui, &t, icons::CHEVRON_UP, tr("Previous match"), previous, false).clicked() {
                self.step(ui, cx, editor, false, None);
            }
        });
        if self.query.text.is_empty() || self.typed.is_some() {
            return;
        }
        let count = number(self.results.count);
        let label = match self.current(editor) {
            Some(i) => format!("{} {} {count}", number(i + 1), tr("of")),
            None if self.results.count == 1 => tr("1 match").into(),
            None => format!("{count} {}", tr("matches")),
        };
        ui.label(text(label, 12.0, 500.0, t.muted));
    }

    fn step(&mut self, ui: &Ui, cx: &mut Cx, editor: &mut Editor, forward: bool, field: Option<Id>) {
        self.refresh(cx, editor);
        let next = match (self.current(editor), editor.selection()) {
            (Some(i), _) => self.results.around(if forward { i + 1 } else { i + self.results.count - 1 }),
            (None, Some((at, range))) if cx.nav.view == View::Write => {
                self.results.from(at, &range, forward).or(self.results.around(0))
            }
            _ => self.results.around(0),
        };
        if let Some(i) = next {
            self.go(cx, editor, i);
            self.keep_keyboard(ui, field);
        }
    }
    fn keep_keyboard(&mut self, ui: &Ui, field: Option<Id>) {
        self.hold = field.map(|id| (id, 2));
        ui.ctx().request_repaint();
    }

    fn go(&mut self, cx: &mut Cx, editor: &mut Editor, i: usize) {
        let Some((at, range)) = self.results.get(i) else { return };
        (self.at, self.reveal) = (Some(i), true);
        match at {
            TextRef::Sheet(id) => (cx.nav.sheet, cx.nav.view) = (Some(id), View::World),
            TextRef::Notes(id) => (cx.nav.node, cx.nav.view) = (Some(id), View::Write),
            TextRef::Scene(id) => {
                (cx.nav.node, cx.nav.view) = (Some(id), View::Write);
                editor.select(at, range.clone());
                self.going = Some((at, range));
            }
            _ => {}
        }
    }

    // --- replacing -------------------------------------------------------------------------

    fn replace_ui(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        let t = cx.theme;
        let enter = enter(ui, self.with_field).1;
        let field = widgets::field(ui, tr("Replace with"), tr("Replace with"), &mut self.with).id;
        self.with_field = Some(field);
        let scene = self.scene(cx, editor);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_enabled_ui(self.results.count > 0, |ui| {
                let this = widgets::secondary(ui, &t, "", tr("Replace"));
                if this.on_hover_text(tr("Replace this match and go to the next one")).clicked() || enter {
                    self.replace_this(ui, cx, editor);
                    self.keep_keyboard(ui, enter.then_some(field));
                }
            });
            ui.add_enabled_ui(scene.is_some(), |ui| {
                let here = widgets::secondary(ui, &t, "", tr("In this scene"));
                let here = here.on_hover_text(tr("Replace every match in this scene"));
                if let Some(id) = scene.filter(|_| here.clicked()) {
                    self.replace_in(cx, &[id]);
                }
            });
            ui.add_enabled_ui(self.results.in_scenes().1 > 0, |ui| {
                if widgets::secondary(ui, &t, "", tr("All…")).clicked() {
                    self.refresh(cx, editor);
                    self.ask = true;
                }
            });
        });
    }

    /// The scene the author is in, if there is something to replace.
    fn scene(&self, cx: &Cx, editor: &Editor) -> Option<NodeId> {
        let at = editor.selection().map(|s| s.0).filter(|_| cx.nav.view == View::Write);
        let id = match at {
            Some(TextRef::Scene(id)) => id,
            _ => cx.nav.node?,
        };
        (self.results.hits_in(id) > 0).then_some(id)
    }

    /// Replaces the selected match; without one, goes to the next.
    fn replace_this(&mut self, ui: &Ui, cx: &mut Cx, editor: &mut Editor) {
        self.refresh(cx, editor);
        let hit = self.current(editor).and_then(|i| self.results.get(i));
        let Some((at @ TextRef::Scene(_), range)) = hit else {
            return self.step(ui, cx, editor, true, None);
        };
        let with = self.with.clone();
        let end = cx.edit("replace", |b| {
            let text = b.text_mut(at)?;
            let para = text.para(range.start.para);
            let byte = range.start.byte;
            let format = para.marks.iter().find(|m| m.start <= byte && byte < m.end).map(|m| m.format);
            let mut new = Para::default();
            new.push(&with, format.unwrap_or_default());
            Some(text.replace(range, &vec![new].into()))
        });
        let Some(end) = end else { return };
        self.refresh(cx, editor);
        editor.select(at, end..end);
        if let Some(next) = self.results.from(at, &(end..end), true) {
            self.go(cx, editor, next);
        }
    }

    fn replace_in(&mut self, cx: &mut Cx, scenes: &[NodeId]) {
        let count = cx.edit("replace", |b| find::replace_all(b, scenes, &self.query, &self.with));
        cx.say(match count {
            1 => tr("Replaced 1 match.").to_owned(),
            n => format!("{} {} {}", tr("Replaced"), number(n), tr("matches.")),
        });
    }

    fn confirm(&mut self, ctx: &Context, cx: &mut Cx) {
        let (scenes, count) = self.results.in_scenes();
        let places = if count == 1 { tr("match") } else { tr("matches") };
        let inside = if scenes.len() == 1 { tr("scene") } else { tr("scenes") };
        let (verb, action, what) = if self.with.is_empty() {
            let what = format!("“{}” {}", self.query.text, tr("will be taken out of"));
            (tr("Remove"), tr("Remove all"), what)
        } else {
            let what = format!("“{}” {} “{}” {}", self.query.text, tr("becomes"), self.with, tr("in"));
            (tr("Replace"), tr("Replace all"), what)
        };
        let head = format!("{verb} {} {places}?", number(count));
        let undo = tr("You can undo this in one step.");
        let body = format!("{what} {} {inside}. {undo}", number(scenes.len()));
        let answer = widgets::confirm(ctx, &cx.theme, "replace all", &head, &body, action);
        if answer == Some(true) {
            self.replace_in(cx, &scenes);
        }
        self.ask = answer.is_none();
    }

    // --- the list --------------------------------------------------------------------------

    fn list(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        let t = cx.theme;
        if self.results.count == 0 {
            ui.add_space(8.0);
            let quiet = |s: &str| text(s, 13.0, 400.0, t.muted);
            if self.query.text.is_empty() {
                ui.label(quiet(tr(
                    "Type a word or a sentence. Enter goes to the next match, Shift+Enter to the one before.",
                )));
            } else if self.typed.is_none() {
                ui.label(text(tr("Nothing found"), 14.0, 600.0, t.text));
                if self.query.match_case || self.query.whole_word {
                    ui.label(quiet(tr("Capital letters or whole words may be too strict.")));
                } else if !self.more {
                    ui.label(quiet(tr("It may be in your notes and sheets.")));
                    if widgets::quiet(ui, &t, icons::NOTEBOOK_PEN, tr("Search there, too")).clicked() {
                        self.more = true;
                    }
                }
            }
            return;
        }
        let current = self.current(editor);
        let mut clicked = None;
        ScrollArea::vertical().auto_shrink(false).show_viewport(ui, |ui, view| {
            let (top, width) = (ui.max_rect().min, ui.available_width());
            ui.set_height(self.results.height + 16.0);
            let place = |y: f32, h: f32| Rect::from_min_size(top + vec2(0.0, y), vec2(width, h));
            if std::mem::take(&mut self.reveal)
                && let Some((y, row)) = self.results.rows.iter().find(|(_, r)| self.is_at(r, current))
            {
                ui.scroll_to_rect(place(*y - 60.0, row.height() + 120.0), None);
            }
            let first = self.results.rows.partition_point(|r| r.0 + r.1.height() < view.top());
            for (y, row) in &self.results.rows[first..] {
                if *y > view.bottom() {
                    break;
                }
                let rect = place(*y, row.height());
                match row {
                    Row::Group(name) => {
                        let l = widgets::line(ui, text(name, 11.5, 600.0, t.muted), width - 8.0);
                        widgets::paint_line(ui, rect.left() + 2.0, rect.bottom() - 11.0, l);
                    }
                    Row::Text(i, title) => {
                        let count = number(self.results.texts[*i].hits.len());
                        let count = widgets::line(ui, text(count, 11.5, 500.0, t.faint), 60.0);
                        let room = width - count.size().x - 18.0;
                        let l = widgets::line(ui, text(title, 13.0, 600.0, t.text), room);
                        widgets::paint_line(ui, rect.left() + 2.0, rect.center().y, l);
                        let x = rect.right() - 6.0 - count.size().x;
                        widgets::paint_line(ui, x, rect.center().y, count);
                    }
                    Row::Hit(i, hit) => {
                        let index = self.results.texts[*i].before + hit;
                        let on = current == Some(index);
                        if self.hit(ui, &t, rect, *i, *hit, on).clicked() {
                            clicked = Some(index);
                        }
                    }
                }
            }
        });
        if let Some(i) = clicked {
            self.go(cx, editor, i);
            self.reveal = false;
        }
    }

    fn is_at(&self, row: &Row, current: Option<usize>) -> bool {
        matches!(row, Row::Hit(t, h) if current == Some(self.results.texts[*t].before + h))
    }

    fn hit(&self, ui: &Ui, t: &crate::theme::Theme, rect: Rect, i: usize, hit: usize, on: bool) -> Response {
        let source = &self.results.texts[i];
        let range = &source.hits[hit];
        let para = &source.source.text().para(range.start.para).text;
        let bytes = range.start.byte..range.end.byte;
        let (before, after) = around(para, bytes.clone());
        let r = ui.interact(rect, ui.scope_id().with((source.source.at(), hit)), Sense::click());
        let name = format!("{before}{}{after}", &para[bytes.clone()]);
        r.widget_info(|| WidgetInfo::selected(Role::ListItem, true, on, &name));
        let back = rect.shrink2(vec2(0.0, 1.0));
        if on || r.hovered() || r.has_focus() {
            ui.painter().rect_filled(back, 7.0, if on { t.selection } else { t.hover });
        }
        let mut job = LayoutJob::default();
        job.wrap.max_width = rect.width() - 20.0;
        job.wrap.max_rows = 2;
        let quiet = if on { t.text } else { t.muted };
        for (s, weight, color) in
            [(before.as_str(), 400.0, quiet), (&para[bytes], 700.0, t.accent), (after, 400.0, quiet)]
        {
            text(s, 12.5, weight, color).append_to(
                &mut job,
                ui.style(),
                FontSelection::Default,
                Align::Center,
            );
        }
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let y = rect.center().y - galley.size().y / 2.0;
        ui.painter().galley(pos2(rect.left() + 12.0, y), galley, quiet);
        r.on_hover_cursor(CursorIcon::PointingHand)
    }
}

/// Takes Shift+Enter and Enter from a field that has the keyboard, so that it keeps it.
fn enter(ui: &Ui, field: Option<Id>) -> (bool, bool) {
    if !field.is_some_and(|id| ui.memory(|m| m.has_focus(id))) {
        return (false, false);
    }
    ui.input_mut(|i| {
        (i.consume_key(Modifiers::SHIFT, Key::Enter), i.consume_key(Modifiers::NONE, Key::Enter))
    })
}

fn select_all(ui: &Ui, field: Id, value: &str) {
    let mut state = text_edit::TextEditState::load(ui.ctx(), field).unwrap_or_default();
    state.cursor.set_char_range(Some(text_selection::CCursorRange::select_all_str(value)));
    state.store(ui.ctx(), field);
}

fn is_typing(e: &Event) -> bool {
    matches!(
        e,
        Event::Text(_) | Event::Key { .. } | Event::Paste(_) | Event::Cut | Event::Copy | Event::Ime(_)
    )
}
