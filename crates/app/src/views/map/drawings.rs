//! The collection of drawings for maps. Each is made of areas and lines, so that it is sharp at any
//! size, and it looks the same every time.

mod dry;
mod edge;
mod green;
mod heights;
mod ink;
mod land;
mod pen;
mod signs;
mod water;

use crate::{
    i18n::msg,
    theme::{mix, tone},
};
use eframe::egui::{emath::Rot2, *};
pub use pen::{Art, Mark};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

/// One kind of thing one can put on a map.
pub struct Kind {
    /// Part of the names in the files: never change it.
    pub name: &'static str,
    /// For `tr`.
    pub title: &'static str,
    /// How many different drawings there are. Files know them by number: add new ones at the end.
    pub count: usize,
    /// Its longer side at first, as a part of the width of the map.
    pub size: f32,
    /// What is higher lies above what is lower when it is put down.
    pub level: u8,
    draw: fn(usize) -> Art,
}

const fn kind(
    name: &'static str,
    title: &'static str,
    count: usize,
    size: f32,
    level: u8,
    draw: fn(usize) -> Art,
) -> Kind {
    Kind { name, title, count, size, level, draw }
}

pub const ALL: [Kind; 20] = [
    kind("ocean", msg!("Seas and oceans"), 6, 0.42, 0, water::ocean),
    kind("continent", msg!("Continents"), 8, 0.5, 1, land::continent),
    kind("island", msg!("Islands"), 10, 0.16, 2, land::island),
    kind("coast", msg!("Coasts and reefs"), 6, 0.14, 2, land::coast),
    kind("lake", msg!("Lakes"), 8, 0.12, 3, water::lake),
    kind("river", msg!("Rivers"), 8, 0.22, 4, water::river),
    kind("waterfall", msg!("Waterfalls"), 5, 0.07, 6, water::waterfall),
    kind("mountain", msg!("Mountains"), 10, 0.11, 6, heights::mountain),
    kind("volcano", msg!("Volcanoes"), 7, 0.1, 6, heights::volcano),
    kind("hill", msg!("Hills"), 7, 0.1, 5, heights::hill),
    kind("canyon", msg!("Cliffs and canyons"), 6, 0.12, 5, heights::canyon),
    kind("forest", msg!("Forests"), 10, 0.12, 7, green::forest),
    kind("jungle", msg!("Palms and jungle"), 6, 0.1, 7, green::jungle),
    kind("grassland", msg!("Grassland and fields"), 7, 0.15, 3, green::grassland),
    kind("swamp", msg!("Swamps"), 5, 0.14, 3, green::swamp),
    kind("desert", msg!("Deserts"), 8, 0.2, 3, dry::desert),
    kind("ice", msg!("Ice and snow"), 8, 0.14, 3, dry::ice),
    kind("cave", msg!("Caves and rocks"), 6, 0.07, 6, dry::rocks),
    kind("town", msg!("Towns and buildings"), 10, 0.07, 8, signs::town),
    kind("ship", msg!("Ships and sea creatures"), 8, 0.08, 8, signs::ship),
];

/// "volcano-3" is the third volcano.
pub fn name(kind: &Kind, n: usize) -> String {
    format!("{}-{}", kind.name, n + 1)
}
/// `None` for a drawing that only a newer version has.
pub fn find(name: &str) -> Option<(&'static Kind, usize)> {
    let (kind, n) = name.rsplit_once('-')?;
    let kind = ALL.iter().find(|k| k.name == kind)?;
    let n: usize = n.parse().ok()?;
    (1..=kind.count).contains(&n).then(|| (kind, n - 1))
}

/// How wide a drawing is at first, as a part of the map.
pub fn first_width(kind: &Kind, art: &Art) -> f32 {
    kind.size * art.part / art.high.max(1.0)
}

/// The drawing with this name; it is made once.
pub fn art(name: &str) -> Option<Rc<Art>> {
    thread_local!(static MADE: RefCell<HashMap<String, Rc<Art>>> = RefCell::default());
    MADE.with_borrow_mut(|made| {
        if let Some(art) = made.get(name) {
            return Some(art.clone());
        }
        let (kind, n) = find(name)?;
        let art = Rc::new((kind.draw)(n));
        made.insert(name.into(), art.clone());
        Some(art)
    })
}

/// Where a drawing is on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: Pos2,
    pub width: f32,
    /// Clockwise, in degrees.
    pub turn: f32,
    pub flip: bool,
}

impl Spot {
    pub fn to_screen(&self, p: Pos2) -> Pos2 {
        let x = if self.flip { -p.x } else { p.x };
        self.at + Rot2::from_angle(self.turn.to_radians()) * (vec2(x, p.y) * self.width)
    }
    pub fn to_art(&self, p: Pos2) -> Pos2 {
        let v = Rot2::from_angle(-self.turn.to_radians()) * (p - self.at) / self.width;
        pos2(if self.flip { -v.x } else { v.x }, v.y)
    }
    pub fn corners(&self, art: &Art) -> [Pos2; 4] {
        let y = art.high / 2.0;
        [pos2(-0.5, -y), pos2(0.5, -y), pos2(0.5, y), pos2(-0.5, y)].map(|p| self.to_screen(p))
    }
    pub fn bounds(&self, art: &Art) -> Rect {
        Rect::from_points(&self.corners(art))
    }
}

