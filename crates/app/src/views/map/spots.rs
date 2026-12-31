//! Pins that stand together, and names that keep out of each other's way.

use eframe::egui::{Pos2, Rect, Vec2, vec2};
use loom_core::SheetId;
use std::collections::HashMap;

/// Pins closer than this share a spot.
const NEAR: f32 = 17.0;
/// Radius of a place and of a scene.
pub const PLACE: f32 = 13.0;
pub const SCENE: f32 = 9.5;
/// Half circles above the pin in the middle: how far away, how many.
const ARCS: [(f32, usize); 2] = [(27.0, 5), (48.0, 8)];
/// More pins than this do not fit around one spot; the last one stands for the rest.
pub const FIT: usize = ARCS[0].1 + ARCS[1].1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    Place(SheetId),
    /// Place in the order of the scenes.
    Scene(usize),
}

/// Everything that stands at one point. The first mark is in the middle.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub at: Pos2,
    pub marks: Vec<Mark>,
}

/// `scenes` come with the place on whose pin they stand, if it is not their own.
pub fn gather(places: &[(SheetId, Pos2)], scenes: &[(usize, Pos2, Option<SheetId>)]) -> Vec<Spot> {
    let mut spots: Vec<Spot> = vec![];
    let mut hosts = HashMap::new();
    // Only the squares around a pin can hold a spot that is near.
    let mut squares: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    let mut join = |spots: &mut Vec<Spot>, at: Pos2, mark| {
        let (x, y) = ((at.x / NEAR).floor() as i32, (at.y / NEAR).floor() as i32);
        let around = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (x + dx, y + dy)));
        let near = around.filter_map(|s| squares.get(&s)).flatten();
        let i = near.copied().filter(|i| spots[*i].at.distance(at) < NEAR).min().unwrap_or(spots.len());
        if i == spots.len() {
            spots.push(Spot { at, marks: vec![] });
            squares.entry((x, y)).or_default().push(i);
        }
        spots[i].marks.push(mark);
        i
    };
    for (id, at) in places {
        hosts.insert(*id, join(&mut spots, *at, Mark::Place(*id)));
    }
    for (i, at, host) in scenes {
        match host.and_then(|h| hosts.get(&h)) {
            Some(spot) => spots[*spot].marks.push(Mark::Scene(*i)),
            None => _ = join(&mut spots, *at, Mark::Scene(*i)),
        }
    }
    spots
}

/// Where `count` pins go around the one in the middle.
pub fn around(count: usize) -> Vec<Vec2> {
    let mut out = vec![];
    for (far, room) in ARCS {
        let here = (count - out.len()).min(room);
        let step = 2.0 * ((SCENE + 1.0) / far).asin();
        let first = -(here as f32 - 1.0) / 2.0 * step;
        out.extend((0..here).map(|i| {
            let turn = first + i as f32 * step;
            vec2(turn.sin(), -turn.cos()) * far
        }));
    }
    out
}

/// A name beside a pin with radius `reach`; `above` is how high the pins around it stand.
pub struct Label {
    pub at: Pos2,
    pub size: Vec2,
    pub reach: f32,
    pub above: f32,
}

/// Finds a free place for each name, the most important first; `None` for those without one.
pub fn labels(wanted: &[Label], pins: &[Rect]) -> Vec<Option<Rect>> {
    let mut taken = pins.to_vec();
    let find = |l: &Label| {
        let half = l.size / 2.0;
        let (x, y) = (l.reach + 5.0 + half.x, l.reach + 2.0 + half.y);
        let options = [vec2(0.0, y), vec2(x, 0.0), vec2(-x, 0.0), vec2(0.0, -(l.above + 2.0 + half.y))];
        let options = options.map(|o| Rect::from_center_size(l.at + o, l.size));
        let free = options.into_iter().find(|r| !taken.iter().any(|t| t.intersects(*r)))?;
        taken.push(free.expand2(vec2(4.0, 0.0)));
        Some(free)
    };
    wanted.iter().map(find).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    #[test]
    fn pins_at_one_spot_gather_around_the_place() {
        let (home, sea) = (SheetId(1), SheetId(2));
        let places = [(home, pos2(100.0, 100.0)), (sea, pos2(300.0, 100.0))];
        let scenes = [
            (0, pos2(100.0, 100.0), Some(home)),
            (1, pos2(305.0, 104.0), None),
            (2, pos2(200.0, 200.0), None),
            (3, pos2(200.0, 201.0), None),
        ];
        let spots = gather(&places, &scenes);
        let marks: Vec<_> = spots.iter().map(|s| s.marks.clone()).collect();
        use Mark::*;
        assert_eq!(
            marks,
            [vec![Place(home), Scene(0)], vec![Place(sea), Scene(1)], vec![Scene(2), Scene(3)]]
        );
    }

    #[test]
    fn every_pin_of_a_spot_can_be_reached() {
        for count in 0..=FIT {
            let mut all = vec![(Vec2::ZERO, PLACE)];
            all.extend(around(count).into_iter().map(|v| (v, SCENE)));
            assert_eq!(all.len(), count + 1);
            for (i, a) in all.iter().enumerate() {
                for b in &all[..i] {
                    assert!((a.0 - b.0).length() >= a.1 + b.1, "{count} pins: {a:?} covers {b:?}");
                }
            }
        }
    }

    #[test]
    fn names_make_room_and_thin_out() {
        let label = |x: f32| Label { at: pos2(x, 0.0), size: vec2(80.0, 16.0), reach: 10.0, above: 10.0 };
        let pin = |x: f32| Rect::from_center_size(pos2(x, 0.0), Vec2::splat(20.0));
        let far = labels(&[label(0.0), label(500.0)], &[pin(0.0), pin(500.0)]);
        assert!(far.iter().flatten().all(|r| r.center().y > 10.0) && far.len() == 2);
        let close: Vec<Label> = (0..12).map(|i| label(i as f32 * 22.0)).collect();
        let pins: Vec<Rect> = (0..12).map(|i| pin(i as f32 * 22.0)).collect();
        let found = labels(&close, &pins);
        assert!(found[0].is_some() && found.iter().any(Option::is_none));
        let shown: Vec<Rect> = found.into_iter().flatten().collect();
        for (i, a) in shown.iter().enumerate() {
            assert!(shown[..i].iter().chain(&pins).all(|b| !a.intersects(*b)));
        }
    }
}
