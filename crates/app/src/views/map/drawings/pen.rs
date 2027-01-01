//! What the drawings are made with: a pen for areas, lines and everything that comes back often.

use super::edge;
use crate::theme::Tone;
use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};
use std::f32::consts::TAU;

#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    Area {
        edge: Vec<Pos2>,
        color: Tone,
        /// A line will lie on its edge.
        covered: bool,
    },
    Line {
        way: Vec<Pos2>,
        width: f32,
        color: Tone,
        closed: bool,
    },
}

/// A drawing around the origin that is 1 wide.
#[derive(Clone, Debug, PartialEq)]
pub struct Art {
    pub high: f32,
    /// How large it is at first beside the others of its kind: a tree is smaller than a forest.
    pub part: f32,
    pub marks: Vec<Mark>,
}

impl Art {
    pub fn points(&self) -> impl Iterator<Item = Pos2> {
        self.marks.iter().flat_map(|m| match m {
            Mark::Area { edge, .. } => edge.iter().copied(),
            Mark::Line { way, .. } => way.iter().copied(),
        })
    }
    /// Whether the drawing is at this point, or so near.
    pub fn hit(&self, p: Pos2, near: f32) -> bool {
        self.marks.iter().any(|m| match m {
            Mark::Area { edge, .. } => inside(edge, p),
            Mark::Line { way, width, .. } => {
                way.windows(2).any(|w| edge::distance(p, w[0], w[1]) < near + width / 2.0)
            }
        })
    }
}

fn inside(edge: &[Pos2], p: Pos2) -> bool {
    let mut odd = false;
    for (i, a) in edge.iter().enumerate() {
        let b = edge[(i + 1) % edge.len()];
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            odd = !odd;
        }
    }
    odd
}
#[derive(Clone, Copy)]
pub enum Tree {
    Conifer(Tone),
    Leafy(Tone),
    Palm,
}

/// The same colour on the side without sun, which is the right one.
pub fn shade(color: Tone) -> Tone {
    match color {
        Tone::Meadow => Tone::Leaf,
        Tone::Leaf => Tone::DarkLeaf,
        Tone::DarkLeaf => Tone::Pine,
        Tone::Gold => Tone::Autumn,
        Tone::Autumn => Tone::Roof,
        Tone::Roof => Tone::DarkEarth,
        Tone::Rock => Tone::DarkRock,
        Tone::DarkRock => Tone::Soft,
        Tone::Earth => Tone::DarkEarth,
        Tone::Sand => Tone::Dune,
        Tone::Snow => Tone::Ice,
        other => other,
    }
}

/// Draws in any units; [`Pen::done`] brings the drawing to its size.
pub struct Pen {
    marks: Vec<Mark>,
    seed: u32,
    pub part: f32,
}

impl Pen {
    /// The same seed gives the same drawing.
    pub fn new(kind: u32, n: usize) -> Self {
        Self { marks: vec![], seed: kind * 7919 + n as u32 * 104_729 + 17, part: 1.0 }
    }
    pub fn done(mut self) -> Art {
        let all = Art { high: 1.0, part: self.part, marks: std::mem::take(&mut self.marks) };
        let r = all.points().fold(Rect::NOTHING, |r, p| r | Rect::from_pos(p));
        let (by, middle) = (1.0 / r.width(), r.center());
        let to = |p: &mut Pos2| *p = ((*p - middle) * by).to_pos2();
        let mut marks = all.marks;
        for m in &mut marks {
            match m {
                Mark::Area { edge, .. } => edge.iter_mut().for_each(to),
                Mark::Line { way, width, .. } => {
                    way.iter_mut().for_each(to);
                    *width *= by;
                }
            }
        }
        Art { high: r.height() * by, part: self.part, marks }
    }

