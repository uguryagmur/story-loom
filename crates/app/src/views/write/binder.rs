//! The tree of parts, chapters and scenes on the left, with the trash below it.

use super::{
    NEW_CHAPTER, NEW_SCENE, node_name,
    tree::{self, Drop, Row},
};
use crate::{
    cx::{Command, Cx},
    i18n::tr,
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{NodeId, NodeKind, lang};
use std::collections::{BTreeMap, BTreeSet};

const ROW: f32 = 30.0;
const INDENT: f32 = 16.0;

#[derive(Default)]
pub struct Binder {
    closed: BTreeSet<NodeId>,
    query: String,
    rename: Option<Rename>,
    drag: Option<NodeId>,
    /// Where trashed branches came from, to put them back there.
    origins: BTreeMap<NodeId, (Option<NodeId>, usize)>,
    trash_open: bool,
    asking: bool,
    /// Scroll position and height of the list in the last frame.
    seen: (f32, f32),
    /// Brings the selected row into view.
    pub reveal: bool,
    /// A part, chapter or scene was just added and selected.
    pub added: bool,
}

struct Rename {
    id: NodeId,
    title: String,
    started: bool,
}

/// Adds a part, chapter or scene after `at` and selects it. A new chapter gets a first scene.
pub fn add(cx: &mut Cx, at: Option<NodeId>, kind: NodeKind) -> bool {
    let (parent, index) = tree::place_after(&tree::rows(cx.book), at, kind);
    let label = match kind {
        NodeKind::Part => "add part",
        NodeKind::Chapter => "add chapter",
        NodeKind::Scene => "add scene",
    };
    let new = cx.edit(label, |b| {
        let id = b.add_node(parent, index, kind, "").ok()?;
        if kind == NodeKind::Chapter {
            b.add_node(Some(id), 0, NodeKind::Scene, "").ok()?;
        }
        Some(id)
    });
    cx.nav.node = new.or(cx.nav.node);
    new.is_some()
}

impl Binder {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row]) {
        let t = cx.theme;
        widgets::search(ui, &t, tr("Search titles"), tr("Search titles"), &mut self.query);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.spacing_mut().button_padding.x = 7.0;
            for (kind, label, name, shortcut) in [
                (NodeKind::Scene, tr("Scene"), tr("New scene"), Some(NEW_SCENE)),
                (NodeKind::Chapter, tr("Chapter"), tr("New chapter"), Some(NEW_CHAPTER)),
                (NodeKind::Part, tr("Part"), tr("New part"), None),
            ] {
                if widgets::quiet_named(ui, &t, icons::PLUS, label, name, shortcut).clicked() {
                    self.added |= add(cx, cx.nav.node, kind);
                }
            }
        });

        let shown = self.shown(cx, rows);
        let trash = self.trash_panel(ui, cx);
        self.list(ui, cx, rows, &shown, trash);
        self.ask(ui.ctx(), cx);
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
        let language = cx.book.language;
        let wanted = lang::lower(language, self.query.trim());
        let hits: Option<Vec<bool>> = (!wanted.is_empty()).then(|| {
            let hit =
                |r: &Row| lang::lower(language, &node_name(cx.book.node(r.id), r.number)).contains(&wanted);
            rows.iter().map(hit).collect()
        });
        tree::visible(rows, &self.closed, hits.as_deref())
    }

    fn list(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row], shown: &[Row], trash: Rect) {
        let t = cx.theme;
        let area = ui.available_rect_before_wrap();
        let id = Id::unique("binder-tree");
        let tree = ui.interact(area, id, Sense::focusable_noninteractive());
        tree.widget_info(|| WidgetInfo::labeled(Role::Tree, true, tr("Manuscript")));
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
        let out = scroll.show_rows(ui, ROW, shown.len(), |ui, range| {
            let top = ui.max_rect().top() - range.start as f32 * ROW;
            for r in &shown[range] {
                renaming |= self.row(ui, cx, rows, shown, r);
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

    /// Draws one row. Returns whether its title is being edited.
    fn row(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row], shown: &[Row], r: &Row) -> bool {
        let t = cx.theme;
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        let node = cx.book.node(r.id).clone();
        let name = node_name(&node, r.number);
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
            let label = format!("{} {name}", if closed { tr("Open") } else { tr("Close") });
            c.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
            if c.clicked() && !self.closed.remove(&r.id) {
                self.closed.insert(r.id);
            }
        }
        let left = x + 22.0;
        if self.rename.as_ref().is_some_and(|n| n.id == r.id) {
            self.rename_field(ui, cx, Rect::from_min_max(pos2(left - 6.0, body.top()), body.max));
            return true;
        }

        let mut right = rect.right() - 8.0;
        if (scene && hovered) || (!scene && r.children > 0) {
            let words = widgets::number(cx.counts.words(cx.book, r.id));
            let g = widgets::line(ui, widgets::text(words, 11.5, 450.0, t.muted), 80.0);
            right -= g.size().x;
            widgets::paint_line(ui, right, y, g);
            right -= 8.0;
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

        let untitled = node.title.is_empty() && (scene || r.number.is_none());
        let color = if untitled || node.exclude { t.muted } else { t.text };
        let mut left = left;
        if r.kind == NodeKind::Chapter
            && !node.title.is_empty()
            && let Some(n) = r.number
        {
            let g = widgets::line(ui, widgets::text(n.to_string(), 12.5, 500.0, t.muted), 40.0);
            left = widgets::paint_line(ui, left, y, g) + 8.0;
        }
        let (size, weight) = if scene { (13.0, 450.0) } else { (13.0, 600.0) };
        let mut title = widgets::text(&name, size, weight, color);
        if untitled {
            title = title.italics();
        }
        let g = widgets::line(ui, title, right - left - 4.0);
        let cut = g.elided;
        widgets::paint_line(ui, left, y, g);

        self.react(ui, cx, rows, shown, r, resp, cut.then_some(name));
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
        full_name: Option<String>,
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
            if widgets::menu_item(ui, &t, icons::COPY, tr("Duplicate"), None).clicked() {
                let parent = r.up.map(|u| shown[u].id);
                let new = cx.edit("duplicate", |b| tree::duplicate(b, r.id, parent, r.index + 1));
                cx.nav.node = new.or(cx.nav.node);
            }
            widgets::menu_line(ui, &t);
            for (kind, icon, name) in [
                (NodeKind::Scene, icons::FILE_PLUS, tr("New scene")),
                (NodeKind::Chapter, icons::BOOKMARK, tr("New chapter")),
                (NodeKind::Part, icons::LAYERS, tr("New part")),
            ] {
                if widgets::menu_item(ui, &t, icon, name, None).clicked() {
                    self.added |= add(cx, Some(r.id), kind);
                }
            }
            widgets::menu_line(ui, &t);
            let exclude = cx.book.node(r.id).exclude;
            let icon = if exclude { icons::SQUARE } else { icons::SQUARE_CHECK };
            if widgets::menu_item(ui, &t, icon, tr("Include in export"), None).clicked() {
                cx.edit("include in export", |b| b.node_mut(r.id).exclude = !exclude);
            }
            if widgets::menu_item(ui, &t, icons::CAMERA, tr("Take snapshot…"), None).clicked() {
                cx.commands.push(Command::Snapshots(Some(r.id)));
            }
            widgets::menu_line(ui, &t);
            if widgets::menu_danger(ui, &t, icons::TRASH_2, tr("Move to trash")).clicked() {
                self.trash(cx, rows, r.id);
            }
        });
        if let Some(name) = full_name.filter(|_| self.drag.is_none()) {
            resp.on_hover_text(name);
        }
    }

    // --- renaming --------------------------------------------------------------------------

    fn start_rename(&mut self, cx: &Cx, id: NodeId) {
        if let Some(n) = cx.book.get(id) {
            self.rename = Some(Rename { id, title: n.title.clone(), started: false });
        }
    }

    fn rename_field(&mut self, ui: &mut Ui, cx: &mut Cx, rect: Rect) {
        let Some(rename) = &mut self.rename else { return };
        let edit = TextEdit::singleline(&mut rename.title)
            .margin(Margin::symmetric(5, 4))
            .desired_width(rect.width());
        // In a ui of its own, so that the rows below stay where they are.
        let middle = Layout::left_to_right(Align::Center);
        let mut over = ui.new_child(UiBuilder::new().max_rect(rect).layout(middle));
        over.spacing_mut().interact_size.y = rect.height();
        let r = over.add(edit);
        r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, tr("Title")));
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

    fn finish_rename(&mut self, cx: &mut Cx) {
        let Some(r) = self.rename.take() else { return };
        let title = r.title.trim();
        if cx.book.get(r.id).is_some_and(|n| n.title != title) {
            cx.edit("rename", |b| b.node_mut(r.id).title = title.into());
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
            node_name(cx.book.node(dragged), shown.iter().find(|r| r.id == dragged).and_then(|r| r.number));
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

    fn drop(&mut self, cx: &mut Cx, id: NodeId, d: Drop) {
        let siblings = cx.book.children(d.parent);
        let old = siblings.iter().position(|n| *n == id);
        let end = d.index.min(siblings.len());
        if old.is_some_and(|o| end == o || end == o + 1) {
            return;
        }
        if let Some(p) = d.parent {
            self.closed.remove(&p);
        }
        if let Err(e) = cx.edit("move", |b| b.move_node(id, d.parent, d.index)) {
            cx.say(e.to_string());
        }
    }

    // --- trash -----------------------------------------------------------------------------

    fn trash(&mut self, cx: &mut Cx, rows: &[Row], id: NodeId) {
        let Some(at) = tree::find(rows, id) else { return };
        let gone = tree::branch(rows, at);
        if cx.nav.node.and_then(|n| tree::find(rows, n)).is_some_and(|n| gone.contains(&n)) {
            let beside = |r: &&Row| r.up == rows[at].up;
            let next = rows.get(gone.end).filter(beside);
            let next = next.or_else(|| rows[..at].iter().rev().find(beside));
            let next = next.or(rows[at].up.map(|u| &rows[u])).or(rows.get(gone.end));
            cx.nav.node = next.map(|r| r.id);
        }
        self.origins.insert(id, (rows[at].up.map(|u| rows[u].id), rows[at].index));
        cx.edit("move to trash", |b| b.trash_node(id));
        cx.say(tr("Moved to the trash"));
    }

    fn restore(&mut self, cx: &mut Cx, id: NodeId) {
        let kind = cx.book.node(id).kind;
        let old = self.origins.remove(&id);
        let old = old.filter(|(p, _)| p.is_none_or(|p| cx.book.get(p).is_some() && cx.book.is_live(p)));
        let (parent, index) = old.unwrap_or_else(|| tree::place_after(&tree::rows(cx.book), None, kind));
        match cx.edit("restore", |b| b.move_node(id, parent, index)) {
            Ok(()) => cx.nav.node = Some(id),
            Err(e) => cx.say(e.to_string()),
        }
    }

    /// Returns where the trash is on screen, as a place to drop things.
    fn trash_panel(&mut self, ui: &mut Ui, cx: &mut Cx) -> Rect {
        let t = cx.theme;
        let trashed = cx.book.trash().to_vec();
        let frame = Frame::new().inner_margin(Margin { top: 6, ..Margin::ZERO });
        let r = Panel::bottom("trash").resizable(false).frame(frame).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
            let over = self.drag.is_some() && ui.rect_contains_pointer(rect);
            if over || r.hovered() || r.has_focus() {
                ui.painter().rect_filled(rect, 7.0, if over { t.selection } else { t.hover });
            }
            let y = rect.center().y;
            let icon = widgets::line(ui, widgets::text(icons::TRASH_2, 14.0, 400.0, t.muted), 20.0);
            widgets::paint_line(ui, rect.left() + 6.0, y, icon);
            let label = widgets::line(ui, widgets::text(tr("Trash"), 13.0, 500.0, t.muted), 150.0);
            widgets::paint_line(ui, rect.left() + 28.0, y, label);
            if !trashed.is_empty() {
                let n = widgets::text(trashed.len().to_string(), 11.5, 450.0, t.muted);
                let n = widgets::line(ui, n, 60.0);
                widgets::paint_line(ui, rect.right() - 8.0 - n.size().x, y, n);
            }
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, tr("Trash")));
            if r.clicked() {
                self.trash_open = !self.trash_open;
            }
            if self.trash_open {
                self.trash_list(ui, cx, &trashed, &t);
            }
        });
        r.response.rect
    }

    fn trash_list(&mut self, ui: &mut Ui, cx: &mut Cx, trashed: &[NodeId], t: &Theme) {
        if trashed.is_empty() {
            ui.label(widgets::text(tr("The trash is empty."), 12.5, 400.0, t.muted));
            return;
        }
        ScrollArea::vertical().id_salt("trash").max_height(150.0).show(ui, |ui| {
            for id in trashed.iter().rev() {
                let name = node_name(cx.book.node(*id), None);
                ui.horizontal(|ui| {
                    let room = ui.available_width() - 40.0;
                    let g = widgets::line(ui, widgets::text(&name, 13.0, 450.0, t.text), room - 28.0);
                    let (rect, _) = ui.allocate_exact_size(vec2(room, ROW), Sense::hover());
                    widgets::paint_line(ui, rect.left() + 28.0, rect.center().y, g);
                    let hint = format!("{} {name}", tr("Restore"));
                    if widgets::icon_button(ui, t, icons::ARCHIVE_RESTORE, &hint, false).clicked() {
                        self.restore(cx, *id);
                    }
                });
            }
        });
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            if widgets::quiet(ui, t, "", tr("Empty trash…")).clicked() {
                self.asking = true;
            }
        });
    }

    fn ask(&mut self, ctx: &Context, cx: &mut Cx) {
        if !self.asking {
            return;
        }
        let words: usize = cx.book.trash().to_vec().iter().map(|id| cx.counts.words(cx.book, *id)).sum();
        let body = format!(
            "{} {} {}",
            tr("Everything in the trash is deleted for good, together with its notes:"),
            widgets::number(words),
            tr("words.")
        );
        let head = tr("Empty the trash?");
        if let Some(yes) = widgets::confirm(ctx, &cx.theme, "empty-trash", head, &body, tr("Empty trash")) {
            self.asking = false;
            if yes {
                cx.edit("empty trash", |b| b.empty_trash());
                self.origins.clear();
            }
        }
    }
}

const RENAME: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::F2);
