//! Where things are: the visible part of the chart, the course of the lines, their labels.

use super::tidy;
use eframe::egui::*;
use loom_core::{Relation, RelationId, SheetId};
use std::collections::{BTreeMap, HashMap};

/// Radius of a portrait in chart units.
pub const RADIUS: f32 = 32.0;
/// How far lines between the same two people are apart.
const LANE: f32 = 44.0;
const ZOOM: std::ops::RangeInclusive<f32> = 0.2..=2.5;

/// Which part of the chart is seen: chart units times `zoom`, moved by `pan`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub pan: Vec2,
    pub zoom: f32,
}
impl Camera {
    pub fn to_screen(self, canvas: Rect, p: Pos2) -> Pos2 {
        canvas.min + self.pan + p.to_vec2() * self.zoom
    }
    pub fn to_chart(self, canvas: Rect, p: Pos2) -> Pos2 {
        ((p - canvas.min - self.pan) / self.zoom).to_pos2()
    }
    /// Zooms while the chart under `at`, relative to the canvas, stays where it is.
    pub fn zoomed(self, by: f32, at: Vec2) -> Self {
        let zoom = (self.zoom * by).clamp(*ZOOM.start(), *ZOOM.end());
        Self { pan: at - (at - self.pan) * (zoom / self.zoom), zoom }
    }
    /// Shows everybody, with room for names around them and for the news above.
    pub fn fit(people: impl Iterator<Item = Pos2>, canvas: Vec2) -> Self {
        let mut all = Rect::NOTHING;
        people.for_each(|p| all.extend_with(p));
        if !all.is_finite() {
            return Self { pan: canvas / 2.0, zoom: 1.0 };
        }
        let all = Rect::from_min_max(all.min - vec2(95.0, 62.0), all.max + vec2(95.0, 82.0));
        const NEWS: f32 = 44.0;
        let high = (canvas.y - NEWS).max(canvas.y * 0.8);
        let zoom = (canvas.x / all.width()).min(high / all.height()).clamp(*ZOOM.start(), 1.25);
        let middle = vec2(canvas.x / 2.0, canvas.y - high / 2.0);
        Self { pan: middle - all.center().to_vec2() * zoom, zoom }
    }
    /// A step from here to `goal`, for gliding. `part` is 0..1.
    pub fn toward(self, goal: Self, part: f32) -> Self {
        if (self.pan - goal.pan).length() < 0.5 && (self.zoom - goal.zoom).abs() < 0.002 {
            return goal;
        }
        Self { pan: self.pan + (goal.pan - self.pan) * part, zoom: lerp(self.zoom..=goal.zoom, part) }
    }
}

/// How far the middle of each line is pushed aside, in chart units: lines between the same two
/// people stay apart, and a line avoids people who are not part of it.
pub fn bends(relations: &[Relation], at: &BTreeMap<SheetId, Pos2>) -> HashMap<RelationId, f32> {
    let mut pairs: BTreeMap<(SheetId, SheetId), Vec<RelationId>> = BTreeMap::new();
    for r in relations {
        if r.from != r.to && at.contains_key(&r.from) && at.contains_key(&r.to) {
            pairs.entry((r.from.min(r.to), r.from.max(r.to))).or_default().push(r.id);
        }
    }
    let mut out = HashMap::new();
    for ((a, b), ids) in pairs {
        let middle = (ids.len() - 1) as f32 / 2.0;
        // Labels are wide: lines above each other need less room than lines side by side.
        let steep = (at[&b] - at[&a]).normalized().y.abs();
        let lane = |i: usize| (i as f32 - middle) * (LANE + 60.0 * steep);
        let others: Vec<Pos2> = at.iter().filter(|(s, _)| **s != a && **s != b).map(|(_, p)| *p).collect();
        let hits = |bend: f32| -> usize {
            let curve = Curve::new(at[&a], at[&b], bend);
            let reach = curve.a.distance(curve.b) + bend.abs() * 2.0 + RADIUS;
            let near = others.iter().filter(|p| p.distance(curve.a) < reach);
            // A little lower than the portrait: the name belongs to it.
            let name = |p: Pos2| curve.distance(p + vec2(0.0, RADIUS + 16.0)) < 16.0;
            near.filter(|p| name(**p) || curve.distance(**p + vec2(0.0, 6.0)) < RADIUS + 12.0).count()
        };
        let ways = [0.0, 50.0, -50.0, 90.0, -90.0, 130.0, -130.0];
        let cost = |way: f32| (0..ids.len()).map(|i| hits(way + lane(i))).sum::<usize>();
        let mut best = (usize::MAX, 0.0);
        for way in ways {
            let cost = cost(way);
            if cost < best.0 {
                best = (cost, way);
            }
            if cost == 0 {
                break;
            }
        }
        out.extend(ids.iter().enumerate().map(|(i, id)| (*id, best.1 + lane(i))));
    }
    out
}

