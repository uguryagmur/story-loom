//! Pins, names and journeys as they lie on the screen. Working them out takes longer than showing
//! them, so they are kept until the view, the moment or the book changes.

use super::{
    MapView,
    camera::{Share, on_screen},
    canvas::Look,
    legend::journey_color,
    overlay::{self, Card},
    path::{self, Lanes, Leg, RIM},
    scene_name, sheet_name,
    spots::{self, FIT, Label, Mark, PLACE, SCENE, Spot},
    walk::{self, Walk},
};
use crate::{
    cx::Cx,
    theme::{Theme, serif_italic},
    widgets,
};
use eframe::{
    egui::*,
    epaint::{CircleShape, Mesh, Tessellator, Vertex},
};
use loom_core::{SheetId, StoryMap};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    f32::consts::TAU,
    rc::Rc,
    sync::Arc,
};

/// How strongly pins show that are not part of the journey or of the story so far.
const ASIDE: f32 = 0.38;
const LATER: f32 = 0.6;

/// While none of this changes, everything lies where it was.
#[derive(Clone, PartialEq)]
pub struct Key {
    view: Rect,
    picture: Rect,
    now: Option<usize>,
    follow: Option<SheetId>,
    paths: BTreeSet<Option<SheetId>>,
    points: f32,
    /// Changes when letters are added to the picture with all letters, or when it is made anew.
    letters: f32,
}
pub struct Pin {
    pub mark: Mark,
    pub at: Pos2,
    pub radius: f32,
    pub strength: f32,
}
/// The last pin of a spot with too many of them; it stands for `hidden`.
pub struct Rest {
    pub at: Pos2,
    pub all: Vec<Mark>,
    pub hidden: Vec<Mark>,
}
/// Things to draw, with the letters apart: only those have to stay letters until the end.
#[derive(Default)]
pub struct Ink {
    pub shapes: Vec<Shape>,
    pub letters: Vec<Shape>,
}
impl Ink {
    pub fn paint(self, painter: &Painter) {
        painter.extend(self.shapes);
        painter.extend(self.letters);
    }
}
pub struct Drawn {
    key: Key,
    lines: Arc<Mesh>,
    /// Pins and names as they look when the mouse is somewhere else.
    signs: Arc<Mesh>,
    letters: Vec<Shape>,
    pub pins: Vec<Pin>,
    pub rests: Vec<Rest>,
    pub walk: Walk,
    /// Where the current stop is, and who is there.
    pub stop: Option<Pos2>,
    pub people: Vec<SheetId>,
    /// The corner for the card of the scene.
    pub card: Option<Rect>,
}

impl MapView {
    pub(super) fn on_the_map(&mut self, ui: &mut Ui, cx: &mut Cx, map: &StoryMap, look: &Look, image: Vec2) {
        let layout = self.layout(ui, cx, look);
        ui.painter().add(Shape::Mesh(layout.lines.clone()));
        let screen = |s: Share| on_screen(look.picture, s);
        let way =
            layout.walk.leg.filter(|_| look.part < 1.0).map(|l| path::bow(screen(l.from), screen(l.to), 0));
        if let Some(way) = &way {
            // While following somebody this is her journey; otherwise it is the story's own.
            let color = journey_color(cx, &look.ink, look.follow);
            let gone = path::piece(way, RIM, path::length(way) * look.part);
            path::paint(ui.painter(), &gone, 3.2, color, look.ink.page.gamma_multiply(0.7), false);
        }
        if let Some(at) = layout.stop {
            ring(ui, &look.ink, at, look.part);
        }
        ui.painter().add(Shape::Mesh(layout.signs.clone()));
        ui.painter().extend(layout.letters.iter().cloned());
        for pin in &layout.pins {
            self.pin(ui, cx, map, look, pin);
        }
        for rest in &layout.rests {
            self.rest(ui, cx, look, rest);
        }
        if let Some(at) = layout.stop {
            let here = way.and_then(|w| path::piece(&w, 0.0, path::length(&w) * look.part).last().copied());
            // On the way there is no pin to keep clear of.
            let below = BELOW * if here.is_some() { (2.0 * look.part - 1.0).powi(2) } else { 1.0 };
            walk::marker(ui, cx, &look.ink, here.unwrap_or(at) + below, &layout.people);
        }
        if let Some(rect) = layout.card {
            self.card(ui, cx, look, rect);
        }
        let spot = layout.walk.stop.and_then(|i| self.stage.at[i]);
        self.look_for(look, image, spot.map(|s| (s, screen(s))));
        if self.goal.is_some() {
            ui.ctx().request_repaint();
        }
    }

