//! A book, part or chapter: how far it is, who carries it, and what it is about.

use super::{facts::Facts, long, section, title};
use crate::{
    cx::Cx,
    i18n::{count, msg, tr},
    theme::Theme,
    tree,
    views::loom::{LoomView, layer::Target},
    views::write::volume::{goal_name, length},
    widgets,
};
use eframe::egui::*;
use loom_core::{NodeId, NodeKind, Status, story::Story};
use std::rc::Rc;

impl LoomView {
    pub(super) fn stretch(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Rc<Story>, id: NodeId) {
        let t = cx.theme;
        let Some(kind) = cx.book.get(id).map(|n| n.kind) else { return };
        let facts = self.facts(story, Target::Node(id));
        let Facts::Stretch(facts) = &*facts else { return };
        let hint = match self.names().name(cx.book, id) {
            Some(name) if cx.book.title_of(id).trim().is_empty() => name,
            _ => tree::stand_in(kind, None),
        };
        title(ui, cx, msg!("title##undo"), &hint, |b| Some(b.title_mut(id)));
        let mut counts = vec![];
        if kind != NodeKind::Chapter && facts.chapters > 0 {
            counts.push(count!(facts.chapters, "{n} chapter", "{n} chapters"));
        }
        counts.push(count!(facts.scenes, "{n} scene", "{n} scenes"));
        if kind != NodeKind::Volume {
            counts.push(length(cx.book.language, facts.words));
        }
        ui.label(widgets::text(counts.join("  ·  "), 12.5, 500.0, t.muted));
        if kind == NodeKind::Volume {
            goal(ui, cx, id, facts.words);
        } else {
            let hint = tr("What happens here, in a sentence or two");
            long(ui, cx, (msg!("synopsis##undo"), tr("Synopsis"), hint), 2, |b| {
                Some(&mut b.node_mut(id).synopsis)
            });
        }
        section(ui, &t, tr("How far the scenes are"));
        status_bar(ui, &t, &facts.status);
        let people = if kind == NodeKind::Volume { tr("Who carries it") } else { tr("Who is there") };
        self.tally(ui, cx, story, people, &facts.people);
        self.tally(ui, cx, story, tr("Plotlines"), &facts.plots);
        if kind == NodeKind::Volume {
            section(ui, &t, tr("Colour of the book"));
            let mut color = tree::color_of(cx.book, id);
            if widgets::colors(ui, &t, &mut color) {
                cx.edit("colour##undo", |b| b.volume_mut(id).color = Some(color));
            }
        }
    }
}

/// The words written, a bar, and the goal, which can be changed.
fn goal(ui: &mut Ui, cx: &mut Cx, id: NodeId, words: usize) {
    let (t, mut goal) = (cx.theme, cx.book.node(id).word_goal);
    let (name, undo) = goal_name(cx.book.language);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(widgets::text(length(cx.book.language, words), 15.0, 600.0, t.text));
        ui.add_space(6.0);
        ui.label(widgets::text(tr("Goal:##words to write"), 12.5, 450.0, t.muted));
        ui.scope(|ui| {
            ui.set_max_width(92.0);
            let r = widgets::number_field(ui, name, tr("None##no goal"), &mut goal);
            if r.changed() {
                cx.edit_run(undo, None, |b| b.node_mut(id).word_goal = goal);
            }
            if r.lost_focus() {
                cx.history.end_run();
            }
        });
    });
    if let Some(goal) = goal.filter(|g| *g > 0) {
        widgets::progress(ui, &t, words as f32 / goal as f32, ui.available_width());
    }
}

/// One bar for all scenes, with a legend that names the colours.
fn status_bar(ui: &mut Ui, t: &Theme, counts: &[usize; 5]) {
    ui.add_space(2.0);
    let all: usize = counts.iter().sum();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
    let mut x = rect.left();
    let present: Vec<_> = Status::ALL.into_iter().zip(*counts).filter(|c| c.1 > 0).collect();
    for (i, (status, count)) in present.iter().enumerate() {
        let to = x + rect.width() * *count as f32 / all.max(1) as f32;
        let gap = if i + 1 < present.len() { 1.5 } else { 0.0 };
        let round = |on: bool| if on { 5 } else { 1 };
        let (first, last) = (round(i == 0), round(i + 1 == present.len()));
        let radius = CornerRadius { nw: first, sw: first, ne: last, se: last };
        let part = Rect::from_x_y_ranges(x..=(to - gap).max(x + 1.0), rect.y_range());
        ui.painter().rect_filled(part, radius, widgets::status_color(t, *status));
        x = to;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 2.0);
        for (status, count) in present {
            let name = tr!("{n} {status}##scenes: 5 Draft", n = count, status = widgets::status_name(status));
            let line = widgets::line(ui, widgets::text(name, 12.0, 500.0, t.muted), 160.0);
            let (rect, _) = ui.allocate_exact_size(vec2(line.size().x + 13.0, 18.0), Sense::hover());
            widgets::status_dot(ui.painter(), t, pos2(rect.left() + 4.0, rect.center().y), status);
            widgets::paint_line(ui, rect.left() + 13.0, rect.center().y, line);
        }
    });
}
