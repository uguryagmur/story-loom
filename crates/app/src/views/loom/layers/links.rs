//! What leads to what, across all books: arches from the cause to its effect, over a line with
//! a dot for every scene. Dragging from one dot to another scene makes a link.

mod arch;
mod paint;

use crate::{
    cx::Cx,
    i18n::{count, tr},
    icons, tree,
    views::loom::{
        brief::{Ink, Mark},
        layer::{About, Detail, Layer, Pull, Stage, Target},
        line::Line,
    },
    widgets,
};
use arch::Arch;
use eframe::egui::*;
use loom_core::{Link, LinkId, NodeId, Rgb, story::Story};
use std::{cmp::Reverse, collections::HashMap};

/// Height of the highest arch.
const HIGHEST: f32 = 84.0;
/// Room above the arches for words, and below them for the dots.
const ABOVE: f32 = 12.0;
const BELOW: f32 = 18.0;
/// The layer while there are only dots.
const EMPTY: f32 = 56.0;

/// How far from an arch the mouse still takes it.
const REACH: f32 = 6.0;

/// A link between two scenes that are on the line.
struct Tie {
    id: LinkId,
    from: usize,
    to: usize,
    /// From 0, next to each other, to 1, as far apart as it gets here.
    reach: f32,
    /// The effect happens before its cause.
    wrong: bool,
    /// Of the books of both scenes.
    colors: [Rgb; 2],
    note: String,
}

#[derive(Default)]
pub struct Links {
    /// The far ones first, so that the near ones are drawn on top of them.
    ties: Vec<Tie>,
    /// The colour of every book of the series.
    books: Vec<Rgb>,
    pulling: Option<Pulling>,
    picked: Option<Target>,
}

/// A new link that follows the mouse.
struct Pulling {
    from: usize,
    to: Pos2,
}

impl Links {
    fn base(stage: &Stage) -> f32 {
        stage.body.bottom() - BELOW
    }
    fn arch(stage: &Stage, tie: &Tie) -> Arch {
        let [from, to] = [tie.from, tie.to].map(|s| stage.axis.middle(s));
        // What leaves a scene and what arrives there stand side by side.
        let aside = (stage.axis.scale * 0.14).min(2.5) * (to - from).signum();
        Arch::new(from + aside, to - aside, Self::base(stage) - 5.0, lerp(20.0..=HIGHEST, tie.reach))
    }
    fn on_screen(stage: &Stage, tie: &Tie) -> bool {
        stage.is_shown(&(tie.from.min(tie.to)..tie.from.max(tie.to) + 1))
    }
    /// The scene whose dot is under a point.
    fn dot_at(stage: &Stage, at: Pos2) -> Option<usize> {
        let near = stage.detail > Detail::Far && (at.y - Self::base(stage)).abs() <= 9.0;
        let scene = stage.axis.at(at.x).filter(|_| near)?;
        ((stage.axis.middle(scene) - at.x).abs() <= 14.0).then_some(scene)
    }
    /// The scene that a new link would lead to.
    fn goal(&self, stage: &Stage) -> Option<usize> {
        let pulling = self.pulling.as_ref()?;
        stage.axis.at(pulling.to.x).filter(|s| *s != pulling.from)
    }
    fn wrong(&self) -> impl Iterator<Item = &Tie> {
        self.ties.iter().filter(|t| t.wrong)
    }
}

fn link(cx: &mut Cx, from: NodeId, to: NodeId) -> LinkId {
    if let Some(l) = cx.book.links.iter().find(|l| (l.from, l.to) == (from, to)) {
        return l.id;
    }
    cx.edit("link scenes", |b| {
        let id = b.new_id();
        b.links.push(Link { id, from, to, note: String::new() });
        id
    })
}

