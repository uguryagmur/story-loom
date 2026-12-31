//! What cards and outline have in common: selecting, editing in place, adding, dragging and
//! the menu of a book, part, chapter or scene.

use super::fields::{self, Field, Set};
use crate::tree::{self, Row};
use crate::views::write::volume::{self, Farewell};
use crate::{
    cx::{Command, Cx},
    filter_bar::submenu,
    i18n::tr,
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{MoveError, NodeId, NodeKind, Status};

pub const NEW_SCENE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::N);
pub const NEW_CHAPTER: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::N);
/// Also with the arrows up and down.
const EARLIER: KeyboardShortcut = KeyboardShortcut::new(Modifiers::ALT, Key::ArrowLeft);
const LATER: KeyboardShortcut = KeyboardShortcut::new(Modifiers::ALT, Key::ArrowRight);
const OPEN: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Enter);
const RENAME: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::F2);

/// A text that is being edited in place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edit {
    pub id: NodeId,
    pub field: Field,
    /// The input still has to get the keyboard.
    pub focus: bool,
}

#[derive(Default)]
pub struct Desk {
    pub edit: Option<Edit>,
    pub drag: Option<NodeId>,
    /// Brings the selection into view.
    pub reveal: bool,
    /// A new scene, shown although the filter would hide it.
    pub fresh: Option<NodeId>,
    selected: Option<NodeId>,
    /// A click on the selected card starts editing once it cannot become a double-click.
    waiting: Option<(Edit, f64)>,
    last_pass: u64,
    farewell: Farewell,
}

impl Desk {
    pub fn keeps(&self, id: NodeId) -> bool {
        self.fresh == Some(id) || self.edit.is_some_and(|e| e.id == id) || self.drag == Some(id)
    }

    /// Keeps the selection valid and starts what was waiting.
    pub fn follow(&mut self, ui: &Ui, cx: &mut Cx, rows: &[Row]) {
        let exists = |id: NodeId| tree::find(rows, id).is_some();
        cx.nav.node = cx.nav.node.filter(|id| exists(*id));
        self.edit = self.edit.filter(|e| exists(e.id));
        self.drag = self.drag.filter(|id| exists(*id));
        let pass = ui.ctx().cumulative_pass_nr();
        let arrived = self.last_pass + 1 < pass;
        self.last_pass = pass;
        if self.selected != cx.nav.node || arrived {
            (self.selected, self.waiting, self.reveal) = (cx.nav.node, None, true);
        }
        if let Some((edit, since)) = self.waiting {
            let now = ui.input(|i| i.time);
            let delay = ui.ctx().options(|o| o.input_options.max_double_click_delay);
            if self.drag.is_some() {
                self.waiting = None;
            } else if now - since > delay {
                (self.waiting, self.edit) = (None, Some(edit));
            } else {
                ui.ctx().request_repaint_after_secs((delay - (now - since)) as f32 + 0.01);
            }
        }
    }

    // --- keyboard --------------------------------------------------------------------------