/// What the triangles of a drawing depend on: which one it is, about how large, how fine the
/// pixels are, and whether it is night.
type Cut = (*const Art, i32, u32, Option<Color32>);
/// The drawing stays with its triangles, so that no other can get its address.
type Made = (Rc<Art>, Rc<Mesh>);
/// More than one sees at once; after that the old ones go.
const KEPT: usize = 600;

pub fn paint(p: &Painter, art: &Rc<Art>, spot: &Spot, night: Option<Color32>) {
    let mut mesh = Mesh::default();
    add(&mut mesh, p, art, spot, night);
    if !mesh.is_empty() {
        p.add(mesh);
    }
}

/// Adds a drawing to others that are painted at once.
pub fn add(all: &mut Mesh, p: &Painter, art: &Rc<Art>, spot: &Spot, night: Option<Color32>) {
    thread_local!(static CUT: RefCell<HashMap<Cut, Made>> = RefCell::default());
    if !p.clip_rect().intersects(spot.bounds(art)) {
        return;
    }
    // Five sizes until it is twice as wide.
    let step = (spot.width.max(1.0).log2() * 5.0).round() as i32;
    let pixels = p.ctx().pixels_per_point();
    let key = (Rc::as_ptr(art), step, pixels.to_bits(), night);
    let (_, mesh) = CUT.with_borrow_mut(|cut| {
        if cut.len() > KEPT {
            cut.clear();
        }
        let make = || {
            let width = 2.0_f32.powf(step as f32 / 5.0);
            // A little dimmer at night, like the picture below.
            let color = |c| night.map_or(tone(c), |bg| mix(tone(c), bg, 0.16));
            let mut mesh = ink::mesh(&art.marks, width, 1.0 / pixels, &color);
            mesh.vertices.iter_mut().for_each(|v| v.pos = (v.pos.to_vec2() / width).to_pos2());
            (art.clone(), Rc::new(mesh))
        };
        cut.entry(key).or_insert_with(make).clone()
    });
    let first = all.vertices.len() as u32;
    let (sin, cos) = spot.turn.to_radians().sin_cos();
    let (right, down) = (vec2(cos, sin) * spot.width, vec2(-sin, cos) * spot.width);
    let right = if spot.flip { -right } else { right };
    all.vertices.extend(
        mesh.vertices
            .iter()
            .map(|v| epaint::Vertex { pos: spot.at + right * v.pos.x + down * v.pos.y, ..*v }),
    );
    all.indices.extend(mesh.indices.iter().map(|i| first + i));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_five_to_ten_drawings_and_all_are_different() {
        let mut seen: Vec<(String, Rc<Art>)> = vec![];
        for kind in &ALL {
            assert!((5..=10).contains(&kind.count), "{}", kind.name);
            for n in 0..kind.count {
                let name = name(kind, n);
                let art = art(&name).expect("it can be found by its name");
                assert!(art.high > 0.1 && art.high < 9.0, "{name}: {}", art.high);
                assert!(!art.marks.is_empty() && art.marks.len() < 1000, "{name}: {}", art.marks.len());
                for (other, old) in &seen {
                    assert!(**old != *art, "{name} looks like {other}");
                }
                seen.push((name, art));
            }
        }
    }

    #[test]
    fn a_drawing_fills_its_frame() {
        for kind in &ALL {
            for n in 0..kind.count {
                let art = (kind.draw)(n);
                let all = art.points().fold(Rect::NOTHING, |r, p| r | Rect::from_pos(p));
                let want = Rect::from_center_size(Pos2::ZERO, vec2(1.0, art.high));
                assert!((all.min - want.min).length() < 0.01 && (all.max - want.max).length() < 0.01);
                assert!(art.points().all(|p| p.x.is_finite() && p.y.is_finite()));
            }
        }
    }

    #[test]
    fn what_is_drawn_can_be_hit_however_it_lies() {
        let island = art("island-1").unwrap();
        for (turn, flip) in [(0.0, false), (70.0, true), (200.0, false)] {
            let spot = Spot { at: pos2(300.0, 200.0), width: 100.0, turn, flip };
            let p = spot.to_screen(pos2(0.2, 0.1));
            assert!((spot.to_art(p) - pos2(0.2, 0.1)).length() < 1e-3);
            assert!(island.hit(spot.to_art(spot.at), 0.02));
            assert!(!island.hit(spot.to_art(pos2(420.0, 200.0)), 0.02));
        }
    }

    #[test]
    fn an_unknown_drawing_is_none() {
        for name in ["", "river", "river-0", "river-99", "moon-1", "river-x"] {
            assert!(find(name).is_none() && art(name).is_none(), "{name}");
        }
    }
}
