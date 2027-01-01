//! Sand and salt, and what lies in them.

use super::{canyon_props::*, pen::Art, pen::Pen};
use crate::theme::Tone;
use eframe::egui::{Pos2, vec2};
use std::f32::consts::{PI, TAU};

pub fn desert(n: usize) -> Art {
    let mut p = Pen::new(132, n);
    match n {
        0 => star_dune(&mut p),
        1 => worm(&mut p),
        2 => salt(&mut p),
        3 => cracked(&mut p),
        4 => storm(&mut p),
        5 => camp(&mut p),
        6 => pyramid(&mut p),
        7 => colossus(&mut p),
        8 => caravan(&mut p),
        _ => wadi(&mut p),
    }
    p.done()
}

// A star dune: the winds come from all sides, and its ridges go to all sides.
fn star_dune(p: &mut Pen) {
    let to = |points: &[(f32, f32)]| curve(&[&[(0.05, 1.0)], points].concat());
    let left = to(&[(-0.2, 0.76), (-0.5, 0.56), (-0.86, 0.22), (-1.3, 0.02)]);
    let front = to(&[(-0.02, 0.72), (-0.22, 0.42), (-0.2, 0.1), (-0.46, -0.3)]);
    let valley = vec![q(0.05, 1.0), q(0.24, -0.06)];
    let other = to(&[(0.2, 0.7), (0.38, 0.46), (0.42, 0.14), (0.72, -0.24)]);
    let right = to(&[(0.28, 0.78), (0.6, 0.5), (0.86, 0.2), (1.3, 0.02)]);
    let between = |p: &mut Pen, a: &[Pos2], b: &[Pos2], color: Tone| {
        p.area(&a.iter().chain(b.iter().rev()).copied().collect::<Vec<_>>(), color);
    };
    between(p, &left, &front, Tone::Sand);
    between(p, &front, &valley, Tone::Dune);
    between(p, &valley, &other, Tone::Sand);
    between(p, &other, &right, Tone::Dune);
    for ridge in [&front, &other] {
        p.line(ridge, LINE * 0.7, Tone::Ink);
    }
    let edge: Vec<_> = left.iter().rev().chain(&right[1..]).copied().collect();
    p.line(&edge, LINE, Tone::Ink);
    let foot = up(&[(-1.3, 0.02), (-0.46, -0.3), (0.24, -0.06), (0.72, -0.24), (1.3, 0.02)]);
    p.line(&foot, LINE * 0.7, Tone::Ink);
    for (x, y) in [(-0.8, 0.1), (-0.62, 0.22), (-0.44, 0.34)] {
        p.line(&curve(&[(x - 0.14, y - 0.06), (x, y), (x + 0.14, y - 0.02)]), FINE, Tone::Dune);
    }
    walker(p, q(-0.72, 0.38), 0.24, Tone::Roof);
}

// The great worm comes out of the sand.
fn worm(p: &mut Pen) {
    let way = curve(&[(-0.46, 0.02), (-0.5, 0.5), (-0.38, 1.06), (0.04, 1.36), (0.44, 1.2)]);
    let body = tube(&way, 0.74, 0.6);
    p.under(&body, Tone::Earth);
    let n = way.len();
    // The belly is the side without sun.
    let inner: Vec<_> = body[n..].iter().rev().zip(&way).map(|(a, b)| *b + (*a - *b) * 0.35).collect();
    let other: Vec<_> = body[..n].iter().zip(&way).map(|(a, b)| *b + (*a - *b) * 0.35).collect();
    let (outer, inner) = if body[0].x > body[2 * n - 1].x {
        (body[..n].to_vec(), other)
    } else {
        (body[n..].iter().rev().copied().collect(), inner)
    };
    p.area(&outer.iter().chain(inner.iter().rev()).copied().collect::<Vec<_>>(), Tone::DarkEarth);
    for i in (4..n - 2).step_by(3) {
        let (a, b) = (body[i], body[2 * n - 1 - i]);
        let along = (way[i + 1] - way[i - 1]).normalized() * 0.07;
        p.line(&Pen::smooth(&[a, a + (b - a) * 0.5 - along, b]), FINE, Tone::Ink);
    }
    p.ring(&body, LINE, Tone::Ink);
    // The mouth looks at us, with teeth all around.
    let at = q(0.5, 1.12);
    let on = |a: f32, r: f32| at + vec2(a.cos() * 0.33, a.sin() * 0.4) * r;
    let ring = |r: f32| -> Vec<Pos2> { (0..24).map(|i| on(i as f32 / 24.0 * TAU, r)).collect() };
    p.shape(&ring(1.0), Tone::Skin, LINE);
    p.area(&ring(0.82), Tone::Roof);
    p.area(&ring(0.5), Tone::Ink);
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU;
        p.shape(&[on(a - 0.17, 0.86), on(a + 0.17, 0.86), on(a, 0.46)], Tone::Snow, 0.014);
    }
    for (x, y, r) in [(-0.96, 0.3, 0.07), (0.12, 0.34, 0.06), (0.24, 0.18, 0.05), (-1.08, 0.44, 0.04)] {
        p.shape(&round(q(x, y), r, 10), Tone::Sand, FINE);
    }
    drift(
        p,
        &[(-1.3, -0.14), (-0.9, 0.1), (-0.4, 0.22), (0.2, 0.08), (1.2, -0.14)],
        &[(-0.4, 0.22), (0.2, 0.08), (1.2, -0.14), (-0.1, -0.14)],
        Tone::Sand,
    );
    p.line(&up(&[(-1.3, -0.14), (1.2, -0.14)]), LINE * 0.7, Tone::Ink);
    walker(p, q(0.86, -0.06), 0.24, Tone::Blue);
}