    fn layout(&mut self, ui: &Ui, cx: &Cx, look: &Look) -> Rc<Drawn> {
        let paths = look.follow.map_or_else(|| self.chosen(), |who| BTreeSet::from([Some(who)]));
        let (view, picture, now, follow) = (look.view, look.picture, look.now, look.follow);
        let letters = ui.ctx().fonts(|f| f.font_atlas_fill_ratio());
        let key = Key { view, picture, now, follow, paths, points: ui.ctx().pixels_per_point(), letters };
        if let Some(kept) = self.layout.as_ref().filter(|l| l.key == key) {
            return kept.clone();
        }
        let new = Rc::new(self.lay_out(ui, cx, look, key));
        self.layout = Some(new.clone());
        new
    }

    fn lay_out(&self, ui: &Ui, cx: &Cx, look: &Look, key: Key) -> Drawn {
        let stage = &self.stage;
        let screen = |s: Share| on_screen(look.picture, s);
        let story = stage.journey(look.follow).map_or(&[][..], |j| &j.stops);
        let walk = look.now.map(|now| Walk::at(story, &stage.at, now)).unwrap_or_default();
        let stop = walk.stop.and_then(|i| stage.at[i]).map(screen);

        let near = look.view.expand(120.0);
        let places: Vec<_> = stage.places.iter().map(|(id, at)| (*id, screen(*at))).collect();
        let places: Vec<_> = places.into_iter().filter(|p| near.contains(p.1)).collect();
        let scenes = stage.at.iter().zip(&stage.host).enumerate();
        let scenes = scenes.filter_map(|(i, (at, host))| Some((i, screen((*at)?), *host)));
        let scenes: Vec<_> = scenes.filter(|s| near.contains(s.1)).collect();
        let spots = spots::gather(&places, &scenes);

        let (mut pins, mut rests) = (vec![], vec![]);
        let journey = look.follow.map(|_| story);
        let strength = |mark| self.strength(look.now, journey, mark);
        for spot in &spots {
            let others = &spot.marks[1..];
            let shown = if others.len() > FIT { FIT - 1 } else { others.len() };
            let places = spots::around(others.len().min(FIT));
            let mut add = |mark, at, radius| pins.push(Pin { mark, at, radius, strength: strength(mark) });
            for (mark, by) in others[..shown].iter().zip(&places) {
                add(*mark, spot.at + *by, SCENE);
            }
            let first = spot.marks[0];
            add(first, spot.at, if matches!(first, Mark::Place(_)) { PLACE } else { SCENE });
            if others.len() > shown {
                let (all, hidden) = (spot.marks.clone(), others[shown..].to_vec());
                rests.push(Rest { at: spot.at + places[shown], all, hidden });
            }
        }
        let people = match (look.follow, walk.stop) {
            (Some(who), Some(_)) => vec![who],
            (None, Some(i)) => {
                cx.book.get(stage.order[i]).map(|n| walk::people(cx.book, n)).unwrap_or_default()
            }
            _ => vec![],
        };

        let mut taken: Vec<Rect> =
            pins.iter().map(|p| Rect::from_center_size(p.at, Vec2::splat(p.radius * 2.0))).collect();
        taken.extend(rests.iter().map(|r| Rect::from_center_size(r.at, Vec2::splat(SCENE * 2.0))));
        if let Some(at) = stop.filter(|_| !people.is_empty()) {
            taken.push(walk::marker_rect(at + BELOW, people.len()));
        }
        let card = Card::new(self, ui, cx, look).map(|card| card.corner(look, &spots, stop));
        taken.extend(card);
        taken.push(overlay::zoom_plate(look.view));
        let mut ink = Ink::default();
        for pin in &pins {
            self.sign(&mut ink, ui, cx, look, pin, false);
        }
        for rest in &rests {
            rest.sign(&mut ink, ui, look, false);
        }
        self.names(&mut ink, ui, cx, look, &spots, taken, &strength);
        let signs = mesh(ui, ink.shapes);
        let lines = mesh(ui, self.lines(cx, look, &key.paths));
        Drawn { key, lines, signs, letters: ink.letters, pins, rests, walk, stop, people, card }
    }

