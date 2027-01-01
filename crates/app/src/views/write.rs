//! Binder, editor and inspector.

mod binder;
pub mod changes;
pub mod comments;
mod inspector;
mod split;
mod status;
mod toolbar;
pub mod volume;
mod zoom;

use crate::{
    bidi,
    cx::Cx,
    editor::{Editor, Layout, page_width, place, remarks},
    i18n::tr,
    icons, mirror,
    theme::mix,
    tree::{self, Row},
    widgets,
};
use binder::Binder;
use changes::Changes;
use eframe::egui::*;
use inspector::{Inspector, Tab};
use loom_core::{Book, CommentId, NodeId, NodeKind, Pos, TextRef};
use split::Split;
use std::{ops::Range, rc::Rc};

const NEW_SCENE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
const NEW_CHAPTER: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::N);
const BINDER: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Backslash);
const INSPECTOR: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::I);

const BINDER_WIDTH: f32 = 244.0;
const INSPECTOR_WIDTH: f32 = 290.0;
/// The room for the page beside both panels, and beside one of them. With less, a panel makes way.
const PAGE: f32 = 340.0;
const SMALL_PAGE: f32 = 300.0;
/// The room for the page beside the find panel: there she reads one place after the other.
const PAGE_TO_READ: f32 = 560.0;

/// Which texts are in the editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope {
    #[default]
    Scene,
    Chapter,
    Book,
}

pub struct WriteView {
    /// The main editor; the app asks it for the cursor when undoing.
    pub editor: Editor,
    binder: Binder,
    inspector: Inspector,
    changes: Changes,
    split: Option<Split>,
    scope: Scope,
    show_binder: bool,
    show_inspector: bool,
    /// The panel that is shown when there is only room for one.
    inspector_first: bool,
    /// The author opened a panel although there is little room beside the find panel.
    insist: bool,
    /// There is no room for the panel she opened, unless the find panel closes.
    pub needs_room: bool,
    /// The selection in the last frame, to notice when it changes.
    selected: Option<NodeId>,
    /// The scene the cursor was in.
    cursor: Option<NodeId>,
    comment: Option<CommentId>,
    /// The newest comment in the last frame, to tell a new one from one the cursor enters.
    newest_comment: Option<CommentId>,
    write_title: bool,
    focus_bar: bool,
    glimpse: zoom::Glimpse,
    /// The open book, to start afresh with another one.
    book: String,
    list: List,
}

/// What is computed once per change of the book.
#[derive(Clone, Default)]
struct List {
    revision: Option<u64>,
    rows: Rc<Vec<Row>>,
    /// Words of all books.
    words: usize,
}

impl Default for WriteView {
    fn default() -> Self {
        Self {
            editor: Editor::default(),
            binder: Binder::default(),
            inspector: Inspector::default(),
            changes: Changes::default(),
            split: None,
            scope: Scope::default(),
            show_binder: true,
            show_inspector: true,
            inspector_first: false,
            insist: false,
            needs_room: false,
            selected: None,
            cursor: None,
            comment: None,
            newest_comment: None,
            write_title: false,
            focus_bar: false,
            glimpse: zoom::Glimpse::default(),
            book: String::new(),
            list: List::default(),
        }
    }
}

/// What the middle shows: the part or chapter it belongs to, and its scenes.
struct Page {
    scope: Scope,
    /// Row of the scene, chapter or part whose title stands above the text.
    at: Option<usize>,
    texts: Vec<TextRef>,
}