    /// From 0 to 1.
    pub fn chance(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let n = self.seed ^ (self.seed >> 15);
        (n.wrapping_mul(2_246_822_519) >> 12) as f32 / (1 << 20) as f32
    }
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.chance()
    }

    /// Any shape, also with bays.
    pub fn area(&mut self, edge: &[Pos2], color: Tone) {
        self.marks.push(Mark::Area { edge: edge.to_vec(), color, covered: false });
    }
    /// An area whose edge a line will cover.
    pub fn under(&mut self, edge: &[Pos2], color: Tone) {
        self.marks.push(Mark::Area { edge: edge.to_vec(), color, covered: true });
    }
    pub fn line(&mut self, way: &[Pos2], width: f32, color: Tone) {
        self.marks.push(Mark::Line { way: way.to_vec(), width, color, closed: false });
    }
    pub fn ring(&mut self, way: &[Pos2], width: f32, color: Tone) {
        self.marks.push(Mark::Line { way: way.to_vec(), width, color, closed: true });
    }
    /// An area with an edge of ink.
    pub fn shape(&mut self, edge: &[Pos2], color: Tone, width: f32) {
        self.under(edge, color);
        self.ring(edge, width, Tone::Ink);
    }

    /// An uneven round edge. `rough` from 0, a circle, to 1, a coast with capes and bays.
    pub fn blob(&mut self, at: Pos2, r: Vec2, rough: f32, points: usize) -> Vec<Pos2> {
        let waves: Vec<[f32; 3]> = (2..=11)
            .map(|k| {
                let k = k as f32;
                [k, self.between(0.4, 1.0) * 0.5 / k.powf(0.85), self.between(0.0, TAU)]
            })
            .collect();
        let point = |i: usize| {
            let a = i as f32 / points as f32 * TAU;
            let wave: f32 = waves.iter().map(|[k, high, from]| high * (k * a + from).sin()).sum();
            let far = (1.0 + rough * wave).max(0.3);
            at + vec2(a.cos() * r.x, a.sin() * r.y) * far
        };
        (0..points).map(point).collect()
    }

    /// Small waves here and there on the water.
    pub fn waves(&mut self, at: Pos2, r: Vec2, count: usize, size: f32, color: Tone) {
        for p in self.scatter(at, r, count) {
            let wide = size * self.between(0.8, 1.3);
            let way: Vec<_> = (0..=12)
                .map(|i| i as f32 / 6.0 - 1.0)
                .map(|t| p + vec2(t * wide, (t * TAU * 0.75).sin() * size * 0.16))
                .collect();
            self.line(&way, size * 0.11, color);
        }
    }

    /// Spots inside an oval with about the same space between them, the farthest first.
    pub fn scatter(&mut self, at: Pos2, r: Vec2, count: usize) -> Vec<Pos2> {
        let from = self.between(0.0, TAU);
        let mut out: Vec<Pos2> = (0..count)
            .map(|i| {
                let far = ((i as f32 + 0.5) / count as f32).sqrt();
                let a = from + i as f32 * 2.399_963;
                let off = vec2(self.between(-0.05, 0.05), self.between(-0.05, 0.05));
                at + (vec2(a.cos(), a.sin()) * far + off) * r
            })
            .collect();
        out.sort_by(|a, b| a.y.total_cmp(&b.y));
        out
    }

    /// A soft line through these points.
    pub fn smooth(points: &[Pos2]) -> Vec<Pos2> {
        const STEPS: usize = 7;
        let get = |i: isize| points[i.clamp(0, points.len() as isize - 1) as usize];
        let mut out = vec![];
        for i in 0..points.len() as isize - 1 {
            let [a, b, c, d] = [get(i - 1), get(i), get(i + 1), get(i + 2)].map(|p| p.to_vec2());
            for s in 0..STEPS {
                let t = s as f32 / STEPS as f32;
                let v = b * 2.0
                    + (c - a) * t
                    + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t
                    + (b * 3.0 - a - c * 3.0 + d) * t * t * t;
                out.push((v * 0.5).to_pos2());
            }
        }
        out.extend(points.last());
        out
    }

    pub fn oval(at: Pos2, r: Vec2) -> Vec<Pos2> {
        (0..28).map(|i| i as f32 / 28.0 * TAU).map(|a| at + vec2(a.cos() * r.x, a.sin() * r.y)).collect()
    }
    pub fn block(x: f32, y: f32, w: f32, h: f32) -> [Pos2; 4] {
        [pos2(x, y), pos2(x + w, y), pos2(x + w, y + h), pos2(x, y + h)]
    }

    // --- trees -------------------------------------------------------------------------

    /// Trees stand on `at` and are `size` high.
    pub fn conifer(&mut self, at: Pos2, size: f32, color: Tone, snow: bool) {
        let w = size * self.between(0.25, 0.31);
        self.line(&[at, at - vec2(0.0, size * 0.2)], size * 0.07, Tone::Wood);
        let steps: [(f32, f32); 5] = [(0.46, 0.66), (0.24, 0.64), (0.74, 0.4), (0.4, 0.38), (1.0, 0.14)];
        let side = |s: f32| steps.map(|(x, y)| at + vec2(s * x * w, -y * size));
        let (right, mut left) = (side(1.0), side(-1.0));
        left.reverse();
        let top = at - vec2(0.0, size);
        let low = at - vec2(0.0, size * 0.09);
        let edge = [&[top][..], &right, &[low], &left].concat();
        self.under(&edge, color);
        let middle = [low, at + vec2(0.1 * w, -size * 0.4), at + vec2(-0.02 * w, -size * 0.7)];
        self.area(&[&[top][..], &right, &middle].concat(), shade(color));
        if snow {
            let caps: [&[(f32, f32)]; 3] = [
                &[(0.0, 1.0), (0.34, 0.74), (0.1, 0.78), (-0.05, 0.7), (-0.34, 0.74)],
                &[(-0.24, 0.64), (-0.74, 0.4), (-0.4, 0.44), (-0.1, 0.5)],
                &[(-0.4, 0.38), (-1.0, 0.14), (-0.5, 0.2), (-0.1, 0.27)],
            ];
            for cap in caps {
                let cap: Vec<_> = cap.iter().map(|(x, y)| at + vec2(x * w, -y * size)).collect();
                self.area(&cap, Tone::Snow);
            }
        }
        self.ring(&edge, size * 0.026, Tone::Ink);
    }
    pub fn leafy(&mut self, at: Pos2, size: f32, color: Tone) {
        self.line(&[at, at - vec2(0.0, size * 0.4)], size * 0.09, Tone::Wood);
        let crown = at - vec2(0.0, size * 0.66);
        let r = size * self.between(0.3, 0.36);
        let from = self.between(0.0, 1.0);
        const AROUND: usize = 36;
        let edge: Vec<_> = (0..AROUND)
            .map(|i| {
                let a = i as f32 / AROUND as f32 * TAU;
                let far = r * (0.88 + 0.16 * (a * 4.5 + from).sin().abs());
                crown + vec2(a.cos() * far, a.sin() * far * 0.94)
            })
            .collect();
        self.under(&edge, color);
        // The side without sun, like a sickle.
        let dark = (AROUND - 3..AROUND + 16).map(|i| edge[i % AROUND]);
        let inner = (0..8).map(|i| 2.5 - i as f32 * 0.4).map(|a| crown + vec2(a.cos(), a.sin()) * r * 0.55);
        self.under(&dark.chain(inner).collect::<Vec<_>>(), shade(color));
        self.ring(&edge, size * 0.026, Tone::Ink);
    }
    pub fn palm(&mut self, at: Pos2, size: f32, lean: f32) {
        let top = at + vec2(lean * size, -size * 0.78);
        let bend = at + vec2(lean * size * 0.2, -size * 0.42);
        let trunk = Self::smooth(&[at, bend, top]);
        self.line(&trunk, size * 0.085, Tone::Ink);
        self.line(&trunk, size * 0.055, Tone::Wood);
        // The tips of the leaves, those behind first.
        let tips = [
            (-0.5, -0.5),
            (0.52, -0.52),
            (-1.0, -0.12),
            (1.0, -0.1),
            (-0.72, 0.42),
            (0.74, 0.4),
            (0.06, 0.3),
        ];
        for (i, (x, y)) in tips.into_iter().enumerate() {
            let far = size * self.between(0.38, 0.44);
            let tip = vec2(x, y) * far;
            let over = vec2(x * 0.55, y * 0.5 - 0.42) * far;
            // Along a bow, wide in its middle.
            let on = |t: f32| over * (2.0 * t * (1.0 - t)) + tip * (t * t);
            let side = |s: f32| {
                move |k: usize| {
                    let t = k as f32 / 6.0;
                    let way = (on(t + 0.05) - on(t - 0.05)).normalized().rot90();
                    top + on(t) + way * s * size * 0.062 * (t * 2.5 + 0.35).sin()
                }
            };
            let edge: Vec<_> = (0..=6).map(side(1.0)).chain((0..=6).rev().map(side(-1.0))).collect();
            self.shape(&edge, if i % 3 == 0 { Tone::Leaf } else { Tone::DarkLeaf }, size * 0.018);
        }
        for x in [-0.03, 0.035] {
            self.area(&Self::oval(top + vec2(x, 0.03) * size, Vec2::splat(size * 0.032)), Tone::DarkEarth);
        }
    }
    /// A wood: trees close together, those behind first. `pick` chooses kind and colour.
    pub fn wood(
        &mut self,
        at: Pos2,
        r: Vec2,
        count: usize,
        size: f32,
        ground: Tone,
        pick: fn(usize) -> Tree,
    ) {
        let floor = self.blob(at, r + Vec2::splat(size * 0.2), 0.16, 60);
        self.area(&floor, ground);
        for (i, at) in self.scatter(at, r, count).into_iter().enumerate() {
            let size = size * self.between(0.85, 1.15);
            let at = at + vec2(0.0, size * 0.25);
            match pick(i) {
                Tree::Conifer(color) => self.conifer(at, size, color, false),
                Tree::Leafy(color) => self.leafy(at, size, color),
                Tree::Palm => {
                    let lean = self.between(-0.22, 0.22);
                    self.palm(at, size * 1.25, lean);
                }
            }
        }
    }
    pub fn tuft(&mut self, at: Pos2, size: f32, color: Tone) {
        for (x, high) in [(-0.5, 0.7), (-0.15, 1.0), (0.2, 0.95), (0.55, 0.6)] {
            self.line(&[at + vec2(x * 0.3, 0.0) * size, at + vec2(x, -high) * size], size * 0.13, color);
        }
    }

    // --- stone -------------------------------------------------------------------------

    /// A mountain between two feet on one line. `snow` is the part of its height that is white.
    pub fn peak(&mut self, left: Pos2, width: f32, high: f32, snow: f32, colors: [Tone; 2]) {
        let lean = self.between(0.42, 0.58);
        let top = left + vec2(width * lean, -high);
        let foot = left + vec2(width, 0.0);
        let mut slope = |from: Pos2, to: Pos2| -> Vec<Pos2> {
            (0..=6)
                .map(|i| {
                    let t = i as f32 / 6.0;
                    let off = if i == 0 || i == 6 { 0.0 } else { self.between(-0.035, 0.035) };
                    from + (to - from) * t + vec2(off * width, off.abs() * high * 0.5)
                })
                .collect()
        };
        let (up, down) = (slope(left, top), slope(top, foot));
        // The ridge from the top down to somewhere between the feet.
        let ridge: Vec<Pos2> = (0..=5)
            .map(|i| {
                let t = i as f32 / 5.0;
                let zig = if i == 0 || i == 5 {
                    0.0
                } else if i % 2 == 0 {
                    0.045
                } else {
                    -0.03
                };
                top + vec2((t * 0.06 + zig) * width, high * t)
            })
            .collect();
        let edge: Vec<Pos2> = up.iter().chain(&down[1..]).copied().collect();
        self.area(&edge, colors[0]);
        // The side without sun, as strips from the ridge to the slope: each is easy to fill.
        for i in 0..5 {
            let at = |t: f32| {
                let t = t * 6.0;
                let n = (t as usize).min(5);
                down[n] + (down[n + 1] - down[n]) * (t - n as f32)
            };
            let (t, next) = (i as f32 / 5.0, (i + 1) as f32 / 5.0);
            self.area(&[ridge[i], at(t), at(next), ridge[i + 1]], colors[1]);
        }
        if snow > 0.0 {
            let on = |way: &[Pos2], t: f32| way[0] + (way[1] - way[0]) * t;
            let l = on(&[top, left], snow);
            let r = on(&[top, foot], snow);
            let teeth = 6;
            let mut cap = vec![top, r];
            for i in 1..teeth {
                let t = i as f32 / teeth as f32;
                let deep = if i % 2 == 1 { 0.1 } else { -0.07 };
                cap.push(r + (l - r) * t + vec2(0.0, deep * high));
            }
            cap.push(l);
            self.area(&cap, Tone::Snow);
            self.line(&cap[1..], width * 0.007, Tone::Soft);
        }
        self.line(&ridge[..4], width * 0.008, Tone::Ink);
        for i in 1..4 {
            let from = down[i + 1] + (ridge[i] - down[i + 1]) * 0.25;
            self.line(&[from, from + vec2(-0.05 * width, high * 0.13)], width * 0.008, Tone::Ink);
        }
        self.line(&edge, width * 0.014, Tone::Ink);
    }

    pub fn stone(&mut self, at: Pos2, size: f32, color: Tone) {
        let edge = self.blob(at, vec2(size, size * 0.72), 0.3, 11);
        let q = |x: f32, y: f32| at + vec2(x, y) * size;
        self.area(&edge, color);
        let dark = [&edge[10..], &edge[..5], &[q(-0.1, 0.3), q(0.3, 0.1), q(0.38, -0.28)]].concat();
        self.area(&dark, shade(color));
        self.ring(&edge, size * 0.045, Tone::Ink);
        self.line(&[q(-0.45, -0.12), q(-0.3, 0.06), q(-0.34, 0.24)], size * 0.03, Tone::Ink);
    }

    /// A house on `at`, which is the lower left corner.
    pub fn house(&mut self, at: Pos2, size: f32, roof: Tone) {
        let p = |x: f32, y: f32| at + vec2(x, -y) * size;
        let w = size * 0.03;
        self.shape(&[p(0.0, 0.0), p(1.0, 0.0), p(1.0, 0.55), p(0.0, 0.55)], Tone::Wall, w);
        self.shape(&[p(-0.12, 0.52), p(1.12, 0.52), p(0.82, 1.02), p(0.18, 1.02)], roof, w);
        self.area(&[p(0.4, 0.0), p(0.6, 0.0), p(0.6, 0.32), p(0.4, 0.32)], Tone::Wood);
        for x in [0.14, 0.72] {
            self.area(&[p(x, 0.2), p(x + 0.14, 0.2), p(x + 0.14, 0.36), p(x, 0.36)], Tone::Ink);
        }
    }
    /// A tower with a pointed roof or battlements; `at` is the middle of its foot.
    pub fn tower(&mut self, at: Pos2, width: f32, high: f32, roof: Option<Tone>) {
        let p = |x: f32, y: f32| at + vec2(x * width, -y * high);
        let w = width * 0.06;
        self.shape(&[p(-0.5, 0.0), p(0.5, 0.0), p(0.5, 1.0), p(-0.5, 1.0)], Tone::Wall, w);
        self.area(&[p(0.15, 0.0), p(0.5, 0.0), p(0.5, 1.0), p(0.15, 1.0)], Tone::Rock);
        self.area(&[p(-0.1, 0.6), p(0.1, 0.6), p(0.1, 0.78), p(-0.1, 0.78)], Tone::Ink);
        match roof {
            Some(color) => {
                let tip = p(0.0, 1.0) - vec2(0.0, width * 1.3);
                self.shape(&[p(-0.68, 1.0), p(0.68, 1.0), tip], color, w);
            }
            None => {
                for x in [-0.6, -0.15, 0.3] {
                    let from = p(x, 1.0) - vec2(0.0, width * 0.28);
                    self.shape(&Self::block(from.x, from.y, width * 0.3, width * 0.3), Tone::Wall, w);
                }
            }
        }
        self.line(&[p(-0.5, 0.0), p(-0.5, 1.0)], w, Tone::Ink);
        self.line(&[p(0.5, 0.0), p(0.5, 1.0)], w, Tone::Ink);
    }
}