    /// Takes the keyboard when nothing else wants it. Returns whether the arrows are for the
    /// cards and rows in `area`.
    pub fn listen(&mut self, ui: &Ui, area: Rect, name: &str) -> bool {
        let id = list_id();
        let r = ui.interact(area, id, Sense::focusable_noninteractive());
        r.widget_info(|| WidgetInfo::labeled(Role::List, true, name));
        let busy = self.edit.is_some() || covered(ui);
        if ui.memory(|m| m.focused()).is_none() && !busy {
            r.request_focus();
        }
        if r.has_focus() {
            let arrows = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(id, arrows));
        }
        r.has_focus() && !busy
    }

    pub fn keys(&mut self, ui: &Ui, cx: &mut Cx, rows: &[Row]) {
        if covered(ui) {
            return;
        }
        let pressed = |s: KeyboardShortcut| ui.input_mut(|i| i.consume_shortcut(&s));
        // The one with Shift first: a shortcut without it also matches with it.
        if pressed(NEW_CHAPTER) {
            self.add_after(cx, cx.nav.node, NodeKind::Chapter);
        } else if pressed(NEW_SCENE) {
            self.add_after(cx, cx.nav.node, NodeKind::Scene);
        }
        let Some(id) = cx.nav.node else { return };
        if self.edit.is_some() || !ui.memory(|m| m.has_focus(list_id())) {
            return;
        }
        if pressed(OPEN) {
            cx.commands.push(Command::Write(id));
        } else if pressed(RENAME) {
            self.edit(id, Field::Title);
        } else if pressed(KeyboardShortcut::new(Modifiers::NONE, Key::Delete))
            || pressed(KeyboardShortcut::new(Modifiers::COMMAND, Key::Backspace))
        {
            self.trash(cx, rows, id);
        }
    }

    /// Moves the selection past what is beside it on screen. Before the plain arrows, which
    /// would take the keys, too.
    pub fn move_keys(&mut self, ui: &Ui, cx: &mut Cx, rows: &[Row]) {
        if covered(ui) || self.edit.is_some() || !ui.memory(|m| m.has_focus(list_id())) {
            return;
        }
        let Some(id) = cx.nav.node else { return };
        let alt = |key| ui.input_mut(|i| i.consume_key(Modifiers::ALT, key));
        let (left, up) = (alt(Key::ArrowLeft), alt(Key::ArrowUp));
        let (right, down) = (alt(Key::ArrowRight), alt(Key::ArrowDown));
        if left || up || right || down {
            self.step(cx, rows, id, left || up);
        }
    }
    fn step(&mut self, cx: &mut Cx, rows: &[Row], id: NodeId, earlier: bool) {
        if let Some((parent, index)) = beside(rows, id, earlier) {
            self.move_to(cx, id, parent, index);
            self.reveal = true;
        }
    }

    // --- selecting and editing -------------------------------------------------------------

    /// Selects without scrolling: what was clicked is on screen.
    pub fn select(&mut self, cx: &mut Cx, id: NodeId) {
        (cx.nav.node, self.selected, self.waiting) = (Some(id), Some(id), None);
    }
    /// A click selects, a click on the selected one edits `field`, a double-click opens.
    pub fn clicked(&mut self, ui: &Ui, cx: &mut Cx, r: &Response, id: NodeId, field: Field) {
        if r.double_clicked() {
            self.select(cx, id);
            cx.commands.push(Command::Write(id));
        } else if r.clicked() {
            let again = cx.nav.node == Some(id);
            self.select(cx, id);
            self.waiting = again.then(|| (Edit { id, field, focus: true }, ui.input(|i| i.time)));
            ui.memory_mut(|m| m.request_focus(list_id()));
        }
    }
    pub fn edit(&mut self, id: NodeId, field: Field) {
        self.edit = Some(Edit { id, field, focus: true });
    }
    /// Gives a new input the keyboard.
    pub fn take_focus(&mut self, r: &Response, field: Field) {
        if let Some(e) = self.edit.as_mut().filter(|e| e.focus && e.field == field) {
            e.focus = false;
            r.request_focus();
        }
    }
    pub fn finish_edit(&mut self, cx: &mut Cx) {
        self.edit = None;
        cx.history.end_run();
    }

    // --- changing the book -----------------------------------------------------------------

    /// Adds something after `at` and selects it, with its title ready to type.
    pub fn add_after(&mut self, cx: &mut Cx, at: Option<NodeId>, kind: NodeKind) {
        let new = cx.add(at, kind);
        self.added(cx, new);
    }
    pub fn add(&mut self, cx: &mut Cx, parent: NodeId, index: usize, kind: NodeKind) {
        let new = cx.edit(tree::add_label(kind), |b| tree::add_at(b, parent, index, kind));
        self.added(cx, new);
    }
    fn added(&mut self, cx: &mut Cx, new: Option<(NodeId, NodeId)>) {
        if let Some((id, scene)) = new {
            cx.nav.node = Some(id);
            self.fresh = Some(scene);
            self.edit(id, Field::Title);
        }
    }

    pub fn move_to(&mut self, cx: &mut Cx, id: NodeId, parent: Option<NodeId>, index: usize) {
        let moved = cx.edit("move##undo, a book, chapter or scene", |b| tree::move_to(b, id, parent, index));
        if let Err(e) = moved {
            cx.say(match e {
                MoveError::Missing => tr("That part of the book no longer exists."),
                MoveError::IntoItself => tr("A chapter cannot be moved into itself."),
                MoveError::WrongLevel => {
                    tr("It does not fit there: books hold parts and chapters, chapters hold scenes.")
                }
            });
        }
        self.select(cx, id);
    }

    /// A whole book goes only after a question.
    fn trash(&mut self, cx: &mut Cx, rows: &[Row], id: NodeId) {
        if cx.book.node(id).kind == NodeKind::Volume {
            self.farewell.ask(id);
        } else {
            self.put_away(cx, rows, id);
        }
    }
    pub fn ask(&mut self, ctx: &Context, cx: &mut Cx) {
        if let Some(book) = self.farewell.ui(ctx, cx) {
            self.put_away(cx, &tree::rows(cx.book), book);
        }
    }
    fn put_away(&mut self, cx: &mut Cx, rows: &[Row], id: NodeId) {
        let Some(at) = tree::find(rows, id) else { return };
        let end = tree::branch(rows, at).end;
        let beside = |r: &&Row| r.kind == rows[at].kind;
        let next = rows[end..].iter().find(beside).or_else(|| rows[..at].iter().rfind(beside));
        cx.nav.node = next.map(|r| r.id);
        cx.edit("move to trash", |b| b.trash_node(id));
        cx.say(tr("Moved to the trash. Undo brings it back."));
    }

    pub fn menu(&mut self, ui: &mut Ui, cx: &mut Cx, r: &Row) {
        let t = cx.theme;
        ui.set_min_width(210.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        if widgets::menu_item(ui, &t, icons::PEN_LINE, tr("Open##verb"), Some(OPEN)).clicked() {
            cx.commands.push(Command::Write(r.id));
        }
        if widgets::menu_item(ui, &t, icons::PENCIL, tr("Rename"), Some(RENAME)).clicked() {
            self.edit(r.id, Field::Title);
        }
        widgets::menu_line(ui, &t);
        if r.kind == NodeKind::Volume {
            volume::menu(ui, cx, r.id);
        } else {
            submenu(ui, &t, icons::CIRCLE_DOT, tr("Status##of a scene"), |ui| fields::status(ui, cx, r.id));
            submenu(ui, &t, icons::TAG, tr("Labels##coloured marks for scenes"), |ui| {
                fields::pick(ui, cx, r.id, Set::Labels)
            });
        }
        widgets::menu_line(ui, &t);
        if r.kind == NodeKind::Scene
            && widgets::menu_item(ui, &t, icons::COPY, tr("Duplicate##verb"), None).clicked()
            && let Some(new) = cx.edit("duplicate##undo, a chapter or scene", |b| tree::duplicate(b, r.id))
        {
            (cx.nav.node, self.fresh) = (Some(new), Some(new));
        }
        let rows = tree::rows(cx.book);
        for (icon, name, keys, earlier) in [
            (icons::ARROW_LEFT, tr("Move earlier"), EARLIER, true),
            (icons::ARROW_RIGHT, tr("Move later"), LATER, false),
        ] {
            if beside(&rows, r.id, earlier).is_some()
                && widgets::menu_item(ui, &t, icon, name, Some(keys)).clicked()
            {
                self.step(cx, &rows, r.id, earlier);
            }
        }
        if widgets::menu_danger(ui, &t, icons::TRASH_2, tr("Move to trash")).clicked() {
            let rows = tree::rows(cx.book);
            self.trash(cx, &rows, r.id);
        }
    }

    // --- dragging --------------------------------------------------------------------------

    /// What is dragged, where the pointer is and whether it was just let go.
    /// Scrolls when the pointer is at the upper or lower edge of `area`.
    pub fn dragged(&mut self, ui: &Ui, area: Rect) -> Option<(NodeId, Pos2, bool)> {
        let id = self.drag?;
        let stopped = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let (pointer, down) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
        if !down || stopped || pointer.is_none() {
            self.drag = None;
        }
        let p = pointer.filter(|_| !stopped)?;
        let ctx = ui.ctx();
        ctx.set_cursor_icon(CursorIcon::Grabbing);
        const EDGE: f32 = 48.0;
        let near = (area.top() + EDGE - p.y).max(0.0) - (p.y - area.bottom() + EDGE).max(0.0);
        if near != 0.0 && down {
            let step = near.clamp(-EDGE, EDGE) * 16.0 * ctx.input(|i| i.stable_dt.min(0.05));
            ui.scroll_with_delta_animation(vec2(0.0, step), style::ScrollAnimation::none());
            ctx.request_repaint();
        }
        Some((id, p, !down))
    }
}

