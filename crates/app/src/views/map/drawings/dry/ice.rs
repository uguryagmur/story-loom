//! Ice and snow, and those who went there.

use super::{canyon_props::*, pen::Art, pen::Pen, signs::hull};
use crate::theme::Tone;
use eframe::egui::{Pos2, vec2};
use std::f32::consts::PI;

pub fn ice(n: usize) -> Art {
    let mut p = Pen::new(133, n);
    match n {
        0 => igloo(&mut p),
        1 => glacier(&mut p),
        2 => crevasse(&mut p),
        3 => ice_cave(&mut p),
        4 => pack_ice(&mut p),
        5 => frozen_ship(&mut p),
        6 => snowed_in(&mut p),
        7 => ice_bridge(&mut p),
        8 => station(&mut p),
        _ => aurora(&mut p),
    }
    p.done()
}

/// Ground of snow with a blue edge.
fn snow(p: &mut Pen, y: f32, rx: f32, ry: f32) {
    let edge = p.blob(q(0.0, y), vec2(rx, ry), 0.14, 60);
    p.area(&edge, Tone::Snow);
    p.ring(&edge, LINE, Tone::Ice);
}
/// A plate of ice with its thickness.
fn plate(p: &mut Pen, points: &[(f32, f32)], thick: f32, color: Tone) {
    let edge = up(points);
    let low: Vec<_> = edge.iter().map(|a| *a + vec2(0.0, thick)).collect();
    p.shape(&low, Tone::Deep, FINE * 1.3);
    p.shape(&edge, color, FINE * 1.3);
}
/// Icicles along a line from left to right.
fn icicles(p: &mut Pen, from: Pos2, to: Pos2, count: usize, long: f32) {
    let step = (to - from) / count as f32;
    for i in 0..count {
        let a = from + step * i as f32;
        let high = long * [1.0, 0.6, 0.85, 0.5][i % 4];
        p.shape(&[a, a + step, a + step * 0.5 + vec2(0.0, high)], Tone::Snow, FINE * 0.7);
    }
}

// An igloo with its tunnel.
fn igloo(p: &mut Pen) {
    p.part = 0.6;
    snow(p, -0.06, 1.35, 0.26);
    let dome =
        |r: f32| (0..=24).map(move |i| i as f32 / 24.0 * PI).map(move |a| q(a.cos() * r, a.sin() * r * 0.96));
    let edge: Vec<_> = dome(0.9).collect();
    p.under(&edge, Tone::Snow);
    let dark = dome(0.9).take(13).chain(up(&[(0.3, 0.7), (0.5, 0.36), (0.54, 0.0)]));
    p.area(&dark.collect::<Vec<_>>(), Tone::Ice);
    // Rings of blocks, each ring a little shorter.
    for (k, y) in [0.0, 0.24, 0.47, 0.67].into_iter().enumerate() {
        let wide = |y: f32| 0.9 * (1.0 - (y / 0.864_f32).powi(2)).max(0.0).sqrt();
        let (w, next) = (wide(y), [0.24, 0.47, 0.67, 0.84][k]);
        if k > 0 {
            p.line(&curve(&[(-w, y), (0.0, y - 0.05), (w, y)]), FINE, Tone::Deep);
        }
        let count = [6, 5, 4, 2][k];
        for i in 0..count {
            let t = ((i as f32 + 0.5 + 0.25 * (k % 2) as f32) / count as f32 * 2.0 - 1.0) * 0.86;
            p.line(&up(&[(t * w, y - 0.04), (t * wide(next), next - 0.04)]), FINE, Tone::Deep);
        }
    }
    p.ring(&edge, LINE, Tone::Ink);
    p.shape(&arch(-0.3, -0.1, 0.72, 0.62), Tone::Snow, LINE);
    p.area(&arch(-0.3, -0.08, 0.44, 0.44), Tone::Ink);
    for (x, y, a, b) in [
        (-0.64, 0.16, -0.53, 0.15),
        (-0.5, 0.45, -0.43, 0.36),
        (-0.1, 0.45, -0.17, 0.36),
        (0.04, 0.16, -0.07, 0.15),
    ] {
        p.line(&up(&[(x, y), (a, b)]), FINE, Tone::Deep);
    }
    // Two skis in the snow.
    for (x, lean) in [(1.06, 0.06), (1.2, 0.02)] {
        p.line(
            &curve(&[(x, -0.1), (x + lean, 0.5), (x + lean + 0.01, 0.72), (x + lean + 0.08, 0.8)]),
            0.07,
            Tone::Ink,
        );
        p.line(
            &curve(&[(x, -0.08), (x + lean, 0.5), (x + lean + 0.01, 0.71), (x + lean + 0.06, 0.77)]),
            0.035,
            Tone::Roof,
        );
    }
}

