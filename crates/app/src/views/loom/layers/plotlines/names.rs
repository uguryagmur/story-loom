//! The names of the plotlines on the left: selecting, naming, colouring and deleting them.

use super::{LANE, Plotlines};
use crate::{
    cx::Cx,
    i18n::{count, tr},
    icons,
    views::loom::{
        card,
        layer::{Layer, Stage, Target},
    },
    widgets,
};
use eframe::egui::*;
use loom_core::{
    Named, PlotlineId, Rgb,
    story::{Thread, ThreadId},
};

/// A name that is being typed.
pub(super) struct Naming {
    /// `None` for a plotline that is made once it has its name.
    pub line: Option<PlotlineId>,
    text: String,
    /// Just opened: the keyboard has to come here.
    fresh: bool,
}

pub(super) fn name_of(thread: &Thread) -> &str {
    if thread.name.trim().is_empty() { tr("Without a name") } else { &thread.name }
}

impl Plotlines {
    pub(super) fn name_new(&mut self) {
        self.naming = Some(Naming { line: None, text: String::new(), fresh: true });
    }

    pub(super) fn names(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage) {
        if let Some(Target::Thread(ThreadId::Plotline(line))) = stage.selected
            && self.kept != Some(line)
        {
            self.keep(line);
            ui.ctx().request_repaint();
        }
        self.ask(ui.ctx(), cx);
        if self.lanes.is_empty() && self.naming.is_none() {
            return self.invite(ui, cx, stage);
        }
        if self.above() > 0 {
            self.name_field(ui, cx, stage.body.top() + LANE / 2.0, Rgb::nth(cx.book.plotlines.len()), stage);
        }
        for (lane, line, thread) in self.shown(stage) {
            let y = self.middle(stage, lane);
            if self.naming.as_ref().is_some_and(|n| n.line == Some(line)) {
                self.name_field(ui, cx, y, thread.color, stage);
            } else {
                self.name(ui, cx, stage, line, thread, y);
            }
        }
    }

    /// What stands here while there is no plotline: what they are for, and the first step.
    fn invite(&mut self, ui: &mut Ui, cx: &Cx, stage: &Stage) {
        let t = &cx.theme;
        let body = stage.body.with_min_x(stage.body.left() + 6.0);
        ui.scope_builder(UiBuilder::new().id_salt("invite").max_rect(body), |ui| {
            ui.set_clip_rect(stage.clip);
            ui.horizontal_centered(|ui| {
                if widgets::quiet(ui, t, icons::PLUS, tr("New plotline")).clicked() {
                    self.name_new();
                }
                let text = widgets::text(self.empty(), 13.0, 400.0, t.muted);
                ui.add(Label::new(text).truncate());
            });
        });
    }

    fn name(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage, line: PlotlineId, thread: &Thread, y: f32) {
        let t = &stage.t;
        let row = Rect::from_x_y_ranges(stage.head.x_range(), Rangef::point(y).expand(LANE / 2.0));
        let r = ui.interact(row, ui.make_persistent_id(("plotline", line)), Sense::click());
        let target = Target::Thread(thread.id);
        let on = stage.selected == Some(target);
        if on || r.hovered() || r.has_focus() {
            let color = if on { t.selection } else { t.hover };
            ui.painter().rect_filled(row.shrink2(vec2(6.0, 3.0)), 8.0, color);
        }
        // Names stay readable beside a selected one: the next click may be on them.
        let ink = |color| stage.dimmed(color, stage.focus.thread(thread.id).max(0.5));
        ui.painter().circle_filled(pos2(row.left() + 19.0, y), 5.0, ink(t.tint(thread.color)));
        let small = widgets::text(widgets::number(thread.scenes.len()), 11.0, 500.0, ink(t.muted));
        let count = widgets::line(ui, small, 60.0);
        let end = row.right() - 14.0 - count.size().x;
        widgets::paint_line(ui, end, y, count);
        let weight = if on { 600.0 } else { 500.0 };
        let name = widgets::text(name_of(thread), 12.5, weight, ink(t.text));
        widgets::paint_line(ui, row.left() + 34.0, y, widgets::line(ui, name, end - row.left() - 40.0));

        r.widget_info(|| WidgetInfo::selected(Role::Button, true, on, name_of(thread)));
        if r.double_clicked() {
            self.rename(line, thread);
        } else if r.clicked() {
            self.picked = Some(target);
        }
        r.context_menu(|ui| {
            ui.set_min_width(200.0);
            self.about_line(ui, cx, line, thread);
        });
        r.on_hover_cursor(CursorIcon::PointingHand).on_hover_ui(|ui| {
            // The card of a plotline needs no names of scenes.
            card::show(ui, cx, stage.story, &Default::default(), target, None);
        });
    }