// A salt flat, with the salt in heaps for the carts.
fn salt(p: &mut Pen) {
    let all = cells(vec2(1.2, 0.56), 0.25);
    around(p, &all);
    for c in &all {
        p.area(c, Tone::Ice);
    }
    for c in &all {
        let m = middle(c);
        p.area(&c.iter().map(|a| m + (*a - m) * 0.86).collect::<Vec<_>>(), Tone::Snow);
    }
    for (x, y, s) in [(-0.3, 0.18, 0.5), (0.56, 0.1, 0.56), (-0.62, -0.14, 0.62), (0.16, -0.26, 0.66)] {
        let on = |points: &[(f32, f32)]| set(up(points), q(x, y), s);
        p.area(
            &set(soft(&[(-0.5, 0.0), (0.0, 0.06), (0.8, 0.02), (0.4, -0.1), (-0.2, -0.1)]), q(x, y), s),
            Tone::Sea,
        );
        let heap =
            [(-0.56, 0.0), (-0.28, 0.5), (-0.06, 0.78), (0.08, 0.78), (0.3, 0.46), (0.56, 0.0), (0.0, -0.08)];
        p.under(&on(&heap), Tone::Snow);
        p.area(&on(&[(0.08, 0.78), (0.3, 0.46), (0.56, 0.0), (0.12, -0.06), (0.16, 0.4)]), Tone::Ice);
        p.ring(&on(&heap), LINE * 0.8, Tone::Ink);
    }
    p.line(&up(&[(0.66, -0.3), (0.86, 0.2)]), 0.04, Tone::Wood);
    p.shape(&up(&[(0.56, -0.28), (0.72, -0.34), (0.66, -0.5), (0.54, -0.44)]), Tone::Iron, FINE);
}

// The bed of a dry lake, and the tree that waited for rain.
fn cracked(p: &mut Pen) {
    let all = cells(vec2(1.2, 0.6), 0.27);
    around(p, &all);
    for c in &all {
        p.area(c, Tone::Ink);
    }
    for (i, c) in all.iter().enumerate() {
        let m = middle(c);
        p.area(
            &c.iter().map(|a| m + (*a - m) * 0.84).collect::<Vec<_>>(),
            [Tone::Dune, Tone::Earth, Tone::Dune][i % 3],
        );
    }
    // Trunk and branches, in ink first and then in wood.
    let ways: [(&[(f32, f32)], f32); 6] = [
        (&[(0.02, -0.06), (0.0, 0.3), (-0.08, 0.6)], 0.17),
        (&[(-0.06, 0.52), (-0.3, 0.8), (-0.34, 1.1)], 0.1),
        (&[(-0.24, 0.74), (-0.56, 0.86), (-0.66, 1.02)], 0.06),
        (&[(-0.07, 0.56), (0.08, 0.86), (0.02, 1.24)], 0.1),
        (&[(0.0, 0.34), (0.34, 0.62), (0.44, 0.94)], 0.09),
        (&[(0.32, 0.6), (0.58, 0.66), (0.74, 0.84)], 0.055),
    ];
    for (more, color) in [(0.045, Tone::Ink), (0.0, Tone::Coal)] {
        for (way, w) in ways {
            p.area(&tube(&curve(way), w + more, w * 0.4 + more), color);
        }
    }
    p.shape(
        &up(&[(-0.18, -0.12), (-0.05, 0.08), (0.1, 0.08), (0.26, -0.12), (0.04, -0.06)]),
        Tone::Coal,
        FINE,
    );
}