// A glacier flows down from the mountains and breaks off into the sea.
fn glacier(p: &mut Pen) {
    p.peak(q(-0.9, 0.7), 1.0, 0.86, 0.6, [Tone::Rock, Tone::DarkRock]);
    p.peak(q(-0.05, 0.7), 1.0, 0.72, 0.6, [Tone::Rock, Tone::DarkRock]);
    p.shape(
        &soft(&[
            (-1.3, 0.04),
            (0.0, 0.12),
            (1.3, 0.04),
            (1.34, -0.16),
            (0.5, -0.32),
            (-0.6, -0.3),
            (-1.34, -0.16),
        ]),
        Tone::Sea,
        LINE * 0.7,
    );
    // Its two banks from the snow down to the front.
    let left = curve(&[(-0.14, 1.12), (-0.3, 0.9), (-0.16, 0.68), (-0.5, 0.44), (-0.86, 0.22)]);
    let right = curve(&[(0.1, 1.12), (0.1, 0.9), (0.34, 0.68), (0.4, 0.44), (0.86, 0.22)]);
    let between =
        |t: f32| -> Vec<Pos2> { left.iter().zip(&right).map(|(a, b)| *a + (*b - *a) * t).collect() };
    let strip = |a: f32, b: f32| -> Vec<Pos2> {
        between(a).into_iter().chain(between(b).into_iter().rev()).collect()
    };
    p.area(&strip(0.0, 1.0), Tone::Snow);
    p.area(&strip(0.72, 1.0), Tone::Ice);
    // Rubble that it carries along, in the middle of its flow.
    p.line(&between(0.36), 0.045, Tone::DarkRock);
    p.line(&between(0.7), 0.045, Tone::DarkRock);
    let front: Vec<_> = (0..=10).map(|i| q(-0.86 + 0.172 * i as f32, 0.22 - 0.05 * (i % 2) as f32)).collect();
    let mut wall = front.clone();
    wall.extend((0..=10).rev().map(|i| q(-0.84 + 0.168 * i as f32, -0.1 - 0.05 * (i % 3) as f32)));
    p.shape(&wall, Tone::Ice, LINE * 0.8);
    for i in 1..10 {
        let x = -0.85 + 0.17 * i as f32;
        let (a, b) = (0.21 - 0.05 * (i % 2) as f32, [-0.04, 0.02, -0.1][i % 3]);
        p.line(&up(&[(x, a), (x + 0.01, b)]), FINE * 1.2, Tone::Deep);
    }
    for (k, t) in [0.34, 0.5, 0.66, 0.84].into_iter().enumerate() {
        let i = (t * (left.len() - 1) as f32) as usize;
        let (a, b) = (left[i], right[i]);
        for (from, to) in [(0.06, 0.28), (0.44, 0.62), (0.78, 0.95)] {
            let sag = vec2(0.0, 0.03 + 0.01 * k as f32);
            p.line(
                &[a + (b - a) * from, a + (b - a) * (from + to) / 2.0 + sag, a + (b - a) * to],
                FINE,
                Tone::Deep,
            );
        }
    }
    p.line(&left, LINE, Tone::Ink);
    p.line(&right, LINE, Tone::Ink);
    for s in [-1.0, 1.0] {
        // The rock on both sides of it.
        let side = [
            (s * 0.3, 0.78),
            (s * 0.62, 0.82),
            (s * 1.0, 0.6),
            (s * 1.3, 0.1),
            (s * 0.88, 0.0),
            (s * 0.84, 0.24),
            (s * 0.5, 0.46),
        ];
        p.shape(&up(&side), if s < 0.0 { Tone::Rock } else { Tone::DarkRock }, LINE);
        p.line(&up(&[(s * 0.8, 0.62), (s * 0.84, 0.4)]), FINE, Tone::Ink);
        p.line(&up(&[(s * 1.02, 0.36), (s * 1.04, 0.18)]), FINE, Tone::Ink);
    }
    for (x, y, s) in [(-0.5, -0.22, 0.2), (0.34, -0.24, 0.26), (0.84, -0.14, 0.16)] {
        let on = |points: &[(f32, f32)]| set(up(points), q(x, y), s);
        p.shape(&on(&[(-0.6, 0.0), (-0.3, 0.6), (0.1, 0.8), (0.5, 0.3), (0.6, 0.0)]), Tone::Snow, FINE);
    }
}

