//! Caves with somebody or something in them.

use super::{canyon_props::*, pen::Pen};
use crate::theme::Tone;
use eframe::egui::{Pos2, vec2};
use std::f32::consts::TAU;

// Only who knows the word sees this door in the rock.
pub(super) fn hidden_door(p: &mut Pen) {
    let edge = [
        (-1.0, 0.0),
        (-1.04, 0.5),
        (-0.82, 1.0),
        (-0.7, 1.5),
        (-0.3, 1.72),
        (0.16, 1.66),
        (0.6, 1.44),
        (0.78, 0.94),
        (1.02, 0.5),
        (1.04, 0.0),
    ];
    rock(
        p,
        &edge,
        &[
            (0.7, 0.0),
            (0.66, 0.6),
            (0.4, 1.1),
            (0.16, 1.66),
            (0.6, 1.44),
            (0.78, 0.94),
            (1.02, 0.5),
            (1.04, 0.0),
        ],
        Tone::DarkRock,
    );
    p.area(&arch(-0.08, 0.0, 1.06, 1.34), Tone::Coal);
    p.line(&arch(-0.08, 0.0, 0.92, 1.25), 0.07, Tone::Gold);
    p.shape(&arch(-0.08, 0.0, 0.7, 1.1), Tone::Iron, FINE);
    p.line(&up(&[(-0.08, 0.0), (-0.08, 1.08)]), LINE * 0.8, Tone::Gold);
    // A star above a tree with two branches, half on each wing of the door.
    let star: Vec<_> = (0..16)
        .map(|i| {
            (i as f32 / 16.0 * TAU, if i % 2 == 0 { if i % 4 == 0 { 0.17 } else { 0.12 } } else { 0.05 })
        })
        .map(|(a, r)| q(-0.08, 0.8) + vec2(a.sin(), -a.cos()) * r)
        .collect();
    p.area(&star, Tone::Gold);
    for s in [-1.0, 1.0] {
        p.line(
            &curve(&[(-0.08, 0.3), (-0.08 + s * 0.14, 0.42), (-0.08 + s * 0.22, 0.6)]),
            FINE * 1.3,
            Tone::Gold,
        );
        p.line(
            &curve(&[(-0.08, 0.16), (-0.08 + s * 0.16, 0.24), (-0.08 + s * 0.26, 0.38)]),
            FINE * 1.3,
            Tone::Gold,
        );
    }
    // Ivy hangs from above, and hides the rest.
    for (x, top, long) in [(-0.62, 1.5, 0.7), (-0.5, 1.56, 0.42), (0.44, 1.44, 0.62), (0.58, 1.36, 0.8)] {
        p.line(
            &curve(&[(x, top), (x + 0.04, top - long * 0.5), (x - 0.02, top - long)]),
            FINE * 1.3,
            Tone::Pine,
        );
        for k in 0..5 {
            let y = top - long * (k as f32 + 0.5) / 5.0;
            let s = if k % 2 == 0 { 0.05 } else { -0.05 };
            p.area(&round(q(x + s, y), 0.06, 8), if k % 2 == 0 { Tone::DarkLeaf } else { Tone::Leaf });
        }
    }
    p.shape(&Pen::block(-0.66, -0.06, 1.16, 0.12), Tone::Rock, LINE * 0.8);
    p.tuft(q(-0.86, -0.02), 0.24, Tone::DarkLeaf);
    p.tuft(q(0.86, -0.02), 0.22, Tone::DarkLeaf);
    walker(p, q(0.34, -0.1), 0.5, Tone::Blue);
}

