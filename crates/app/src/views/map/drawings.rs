//! The collection of drawings for maps. Each is made of areas and lines, so that it is sharp at any
//! size, and it looks the same every time.

mod beasts;
mod country;
mod dry;
mod edge;
mod faith;
mod green;
mod group;
mod heights;
mod ink;
mod kinds;
mod land;
mod modern;
mod pen;
mod sea;
mod settle;
mod signs;
mod story;
mod war;
mod water;
pub mod ways;

use crate::theme::{mix, tone};
use eframe::egui::{emath::Rot2, *};
pub use group::Group;
pub use kinds::ALL;
use loom_core::Piece;
pub use pen::{Art, Mark};
use std::{
    cell::RefCell,
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    rc::Rc,
};

/// One kind of thing one can put on a map.
pub struct Kind {
    /// Part of the names in the files: never change it.
    pub name: &'static str,
    /// For `tr`.
    pub title: &'static str,
    /// The section of the collection.
    pub group: Group,
    /// How many different drawings there are.
    pub count: usize,
    /// Its longer side at first, as a part of the width of the map.
    pub size: f32,
    /// What is higher lies above what is lower when it is put down.
    pub level: u8,
    /// A name is written inside the drawing and not below it.
    pub writing: bool,
    /// Files know the drawings by number: add new ones at the end.
    draw: &'static [Part],
}
/// How many drawings a module has of a kind, and what makes one of them.
type Part = (usize, fn(usize) -> Art);

impl Kind {
    fn make(&self, mut n: usize) -> Art {
        for (count, draw) in self.draw {
            if n < *count {
                return draw(n);
            }
            n -= count;
        }
        unreachable!("`find` only knows numbers below the sum of the parts")
    }
    /// Whether it is a line that one draws by hand.
    pub fn is_way(&self) -> bool {
        self.name == "way"
    }
}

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

thread_local!(static MADE: RefCell<HashMap<String, Rc<Art>>> = RefCell::default());

/// The drawing with this name; it is made once.
pub fn art(name: &str) -> Option<Rc<Art>> {
    MADE.with_borrow_mut(|made| {
        if let Some(art) = made.get(name) {
            return Some(art.clone());
        }
        let (kind, n) = find(name)?;
        let art = Rc::new(kind.make(n));
        made.insert(name.into(), art.clone());
        Some(art)
    })
}

/// The waves of the sea around the land.
pub fn waves() -> Rc<Art> {
    thread_local!(static WAVES: Rc<Art> = Rc::new(water::open()));
    WAVES.with(Rc::clone)
}

/// What was needed lately. When there is too much, all goes that nobody asked for since the last time.
struct Lately<K, V> {
    now: HashMap<K, V>,
    before: HashMap<K, V>,
}
impl<K: Hash + Eq, V: Clone> Lately<K, V> {
    fn new() -> Self {
        Self { now: HashMap::new(), before: HashMap::new() }
    }
    fn get(&mut self, key: &K) -> Option<V> {
        if let Some(v) = self.now.get(key) {
            return Some(v.clone());
        }
        let (key, v) = self.before.remove_entry(key)?;
        self.put(key, v.clone());
        Some(v)
    }
    fn has(&self, key: &K) -> bool {
        self.now.contains_key(key) || self.before.contains_key(key)
    }
    fn put(&mut self, key: K, v: V) {
        if self.now.len() >= KEPT {
            self.before = std::mem::take(&mut self.now);
        }
        self.now.insert(key, v);
    }
}