impl Layer for Links {
    fn about(&self) -> About {
        About {
            id: "links",
            icon: icons::SPLINE,
            name: tr("Cause and effect"),
            hint: tr("What leads to what, across all books"),
        }
    }
    fn prepare(&mut self, line: &Line, cx: &Cx) {
        let story = &line.story;
        self.pulling = None;
        self.books = cx.book.volumes().iter().map(|v| tree::color_of(cx.book, *v)).collect();
        let happens: HashMap<_, _> = cx.book.story_order().iter().enumerate().map(|(i, s)| (*s, i)).collect();
        let color = |scene: usize| self.books.get(story.scenes[scene].book).copied().unwrap_or(Rgb::nth(0));
        let tie = |l: &Link| {
            let (from, to) = (story.position(l.from)?, story.position(l.to)?);
            let wrong = happens.get(&l.to) < happens.get(&l.from);
            let (colors, note) = ([color(from), color(to)], l.note.trim().to_owned());
            Some(Tie { id: l.id, from, to, reach: 0.0, wrong, colors, note })
        };
        self.ties = cx.book.links.iter().filter_map(tie).collect();
        let far = |t: &Tie| t.from.abs_diff(t.to);
        let most = self.ties.iter().map(far).max().unwrap_or(1) as f32;
        for tie in &mut self.ties {
            // Most links are short: they share the room more evenly this way.
            tie.reach = (far(tie) as f32).ln_1p() / most.ln_1p().max(0.1);
        }
        self.ties.sort_by_key(|t| Reverse(far(t)));
    }
    fn brief(&self, story: &Story, _: &Cx) -> Vec<Mark> {
        let mut out = vec![Mark::NONE; story.scenes.len()];
        for (tie, end, at) in self.ties.iter().flat_map(|t| [(t, 0, t.from), (t, 1, t.to)]) {
            out[at] = Mark { ink: Ink::Of(tie.colors[end]), high: 0.8 };
        }
        out
    }
    fn height(&self) -> f32 {
        if self.ties.is_empty() { EMPTY } else { ABOVE + HIGHEST + 5.0 + BELOW }
    }
    fn empty(&self) -> &'static str {
        tr("Links between scenes show what leads to what.")
    }

    fn head(&mut self, ui: &mut Ui, _: &mut Cx, stage: &Stage) {
        let (t, x) = (&stage.t, stage.head.left() + 34.0);
        let room = stage.head.right() - 10.0 - x;
        let line = |y: f32, text: String, color| {
            let text = widgets::line(ui, widgets::text(text, 12.0, 500.0, color), room);
            widgets::paint_line(ui, x, stage.body.top() + y, text);
        };
        if self.ties.is_empty() {
            return;
        }
        let count = self.ties.len();
        let label = count!(count, "{n} link##from cause to effect", "{n} links##from cause to effect");
        // Only the number rather than a word that is cut.
        let whole = widgets::line(ui, widgets::text(&label, 12.0, 500.0, t.muted), f32::INFINITY);
        let label = if whole.size().x <= room { label } else { widgets::number(count) };
        line(12.0, label, t.muted);
        let wrong = self.wrong().count();
        if wrong == 0 {
            return;
        }
        let label = count!(wrong, "{n} out of order##link", "{n} out of order##links");
        let row =
            Rect::from_x_y_ranges(stage.head.x_range(), Rangef::point(stage.body.top() + 38.0).expand(13.0));
        let r = ui.interact(row, ui.make_persistent_id("wrong"), Sense::click());
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
        if r.hovered() || r.has_focus() {
            ui.painter().rect_filled(row.shrink2(vec2(6.0, 0.0)), 8.0, t.hover);
        }
        let sign = pos2(row.left() + 19.0, row.center().y);
        let font = FontId::proportional(13.0);
        ui.painter().text(sign, Align2::CENTER_CENTER, icons::TRIANGLE_ALERT, font, t.danger);
        line(38.0, label, t.danger);
        if r.clicked() {
            // Goes through them one after the other.
            let ids: Vec<_> = self.wrong().map(|t| Target::Link(t.id)).collect();
            let now = ids.iter().position(|id| Some(*id) == stage.selected);
            let next = now.map_or(0, |i| (i + 1) % ids.len());
            self.picked = Some(ids[next]).filter(|id| Some(*id) != stage.selected);
        }
        r.on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(tr("Effects that happen before their cause. Click to go through them."));
    }
    fn picked(&mut self) -> Option<Target> {
        self.picked.take()
    }

    fn paint(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        self.draw(p, cx, stage);
    }

    fn hit(&self, _: &Cx, stage: &Stage, at: Pos2) -> Option<Target> {
        if let Some(scene) = Self::dot_at(stage, at) {
            return Some(Target::Node(stage.story.scenes[scene].id));
        }
        let view = paint::view(stage);
        let shown = self.ties.iter().filter(|t| Self::on_screen(stage, t));
        let arches = shown.map(|t| (Self::arch(stage, t), t.id)).filter(|(arch, _)| arch.is_near(at, REACH));
        let nearest =
            arches.map(|(arch, id)| (arch.distance(at, view), id)).min_by(|a, b| a.0.total_cmp(&b.0));
        nearest.filter(|n| n.0 <= REACH).map(|n| Target::Link(n.1))
    }

    /// The top of an arch, where its words are.
    fn place(&self, stage: &Stage, target: Target) -> Option<Rect> {
        let Target::Link(id) = target else { return None };
        let tie = self.ties.iter().find(|t| t.id == id && Self::on_screen(stage, t))?;
        let (top, _) = Self::arch(stage, tie).top(stage.clip.x_range());
        Some(Rect::from_center_size(top, vec2(12.0, 12.0)))
    }

    fn menu(&mut self, ui: &mut Ui, cx: &mut Cx, _: &Stage, target: Option<Target>, _: Pos2) {
        let t = cx.theme;
        let Some(Target::Link(id)) = target else { return };
        if self.wrong().any(|t| t.id == id) {
            Frame::new().inner_margin(Margin { left: 9, right: 9, top: 4, bottom: 2 }).show(ui, |ui| {
                ui.set_max_width(236.0);
                // Menus stretch what is in them; text should not be.
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    let head =
                        format!("{}  {}", icons::TRIANGLE_ALERT, tr("The effect happens before its cause."));
                    ui.label(widgets::text(head, 12.5, 600.0, t.danger));
                    let help = tr("Move one of the two scenes in the story, or turn the link around.");
                    ui.label(widgets::text(help, 12.0, 400.0, t.muted));
                });
            });
            widgets::menu_line(ui, &t);
        }
        if widgets::menu_item(ui, &t, icons::REPEAT, tr("Turn around"), None).clicked() {
            cx.edit("turn link", |b| {
                if let Some(l) = b.links.iter_mut().find(|l| l.id == id) {
                    std::mem::swap(&mut l.from, &mut l.to);
                }
            });
        }
        if widgets::menu_danger(ui, &t, icons::UNLINK, tr("Delete link")).clicked() {
            cx.edit("delete link", |b| b.links.retain(|l| l.id != id));
        }
    }

    fn grab(&mut self, _: &Cx, stage: &Stage, at: Pos2) -> bool {
        self.pulling = Self::dot_at(stage, at).map(|from| Pulling { from, to: at });
        self.pulling.is_some()
    }
    fn pull(&mut self, cx: &mut Cx, stage: &Stage, to: Pos2, pull: Pull) {
        if let Some(pulling) = &mut self.pulling {
            pulling.to = to;
        }
        if pull == Pull::Going {
            return;
        }
        let goal = self.goal(stage);
        if let (Some(pulling), Some(goal), Pull::Dropped) = (self.pulling.take(), goal, pull) {
            let [from, to] = [pulling.from, goal].map(|s| stage.story.scenes[s].id);
            let id = Target::Link(link(cx, from, to));
            self.picked = Some(id).filter(|id| Some(*id) != stage.selected);
        }
    }
}