// A crevasse, a ladder across, and two on one rope.
fn crevasse(p: &mut Pen) {
    let land = p.blob(q(0.0, 0.0), vec2(1.3, 0.72), 0.14, 60);
    let low: Vec<_> = land.iter().map(|a| *a + vec2(0.0, 0.14)).collect();
    p.shape(&low, Tone::Ice, LINE);
    p.shape(&land, Tone::Snow, LINE);
    let rims = [
        (-1.2, 0.2, 0.17),
        (-0.9, 0.3, 0.06),
        (-0.62, 0.2, -0.1),
        (-0.3, 0.3, -0.16),
        (0.04, 0.14, -0.34),
        (0.36, 0.16, -0.26),
        (0.66, -0.02, -0.34),
        (0.94, -0.04, -0.2),
        (1.16, -0.16, -0.18),
    ];
    crack(p, &rims, 0.2, [Tone::Ice, Tone::Sea], Tone::Blue);
    ladder(p, q(0.06, -0.46), q(-0.1, 0.36), 0.17);
    p.line(&curve(&[(-0.3, 0.62), (0.0, 0.5), (0.24, 0.0), (0.4, -0.3)]), FINE, Tone::Lava);
    walker(p, q(-0.3, 0.42), 0.42, Tone::Roof);
    walker(p, q(0.34, -0.56), 0.46, Tone::Blue);
    for (x, y) in [(-0.9, -0.2), (-0.6, -0.42), (0.6, 0.36), (0.86, 0.18), (-0.84, 0.44)] {
        p.line(&curve(&[(x - 0.13, y - 0.02), (x, y + 0.03), (x + 0.13, y - 0.02)]), FINE, Tone::Sea);
    }
}

// A cave in the ice; the farther in, the deeper its blue.
fn ice_cave(p: &mut Pen) {
    let edge = [
        (-1.2, 0.0),
        (-1.1, 0.5),
        (-0.86, 0.76),
        (-0.72, 1.1),
        (-0.3, 1.22),
        (-0.06, 1.44),
        (0.36, 1.24),
        (0.7, 1.16),
        (0.9, 0.74),
        (1.12, 0.5),
        (1.2, 0.0),
    ];
    rock(
        p,
        &edge,
        &[
            (0.76, 0.0),
            (0.84, 0.5),
            (0.5, 0.96),
            (0.36, 1.24),
            (0.7, 1.16),
            (0.9, 0.74),
            (1.12, 0.5),
            (1.2, 0.0),
        ],
        Tone::Snow,
    );
    for (k, color) in [Tone::Ice, Tone::Sea, Tone::Deep, Tone::Blue].into_iter().enumerate() {
        let s = 1.0 - k as f32 * 0.2;
        let hole =
            [(-0.8, 0.0), (-0.74, 0.44), (-0.46, 0.8), (-0.04, 0.96), (0.4, 0.8), (0.66, 0.46), (0.72, 0.0)];
        let hole: Vec<_> = hole.iter().map(|(x, y)| q(x * s + k as f32 * 0.03, y * s)).collect();
        p.shape(&hole, color, if k == 0 { LINE } else { FINE * 0.7 });
    }
    p.area(&up(&[(-0.78, 0.0), (-0.2, 0.1), (0.3, 0.1), (0.7, 0.0)]), Tone::Foam);
    for (from, to, count, long) in [
        ((-0.62, 0.62), (-0.34, 0.86), 3, 0.24),
        ((-0.3, 0.88), (0.24, 0.9), 5, 0.3),
        ((0.28, 0.86), (0.56, 0.62), 3, 0.24),
    ] {
        icicles(p, q(from.0, from.1), q(to.0, to.1), count, long);
    }
    lines(
        p,
        &[
            &[(-0.96, 0.5), (-0.9, 0.26)],
            &[(-0.56, 1.08), (-0.5, 0.94)],
            &[(0.94, 0.48), (0.96, 0.2)],
            &[(0.1, 1.28), (0.14, 1.1)],
        ],
        FINE,
        Tone::Deep,
    );
    walker(p, q(0.0, 0.04), 0.36, Tone::Roof);
}

