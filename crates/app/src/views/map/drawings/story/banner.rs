//! Places for words: each has an empty light field in its middle.

use super::magic_props::*;
use super::pen::{Art, Pen};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};
use std::f32::consts::{FRAC_PI_2, PI};

/// A block around the middle, given by half its width and half its height.
fn board(p: &mut Pen, x: f32, y: f32, color: Tone, w: f32) {
    p.shape(&Pen::block(-x, -y, x * 2.0, y * 2.0), color, w);
}
/// All four corners of something around the middle.
fn corners(x: f32, y: f32) -> [(Pos2, f32, f32); 4] {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(s, t)| (pos2(s * x, t * y), s, t))
}
/// Paper rolled up, lying across; its middle and half its width.
fn roll(p: &mut Pen, y: f32, half: f32) {
    for s in [-1.0, 1.0] {
        rope(p, &way(&[(s * half, y), (s * (half + 0.12), y)]), 0.07, 0.035, Tone::Wood);
    }
    p.shape(&Pen::block(-half, y - 0.12, half * 2.0, 0.24), Tone::Wall, 0.04);
    p.area(&Pen::block(-half + 0.02, y + 0.01, half * 2.0 - 0.04, 0.09), Tone::Dune);
}

pub fn banner(n: usize) -> Art {
    let mut pen = Pen::new(214, n);
    let p = &mut pen;
    match n {
        0 => {
            // A ribbon with two tails.
            for s in [-1.0, 1.0] {
                let tail =
                    [(s * 0.6, -0.14), (s * 1.08, -0.14), (s * 0.94, 0.1), (s * 1.08, 0.34), (s * 0.6, 0.34)];
                p.shape(&way(&tail), Tone::Roof, 0.04);
                p.shape(&way(&[(s * 0.8, 0.2), (s * 0.6, 0.34), (s * 0.6, 0.18)]), Tone::DarkEarth, 0.03);
            }
            p.shape(&Pen::block(-0.8, -0.34, 1.6, 0.56), Tone::Wall, 0.045);
            for y in [-0.265, 0.175] {
                p.line(&way(&[(-0.78, y), (0.78, y)]), 0.035, Tone::Roof);
            }
        }
        1 => {
            // A scroll, unrolled to both sides.
            board(p, 0.82, 0.32, Tone::Wall, 0.045);
            for s in [-1.0, 1.0] {
                p.area(&Pen::block(s * 0.73 - 0.04, -0.3, 0.08, 0.6), Tone::Dune);
                for y in [-0.46, 0.46] {
                    rope(p, &way(&[(s * 0.88, y * 0.9), (s * 0.88, y * 1.14)]), 0.07, 0.035, Tone::Wood);
                }
                p.shape(&Pen::block(s * 0.88 - 0.12, -0.42, 0.24, 0.84), Tone::Sand, 0.045);
                p.area(&Pen::block(s * 0.88 + 0.01, -0.4, 0.09, 0.8), Tone::Dune);
            }
        }
        2 => {
            // A cartouche with rolled corners.
            for (at, s, t) in corners(0.72, 0.3) {
                let corner = curl(
                    at - vec2(s * 0.24, -t * 0.02),
                    0.19,
                    if t < 0.0 { s * 0.9 } else { PI - s * 0.9 },
                    -s * t,
                );
                rope(p, &corner, 0.08, 0.035, Tone::Gold);
            }
            for s in [-1.0, 1.0] {
                lily(p, place(0.0, s * 0.36, 0.3, if s > 0.0 { PI } else { 0.0 }), Tone::Roof, 0.03);
            }
            let side = [
                (0.0, -0.4),
                (0.4, -0.37),
                (0.76, -0.27),
                (0.98, 0.0),
                (0.76, 0.27),
                (0.4, 0.37),
                (0.0, 0.4),
            ];
            p.shape(&both(O, &soft(&side)), Tone::Gold, 0.045);
            p.shape(&place(0.0, 0.0, 0.84, 0.0).all(&both(O, &soft(&side))), Tone::Snow, 0.035);
        }
        3 => {
            // A shield.
            let side = [
                &way(&[(0.0, -0.84), (0.3, -0.84)])[..],
                &soft(&[(0.6, -0.88), (0.92, -1.0), (0.95, -0.3), (0.72, 0.4), (0.0, 1.0)]),
            ]
            .concat();
            p.under(&both(O, &side), Tone::Roof);
            let dark = way(&[(0.3, 0.72), (0.56, 0.1), (0.62, -0.84)]);
            p.under(&[&side[9..], &dark].concat(), Tone::DarkEarth);
            p.ring(&both(O, &side), 0.055, Tone::Ink);
            let band = soft(&[(0.95, -0.3), (0.93, -0.06), (0.86, 0.2)]);
            p.shape(
                &both(O, &[&way(&[(0.0, -0.3)])[..], &band, &way(&[(0.0, 0.2)])].concat()),
                Tone::Wall,
                0.045,
            );
            for x in [-0.5, 0.0, 0.5] {
                p.shape(&star(pos2(x, -0.57), 0.17, 0.42, 5), Tone::Gold, 0.03);
            }
            lily(p, place(0.0, 0.62, 0.34, 0.0), Tone::Gold, 0.03);
        }
        4 => {
            // A board of wood on two posts.
            for s in [-1.0, 1.0] {
                p.shape(
                    &way(&[
                        (s * 0.72 - 0.09, 0.66),
                        (s * 0.72 - 0.09, -0.56),
                        (s * 0.72, -0.66),
                        (s * 0.72 + 0.09, -0.56),
                        (s * 0.72 + 0.09, 0.66),
                    ]),
                    Tone::Wood,
                    0.04,
                );
            }
            let edge = [
                (-1.0, -0.34),
                (0.2, -0.37),
                (1.02, -0.33),
                (0.97, -0.02),
                (1.01, 0.34),
                (-0.3, 0.37),
                (-1.02, 0.33),
                (-0.97, 0.05),
            ];
            p.shape(&way(&edge), Tone::Sand, 0.05);
            for (x, y, long) in [(-0.9, -0.24, 0.9), (0.2, -0.22, 0.6), (-0.5, 0.25, 0.8), (0.5, 0.23, 0.4)] {
                p.line(&soft(&[(x, y), (x + long * 0.5, y - 0.02), (x + long, y + 0.01)]), 0.03, Tone::Earth);
            }
            for (at, _, _) in corners(0.72, 0.2) {
                dot(p, at, 0.04, Tone::Ink);
            }
            for (x, size) in [(-0.9, 0.26), (-0.55, 0.2), (0.58, 0.24), (0.9, 0.2)] {
                p.tuft(pos2(x, 0.66), size, Tone::DarkLeaf);
            }
        }
        5 => {
            // A parchment with the seal of the king.
            p.shape(&Pen::block(-0.78, -0.84, 1.56, 1.68), Tone::Wall, 0.045);
            p.area(&Pen::block(0.68, -0.8, 0.08, 1.6), Tone::Sand);
            p.shape(&star(pos2(0.0, -0.46), 0.2, 0.35, 8), Tone::Gold, 0.03);
            for s in [-1.0, 1.0] {
                p.line(&way(&[(s * 0.28, -0.46), (s * 0.58, -0.46)]), 0.03, Tone::Soft);
                p.shape(
                    &way(&[
                        (0.0, 0.42),
                        (s * 0.05, 0.72),
                        (s * 0.13, 0.66),
                        (s * 0.2, 0.7),
                        (s * 0.14, 0.42),
                    ]),
                    Tone::Roof,
                    0.03,
                );
            }
            disc(p, pos2(0.0, 0.42), 0.17, Tone::Lava, 0.035);
            p.area(&star(pos2(0.0, 0.42), 0.09, 0.45, 5), Tone::Roof);
            roll(p, -0.9, 0.86);
            roll(p, 0.9, 0.86);
        }
        6 => {
            // An old slab of stone.
            let side =
                [&soft(&[(0.0, -0.78), (0.46, -0.7), (0.78, -0.46)])[..], &way(&[(0.86, 0.5), (0.0, 0.5)])]
                    .concat();
            body(p, O, &side, Tone::Rock, 0.05);
            p.shape(&Pen::block(-0.68, -0.24, 1.36, 0.48), Tone::Wall, 0.035);
            p.shape(&Pen::block(-1.0, 0.5, 2.0, 0.26), Tone::DarkRock, 0.05);
            p.line(&curl(pos2(-0.02, -0.34), 0.13, -0.9, 1.0), 0.04, Tone::Ink);
            p.line(&curl(pos2(0.02, -0.34), 0.13, 0.9, -1.0), 0.04, Tone::Ink);
            p.line(&way(&[(0.6, -0.56), (0.5, -0.44), (0.56, -0.32)]), 0.03, Tone::Ink);
            p.line(&way(&[(-0.5, 0.74), (-0.42, 0.64), (-0.5, 0.54)]), 0.03, Tone::Ink);
            let stem = soft(&[(-0.95, 0.5), (-0.8, 0.1), (-0.84, -0.3), (-0.6, -0.56)]);
            p.line(&stem, 0.04, Tone::DarkLeaf);
            for (i, lean) in [(3, -1.2), (6, 1.0), (10, -1.3), (13, 0.5), (17, -0.9), (20, 0.9)] {
                leaf(
                    p,
                    place(stem[i].x, stem[i].y, if lean > 0.0 { 0.14 } else { 0.2 }, lean),
                    Tone::Leaf,
                    0.022,
                );
            }
        }
        7 => {
            // An oval frame of gold.
            for s in [-1.0, 1.0] {
                for lean in [-1.15, 1.15, -0.6, 0.6, 0.0] {
                    let lean = if s > 0.0 { PI - lean } else { lean };
                    leaf(p, place(0.0, s * 0.58, 0.28, lean), Tone::Leaf, 0.025);
                }
            }
            p.shape(&arc(O, vec2(1.0, 0.64), 0.0, PI * 1.99), Tone::Gold, 0.05);
            p.area(
                &[arc(O, vec2(0.97, 0.61), 0.9, 2.9), arc(O, vec2(0.84, 0.48), 2.9, 0.9)].concat(),
                Tone::Autumn,
            );
            p.shape(&arc(O, vec2(0.82, 0.46), 0.0, PI * 1.99), Tone::Snow, 0.04);
            for i in 0..20 {
                let a = i as f32 * PI / 10.0;
                dot(p, pos2(a.sin() * 0.91, -a.cos() * 0.55), 0.032, Tone::Ink);
            }
        }
        8 => {
            // A flag that hangs from a bar.
            let cloth =
                way(&[(0.0, -0.9), (0.74, -0.9), (0.74, 1.05), (0.5, 0.76), (0.25, 1.05), (0.0, 0.76)]);
            p.shape(&both(O, &cloth), Tone::Deep, 0.05);
            p.area(&Pen::block(0.56, -0.86, 0.15, 1.58), Tone::Blue);
            p.shape(&Pen::block(-0.74, -0.26, 1.48, 0.52), Tone::Wall, 0.04);
            p.shape(&star(pos2(0.0, -0.57), 0.22, 0.42, 5), Tone::Gold, 0.035);
            p.shape(
                &place(0.0, 0.5, 0.16, 0.0).way(&[(0.0, -1.0), (0.8, 0.0), (0.0, 1.0), (-0.8, 0.0)]),
                Tone::Gold,
                0.035,
            );
            rope(p, &way(&[(-0.86, -0.92), (0.86, -0.92)]), 0.09, 0.04, Tone::Wood);
            for s in [-1.0, 1.0] {
                disc(p, pos2(s * 0.92, -0.92), 0.09, Tone::Gold, 0.035);
                p.line(&way(&[(s * 0.4, -0.98), (0.0, -1.14)]), 0.035, Tone::Ink);
            }
        }
        9 => {
            // The title of an old map, built like a temple.
            p.shape(&way(&[(-1.0, -0.5), (0.0, -0.94), (1.0, -0.5)]), Tone::Wall, 0.045);
            p.shape(&way(&[(-0.62, -0.56), (0.0, -0.82), (0.62, -0.56)]), Tone::Roof, 0.03);
            p.shape(&star(pos2(0.0, -0.66), 0.09, 0.5, 8), Tone::Gold, 0.02);
            board(p, 0.74, 0.42, Tone::Snow, 0.04);
            for s in [-1.0, 1.0] {
                p.shape(&Pen::block(s * 0.84 - 0.1, -0.4, 0.2, 0.84), Tone::Wall, 0.035);
                p.area(&Pen::block(s * 0.84 + 0.02, -0.38, 0.06, 0.8), Tone::Rock);
                p.shape(&Pen::block(s * 0.84 - 0.15, -0.5, 0.3, 0.12), Tone::Gold, 0.035);
                p.shape(&Pen::block(s * 0.84 - 0.15, 0.4, 0.3, 0.12), Tone::Gold, 0.035);
                p.line(&soft(&[(s * 0.62, 0.3), (s * 0.3, 0.33), (s * 0.08, 0.28)]), 0.03, Tone::Soft);
            }
            p.shape(&Pen::block(-1.0, 0.52, 2.0, 0.18), Tone::Wall, 0.045);
            p.shape(&Pen::block(-1.1, 0.7, 2.2, 0.24), Tone::Rock, 0.045);
        }
        10 => {
            // A slip of paper, held by two pins.
            let under = [(-0.9, -0.3), (1.0, -0.26), (0.98, 0.42), (-0.94, 0.4)];
            p.area(&way(&under), Tone::Dune);
            let edge = [(-1.0, -0.4), (0.98, -0.42), (1.0, 0.14), (0.78, 0.36), (-0.98, 0.38)];
            p.shape(&way(&edge), Tone::Snow, 0.045);
            p.shape(&way(&[(1.0, 0.14), (0.76, 0.12), (0.78, 0.36)]), Tone::Sand, 0.035);
            for y in [-0.27, 0.25] {
                for i in 0..9 {
                    let x = -0.68 + i as f32 * 0.155;
                    p.line(&way(&[(x, y), (x + 0.08, y)]), 0.03, Tone::Roof);
                }
            }
            for s in [-1.0, 1.0] {
                p.line(&way(&[(s * 0.8, -0.1), (s * 0.8 - 0.05, 0.06)]), 0.035, Tone::Iron);
                disc(p, pos2(s * 0.8 + 0.02, -0.16), 0.1, Tone::Lava, 0.035);
            }
        }
        11 => {
            // The arm of a signpost.
            p.shape(
                &way(&[(-0.11, 0.72), (-0.11, -0.6), (0.0, -0.74), (0.11, -0.6), (0.11, 0.72)]),
                Tone::Wood,
                0.045,
            );
            p.area(&way(&[(0.03, 0.7), (0.03, -0.66), (0.09, -0.58), (0.09, 0.7)]), Tone::Coal);
            let arm = [(-1.0, -0.32), (0.68, -0.34), (1.0, 0.0), (0.68, 0.34), (-1.0, 0.32), (-0.86, 0.0)];
            p.shape(&way(&arm), Tone::Sand, 0.05);
            for (x, y, long) in
                [(-0.8, -0.23, 0.5), (0.2, -0.24, 0.46), (-0.72, 0.24, 0.42), (0.16, 0.23, 0.3)]
            {
                p.line(&way(&[(x, y), (x + long, y)]), 0.03, Tone::Earth);
            }
            for y in [-0.22, 0.22] {
                dot(p, pos2(0.0, y), 0.045, Tone::Ink);
            }
            p.stone(pos2(-0.26, 0.64), 0.15, Tone::Rock);
            p.stone(pos2(0.28, 0.64), 0.13, Tone::Rock);
            p.tuft(pos2(-0.5, 0.74), 0.24, Tone::DarkLeaf);
            p.tuft(pos2(0.52, 0.74), 0.24, Tone::DarkLeaf);
        }
        12 => {
            // A page of a painted book.
            p.shape(&Pen::block(-0.94, -0.96, 1.88, 1.92), Tone::Roof, 0.05);
            for x in [0.84, 0.8] {
                p.shape(&Pen::block(-0.86, -0.88, x + 0.86, 1.76), Tone::Sand, 0.025);
            }
            p.shape(&Pen::block(-0.86, -0.88, 1.6, 1.76), Tone::Snow, 0.035);
            p.shape(&Pen::block(-0.56, -0.74, 0.42, 0.42), Tone::Deep, 0.035);
            p.area(&star(pos2(-0.35, -0.53), 0.18, 0.4, 6), Tone::Gold);
            for (y, x) in
                [(-0.68, -0.02), (-0.53, -0.02), (-0.38, -0.02), (0.34, -0.5), (0.48, -0.5), (0.62, -0.5)]
            {
                p.line(&way(&[(x, y), (if y > 0.6 { 0.2 } else { 0.58 }, y)]), 0.035, Tone::Soft);
            }
            let vine: Vec<_> = (0..=24)
                .map(|i| i as f32 / 24.0)
                .map(|t| pos2(-0.72 + (t * 16.0).sin() * 0.045, -0.76 + t * 1.52))
                .collect();
            p.line(&vine, 0.035, Tone::DarkLeaf);
            for i in [1, 5, 9, 13, 17, 21] {
                let lean = if i % 8 == 1 { 0.9 } else { -0.9 };
                leaf(
                    p,
                    place(vine[i].x, vine[i].y, 0.13, lean),
                    if i % 8 == 1 { Tone::Leaf } else { Tone::Lava },
                    0.018,
                );
            }
        }
        13 => {
            // A cloth between two lances.
            let waves: Vec<_> = (0..=40)
                .map(|i| i as f32 / 40.0)
                .map(|t| pos2(0.82 - t * 1.64, 0.5 + (t * PI * 5.0).sin().abs() * 0.16))
                .collect();
            p.shape(&[&way(&[(-0.82, -0.52), (0.82, -0.52)])[..], &waves].concat(), Tone::Roof, 0.045);
            p.line(&way(&[(-0.8, -0.42), (0.8, -0.42)]), 0.05, Tone::Gold);
            p.line(&way(&[(-0.8, 0.42), (0.8, 0.42)]), 0.05, Tone::Gold);
            p.shape(&Pen::block(-0.7, -0.27, 1.4, 0.54), Tone::Wall, 0.035);
            for s in [-1.0, 1.0] {
                rope(p, &way(&[(s * 0.88, -0.66), (s * 0.88, 0.96)]), 0.07, 0.035, Tone::Wood);
                p.shape(
                    &way(&[
                        (s * 0.88, -1.0),
                        (s * 0.88 + 0.1, -0.74),
                        (s * 0.88, -0.64),
                        (s * 0.88 - 0.1, -0.74),
                    ]),
                    Tone::Iron,
                    0.035,
                );
                for y in [-0.42, 0.0, 0.42] {
                    p.line(&way(&[(s * 0.8, y), (s * 0.97, y)]), 0.05, Tone::Gold);
                }
            }
            let crown = [
                (-0.24, -0.56),
                (-0.3, -0.84),
                (-0.13, -0.72),
                (0.0, -0.92),
                (0.13, -0.72),
                (0.3, -0.84),
                (0.24, -0.56),
            ];
            p.shape(&way(&crown), Tone::Gold, 0.035);
        }
        14 => {
            // A piece of paper, torn off and burnt.
            let mut torn = |from: Pos2, to: Pos2, steps: usize| -> Vec<Pos2> {
                let side = (to - from).normalized().rot90();
                (0..steps)
                    .map(|i| from + (to - from) * (i as f32 / steps as f32) + side * p.between(-0.055, 0.055))
                    .collect()
            };
            let [a, b, c, d] = [pos2(-0.98, -0.42), pos2(0.94, -0.46), pos2(0.98, 0.4), pos2(-0.92, 0.46)];
            let edge = [torn(a, b, 17), torn(b, c, 8), torn(c, d, 15), torn(d, a, 8)].concat();
            p.shape(&edge, Tone::Earth, 0.045);
            p.area(&place(0.0, 0.0, 0.93, 0.0).all(&edge), Tone::Dune);
            p.area(&place(-0.01, -0.01, 0.85, 0.0).all(&edge), Tone::Wall);
            p.line(&way(&[(0.7, -0.34), (0.66, -0.1), (0.71, 0.14), (0.67, 0.32)]), 0.022, Tone::Dune);
            p.line(&way(&[(-0.68, 0.32), (-0.3, 0.24), (0.1, 0.27), (0.5, 0.24)]), 0.022, Tone::Dune);
            p.area(&Pen::oval(pos2(-0.74, -0.2), vec2(0.07, 0.06)), Tone::Dune);
        }
        _ => {
            // A plaque with notched corners and laurel.
            let notched = |x: f32, y: f32, r: f32| -> Vec<Pos2> {
                corners(x, y)
                    .into_iter()
                    .enumerate()
                    .flat_map(|(i, (at, ..))| {
                        let from = PI - i as f32 * -FRAC_PI_2;
                        arc(at, vec2(r, r), from, from - FRAC_PI_2).into_iter().step_by(4)
                    })
                    .collect()
            };
            for s in [-1.0, 1.0] {
                for (i, x) in [0.5, 0.36, 0.22].into_iter().enumerate() {
                    for side in [-1.0, 1.0] {
                        let lean = side * (1.15 - i as f32 * 0.12);
                        leaf(
                            p,
                            place(side * (x - 0.16), s * 0.46, 0.26, if s > 0.0 { PI - lean } else { lean }),
                            Tone::Leaf,
                            0.022,
                        );
                    }
                }
            }
            p.shape(&notched(1.0, 0.48, 0.17), Tone::Gold, 0.05);
            p.shape(&notched(0.88, 0.37, 0.17), Tone::Wall, 0.035);
            for s in [-1.0, 1.0] {
                disc(p, pos2(s * 0.77, 0.0), 0.06, Tone::Gold, 0.03);
                disc(p, pos2(0.0, s * 0.49), 0.1, Tone::Lava, 0.03);
            }
        }
    }
    pen.part = [0.8, 0.8, 0.9, 0.6, 0.7, 0.7, 0.7, 0.8, 0.6, 1.0, 0.7, 0.7, 0.7, 0.9, 0.7, 0.8][n.min(15)];
    pen.done()
}