// A wall of sand rolls on; a rider tries to get away.
fn storm(p: &mut Pen) {
    ground(p, -0.06, vec2(1.55, 0.2), Tone::Sand);
    cloud(
        p,
        &[
            (1.1, 0.3, 0.42),
            (1.06, 0.8, 0.44),
            (0.7, 1.2, 0.4),
            (0.2, 1.24, 0.34),
            (-0.16, 1.04, 0.3),
            (0.5, 0.7, 0.5),
        ],
        Tone::Earth,
    );
    cloud(
        p,
        &[
            (1.2, 0.2, 0.28),
            (0.8, 0.24, 0.36),
            (0.84, 0.66, 0.36),
            (0.44, 0.84, 0.34),
            (0.06, 0.74, 0.3),
            (-0.2, 0.52, 0.24),
            (0.3, 0.34, 0.4),
            (-0.1, 0.2, 0.24),
        ],
        Tone::Dune,
    );
    drift(
        p,
        &[(-0.5, -0.12), (-0.1, 0.1), (0.3, 0.06), (0.8, 0.14), (1.2, 0.08), (1.6, -0.12)],
        &[(0.8, 0.14), (1.2, 0.08), (1.6, -0.12), (0.9, -0.12)],
        Tone::Sand,
    );
    p.line(&up(&[(-0.5, -0.12), (1.6, -0.12)]), LINE * 0.7, Tone::Ink);
    for (x, y, r) in [(0.44, 0.78, 0.2), (0.86, 0.5, 0.18), (0.0, 0.58, 0.15), (0.7, 1.28, 0.18)] {
        let way: Vec<_> = (0..=16)
            .map(|i| i as f32 / 16.0)
            .map(|t| q(x, y) + vec2(-(t * TAU * 1.2).cos(), -(t * TAU * 1.2).sin()) * r * (1.0 - t * 0.75))
            .collect();
        p.line(&way, FINE * 1.3, Tone::DarkEarth);
    }
    camel(p, q(-1.0, -0.02), 0.44, Tone::Roof);
    p.shape(&up(&[(-1.08, 0.42), (-0.9, 0.42), (-0.94, 0.66), (-1.04, 0.66)]), Tone::Blue, FINE * 0.8);
    p.shape(&round(q(-1.0, 0.7), 0.055, 12), Tone::Skin, FINE * 0.8);
    lines(
        p,
        &[
            &[(-0.7, 0.62), (-0.48, 0.66)],
            &[(-0.66, 0.36), (-0.4, 0.36)],
            &[(-0.72, 0.1), (-0.36, 0.1)],
            &[(-0.84, 0.94), (-0.5, 1.0)],
            &[(-0.5, 1.24), (-0.2, 1.36)],
        ],
        FINE * 1.3,
        Tone::Dune,
    );
    for (x, y) in [(-0.62, 0.8), (-0.54, 0.5), (-0.6, 0.22), (-0.36, 1.12), (-0.96, 0.86), (-0.44, 0.84)] {
        p.area(&round(q(x, y), 0.028, 8), Tone::Earth);
    }
}