    fn rename(&mut self, line: PlotlineId, thread: &Thread) {
        self.naming = Some(Naming { line: Some(line), text: thread.name.clone(), fresh: true });
    }

    /// The menu of a plotline.
    pub(super) fn about_line(&mut self, ui: &mut Ui, cx: &mut Cx, line: PlotlineId, thread: &Thread) {
        let t = cx.theme;
        if widgets::menu_item(ui, &t, icons::PENCIL, tr("Rename"), None).clicked() {
            self.rename(line, thread);
        }
        let mut color = thread.color;
        Frame::new().inner_margin(Margin::symmetric(6, 4)).show(ui, |ui| {
            ui.set_max_width(184.0);
            if widgets::colors(ui, &t, &mut color) {
                cx.edit("plotline colour", |b| {
                    if let Some(p) = b.plotlines.get_mut(&line) {
                        p.color = color;
                    }
                });
            }
        });
        widgets::menu_line(ui, &t);
        let used = used(cx, line) > 0;
        let label = if used { tr("Delete plotline…") } else { tr("Delete plotline") };
        if widgets::menu_danger(ui, &t, icons::TRASH_2, label).clicked() {
            if used {
                self.asking = Some(line);
            } else {
                cx.edit("delete plotline", |b| b.remove_plotline(line));
            }
        }
    }

    fn name_field(&mut self, ui: &mut Ui, cx: &mut Cx, y: f32, color: Rgb, stage: &Stage) {
        let Some(naming) = &mut self.naming else { return };
        let row = Rect::from_x_y_ranges(stage.head.x_range(), Rangef::point(y).expand(14.0));
        ui.painter().circle_filled(pos2(row.left() + 19.0, y), 5.0, stage.t.tint(color));
        let place = row.with_min_x(row.left() + 28.0).with_max_x(row.right() - 8.0);
        let r = ui.put(place, |ui: &mut Ui| {
            widgets::input(ui, &mut naming.text, Some(FontId::proportional(12.5)), false, |edit| {
                edit.hint_text(tr("Name##of a plotline")).margin(Margin::symmetric(6, 5))
            })
        });
        r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, tr("Name of the plotline")));
        if std::mem::take(&mut naming.fresh) {
            r.request_focus();
        } else if !r.has_focus() {
            // Escape has only left the field; it must not let go of the selection, too.
            let given_up = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            if let Some(naming) = self.naming.take().filter(|_| !given_up) {
                self.named(cx, naming);
            }
        }
    }

    fn named(&mut self, cx: &mut Cx, naming: Naming) {
        let name = naming.text.trim().to_owned();
        if name.is_empty() {
            return;
        }
        match naming.line {
            Some(line) if cx.book.plotlines.get(&line).is_some_and(|p| p.name != name) => {
                cx.edit("rename plotline", |b| {
                    if let Some(p) = b.plotlines.get_mut(&line) {
                        p.name = name;
                    }
                });
            }
            Some(_) => {}
            None => {
                let line = cx.edit("new plotline", |b| {
                    let (id, color) = (b.new_id(), Rgb::nth(b.plotlines.len()));
                    b.plotlines.insert(id, Named { name, color });
                    id
                });
                self.kept = Some(line);
            }
        }
    }

    fn ask(&mut self, ctx: &Context, cx: &mut Cx) {
        let Some(line) = self.asking else { return };
        let Some(name) = cx.book.plotlines.get(&line).map(|p| p.name.clone()) else {
            self.asking = None;
            return;
        };
        let used = used(cx, line);
        let body = count!(
            used,
            "{n} scene belongs to “{name}”. The scene stays, only the plotline goes. You can undo this.",
            "{n} scenes belong to “{name}”. The scenes stay, only the plotline goes. You can undo this.",
            name = name
        );
        let head = tr("Delete this plotline?");
        if let Some(yes) =
            widgets::confirm(ctx, &cx.theme, "loom-delete-plotline", head, &body, tr("Delete##verb"))
        {
            self.asking = None;
            if yes {
                cx.edit("delete plotline", |b| b.remove_plotline(line));
            }
        }
    }
}

/// Scenes of all books that belong to a plotline, also of those that are switched off.
fn used(cx: &Cx, line: PlotlineId) -> usize {
    cx.book.story_order().iter().filter(|s| cx.book.node(**s).plotlines.contains(&line)).count()
}
