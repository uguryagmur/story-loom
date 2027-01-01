//! The other half of the engines: two wheels, wings, and the town.

use super::pen::Pen;
use super::train::{glass, rails, tyre};
use super::well_props::*;
use crate::theme::Tone;
use eframe::egui::{Vec2, pos2, vec2};

/// A car on a road that is seen from above its roof, as large as `s`.
fn small_car(p: &mut Pen, x: f32, y: f32, s: f32, color: Tone) {
    for a in [-0.34, 0.34] {
        p.area(&Pen::block(x + (a - 0.1) * s, y - 0.1 * s, 0.2 * s, 0.14 * s), Tone::Ink);
    }
    p.shape(
        &rounded(
            &[
                (x - 0.36 * s, y - 0.34 * s),
                (x - 0.26 * s, y - 0.72 * s),
                (x + 0.26 * s, y - 0.72 * s),
                (x + 0.36 * s, y - 0.34 * s),
            ],
            0.08 * s,
        ),
        color,
        FINE,
    );
    p.area(
        &pts(&[
            (x - 0.27 * s, y - 0.38 * s),
            (x - 0.2 * s, y - 0.62 * s),
            (x + 0.2 * s, y - 0.62 * s),
            (x + 0.27 * s, y - 0.38 * s),
        ]),
        Tone::Shallow,
    );
    p.shape(
        &rounded(
            &[
                (x - 0.48 * s, y - 0.06 * s),
                (x - 0.48 * s, y - 0.38 * s),
                (x + 0.48 * s, y - 0.38 * s),
                (x + 0.48 * s, y - 0.06 * s),
            ],
            0.1 * s,
        ),
        color,
        FINE,
    );
    for a in [-0.35, 0.35] {
        dot(p, x + a * s, y - 0.23 * s, 0.07 * s, Tone::Gold);
    }
}
/// Blades that turn in front of a machine.
fn propeller(p: &mut Pen, x: f32, y: f32, r: f32) {
    for s in [-1.0, 1.0] {
        let blade = Pen::oval(pos2(x, y + s * r * 0.5), vec2(r * 0.13, r * 0.5));
        p.shape(&blade, Tone::Wood, FINE);
    }
    ball(p, x, y, (r * 0.16, r * 0.16), Tone::Gold);
}
fn cloud(p: &mut Pen, x: f32, y: f32, r: f32) {
    let edge = rounded(
        &[
            (x - r * 1.5, y),
            (x - r * 1.3, y - r * 0.6),
            (x - r * 0.6, y - r * 0.5),
            (x - r * 0.3, y - r),
            (x + r * 0.5, y - r),
            (x + r * 0.7, y - r * 0.5),
            (x + r * 1.3, y - r * 0.5),
            (x + r * 1.5, y),
        ],
        r * 0.4,
    );
    p.shape(&edge, Tone::Foam, FINE);
}