    /// `journey` are the scenes of the followed character.
    fn strength(&self, now: Option<usize>, journey: Option<&[usize]>, mark: Mark) -> f32 {
        let scene = |i: usize| {
            if journey.is_some_and(|j| j.binary_search(&i).is_err()) {
                ASIDE
            } else if now.is_some_and(|now| i > now) {
                LATER
            } else {
                1.0
            }
        };
        match mark {
            Mark::Scene(i) => scene(i),
            Mark::Place(_) if journey.is_none() => 1.0,
            Mark::Place(id) => {
                let guests = self.stage.guests.get(&id).map_or(&[][..], |g| g);
                guests.iter().map(|i| scene(*i)).fold(ASIDE, f32::max)
            }
        }
    }

    /// Names of the spots on screen, where there is room.
    #[allow(clippy::too_many_arguments)]
    fn names(
        &self,
        ink: &mut Ink,
        ui: &Ui,
        cx: &Cx,
        look: &Look,
        spots: &[Spot],
        mut taken: Vec<Rect>,
        strength: &impl Fn(Mark) -> f32,
    ) {
        let mut wanted = vec![];
        for s in spots {
            let mark = s.marks[0];
            let reach = if matches!(mark, Mark::Place(_)) { PLACE } else { SCENE };
            let above = spots::around((s.marks.len() - 1).min(FIT));
            let above = above.iter().map(|v| SCENE - v.y).fold(reach, f32::max);
            let text = match mark {
                Mark::Place(id) => widgets::title(sheet_name(cx.book, id), 15.0, look.ink.ink),
                Mark::Scene(i) => {
                    let font = FontId::new(13.0, serif_italic());
                    RichText::new(scene_name(cx.book, self.stage.order[i])).font(font).color(look.ink.ink)
                }
            };
            let galley = widgets::line(ui, text, 180.0);
            let size = galley.size() + vec2(4.0, 0.0);
            let current = look.now.is_some_and(|now| s.marks.contains(&Mark::Scene(now)));
            let rank = (!current, matches!(mark, Mark::Scene(_)), usize::MAX - s.marks.len());
            // The ring around the current stop needs room, too.
            let reach = if current { reach + 8.0 } else { reach };
            wanted.push((rank, Label { at: s.at, size, reach, above }, (galley, strength(mark))));
        }
        wanted.sort_by_key(|w| w.0);
        // Names stay on the paper: their colour is made for it.
        let edge = look.view.intersect(look.picture);
        taken.extend([
            edge.with_min_y(edge.bottom()).with_max_y(edge.bottom() + 40.0),
            edge.with_min_x(edge.right()).with_max_x(edge.right() + 200.0),
            edge.with_max_x(edge.left()).with_min_x(edge.left() - 200.0),
        ]);
        let (labels, texts): (Vec<Label>, Vec<_>) = wanted.into_iter().map(|w| (w.1, w.2)).unzip();
        for (rect, (galley, strength)) in spots::labels(&labels, &taken).into_iter().zip(texts) {
            if let Some(rect) = rect {
                ink.write(&look.ink, rect.min + vec2(2.0, 0.0), galley, strength);
            }
        }
    }

