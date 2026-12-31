//! The side panel with everything about what is selected: `scene`, `stretch` (books, parts,
//! chapters), `thread` (people, places, plotlines) and `note` (notes and links).

pub mod facts;
mod note;
mod scene;
mod stretch;
mod thread;

use super::{LoomView, card, layer::Target};
use crate::{
    cx::{Command, Cx},
    i18n::tr,
    icons,
    theme::Theme,
    tree, widgets,
};
use eframe::egui::*;
use facts::{Facts, Tally};
use loom_core::{
    Book, NodeId, NodeKind,
    story::{Story, ThreadId},
};
use std::rc::Rc;

/// How many people and plots are listed.
const TOP: usize = 5;

impl LoomView {
    pub(super) fn panel(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Rc<Story>) {
        let Some(target) = self.about else { return };
        self.panel_head(ui, cx, story, target);
        let foot = Panel::bottom("loom-panel-foot").resizable(false).show_separator_line(false);
        foot.frame(Frame::new().inner_margin(Margin { top: 10, ..Margin::ZERO }))
            .show(ui, |ui| ui.vertical_centered_justified(|ui| self.panel_foot(ui, cx, story, target)));
        // Everything has its own fields with their own cursor, and its own place.
        ScrollArea::vertical().id_salt(target).auto_shrink([false, false]).show(ui, |ui| {
            ui.push_id(target, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                match target {
                    Target::Node(id) if story.position(id).is_some() => self.scene(ui, cx, story, id),
                    Target::Node(id) => self.stretch(ui, cx, story, id),
                    Target::Thread(id) | Target::Crossing(id, _) => self.thread(ui, cx, story, id),
                    Target::Note(id) => self.note(ui, cx, story, id),
                    Target::Link(id) => self.link(ui, cx, id),
                }
                ui.add_space(12.0);
            });
        });
    }

    fn panel_head(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Story, target: Target) {
        let t = cx.theme;
        let (icon, name) = match target {
            Target::Node(id) => {
                let kind = cx.book.get(id).map_or(NodeKind::Scene, |n| n.kind);
                let icon = match kind {
                    NodeKind::Volume => icons::BOOK_OPEN,
                    NodeKind::Part | NodeKind::Chapter => icons::BOOKMARK,
                    NodeKind::Scene => icons::FEATHER,
                };
                (icon, tree::kind_name(kind))
            }
            Target::Thread(id) | Target::Crossing(id, _) => {
                let name = match id {
                    ThreadId::Plotline(_) => tr("Plotline"),
                    ThreadId::Character(_) => tr("Character##person in the story"),
                    ThreadId::Place(_) => tr("Place##in the story"),
                };
                (card::icon_of(id), name)
            }
            Target::Note(_) => (icons::STICKY_NOTE, tr("Note##on the story")),
            Target::Link(_) => (icons::LINK_2, tr("Cause and effect")),
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(widgets::text(icon, 14.0, 500.0, t.accent));
            ui.label(widgets::text(name, 12.0, 600.0, t.muted));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                if widgets::icon_button(ui, &t, icons::X, tr("Close"), false).clicked() {
                    self.selected = None;
                }
                if matches!(target, Target::Node(_)) {
                    for (icon, hint, on) in [
                        (icons::CHEVRON_RIGHT, tr("Next##scene, chapter or book"), true),
                        (icons::CHEVRON_LEFT, tr("Previous##scene, chapter or book"), false),
                    ] {
                        if widgets::icon_button(ui, &t, icon, hint, false).clicked() {
                            self.turn_page(cx, story, on);
                        }
                    }
                }
            });
        });
        ui.add_space(2.0);
    }

    /// The main action for what is selected. It stays in sight below everything else.
    fn panel_foot(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Story, target: Target) {
        let t = cx.theme;
        match target {
            Target::Node(id) if story.position(id).is_some() => {
                if widgets::primary(ui, &t, icons::PEN_LINE, tr("Open in the editor")).clicked() {
                    cx.commands.push(Command::Write(id));
                }
            }
            Target::Node(id) if cx.book.is_series() && cx.book.volumes().contains(&id) => {
                if self.hidden.len() + 1 == cx.book.volumes().len() {
                    if widgets::secondary(ui, &t, icons::LIBRARY, tr("Show all books")).clicked() {
                        self.hidden.clear();
                    }
                } else if widgets::primary(ui, &t, icons::EYE, tr("Show only this book")).clicked() {
                    self.only_book(cx, id);
                }
            }
            Target::Node(_) => {
                if widgets::secondary(ui, &t, icons::ZOOM_IN, tr("Fill the window")).clicked() {
                    self.close_up(cx, target);
                }
            }
            Target::Thread(ThreadId::Character(id) | ThreadId::Place(id)) => {
                if widgets::primary(ui, &t, icons::NOTEBOOK_PEN, tr("Open the sheet")).clicked() {
                    cx.commands.push(Command::OpenSheet(id));
                }
            }
            Target::Note(_) | Target::Link(_)
                if widgets::secondary(ui, &t, icons::ZOOM_IN, tr("Show its scenes")).clicked() =>
            {
                self.close_up(cx, target);
            }
            _ => {}
        }
    }

    fn facts(&mut self, story: &Rc<Story>, target: Target) -> Rc<Facts> {
        if let Some((s, about, facts)) = &self.facts
            && Rc::ptr_eq(s, story)
            && *about == target
        {
            return facts.clone();
        }
        let facts = Rc::new(Facts::of(story, target));
        self.facts = Some((story.clone(), target, facts.clone()));
        facts
    }

    /// Goes to another place from the panel, also if its book is switched off.
    fn follow_to(&mut self, cx: &mut Cx, id: NodeId) {
        if cx.book.is_live(id) {
            self.hidden.remove(&cx.book.volume_of(id));
        }
        self.select(cx, Some(Target::Node(id)));
        self.reveal = true;
    }

    /// People or plots with bars for the number of their scenes. A click selects one.
    fn tally(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Story, heading: &str, list: &Tally) {
        let t = cx.theme;
        let Some(most) = list.first().map(|l| l.1) else { return };
        section(ui, &t, heading);
        ui.spacing_mut().item_spacing.y = 0.0;
        for (id, count) in list.iter().take(TOP) {
            let Some(thread) = story.thread(*id) else { continue };
            let color = t.tint(thread.color);
            let r =
                bar_row(ui, &t, color, None, &card::named(&thread.name), *count, *count as f32 / most as f32);
            if r.clicked() {
                self.select(cx, Some(Target::Thread(*id)));
            }
        }
        ui.spacing_mut().item_spacing.y = 5.0;
    }
}

