//! Kept versions of scenes: take, compare, restore.

mod changes;

use crate::tree::{self, titles};
use crate::{
    clock,
    cx::Cx,
    i18n::{count, tr, within},
    icons,
    theme::{Theme, mix, serif},
    widgets::{self, line, number, paint_line, text},
};
use changes::{Block, Scene, State};
use eframe::egui::{text::LayoutJob, *};
use loom_core::{
    Book, NodeId, NodeKind, Snapshot, SnapshotId,
    compare::{Change, Line},
    snapshots,
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{Duration, Instant},
};

/// Time per frame for comparing, so that a long book opens at once.
const BUDGET: Duration = Duration::from_millis(6);

pub struct Snapshots {
    /// Only versions of this part, chapter or scene; `None` is the whole book.
    node: Option<NodeId>,
    /// What can be chosen for `node`, from the book down to the scene.
    scopes: Vec<(Option<NodeId>, &'static str)>,
    name: String,
    selected: Option<SnapshotId>,
    /// The version, scope and revision that `scenes` compares.
    compared: Option<(SnapshotId, Option<NodeId>, u64)>,
    scenes: Vec<Scene>,
    open: HashSet<NodeId>,
    /// Folded paragraphs the author wants to see, by scene and block.
    unfolded: HashSet<(NodeId, usize)>,
    /// Heights of paragraphs that were laid out, for this width.
    heights: HashMap<(NodeId, usize, usize), f32>,
    width: f32,
    deleting: Option<SnapshotId>,
    write_name: bool,
}

impl Snapshots {
    pub fn new(node: Option<NodeId>) -> Self {
        Self {
            node,
            scopes: vec![],
            name: String::new(),
            selected: None,
            compared: None,
            scenes: vec![],
            open: HashSet::new(),
            unfolded: HashSet::new(),
            heights: HashMap::new(),
            width: 0.0,
            deleting: None,
            write_name: false,
        }
    }

    pub fn ui(&mut self, ctx: &Context, cx: &mut Cx) -> bool {
        if self.scopes.is_empty() {
            self.scopes = scopes(cx.book, self.node.or(cx.nav.node));
            self.node = self.node.filter(|id| cx.book.is_live(*id));
        }
        let versions = self.versions(cx.book);
        if self.selected.is_none_or(|id| versions.iter().all(|v| v.id != id)) {
            self.selected = versions.first().map(|v| v.id);
        }
        self.compare(ctx, cx, &versions);
        let height = (ctx.content_rect().height() - 110.0).clamp(300.0, 660.0);
        let open = widgets::dialog(ctx, "snapshots", 980.0, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
            let split = rect.left() + (rect.width() * 0.3).clamp(236.0, 290.0);
            ui.painter().vline(split, rect.y_range(), Stroke::new(1.0, cx.theme.line));
            let left = rect.with_max_x(split - 16.0);
            ui.scope_builder(UiBuilder::new().id_salt("left").max_rect(left), |ui| {
                self.left(ui, cx, &versions);
            });
            let right = rect.with_min_x(split + 18.0);
            let mut child = UiBuilder::new().id_salt("right").max_rect(right);
            child.layout = Some(Layout::top_down(Align::Min));
            ui.scope_builder(child, |ui| self.right(ui, cx, &versions)).inner
        });
        self.ask(ctx, cx);
        open == Some(true)
    }

    /// The versions that hold something of the chosen part of the book, newest first.
    fn versions(&self, book: &Book) -> Vec<Arc<Snapshot>> {
        let inside = self.inside(book);
        let wanted = |v: &&Arc<Snapshot>| {
            inside.as_ref().is_none_or(|ids| v.scenes.iter().any(|s| ids.contains(&s.0)))
        };
        book.snapshots.iter().rev().filter(wanted).cloned().collect()
    }
    fn inside(&self, book: &Book) -> Option<HashSet<NodeId>> {
        let id = self.node.filter(|id| book.get(*id).is_some())?;
        Some(book.scenes_in(id).into_iter().collect())
    }