// The den of a bear between the roots of an old tree.
pub(super) fn den(p: &mut Pen) {
    // The stump, its roots, and the earth that they hold.
    let hill = soft(&[
        (-1.2, -0.04),
        (-1.0, 0.44),
        (-0.56, 0.84),
        (0.0, 0.98),
        (0.56, 0.84),
        (1.0, 0.42),
        (1.2, -0.04),
        (0.0, -0.08),
    ]);
    p.under(&hill, Tone::Leaf);
    p.area(
        &soft(&[(0.3, 0.9), (0.56, 0.82), (0.98, 0.42), (1.16, -0.02), (0.72, -0.04), (0.7, 0.44)]),
        Tone::DarkLeaf,
    );
    p.ring(&hill, LINE, Tone::Ink);
    let trunk = up(&[
        (-0.3, 0.86),
        (-0.2, 1.12),
        (-0.24, 1.66),
        (-0.1, 1.56),
        (0.02, 1.72),
        (0.12, 1.58),
        (0.24, 1.64),
        (0.2, 1.12),
        (0.32, 0.86),
    ]);
    p.shape(
        &soft(&[
            (-0.66, 0.0),
            (-0.62, 0.48),
            (-0.34, 0.82),
            (0.0, 0.9),
            (0.38, 0.8),
            (0.64, 0.48),
            (0.68, 0.0),
            (0.0, -0.06),
        ]),
        Tone::DarkEarth,
        LINE * 0.8,
    );
    p.area(
        &soft(&[
            (-0.5, 0.0),
            (-0.48, 0.4),
            (-0.26, 0.66),
            (0.0, 0.72),
            (0.28, 0.64),
            (0.5, 0.4),
            (0.52, 0.0),
            (0.0, -0.04),
        ]),
        Tone::Ink,
    );
    let roots: [&[(f32, f32)]; 4] = [
        &[(-0.18, 0.96), (-0.5, 0.72), (-0.64, 0.4), (-0.82, 0.02)],
        &[(0.18, 0.96), (0.52, 0.7), (0.66, 0.36), (0.86, 0.0)],
        &[(-0.1, 0.9), (-0.3, 0.68), (-0.4, 0.44)],
        &[(0.1, 0.9), (0.28, 0.72), (0.42, 0.5)],
    ];
    for (more, color) in [(0.05, Tone::Ink), (0.0, Tone::Wood)] {
        for way in roots {
            p.area(&tube(&curve(way), 0.15 + more, 0.05 + more), color);
        }
    }
    p.under(&trunk, Tone::Wood);
    p.area(
        &up(&[(0.06, 0.88), (0.06, 1.66), (0.12, 1.58), (0.24, 1.64), (0.2, 1.12), (0.32, 0.86)]),
        Tone::DarkEarth,
    );
    p.ring(&trunk, LINE, Tone::Ink);
    lines(p, &[&[(-0.12, 1.42), (-0.1, 1.04)], &[(0.0, 1.5), (-0.01, 1.2)]], FINE, Tone::Ink);
    let branch = curve(&[(0.18, 1.3), (0.4, 1.4), (0.52, 1.6)]);
    p.area(&tube(&branch, 0.13, 0.07), Tone::Ink);
    p.area(&tube(&branch, 0.08, 0.03), Tone::Wood);
    // He looks out.
    for x in [-0.21, 0.21] {
        p.shape(&round(q(x, 0.47), 0.1, 14), Tone::Earth, FINE);
        p.area(&round(q(x, 0.46), 0.05, 10), Tone::DarkEarth);
    }
    p.shape(
        &soft(&[
            (-0.34, 0.0),
            (-0.32, 0.26),
            (-0.2, 0.47),
            (0.0, 0.53),
            (0.2, 0.47),
            (0.32, 0.26),
            (0.34, 0.0),
            (0.0, -0.06),
        ]),
        Tone::Earth,
        LINE * 0.8,
    );
    p.shape(&Pen::oval(q(0.0, 0.17), vec2(0.16, 0.13)), Tone::Sand, FINE);
    p.area(&Pen::oval(q(0.0, 0.23), vec2(0.07, 0.05)), Tone::Ink);
    p.line(&up(&[(0.0, 0.2), (0.0, 0.11)]), FINE, Tone::Ink);
    for x in [-0.14, 0.14] {
        p.area(&round(q(x, 0.36), 0.035, 10), Tone::Ink);
    }
    for x in [-0.24, 0.24] {
        p.shape(&Pen::oval(q(x, -0.03), vec2(0.15, 0.09)), Tone::Earth, FINE * 1.2);
        for k in [-0.07, 0.0, 0.07] {
            p.line(&up(&[(x + k, -0.06), (x + k, -0.13)]), FINE, Tone::Snow);
        }
    }
    p.stone(q(-0.96, 0.0), 0.16, Tone::Rock);
    p.tuft(q(1.0, -0.04), 0.22, Tone::DarkLeaf);
}