// The long tent of a tribe below its palms.
fn camp(p: &mut Pen) {
    ground(p, -0.04, vec2(1.45, 0.34), Tone::Sand);
    p.palm(q(-0.96, 0.06), 1.15, -0.1);
    p.palm(q(-0.66, 0.1), 0.9, 0.14);
    let roof =
        [(-0.86, 0.14), (-0.6, 0.5), (-0.34, 0.42), (-0.04, 0.68), (0.26, 0.44), (0.5, 0.54), (0.84, 0.14)];
    p.area(&up(&[(-0.7, 0.0), (-0.66, 0.4), (0.62, 0.4), (0.68, 0.0)]), Tone::Ink);
    p.under(&up(&roof), Tone::Wall);
    // Stripes from the ridge to the hem.
    for (a, b, c, d, color) in [
        ((-0.6, 0.5), (-0.47, 0.46), (-0.4, 0.14), (-0.62, 0.14), Tone::Roof),
        ((-0.19, 0.55), (-0.04, 0.68), (-0.02, 0.14), (-0.22, 0.14), Tone::Roof),
        ((0.12, 0.55), (0.26, 0.44), (0.38, 0.14), (0.18, 0.14), Tone::Roof),
        ((0.5, 0.54), (0.62, 0.4), (0.74, 0.25), (0.6, 0.14), Tone::Roof),
    ] {
        p.area(&up(&[a, b, c, d]), color);
    }
    p.ring(&up(&roof), LINE, Tone::Ink);
    for (x, w) in [(-0.72, 0.3), (0.34, 0.36)] {
        p.shape(&Pen::block(x, -0.15, w, 0.17), Tone::Dune, FINE);
    }
    for (x, top, foot) in [(-0.86, 0.14, -1.06), (0.84, 0.14, 1.0)] {
        p.line(&up(&[(x, top), (foot, -0.06)]), FINE, Tone::Ink);
    }
    for x in [-0.22, 0.14] {
        p.line(&up(&[(x, 0.14), (x, -0.02)]), 0.035, Tone::Wood);
    }
    camel(p, q(1.16, -0.14), 0.54, Tone::Purple);
    for (a, b) in [(-0.14, 0.14), (0.14, -0.14)] {
        p.line(&up(&[(a - 0.1, -0.2), (b - 0.1, -0.12)]), 0.05, Tone::Wood);
    }
    flame(p, q(-0.1, -0.15), 0.24);
    walker(p, q(-0.48, -0.16), 0.32, Tone::Blue);
}

// An old pyramid; the sand has already taken half of it.
fn pyramid(p: &mut Pen) {
    let (top, left, right, corner) = ((-0.06, 1.3), (-1.16, 0.0), (1.2, 0.0), (0.3, -0.06));
    p.under(&up(&[left, top, right, corner]), Tone::Earth);
    p.area(&up(&[top, right, corner]), Tone::DarkEarth);
    let on = |a: (f32, f32), b: (f32, f32), t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    for i in 1..8 {
        let t = i as f32 / 8.0;
        let (a, b, c) = (on(top, left, t), on(top, corner, t), on(top, right, t));
        p.line(&up(&[a, b, c]), FINE * 0.8, Tone::Ink);
        for k in 0..i {
            let s = (k as f32 + if i % 2 == 0 { 0.3 } else { 0.7 }) / i as f32;
            let from = on(a, b, s);
            p.line(&up(&[from, (from.0 + 0.01, from.1 + 0.15)]), FINE * 0.6, Tone::Ink);
        }
    }
    p.ring(&up(&[left, top, right, corner]), LINE, Tone::Ink);
    p.line(&up(&[top, corner]), FINE, Tone::Ink);
    // The top has lost some of its stones.
    p.shape(&up(&[(-0.36, 0.3), (-0.3, 0.62), (-0.04, 0.6), (0.02, 0.27)]), Tone::Rock, LINE * 0.7);
    p.area(&up(&[(-0.26, 0.3), (-0.22, 0.52), (-0.1, 0.51), (-0.07, 0.28)]), Tone::Ink);
    drift(
        p,
        &[(0.02, -0.1), (0.3, 0.2), (0.56, 0.56), (0.74, 0.6), (1.0, 0.3), (1.5, -0.1)],
        &[(0.56, 0.56), (0.74, 0.6), (1.0, 0.3), (1.5, -0.1), (0.72, -0.1), (0.66, 0.3)],
        Tone::Sand,
    );
    drift(
        p,
        &[(-1.5, -0.1), (-1.1, 0.14), (-0.76, 0.34), (-0.5, 0.2), (-0.1, 0.14), (0.5, -0.1)],
        &[(-0.76, 0.34), (-0.5, 0.2), (-0.1, 0.14), (0.5, -0.1), (-0.5, -0.1)],
        Tone::Sand,
    );
    p.line(&up(&[(-1.5, -0.1), (1.5, -0.1)]), LINE * 0.7, Tone::Ink);
}