/// A small heading with room above it.
fn section(ui: &mut Ui, t: &Theme, name: &str) {
    ui.add_space(5.0);
    widgets::section(ui, t, name);
}

/// A line of the panel that can be clicked: a dot or a numeral, a name, and a bar with a
/// number.
fn bar_row(
    ui: &mut Ui,
    t: &Theme,
    color: Color32,
    numeral: Option<usize>,
    name: &str,
    count: usize,
    part: f32,
) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 25.0), Sense::click());
    if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 6.0, t.hover);
    }
    let y = rect.center().y;
    let sign = pos2(rect.left() + 9.0, y);
    match numeral {
        Some(n) => {
            ui.painter().circle_filled(sign, 7.5, color);
            card::numeral(ui.painter(), sign, n, 10.0, t.raised);
        }
        None => _ = ui.painter().circle_filled(sign, 4.0, color),
    }
    let number = widgets::line(ui, widgets::text(widgets::number(count), 12.0, 500.0, t.muted), 60.0);
    let end = rect.right() - 6.0;
    let right = end - number.size().x;
    widgets::paint_line(ui, right, y, number);
    let bar = Rect::from_x_y_ranges(
        rect.left() + rect.width() * 0.56..=(end - 34.0).max(rect.left() + rect.width() * 0.56 + 4.0),
        y - 2.5..=y + 2.5,
    );
    ui.painter().rect_filled(bar, 2.5, t.line.gamma_multiply(0.7));
    if part > 0.0 {
        let long = (bar.width() * part.min(1.0)).max(4.0);
        ui.painter().rect_filled(bar.with_max_x(bar.left() + long), 2.5, color);
    }
    let left = rect.left() + 21.0;
    widgets::paint_line(
        ui,
        left,
        y,
        widgets::line(ui, widgets::text(name, 12.5, 500.0, t.text), bar.left() - left - 8.0),
    );
    let label = tr!("Show: {name}, {n}##how many scenes", name = name, n = widgets::number(count));
    r.widget_info(|| WidgetInfo::labeled(Role::Link, true, &label));
    r.on_hover_cursor(CursorIcon::PointingHand)
}

/// A line of the panel that leads to a scene or note: a word or sign before it, the name, and
/// a second line if there is something to say.
fn way_row(ui: &mut Ui, t: &Theme, sign: RichText, indent: f32, name: &str, more: &str) -> Response {
    let height = if more.is_empty() { 27.0 } else { 42.0 };
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 6.0, t.hover);
    }
    let y = rect.top() + 13.5;
    widgets::paint_line(ui, rect.left() + 4.0, y, widgets::line(ui, sign, indent));
    let left = rect.left() + indent;
    let room = rect.right() - left - 22.0;
    widgets::paint_line(ui, left, y, widgets::line(ui, widgets::text(name, 13.0, 550.0, t.text), room));
    if !more.is_empty() {
        let more = widgets::line(ui, widgets::text(more, 12.0, 400.0, t.muted), room);
        widgets::paint_line(ui, left, y + 16.0, more);
    }
    let arrow = pos2(rect.right() - 9.0, rect.center().y);
    let ink = if r.hovered() { t.accent } else { t.faint };
    ui.painter().text(arrow, Align2::CENTER_CENTER, icons::CHEVRON_RIGHT, FontId::proportional(12.0), ink);
    r.widget_info(|| WidgetInfo::labeled(Role::Link, true, tr!("Go to: {name}", name = name)));
    r.on_hover_cursor(CursorIcon::PointingHand)
}

/// A title in the typeface of the book, changed in place. `label` names the undo step.
fn title(
    ui: &mut Ui,
    cx: &mut Cx,
    label: &'static str,
    hint: &str,
    get: impl Fn(&mut Book) -> Option<&mut String>,
) {
    let Some(mut value) = get(cx.book).map(|s| s.clone()) else { return };
    let r = widgets::title_input(ui, &cx.theme, tr("Title"), hint, &mut value, 20.0);
    changed(cx, &r, label, value, get);
}
/// A longer text, changed in place.
fn long(
    ui: &mut Ui,
    cx: &mut Cx,
    (label, name, hint): (&'static str, &str, &str),
    rows: usize,
    get: impl Fn(&mut Book) -> Option<&mut String>,
) {
    let Some(mut value) = get(cx.book).map(|s| s.clone()) else { return };
    let r = widgets::area(ui, name, hint, &mut value, rows);
    changed(cx, &r, label, value, get);
}
fn changed(
    cx: &mut Cx,
    r: &Response,
    label: &'static str,
    value: String,
    get: impl Fn(&mut Book) -> Option<&mut String>,
) {
    if r.changed() {
        cx.edit_run(label, None, |b| {
            if let Some(s) = get(b) {
                *s = value;
            }
        });
    }
    if r.lost_focus() {
        cx.history.end_run();
    }
}
