//! The tree of books, parts, chapters and scenes on the left, with the trash below it.

mod trash;

use super::{
    NEW_CHAPTER, NEW_SCENE,
    volume::{self, Farewell},
};
use crate::tree::{self, Row};
use crate::{
    cx::{Command, Cx},
    i18n::tr,
    icons,
    theme::serif,
    widgets,
};
use eframe::egui::*;
use loom_core::{MoveError, NodeId, NodeKind, find::Words};
use std::collections::BTreeSet;

const ROW: f32 = 30.0;
const INDENT: f32 = 16.0;
/// Width of a button that is only an icon.
const TOOL: f32 = 30.0;

#[derive(Default)]
pub struct Binder {
    closed: BTreeSet<NodeId>,
    query: String,
    rename: Option<Rename>,
    drag: Option<NodeId>,
    trash_open: bool,
    asking: bool,
    farewell: Farewell,
    /// Scroll position and height of the list in the last frame.
    seen: (f32, f32),
    /// Brings the selected row into view.
    pub reveal: bool,
    /// A book, part, chapter or scene was just added and selected.
    pub added: bool,
}

struct Rename {
    id: NodeId,
    title: String,
    started: bool,
}

/// Adds something after `at` and selects it. A new book gets a chapter, a new chapter a scene.
pub fn add(cx: &mut Cx, at: Option<NodeId>, kind: NodeKind) -> bool {
    cx.add(at, kind).is_some()
}

impl Binder {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row]) {
        let t = cx.theme;
        widgets::search(ui, &t, tr("Search titles"), tr("Search titles"), &mut self.query);
        self.adding(ui, cx);