// The stone head of a forgotten king, and his hand.
fn colossus(p: &mut Pen) {
    // The cloth on his head.
    let cloth = [
        (-0.84, 0.0),
        (-0.72, 0.5),
        (-0.56, 0.98),
        (-0.3, 1.24),
        (0.06, 1.32),
        (0.42, 1.2),
        (0.64, 0.9),
        (0.72, 0.42),
        (0.8, 0.0),
    ];
    let edge = up(&cloth);
    p.under(&edge, Tone::Rock);
    p.area(
        &up(&[(0.36, 0.0), (0.42, 0.8), (0.24, 1.26), (0.42, 1.2), (0.64, 0.9), (0.72, 0.42), (0.8, 0.0)]),
        Tone::DarkRock,
    );
    for i in 0..5 {
        let y = 0.14 + i as f32 * 0.17;
        lines(
            p,
            &[&[(-0.78 + y * 0.18, y), (-0.44, y + 0.07)], &[(0.46, y + 0.07), (0.78 - y * 0.16, y)]],
            FINE,
            Tone::Ink,
        );
    }
    p.ring(&edge, LINE, Tone::Ink);
    let face = soft(&[
        (-0.44, 0.1),
        (-0.48, 0.56),
        (-0.42, 0.94),
        (0.0, 1.0),
        (0.46, 0.92),
        (0.5, 0.54),
        (0.44, 0.08),
        (0.0, -0.1),
    ]);
    p.under(&face, Tone::Rock);
    p.area(
        &soft(&[(0.2, 0.96), (0.46, 0.91), (0.49, 0.54), (0.43, 0.09), (0.2, 0.0), (0.3, 0.4)]),
        Tone::DarkRock,
    );
    p.ring(&face, LINE * 0.8, Tone::Ink);
    p.shape(
        &up(&[(-0.5, 0.92), (-0.46, 1.06), (0.04, 1.12), (0.5, 1.04), (0.52, 0.9), (0.04, 0.98)]),
        Tone::Gold,
        FINE,
    );
    for x in [-0.2, 0.24] {
        p.shape(&soft(&[(x - 0.13, 0.66), (x, 0.73), (x + 0.13, 0.67), (x, 0.61)]), Tone::Wall, FINE);
        p.area(&round(q(x, 0.67), 0.04, 10), Tone::Ink);
        p.line(&curve(&[(x - 0.15, 0.78), (x, 0.84), (x + 0.15, 0.79)]), LINE, Tone::Ink);
    }
    p.shape(&up(&[(-0.02, 0.72), (-0.1, 0.42), (0.02, 0.37), (0.14, 0.42), (0.07, 0.72)]), Tone::Rock, FINE);
    p.line(&curve(&[(-0.17, 0.25), (0.02, 0.22), (0.2, 0.26)]), LINE, Tone::Ink);
    lines(p, &[&[(-0.3, 1.22), (-0.2, 1.06), (-0.32, 0.9), (-0.26, 0.78)]], FINE, Tone::Ink);
    // Fingers that come out of the sand.
    for (x, high, lean) in [(1.06, 0.4, -0.04), (1.22, 0.52, -0.02), (1.38, 0.5, 0.02), (1.53, 0.36, 0.06)] {
        let finger = curve(&[(x, -0.1), (x + lean, high * 0.6), (x + lean * 2.0 - 0.04, high)]);
        p.line(&finger, 0.17, Tone::Ink);
        p.area(&round(finger[finger.len() - 1], 0.085, 14), Tone::Ink);
        p.line(&finger, 0.1, Tone::Rock);
        p.area(&round(finger[finger.len() - 1], 0.05, 14), Tone::Rock);
    }
    drift(
        p,
        &[
            (-1.3, -0.16),
            (-0.8, 0.14),
            (-0.4, 0.16),
            (0.0, 0.02),
            (0.5, 0.1),
            (1.0, 0.04),
            (1.3, 0.12),
            (1.9, -0.16),
        ],
        &[(-0.4, 0.16), (0.0, 0.02), (0.5, 0.1), (0.3, -0.16), (-0.3, -0.16)],
        Tone::Sand,
    );
    p.line(&up(&[(-1.3, -0.16), (1.9, -0.16)]), LINE * 0.7, Tone::Ink);
}