    fn compare(&mut self, ctx: &Context, cx: &Cx, versions: &[Arc<Snapshot>]) {
        let Some(version) = versions.iter().find(|v| Some(v.id) == self.selected) else {
            (self.compared, self.scenes) = (None, vec![]);
            return;
        };
        let wanted = (version.id, self.node, *cx.revision);
        if self.compared != Some(wanted) {
            self.compared = Some(wanted);
            self.scenes = changes::scenes(cx.book, version, self.inside(cx.book).as_ref());
            self.open = self.scenes.iter().take(1).map(|s| s.id).collect();
            self.unfolded.clear();
            self.heights.clear();
        }
        let start = Instant::now();
        for s in self.scenes.iter_mut().filter(|s| s.state != State::Same && s.diff.is_none()) {
            if start.elapsed() > BUDGET {
                ctx.request_repaint();
                break;
            }
            s.diff = Some(changes::diff(cx.book, version, s.id, s.state));
        }
    }

    // --- keeping and choosing --------------------------------------------------------------

    fn left(&mut self, ui: &mut Ui, cx: &mut Cx, versions: &[Arc<Snapshot>]) {
        let t = cx.theme;
        let name = |size| widgets::title(tr("Kept versions"), size, t.text);
        // Rather smaller than in two lines.
        let large = line(ui, name(21.0), f32::INFINITY).size().x <= ui.available_width();
        ui.label(name(if large { 21.0 } else { 17.0 }));
        let why = tr("Keep your text as it is now before you change a lot, and compare or go back later.");
        ui.label(text(why, 12.5, 400.0, t.muted));
        ui.add_space(4.0);
        if self.scopes.len() > 1 {
            let options: Vec<_> = self.scopes.iter().map(|(id, name)| (*id, "", *name)).collect();
            widgets::choice(ui, &t, tr("What to keep"), &mut self.node, &options);
        }
        let field = widgets::field(ui, tr("Name of the version"), tr("Name, if you like"), &mut self.name);
        let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let scenes = self.node.map_or_else(|| cx.book.scenes(), |id| cx.book.scenes_in(id));
        ui.add_enabled_ui(!scenes.is_empty(), |ui| {
            let keep = widgets::primary(ui, &t, icons::CAMERA, tr("Keep this version"));
            let what = self.node.and_then(|id| Some(titles(cx.book).get(&id)?.name.clone()));
            let keep = keep.on_hover_text(what.unwrap_or_else(|| tr("The text of the whole book").into()));
            if keep.clicked() || (enter && !scenes.is_empty()) {
                let name = std::mem::take(&mut self.name);
                let id = cx.edit("keep version", |b| snapshots::take(b, name.trim(), &clock::now(), &scenes));
                self.selected = Some(id);
                cx.say(tr("This version is kept."));
            }
        });
        ui.add_space(6.0);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for v in versions {
                self.version(ui, cx, v);
            }
        });
    }

    fn version(&mut self, ui: &mut Ui, cx: &mut Cx, v: &Snapshot) {
        let t = cx.theme;
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::click());
        let on = self.selected == Some(v.id);
        if ui.is_rect_visible(rect) {
            if on || r.hovered() || r.has_focus() {
                ui.painter().rect_filled(rect, 8.0, if on { t.selection } else { t.hover });
            }
            let holds = holds(v);
            let room = rect.width() - 20.0;
            let small = |s: &str, room| line(ui, text(s, 11.5, 450.0, t.muted), room);
            let mut below = holds;
            if !v.name.is_empty() {
                let when = clock::moment(&v.created);
                let both = format!("{when} · {below}");
                // The date alone, if there is no room for more.
                below = if small(&both, f32::INFINITY).size().x > room { when } else { both };
            }
            let x = rect.left() + 10.0;
            paint_line(ui, x, rect.top() + 17.0, line(ui, text(title(v), 13.0, 600.0, t.text), room));
            paint_line(ui, x, rect.top() + 35.0, small(&below, room));
        }
        r.widget_info(|| WidgetInfo::selected(Role::ListItem, true, on, title(v)));
        if r.clicked() || r.secondary_clicked() {
            self.selected = Some(v.id);
        }
        r.context_menu(|ui| {
            ui.set_min_width(190.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            if widgets::menu_item(ui, &t, icons::PENCIL, tr("Rename"), None).clicked() {
                self.write_name = true;
            }
            if widgets::menu_danger(ui, &t, icons::TRASH_2, tr("Delete…")).clicked() {
                self.deleting = Some(v.id);
            }
        });
    }

    fn ask(&mut self, ctx: &Context, cx: &mut Cx) {
        let Some(id) = self.deleting else { return };
        let Some(v) = cx.book.snapshots.iter().find(|v| v.id == id) else {
            self.deleting = None;
            return;
        };
        let head = tr!("Delete “{name}”?", name = title(v));
        let body = tr("Your book stays as it is. Only this kept version goes away; Undo brings it back.");
        let answer = widgets::confirm(ctx, &cx.theme, "delete version", &head, body, tr("Delete version"));
        if answer == Some(true) {
            cx.edit("delete version", |b| snapshots::remove(b, id));
        }
        if answer.is_some() {
            self.deleting = None;
        }
    }

    // --- comparing and going back ----------------------------------------------------------

    /// Returns whether the dialog stays open.
    fn right(&mut self, ui: &mut Ui, cx: &mut Cx, versions: &[Arc<Snapshot>]) -> bool {
        let t = cx.theme;
        let mut open = true;
        let corner = Rect::from_min_size(ui.max_rect().right_top() - vec2(30.0, 2.0), Vec2::splat(30.0));
        // Beside the title, so it must not push it down.
        let mut place = ui.new_child(UiBuilder::new().id_salt("close").max_rect(corner));
        open &= !widgets::icon_button(&mut place, &t, icons::X, tr("Close"), false).clicked();
        let Some(v) = versions.iter().find(|v| Some(v.id) == self.selected) else {
            let body = tr(
                "Keep one before you rewrite a scene. It will wait here, and you can see word by word what changed.",
            );
            widgets::empty(ui, &t, icons::HISTORY, tr("No version kept yet"), body, None);
            return open;
        };
        self.header(ui, cx, v);
        ui.add_space(4.0);
        let same = self.scenes.iter().filter(|s| s.state == State::Same).count();
        if same == self.scenes.len() {
            let body = tr("The text of today is the same as in this version.");
            widgets::empty(ui, &t, icons::CIRCLE_CHECK, tr("Nothing has changed"), body, None);
            return open;
        }
        let mut restore = None;
        ScrollArea::vertical().id_salt(v.id).auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            let width = ui.available_width() - 10.0;
            if std::mem::replace(&mut self.width, width) != width {
                self.heights.clear();
            }
            for i in 0..self.scenes.len() - same {
                if self.scene_head(ui, &t, i, width) {
                    restore = Some(self.scenes[i].id);
                }
                if self.open.contains(&self.scenes[i].id) {
                    self.scene_text(ui, &t, i, width);
                }
            }
            if same > 0 {
                ui.add_space(6.0);
                let line = count!(same, "{n} scene is the same", "{n} scenes are the same");
                ui.label(text(line, 12.5, 450.0, t.muted));
            }
        });
        if let Some(id) = restore {
            self.restore(cx, v, &[id]);
        }
        open
    }

    fn header(&mut self, ui: &mut Ui, cx: &mut Cx, v: &Snapshot) {
        let t = cx.theme;
        let mut name = v.name.clone();
        let r = ui
            .scope(|ui| {
                ui.set_max_width(ui.available_width() - 40.0);
                let hint = tr("Name this version");
                ui.push_id(v.id, |ui| widgets::title_input(ui, &t, tr("Version name"), hint, &mut name, 20.0))
                    .inner
            })
            .inner;
        if std::mem::take(&mut self.write_name) {
            r.request_focus();
        }
        if r.changed() {
            cx.edit_run("rename version", None, |b| {
                if let Some(v) = b.snapshots.iter_mut().find(|s| s.id == v.id) {
                    Arc::make_mut(v).name = name;
                }
            });
            // The texts are the same as before.
            if let Some(c) = &mut self.compared {
                c.2 = *cx.revision;
            }
        }
        if r.lost_focus() {
            cx.history.end_run();
        }
        let changed: Vec<NodeId> =
            self.scenes.iter().filter(|s| s.state != State::Same).map(|s| s.id).collect();
        ui.horizontal(|ui| {
            ui.label(text(clock::moment(&v.created), 12.5, 450.0, t.muted));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, &t, icons::TRASH_2, tr("Delete this version…"), false).clicked()
                {
                    self.deleting = Some(v.id);
                }
                ui.add_enabled_ui(!changed.is_empty(), |ui| {
                    let label =
                        if changed.len() == 1 { tr("Restore##verb") } else { tr("Restore everything") };
                    let r = widgets::secondary(ui, &t, icons::ROTATE_CCW, label);
                    let hint = tr("Today’s text is kept as a version first");
                    if r.on_hover_text(hint).clicked() {
                        self.restore(cx, v, &changed);
                    }
                });
            });
        });
        if !changed.is_empty() {
            let mut job = LayoutJob::default();
            for (s, change) in [
                (tr("Added since##words since this version"), Change::Added),
                ("   ", Change::Same),
                (tr("Removed since##words since this version"), Change::Removed),
            ] {
                styled(&t, s, change, 12.0).append_to(
                    &mut job,
                    ui.style(),
                    FontSelection::Default,
                    Align::Center,
                );
            }
            ui.label(job);
        }
    }

    /// Puts scenes back after keeping the text of today; both are one step to undo.
    fn restore(&mut self, cx: &mut Cx, v: &Snapshot, scenes: &[NodeId]) {
        let name = within(cx.book.language, || tr!("Before restoring “{name}”", name = title(v)));
        cx.edit("restore version", |b| {
            let today: Vec<NodeId> = scenes.iter().copied().filter(|id| b.get(*id).is_some()).collect();
            if !today.is_empty() {
                snapshots::take(b, &name, &clock::now(), &today);
            }
            for id in scenes {
                snapshots::restore(b, v.id, Some(*id));
            }
        });
        cx.say(tr("Done. The text you had until now is kept as a version, too."));
    }

    /// Title, words added and removed. Returns whether to restore the scene.
    fn scene_head(&mut self, ui: &mut Ui, t: &Theme, i: usize, width: f32) -> bool {
        let many = self.scenes.iter().filter(|s| s.state != State::Same).count() > 1;
        let s = &self.scenes[i];
        let (rect, r) = ui.allocate_exact_size(vec2(width, 38.0), Sense::click());
        if !ui.is_rect_visible(rect) {
            return false;
        }
        let open = self.open.contains(&s.id);
        ui.painter().rect_filled(rect, 8.0, if r.hovered() || r.has_focus() { t.hover } else { t.panel });
        let y = rect.center().y;
        let arrow = if open { icons::CHEVRON_DOWN } else { icons::CHEVRON_RIGHT };
        let at = pos2(rect.left() + 16.0, y);
        ui.painter().text(at, Align2::CENTER_CENTER, arrow, FontId::proportional(13.0), t.muted);
        let mut restore = false;
        let mut right = rect.right() - 6.0;
        if many {
            let place = Rect::from_min_max(pos2(right - 104.0, rect.top() + 4.0), pos2(right, rect.bottom()));
            let mut child = UiBuilder::new().id_salt(("restore", s.id)).max_rect(place);
            child.layout = Some(Layout::right_to_left(Align::Min));
            let button = ui.scope_builder(child, |ui| {
                let name = tr!("Restore {scene}", scene = s.title);
                widgets::quiet_named(ui, t, icons::ROTATE_CCW, tr("Restore##verb"), &name, None)
            });
            restore = button.inner.clicked();
            right = button.inner.rect.left() - 10.0;
        }
        let quiet = |s: String, color| line(ui, text(s, 12.0, 600.0, color), 200.0);
        match (&s.diff, s.state) {
            (_, State::Gone) => {
                let l = quiet(tr("no longer in the book").into(), t.accent);
                right -= l.size().x;
                paint_line(ui, right, y, l);
            }
            (Some(d), _) if d.added + d.removed > 0 => {
                for (n, sign, color) in [(d.removed, "−", t.danger), (d.added, "+", t.good)] {
                    if n > 0 {
                        let l = quiet(format!("{sign}{}", number(n)), color);
                        right -= l.size().x;
                        paint_line(ui, right, y, l);
                        right -= 8.0;
                    }
                }
            }
            (Some(_), _) => {
                let what = if s.was.is_some() {
                    tr("another title##changed since")
                } else {
                    tr("another look##only the format has changed")
                };
                let l = quiet(what.into(), t.muted);
                right -= l.size().x;
                paint_line(ui, right, y, l);
            }
            _ => {}
        }
        let left = rect.left() + 30.0;
        paint_line(ui, left, y, line(ui, text(&s.title, 13.5, 600.0, t.text), right - 12.0 - left));
        r.widget_info(|| WidgetInfo::selected(Role::Button, true, open, &s.title));
        if r.clicked() {
            let id = s.id;
            if !self.open.remove(&id) {
                self.open.insert(id);
            }
        }
        restore
    }

    fn scene_text(&mut self, ui: &mut Ui, t: &Theme, i: usize, width: f32) {
        let s = &self.scenes[i];
        let Some(diff) = &s.diff else { return };
        if let Some(was) = &s.was {
            ui.label(text(tr!("The title was “{title}”", title = was), 12.5, 450.0, t.muted));
        }
        let silent = diff.added + diff.removed == 0 && s.state == State::Changed;
        if silent && s.was.is_none() {
            let only = tr("The words are the same. Only their look or the punctuation changed.");
            ui.label(text(only, 12.5, 450.0, t.muted));
        }
        for (n, block) in diff.blocks.iter().enumerate() {
            match block {
                Block::Line(l) => paragraph(ui, t, l, width, self.heights.entry((s.id, n, 0)).or_default()),
                Block::Fold(lines) if self.unfolded.contains(&(s.id, n)) => {
                    for (k, l) in lines.iter().enumerate() {
                        paragraph(ui, t, l, width, self.heights.entry((s.id, n, k)).or_default());
                    }
                }
                Block::Fold(lines) => {
                    let label = count!(
                        lines.len(),
                        "{n} paragraph without a change",
                        "{n} paragraphs without a change"
                    );
                    if widgets::quiet(ui, t, icons::ELLIPSIS, &label).clicked() {
                        self.unfolded.insert((s.id, n));
                    }
                }
            }
        }
        ui.add_space(10.0);
    }
}

