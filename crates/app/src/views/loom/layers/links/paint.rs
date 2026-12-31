//! Drawing the arches, their words and the dots they stand on.

use super::{Arch, Links, Tie};
use crate::{
    cx::Cx,
    i18n::tr,
    icons,
    theme::mix,
    views::loom::{
        layer::{Detail, Stage, Target},
        layers::plotlines::{
            paint::line,
            ribbon::{Bead, Ribbon},
        },
    },
    widgets,
};
use eframe::egui::*;
use std::collections::HashSet;

/// From so many arches on, the far ones step back.
const CROWD: f32 = 60.0;

/// What is drawn of an arch: a little more than the window.
pub(super) fn view(stage: &Stage) -> Rangef {
    stage.clip.x_range().expand(20.0)
}

/// How an arch looks in this frame.
#[derive(Clone, Copy)]
struct Look {
    width: f32,
    light: f32,
    lifted: bool,
}

impl Links {
    pub(super) fn draw(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        self.dots(p, stage);
        let shown: Vec<&Tie> = self.ties.iter().filter(|t| Self::on_screen(stage, t)).collect();
        let crowd = (shown.len() as f32 / CROWD).min(1.0);
        let own = |target: Option<Target>, tie: &Tie| match target {
            Some(Target::Link(id)) => id == tie.id,
            Some(Target::Node(id)) => [tie.from, tie.to].iter().any(|s| stage.story.scenes[*s].id == id),
            _ => false,
        };
        // A scene that is selected or under the mouse shows what it leads to.
        let one = shown.iter().any(|t| own(stage.selected, t));
        let look = |tie: &Tie| {
            let lifted = own(stage.hovered, tie) || own(stage.selected, tie);
            let mut light = stage.focus.scene(tie.from).min(stage.focus.scene(tie.to));
            if lifted {
                return Look { width: 2.6, light: 1.0, lifted };
            }
            light *= 1.0 - crowd * 0.72 * tie.reach;
            if one {
                light *= 0.45;
            }
            Look { width: lerp(1.9..=1.2, crowd * tie.reach), light, lifted }
        };
        let (lifted, others): (Vec<_>, Vec<_>) =
            shown.into_iter().map(|t| (t, look(t))).partition(|(_, look)| look.lifted);
        let mut ribbon = Ribbon::new(p);
        let mut heads = vec![];
        // Seen from far away, many arches fall onto the same points.
        let mut drawn = HashSet::new();
        for (tie, look) in &others {
            let arch = Self::arch(stage, tie);
            if drawn.insert([arch.from, arch.to].map(|x| x.round() as i64)) {
                span(&mut ribbon, &mut heads, stage, tie, &arch, *look);
            }
        }
        ribbon.paint(p);
        p.extend(heads);
        let mut ribbon = Ribbon::new(p);
        let mut heads = vec![];
        for (tie, look) in &lifted {
            span(&mut ribbon, &mut heads, stage, tie, &Self::arch(stage, tie), *look);
        }
        ribbon.paint(p);
        p.extend(heads);
        let mut taken = vec![];
        // Names on a crowd that is seen from far away would only hide it.
        let quiet = stage.detail == Detail::Far && crowd > 0.6;
        let (wrong, right): (Vec<_>, Vec<_>) = others.iter().partition(|(tie, _)| tie.wrong);
        for (tie, look) in lifted.iter().chain(wrong).chain(right.into_iter().filter(|_| !quiet)) {
            words(p, stage, tie, *look, &mut taken);
        }
        self.preview(p, cx, stage);
        if self.ties.is_empty() && self.pulling.is_none() {
            let text = if stage.detail == Detail::Far {
                tr("Zoom in, then drag from the dot of a scene to another one to show what leads to what.")
            } else {
                tr("Drag from the dot of a scene to another one to show what leads to what.")
            };
            let color = stage.t.muted;
            let text = line(p, widgets::text(text, 13.0, 400.0, color), stage.clip.width() - 28.0);
            p.galley(stage.body.left_top() + vec2(14.0, 6.0), text, color);
        }
    }

    /// The line the arches stand on, with a dot for each scene.
    fn dots(&self, p: &Painter, stage: &Stage) {
        let (t, y) = (&stage.t, Self::base(stage));
        let along = stage.axis.cells(&(0..stage.story.scenes.len()));
        let along = Rangef::new(along.min.max(stage.clip.left()), along.max.min(stage.clip.right()));
        p.hline(along, y, Stroke::new(1.0, t.line));
        if stage.detail == Detail::Far {
            return;
        }
        let mut shapes = vec![];
        for scene in stage.shown.clone() {
            let (id, at) =
                (Some(Target::Node(stage.story.scenes[scene].id)), pos2(stage.axis.middle(scene), y));
            let size = (stage.axis.scale * 0.18).clamp(1.2, 2.6);
            shapes.push(Shape::circle_filled(at, size, stage.at_scene(t.faint, scene)));
            if stage.hovered == id || stage.selected == id {
                shapes.push(Shape::circle_filled(at, 5.0, t.bg));
                shapes.push(Shape::circle_stroke(at, 5.0, Stroke::new(1.8, t.accent)));
            }
        }
        p.extend(shapes);
    }