// A lead of dark water in the pack ice, and the white bear.
fn pack_ice(p: &mut Pen) {
    let sea =
        soft(&[(-1.3, 0.1), (-0.6, 0.56), (0.5, 0.6), (1.26, 0.26), (1.2, -0.3), (0.3, -0.62), (-0.8, -0.5)]);
    p.shape(&sea, Tone::Blue, LINE);
    for points in [
        &[(-0.66, 0.52), (-0.1, 0.58), (-0.04, 0.38), (-0.5, 0.26), (-0.86, 0.36)][..],
        &[(0.04, 0.58), (0.62, 0.54), (0.96, 0.34), (0.5, 0.22), (0.06, 0.36)],
        &[(0.66, 0.2), (1.08, 0.3), (1.22, 0.04), (1.1, -0.18), (0.72, -0.04)],
        &[(-1.22, 0.14), (-0.94, 0.28), (-0.62, 0.18), (-0.7, -0.02), (-1.16, -0.1)],
        &[(-1.04, -0.2), (-0.66, -0.12), (-0.5, -0.34), (-0.74, -0.44)],
        &[(0.6, -0.18), (0.98, -0.28), (0.66, -0.5), (0.38, -0.48)],
        &[
            (-0.5, 0.06),
            (-0.1, 0.2),
            (0.44, 0.1),
            (0.54, -0.14),
            (0.24, -0.38),
            (-0.3, -0.36),
            (-0.52, -0.16),
        ],
    ] {
        plate(p, points, 0.07, Tone::Ice);
    }
    let on = |points: Vec<Pos2>| set(points, q(0.0, -0.22), 0.92);
    for x in [-0.22, 0.3] {
        p.shape(
            &on(up(&[(x - 0.08, 0.3), (x - 0.07, 0.04), (x + 0.08, 0.04), (x + 0.08, 0.3)])),
            Tone::Ice,
            FINE * 1.3,
        );
    }
    let bear = soft(&[
        (-0.72, 0.5),
        (-0.7, 0.6),
        (-0.54, 0.7),
        (-0.46, 0.76),
        (-0.36, 0.7),
        (-0.1, 0.76),
        (0.2, 0.78),
        (0.44, 0.66),
        (0.5, 0.4),
        (0.5, 0.02),
        (0.34, 0.0),
        (0.3, 0.24),
        (0.1, 0.3),
        (-0.12, 0.26),
        (-0.16, 0.0),
        (-0.34, 0.0),
        (-0.34, 0.36),
        (-0.52, 0.46),
    ]);
    p.shape(&on(bear), Tone::Snow, LINE * 0.9);
    p.area(
        &on(soft(&[(0.26, 0.74), (0.43, 0.64), (0.48, 0.4), (0.48, 0.04), (0.36, 0.03), (0.34, 0.3)])),
        Tone::Ice,
    );
    p.area(&round(q(-0.66, 0.27), 0.04, 10), Tone::Ink);
    p.area(&round(q(-0.5, 0.35), 0.025, 8), Tone::Ink);
}