/// `height` is the one of the last frame, or 0; what is out of view only takes its space.
fn paragraph(ui: &mut Ui, t: &Theme, l: &Line, width: f32, height: &mut f32) {
    if *height > 0.0 {
        let (rect, _) = ui.allocate_exact_size(vec2(width, *height), Sense::hover());
        if ui.is_rect_visible(rect) {
            let galley = laid(ui, t, l, width);
            ui.painter().galley(rect.min + vec2(12.0, 0.0), galley, t.text);
        }
        return;
    }
    let galley = laid(ui, t, l, width);
    *height = galley.size().y;
    let (rect, _) = ui.allocate_exact_size(vec2(width, *height), Sense::hover());
    ui.painter().galley(rect.min + vec2(12.0, 0.0), galley, t.text);
}

fn laid(ui: &Ui, t: &Theme, l: &Line, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::default();
    job.wrap.max_width = width - 24.0;
    for (i, (change, s)) in l.iter().enumerate() {
        if i > 0 && l[i - 1].0 != Change::Same && *change != Change::Same && !l[i - 1].1.ends_with(' ') {
            styled(t, " ", Change::Same, 10.0).append_to(
                &mut job,
                ui.style(),
                FontSelection::Default,
                Align::Center,
            );
        }
        // An empty paragraph that came or went would not be seen.
        let s = if s.is_empty() && *change != Change::Same { "¶" } else { s };
        let s = styled(t, s, *change, 14.5).font(FontId::new(14.5, serif())).line_height(Some(23.0));
        s.append_to(&mut job, ui.style(), FontSelection::Default, Align::Center);
    }
    ui.fonts_mut(|f| f.layout_job(job))
}