    /// The link that is being made.
    fn preview(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        let Some(pulling) = &self.pulling else { return };
        let (t, base) = (&stage.t, Self::base(stage));
        p.ctx().set_cursor_icon(CursorIcon::Grabbing);
        let from = pos2(stage.axis.middle(pulling.from), base);
        p.circle_filled(from, 4.5, t.accent);
        let Some(goal) = self.goal(stage) else { return };
        let to = pos2(stage.axis.middle(goal), base);
        // It rises with the mouse.
        let height = (base - 5.0 - pulling.to.y).clamp(26.0, super::HIGHEST);
        let arch = Arch::new(from.x, to.x, base - 5.0, height);
        let bead = |at| Bead { at, width: 2.6, colors: [t.accent; 2] };
        let mut ribbon = Ribbon::new(p);
        ribbon.add(&arch.points(view(stage)).0.into_iter().map(bead).collect::<Vec<_>>());
        ribbon.paint(p);
        p.add(head(&arch, 9.0, t.accent));
        p.circle(to, 5.0, t.bg, Stroke::new(1.8, t.accent));
        let title = cx.book.node(stage.story.scenes[goal].id).title.trim();
        let title = if title.is_empty() { tr("Untitled scene") } else { title };
        let text =
            line(p, widgets::text(tr!("leads to “{scene}”", scene = title), 12.0, 600.0, t.text), 260.0);
        let size = text.size() + vec2(18.0, 8.0);
        let (top, _) = arch.top(stage.clip.x_range());
        let most = (stage.clip.right() - size.x - 4.0).max(stage.clip.left() + 4.0);
        let left = (top.x - size.x / 2.0).clamp(stage.clip.left() + 4.0, most);
        let rect = Rect::from_min_size(pos2(left, top.y - size.y / 2.0), size);
        p.rect(rect, size.y / 2.0, t.raised, Stroke::new(1.0, t.accent), StrokeKind::Inside);
        p.galley(rect.min + vec2(9.0, 4.0), text, t.text);
    }
}

fn tint(stage: &Stage, tie: &Tie, part: f32) -> Color32 {
    if tie.wrong {
        return stage.t.danger;
    }
    let [from, to] = tie.colors.map(|c| stage.t.tint(c));
    mix(from, to, part.clamp(0.0, 1.0))
}

/// The arch itself: it goes over from the colour of one book to that of the other.
fn span(out: &mut Ribbon, heads: &mut Vec<Shape>, stage: &Stage, tie: &Tie, arch: &Arch, look: Look) {
    let (points, before) = arch.points(view(stage));
    let long = arch.to - arch.from;
    let bead = |at: Pos2| {
        let color = tint(stage, tie, (at.x - arch.from) / long);
        Bead { at, width: look.width, colors: [stage.dimmed(color, look.light); 2] }
    };
    let beads: Vec<_> = points.into_iter().map(bead).collect();
    if look.lifted {
        let glow = |b: &Bead| Bead { width: 10.0, colors: b.colors.map(|c| c.gamma_multiply(0.16)), ..*b };
        out.add(&beads.iter().map(glow).collect::<Vec<_>>());
    }
    if tie.wrong {
        out.dashed(&beads, [6.0, 4.0], before);
    } else {
        out.add(&beads);
    }
    let color = |part| stage.dimmed(tint(stage, tie, part), look.light);
    let most = if stage.detail == Detail::Far { 5.0 } else { 7.0 };
    let size = if look.lifted { 9.0 } else { (long.abs() * 0.3).min(most) };
    if size > 2.5 {
        heads.push(head(arch, size, color(1.0)));
        let foot = pos2(stage.axis.middle(tie.from), Links::base(stage));
        heads.push(Shape::circle_filled(foot, (size * 0.5).min(3.4), color(0.0)));
    }
}

/// The head of the arrow points down onto the effect.
fn head(arch: &Arch, size: f32, color: Color32) -> Shape {
    let tip = pos2(arch.to, arch.base + 3.0);
    let points = vec![tip, tip + vec2(-size * 0.5, -size), tip + vec2(size * 0.5, -size)];
    Shape::convex_polygon(points, color, Stroke::NONE)
}

/// The note stands in the line, like the height on a map, where nothing else is written.
fn words(p: &Painter, stage: &Stage, tie: &Tie, look: Look, taken: &mut Vec<Rect>) {
    let arch = Links::arch(stage, tie);
    let (top, seen) = arch.top(stage.clip.x_range());
    let text = match (tie.wrong, tie.note.is_empty()) {
        (true, true) => icons::TRIANGLE_ALERT.to_owned(),
        (true, false) => format!("{}  {}", icons::TRIANGLE_ALERT, tie.note),
        (false, _) => tie.note.clone(),
    };
    let room = (seen - 14.0).min(260.0);
    if text.is_empty() || room < if tie.note.is_empty() { 14.0 } else { 54.0 } || look.light < 0.1 {
        return;
    }
    let part = if look.lifted { 1.0 } else { look.light.sqrt() };
    let color = stage.dimmed(tint(stage, tie, 0.5), part);
    let weight = if look.lifted { 650.0 } else { 550.0 };
    let text = line(p, widgets::text(text, 11.5, weight, color), room);
    let size = text.size() + vec2(12.0, 0.0);
    // On a wide arch the words can move aside to a free place.
    let aside = ((seen - size.x) / 2.0).max(0.0);
    let steps = [0.0, -0.3, 0.3, -0.6, 0.6].map(|part| top.x + part * aside);
    let place = |x: f32| Rect::from_center_size(pos2(x, arch.base - arch.height_at(x)), size);
    let free = |rect: &Rect| !taken.iter().any(|t| t.expand(4.0).intersects(*rect));
    let Some(rect) = steps.into_iter().map(place).find(free) else { return };
    p.rect_filled(rect, 4.0, stage.t.bg);
    p.galley(rect.min + vec2(6.0, 0.0), text, color);
    taken.push(rect);
}