// An old mine: beams, rails and a cart with ore.
pub(super) fn mine(p: &mut Pen) {
    let edge = [
        (-1.16, 0.0),
        (-1.06, 0.44),
        (-0.84, 0.66),
        (-0.74, 1.1),
        (-0.34, 1.26),
        (-0.04, 1.54),
        (0.3, 1.3),
        (0.66, 1.18),
        (0.82, 0.74),
        (1.06, 0.5),
        (1.18, 0.0),
    ];
    rock(
        p,
        &edge,
        &[
            (0.72, 0.0),
            (0.74, 0.6),
            (0.4, 0.98),
            (0.3, 1.3),
            (0.66, 1.18),
            (0.82, 0.74),
            (1.06, 0.5),
            (1.18, 0.0),
        ],
        Tone::Earth,
    );
    p.area(&up(&[(-0.52, 0.0), (-0.44, 0.9), (0.44, 0.9), (0.52, 0.0)]), Tone::Ink);
    // Rails out of the dark towards us.
    p.area(&up(&[(-0.18, 0.24), (0.14, 0.24), (0.46, -0.34), (-0.5, -0.34)]), Tone::Dune);
    for (y, w) in [(0.16, 0.22), (0.05, 0.29), (-0.09, 0.37), (-0.26, 0.47)] {
        p.line(&up(&[(-w - 0.02, y), (w - 0.02, y)]), 0.055, Tone::Wood);
    }
    for s in [-1.0, 1.0] {
        p.line(&up(&[(s * 0.1 - 0.02, 0.24), (s * 0.34 - 0.02, -0.34)]), 0.045, Tone::Ink);
    }
    for x in [-0.56, 0.44] {
        p.shape(&Pen::block(x, -0.96, 0.13, 0.98), Tone::Wood, LINE * 0.8);
    }
    p.shape(&Pen::block(-0.74, -1.1, 1.5, 0.17), Tone::Wood, LINE * 0.8);
    lines(p, &[&[(-0.6, 1.02), (-0.2, 1.03)], &[(0.06, 0.99), (0.5, 1.0)]], FINE, Tone::Ink);
    // A lamp hangs from the beam.
    p.line(&up(&[(0.24, 0.94), (0.24, 0.8)]), FINE, Tone::Dune);
    p.shape(&Pen::block(0.17, -0.8, 0.14, 0.18), Tone::Gold, FINE);
    // The cart.
    let heap = soft(&[(-0.4, 0.34), (-0.26, 0.54), (-0.02, 0.62), (0.2, 0.52), (0.34, 0.34), (0.0, 0.28)]);
    p.shape(&heap, Tone::Coal, LINE * 0.7);
    for (x, y) in [(-0.2, 0.46), (0.02, 0.53), (0.16, 0.43), (-0.06, 0.42)] {
        p.shape(&round(q(x, y), 0.05, 6), Tone::Gold, FINE * 0.7);
    }
    let cart = up(&[(-0.5, 0.38), (0.44, 0.38), (0.34, -0.06), (-0.4, -0.06)]);
    p.under(&cart, Tone::Iron);
    p.area(&up(&[(0.18, 0.38), (0.44, 0.38), (0.34, -0.06), (0.14, -0.06)]), Tone::Coal);
    p.ring(&cart, LINE, Tone::Ink);
    p.line(&up(&[(-0.47, 0.26), (0.41, 0.26)]), FINE, Tone::Ink);
    for x in [-0.28, 0.22] {
        p.shape(&round(q(x, -0.1), 0.12, 18), Tone::Coal, LINE * 0.8);
        p.area(&round(q(x, -0.1), 0.035, 8), Tone::Rock);
    }
    lines(
        p,
        &[&[(-0.88, 0.5), (-0.84, 0.24)], &[(-0.2, 1.3), (-0.12, 1.18)], &[(0.88, 0.44), (0.92, 0.2)]],
        FINE,
        Tone::Ink,
    );
    p.stone(q(0.86, -0.06), 0.15, Tone::Earth);
    p.stone(q(-0.84, -0.06), 0.18, Tone::Earth);
}

