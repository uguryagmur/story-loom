//! The lines between the stops of a journey.

use super::camera::Share;
use crate::mirror;
use eframe::egui::{Color32, Painter, Pos2, Shape, Stroke};
use std::collections::HashMap;

const POINTS: usize = 28;
/// Lines keep this distance from the middle of a pin.
pub const RIM: f32 = 16.0;

/// The way from one stop to the next one at another spot. The numbers are places in the order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg {
    pub until: usize,
    pub from: Share,
    pub to: Share,
}

pub fn legs(stops: &[usize], at: &[Option<Share>]) -> Vec<Leg> {
    let stops: Vec<(usize, Share)> = stops.iter().filter_map(|i| Some((*i, at[*i]?))).collect();
    let pairs = stops.windows(2).filter(|w| w[0].1 != w[1].1);
    pairs.map(|w| Leg { until: w[1].0, from: w[0].1, to: w[1].1 }).collect()
}

/// Gives journeys that share a way lines beside each other.
#[derive(Default)]
pub struct Lanes(HashMap<[u32; 4], Vec<usize>>);
impl Lanes {
    pub fn of(&mut self, journey: usize, leg: &Leg) -> usize {
        let ([a, b], [c, d]) = (leg.from, leg.to);
        let lanes = self.0.entry([a, b, c, d].map(f32::to_bits)).or_default();
        lanes.iter().position(|j| *j == journey).unwrap_or_else(|| {
            lanes.push(journey);
            lanes.len() - 1
        })
    }
}

/// A soft bow to the left of the way, so that there and back are two lines.
pub fn bow(from: Pos2, to: Pos2, lane: usize) -> Vec<Pos2> {
    let way = to - from;
    let side = way.rot90() * if mirror::on() { -1.0 } else { 1.0 } * (0.13 + 0.09 * lane.min(6) as f32);
    let top = from + way / 2.0 + side * (260.0 / way.length().max(260.0)).sqrt();
    let at = |t: f32| {
        let (a, b) = (from + (top - from) * t, top + (to - top) * t);
        a + (b - a) * t
    };
    (0..=POINTS).map(|i| at(i as f32 / POINTS as f32)).collect()
}
pub fn length(line: &[Pos2]) -> f32 {
    line.windows(2).map(|w| w[0].distance(w[1])).sum()
}
/// The piece of a line between two distances from its start.
pub fn piece(line: &[Pos2], from: f32, to: f32) -> Vec<Pos2> {
    let mut out = vec![];
    let mut done = 0.0;
    for w in line.windows(2) {
        let step = w[0].distance(w[1]);
        let (start, end) = (from.max(done), to.min(done + step));
        if step > 0.0 && start <= end {
            let at = |d: f32| w[0] + (w[1] - w[0]) * ((d - done) / step);
            if out.is_empty() {
                out.push(at(start));
            }
            out.push(at(end));
        }
        done += step;
    }
    out
}

/// Paints a line over a lighter edge that keeps it readable on any picture.
pub fn paint(painter: &Painter, line: &[Pos2], width: f32, color: Color32, edge: Color32, arrow: bool) {
    let mut out = vec![];
    shapes(&mut out, line, width, color, edge, arrow);
    painter.extend(out);
}
/// What [`paint`] paints.
pub fn shapes(out: &mut Vec<Shape>, line: &[Pos2], width: f32, color: Color32, edge: Color32, arrow: bool) {
    let all = length(line);
    let head = if arrow { (width * 4.2).min(all * 0.6) } else { 0.0 };
    let shaft = piece(line, 0.0, all - head * 0.8);
    if shaft.len() < 2 {
        return;
    }
    let triangle = |grow: f32| {
        let (tip, base) = (line[line.len() - 1], piece(line, 0.0, all - head)[..].last().copied()?);
        let way = (tip - base).normalized();
        let side = way.rot90() * (head * 0.46 + grow);
        Some(vec![tip + way * grow * 1.6, base - way * grow + side, base - way * grow - side])
    };
    for (grow, wide, color) in [(1.5, width + 3.0, edge), (0.0, width, color)] {
        out.push(Shape::line(shaft.clone(), Stroke::new(wide, color)));
        if arrow && let Some(points) = triangle(grow) {
            out.push(Shape::convex_polygon(points, color, Stroke::NONE));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    #[test]
    fn a_leg_leads_to_the_next_other_spot() {
        let (a, b) = ([0.1, 0.1], [0.9, 0.9]);
        let at = [Some(a), Some(a), None, Some(b), Some(a)];
        let leg = |until, from, to| Leg { until, from, to };
        assert_eq!(legs(&[0, 1, 2, 3, 4], &at), [leg(3, a, b), leg(4, b, a)]);
        assert_eq!(legs(&[1, 4], &at), []);
        assert_eq!(legs(&[], &at), []);
    }

    #[test]
    fn journeys_on_the_same_way_lie_beside_each_other() {
        let mut lanes = Lanes::default();
        let there = Leg { until: 1, from: [0.0, 0.0], to: [1.0, 0.0] };
        let back = Leg { until: 2, from: there.to, to: there.from };
        assert_eq!((lanes.of(4, &there), lanes.of(7, &there)), (0, 1));
        assert_eq!((lanes.of(4, &there), lanes.of(7, &back)), (0, 0));
        let (a, b) = (pos2(0.0, 0.0), pos2(300.0, 0.0));
        let middle = |line: Vec<Pos2>| line[POINTS / 2].y;
        let (first, second, back) = (middle(bow(a, b, 0)), middle(bow(a, b, 1)), middle(bow(b, a, 0)));
        assert!((first - second).abs() > 8.0 && first * back < 0.0, "{first} {second} {back}");
    }

    #[test]
    fn pieces_of_a_line() {
        let line = [pos2(0.0, 0.0), pos2(10.0, 0.0), pos2(10.0, 10.0)];
        assert_eq!(length(&line), 20.0);
        assert_eq!(piece(&line, 5.0, 15.0), [pos2(5.0, 0.0), pos2(10.0, 0.0), pos2(10.0, 5.0)]);
        assert!(piece(&line, 15.0, 5.0).is_empty());
    }
}
