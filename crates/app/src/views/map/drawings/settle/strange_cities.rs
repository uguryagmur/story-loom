//! Cities that never were, and those that are no more.

use super::city::houses;
use super::pen::Pen;
use super::town_props::*;
use crate::theme::Tone;
use eframe::egui::vec2;

// A city on a rock that floats in the sky.
pub(super) fn floating(p: &mut Pen) {
    for (x, y, s) in [(-0.95, -0.55, 0.9), (0.9, -0.78, 1.0)] {
        puffs(
            p,
            &[(x - 0.2 * s, y, 0.11 * s), (x, y + 0.06, 0.17 * s), (x + 0.2 * s, y, 0.12 * s)],
            Tone::Snow,
            FINE,
        );
    }
    let rock = [
        (-1.15, 0.06),
        (1.15, 0.06),
        (0.86, -0.28),
        (0.62, -0.34),
        (0.42, -0.74),
        (0.2, -0.82),
        (0.02, -1.2),
        (-0.16, -0.84),
        (-0.42, -0.7),
        (-0.56, -0.38),
        (-0.88, -0.28),
    ];
    solid(p, &rock, 0.58, Tone::Rock, LINE);
    for way in [
        [(-0.6, -0.1), (-0.45, -0.3), (-0.4, -0.5)],
        [(0.0, -0.3), (0.06, -0.55), (0.0, -0.8)],
        [(0.5, -0.1), (0.4, -0.3), (0.36, -0.5)],
    ] {
        line(p, &way, FINE, Tone::Ink);
    }
    for (x, h) in [(-0.62, 0.72), (0.62, 0.8), (-0.3, 1.1), (0.34, 1.15)] {
        spire(p, (x, 0.1), (0.22, h), 0.42, [Tone::Snow, Tone::Purple], LINE);
    }
    wall(p, (-0.24, 0.1), (0.48, 0.95), Tone::Snow, LINE);
    dome(p, (0.0, 1.05), (0.3, 0.32), Tone::Gold, LINE);
    flag(p, (0.0, 1.36), 0.3, Tone::Lava);
    arches(p, (-0.1, 0.62), 0.16, 2, (0.09, 0.24), Tone::Ink);
    houses(
        p,
        &[(-1.0, 0.08, 0.36), (0.66, 0.08, 0.36), (-0.52, 0.04, 0.38), (0.2, 0.04, 0.38)],
        [[Tone::Wall, Tone::Purple], [Tone::Wall, Tone::Deep]],
    );
    let grass = soft(&[
        (1.2, 0.1),
        (0.9, -0.06),
        (0.55, 0.0),
        (0.2, -0.1),
        (-0.2, -0.02),
        (-0.6, -0.1),
        (-0.9, -0.02),
        (-1.2, 0.1),
    ]);
    solid(p, &[&[(-1.1, 0.14), (1.1, 0.14)][..], &grass].concat(), 0.66, Tone::Meadow, LINE);
    form(
        p,
        &soft(&[
            (-0.14, 0.12),
            (-0.18, -0.1),
            (-0.2, -0.95),
            (-0.08, -1.02),
            (0.02, -0.92),
            (0.06, -0.1),
            (0.1, 0.12),
        ]),
        Tone::Shallow,
        FINE,
    );
    for x in [-0.1, -0.01] {
        line(p, &[(x, -0.05), (x - 0.01, -0.75)], FINE, Tone::Snow);
    }
}

