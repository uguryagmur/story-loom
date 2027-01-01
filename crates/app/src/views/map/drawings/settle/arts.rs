//! Houses of the arts and of learning.

use super::pen::Pen;
use super::town_props::*;
use crate::theme::Tone;
use eframe::egui::{Vec2, vec2};
use std::f32::consts::PI;

// A theatre: the stage between red curtains, the two masks above.
pub(super) fn theatre(p: &mut Pen) {
    wall(p, (-1.1, 0.0), (2.2, 1.4), Tone::Wall, LINE);
    form(p, &block((-0.82, 0.24), (1.64, 0.96)), Tone::Deep, LINE);
    // The scene: a painted hill, a castle and the sun.
    p.area(&Pen::oval(on(0.34, 0.9), Vec2::splat(0.11)), Tone::Gold);
    form(p, &soft(&[(-0.6, 0.26), (-0.2, 0.52), (0.2, 0.42), (0.6, 0.26)]), Tone::Leaf, FINE);
    keep(p, (-0.18, 0.46), (0.2, 0.3), Tone::Wall, FINE);
    for s in [-1.0, 1.0] {
        let edge =
            soft(&[(s * 0.14, 1.18), (s * 0.36, 0.9), (s * 0.56, 0.66), (s * 0.52, 0.45), (s * 0.5, 0.25)]);
        form(p, &[&edge[..], &[(s * 0.82, 0.25), (s * 0.82, 1.18)]].concat(), Tone::Roof, LINE);
        for x in [0.6, 0.7] {
            line(
                p,
                &soft(&[(s * (x - 0.16), 1.16), (s * x, 0.8), (s * (x + 0.02), 0.28)]),
                FINE,
                Tone::DarkEarth,
            );
        }
        line(p, &[(s * 0.5, 0.58), (s * 0.82, 0.64)], 0.055, Tone::Gold);
        wall(p, (s * 0.96 - 0.1, 0.0), (0.2, 1.4), Tone::Gold, LINE);
    }
    for i in 0..5 {
        let x = -0.656 + i as f32 * 0.328;
        let arc = (0..=8).map(|k| k as f32 / 8.0 * PI).map(|a| (x + a.cos() * 0.164, 1.12 - a.sin() * 0.11));
        form(
            p,
            &[(x - 0.164, 1.24), (x + 0.164, 1.24)].into_iter().chain(arc).collect::<Vec<_>>(),
            Tone::Roof,
            FINE,
        );
    }
    wall(p, (-1.2, 1.38), (2.4, 0.13), Tone::Gold, LINE);
    cone(p, (0.0, 1.51), (2.3, 0.62), Tone::Wall, LINE);
    for (x, s, color) in [(-0.17, 1.0, Tone::Snow), (0.17, -1.0, Tone::Gold)] {
        let y = 1.73;
        let face = soft(&[
            (x - 0.14, y + 0.12),
            (x, y + 0.09),
            (x + 0.14, y + 0.12),
            (x + 0.12, y - 0.06),
            (x, y - 0.17),
            (x - 0.12, y - 0.06),
            (x - 0.14, y + 0.12),
        ]);
        form(p, &face, color, FINE);
        for a in [-0.055, 0.055] {
            p.area(&Pen::oval(on(x + a, y + 0.03), vec2(0.025, 0.02)), Tone::Ink);
        }
        line(
            p,
            &soft(&[
                (x - 0.06, y - 0.07 + s * 0.02),
                (x, y - 0.07 - s * 0.02),
                (x + 0.06, y - 0.07 + s * 0.02),
            ]),
            FINE,
            Tone::Ink,
        );
    }
    wall(p, (-1.2, -0.06), (2.4, 0.3), Tone::Wood, LINE);
    for x in [-0.8, -0.4, 0.0, 0.4, 0.8] {
        dome(p, (x, 0.22), (0.07, 0.08), Tone::Gold, FINE);
    }
    person(p, (0.1, 0.25), 0.46, Tone::Purple);
}