// A caravan on its way over the dunes.
fn caravan(p: &mut Pen) {
    let way = curve(&[
        (-1.9, -0.34),
        (-1.3, 0.0),
        (-0.6, 0.1),
        (0.1, 0.06),
        (0.8, 0.14),
        (1.4, 0.06),
        (1.9, -0.34),
    ]);
    p.area(&way, Tone::Sand);
    p.area(&curve(&[(0.8, 0.14), (1.4, 0.06), (1.9, -0.34)]), Tone::Dune);
    p.ring(&way, LINE, Tone::Ink);
    for (x, y) in [(-1.2, -0.18), (-0.5, -0.14), (0.2, -0.2), (-0.1, -0.06)] {
        p.line(&curve(&[(x - 0.2, y - 0.03), (x, y + 0.03), (x + 0.2, y - 0.03)]), FINE, Tone::Dune);
    }
    for (x, y, color) in [(1.1, 0.06, Tone::Gold), (0.2, 0.03, Tone::Blue), (-0.7, 0.04, Tone::Roof)] {
        camel(p, q(x, y), 0.68, color);
    }
    for (a, b) in [(0.44, 0.58), (-0.46, -0.32)] {
        p.line(&curve(&[(a, 0.66), ((a + b) / 2.0, 0.5), (b, 0.62)]), FINE, Tone::Ink);
    }
    p.line(&curve(&[(-1.34, 0.74), (-1.44, 0.48), (-1.54, 0.42)]), FINE, Tone::Ink);
    walker(p, q(-1.6, -0.14), 0.62, Tone::Purple);
}

/// An acacia: bare trunk, flat crown.
fn acacia(p: &mut Pen, at: Pos2, size: f32) {
    for way in [[(0.0, 0.0), (0.02, 0.4), (-0.26, 0.74)], [(0.0, 0.0), (0.03, 0.42), (0.28, 0.74)]] {
        p.line(&set(curve(&way), at, size), size * 0.11, Tone::Ink);
        p.line(&set(curve(&way), at, size), size * 0.06, Tone::Wood);
    }
    let crown = soft(&[
        (-0.66, 0.68),
        (-0.44, 0.86),
        (-0.1, 0.98),
        (0.3, 0.94),
        (0.66, 0.72),
        (0.3, 0.68),
        (-0.2, 0.7),
    ]);
    p.under(&set(crown.clone(), at, size), Tone::Leaf);
    p.area(
        &set(
            soft(&[(0.14, 0.94), (0.3, 0.93), (0.64, 0.72), (0.3, 0.69), (-0.2, 0.71), (0.16, 0.8)]),
            at,
            size,
        ),
        Tone::DarkLeaf,
    );
    p.ring(&set(crown, at, size), size * 0.04, Tone::Ink);
}
// A wadi: a river bed that has water for some days of the year only.
fn wadi(p: &mut Pen) {
    ground(p, 0.0, vec2(1.35, 0.78), Tone::Sand);
    let bed = curve(&[
        (-0.3, 0.7),
        (0.06, 0.56),
        (0.26, 0.32),
        (0.08, 0.08),
        (-0.2, -0.16),
        (-0.16, -0.48),
        (0.16, -0.8),
    ]);
    let low: Vec<_> = bed.iter().map(|a| *a + vec2(0.0, 0.06)).collect();
    let banks = tube(&bed, 0.14, 0.54);
    p.area(&banks, Tone::DarkEarth);
    p.area(&tube(&low, 0.08, 0.38), Tone::Dune);
    // Open at both ends: the river comes from far and goes on.
    for bank in banks.chunks(bed.len()) {
        p.line(bank, LINE, Tone::Ink);
    }
    for (x, y, r) in [(-0.17, -0.24, 0.13), (0.18, 0.18, 0.08)] {
        p.shape(
            &soft(&[(x - r, y), (x, y + r * 0.5), (x + r, y + 0.02), (x, y - r * 0.45)]),
            Tone::Sea,
            FINE,
        );
    }
    for (x, y, s) in [(0.06, -0.5, 0.08), (-0.2, -0.42, 0.06), (0.16, -0.66, 0.06), (0.0, -0.04, 0.05)] {
        p.stone(q(x, y), s, Tone::Rock);
    }
    for (x, y, s) in [(-0.68, 0.2, 0.62), (0.82, 0.14, 0.72), (-0.86, -0.3, 0.56), (0.66, -0.38, 0.46)] {
        acacia(p, q(x, y), s);
    }
    for i in 0..3 {
        let a = i as f32 * PI * 0.7;
        p.tuft(q(0.56 * a.cos() + 0.3, 0.3 * a.sin() - 0.24), 0.12, Tone::Marsh);
    }
}
