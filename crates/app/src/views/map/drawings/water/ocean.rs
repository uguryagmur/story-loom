//! Ten seas on which other drawings can lie.

use super::{
    edge::{closed, rugged, within},
    ocean_props::{INK, boat, cloud, open_sea, ripple, scaled, soft, way},
    pen::{Art, Pen},
};
use crate::theme::Tone;
use eframe::egui::{Pos2, pos2, vec2};
use std::f32::consts::{PI, TAU};

const O: Pos2 = Pos2::ZERO;

/// Land with a coast of many bays.
fn land(p: &mut Pen, edge: &[(f32, f32)], color: Tone) {
    let edge = rugged(p, &closed(edge), 0.045);
    p.ring(&edge, 0.17, Tone::Shallow);
    p.under(&edge, color);
    p.ring(&within(&edge, 0.04), 0.05, Tone::Sand);
    p.ring(&edge, 0.032, Tone::Ink);
}

/// A broad current that ends in an arrow.
fn current(p: &mut Pen, points: &[(f32, f32)], color: Tone) {
    let line = soft(points);
    let last = line.len() - 1;
    let along = (line[last] - line[last - 2]).normalized();
    let across = along.rot90();
    let side = |s: f32| {
        let line = &line;
        (0..=last).map(move |i| {
            let to = (line[(i + 1).min(last)] - line[i.saturating_sub(1)]).normalized().rot90();
            line[i] + to * s * (0.02 + 0.055 * i as f32 / last as f32)
        })
    };
    let end = line[last];
    let tip = [end + across * 0.17, end + along * 0.27, end - across * 0.17];
    let edge: Vec<_> = side(1.0).chain(tip).chain(side(-1.0).rev()).collect();
    p.shape(&edge, color, 0.032);
}

/// A wave that breaks to the right; its foot goes over into the dark sea.
fn breaker(p: &mut Pen, x: f32, y: f32, size: f32) {
    let q = |points: &[(f32, f32)]| -> Vec<Pos2> {
        soft(&points.iter().map(|a| (x + a.0 * size, y + a.1 * size)).collect::<Vec<_>>())
    };
    let back = [(-1.15, 0.5), (-0.75, 0.25), (-0.4, -0.25), (0.05, -0.6), (0.5, -0.55), (0.72, -0.2)];
    let front = [(0.72, -0.2), (0.5, -0.3), (0.27, -0.24), (0.18, 0.04), (0.42, 0.36), (1.0, 0.5)];
    let edge = [q(&back), q(&front)].concat();
    p.under(&edge, Tone::Deep);
    p.line(&edge, INK, Tone::Ink);
    let low = [(0.72, -0.2), (0.45, -0.42), (0.1, -0.4), (-0.25, -0.1), (-0.4, -0.25)];
    p.shape(&[q(&back[2..]), q(&low)].concat(), Tone::Foam, 0.03);
    p.line(&q(&[(-0.5, 0.3), (-0.2, 0.06), (0.0, -0.18)]), 0.035, Tone::Shallow);
    p.line(&q(&[(-0.15, 0.36), (0.0, 0.16), (0.06, -0.02)]), 0.035, Tone::Shallow);
}