fn styled(t: &Theme, s: &str, change: Change, size: f32) -> RichText {
    match change {
        Change::Same => text(s, size, 400.0, t.text),
        Change::Added => text(s, size, 400.0, t.text).background_color(mix(t.raised, t.good, 0.26)),
        Change::Removed => text(s, size, 400.0, mix(t.muted, t.danger, 0.55)).strikethrough(),
    }
}

/// The whole book and what is around a node, down to itself.
fn scopes(book: &Book, node: Option<NodeId>) -> Vec<(Option<NodeId>, &'static str)> {
    let mut out = vec![];
    let mut at = node.filter(|id| book.is_live(*id));
    while let Some(id) = at {
        let kind = book.node(id).kind;
        if kind != NodeKind::Volume || book.is_series() {
            out.push((Some(id), tree::kind_name(kind)));
        }
        at = book.parent(id);
    }
    out.push((None, tr("Whole book")));
    out.reverse();
    out
}

/// Its name, or when it was kept.
fn title(v: &Snapshot) -> String {
    if v.name.trim().is_empty() { clock::moment(&v.created) } else { v.name.clone() }
}
fn holds(v: &Snapshot) -> String {
    match v.scenes.as_slice() {
        [(_, title, _)] if !title.trim().is_empty() => title.clone(),
        all => count!(all.len(), "{n} scene", "{n} scenes"),
    }
}