// A great amphitheatre, one side of it broken.
pub(super) fn amphitheatre(p: &mut Pen) {
    // The far side of the ring with its seats, seen over the broken edge.
    let far = (0..=16).map(|i| PI - i as f32 / 16.0 * 2.6).map(|a| (a.cos() * 1.2, 1.2 + a.sin() * 0.32));
    let broken = [(1.02, 1.2), (1.1, 1.16), (1.12, 1.0), (1.2, 0.96), (1.2, 0.5), (-1.2, 0.5)];
    form(p, &far.chain(broken).collect::<Vec<_>>(), Tone::Dune, LINE);
    for (r, y, color) in [(0.94, 1.14, Tone::Earth), (0.74, 1.08, Tone::Dune), (0.54, 1.03, Tone::Sand)] {
        p.shape(&Pen::oval(on(0.0, y), vec2(1.1 * r, 0.3 * r)), color, FINE);
    }
    let low = |y: f32| move |x: f32| (x, y - 0.22 * (1.0 - (x / 1.2).powi(2)).max(0.0).sqrt());
    let row = |from: f32, to: f32| (0..=12).map(move |i| from + (to - from) * i as f32 / 12.0);
    let floors = [(0.14, 1.2, 1.2), (0.5, 1.2, 1.2), (0.86, 1.2, 0.35)];
    for (i, (y, left, right)) in floors.into_iter().enumerate() {
        let foot = row(-left, right).map(low(y));
        let top = row(right, -left).map(low(y + 0.36));
        let gap = [(0.72, 0.69), (0.66, 0.8), (0.52, 0.82), (0.48, 0.94)];
        let gap = gap.into_iter().filter(|_| i == 2);
        let edge: Vec<_> = foot.chain(gap).chain(top).collect();
        solid(p, &edge, if i == 2 { 1.1 } else { 0.72 }, Tone::Sand, LINE);
        for k in 0..11 {
            let a = (k as f32 - 5.0) / 5.5 * 1.35;
            let x = a.sin() * 1.2;
            if x < right - 0.1 {
                let (_, foot) = low(y)(x);
                arch(p, (x, foot + 0.05), (0.15 * a.cos().max(0.35), 0.22), Tone::Ink, 0.0);
            }
        }
    }
    for (x, y, size) in [(0.86, -0.1, 0.13), (1.1, -0.04, 0.1), (0.64, -0.14, 0.08)] {
        p.stone(on(x, y), size, Tone::Dune);
    }
    cypress(p, (-1.24, -0.06), 0.62);
}

// A bath house: warm water between columns, steam above.
pub(super) fn bath_house(p: &mut Pen) {
    dome(p, (0.0, 1.0), (0.56, 0.44), Tone::Autumn, LINE);
    wall(p, (-1.1, 0.18), (2.2, 0.84), Tone::Wall, LINE);
    fill(p, &block((-0.98, 0.2), (1.96, 0.66)), Tone::Roof);
    for x in [-0.56, 0.0, 0.56] {
        arch(p, (x, 0.2), (0.34, 0.58), Tone::DarkEarth, FINE);
    }
    columns(p, (-1.1, 0.16), (2.2, 0.74), 5, Tone::Snow, LINE);
    wall(p, (-1.18, 0.88), (2.36, 0.15), Tone::Wall, LINE);
    form(p, &[(-1.16, 0.18), (1.16, 0.18), (1.34, -0.4), (-1.34, -0.4)], Tone::Wall, LINE);
    form(p, &[(-0.92, 0.1), (0.92, 0.1), (1.08, -0.3), (-1.08, -0.3)], Tone::Sea, LINE);
    p.waves(on(0.0, -0.18), vec2(0.8, 0.07), 6, 0.1, Tone::Foam);
    for (x, y) in [(-0.5, -0.1), (0.52, -0.14)] {
        // Somebody in the water.
        dome(p, (x, y), (0.15, 0.13), Tone::Skin, FINE);
        p.shape(&Pen::oval(on(x, y + 0.19), Vec2::splat(0.09)), Tone::Skin, FINE);
        dome(p, (x, y + 0.2), (0.095, 0.1), Tone::DarkEarth, FINE);
    }
    for (x, y) in [(-0.16, 0.06), (0.12, 0.12), (0.88, 0.04), (-0.86, 0.06)] {
        let steam = soft(&[(x, y), (x + 0.07, y + 0.13), (x - 0.05, y + 0.28), (x + 0.05, y + 0.44)]);
        line(p, &steam, 0.095, Tone::Ink);
        line(p, &steam, 0.05, Tone::Snow);
    }
}