/// The drawings from the motorcycle on.
pub fn more(p: &mut Pen, n: usize) {
    match n {
        // A motorcycle.
        8 => {
            p.part = 0.4;
            for x in [-0.82, 0.86] {
                let ring = Pen::oval(pos2(x, -0.4), Vec2::splat(0.34));
                p.ring(&ring, 0.13, Tone::Ink);
                for i in 0..4 {
                    let d = Vec2::angled(i as f32 * 0.785) * 0.3;
                    p.line(&[pos2(x, -0.4) - d, pos2(x, -0.4) + d], FINE, Tone::DarkRock);
                }
                dot(p, x, -0.4, 0.09, Tone::Rock);
            }
            bar(p, &[(-0.82, -0.4), (-0.1, -0.34), (0.3, -0.42)], 0.05, Tone::Iron);
            bar(p, &[(0.86, -0.4), (0.5, -1.2)], 0.06, Tone::Rock);
            bar(p, &[(-0.82, -0.4), (-0.5, -0.82)], 0.05, Tone::Rock);
            block(p, -0.28, -0.3, 0.56, 0.42, Tone::Iron);
            for y in [-0.42, -0.51, -0.6] {
                line(p, &[(-0.24, y), (0.22, y)], FINE, Tone::Ink);
            }
            bar(p, &[(0.2, -0.4), (0.1, -0.2), (-1.1, -0.24)], 0.08, Tone::Rock);
            let tank = soft(&[
                (-0.2, -0.76),
                (-0.1, -1.02),
                (0.22, -1.1),
                (0.5, -0.98),
                (0.46, -0.78),
                (0.1, -0.72),
            ]);
            solid(p, &tank, Tone::Lava, 0.3, W);
            let seat = soft(&[
                (-0.92, -0.94),
                (-0.6, -0.92),
                (-0.14, -0.92),
                (-0.16, -0.76),
                (-0.6, -0.74),
                (-0.9, -0.8),
            ]);
            p.shape(&seat, Tone::Coal, W);
            p.line(&soft(&[(-1.24, -0.56), (-1.02, -0.84), (-0.7, -0.86), (-0.44, -0.66)]), 0.11, Tone::Ink);
            p.line(&soft(&[(-1.2, -0.58), (-1.02, -0.82), (-0.7, -0.84), (-0.48, -0.68)]), 0.04, Tone::Lava);
            line(p, &[(0.52, -1.16), (0.4, -1.32), (0.16, -1.26)], 0.08, Tone::Ink);
            ball(p, 0.66, -1.08, (0.14, 0.14), Tone::Gold);
        }
        // A bicycle.
        9 => {
            p.part = 0.4;
            for x in [-0.72, 0.74] {
                let ring = Pen::oval(pos2(x, -0.46), Vec2::splat(0.44));
                p.ring(&ring, 0.07, Tone::Ink);
                for i in 0..5 {
                    let d = Vec2::angled(i as f32 * 0.628) * 0.42;
                    p.line(&[pos2(x, -0.46) - d, pos2(x, -0.46) + d], FINE * 0.7, Tone::DarkRock);
                }
                dot(p, x, -0.46, 0.06, Tone::Ink);
            }
            for way in [
                &[(-0.72, -0.46), (-0.08, -0.42), (0.48, -1.0), (-0.28, -1.0), (-0.72, -0.46)][..],
                &[(-0.08, -0.42), (-0.33, -1.16)],
                &[(0.74, -0.46), (0.42, -1.26)],
            ] {
                bar(p, way, 0.055, Tone::Roof);
            }
            line(p, &[(0.42, -1.26), (0.6, -1.36), (0.7, -1.26)], 0.08, Tone::Ink);
            p.shape(
                &soft(&[(-0.58, -1.26), (-0.3, -1.24), (-0.1, -1.18), (-0.3, -1.12), (-0.54, -1.14)]),
                Tone::DarkEarth,
                FINE,
            );
            p.ring(&Pen::oval(pos2(-0.08, -0.42), Vec2::splat(0.12)), W, Tone::Ink);
            line(p, &[(-0.16, -0.62), (0.0, -0.22)], FINE, Tone::Ink);
            line(p, &[(-0.1, -0.2), (0.1, -0.2)], W, Tone::Ink);
            form(p, &[(0.6, -1.14), (1.06, -1.14), (1.0, -0.84), (0.66, -0.84)], Tone::Earth, 0.88);
            line(p, &[(0.62, -1.0), (1.03, -1.0)], FINE, Tone::Ink);
        }
        // An airliner.
        10 => {
            form(p, &[(0.18, -0.34), (-0.34, -0.95), (-0.56, -0.95), (-0.3, -0.34)], Tone::Rock, 2.0);
            form(p, &[(-1.02, -0.3), (-1.42, -0.98), (-1.12, -0.98), (-0.6, -0.34)], Tone::Lava, 2.0);
            let hull = super::edge::closed(&[
                (-1.5, -0.34),
                (-0.9, -0.4),
                (0.0, -0.42),
                (0.9, -0.42),
                (1.3, -0.28),
                (1.45, -0.08),
                (1.2, 0.08),
                (0.5, 0.14),
                (-0.4, 0.12),
                (-1.0, -0.06),
            ]);
            p.under(&hull, Tone::Snow);
            p.area(&pts(&[(-1.05, -0.08), (1.4, -0.04), (1.2, 0.08), (0.5, 0.13), (-0.4, 0.11)]), Tone::Ice);
            p.ring(&hull, W, Tone::Ink);
            for i in 0..9 {
                dot(p, -0.72 + i as f32 * 0.19, -0.22, 0.045, Tone::Deep);
            }
            p.shape(&pts(&[(1.06, -0.32), (1.24, -0.28), (1.36, -0.14), (1.08, -0.16)]), Tone::Deep, FINE);
            form(p, &[(-1.0, -0.2), (-1.5, 0.04), (-1.3, 0.06), (-0.74, -0.16)], Tone::Lava, 2.0);
            let engine = rounded(&[(-0.16, 0.14), (-0.16, 0.38), (0.34, 0.38), (0.34, 0.14)], 0.09);
            solid(p, &engine, Tone::Lava, 0.2, W);
            form(p, &[(0.34, -0.02), (-0.66, 0.66), (-0.92, 0.66), (-0.3, -0.02)], Tone::Rock, 2.0);
        }
        // A biplane.
        11 => {
            p.part = 0.55;
            for (x, y) in [(0.34, 0.3), (0.56, 0.3)] {
                bar(p, &[(x, 0.0), (0.45, y)], 0.04, Tone::Wood);
            }
            tyre(p, 0.45, 0.36, 0.16);
            form(p, &[(-1.2, -0.3), (-1.36, -0.78), (-1.1, -0.82), (-0.8, -0.36)], Tone::Gold, 2.0);
            let hull = soft(&[
                (-1.3, -0.3),
                (-0.5, -0.5),
                (0.4, -0.56),
                (0.96, -0.46),
                (0.98, -0.02),
                (0.4, 0.06),
                (-0.4, -0.02),
                (-1.28, -0.2),
            ]);
            solid(p, &hull, Tone::Roof, 2.0, W);
            torso(
                p,
                (-0.32, -0.34),
                0.62,
                Tone::DarkEarth,
                &Hat::Hair(Tone::DarkEarth),
                [(0.1, -0.1), (0.2, -0.1)],
            );
            p.area(&pts(&[(-0.62, -0.42), (0.02, -0.5), (0.02, -0.2), (-0.62, -0.18)]), Tone::Roof);
            line(p, &[(-0.58, -0.48), (-0.04, -0.54)], W, Tone::Ink);
            line(p, &[(-0.9, -0.26), (0.7, -0.24)], W, Tone::Wall);
            block(p, 0.72, -0.02, 0.28, 0.48, Tone::Iron);
            for (x, lean) in [(0.16, 0.06), (0.62, 0.06)] {
                bar(p, &[(x, -0.02), (x + lean, -1.0)], 0.035, Tone::Wood);
            }
            line(p, &[(0.18, -0.06), (0.66, -0.98)], FINE, Tone::Ink);
            for (x, y) in [(-0.06, 0.02), (0.04, -1.02)] {
                let wing = rounded(
                    &[(x, y + 0.07), (x, y - 0.05), (x + 0.84, y - 0.09), (x + 0.84, y + 0.05)],
                    0.05,
                );
                solid(p, &wing, Tone::Gold, 2.0, W);
            }
            form(p, &[(-1.46, -0.3), (-1.4, -0.38), (-0.94, -0.36), (-0.94, -0.28)], Tone::Gold, 2.0);
            propeller(p, 1.08, -0.26, 0.5);
        }
        // An airship among clouds.
        12 => {
            p.part = 0.9;
            cloud(p, -1.15, -1.32, 0.26);
            for s in [-1.0, 1.0] {
                form(
                    p,
                    &[
                        (-1.0, -0.72 + s * 0.14),
                        (-1.44, -0.72 + s * 0.52),
                        (-1.62, -0.72 + s * 0.5),
                        (-1.44, -0.72),
                    ],
                    Tone::Roof,
                    2.0,
                );
            }
            let hull = Pen::oval(pos2(0.0, -0.72), vec2(1.5, 0.5));
            p.under(&hull, Tone::Sand);
            let low: Vec<_> = (1..14).map(|i| hull[i]).collect();
            p.under(&[low, soft(&[(-1.3, -0.56), (0.0, -0.42), (1.3, -0.56)])].concat(), Tone::Dune);
            for k in [0.33, 0.7] {
                for s in [-1.0, 1.0] {
                    let rib = (0..=10).map(|i| (i as f32 / 10.0 - 0.5) * std::f32::consts::PI);
                    let rib: Vec<_> =
                        rib.map(|a| pos2(s * k * 1.5 * a.cos(), -0.72 + 0.5 * a.sin())).collect();
                    p.line(&rib, FINE, Tone::Wood);
                }
            }
            p.ring(&hull, W, Tone::Ink);
            form(p, &[(-1.1, -0.66), (-1.64, -0.6), (-1.64, -0.84), (-1.1, -0.78)], Tone::Roof, 2.0);
            for x in [-0.34, 0.38] {
                line(p, &[(x, -0.26), (x, -0.04)], W, Tone::Ink);
            }
            let car = rounded(&[(-0.56, -0.1), (0.62, -0.1), (0.48, 0.2), (-0.44, 0.2)], 0.1);
            solid(p, &car, Tone::Wood, 0.34, W);
            for x in [-0.34, -0.12, 0.1, 0.32] {
                plain(p, x, 0.08, 0.12, 0.1, Tone::Gold);
            }
            line(p, &[(-0.5, 0.04), (-0.68, 0.04)], W, Tone::Ink);
            propeller(p, -0.68, 0.04, 0.24);
            cloud(p, 1.15, 0.24, 0.24);
        }
        // A rocket that leaves the ground.
        13 => {
            p.part = 0.6;
            let flame = super::edge::closed(&[
                (-0.24, -0.5),
                (-0.34, -0.1),
                (-0.14, 0.05),
                (0.0, 0.42),
                (0.14, 0.05),
                (0.34, -0.1),
                (0.24, -0.5),
            ]);
            p.shape(&flame, Tone::Lava, W);
            p.area(
                &super::edge::closed(&[
                    (-0.14, -0.5),
                    (-0.17, -0.2),
                    (0.0, 0.16),
                    (0.17, -0.2),
                    (0.14, -0.5),
                ]),
                Tone::Gold,
            );
            for (x, y, r) in [
                (-0.62, 0.34, 0.26),
                (0.62, 0.34, 0.26),
                (-0.25, 0.48, 0.26),
                (0.27, 0.48, 0.25),
                (-0.95, 0.5, 0.18),
                (0.95, 0.5, 0.18),
            ] {
                puff(p, x, y, r, Tone::Smoke);
            }
            for s in [-1.0, 1.0] {
                form(
                    p,
                    &[(s * 0.34, -1.1), (s * 0.74, -0.62), (s * 0.74, -0.24), (s * 0.3, -0.52)],
                    Tone::Roof,
                    if s > 0.0 { 0.5 } else { 2.0 },
                );
            }
            let hull = soft(&[
                (-0.28, -0.48),
                (-0.42, -1.2),
                (-0.32, -1.9),
                (0.0, -2.5),
                (0.32, -1.9),
                (0.42, -1.2),
                (0.28, -0.48),
            ]);
            solid(p, &hull, Tone::Snow, 0.14, W);
            let nose = soft(&[(-0.3, -1.95), (-0.18, -2.25), (0.0, -2.5), (0.18, -2.25), (0.3, -1.95)]);
            solid(p, &nose, Tone::Lava, 0.1, W);
            ball(p, 0.0, -1.5, (0.17, 0.17), Tone::Deep);
            line(p, &[(-0.36, -0.86), (0.36, -0.86)], 0.1, Tone::Lava);
            form(p, &[(-0.07, -0.95), (0.07, -0.95), (0.07, -0.34), (-0.07, -0.34)], Tone::Roof, 2.0);
        }
        // A tram under its wire.
        14 => {
            rails(p, 1.5, 0.0);
            line(p, &[(-1.5, -1.78), (1.5, -1.78)], FINE, Tone::Ink);
            line(p, &[(0.2, -1.3), (-0.3, -1.76)], W, Tone::Ink);
            for x in [-0.55, -0.2, 0.25, 0.6] {
                wheel(p, x, -0.13, 0.13, 2, Tone::Rock);
            }
            plain(p, -0.85, -0.14, 1.7, 0.12, Tone::Ink);
            let body = rounded(
                &[(-1.2, -0.22), (-1.28, -0.66), (-1.2, -1.2), (1.2, -1.2), (1.28, -0.66), (1.2, -0.22)],
                0.08,
            );
            solid(p, &body, Tone::Gold, 0.92, W);
            p.area(&pts(&[(-1.24, -0.68), (1.24, -0.68), (1.22, -1.14), (-1.22, -1.14)]), Tone::Wall);
            p.ring(&body, W, Tone::Ink);
            let roof = rounded(&[(-1.34, -1.18), (-1.2, -1.36), (1.2, -1.36), (1.34, -1.18)], 0.08);
            solid(p, &roof, Tone::DarkLeaf, 0.92, W);
            for x in [-0.72, -0.36, 0.0, 0.36] {
                glass(p, x + 0.02, -0.72, 0.3, 0.34);
            }
            for x in [-1.18, 0.78] {
                p.shape(&Pen::block(x, -1.08, 0.38, 0.82), Tone::Shallow, FINE);
                line(p, &[(x + 0.19, -1.06), (x + 0.19, -0.28)], FINE, Tone::Ink);
            }
            line(p, &[(-0.76, -0.45), (0.74, -0.45)], W, Tone::Roof);
            ball(p, 1.26, -0.42, (0.08, 0.08), Tone::Snow);
        }
        // A road with cars through the hills.
        _ => {
            p.part = 1.0;
            let hill = soft(&[
                (-1.3, -0.5),
                (-0.9, -0.92),
                (-0.4, -0.72),
                (0.1, -1.1),
                (0.7, -0.78),
                (1.1, -0.9),
                (1.35, -0.5),
            ]);
            solid(p, &hill, Tone::Meadow, 0.5, W);
            let field = [
                (-1.3, -0.5),
                (0.0, -0.6),
                (1.3, -0.5),
                (1.55, 0.0),
                (1.1, 0.56),
                (0.1, 0.68),
                (-1.0, 0.6),
                (-1.5, 0.1),
            ];
            p.shape(&super::edge::closed(&field), Tone::Leaf, W);
            let (left, right) = (
                soft(&[(-0.95, 0.62), (-0.66, 0.2), (-0.1, -0.1), (0.1, -0.3), (-0.06, -0.56)]),
                soft(&[(0.1, -0.56), (0.34, -0.3), (0.32, -0.06), (0.26, 0.2), (0.5, 0.62)]),
            );
            p.area(&[left.clone(), right.clone()].concat(), Tone::DarkRock);
            p.line(&left, W, Tone::Ink);
            p.line(&right, W, Tone::Ink);
            for way in [
                [(-0.2, 0.6), (-0.16, 0.42)],
                [(-0.1, 0.26), (-0.02, 0.12)],
                [(0.06, 0.04), (0.14, -0.08)],
                [(0.2, -0.2), (0.18, -0.32)],
            ] {
                line(p, &way, W, Tone::Snow);
            }
            small_car(p, 0.13, -0.3, 0.24, Tone::Gold);
            small_car(p, 0.2, 0.52, 0.5, Tone::Lava);
            small_car(p, -0.28, 0.2, 0.38, Tone::Blue);
            p.leafy(pos2(-1.0, 0.1), 0.72, Tone::DarkLeaf);
            p.leafy(pos2(1.02, 0.34), 0.84, Tone::DarkLeaf);
            p.conifer(pos2(0.78, -0.24), 0.5, Tone::Pine, false);
        }
    }
}