// A ship that the ice did not let go.
fn frozen_ship(p: &mut Pen) {
    for (x, top, lean) in [(-0.5, 1.2, -0.14), (0.16, 1.5, -0.12), (0.72, 1.04, -0.1)] {
        let mast = up(&[(x, 0.1), (x + lean, top)]);
        p.line(&mast, 0.1, Tone::Ink);
        p.line(&mast, 0.055, Tone::Wood);
        for (t, w) in [(0.62, 0.32), (0.86, 0.22)] {
            let m = mast[0] + (mast[1] - mast[0]) * t;
            let (a, b) = (m + vec2(-w, 0.05), m + vec2(w, -0.05));
            p.line(&[a, b], 0.055, Tone::Ink);
            icicles(p, a + vec2(0.0, 0.02), b + vec2(0.0, 0.02), 5, 0.14);
        }
    }
    p.line(&up(&[(-0.64, 1.2), (-1.5, 0.3)]), FINE * 0.8, Tone::Ink);
    p.line(&up(&[(0.04, 1.5), (-0.64, 1.18)]), FINE * 0.8, Tone::Ink);
    p.line(&up(&[(0.04, 1.5), (0.62, 1.04), (1.08, 0.2)]), FINE * 0.8, Tone::Ink);
    p.line(&up(&[(-0.9, 0.12), (-1.52, 0.32)]), 0.07, Tone::Ink);
    hull(p, 0.5);
    p.shape(
        &up(&[
            (-1.07, 0.12),
            (-1.02, 0.24),
            (-0.4, 0.22),
            (0.3, 0.27),
            (1.1, 0.3),
            (1.12, 0.16),
            (0.7, 0.1),
            (0.4, 0.15),
            (0.0, 0.07),
            (-0.4, 0.12),
            (-0.7, 0.05),
        ]),
        Tone::Snow,
        FINE * 1.3,
    );
    // Slabs that the pressure has pushed up around it.
    for (points, dark) in [
        (
            [(-1.5, -0.5), (-1.24, -0.06), (-0.94, 0.0), (-0.8, -0.5)],
            [(-1.06, -0.5), (-0.94, 0.0), (-0.8, -0.5)],
        ),
        ([(0.66, -0.5), (0.9, -0.04), (1.22, 0.02), (1.5, -0.5)], [(1.1, -0.5), (1.22, 0.02), (1.5, -0.5)]),
        (
            [(-0.94, -0.56), (-0.66, -0.2), (-0.36, -0.28), (-0.2, -0.56)],
            [(-0.5, -0.56), (-0.36, -0.28), (-0.2, -0.56)],
        ),
        (
            [(0.12, -0.56), (0.34, -0.3), (0.62, -0.18), (0.84, -0.56)],
            [(0.52, -0.56), (0.62, -0.18), (0.84, -0.56)],
        ),
        (
            [(-0.34, -0.6), (-0.14, -0.38), (0.1, -0.34), (0.28, -0.6)],
            [(0.0, -0.6), (0.1, -0.34), (0.28, -0.6)],
        ),
    ] {
        rock(p, &points, &dark, Tone::Snow);
    }
    p.shape(
        &soft(&[
            (-1.66, -0.5),
            (-0.8, -0.44),
            (0.0, -0.5),
            (0.8, -0.44),
            (1.66, -0.5),
            (1.1, -0.66),
            (-1.1, -0.66),
        ]),
        Tone::Ice,
        LINE,
    );
    lines(
        p,
        &[&[(-0.9, -0.54), (-0.6, -0.6), (-0.3, -0.56)], &[(0.3, -0.58), (0.6, -0.54), (0.94, -0.6)]],
        FINE,
        Tone::Snow,
    );
}