// A library, an open book in its gable.
pub(super) fn library(p: &mut Pen) {
    wall(p, (-1.15, 0.2), (2.3, 0.82), Tone::Wall, LINE);
    roof(p, (0.0, 1.0), (2.4, 0.2), 0.94, Tone::DarkLeaf, LINE);
    for x in [-0.98, 0.98] {
        // Shelves behind the tall windows.
        arch(p, (x, 0.32), (0.22, 0.56), Tone::Ink, FINE);
        for y in [0.36, 0.56] {
            for (i, color) in [Tone::Roof, Tone::Gold, Tone::Deep].into_iter().enumerate() {
                panes(p, (x - 0.06 + i as f32 * 0.06, y), 0.0, 1, (0.045, 0.14), color);
            }
        }
    }
    fill(p, &block((-0.74, 0.2), (1.48, 0.82)), Tone::DarkRock);
    arch(p, (0.0, 0.2), (0.3, 0.6), Tone::Wood, LINE);
    columns(p, (-0.8, 0.2), (1.6, 0.8), 6, Tone::Snow, FINE);
    wall(p, (-0.86, 1.0), (1.72, 0.13), Tone::Wall, LINE);
    cone(p, (0.0, 1.13), (1.9, 0.68), Tone::Wall, LINE);
    for s in [-1.0, 1.0] {
        let page = soft(&[(0.0, 1.22), (s * 0.12, 1.28), (s * 0.3, 1.24)]);
        let top = soft(&[(s * 0.3, 1.46), (s * 0.12, 1.5), (0.0, 1.44)]);
        form(p, &[&page[..], &top].concat(), Tone::Snow, LINE);
        for y in [1.32, 1.39] {
            line(p, &[(s * 0.06, y), (s * 0.23, y + 0.01)], 0.02, Tone::Soft);
        }
    }
    for (y, w) in [(0.1, 1.9), (0.0, 2.1), (-0.1, 2.3)] {
        wall(p, (-w / 2.0, y), (w, 0.1), Tone::Rock, FINE);
    }
    for (x, color) in [(-0.5, Tone::Roof), (0.46, Tone::Blue)] {
        person(p, (x, -0.06), 0.42, color);
    }
}

// A school of magic: high hall, star tower with its telescope, flying books.
pub(super) fn school_of_magic(p: &mut Pen) {
    spire(p, (-0.86, 0.0), (0.3, 1.25), 0.72, [Tone::Rock, Tone::Purple], LINE);
    spire(p, (-0.44, 0.3), (0.22, 1.35), 0.6, [Tone::Rock, Tone::Purple], LINE);
    wall(p, (0.58, 0.0), (0.56, 1.2), Tone::Rock, LINE);
    wall(p, (0.52, 1.18), (0.68, 0.1), Tone::Rock, LINE);
    // The telescope looks out of the dome.
    line(p, &[(0.9, 1.4), (1.28, 1.8)], 0.19, Tone::Ink);
    line(p, &[(0.9, 1.4), (1.265, 1.784)], 0.12, Tone::Gold);
    dome(p, (0.86, 1.28), (0.31, 0.32), Tone::Deep, LINE);
    arch(p, (0.84, 0.72), (0.2, 0.32), Tone::Gold, FINE);
    arch(p, (0.84, 0.22), (0.2, 0.32), Tone::Gold, FINE);
    gabled(p, (0.06, 0.0), (1.1, 1.52), [Tone::Rock, Tone::Purple], LINE);
    let window =
        [(-0.16, 0.56), (0.28, 0.56), (0.28, 0.88), (0.2, 1.06), (0.06, 1.22), (-0.08, 1.06), (-0.16, 0.88)];
    form(p, &window, Tone::Gold, LINE);
    star(p, (0.06, 0.9), 0.15, Tone::Deep);
    line(p, &[(0.06, 0.56), (0.06, 0.76)], FINE, Tone::Ink);
    arch(p, (0.06, 0.0), (0.3, 0.44), Tone::Wood, LINE);
    for x in [-0.28, 0.4] {
        arch(p, (x, 0.14), (0.13, 0.3), Tone::Gold, FINE);
    }
    for (x, y, s) in [(-1.12, 1.68, 1.0), (0.44, 1.78, 1.1)] {
        for side in [-1.0, 1.0] {
            let cover = [(0.0, -0.05), (side * 0.2, 0.04), (side * 0.2, 0.2), (0.0, 0.1)];
            form(p, &cover.map(|(a, b)| (x + a * s, y + b * s)), Tone::Roof, FINE);
            let half = [
                (0.0, 0.0),
                (side * 0.08, 0.07),
                (side * 0.17, 0.07),
                (side * 0.17, 0.24),
                (side * 0.08, 0.24),
                (0.0, 0.17),
            ];
            form(p, &half.map(|(a, b)| (x + a * s, y + b * s)), Tone::Snow, FINE);
        }
    }
    star(p, (-0.02, 2.02), 0.09, Tone::Gold);
    star(p, (-1.16, 1.3), 0.07, Tone::Gold);
}