impl WriteView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.book != cx.book.uid {
            *self = Self {
                show_binder: self.show_binder,
                show_inspector: self.show_inspector,
                book: cx.book.uid.clone(),
                ..Self::default()
            };
        }
        self.keys(ui, cx);
        self.editor.zoom_by_hand(ui, cx);
        if let Some(split) = self.split.as_mut().filter(|s| s.text().is_some()) {
            split.editor.zoom_by_hand(ui, cx);
        }
        self.glimpse.look(ui, cx);
        let List { rows, words, .. } = self.list(cx);
        self.changes.update(cx);
        self.find_place(ui.ctx(), cx, &rows);
        self.follow(cx, &rows);
        let page = self.page(cx, &rows);
        if cx.nav.focus {
            return self.focus(ui, cx, &page);
        }

        let t = cx.theme;
        let room = ui.available_width();
        let shown = self.panels(ui);
        self.needs_room = self.insist && !shown.0 && !shown.1 && (self.show_binder || self.show_inspector);
        // However wide she has made a panel, the page keeps its room.
        let widest =
            |other: bool, width: f32| (room - SMALL_PAGE - if other { width } else { 0.0 } - 24.0).max(150.0);
        let mut on = toolbar::Switches {
            binder: shown.0,
            inspector: shown.1,
            split: self.split.is_some(),
            scope: page.scope,
        };
        let before = (on.binder, on.inspector);
        let listed = self.changes.listed && !self.changes.is_empty();
        widgets::side(&t, Panel::left("binder"), BINDER_WIDTH)
            .default_size(BINDER_WIDTH)
            .max_size(widest(shown.1, INSPECTOR_WIDTH).min(BINDER_WIDTH * 1.7))
            .show_collapsible(ui, &mut on.binder, |ui| self.binder.ui(ui, cx, &rows));
        widgets::side(&t, Panel::right("inspector"), INSPECTOR_WIDTH)
            .default_size(INSPECTOR_WIDTH)
            .max_size(widest(shown.0, BINDER_WIDTH).min(INSPECTOR_WIDTH * 1.7))
            .show_collapsible(ui, &mut on.inspector, |ui| {
                if listed {
                    self.changes.listed = self.changes.list(ui, cx, self.editor.selection());
                    return;
                }
                let second = self.split.as_mut().filter(|s| s.active);
                match second.and_then(|s| Some((s.text()?, &mut s.editor))) {
                    Some((text, editor)) => self.inspector.ui(ui, cx, editor, &[text]),
                    None => self.inspector.ui(ui, cx, &mut self.editor, &page.texts),
                }
            });
        let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(8, 6));
        Panel::top("write-tools").resizable(false).frame(bar).show(ui, |ui| {
            let second = self.split.as_mut().filter(|s| s.active && s.text().is_some());
            let has_text = second.is_some() || !page.texts.is_empty();
            let editor = second.map_or(&mut self.editor, |s| &mut s.editor);
            toolbar::ui(ui, cx, editor, has_text, &mut on);
        });
        let mut list = false;
        if !self.changes.is_empty() {
            let fill = mix(t.panel, t.accent, 0.1);
            let bar = Frame::new().fill(fill).inner_margin(Margin { left: 16, right: 8, top: 4, bottom: 4 });
            Panel::top("write-changes").resizable(false).frame(bar).show(ui, |ui| {
                list = self.changes.bar(ui, cx, self.editor.selection(), listed && shown.1);
            });
        }
        let line = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(14, 5));
        let status = Panel::bottom("write-status").resizable(false).frame(line);
        if status.show(ui, |ui| status::ui(ui, cx, &rows, words)).inner {
            let second = self.split.as_mut().filter(|s| s.active && s.text().is_some());
            second.map_or(&mut self.editor, |s| &mut s.editor).write_on();
        }

        if on.binder != before.0 {
            self.toggle_binder(on.binder);
        }
        if on.inspector != before.1 {
            self.toggle_inspector(on.inspector);
        }
        if list {
            self.changes.listed = !(listed && shown.1);
            if self.changes.listed {
                self.toggle_inspector(true);
            }
        }
        if on.split != self.split.is_some() {
            self.split = on.split.then(Split::default);
        }
        if on.scope != page.scope {
            self.set_scope(cx, &rows, on.scope);
        }
        CentralPanel::no_frame()
            .frame(Frame::new().fill(t.bg))
            .show(ui, |ui| self.middle(ui, cx, &rows, &page));
        self.watch_comments(cx);
        if let Some(found) = self.inspector.comments.go.take() {
            self.go_to(cx, found.at, found.range);
        }
        if let Some((at, range)) = self.changes.go.take() {
            self.go_to(cx, at, range);
        }
        if std::mem::take(&mut self.binder.added) {
            self.start_writing(cx);
        }
    }

    /// Whether binder and inspector have room beside the page. When it gets narrow, first the one
    /// she used less recently makes way, then the other.
    fn panels(&mut self, ui: &Ui) -> (bool, bool) {
        let room = ui.available_width();
        // The rail is always beside this screen; what else is missing is the find panel.
        let finding = ui.ctx().content_rect().width() - room > 200.0;
        self.insist &= finding;
        let reading = finding && !self.insist;
        let (binder, inspector) = (self.show_binder, self.show_inspector);
        let page = if reading { PAGE_TO_READ } else { PAGE };
        if binder && inspector && room - BINDER_WIDTH - INSPECTOR_WIDTH >= page {
            return (true, true);
        }
        let page = if reading { PAGE_TO_READ } else { SMALL_PAGE };
        if inspector && (!binder || self.inspector_first) {
            return (false, room - INSPECTOR_WIDTH >= page);
        }
        (binder && room - BINDER_WIDTH >= page, false)
    }

    /// What is typed but not in the book yet goes there, because the book is about to close.
    pub fn settle(&mut self, cx: &mut Cx) {
        self.editor.finish(cx);
        self.inspector.notes.finish(cx);
        if let Some(split) = &mut self.split {
            split.editor.finish(cx);
        }
        self.binder.finish_rename(cx);
    }

    /// The notes of the selected scene, where something was undone.
    pub fn show_notes(&mut self) {
        self.toggle_inspector(true);
        self.inspector.tab = Tab::Notes;
        self.changes.listed = false;
    }

    /// The list of what an editor has changed, and the first change in the text.
    pub fn show_changes(&mut self) {
        self.toggle_inspector(true);
        (self.changes.listed, self.changes.start) = (true, true);
    }

    fn list(&mut self, cx: &mut Cx) -> List {
        if self.list.revision != Some(*cx.revision) {
            let (revision, rows) = (Some(*cx.revision), Rc::new(tree::rows(cx.book)));
            self.list = List { revision, rows, words: cx.counts.total(cx.book) };
        }
        self.list.clone()
    }

    fn toggle_binder(&mut self, on: bool) {
        (self.show_binder, self.inspector_first, self.insist) = (on, !on, on);
    }
    fn toggle_inspector(&mut self, on: bool) {
        (self.show_inspector, self.inspector_first, self.insist) = (on, on, on);
    }

    fn keys(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if ui.memory(|m| m.top_modal_layer().is_some()) {
            return;
        }
        let pressed = |s: KeyboardShortcut| ui.input_mut(|i| i.consume_shortcut(&s));
        // The ones with Shift first: a shortcut without it also matches with it.
        if pressed(NEW_CHAPTER) {
            self.binder.added |= binder::add(cx, cx.nav.node, NodeKind::Chapter);
        }
        if pressed(NEW_SCENE) {
            self.binder.added |= binder::add(cx, cx.nav.node, NodeKind::Scene);
        }
        if cx.nav.focus && std::mem::take(&mut self.binder.added) {
            self.start_writing(cx);
        }
        if pressed(INSPECTOR) && !cx.nav.focus {
            let shown = self.panels(ui).1;
            self.toggle_inspector(!shown);
        }
        if pressed(BINDER) && !cx.nav.focus {
            let shown = self.panels(ui).0;
            self.toggle_binder(!shown);
        }
        let step = |key| pressed(KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::ALT), key));
        let back = step(Key::ArrowUp) | step(Key::ArrowLeft);
        let on = step(Key::ArrowDown) | step(Key::ArrowRight);
        if back || on {
            let scenes = cx.book.scenes();
            let at = cx.nav.node.and_then(|id| cx.book.scenes_in(id).first().copied());
            let at = scenes.iter().position(|s| Some(*s) == at);
            let to = match at {
                Some(i) if on => i + 1,
                Some(i) => i.saturating_sub(1),
                None => 0,
            };
            cx.nav.node = scenes.get(to).copied().or(cx.nav.node);
        }
    }

    /// Something was undone in a footnote or cell of a scene that is not shown.
    fn find_place(&mut self, ctx: &Context, cx: &mut Cx, rows: &[Row]) {
        if let Some((TextRef::Inner(id, _), _)) = place::wanted(ctx)
            && tree::find(rows, id).is_some()
            && !self.page(cx, rows).texts.contains(&TextRef::Scene(id))
        {
            cx.nav.node = Some(id);
        }
    }
    /// The next comment or change of an editor may be in another scene.
    fn go_to(&mut self, cx: &mut Cx, at: TextRef, range: Range<Pos>) {
        if let Some(split) = &mut self.split {
            split.active = false;
        }
        // Selected here, so that the cursor does not go to the start of the scene.
        cx.nav.node = remarks::scene_of(at).or(cx.nav.node);
        self.selected = cx.nav.node;
        self.binder.reveal = true;
        self.editor.select(at, range);
    }

    /// Keeps the selection valid and in step with the cursor.
    fn follow(&mut self, cx: &mut Cx, rows: &[Row]) {
        if cx.nav.node.is_none_or(|id| tree::find(rows, id).is_none()) {
            let first = rows.iter().find(|r| r.kind == NodeKind::Scene).or(rows.first());
            cx.nav.node = first.map(|r| r.id);
        }
        if cx.nav.node != self.selected {
            self.selected = cx.nav.node;
            self.binder.reveal = true;
            if let Some(id) = self.selected
                && self.scope != Scope::Scene
                && cx.book.node(id).kind == NodeKind::Scene
            {
                self.editor.restore(Some((TextRef::Scene(id), Pos::default())));
            }
            return;
        }
        let Some(id) = self.editor.place().and_then(|p| remarks::scene_of(p.0)) else { return };
        if self.cursor.replace(id) != Some(id) && self.scope != Scope::Scene && tree::find(rows, id).is_some()
        {
            (cx.nav.node, self.selected) = (Some(id), Some(id));
            self.binder.reveal = true;
        }
    }

    fn page(&self, cx: &Cx, rows: &[Row]) -> Page {
        let selected = cx.nav.node.and_then(|id| tree::find(rows, id));
        // A selected book, part or chapter shows all of its scenes.
        let scope = match selected {
            Some(i) if rows[i].kind == NodeKind::Volume => Scope::Book,
            Some(i) if self.scope == Scope::Scene && rows[i].kind != NodeKind::Scene => Scope::Chapter,
            _ => self.scope,
        };
        let at = match scope {
            Scope::Scene => selected,
            Scope::Chapter => selected.map(|i| tree::around(rows, i, NodeKind::Chapter).unwrap_or(i)),
            Scope::Book => selected.and_then(|i| tree::around(rows, i, NodeKind::Volume)),
        };
        let range = match (scope, at) {
            (Scope::Book, None) => 0..rows.len(),
            (_, Some(i)) => tree::branch(rows, i),
            (_, None) => 0..0,
        };
        let texts = tree::scenes(rows, range).into_iter().map(TextRef::Scene).collect();
        Page { scope, at, texts }
    }

    fn set_scope(&mut self, cx: &mut Cx, rows: &[Row], scope: Scope) {
        self.scope = scope;
        let selected = cx.nav.node.and_then(|id| tree::find(rows, id));
        if scope == Scope::Scene
            && let Some(first) =
                selected.and_then(|i| tree::scenes(rows, tree::branch(rows, i)).first().copied())
        {
            cx.nav.node = Some(first);
        } else if let Some(i) = selected.filter(|i| rows[*i].kind == NodeKind::Scene) {
            self.editor.restore(Some((TextRef::Scene(rows[i].id), Pos::default())));
        }
    }

    /// After adding something: its title if that is above the text, otherwise the text.
    fn start_writing(&mut self, cx: &mut Cx) {
        let Some(id) = cx.nav.node else { return };
        if !cx.nav.focus && (self.scope == Scope::Scene || cx.book.node(id).kind != NodeKind::Scene) {
            if self.scope == Scope::Book {
                self.scope = Scope::Chapter;
            }
            self.write_title = true;
        } else if let Some(scene) = cx.book.scenes_in(id).first() {
            self.editor.select(TextRef::Scene(*scene), Pos::default()..Pos::default());
        }
    }

    /// A comment that was just added or clicked opens in the inspector.
    fn watch_comments(&mut self, cx: &Cx) {
        let editor = self.split.as_ref().filter(|s| s.active).map_or(&self.editor, |s| &s.editor);
        let open = editor.open_comment;
        let newest =
            std::mem::replace(&mut self.newest_comment, cx.book.comments.keys().next_back().copied());
        if std::mem::replace(&mut self.comment, open) == open {
            return;
        }
        // On the way from change to change the list stays, whatever comment is on the words.
        let stays = self.changes.listed && !self.changes.is_empty() && open <= newest;
        if let Some(id) = open.filter(|c| cx.book.comments.contains_key(c) && !stays) {
            self.toggle_inspector(true);
            self.inspector.tab = Tab::Comments;
            self.changes.listed = false;
            self.inspector.comments.show = Some((id, Some(id) > newest));
        }
    }

    // --- the middle ------------------------------------------------------------------------

    fn middle(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row], page: &Page) {
        let Some(split) = &mut self.split else {
            return self.text(ui, cx, rows, page);
        };
        let t = cx.theme;
        let [left, right] =
            widgets::split(ui, &t, tr("Divider##between two texts side by side"), &mut split.ratio, 260.0);
        if ui.input(|i| i.pointer.any_pressed())
            && let Some(p) = ui.input(|i| i.pointer.interact_pos())
        {
            if right.contains(p) {
                split.active = true;
            } else if left.contains(p) {
                split.active = false;
            }
        }
        ui.painter().rect_filled(right, 0.0, t.panel);
        let open = ui
            .scope_builder(UiBuilder::new().id_salt("second").max_rect(right), |ui| split.ui(ui, cx, rows))
            .inner;
        if !open {
            self.split = None;
        }
        ui.scope_builder(UiBuilder::new().id_salt("first").max_rect(left), |ui| {
            self.text(ui, cx, rows, page)
        });
    }

    fn text(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row], page: &Page) {
        let t = cx.theme;
        if rows.is_empty() {
            let body = tr("Chapters and scenes appear on the left. Start with the first one.");
            let action = Some((icons::PLUS, tr("Add a chapter")));
            if widgets::empty(ui, &t, icons::FEATHER, tr("A new book"), body, action) {
                self.binder.added |= binder::add(cx, None, NodeKind::Chapter);
            }
            return;
        }
        self.header(ui, cx, rows, page);
        if page.texts.is_empty() {
            let above = page.at.is_some_and(|i| rows[i].kind < NodeKind::Chapter);
            let (label, kind) = if above {
                (tr("Add a chapter"), NodeKind::Chapter)
            } else {
                (tr("Add a scene"), NodeKind::Scene)
            };
            let body = tr("There is no scene in here yet.");
            if widgets::empty(
                ui,
                &t,
                icons::FEATHER,
                tr("Nothing to read yet"),
                body,
                Some((icons::PLUS, label)),
            ) {
                self.binder.added |= binder::add(cx, cx.nav.node, kind);
            }
            return;
        }
        self.editor.show(ui, cx, &page.texts, Layout::Page);
    }

    /// The title above the text, with where it is in the book in quiet type.
    fn header(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row], page: &Page) {
        let t = cx.theme;
        let area = ui.available_rect_before_wrap();
        // In line with the text below.
        let width = page_width(cx.prefs, area.width()).0.max(80.0);
        let left = area.center().x - width / 2.0;
        let place = Rect::from_min_size(pos2(left, area.top() + 20.0), vec2(width, area.height()));
        ui.scope_builder(UiBuilder::new().id_salt("title").max_rect(place), |ui| {
            ui.spacing_mut().item_spacing.y = 5.0;
            let above = above_title(cx.book, rows, page);
            let id = page.at.map_or(cx.book.first(), |i| rows[i].id);
            // Above the first letter of the title, which may be an Arabic one.
            let over_right = !mirror::on() && bidi::is_rtl(cx.book.title_of(id), false);
            let side = if over_right { Align::Max } else { Align::Min };
            ui.with_layout(eframe::egui::Layout::top_down(side), |ui| {
                ui.add(Label::new(widgets::text(above, 12.5, 500.0, t.muted)).truncate());
            });
            let (mut value, hint) = match page.at {
                Some(i) => {
                    let r = &rows[i];
                    (cx.book.title_of(r.id).into(), tree::stand_in(r.kind, r.number))
                }
                None => (cx.book.title_of(id).into(), tr("Untitled book").into()),
            };
            // A long title must not fill a narrow column.
            let size = if width < 400.0 * cx.prefs.editor.scale().min(1.0) { 21.0 } else { 28.0 };
            let size = (size * cx.prefs.editor.scale()).min((width / 12.0).max(size));
            let r = ui
                .push_id(id, |ui| {
                    widgets::title_input(
                        ui,
                        &t,
                        tr("Title##of a book, chapter or scene"),
                        &hint,
                        &mut value,
                        size,
                    )
                })
                .inner;
            if std::mem::take(&mut self.write_title) {
                r.request_focus();
            }
            if r.changed() {
                cx.edit_run("title", None, |b| *b.title_mut(id) = value);
            }
            if r.lost_focus() {
                cx.history.end_run();
                if ui.input(|i| i.key_pressed(Key::Enter))
                    && let Some(first) = page.texts.first()
                {
                    self.editor.select(*first, Pos::default()..Pos::default());
                }
            }
        });
        ui.add_space(4.0);
    }

    // --- focus mode ------------------------------------------------------------------------

    /// Only the page and the word count. The mouse at the top edge shows the way out.
    fn focus(&mut self, ui: &mut Ui, cx: &mut Cx, page: &Page) {
        let t = cx.theme;
        let busy = Popup::is_any_open(ui.ctx()) || ui.memory(|m| m.top_modal_layer().is_some());
        if !busy && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) && !self.editor.step_out(cx)
        {
            cx.nav.focus = false;
        }
        let all = ui.max_rect();
        let text = all.with_min_y(all.top() + 28.0).with_max_y(all.bottom() - 34.0);
        ui.scope_builder(UiBuilder::new().id_salt("first").max_rect(text), |ui| {
            self.editor.show(ui, cx, &page.texts, Layout::Page);
        });
        let words: usize = page
            .texts
            .iter()
            .map(|at| match at {
                TextRef::Scene(id) => cx.counts.words(cx.book, *id),
                _ => 0,
            })
            .sum();
        let words = widgets::line(
            ui,
            widgets::text(volume::length(cx.book.language, words), 12.0, 400.0, t.faint),
            200.0,
        );
        widgets::paint_line(ui, all.center().x - words.size().x / 2.0, all.bottom() - 17.0, words);
        self.glimpse.ui(ui, &t, pos2(all.center().x, text.bottom() - 28.0));

        let edge = if self.focus_bar { 64.0 } else { 6.0 };
        self.focus_bar = ui.input(|i| i.pointer.latest_pos()).is_some_and(|p| p.y < all.top() + edge);
        let how = ui.ctx().animate_bool(Id::unique("focus-bar-shown"), self.focus_bar);
        if how == 0.0 {
            return;
        }
        Area::new(Id::unique("focus-bar")).anchor(Align2::CENTER_TOP, vec2(0.0, 12.0 * how - 4.0)).show(
            ui.ctx(),
            |ui| {
                ui.set_opacity(how);
                widgets::card(&t).inner_margin(Margin::symmetric(8, 4)).shadow(t.shadow(16)).show(ui, |ui| {
                    if widgets::quiet(ui, &t, icons::MINIMIZE_2, tr("Leave focus mode")).clicked() {
                        cx.nav.focus = false;
                    }
                });
            },
        );
    }
}

fn above_title(book: &Book, rows: &[Row], page: &Page) -> String {
    let scenes = volume::scenes(page.texts.len());
    let numbered = |i: usize| tree::stand_in(rows[i].kind, rows[i].number);
    let Some(i) = page.at else {
        return format!("{} · {scenes}", tr("Whole book##all scenes one after the other"));
    };
    if rows[i].kind != NodeKind::Scene {
        return format!("{} · {scenes}", numbered(i));
    }
    let mut parts = vec![];
    if let Some(up) = rows[i].up {
        parts.push(numbered(up));
        parts.push(book.title_of(rows[up].id).into());
    }
    parts.push(book.node(rows[i].id).when.clone());
    parts.retain(|p| !p.is_empty());
    if parts.is_empty() { tr("Scene##one scene of a story").into() } else { parts.join(" · ") }
}