// An elven city: slim white towers, bows between them, trees at the foot.
pub(super) fn elven(p: &mut Pen) {
    for (x, h, size) in
        [(-0.9, 1.05, 0.2), (0.92, 1.2, 0.2), (-0.45, 1.5, 0.23), (0.5, 1.65, 0.23), (0.02, 1.95, 0.3)]
    {
        let r = size / 2.0;
        let side = [
            (x - r * 1.5, 0.0),
            (x + r * 1.5, 0.0),
            (x + r * 0.9, h * 0.35),
            (x + r, h),
            (x - r, h),
            (x - r * 0.9, h * 0.35),
        ];
        solid(p, &side, 0.62, Tone::Snow, LINE);
        form(
            p,
            &[(x - r, h - 0.06), (x + r, h - 0.06), (x + r * 1.7, h + 0.05), (x - r * 1.7, h + 0.05)],
            Tone::Gold,
            FINE,
        );
        onion(p, (x, h + 0.05), (r * 1.35, size * 2.9), Tone::Leaf, LINE);
        for t in [0.5, 0.74] {
            arch(p, (x - 0.01, h * t), (size * 0.32, size * 0.95), Tone::Ink, 0.0);
        }
    }
    for (a, b, y) in [(-0.82, -0.54, 0.72), (-0.36, -0.1, 1.05), (0.14, 0.4, 1.15), (0.6, 0.84, 0.8)] {
        let (m, w) = ((a + b) / 2.0, b - a);
        let edge = [
            soft(&[(a, y), (m, y + 0.09), (b, y)]),
            soft(&[
                (b, y - 0.26),
                (b - w * 0.2, y - 0.1),
                (m, y - 0.03),
                (a + w * 0.2, y - 0.1),
                (a, y - 0.26),
            ]),
        ];
        form(p, &edge.concat(), Tone::Snow, FINE);
    }
    wall(p, (-0.3, -0.04), (0.62, 0.44), Tone::Snow, LINE);
    arch(p, (0.01, -0.04), (0.28, 0.38), Tone::Gold, LINE);
    for (x, size, color) in [
        (-1.12, 0.72, Tone::Meadow),
        (1.14, 0.75, Tone::Leaf),
        (-0.72, 0.62, Tone::Gold),
        (0.74, 0.62, Tone::Gold),
        (-0.42, 0.46, Tone::Leaf),
        (0.46, 0.46, Tone::Meadow),
    ] {
        p.leafy(on(x, -0.06), size, color);
    }
}

// The gate of the dwarves in their mountain.
pub(super) fn dwarven(p: &mut Pen) {
    p.peak(on(-1.25, 0.0), 1.3, 1.35, 0.3, [Tone::Rock, Tone::DarkRock]);
    p.peak(on(0.1, 0.0), 1.2, 1.2, 0.3, [Tone::Rock, Tone::DarkRock]);
    p.peak(on(-1.0, 0.0), 2.0, 2.0, 0.24, [Tone::Rock, Tone::DarkRock]);
    let front = [
        (-0.62, 0.0),
        (0.62, 0.0),
        (0.62, 0.72),
        (0.4, 0.72),
        (0.4, 0.95),
        (0.2, 1.14),
        (-0.2, 1.14),
        (-0.4, 0.95),
        (-0.4, 0.72),
        (-0.62, 0.72),
    ];
    solid(p, &front, 0.8, Tone::DarkRock, LINE);
    let gate = [(-0.26, 0.0), (0.26, 0.0), (0.26, 0.55), (0.12, 0.78), (-0.12, 0.78), (-0.26, 0.55)];
    form(p, &gate, Tone::Gold, LINE);
    let hall = [(-0.14, 0.0), (0.14, 0.0), (0.14, 0.42), (0.06, 0.58), (-0.06, 0.58), (-0.14, 0.42)];
    fill(p, &hall, Tone::Ink);
    form(p, &[(0.0, 0.85), (0.08, 0.95), (0.0, 1.05), (-0.08, 0.95)], Tone::Gold, FINE);
    for x in [-0.46, 0.46] {
        // A stone dwarf on guard, with beard and axe.
        form(p, &block((x - 0.15, 0.0), (0.3, 0.1)), Tone::Rock, FINE);
        solid(
            p,
            &[(x - 0.13, 0.1), (x + 0.13, 0.1), (x + 0.12, 0.42), (x - 0.12, 0.42)],
            0.6,
            Tone::Rock,
            FINE,
        );
        form(p, &[(x - 0.09, 0.44), (x + 0.09, 0.44), (x, 0.2)], Tone::Wall, FINE);
        form(p, &block((x - 0.09, 0.42), (0.18, 0.1)), Tone::Wall, FINE);
        cone(p, (x, 0.5), (0.24, 0.16), Tone::Iron, FINE);
    }
    for (x, y) in [(-0.62, 0.95), (0.58, 0.95), (-0.2, 1.32), (0.2, 1.32), (-0.78, 0.5), (0.8, 0.5)] {
        arch(p, (x, y), (0.1, 0.16), Tone::Gold, FINE);
    }
    for (y, w) in [(-0.1, 0.85), (-0.2, 1.1)] {
        wall(p, (-w / 2.0, y), (w, 0.1), Tone::Rock, FINE);
    }
    for x in [-0.72, 0.72] {
        line(p, &[(x, -0.2), (x, 0.08)], 0.06, Tone::Ink);
        flame(p, (x, 0.06), 0.24);
    }
}