/// What a drawing on a map looks like: one of the collection, or the line she drew.
pub fn of(piece: &Piece) -> Option<Rc<Art>> {
    type Way = (usize, i32, Vec<[u32; 2]>);
    thread_local!(static WAYS: RefCell<Lately<u64, (Way, Rc<Art>)>> = RefCell::new(Lately::new()));
    let Some((_, n)) = find(&piece.drawing).filter(|(kind, _)| kind.is_way() && piece.way.len() > 1) else {
        return art(&piece.drawing);
    };
    // Eight sizes until it is twice as wide: nobody sees that a road is a little too broad.
    let step = (piece.size.max(1e-3).log2() * 8.0).round() as i32;
    let bits = || piece.way.iter().map(|p| p.map(f32::to_bits));
    let mut hash = DefaultHasher::new();
    (n, step).hash(&mut hash);
    bits().for_each(|p| p.hash(&mut hash));
    let key = hash.finish();
    WAYS.with_borrow_mut(|ways| {
        if let Some((way, art)) = ways.get(&key)
            && (way.0, way.1) == (n, step)
            && way.2.iter().copied().eq(bits())
        {
            return Some(art);
        }
        let art = Rc::new(ways::art(n, &piece.way, 2.0_f32.powf(step as f32 / 8.0)));
        ways.put(key, ((n, step, bits().collect()), art.clone()));
        Some(art)
    })
}
/// Whether a drawing on a map is at this point of its own, or so near.
pub fn hit(piece: &Piece, p: Pos2, near: f32) -> bool {
    match find(&piece.drawing) {
        // Its words are what one sees of it.
        Some((kind, _)) if kind.writing => {
            art(&piece.drawing).is_some_and(|art| p.x.abs() < 0.5 + near && p.y.abs() < art.high / 2.0 + near)
        }
        Some((kind, n)) if kind.is_way() && piece.way.len() > 1 => {
            ways::distance(&piece.way, p) < near + ways::WIDTHS[n] / piece.size.max(1e-3) / 2.0
        }
        _ => art(&piece.drawing).is_some_and(|art| art.hit(p, near)),
    }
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
/// More than one sees at once.
const KEPT: usize = 600;
thread_local!(static CUT: RefCell<Lately<Cut, Made>> = RefCell::new(Lately::new()));

fn cut(art: &Rc<Art>, width: f32, pixels: f32, night: Option<Color32>) -> Cut {
    // Five sizes until it is twice as wide.
    let step = (width.max(1.0).log2() * 5.0).round() as i32;
    (Rc::as_ptr(art), step, pixels.to_bits(), night)
}

/// Whether a drawing of the collection can be painted at once, in a square with this side.
pub fn is_ready(ctx: &Context, name: &str, side: f32, night: Option<Color32>) -> bool {
    let made = MADE.with_borrow(|made| made.get(name).cloned());
    made.is_some_and(|art| {
        let key = cut(&art, fitting(&art, side), ctx.pixels_per_point(), night);
        CUT.with_borrow(|cut| cut.has(&key))
    })
}
/// How wide a drawing is that fills a square.
pub fn fitting(art: &Art, side: f32) -> f32 {
    side.min(side / art.high)
}

pub fn paint(p: &Painter, art: &Rc<Art>, spot: &Spot, night: Option<Color32>) {
    let mut mesh = Mesh::default();
    add(&mut mesh, p, art, spot, night, 1.0);
    if !mesh.is_empty() {
        p.add(mesh);
    }
}
/// Paints a drawing that looks different in every frame and is not worth keeping.
pub fn paint_once(p: &Painter, art: &Art, spot: &Spot) {
    let mut mesh = Mesh::default();
    place(
        &mut mesh,
        &ink::mesh(&art.marks, spot.width, 1.0 / p.pixels_per_point(), &tone),
        spot,
        1.0,
        spot.width,
    );
    p.add(mesh);
}

/// The triangles of a drawing about this wide, which are made once.
pub fn triangles(ctx: &Context, art: &Rc<Art>, width: f32, night: Option<Color32>) -> Rc<Mesh> {
    let pixels = ctx.pixels_per_point();
    let key = cut(art, width, pixels, night);
    CUT.with_borrow_mut(|cut| {
        if let Some((_, mesh)) = cut.get(&key) {
            return mesh;
        }
        let width = 2.0_f32.powf(key.1 as f32 / 5.0);
        // A little dimmer at night, like the picture below.
        let color = |c| night.map_or(tone(c), |bg| mix(tone(c), bg, 0.16));
        let mut mesh = ink::mesh(&art.marks, width, 1.0 / pixels, &color);
        mesh.vertices.iter_mut().for_each(|v| v.pos = (v.pos.to_vec2() / width).to_pos2());
        let mesh = Rc::new(mesh);
        cut.put(key, (art.clone(), mesh.clone()));
        mesh
    })
}

/// Adds a drawing to others that are painted at once. `strength` is 1, or less for what is pale.
pub fn add(all: &mut Mesh, p: &Painter, art: &Rc<Art>, spot: &Spot, night: Option<Color32>, strength: f32) {
    if !p.clip_rect().intersects(spot.bounds(art)) {
        return;
    }
    place(all, &triangles(p.ctx(), art, spot.width, night), spot, strength, 1.0);
}

/// Puts the triangles of a drawing, which are `unit` wide, where they belong.
fn place(all: &mut Mesh, mesh: &Mesh, spot: &Spot, strength: f32, unit: f32) {
    let first = all.vertices.len() as u32;
    let (sin, cos) = spot.turn.to_radians().sin_cos();
    let width = spot.width / unit;
    let (right, down) = (vec2(cos, sin) * width, vec2(-sin, cos) * width);
    let right = if spot.flip { -right } else { right };
    let pos = |p: Pos2| spot.at + right * p.x + down * p.y;
    if strength < 1.0 {
        let pale = |v: &epaint::Vertex| epaint::Vertex {
            pos: pos(v.pos),
            color: v.color.gamma_multiply(strength),
            ..*v
        };
        all.vertices.extend(mesh.vertices.iter().map(pale));
    } else {
        all.vertices.extend(mesh.vertices.iter().map(|v| epaint::Vertex { pos: pos(v.pos), ..*v }));
    }
    all.indices.extend(mesh.indices.iter().map(|i| first + i));
}

#[cfg(test)]
mod tests {
    use super::{kinds::kind, *};

    #[test]
    fn every_kind_has_five_to_thirty_drawings_and_all_are_different() {
        // Only those with the same number are compared point by point.
        let print = |art: &Art| {
            let mut hash = DefaultHasher::new();
            art.points().for_each(|p| [p.x + 0.0, p.y + 0.0].map(f32::to_bits).hash(&mut hash));
            hash.finish()
        };
        let mut seen: HashMap<u64, Vec<(String, Rc<Art>)>> = HashMap::new();
        for kind in &ALL {
            assert!((5..=30).contains(&kind.count), "{}", kind.name);
            for n in 0..kind.count {
                let name = name(kind, n);
                let art = art(&name).expect("it can be found by its name");
                assert!(art.high > 0.1 && art.high < 9.0, "{name}: {}", art.high);
                assert!(!art.marks.is_empty() && art.marks.len() < 1000, "{name}: {}", art.marks.len());
                let alike = seen.entry(print(&art)).or_default();
                for (other, old) in alike.iter() {
                    assert!(**old != *art, "{name} looks like {other}");
                }
                alike.push((name, art));
            }
        }
    }

    #[test]
    fn a_drawing_fills_its_frame() {
        for kind in &ALL {
            for n in 0..kind.count {
                let art = kind.make(n);
                let all = art.points().fold(Rect::NOTHING, |r, p| r | Rect::from_pos(p));
                let want = Rect::from_center_size(Pos2::ZERO, vec2(1.0, art.high));
                assert!((all.min - want.min).length() < 0.01 && (all.max - want.max).length() < 0.01);
                assert!(art.points().all(|p| p.x.is_finite() && p.y.is_finite()));
            }
        }
    }

    #[test]
    fn a_kind_can_have_drawings_from_two_modules() {
        let both = kind("banner", "", Group::Writing, 0.1, 8, &[(5, dry::ice), (2, land::island)]);
        assert_eq!((both.count, both.writing), (7, true));
        assert!(both.make(4) == dry::ice(4) && both.make(6) == land::island(1));
    }

    #[test]
    fn what_was_needed_lately_stays() {
        let mut kept = Lately::new();
        for i in 0..KEPT * 5 {
            kept.put(i, i);
            assert_eq!(kept.get(&0), Some(0), "it is asked for all the time");
        }
        assert!(!kept.has(&1) && kept.has(&(KEPT * 5 - 1)));
        assert!(kept.now.len() + kept.before.len() <= KEPT * 2);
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