// Drifts up to the roof, but there is light in the hut.
fn snowed_in(p: &mut Pen) {
    p.shape(&up(&[(-0.56, 0.0), (-0.56, 0.62), (0.56, 0.62), (0.56, 0.0)]), Tone::Wood, LINE);
    for y in [0.24, 0.36, 0.48] {
        p.line(&up(&[(-0.54, y), (0.54, y)]), FINE, Tone::Ink);
    }
    p.shape(&Pen::block(0.24, -1.3, 0.2, 0.5), Tone::Rock, LINE * 0.8);
    p.shape(&Pen::block(0.2, -1.38, 0.28, 0.12), Tone::Snow, LINE * 0.7);
    cloud(p, &[(0.4, 1.56, 0.1), (0.56, 1.76, 0.14), (0.8, 1.92, 0.17)], Tone::Smoke);
    let roof = [
        (-0.78, 0.56),
        (-0.42, 1.14),
        (0.44, 1.14),
        (0.8, 0.56),
        (0.5, 0.62),
        (0.16, 0.54),
        (-0.2, 0.62),
        (-0.5, 0.54),
    ];
    rock(p, &roof, &[(0.3, 0.57), (0.16, 1.14), (0.44, 1.14), (0.8, 0.56), (0.5, 0.62)], Tone::Snow);
    icicles(p, q(-0.5, 0.56), q(-0.02, 0.58), 5, 0.14);
    p.shape(&Pen::block(-0.16, -0.46, 0.34, 0.26), Tone::Gold, LINE * 0.8);
    lines(p, &[&[(0.01, 0.2), (0.01, 0.46)], &[(-0.16, 0.33), (0.18, 0.33)]], FINE, Tone::Ink);
    drift(
        p,
        &[(0.06, -0.2), (0.3, 0.1), (0.56, 0.5), (0.86, 0.6), (1.16, 0.3), (1.6, -0.2)],
        &[(0.86, 0.6), (1.16, 0.3), (1.6, -0.2), (0.86, -0.2), (0.94, 0.2)],
        Tone::Snow,
    );
    drift(
        p,
        &[(-1.6, -0.2), (-1.2, 0.16), (-0.84, 0.46), (-0.56, 0.4), (-0.3, 0.14), (0.4, 0.1), (1.0, -0.2)],
        &[(-0.56, 0.4), (-0.3, 0.14), (0.4, 0.1), (1.0, -0.2), (-0.2, -0.2), (-0.5, 0.04)],
        Tone::Snow,
    );
    p.line(&up(&[(-1.6, -0.2), (1.6, -0.2)]), LINE * 0.8, Tone::Ink);
    p.conifer(q(-1.12, -0.06), 1.0, Tone::DarkLeaf, true);
    p.conifer(q(1.2, -0.1), 0.72, Tone::DarkLeaf, true);
}