/// A hand of an early human on the wall.
pub(super) fn hand(p: &mut Pen, at: Pos2, size: f32, color: Tone) {
    p.area(&Pen::oval(at, vec2(0.3, 0.34) * size), color);
    for (x, y) in [(-0.62, 0.3), (-0.3, 0.86), (-0.06, 0.96), (0.18, 0.88), (0.42, 0.66)] {
        p.line(&[at, at + vec2(x, -y) * size], size * 0.17, color);
    }
}

// A wall with the pictures of the first hunters.
pub(super) fn painted(p: &mut Pen) {
    let edge = [
        (-1.24, 0.0),
        (-1.2, 0.6),
        (-1.06, 1.0),
        (-0.6, 1.24),
        (0.0, 1.2),
        (0.6, 1.3),
        (1.06, 1.06),
        (1.16, 0.56),
        (1.26, 0.0),
    ];
    rock(
        p,
        &edge,
        &[(1.0, 0.0), (0.98, 0.6), (0.84, 1.18), (1.06, 1.06), (1.16, 0.56), (1.26, 0.0)],
        Tone::Sand,
    );
    // The bison.
    let bison = soft(&[
        (-0.86, 0.5),
        (-0.82, 0.68),
        (-0.64, 0.84),
        (-0.44, 0.98),
        (-0.2, 0.9),
        (0.06, 0.8),
        (0.26, 0.78),
        (0.32, 0.6),
        (0.28, 0.44),
        (0.08, 0.42),
        (-0.2, 0.42),
        (-0.42, 0.4),
        (-0.6, 0.5),
        (-0.74, 0.4),
    ]);
    for (x, to) in [(-0.46, -0.52), (-0.32, -0.28), (0.12, 0.06), (0.24, 0.3)] {
        p.line(&up(&[(x, 0.5), (to, 0.22)]), 0.06, Tone::Ink);
    }
    p.shape(&bison, Tone::Roof, LINE);
    p.area(
        &soft(&[(-0.8, 0.52), (-0.64, 0.8), (-0.44, 0.94), (-0.4, 0.66), (-0.56, 0.52), (-0.74, 0.42)]),
        Tone::DarkEarth,
    );
    p.line(&curve(&[(-0.74, 0.74), (-0.88, 0.82), (-0.84, 0.96)]), 0.04, Tone::Ink);
    p.line(&curve(&[(-0.62, 0.82), (-0.72, 0.94), (-0.64, 1.04)]), 0.04, Tone::Ink);
    p.area(&round(q(-0.7, 0.62), 0.028, 8), Tone::Sand);
    p.line(&curve(&[(0.28, 0.72), (0.42, 0.66), (0.44, 0.46)]), 0.035, Tone::Ink);
    // The hunters with their spears.
    for (x, y) in [(0.62, 0.34), (0.84, 0.46)] {
        for way in [
            [(0.0, 0.3), (0.02, 0.12), (-0.09, 0.0)],
            [(0.0, 0.3), (0.02, 0.12), (0.1, 0.0)],
            [(-0.16, 0.26), (0.0, 0.24), (0.12, 0.16)],
        ] {
            p.line(&set(up(&way), q(x, y), 1.0), 0.04, Tone::Ink);
        }
        p.area(&round(q(x, y + 0.35), 0.05, 10), Tone::Ink);
        p.line(&up(&[(x - 0.28, y + 0.32), (x + 0.1, y + 0.22)]), FINE, Tone::Ink);
    }
    hand(p, q(0.26, 1.0), 0.18, Tone::Lava);
    hand(p, q(0.56, 1.0), 0.17, Tone::Roof);
    hand(p, q(-0.98, 0.34), 0.17, Tone::Lava);
    // A fire before it.
    for (a, b) in [(-0.2, 0.2), (0.2, -0.2)] {
        p.line(&up(&[(a, -0.12), (b, 0.0)]), 0.07, Tone::Wood);
    }
    flame(p, q(0.0, -0.06), 0.34);
    p.stone(q(-0.3, -0.08), 0.1, Tone::Rock);
    p.stone(q(0.32, -0.08), 0.1, Tone::Rock);
}