/// A line that bows aside in the middle.
#[derive(Clone, Copy, Debug)]
pub struct Curve {
    pub a: Pos2,
    control: Pos2,
    pub b: Pos2,
}
impl Curve {
    pub fn new(a: Pos2, b: Pos2, bend: f32) -> Self {
        let aside = (b - a).normalized().rot90() * bend * 2.0;
        Self { a, control: a.lerp(b, 0.5) + aside, b }
    }
    pub fn reversed(self) -> Self {
        Self { a: self.b, control: self.control, b: self.a }
    }
    pub fn at(&self, t: f32) -> Pos2 {
        self.a.lerp(self.control, t).lerp(self.control.lerp(self.b, t), t)
    }
    fn distance(&self, p: Pos2) -> f32 {
        const STEPS: usize = 12;
        let points: Vec<Pos2> = (0..=STEPS).map(|i| self.at(i as f32 / STEPS as f32)).collect();
        distance(&points, p)
    }
    /// The points between two portraits that keep `gap` clear around their centres.
    pub fn between(&self, gap: f32) -> Vec<Pos2> {
        const STEPS: usize = 40;
        let clear = |t: f32| {
            let p = self.at(t);
            p.distance(self.a) >= gap && p.distance(self.b) >= gap
        };
        let ts = (0..=STEPS * 4).map(|i| i as f32 / (STEPS * 4) as f32);
        let mut inside = ts.filter(|t| clear(*t));
        let Some(first) = inside.next() else { return vec![] };
        let last = inside.next_back().unwrap_or(first);
        (0..=STEPS).map(|i| self.at(lerp(first..=last, i as f32 / STEPS as f32))).collect()
    }
}

/// How far a point is from a line.
pub fn distance(line: &[Pos2], p: Pos2) -> f32 {
    let part = |a: Pos2, b: Pos2| {
        let d = b - a;
        let t = ((p - a).dot(d) / d.length_sq().max(1e-6)).clamp(0.0, 1.0);
        p.distance(a + d * t)
    };
    line.windows(2).map(|w| part(w[0], w[1])).fold(f32::INFINITY, f32::min)
}

/// Finds a place on its line for every label, away from portraits, names and other labels, the
/// first ones first. Where the whole label does not fit there is only its sign, of size `sign`;
/// `None` where even that would cover something.
pub fn place_labels(lines: &[(&[Pos2], Vec2)], people: &[Rect], sign: f32) -> Vec<Option<Rect>> {
    const PLACES: [f32; 15] =
        [0.5, 0.44, 0.56, 0.38, 0.62, 0.32, 0.68, 0.26, 0.74, 0.2, 0.8, 0.14, 0.86, 0.08, 0.92];
    let mut taken = people.to_vec();
    let mut place = |(line, size): &(&[Pos2], Vec2)| {
        let last = line.len().checked_sub(1)? as f32;
        let free = |size: Vec2| {
            let rects =
                PLACES.iter().map(|t| Rect::from_center_size(line[(last * t).round() as usize], size));
            rects.into_iter().find(|r| !taken.iter().any(|t| t.intersects(r.expand2(vec2(3.0, 2.0)))))
        };
        let found = free(*size).or_else(|| free(Vec2::splat(sign)))?;
        taken.push(found);
        Some(found)
    };
    lines.iter().map(&mut place).collect()
}

/// The line without the ends that would run through the names of its two people.
pub fn outside(line: Vec<Pos2>, names: [Option<Rect>; 2]) -> Vec<Pos2> {
    let free = |p: &Pos2| !names.iter().flatten().any(|n| n.contains(*p));
    let (Some(first), Some(last)) = (line.iter().position(free), line.iter().rposition(free)) else {
        return line;
    };
    // Very short lines rather touch a name than disappear.
    if last - first < line.len() / 4 { line } else { line[first..=last].to_vec() }
}

/// Draws somebody to the place of others when they are nearly in line. Returns the place and
/// the guides to show: x for an upright one, y for a level one.
pub fn align(p: Pos2, others: impl Iterator<Item = Pos2> + Clone, near: f32) -> (Pos2, [Option<f32>; 2]) {
    let snap = |v: f32, axis: usize| {
        let gaps = others.clone().map(|o| o[axis]).filter(|o| (o - v).abs() <= near);
        gaps.min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs()))
    };
    let guides = [snap(p.x, 0), snap(p.y, 1)];
    (pos2(guides[0].unwrap_or(p.x), guides[1].unwrap_or(p.y)), guides)
}