    /// The journeys up to the scene of the moment.
    fn lines(&self, cx: &Cx, look: &Look, shown: &BTreeSet<Option<SheetId>>) -> Vec<Shape> {
        let mut shapes = vec![];
        let mut lanes = Lanes::default();
        let journeys = self.stage.journeys.iter().enumerate().filter(|(_, j)| shown.contains(&j.who));
        let edge = look.ink.page.gamma_multiply(0.7);
        let width = if look.follow.is_some() { 3.2 } else { 2.5 };
        for (n, journey) in journeys {
            let color = journey_color(cx, &look.ink, journey.who);
            let mut legs = path::legs(&journey.stops, &self.stage.at);
            let lane: Vec<usize> = legs.iter().map(|l| lanes.of(n, l)).collect();
            if let Some(now) = look.now {
                legs.truncate(legs.partition_point(|l| l.until <= now));
            }
            // A way that is taken twice is one line, as strong as the last time.
            let mut seen = HashSet::new();
            let last: Vec<(usize, &Leg)> = legs
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, l)| seen.insert([l.from, l.to].map(|s| s.map(f32::to_bits))))
                .collect();
            for (i, leg) in last.into_iter().rev() {
                let (from, to) = (on_screen(look.picture, leg.from), on_screen(look.picture, leg.to));
                if !look.view.expand(from.distance(to) * 0.5).intersects(Rect::from_two_pos(from, to)) {
                    continue;
                }
                let age = if look.now.is_some() { legs.len() - 1 - i } else { 0 };
                let strength = (1.0 - age as f32 * 0.14).max(0.35);
                let way = path::bow(from, to, lane[i]);
                let all = path::length(&way);
                let rim = RIM.min(all * 0.25);
                let way = path::piece(&way, rim, all - rim - 1.0);
                let [color, edge] = [color, edge].map(|c| c.gamma_multiply(strength));
                path::shapes(&mut shapes, &way, width, color, edge, true);
            }
        }
        shapes
    }
}

/// A circle as small as a pin looks round with this many corners.
const CORNERS: usize = 24;

/// Everything in one piece, which can be shown again at no cost. The pins are hundreds of circles
/// with a few looks, so each look is worked out once and then stamped.
fn mesh(ui: &Ui, shapes: Vec<Shape>) -> Arc<Mesh> {
    let options = ui.ctx().tessellation_options(|o| *o);
    let mut pen = Tessellator::new(ui.ctx().pixels_per_point(), options, [1, 1], vec![]);
    let mut mesh = Mesh::default();
    let mut stamps: HashMap<_, Mesh> = HashMap::new();
    mesh.reserve_vertices(shapes.len() * 6 * CORNERS);
    mesh.reserve_triangles(shapes.len() * 6 * CORNERS);
    for shape in shapes {
        let Shape::Circle(circle) = shape else {
            pen.tessellate_shape(shape, &mut mesh);
            continue;
        };
        let CircleShape { center, radius, fill, stroke } = circle;
        let stamp = stamps.entry((radius.to_bits(), fill, stroke.width.to_bits(), stroke.color));
        let stamp = stamp.or_insert_with(|| {
            let mut stamp = Mesh::default();
            let corner = |i: usize| (Vec2::angled(i as f32 / CORNERS as f32 * TAU) * radius).to_pos2();
            let corners = (0..CORNERS).map(corner).collect();
            pen.tessellate_shape(Shape::convex_polygon(corners, fill, stroke), &mut stamp);
            stamp
        });
        let first = mesh.vertices.len() as u32;
        mesh.indices.extend(stamp.indices.iter().map(|i| first + i));
        let moved = stamp.vertices.iter().map(|v| Vertex { pos: v.pos + center.to_vec2(), ..*v });
        mesh.vertices.extend(moved);
    }
    Arc::new(mesh)
}

/// The flag with the people hangs below the pin they stand on.
const BELOW: Vec2 = vec2(0.0, PLACE - 1.0);

/// A ring that closes around the current stop while the scene comes on, and then rests.
fn ring(ui: &Ui, ink: &Theme, at: Pos2, part: f32) {
    let p = ui.painter();
    p.circle_filled(at, PLACE + 7.0, ink.page.gamma_multiply(0.75));
    p.circle_stroke(at, PLACE + 5.0, Stroke::new(2.2, ink.accent));
    if part < 1.0 {
        let wide = PLACE + 5.0 + (1.0 - part) * 18.0;
        p.circle_stroke(at, wide, Stroke::new(2.5, ink.accent.gamma_multiply(part * 0.7)));
    }
}