// A bridge that nobody built: ice from one cliff to the other.
fn ice_bridge(p: &mut Pen) {
    p.shape(
        &soft(&[(-1.0, 0.12), (0.0, 0.18), (1.0, 0.12), (1.06, -0.1), (0.0, -0.22), (-1.06, -0.1)]),
        Tone::Deep,
        LINE * 0.7,
    );
    p.waves(q(0.0, 0.0), vec2(0.4, 0.08), 4, 0.12, Tone::Foam);
    let edge: Vec<Pos2> = [
        up(&[(-1.36, -0.06), (-1.3, 0.7), (-1.2, 1.1), (-0.9, 1.16)]),
        curve(&[(-0.7, 1.08), (-0.3, 1.2), (0.0, 1.24), (0.3, 1.2), (0.7, 1.08)]),
        up(&[(0.94, 1.22), (1.22, 1.1), (1.28, 0.64), (1.36, -0.06), (0.6, -0.06), (0.66, 0.3)]),
        curve(&[(0.56, 0.66), (0.3, 0.9), (0.0, 1.0), (-0.3, 0.9), (-0.58, 0.64)]),
        up(&[(-0.66, 0.3), (-0.6, -0.06)]),
    ]
    .concat();
    p.under(&edge, Tone::Snow);
    p.area(
        &up(&[(0.98, -0.06), (1.04, 0.6), (0.94, 1.22), (1.22, 1.1), (1.28, 0.64), (1.36, -0.06)]),
        Tone::Ice,
    );
    p.area(
        &up(&[(-0.9, -0.06), (-0.86, 0.5), (-0.74, 0.9), (-0.58, 0.64), (-0.66, 0.3), (-0.6, -0.06)]),
        Tone::Ice,
    );
    p.area(
        &[
            curve(&[(-0.58, 0.64), (-0.3, 0.9), (0.0, 1.0), (0.3, 0.9), (0.56, 0.66)]),
            curve(&[(0.62, 0.82), (0.3, 1.0), (0.0, 1.08), (-0.3, 1.0), (-0.72, 0.84)]),
        ]
        .concat(),
        Tone::Ice,
    );
    p.ring(&edge, LINE, Tone::Ink);
    lines(
        p,
        &[
            &[(-1.12, 0.94), (-1.06, 0.5)],
            &[(-1.1, 0.3), (-1.06, 0.1)],
            &[(0.8, 0.96), (0.84, 0.56)],
            &[(0.82, 0.34), (0.78, 0.12)],
            &[(1.14, 0.8), (1.14, 0.44)],
        ],
        FINE,
        Tone::Deep,
    );
    icicles(p, q(-0.44, 0.8), q(-0.2, 0.94), 3, 0.2);
    icicles(p, q(-0.14, 0.97), q(0.22, 0.95), 4, 0.24);
    for (x, y, color) in [(-0.44, 1.14, Tone::Roof), (0.02, 1.22, Tone::Gold), (0.46, 1.14, Tone::DarkLeaf)] {
        walker(p, q(x, y), 0.34, color);
    }
}

// A research station of today, on legs so that the snow blows through.
fn station(p: &mut Pen) {
    snow(p, -0.04, 1.6, 0.26);
    for x in [-1.0, -0.56, -0.1, 0.34] {
        lines(p, &[&[(x, 0.42), (x + 0.12, 0.0)], &[(x + 0.24, 0.42), (x + 0.12, 0.0)]], 0.04, Tone::Ink);
    }
    for (x, w) in [(-0.98, 0.68), (-0.24, 0.72)] {
        let pod = up(&[
            (x, 0.5),
            (x + 0.1, 0.36),
            (x + w - 0.1, 0.36),
            (x + w, 0.5),
            (x + w, 0.72),
            (x + w - 0.1, 0.86),
            (x + 0.1, 0.86),
            (x, 0.72),
        ]);
        p.under(&pod, Tone::Roof);
        p.area(
            &up(&[(x + 0.02, 0.48), (x + 0.1, 0.37), (x + w - 0.1, 0.37), (x + w - 0.02, 0.48)]),
            Tone::DarkEarth,
        );
        p.ring(&pod, LINE, Tone::Ink);
        for i in 0..3 {
            p.shape(
                &Pen::block(x + 0.1 + i as f32 * (w - 0.18) / 3.0, -0.74, 0.13, 0.16),
                Tone::Shallow,
                FINE,
            );
        }
    }
    p.shape(&Pen::block(-0.32, -0.7, 0.1, 0.2), Tone::Iron, FINE);
    ladder(p, q(-0.16, -0.06), q(-0.26, 0.5), 0.11);
    // The dome of the radar.
    p.shape(&up(&[(0.7, 0.0), (0.74, 0.34), (1.12, 0.34), (1.16, 0.0)]), Tone::Iron, LINE);
    let ball = Pen::oval(q(0.93, 0.6), vec2(0.34, 0.34));
    p.under(&ball, Tone::Snow);
    p.area(
        &soft(&[(1.02, 0.91), (1.2, 0.76), (1.25, 0.58), (1.16, 0.38), (1.0, 0.29), (1.08, 0.58)]),
        Tone::Ice,
    );
    lines(
        p,
        &[
            &[(0.62, 0.68), (0.84, 0.74), (0.96, 0.92)],
            &[(0.84, 0.74), (0.9, 0.46), (0.68, 0.38)],
            &[(0.9, 0.46), (1.12, 0.36)],
            &[(0.84, 0.74), (1.1, 0.7), (1.24, 0.72)],
            &[(1.1, 0.7), (0.9, 0.46)],
        ],
        FINE,
        Tone::Deep,
    );
    p.ring(&ball, LINE, Tone::Ink);
    // The mast for the radio.
    lines(
        p,
        &[
            &[(-0.7, 0.86), (-0.62, 1.6), (-0.54, 0.86)],
            &[(-0.68, 1.02), (-0.57, 1.14), (-0.65, 1.3), (-0.6, 1.42)],
        ],
        FINE * 1.2,
        Tone::Ink,
    );
    p.area(&round(q(-0.62, 1.62), 0.05, 12), Tone::Lava);
    // A wind wheel.
    p.line(&up(&[(0.3, 0.86), (0.3, 1.36)]), 0.05, Tone::Ink);
    for (x, y) in [(0.0, 0.34), (-0.3, -0.16), (0.3, -0.16)] {
        let hub = vec2(0.3, -1.36);
        let tip = vec2(x, -y);
        let side = tip.rot90() * 0.13;
        p.shape(
            &[
                (hub + side * 0.4).to_pos2(),
                (hub + tip * 0.4 + side).to_pos2(),
                (hub + tip).to_pos2(),
                (hub - side * 0.4).to_pos2(),
            ],
            Tone::Snow,
            FINE,
        );
    }
    p.area(&round(q(0.3, 1.36), 0.05, 12), Tone::Ink);
}