/// Whether there is room for names: rows are far enough apart on the screen.
pub fn names_fit(zoom: f32) -> bool {
    zoom * tidy::ROW > 42.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::RelationKind;

    fn tie(id: u64, from: u64, to: u64) -> Relation {
        let (from, to) = (SheetId(from), SheetId(to));
        let (label, span) = Default::default();
        Relation { id: RelationId(id), from, to, kind: RelationKind::Other, label, span }
    }

    #[test]
    fn lines_between_the_same_people_stay_apart_in_both_directions() {
        let at = BTreeMap::from([(SheetId(1), pos2(0.0, 0.0)), (SheetId(2), pos2(300.0, 0.0))]);
        let bends = bends(&[tie(1, 1, 2), tie(2, 2, 1), tie(3, 1, 2), tie(4, 1, 1), tie(5, 1, 9)], &at);
        assert_eq!(bends.len(), 3, "no line to oneself or to somebody who is not here");
        let middle = |id| Curve::new(at[&SheetId(1)], at[&SheetId(2)], bends[&RelationId(id)]).at(0.5);
        assert_eq!([middle(1).y, middle(2).y, middle(3).y], [44.0, 0.0, -44.0]);
    }

    #[test]
    fn a_line_goes_around_somebody_in_between() {
        let mut at = BTreeMap::from([(SheetId(1), pos2(0.0, 0.0)), (SheetId(2), pos2(400.0, 0.0))]);
        assert_eq!(bends(&[tie(1, 1, 2)], &at)[&RelationId(1)], 0.0);
        at.insert(SheetId(3), pos2(200.0, 5.0));
        assert!(bends(&[tie(1, 1, 2)], &at)[&RelationId(1)].abs() > RADIUS);
    }

    #[test]
    fn zooming_keeps_the_place_under_the_pointer() {
        let canvas = Rect::from_min_size(pos2(80.0, 40.0), vec2(800.0, 600.0));
        let camera = Camera { pan: vec2(30.0, -20.0), zoom: 0.8 };
        let pointer = pos2(400.0, 300.0);
        let before = camera.to_chart(canvas, pointer);
        let after = camera.zoomed(1.5, pointer - canvas.min).to_chart(canvas, pointer);
        assert!(before.distance(after) < 0.01);
        let people = [pos2(-500.0, 0.0), pos2(900.0, 700.0)];
        let fit = Camera::fit(people.into_iter(), canvas.size());
        assert!(people.iter().all(|p| canvas.contains(fit.to_screen(canvas, *p))));
        assert_eq!(Camera::fit([].into_iter(), canvas.size()).zoom, 1.0);
    }

    #[test]
    fn a_line_ends_beside_the_names_of_its_people() {
        let line: Vec<Pos2> = (0..=40).map(|i| pos2(i as f32 * 10.0, 0.0)).collect();
        let name = |x: f32| Some(Rect::from_center_size(pos2(x, 0.0), vec2(90.0, 20.0)));
        let free = outside(line.clone(), [name(0.0), name(400.0)]);
        assert_eq!((free[0].x, free[free.len() - 1].x), (50.0, 350.0));
        assert_eq!(outside(line.clone(), [name(0.0), None]).len(), line.len() - 5);
        let wide = Some(Rect::EVERYTHING);
        assert_eq!(outside(line.clone(), [wide, None]), line, "better covered than gone");
    }

    #[test]
    fn labels_make_room_for_each_other() {
        let line: Vec<Pos2> = (0..=40).map(|i| pos2(i as f32 * 10.0, 0.0)).collect();
        let size = vec2(60.0, 20.0);
        let at = place_labels(&[(&line, size), (&line, size), (&[], size)], &[], 22.0);
        assert!((at[0].unwrap().center().x - at[1].unwrap().center().x).abs() > 60.0);
        assert_eq!(at[2], None, "no line, no label");
        // Many on one short line: some are only a sign, some are not there, none is covered.
        let person = Rect::from_center_size(pos2(0.0, 0.0), vec2(40.0, 40.0));
        let many = place_labels(&[(&line[..], vec2(150.0, 20.0)); 12], &[person], 22.0);
        let shown: Vec<Rect> = many.iter().flatten().copied().collect();
        assert!(shown.len() < 12 && shown.iter().any(|r| r.width() == 22.0));
        for (i, a) in shown.iter().enumerate() {
            assert!(!a.intersects(person) && shown[..i].iter().all(|b| !a.intersects(*b)), "{a:?}");
        }
        assert_eq!(align(pos2(3.0, 50.0), [pos2(0.0, 0.0)].into_iter(), 5.0).0, pos2(0.0, 50.0));
    }
}