pub fn ocean(n: usize) -> Art {
    let mut p = Pen::new(101, n);
    match n {
        // A strait between two capes.
        0 => {
            open_sea(&mut p, vec2(1.0, 0.72), 0.06, false);
            let north = [
                (-0.98, -0.46),
                (-0.6, -0.72),
                (0.0, -0.8),
                (0.6, -0.72),
                (0.98, -0.5),
                (0.62, -0.44),
                (0.34, -0.36),
                (0.12, -0.1),
                (-0.1, -0.14),
                (-0.34, -0.4),
                (-0.64, -0.4),
            ];
            let south = [
                (-0.98, 0.5),
                (-0.6, 0.42),
                (-0.28, 0.4),
                (-0.06, 0.16),
                (0.14, 0.18),
                (0.32, 0.4),
                (0.64, 0.42),
                (0.98, 0.48),
                (0.6, 0.74),
                (0.0, 0.8),
                (-0.6, 0.74),
            ];
            land(&mut p, &north, Tone::Meadow);
            land(&mut p, &south, Tone::Meadow);
            for (x, y) in [(-0.68, -0.1), (-0.5, 0.18), (0.62, -0.08), (0.56, 0.16)] {
                ripple(&mut p, x, y, 0.2, Tone::Foam);
            }
        }
        // A gulf deep into the land, open to the south.
        1 => {
            let ground = closed(&[
                (-1.3, 0.5),
                (-1.36, 0.0),
                (-1.2, -0.56),
                (-0.5, -0.78),
                (0.4, -0.84),
                (1.16, -0.64),
                (1.36, -0.06),
                (1.26, 0.46),
                (0.96, 0.52),
                (0.66, 0.34),
                (0.56, 0.06),
                (0.62, -0.24),
                (0.5, -0.5),
                (0.24, -0.5),
                (0.12, -0.24),
                (-0.02, 0.0),
                (-0.34, 0.14),
                (-0.5, 0.42),
                (-0.84, 0.56),
            ]);
            let ground = rugged(&mut p, &ground, 0.05);
            p.area(
                &closed(&[
                    (-1.42, 0.5),
                    (-0.6, 0.0),
                    (0.2, -0.64),
                    (0.64, -0.64),
                    (0.8, 0.0),
                    (1.42, 0.44),
                    (1.1, 0.84),
                    (0.0, 0.96),
                    (-1.1, 0.86),
                ]),
                Tone::Shallow,
            );
            p.area(
                &closed(&[
                    (-1.1, 0.66),
                    (-0.3, 0.36),
                    (0.14, 0.02),
                    (0.3, -0.36),
                    (0.5, -0.36),
                    (0.42, 0.06),
                    (0.6, 0.44),
                    (1.1, 0.64),
                    (0.0, 0.86),
                ]),
                Tone::Sea,
            );
            p.area(
                &closed(&[(-0.7, 0.7), (-0.1, 0.46), (0.28, 0.1), (0.36, 0.4), (0.74, 0.66), (0.0, 0.78)]),
                Tone::Deep,
            );
            p.under(&ground, Tone::Land);
            p.ring(&within(&ground, 0.045), 0.055, Tone::Dune);
            p.ring(&ground, INK * 1.1, Tone::Ink);
            ripple(&mut p, 0.4, -0.16, 0.18, Tone::Foam);
            ripple(&mut p, 0.1, 0.62, 0.28, Tone::Foam);
        }
        // An inland sea with land all around it.
        2 => {
            let ground = p.blob(O, vec2(1.0, 0.68), 0.12, 90);
            p.shape(&ground, Tone::Land, 0.03);
            let sea = closed(&[
                (-0.82, -0.02),
                (-0.6, -0.3),
                (-0.3, -0.24),
                (-0.14, 0.04),
                (-0.02, -0.3),
                (0.3, -0.42),
                (0.44, -0.12),
                (0.74, -0.14),
                (0.8, 0.18),
                (0.4, 0.38),
                (0.12, 0.28),
                (-0.2, 0.42),
                (-0.6, 0.28),
            ]);
            let sea = rugged(&mut p, &sea, 0.05);
            p.ring(&sea, 0.12, Tone::Dune);
            p.shape(&sea, Tone::Sea, 0.036);
            p.ring(&within(&sea, 0.06), 0.03, Tone::Shallow);
            p.area(
                &closed(&[
                    (-0.56, 0.0),
                    (-0.3, 0.14),
                    (0.1, 0.06),
                    (0.4, 0.06),
                    (0.6, 0.12),
                    (0.1, 0.2),
                    (-0.4, 0.22),
                ]),
                Tone::Deep,
            );
            let isle = p.blob(pos2(0.2, -0.16), vec2(0.1, 0.06), 0.3, 24);
            p.shape(&isle, Tone::Land, 0.024);
        }
        // Water full of small islands.
        3 => {
            open_sea(&mut p, vec2(1.0, 0.72), 0.12, false);
            for (i, at) in p.scatter(O, vec2(0.84, 0.56), 15).into_iter().enumerate() {
                let r = [0.16, 0.09, 0.12, 0.07][i % 4];
                let edge = p.blob(at, vec2(r, r * 0.62), 0.45, 28);
                p.area(&scaled(&edge, at, 1.45), Tone::Shallow);
                p.shape(&edge, if i % 3 == 1 { Tone::Sand } else { Tone::Leaf }, 0.026);
            }
        }
        // Warm and cold currents.
        4 => {
            open_sea(&mut p, vec2(1.0, 0.74), 0.1, false);
            current(
                &mut p,
                &[(-0.72, 0.12), (-0.6, -0.3), (-0.15, -0.44), (0.25, -0.24), (0.55, -0.34)],
                Tone::Autumn,
            );
            current(
                &mut p,
                &[(0.74, -0.06), (0.6, 0.32), (0.16, 0.46), (-0.2, 0.26), (-0.5, 0.34)],
                Tone::Blue,
            );
            current(
                &mut p,
                &[(-0.38, 0.06), (-0.22, -0.16), (0.0, -0.1), (0.12, 0.06), (0.3, 0.05)],
                Tone::Foam,
            );
        }
        // A whirlpool.
        5 => {
            open_sea(&mut p, vec2(1.0, 0.66), 0.05, false);
            for (r, color) in [(0.8, Tone::Deep), (0.54, Tone::Blue)] {
                p.area(&Pen::oval(pos2(0.0, 0.02), vec2(r, r * 0.62)), color);
            }
            // Arms of foam that become narrow towards the throat.
            for arm in 0..4 {
                let from = arm as f32 / 4.0 * TAU;
                let on = |t: f32, off: f32| {
                    let r = 0.7 * (1.0 - t).powf(0.85) + 0.15 + off * (1.0 - t * 0.6);
                    let a = from + t * 4.2;
                    pos2(a.cos() * r, a.sin() * r * 0.62 + 0.02 + 0.05 * t)
                };
                let out = (0..=24).map(|i| on(i as f32 / 24.0, 0.035 * (i as f32 / 24.0 * PI).sin()));
                let back = (0..=24).rev().map(|i| on(i as f32 / 24.0, -0.035 * (i as f32 / 24.0 * PI).sin()));
                p.area(&out.chain(back).collect::<Vec<_>>(), Tone::Foam);
            }
            p.area(&Pen::oval(pos2(0.0, 0.07), vec2(0.17, 0.105)), Tone::Ink);
        }
        // High breakers below a thunderstorm.
        6 => {
            p.shape(
                &way(&[
                    (0.02, -0.72),
                    (0.2, -0.72),
                    (0.1, -0.5),
                    (0.22, -0.5),
                    (-0.06, -0.12),
                    (0.02, -0.4),
                    (-0.1, -0.4),
                ]),
                Tone::Gold,
                0.028,
            );
            cloud(&mut p, pos2(-0.5, -0.72), 0.5, Tone::DarkRock);
            cloud(&mut p, pos2(0.42, -0.68), 0.6, Tone::Iron);
            let sea = p.blob(pos2(0.0, 0.42), vec2(1.12, 0.46), 0.08, 70);
            p.area(&sea, Tone::Shallow);
            p.area(&scaled(&sea, pos2(0.0, 0.42), 0.92), Tone::Deep);
            breaker(&mut p, 0.48, 0.16, 0.44);
            breaker(&mut p, -0.4, 0.24, 0.52);
            breaker(&mut p, 0.24, 0.48, 0.5);
            ripple(&mut p, -0.56, 0.62, 0.28, Tone::Foam);
            ripple(&mut p, 0.84, 0.44, 0.22, Tone::Foam);
        }
        // Where the sea ends at the ice.
        7 => {
            open_sea(&mut p, vec2(1.0, 0.74), 0.06, true);
            let edge = way(&[
                (-1.0, 0.1),
                (-0.78, 0.02),
                (-0.66, 0.12),
                (-0.42, -0.04),
                (-0.3, -0.24),
                (-0.08, -0.16),
                (0.06, -0.3),
                (0.3, -0.24),
                (0.42, -0.06),
                (0.6, -0.14),
                (0.78, -0.02),
                (1.0, -0.14),
            ]);
            let down = edge.iter().rev().map(|a| *a + vec2(0.0, 0.13));
            p.shape(&edge.iter().copied().chain(down).collect::<Vec<_>>(), Tone::Ice, 0.03);
            let back = way(&[(0.94, -0.44), (0.6, -0.68), (0.1, -0.76), (-0.5, -0.7), (-0.9, -0.42)]);
            p.shape(&[edge.clone(), back].concat(), Tone::Snow, 0.034);
            p.line(&way(&[(-0.6, -0.4), (-0.3, -0.46), (-0.12, -0.38)]), 0.028, Tone::Ice);
            p.line(&way(&[(0.2, -0.52), (0.45, -0.46), (0.66, -0.5)]), 0.028, Tone::Ice);
            for (x, y, r) in [
                (-0.5, 0.36, 0.17),
                (-0.04, 0.16, 0.15),
                (0.3, 0.42, 0.2),
                (0.72, 0.28, 0.12),
                (-0.12, 0.54, 0.1),
            ] {
                let floe = p.blob(pos2(x, y), vec2(r, r * 0.55), 0.3, 8);
                let low: Vec<_> = floe.iter().map(|a| *a + vec2(0.0, 0.05)).collect();
                p.shape(&low, Tone::Ice, 0.028);
                p.shape(&floe, Tone::Snow, 0.028);
            }
        }
        // A trench in the floor of the sea, with the lines of its depth.
        8 => {
            open_sea(&mut p, vec2(1.0, 0.7), 0.1, false);
            let middle =
                soft(&[(-0.82, -0.3), (-0.44, -0.2), (-0.1, 0.0), (0.2, 0.06), (0.5, 0.24), (0.82, 0.28)]);
            let last = middle.len() - 1;
            // Wide in its middle, with an uneven edge.
            let bow = |wide: f32, long: f32| -> Vec<Pos2> {
                let skip = (last as f32 * (1.0 - long) / 2.0) as usize;
                let on = |i: usize, side: f32| {
                    let t = (i - skip) as f32 / (last - 2 * skip) as f32;
                    let along = middle[(i + 1).min(last)] - middle[i.saturating_sub(1)];
                    let off = wide * (t * PI).sin().max(0.0).sqrt() * (1.0 + 0.13 * (t * 12.0 + side).sin());
                    middle[i] + along.normalized().rot90() * side * off
                };
                (skip..=last - skip)
                    .map(|i| on(i, 1.0))
                    .chain((skip + 1..last - skip).rev().map(|i| on(i, -1.0)))
                    .collect()
            };
            p.shape(&bow(0.25, 1.0), Tone::Deep, 0.026);
            p.shape(&bow(0.16, 0.86), Tone::Blue, 0.026);
            p.area(&bow(0.06, 0.7), Tone::Ink);
            ripple(&mut p, -0.42, 0.36, 0.24, Tone::Foam);
            ripple(&mut p, 0.4, -0.34, 0.24, Tone::Foam);
        }
        // The edge of the world, where the sea falls into nothing.
        _ => {
            let rim = |t: f32| pos2(-(t * PI).cos(), (t * PI).sin() * 0.3);
            let front: Vec<_> = (0..=32).map(|i| rim(i as f32 / 32.0)).collect();
            let low = (0..=32).rev().map(|i| {
                let long = 0.5 + 0.3 * (i as f32 / 32.0 * PI).sin() + if i % 2 == 0 { 0.1 } else { -0.08 };
                rim(i as f32 / 32.0) + vec2(0.0, long)
            });
            p.area(&front.iter().copied().chain(low).collect::<Vec<_>>(), Tone::Shallow);
            for i in 1..32 {
                let long = (0.45 + 0.28 * (i as f32 / 32.0 * PI).sin()) * p.between(0.6, 1.0);
                let from = rim(i as f32 / 32.0);
                let color = if i % 2 == 0 { Tone::Foam } else { Tone::Deep };
                p.line(&[from, from + vec2(0.0, long)], 0.034, color);
            }
            p.shape(&Pen::oval(O, vec2(1.0, 0.3)), Tone::Sea, INK);
            p.area(&Pen::oval(pos2(0.0, -0.04), vec2(0.78, 0.19)), Tone::Deep);
            p.line(&front[1..32], 0.05, Tone::Foam);
            for (x, y) in [(-0.45, -0.06), (-0.1, 0.06), (0.06, -0.14), (0.62, -0.02)] {
                ripple(&mut p, x, y, 0.2, Tone::Shallow);
            }
            boat(&mut p, pos2(0.34, 0.08), 0.3, Some(Tone::Snow));
        }
    }
    p.done()
}