// The northern lights above the white mountains.
fn aurora(p: &mut Pen) {
    // For each curtain of light: its hem, and how high it is.
    for (points, high) in [
        ([(-0.9, 1.36), (-0.5, 1.2), (-0.1, 1.34), (0.3, 1.56), (0.7, 1.44), (1.16, 1.62)], 0.56),
        ([(-1.3, 0.66), (-0.84, 0.9), (-0.44, 0.74), (0.02, 0.62), (0.5, 0.86), (1.24, 0.92)], 0.74),
    ] {
        let way = curve(&points);
        let rays: Vec<f32> = (0..way.len())
            .map(|i| i as f32)
            .map(|i| high * (0.78 + 0.16 * (i * 0.5).sin() + 0.05 * (i * 1.3).sin()))
            .collect();
        for i in 0..way.len() - 1 {
            let at = |k: usize, t: f32| way[k] + vec2(0.1 * t, -rays[k] * t);
            let strip = |from: f32, to: f32| [at(i, from), at(i + 1, from), at(i + 1, to), at(i, to)];
            p.area(&strip(0.66, 1.0), Tone::Purple);
            p.area(&strip(0.0, 0.7), [Tone::Leaf, Tone::DarkLeaf, Tone::Leaf, Tone::Meadow][i % 4]);
        }
        p.line(&way, LINE, Tone::Meadow);
    }
    p.peak(q(-1.3, 0.0), 1.2, 0.76, 0.999, [Tone::Snow, Tone::Ice]);
    p.peak(q(0.16, 0.0), 1.2, 0.84, 0.999, [Tone::Snow, Tone::Ice]);
    p.peak(q(-0.5, -0.04), 1.1, 0.5, 0.999, [Tone::Snow, Tone::Ice]);
    p.shape(
        &soft(&[
            (-1.5, 0.0),
            (-0.6, 0.06),
            (0.5, 0.04),
            (1.5, 0.0),
            (1.1, -0.24),
            (0.0, -0.3),
            (-1.1, -0.24),
        ]),
        Tone::Snow,
        LINE,
    );
    p.shape(&up(&[(-0.3, -0.16), (0.0, 0.26), (0.3, -0.16)]), Tone::Gold, LINE * 0.8);
    p.area(&up(&[(0.02, 0.2), (0.27, -0.14), (0.1, -0.14)]), Tone::Autumn);
    p.area(&up(&[(-0.08, -0.15), (0.0, 0.08), (0.08, -0.15)]), Tone::Ink);
}