/// The place one step earlier or later: past the neighbour of the same kind, or into the
/// chapter or part next to its own.
fn beside(rows: &[Row], id: NodeId, earlier: bool) -> Option<(Option<NodeId>, usize)> {
    let at = tree::find(rows, id)?;
    let row = &rows[at];
    let same = |r: &&Row| r.kind == row.kind && r.parent == row.parent;
    let end = tree::branch(rows, at).end;
    let next = if earlier { rows[..at].iter().rfind(same) } else { rows[end..].iter().find(same) };
    if let Some(next) = next {
        return Some((row.parent, if earlier { next.index } else { next.index + 1 }));
    }
    let home = match row.kind {
        NodeKind::Scene => NodeKind::Chapter,
        NodeKind::Chapter => NodeKind::Part,
        _ => return None,
    };
    let around = |r: &&Row| r.kind == home && Some(r.id) != row.parent;
    if earlier {
        rows[..at].iter().rfind(around).map(|r| (Some(r.id), usize::MAX))
    } else {
        rows[end..].iter().find(around).map(|r| (Some(r.id), 0))
    }
}

fn list_id() -> Id {
    Id::unique("board-list")
}
/// A menu or dialog is open above the board.
fn covered(ui: &Ui) -> bool {
    Popup::is_any_open(ui.ctx()) || ui.memory(|m| m.top_modal_layer().is_some())
}

/// The name of what is dragged, beside the pointer.
pub fn ghost(ctx: &Context, t: &Theme, p: Pos2, name: String) {
    let at = p + vec2(12.0, 8.0);
    Area::new(Id::unique("board-drag")).order(Order::Tooltip).interactable(false).fixed_pos(at).show(
        ctx,
        |ui| {
            let frame = widgets::card(t).corner_radius(8).inner_margin(Margin::symmetric(10, 5));
            frame.shadow(t.shadow(12)).show(ui, |ui| {
                ui.set_max_width(320.0);
                ui.add(Label::new(widgets::text(name, 13.0, 500.0, t.text)).truncate())
            });
        },
    );
}

pub fn status_line(ui: &Ui, t: &Theme, at: Pos2, s: Status, width: f32) -> f32 {
    widgets::status_dot(ui.painter(), t, at + vec2(4.0, 0.0), s);
    let name = widgets::text(widgets::status_name(s), 12.0, 450.0, t.muted);
    widgets::paint_line(ui, at.x + 14.0, at.y, widgets::line(ui, name, width - 14.0))
}