        let shown = self.shown(cx, rows);
        let trash = self.trash_panel(ui, cx);
        self.list(ui, cx, rows, &shown, trash);
        self.ask(ui.ctx(), cx);
    }

    /// What can be added, and the way in for a manuscript. In a narrow binder the last ones are
    /// only icons.
    fn adding(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        let kinds = [
            (
                NodeKind::Scene,
                icons::FILE_PLUS,
                tr("Scene##button that adds one"),
                tr("New scene"),
                Some(NEW_SCENE),
            ),
            (
                NodeKind::Chapter,
                icons::BOOKMARK,
                tr("Chapter##button that adds one"),
                tr("New chapter"),
                Some(NEW_CHAPTER),
            ),
            (
                NodeKind::Part,
                icons::LAYERS,
                tr("Part##button that adds a part of a book"),
                tr("New part"),
                None,
            ),
        ];
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.spacing_mut().button_padding.x = 6.0;
            let wide = kinds.map(|k| {
                let label = widgets::text(format!("{}  {}", icons::PLUS, k.2), 13.0, 500.0, t.text);
                widgets::line(ui, label, 200.0).size().x + 13.0
            });
            let room = ui.available_width() - TOOL;
            let fits = |n: &usize| wide[..*n].iter().sum::<f32>() + (3 - n) as f32 * TOOL <= room;
            let named = (0..=3).rev().find(fits).unwrap_or(0);
            for (i, (kind, icon, label, name, shortcut)) in kinds.into_iter().enumerate() {
                let r = if i < named {
                    widgets::quiet_named(ui, &t, icons::PLUS, label, name, shortcut)
                } else {
                    widgets::tool(ui, &t, icon, name, shortcut, false)
                };
                if r.clicked() {
                    self.added |= add(cx, cx.nav.node, kind);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let name = tr("Import a manuscript or table…");
                if widgets::tool(ui, &t, icons::IMPORT, name, None, false).clicked() {
                    cx.commands.push(Command::Import);
                }
            });
        });
    }

    fn shown(&mut self, cx: &Cx, rows: &[Row]) -> Vec<Row> {
        if self.reveal
            && let Some(mut at) = cx.nav.node.and_then(|id| tree::find(rows, id))
        {
            while let Some(up) = rows[at].up {
                self.closed.remove(&rows[up].id);
                at = up;
            }
        }
        let wanted = Words::new(&self.query, cx.book.language);
        if wanted.is_empty() {
            return tree::unfolded(rows, &self.closed);
        }
        tree::matching(rows, |r| wanted.are_in(&tree::name(cx.book, r.id, r.number)))
    }

    fn list(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row], shown: &[Row], trash: Rect) {
        let t = cx.theme;
        let area = ui.available_rect_before_wrap();
        let id = Id::unique("binder-tree");
        let tree = ui.interact(area, id, Sense::focusable_noninteractive());
        tree.widget_info(|| {
            WidgetInfo::labeled(Role::Tree, true, tr("Manuscript##name of the list of chapters and scenes"))
        });
        if tree.has_focus() {
            let arrows = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(id, arrows));
            self.keys(ui, cx, rows, shown);
        }
        if shown.is_empty() {
            let text = if rows.is_empty() { tr("Nothing here yet.") } else { tr("No title matches.") };
            ui.add_space(12.0);
            ui.vertical_centered(|ui| ui.label(widgets::text(text, 13.0, 400.0, t.muted)));
            return;
        }

        let mut scroll = ScrollArea::vertical().id_salt("binder").auto_shrink([false, false]);
        if std::mem::take(&mut self.reveal)
            && let Some(at) = cx.nav.node.and_then(|id| tree::find(shown, id))
        {
            let (top, height) = (at as f32 * ROW, self.seen.1);
            if height > 0.0 && !(self.seen.0..=self.seen.0 + height - ROW).contains(&top) {
                scroll = scroll.vertical_scroll_offset((top - height / 2.0).max(0.0));
            }
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut renaming = false;
        // Below the last book of a series is the place for the next one.
        let next = cx.book.is_series() && self.query.trim().is_empty();
        let count = shown.len() + usize::from(next);
        let out = scroll.show_rows(ui, ROW, count, |ui, range| {
            let top = ui.max_rect().top() - range.start as f32 * ROW;
            for i in range {
                match shown.get(i) {
                    Some(r) => renaming |= self.row(ui, cx, rows, shown, r),
                    None => self.next_book(ui, cx),
                }
            }
            self.dragging(ui, cx, shown, area, top, trash);
        });
        self.seen = (out.state.clamped_offset().y, out.inner_rect.height());
        if !renaming && self.rename.as_ref().is_some_and(|r| r.started) {
            self.finish_rename(cx); // its row was scrolled away
        }
    }

    fn keys(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row], shown: &[Row]) {
        let Some(selected) = cx.nav.node else { return };
        let at = tree::find(shown, selected);
        let press = |k| ui.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        let mut go = None;
        if press(Key::ArrowDown) {
            go = Some(at.map_or(0, |i| i + 1));
        }
        if press(Key::ArrowUp) {
            go = at.map(|i| i.saturating_sub(1));
        }
        if press(Key::Home) {
            go = Some(0);
        }
        if press(Key::End) {
            go = Some(shown.len().saturating_sub(1));
        }
        if let Some(i) = at {
            let r = shown[i];
            let open = r.children > 0 && !self.closed.contains(&r.id);
            if press(Key::ArrowRight) && r.children > 0 {
                if open {
                    go = Some(i + 1);
                } else {
                    self.closed.remove(&r.id);
                }
            }
            if press(Key::ArrowLeft) {
                if open {
                    self.closed.insert(r.id);
                } else {
                    go = r.up;
                }
            }
        }
        if let Some(r) = go.and_then(|i| shown.get(i)) {
            cx.nav.node = Some(r.id);
        }
        if press(Key::F2) || press(Key::Enter) {
            self.start_rename(cx, selected);
        }
        if press(Key::Delete) || ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Backspace)) {
            self.trash(cx, rows, selected);
        }
    }

    fn next_book(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        let on = r.hovered() || r.has_focus();
        if on {
            ui.painter().rect_filled(rect.shrink2(vec2(0.0, 1.0)), 7.0, t.hover);
        }
        let (color, y) = (if on { t.text } else { t.muted }, rect.center().y);
        let icon = widgets::line(ui, widgets::text(icons::PLUS, 13.0, 400.0, color), 20.0);
        widgets::paint_line(ui, rect.left() + 6.5, y, icon);
        let label = tr("New book in this series");
        let text = widgets::line(ui, widgets::text(label, 13.0, 500.0, color), rect.width() - 34.0);
        widgets::paint_line(ui, rect.left() + 26.0, y, text);
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
        if r.clicked() {
            self.added |= add(cx, None, NodeKind::Volume);
        }
    }

    /// Draws one row. Returns whether its title is being edited.
    fn row(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row], shown: &[Row], r: &Row) -> bool {
        let t = cx.theme;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        let node = cx.book.node(r.id).clone();
        let name = tree::name(cx.book, r.id, r.number);
        let id = Id::unique(("binder", r.id));
        // Reached with the arrow keys, so that Tab does not stop at every scene.
        let resp = ui.interact(rect, id, Sense::CLICK | Sense::DRAG);
        let selected = cx.nav.node == Some(r.id);
        let (enabled, label) = (ui.is_enabled(), name.clone());
        resp.widget_info(move || WidgetInfo::selected(Role::TreeItem, enabled, selected, &label));

        let body = rect.shrink2(vec2(0.0, 1.0));
        let hovered = resp.hovered() && self.drag.is_none();
        if selected {
            ui.painter().rect_filled(body, 7.0, t.selection);
        } else if hovered || resp.context_menu_opened() {
            ui.painter().rect_filled(body, 7.0, t.hover);
        }
        let (x, y) = (rect.left() + 4.0 + r.depth as f32 * INDENT, rect.center().y);
        let scene = r.kind == NodeKind::Scene;
        if scene {
            widgets::status_dot(ui.painter(), &t, pos2(x + 9.0, y), node.status);
        } else if r.children > 0 {
            let closed = self.closed.contains(&r.id);
            let at = Rect::from_center_size(pos2(x + 9.0, y), vec2(18.0, ROW));
            let c = ui.interact(at, id.with("open"), Sense::CLICK);
            let icon = if closed { icons::CHEVRON_RIGHT } else { icons::CHEVRON_DOWN };
            let color = if c.hovered() { t.text } else { t.faint };
            ui.painter().text(at.center(), Align2::CENTER_CENTER, icon, FontId::proportional(13.0), color);
            let label = if closed {
                tr!("Open {name}##show the scenes inside a chapter", name = name)
            } else {
                tr!("Close {name}##hide the scenes inside a chapter", name = name)
            };
            c.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
            if c.clicked() && !self.closed.remove(&r.id) {
                self.closed.insert(r.id);
            }
        }
        let mut left = x + 22.0;
        let volume = r.kind == NodeKind::Volume;
        if volume {
            let back = Rect::from_center_size(pos2(left, y), vec2(7.0, 20.0));
            volume::spine(ui.painter(), &t, back, t.tint(tree::color_of(cx.book, r.id)));
            left = back.right() + 7.0;
        }
        if self.rename.as_ref().is_some_and(|n| n.id == r.id) {
            self.rename_field(ui, cx, Rect::from_min_max(pos2(left - 6.0, body.top()), body.max));
            return true;
        }

        let mut right = rect.right() - 8.0;
        let mut hint = name.clone();
        if (scene && hovered) || (!scene && r.children > 0) {
            let words = cx.counts.words(cx.book, r.id);
            let g = widgets::line(ui, widgets::text(widgets::number(words), 11.5, 450.0, t.muted), 80.0);
            // The title of a book comes first; its words are in the tooltip then.
            let title = widgets::line(ui, book_title(&name, t.text), f32::INFINITY).size().x;
            if volume && left + 20.0 + title + g.size().x + 12.0 > right {
                hint = format!("{name}\n{}", volume::length(cx.book.language, words));
            } else {
                right -= g.size().x;
                widgets::paint_line(ui, right, y, g);
                right -= 8.0;
            }
        }
        if node.exclude {
            let g = widgets::line(ui, widgets::text(icons::EYE_OFF, 12.0, 400.0, t.faint), 20.0);
            right -= g.size().x;
            widgets::paint_line(ui, right, y, g);
            right -= 6.0;
        }
        for l in node.labels.iter().filter_map(|l| cx.book.labels.get(l)).take(3) {
            let bar = Rect::from_center_size(pos2(right - 2.0, y), vec2(4.0, 13.0));
            ui.painter().rect_filled(bar, 2.0, t.tint(l.color));
            right -= 7.0;
        }

        let untitled = cx.book.title_of(r.id).is_empty() && (scene || r.number.is_none());
        let color = if untitled || node.exclude { t.muted } else { t.text };
        if matches!(r.kind, NodeKind::Chapter | NodeKind::Volume)
            && !cx.book.title_of(r.id).is_empty()
            && let Some(n) = r.number
        {
            let g = widgets::line(ui, widgets::text(widgets::number(n), 12.5, 500.0, t.muted), 40.0);
            // A 1 is narrow; the titles below each other begin at one line all the same.
            let digits = "0".repeat(g.job.text.chars().count());
            let wide = widgets::line(ui, widgets::text(digits, 12.5, 500.0, t.muted), 40.0).size().x;
            left = widgets::paint_line(ui, left, y, g).max(left + wide) + 8.0;
        }
        let (size, weight) = if scene { (13.0, 450.0) } else { (13.0, 600.0) };
        let mut title = widgets::text(&name, size, weight, color);
        if volume {
            title = book_title(&name, color);
        }
        if untitled {
            title = title.italics();
        }
        let g = widgets::line(ui, title, right - left - 4.0);
        let cut = g.elided || hint != name;
        widgets::paint_line(ui, left, y, g);

        self.react(ui, cx, rows, shown, r, resp, cut.then_some(hint));
        false
    }

    #[allow(clippy::too_many_arguments)]
    fn react(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        rows: &[Row],
        shown: &[Row],
        r: &Row,
        resp: Response,
        hint: Option<String>,
    ) {
        let t = cx.theme;
        if resp.clicked() {
            cx.nav.node = Some(r.id);
            ui.memory_mut(|m| m.request_focus(Id::unique("binder-tree")));
        }
        if resp.double_clicked() {
            self.start_rename(cx, r.id);
        }
        // Only the whole tree has clear places to drop something.
        if resp.drag_started_by(PointerButton::Primary) && self.query.trim().is_empty() && !shown.is_empty() {
            self.drag = Some(r.id);
        }
        Popup::context_menu(&resp).show(|ui| {
            ui.set_min_width(210.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            if widgets::menu_item(ui, &t, icons::PENCIL, tr("Rename"), Some(RENAME)).clicked() {
                self.start_rename(cx, r.id);
            }
            let volume = r.kind == NodeKind::Volume;
            if volume {
                volume::menu(ui, cx, r.id);
            } else if widgets::menu_item(ui, &t, icons::COPY, tr("Duplicate##verb"), None).clicked() {
                let new = cx.edit("duplicate##undo, a chapter or scene", |b| tree::duplicate(b, r.id));
                cx.nav.node = new.or(cx.nav.node);
            }
            widgets::menu_line(ui, &t);
            for (kind, icon, name) in [
                (NodeKind::Scene, icons::FILE_PLUS, tr("New scene")),
                (NodeKind::Chapter, icons::BOOKMARK, tr("New chapter")),
                (NodeKind::Part, icons::LAYERS, tr("New part")),
                (NodeKind::Volume, icons::BOOK_PLUS, tr("New book in this series")),
            ] {
                if widgets::menu_item(ui, &t, icon, name, None).clicked() {
                    self.added |= add(cx, Some(r.id), kind);
                }
            }
            if !volume {
                widgets::menu_line(ui, &t);
                self.scene_menu(ui, cx, r.id);
            }
            widgets::menu_line(ui, &t);
            if widgets::menu_danger(ui, &t, icons::TRASH_2, tr("Move to trash")).clicked() {
                self.trash(cx, rows, r.id);
            }
        });
        if let Some(hint) = hint.filter(|_| self.drag.is_none()) {
            resp.on_hover_text(hint);
        }
    }

    /// What a book does not need in its menu.
    fn scene_menu(&self, ui: &mut Ui, cx: &mut Cx, id: NodeId) {
        let t = cx.theme;
        let exclude = cx.book.node(id).exclude;
        let icon = if exclude { icons::SQUARE } else { icons::SQUARE_CHECK };
        if widgets::menu_item(ui, &t, icon, tr("Include in export"), None).clicked() {
            cx.edit("include in export", |b| b.node_mut(id).exclude = !exclude);
        }
        if widgets::menu_item(ui, &t, icons::CAMERA, tr("Take snapshot…"), None).clicked() {
            cx.commands.push(Command::Snapshots(Some(id)));
        }
    }

    // --- renaming --------------------------------------------------------------------------

    fn start_rename(&mut self, cx: &Cx, id: NodeId) {
        if cx.book.get(id).is_some() {
            self.rename = Some(Rename { id, title: cx.book.title_of(id).into(), started: false });
        }
    }

    fn rename_field(&mut self, ui: &mut Ui, cx: &mut Cx, rect: Rect) {
        let Some(rename) = &mut self.rename else { return };
        // In a ui of its own, so that the rows below stay where they are.
        let middle = Layout::left_to_right(Align::Center);
        let mut over = ui.new_child(UiBuilder::new().max_rect(rect).layout(middle));
        over.spacing_mut().interact_size.y = rect.height();
        let r = widgets::input(&mut over, &mut rename.title, None, false, |edit| {
            edit.margin(Margin::symmetric(5, 4)).desired_width(rect.width())
        });
        r.widget_info(|| {
            WidgetInfo::labeled(Role::TextInput, true, tr("Title##of a book, chapter or scene"))
        });
        if !rename.started {
            rename.started = true;
            r.request_focus();
            let all = text::CCursorRange::two(
                text::CCursor::new(0),
                text::CCursor::new(rename.title.chars().count()),
            );
            let mut state = TextEdit::load_state(ui.ctx(), r.id).unwrap_or_default();
            state.cursor.set_char_range(Some(all));
            state.store(ui.ctx(), r.id);
            return;
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            self.rename = None;
        } else if !r.has_focus() {
            self.finish_rename(cx);
        } else {
            return;
        }
        if ui.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Escape)) {
            ui.memory_mut(|m| m.request_focus(Id::unique("binder-tree")));
        }
    }

    pub fn finish_rename(&mut self, cx: &mut Cx) {
        let Some(r) = self.rename.take() else { return };
        let title = r.title.trim();
        if cx.book.get(r.id).is_some() && cx.book.title_of(r.id) != title {
            cx.edit("rename", |b| *b.title_mut(r.id) = title.into());
        }
    }

    // --- moving ----------------------------------------------------------------------------

    fn dragging(&mut self, ui: &Ui, cx: &mut Cx, shown: &[Row], area: Rect, top: f32, trash: Rect) {
        let Some(dragged) = self.drag else { return };
        let t = cx.theme;
        let gone = tree::find(shown, dragged).is_none();
        if gone || ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.drag = None;
            return;
        }
        let (pointer, down) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
        let Some(p) = pointer else {
            self.drag = None;
            return;
        };
        let level = (p.x - ui.max_rect().left() - 4.0) / INDENT - 0.5;
        let inside = area.expand2(vec2(24.0, 12.0)).contains(p);
        let drop = inside.then(|| tree::drop_at(shown, dragged, (p.y - top) / ROW, level)).flatten();
        if !down {
            self.drag = None;
            if trash.contains(p) {
                self.trash(cx, &tree::rows(cx.book), dragged);
            } else if let Some(d) = drop {
                self.drop(cx, dragged, d);
            }
            return;
        }

        if let Some(d) = drop {
            let y = top + d.row as f32 * ROW;
            let stroke = Stroke::new(2.0, t.accent);
            let x = ui.max_rect().left() + 6.0 + d.depth as f32 * INDENT;
            if d.into {
                let row = Rect::from_x_y_ranges(ui.max_rect().x_range(), y..=y + ROW).shrink(1.0);
                ui.painter().rect_stroke(row, 7.0, stroke, StrokeKind::Inside);
            } else {
                ui.painter().circle_stroke(pos2(x + 3.0, y), 3.0, stroke);
                ui.painter().hline(x + 6.0..=ui.max_rect().right() - 4.0, y, stroke);
            }
        }
        let ctx = ui.ctx();
        ctx.set_cursor_icon(if drop.is_some() || trash.contains(p) {
            CursorIcon::Grabbing
        } else {
            CursorIcon::NoDrop
        });
        let edge = (area.top() + 28.0 - p.y).max(0.0) - (p.y - area.bottom() + 28.0).max(0.0);
        if edge != 0.0 && inside {
            let step = edge.clamp(-40.0, 40.0) * 14.0 * ctx.input(|i| i.stable_dt.min(0.05));
            ui.scroll_with_delta_animation(vec2(0.0, step), style::ScrollAnimation::none());
            ctx.request_repaint();
        }
        let name =
            tree::name(cx.book, dragged, shown.iter().find(|r| r.id == dragged).and_then(|r| r.number));
        Area::new(Id::unique("binder-drag"))
            .order(Order::Tooltip)
            .interactable(false)
            .fixed_pos(p + vec2(12.0, 8.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(t.raised)
                    .stroke(Stroke::new(1.0, t.line))
                    .corner_radius(8)
                    .inner_margin(Margin::symmetric(10, 5))
                    .shadow(t.shadow(12))
                    .show(ui, |ui| ui.add(Label::new(widgets::text(name, 13.0, 500.0, t.text)).extend()));
            });
    }

    fn drop(&mut self, cx: &mut Cx, id: NodeId, d: tree::Drop) {
        if d.stays {
            return;
        }
        if let Some(p) = d.parent {
            self.closed.remove(&p);
        }
        if let Err(e) =
            cx.edit("move##undo, a book, chapter or scene", |b| tree::move_to(b, id, d.parent, d.index))
        {
            cx.say(cannot_move(e));
        }
    }
}

fn cannot_move(why: MoveError) -> &'static str {
    match why {
        MoveError::Missing => tr("That part of the book no longer exists."),
        MoveError::IntoItself => tr("A chapter cannot be moved into itself."),
        MoveError::WrongLevel => {
            tr("It does not fit there: books hold parts and chapters, chapters hold scenes.")
        }
    }
}

const RENAME: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::F2);

fn book_title(name: &str, color: Color32) -> RichText {
    widgets::text(name, 14.0, 600.0, color).font(FontId::new(14.0, serif()))
}