// A dead city: broken walls, a broken dome, and green over all.
pub(super) fn ruined(p: &mut Pen) {
    let tall = [
        (-1.0, 0.0),
        (-0.58, 0.0),
        (-0.58, 0.95),
        (-0.68, 1.06),
        (-0.72, 1.3),
        (-0.82, 1.22),
        (-0.88, 1.5),
        (-1.0, 1.42),
    ];
    solid(p, &tall, 0.62, Tone::Rock, LINE);
    arches(p, (-0.8, 0.42), 0.0, 1, (0.14, 0.24), Tone::Ink);
    arches(p, (-0.84, 0.88), 0.0, 1, (0.12, 0.22), Tone::Ink);
    // The hall with what is left of its dome.
    let shell = [
        (-0.36, 0.62),
        (0.56, 0.62),
        (0.54, 0.84),
        (0.42, 0.9),
        (0.38, 1.06),
        (0.26, 0.98),
        (0.18, 1.22),
        (0.06, 1.24),
        (-0.14, 1.14),
        (-0.3, 0.9),
    ];
    solid(p, &shell, 0.6, Tone::Autumn, LINE);
    fill(p, &[(0.02, 0.62), (0.4, 0.62), (0.32, 0.84), (0.22, 0.8), (0.14, 1.02), (0.04, 0.88)], Tone::Ink);
    wall(p, (-0.44, 0.0), (1.08, 0.64), Tone::Rock, LINE);
    arches(p, (-0.24, 0.12), 0.34, 3, (0.2, 0.4), Tone::Ink);
    // A wall with empty windows, the sky behind.
    let gable = [
        (0.66, 0.0),
        (1.22, 0.0),
        (1.22, 0.5),
        (1.14, 0.62),
        (1.12, 0.86),
        (0.98, 1.16),
        (0.86, 1.0),
        (0.84, 0.84),
        (0.72, 0.8),
        (0.66, 0.6),
    ];
    solid(p, &gable, 0.78, Tone::Wall, LINE);
    for (x, y) in [(0.8, 0.44), (1.04, 0.44), (0.96, 0.76), (0.92, 0.0)] {
        arch(p, (x, y), (0.13, 0.24), Tone::Ink, 0.0);
    }
    for at in [
        vec![(-1.0, 1.38), (-0.94, 1.0), (-1.0, 0.7), (-0.92, 0.4)],
        vec![(0.56, 0.62), (0.5, 0.42), (0.56, 0.2)],
        vec![(1.14, 0.8), (1.1, 0.5), (1.16, 0.2)],
    ] {
        line(p, &soft(&at), 0.05, Tone::DarkLeaf);
        for (i, (x, y)) in at.iter().enumerate() {
            let side = if i % 2 == 0 { 0.04 } else { -0.04 };
            p.area(&Pen::oval(on(x + side, *y), vec2(0.09, 0.07)), Tone::Leaf);
        }
    }
    p.leafy(on(-0.42, -0.02), 0.72, Tone::Leaf);
    for (x, y, size) in [
        (-0.95, -0.04, 0.15),
        (-0.7, -0.1, 0.1),
        (0.1, -0.06, 0.13),
        (0.6, -0.06, 0.17),
        (0.34, -0.1, 0.08),
        (1.1, -0.06, 0.12),
    ] {
        p.stone(on(x, y), size, Tone::Rock);
    }
    for x in [-1.15, -0.14, 0.84] {
        p.tuft(on(x, -0.12), 0.14, Tone::DarkLeaf);
    }
}
