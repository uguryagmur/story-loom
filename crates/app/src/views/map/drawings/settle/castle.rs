//! Where the mighty live: castles, palaces and halls.

use super::palaces::*;
use super::pen::{Art, Pen};
use super::town_props::*;
use crate::theme::Tone;
use eframe::egui::{Vec2, vec2};

pub fn castle(n: usize) -> Art {
    let mut p = Pen::new(183, n);
    match n {
        0 => motte(&mut p),
        1 => moated(&mut p),
        2 => chateau(&mut p),
        3 => sultan(&mut p),
        4 => japanese(&mut p),
        5 => indian(&mut p),
        6 => ice(&mut p),
        7 => dark_fortress(&mut p),
        8 => on_rock(&mut p),
        9 => manor(&mut p),
        10 => villa(&mut p),
        11 => garden(&mut p),
        12 => alcazar(&mut p),
        13 => wizard(&mut p),
        14 => throne(&mut p),
        _ => ruin(&mut p),
    }
    p.done()
}

// An old keep on its mound, a palisade around the yard.
fn motte(p: &mut Pen) {
    let hill = soft(&[
        (-1.0, 0.0),
        (-0.72, 0.3),
        (-0.48, 0.84),
        (-0.3, 0.92),
        (0.34, 0.92),
        (0.54, 0.84),
        (0.8, 0.3),
        (1.08, 0.0),
    ]);
    solid(p, &hill, 0.68, Tone::Meadow, LINE);
    wall(p, (-0.34, 0.88), (0.72, 0.92), Tone::Rock, LINE);
    for x in [-0.36, -0.03, 0.3] {
        form(p, &block((x, 0.88), (0.1, 0.84)), Tone::Rock, FINE);
    }
    teeth(p, (-0.4, 1.8), 0.84, 5, Tone::Rock, LINE);
    for (x, y) in [(-0.14, 1.4), (0.19, 1.4), (0.19, 1.04)] {
        arch(p, (x, y), (0.1, 0.22), Tone::Ink, 0.0);
    }
    arch(p, (-0.14, 0.9), (0.17, 0.32), Tone::Wood, FINE);
    flag(p, (0.02, 1.88), 0.42, Tone::Lava);
    let path = soft(&[(-0.14, 0.9), (0.14, 0.66), (-0.16, 0.4), (0.0, 0.02)]);
    line(p, &path, 0.15, Tone::Ink);
    line(p, &path, 0.09, Tone::Sand);
    home(p, (0.56, 0.04), (0.5, 0.54), [Tone::Wall, Tone::Gold], FINE);
    home(p, (-1.06, 0.04), (0.5, 0.54), [Tone::Wall, Tone::Gold], FINE);
    for i in 0..20 {
        let t = (i as f32 - 9.5) / 9.5;
        let (x, y) = (t * 1.2, -0.2 + t * t * 0.14);
        if t.abs() > 0.15 {
            let stake =
                [(x - 0.06, y), (x + 0.06, y), (x + 0.06, y + 0.26), (x, y + 0.36), (x - 0.06, y + 0.26)];
            form(p, &stake, if i % 2 == 0 { Tone::Wood } else { Tone::Earth }, FINE);
        }
    }
}

// A castle in the middle of its water, the drawbridge down.
fn moated(p: &mut Pen) {
    sea(p, (-1.05, -0.5), (2.1, 0.66), 8);
    wall(p, (-0.34, 0.1), (0.68, 1.1), Tone::Wall, LINE);
    roof(p, (0.0, 1.2), (0.8, 0.34), 0.6, Tone::DarkRock, LINE);
    panes(p, (-0.17, 0.92), 0.17, 3, (0.07, 0.15), Tone::Ink);
    wall(p, (-0.85, 0.0), (1.7, 0.62), Tone::Wall, LINE);
    teeth(p, (-0.64, 0.62), 1.28, 7, Tone::Wall, FINE);
    for x in [-0.86, 0.86] {
        // Round towers stand in the water.
        let foot = soft(&[(x - 0.22, 0.0), (x, -0.08), (x + 0.22, 0.0)]);
        solid(p, &[&foot[..], &[(x + 0.22, 0.86), (x - 0.22, 0.86)]].concat(), 0.62, Tone::Wall, LINE);
        wall(p, (x - 0.27, 0.86), (0.54, 0.13), Tone::Wall, LINE);
        teeth(p, (x - 0.27, 0.99), 0.54, 4, Tone::Wall, FINE);
        arch(p, (x - 0.05, 0.45), (0.09, 0.22), Tone::Ink, 0.0);
    }
    wall(p, (-0.3, 0.0), (0.6, 0.82), Tone::Wall, LINE);
    teeth(p, (-0.33, 0.82), 0.66, 5, Tone::Wall, FINE);
    arch(p, (0.0, 0.0), (0.34, 0.52), Tone::Ink, LINE);
    for x in [-0.08, 0.0, 0.08] {
        line(p, &[(x, 0.2), (x, 0.5)], FINE, Tone::Iron);
    }
    form(p, &[(-0.17, 0.0), (0.17, 0.0), (0.27, -0.56), (-0.27, -0.56)], Tone::Wood, LINE);
    for t in [0.14, 0.28, 0.42] {
        line(p, &[(-0.17 - t * 0.17, -t), (0.17 + t * 0.17, -t)], FINE, Tone::Ink);
    }
    for s in [-1.0, 1.0] {
        line(p, &[(s * 0.2, 0.54), (s * 0.25, -0.44)], FINE, Tone::Ink);
    }
    for (x, y) in [(-1.12, -0.42), (1.1, -0.44)] {
        p.tuft(on(x, y), 0.24, Tone::DarkLeaf);
    }
}

// A palace of ice, grown like crystals.
fn ice(p: &mut Pen) {
    for (x, w, h, lean) in [
        (-0.5, 0.3, 1.45, -0.08),
        (0.52, 0.3, 1.55, 0.08),
        (-0.84, 0.28, 1.0, -0.16),
        (0.88, 0.28, 1.05, 0.16),
        (0.0, 0.42, 2.1, 0.0),
        (-0.3, 0.26, 1.1, -0.04),
        (0.32, 0.26, 1.15, 0.04),
    ] {
        let r = w / 2.0;
        let (top, side) = (x + lean, h - w * 1.3);
        let edge = [(x - r, 0.0), (x + r, 0.0), (top + r, side), (top, h), (top - r, side)];
        solid(p, &edge, 0.62, Tone::Ice, LINE);
        fill(
            p,
            &[(x - r * 0.72, 0.06), (x - r * 0.3, 0.06), (top - r * 0.3, side), (top - r * 0.72, side)],
            Tone::Snow,
        );
        line(p, &[(top - r, side), (top + r * 0.2, side - 0.05), (top + r, side)], FINE, Tone::Blue);
        line(p, &[(top + r * 0.2, side - 0.05), (top, h)], FINE, Tone::Blue);
    }
    let front = [(-0.42, 0.0), (0.42, 0.0), (0.42, 0.44), (0.0, 0.84), (-0.42, 0.44)];
    solid(p, &front, 0.72, Tone::Snow, LINE);
    form(p, &[(-0.17, 0.0), (0.17, 0.0), (0.17, 0.3), (0.0, 0.52), (-0.17, 0.3)], Tone::Blue, LINE);
    for (x, y, h) in [(-1.1, -0.02, 0.5), (1.14, -0.02, 0.55), (-0.66, -0.02, 0.4), (0.68, -0.02, 0.42)] {
        solid(
            p,
            &[(x - 0.1, y), (x + 0.1, y), (x + 0.07, y + h * 0.6), (x, y + h), (x - 0.08, y + h * 0.5)],
            0.55,
            Tone::Shallow,
            FINE,
        );
    }
    let snow = soft(&[
        (1.25, 0.0),
        (0.8, 0.1),
        (0.5, 0.02),
        (0.24, 0.02),
        (0.2, -0.06),
        (-0.2, -0.06),
        (-0.26, 0.02),
        (-0.6, 0.1),
        (-1.25, 0.0),
    ]);
    form(p, &[&[(-1.25, -0.14), (1.25, -0.14)][..], &snow].concat(), Tone::Snow, LINE);
}

// The fortress of a dark lord, above streams of fire.
fn dark_fortress(p: &mut Pen) {
    for (x, w, h, lean) in [
        (-0.62, 0.3, 1.25, -0.08),
        (0.64, 0.3, 1.35, 0.08),
        (-0.95, 0.26, 0.85, -0.14),
        (0.97, 0.26, 0.9, 0.14),
        (0.0, 0.5, 1.55, 0.0),
    ] {
        let r = w / 2.0;
        let t = x + lean;
        let edge = [
            (x - r * 1.3, 0.0),
            (x + r * 1.3, 0.0),
            (t + r * 0.8, h * 0.8),
            (t + r * 1.5, h * 1.02),
            (t + r * 0.9, h),
            (t + r * 0.7, h * 1.32),
            (t + r * 0.25, h * 1.05),
            (t - r * 0.25, h * 1.05),
            (t - r * 0.7, h * 1.32),
            (t - r * 0.9, h),
            (t - r * 1.5, h * 1.02),
            (t - r * 0.8, h * 0.8),
        ];
        solid(p, &edge, 0.6, Tone::Coal, LINE);
        fill(p, &[(t - 0.05, h * 0.58), (t, h * 0.54), (t + 0.05, h * 0.58), (t, h * 0.76)], Tone::Lava);
    }
    // The red eye between the horns.
    p.shape(&Pen::oval(on(0.0, 1.73), vec2(0.15, 0.1)), Tone::Lava, FINE);
    p.area(&Pen::oval(on(0.0, 1.73), vec2(0.03, 0.085)), Tone::Ink);
    let front = [
        (-1.15, 0.0),
        (1.15, 0.0),
        (1.02, 0.5),
        (0.92, 0.42),
        (0.76, 0.62),
        (0.6, 0.45),
        (0.42, 0.68),
        (0.28, 0.5),
        (0.0, 0.86),
        (-0.28, 0.5),
        (-0.42, 0.68),
        (-0.6, 0.45),
        (-0.76, 0.62),
        (-0.92, 0.42),
        (-1.02, 0.5),
    ];
    solid(p, &front, 0.72, Tone::Coal, LINE);
    form(p, &[(-0.22, 0.0), (0.22, 0.0), (0.24, 0.3), (0.0, 0.56), (-0.24, 0.3)], Tone::Lava, LINE);
    for x in [-0.13, 0.0, 0.13] {
        fill(p, &[(x - 0.04, 0.44 - x.abs() * 0.9), (x + 0.04, 0.44 - x.abs() * 0.9), (x, 0.2)], Tone::Ink);
    }
    for x in [-0.8, -0.5, 0.5, 0.8] {
        fill(p, &[(x - 0.04, 0.2), (x + 0.04, 0.2), (x, 0.36)], Tone::Gold);
    }
    let rock = [
        (-1.25, 0.06),
        (1.25, 0.06),
        (1.1, -0.2),
        (0.8, -0.14),
        (0.5, -0.36),
        (0.2, -0.24),
        (-0.15, -0.4),
        (-0.5, -0.22),
        (-0.85, -0.34),
        (-1.05, -0.14),
    ];
    solid(p, &rock, 0.7, Tone::DarkRock, LINE);
    let fire = soft(&[
        (-0.2, 0.04),
        (-0.12, -0.08),
        (-0.24, -0.2),
        (-0.12, -0.38),
        (0.06, -0.34),
        (0.0, -0.18),
        (0.14, -0.08),
        (0.2, 0.04),
    ]);
    form(p, &fire, Tone::Lava, FINE);
    line(p, &[(0.02, 0.03), (-0.02, -0.1), (-0.08, -0.2), (-0.04, -0.3)], 0.06, Tone::Gold);
}

// A small castle high on its crag, a path winding up.
fn on_rock(p: &mut Pen) {
    let crag = [
        (-0.85, 0.0),
        (-0.72, 0.32),
        (-0.56, 0.4),
        (-0.5, 0.85),
        (-0.36, 0.98),
        (-0.34, 1.3),
        (0.4, 1.3),
        (0.44, 1.02),
        (0.58, 0.9),
        (0.6, 0.5),
        (0.8, 0.34),
        (0.95, 0.0),
    ];
    for (x, w, h) in [(-0.2, 0.2, 0.62), (0.3, 0.18, 0.55)] {
        spire(p, (x, 1.25), (w, h), 0.34, [Tone::Wall, Tone::Deep], LINE);
    }
    spire(p, (0.1, 1.25), (0.22, 0.95), 0.42, [Tone::Wall, Tone::Deep], LINE);
    flag(p, (0.1, 2.6), 0.24, Tone::Lava);
    wall(p, (-0.34, 1.25), (0.72, 0.36), Tone::Wall, LINE);
    teeth(p, (-0.34, 1.61), 0.72, 6, Tone::Wall, FINE);
    arch(p, (-0.08, 1.28), (0.16, 0.24), Tone::Wood, FINE);
    solid(p, &crag, 0.64, Tone::Rock, LINE);
    for way in [
        [(-0.3, 1.2), (-0.22, 0.95), (-0.3, 0.75)],
        [(0.28, 1.15), (0.32, 0.9), (0.24, 0.72)],
        [(-0.55, 0.3), (-0.46, 0.16), (-0.52, 0.06)],
        [(0.62, 0.38), (0.58, 0.2), (0.66, 0.08)],
    ] {
        line(p, &way, FINE, Tone::Ink);
    }
    let path = soft(&[(-0.08, 1.28), (-0.02, 1.1), (0.34, 0.86), (-0.26, 0.58), (0.34, 0.3), (-0.05, 0.0)]);
    line(p, &path, 0.12, Tone::Ink);
    line(p, &path, 0.07, Tone::Sand);
    for (x, size) in [(-0.9, 0.55), (0.98, 0.62), (-0.66, 0.42), (0.74, 0.44)] {
        p.conifer(on(x, -0.05), size, Tone::DarkLeaf, false);
    }
}

// A manor house of brick with its gables and hedges.
fn manor(p: &mut Pen) {
    for x in [-0.5, 0.46] {
        wall(p, (x - 0.1, 1.05), (0.24, 0.45), Tone::Autumn, LINE);
        wall(p, (x - 0.13, 1.46), (0.3, 0.07), Tone::Wall, FINE);
    }
    wall(p, (-0.95, 0.0), (1.9, 0.76), Tone::Roof, LINE);
    roof(p, (0.0, 0.76), (1.96, 0.46), 0.9, Tone::DarkRock, LINE);
    for (x, w, h) in [(-0.82, 0.58, 1.3), (0.82, 0.58, 1.3), (0.0, 0.46, 1.16)] {
        let r = w / 2.0;
        let low = h - r * 1.15;
        solid(p, &[(x - r, 0.0), (x + r, 0.0), (x + r, low), (x, h), (x - r, low)], 0.76, Tone::Roof, LINE);
        line(p, &[(x - r - 0.04, low - 0.04), (x, h + 0.02), (x + r + 0.04, low - 0.04)], 0.1, Tone::Ink);
        line(p, &[(x - r - 0.02, low - 0.02), (x, h + 0.02), (x + r + 0.02, low - 0.02)], 0.045, Tone::Wall);
    }
    for x in [-0.82_f32, 0.82, -0.38, 0.38] {
        let w = if x.abs() > 0.5 { 0.28 } else { 0.16 };
        for y in [0.14, 0.52] {
            form(p, &block((x - w / 2.0, y), (w, 0.24)), Tone::Wall, FINE);
            line(p, &[(x, y), (x, y + 0.24)], FINE, Tone::Ink);
            line(p, &[(x - w / 2.0, y + 0.13), (x + w / 2.0, y + 0.13)], FINE, Tone::Ink);
        }
    }
    form(p, &block((-0.12, 0.56), (0.24, 0.24)), Tone::Wall, FINE);
    line(p, &[(0.0, 0.56), (0.0, 0.8)], FINE, Tone::Ink);
    wall(p, (-0.19, 0.0), (0.38, 0.46), Tone::Wall, FINE);
    arch(p, (0.0, 0.0), (0.2, 0.36), Tone::Wood, FINE);
    for x in [-0.98, -0.62, 0.62, 0.98] {
        puffs(p, &[(x - 0.1, -0.02, 0.1), (x + 0.1, -0.02, 0.1), (x, 0.03, 0.11)], Tone::Leaf, FINE);
    }
    form(p, &[(-0.13, -0.02), (0.13, -0.02), (0.28, -0.22), (-0.28, -0.22)], Tone::Sand, FINE);
}

// A castle of the Moors: red walls, horseshoe arches, a long pool.
fn alcazar(p: &mut Pen) {
    for (x, y, w, h) in [(0.5, 0.2, 0.42, 1.3), (-0.95, 0.1, 0.42, 1.0), (-0.3, 0.2, 0.56, 1.0)] {
        wall(p, (x - w / 2.0, y), (w, h), Tone::Autumn, LINE);
        for i in 0..4 {
            let step = w / 3.5;
            let (a, b) = (x - w / 2.0 + i as f32 * step, y + h);
            cone(p, (a + step * 0.25, b), (step * 0.72, 0.13), Tone::Autumn, FINE);
        }
        arches(p, (x - 0.09, y + h - 0.34), 0.16, 2, (0.09, 0.2), Tone::Ink);
    }
    wall(p, (-1.05, 0.0), (2.1, 0.72), Tone::Autumn, LINE);
    roof(p, (0.0, 0.7), (2.2, 0.13), 0.94, Tone::DarkLeaf, LINE);
    for x in [-0.78, -0.42, 0.42, 0.78] {
        horseshoe(p, (x, 0.0), 0.11, 0.3);
    }
    wall(p, (-0.27, 0.0), (0.54, 0.9), Tone::Wall, LINE);
    teeth(p, (-0.27, 0.9), 0.54, 5, Tone::Wall, FINE);
    for i in 0..4 {
        let x = -0.18 + i as f32 * 0.12;
        form(p, &[(x, 0.68), (x + 0.045, 0.74), (x, 0.8), (x - 0.045, 0.74)], Tone::Deep, 0.015);
    }
    horseshoe(p, (0.0, 0.0), 0.16, 0.38);
    p.palm(on(-1.12, 0.0), 0.95, -0.06);
    p.palm(on(1.14, 0.0), 1.05, 0.06);
    form(p, &[(-0.24, -0.06), (0.24, -0.06), (0.42, -0.42), (-0.42, -0.42)], Tone::Sea, LINE);
    line(p, &[(-0.1, -0.17), (0.12, -0.17)], FINE, Tone::Foam);
    line(p, &[(-0.2, -0.3), (0.1, -0.3)], FINE, Tone::Foam);
    for s in [-1.0, 1.0] {
        form(
            p,
            &[(s * 0.36, -0.06), (s * 0.9, -0.06), (s * 1.08, -0.42), (s * 0.54, -0.42)],
            Tone::DarkLeaf,
            FINE,
        );
    }
}

/// An arch of the Moors, wider than its door; `r` is its radius, `y` the height of its middle.
fn horseshoe(p: &mut Pen, at: Xy, r: f32, y: f32) {
    for (wide, color) in [(1.45, Tone::Snow), (1.0, Tone::Ink)] {
        let r = r * wide;
        let arc = (0..=14).map(|i| -0.6 + i as f32 / 14.0 * (std::f32::consts::PI + 1.2));
        let arc = arc.map(|a| (at.0 + a.cos() * r, at.1 + y + a.sin() * r));
        let edge: Vec<_> =
            [(at.0 + r * 0.72, at.1)].into_iter().chain(arc).chain([(at.0 - r * 0.72, at.1)]).collect();
        if color == Tone::Ink {
            fill(p, &edge, color);
        } else {
            form(p, &edge, color, FINE);
        }
    }
}

// The crooked tower of a wizard under moon and stars.
fn wizard(p: &mut Pen) {
    p.part = 0.8;
    let tower = soft(&[(0.3, 0.1), (0.2, 0.5), (0.24, 0.95), (0.32, 1.45)]);
    let left = soft(&[(-0.2, 1.45), (-0.24, 0.95), (-0.26, 0.5), (-0.38, 0.1)]);
    // A small tower grows out of the side.
    solid(
        p,
        &[(0.16, 0.66), (0.42, 0.9), (0.68, 0.9), (0.68, 1.24), (0.42, 1.24), (0.2, 1.0)],
        0.6,
        Tone::Rock,
        LINE,
    );
    cone(p, (0.55, 1.22), (0.46, 0.5), Tone::Purple, LINE);
    panes(p, (0.54, 1.0), 0.0, 1, (0.1, 0.13), Tone::Gold);
    solid(p, &[&tower[..], &left].concat(), 0.66, Tone::Rock, LINE);
    solid(
        p,
        &[(-0.3, 1.4), (0.42, 1.4), (0.5, 1.56), (0.48, 1.88), (-0.34, 1.88), (-0.38, 1.56)],
        0.72,
        Tone::Rock,
        LINE,
    );
    let hat = [
        soft(&[(0.66, 1.84), (0.34, 2.1), (0.2, 2.5), (0.34, 2.86)]),
        soft(&[(0.34, 2.86), (0.02, 2.66), (-0.2, 2.2), (-0.54, 1.84)]),
    ];
    solid(p, &hat.concat(), 0.6, Tone::Purple, LINE);
    for (x, y, r) in [(-0.08, 2.05, 0.085), (0.16, 2.32, 0.07), (0.3, 2.0, 0.06)] {
        star(p, (x, y), r, Tone::Gold);
    }
    for (x, y) in [(-0.14, 1.52), (0.2, 1.52)] {
        arch(p, (x, y), (0.16, 0.26), Tone::Gold, FINE);
    }
    arch(p, (-0.04, 0.98), (0.14, 0.24), Tone::Gold, FINE);
    arch(p, (-0.06, 0.12), (0.26, 0.42), Tone::Wood, LINE);
    for (x, y) in [(-0.16, 0.75), (0.08, 0.68), (-0.14, 1.25), (0.14, 1.18)] {
        line(p, &[(x, y), (x + 0.1, y), (x + 0.1, y - 0.06)], FINE, Tone::DarkRock);
    }
    let foot = soft(&[(-0.85, 0.0), (-0.55, 0.16), (-0.1, 0.13), (0.4, 0.18), (0.8, 0.0)]);
    solid(p, &foot, 0.7, Tone::Leaf, LINE);
    // The moon.
    let arc = |r: f32, x: f32, from: f32, to: f32| {
        (0..=12)
            .map(move |i| from + (to - from) * i as f32 / 12.0)
            .map(move |a| (-0.72 + x + a.cos() * r, 1.95 + a.sin() * r))
    };
    let moon: Vec<_> =
        arc(0.25, 0.0, 1.0, 5.28).chain(arc(0.217, 0.135, 4.71, 1.57).skip(1).take(11)).collect();
    form(p, &moon, Tone::Gold, LINE);
    star(p, (-0.72, 1.25), 0.1, Tone::Gold);
    star(p, (0.92, 2.1), 0.12, Tone::Gold);
}

// A throne at the end of its hall.
fn throne(p: &mut Pen) {
    p.part = 0.8;
    form(p, &block((-1.1, 0.3), (2.2, 1.55)), Tone::DarkRock, LINE);
    for x in [-0.62, 0.0, 0.62] {
        arch(p, (x, 0.8), (0.34, 0.9), Tone::Gold, LINE);
        line(p, &[(x, 0.8), (x, 1.68)], FINE, Tone::Ink);
        line(p, &[(x - 0.17, 1.35), (x + 0.17, 1.35)], FINE, Tone::Ink);
    }
    form(p, &[(-1.1, 0.34), (1.1, 0.34), (1.25, -0.3), (-1.25, -0.3)], Tone::Rock, LINE);
    for (y, w) in [(0.1, 1.16), (0.21, 0.96), (0.32, 0.76)] {
        wall(p, (-w / 2.0, y), (w, 0.12), Tone::Wall, FINE);
    }
    form(
        p,
        &[(-0.16, 0.44), (0.16, 0.44), (0.19, 0.1), (0.36, -0.3), (-0.36, -0.3), (-0.19, 0.1)],
        Tone::Roof,
        FINE,
    );
    // The high back, the seat and its arms.
    solid(
        p,
        &[(-0.24, 0.44), (0.24, 0.44), (0.26, 1.3), (0.14, 1.36), (0.0, 1.58), (-0.14, 1.36), (-0.26, 1.3)],
        0.74,
        Tone::Gold,
        LINE,
    );
    form(p, &[(-0.15, 0.6), (0.15, 0.6), (0.15, 1.18), (0.0, 1.32), (-0.15, 1.18)], Tone::Roof, FINE);
    for x in [-0.28, 0.28] {
        wall(p, (x - 0.06, 0.44), (0.12, 0.42), Tone::Gold, FINE);
        p.shape(&Pen::oval(on(x, 0.89), Vec2::splat(0.075)), Tone::Gold, FINE);
    }
    wall(p, (-0.22, 0.44), (0.44, 0.24), Tone::Roof, FINE);
    for x in [-1.02, 1.02] {
        wall(p, (x - 0.12, 0.0), (0.24, 1.72), Tone::Wall, LINE);
        wall(p, (x - 0.19, -0.06), (0.38, 0.14), Tone::Wall, LINE);
        wall(p, (x - 0.19, 1.68), (0.38, 0.15), Tone::Wall, LINE);
        form(
            p,
            &[(x - 0.13, 1.5), (x + 0.13, 1.5), (x + 0.13, 0.82), (x, 0.7), (x - 0.13, 0.82)],
            Tone::Blue,
            FINE,
        );
        star(p, (x, 1.18), 0.09, Tone::Gold);
    }
}

// A ruined castle with ivy and crows.
fn ruin(p: &mut Pen) {
    let back = [
        (0.0, 0.1),
        (0.5, 0.1),
        (0.5, 1.0),
        (0.42, 1.12),
        (0.36, 1.4),
        (0.26, 1.3),
        (0.16, 1.62),
        (0.0, 1.66),
    ];
    solid(p, &back, 0.66, Tone::Rock, LINE);
    arches(p, (0.2, 0.95), 0.0, 1, (0.13, 0.26), Tone::Ink);
    let left = [
        (-1.1, 0.0),
        (-0.62, 0.0),
        (-0.62, 1.1),
        (-0.72, 1.1),
        (-0.72, 1.24),
        (-0.82, 1.24),
        (-0.82, 1.08),
        (-0.9, 1.02),
        (-0.96, 0.84),
        (-1.04, 0.86),
        (-1.1, 0.7),
    ];
    solid(p, &left, 0.66, Tone::Wall, LINE);
    arches(p, (-0.84, 0.6), 0.0, 1, (0.11, 0.25), Tone::Ink);
    let front = [
        (-0.64, 0.0),
        (1.05, 0.0),
        (1.02, 0.22),
        (0.9, 0.26),
        (0.84, 0.44),
        (0.66, 0.4),
        (0.6, 0.62),
        (0.34, 0.66),
        (0.34, 0.78),
        (0.2, 0.78),
        (0.2, 0.66),
        (0.06, 0.66),
        (0.06, 0.78),
        (-0.08, 0.78),
        (-0.08, 0.64),
        (-0.3, 0.56),
        (-0.36, 0.4),
        (-0.5, 0.46),
        (-0.64, 0.6),
    ];
    solid(p, &front, 0.72, Tone::Wall, LINE);
    arch(p, (0.13, 0.0), (0.38, 0.5), Tone::Ink, LINE);
    for x in [0.03, 0.13] {
        line(p, &[(x, 0.5), (x, 0.28)], 0.04, Tone::Iron);
    }
    for (x, y) in [(-0.45, 0.2), (0.5, 0.3), (0.66, 0.14), (-1.0, 0.4), (-0.78, 0.32), (0.1, 1.3)] {
        line(p, &[(x, y), (x + 0.11, y), (x + 0.11, y - 0.07)], FINE, Tone::DarkRock);
    }
    for at in [
        [(-0.64, 1.02), (-0.7, 0.74), (-0.62, 0.45), (-0.7, 0.2)],
        [(0.5, 0.98), (0.44, 0.82), (0.5, 0.66), (0.4, 0.54)],
    ] {
        line(p, &soft(&at), 0.05, Tone::DarkLeaf);
        for (i, (x, y)) in at.into_iter().enumerate() {
            let side = if i % 2 == 0 { 0.05 } else { -0.05 };
            p.shape(&Pen::oval(on(x + side, y), vec2(0.09, 0.07)), Tone::Leaf, 0.02);
        }
    }
    for (x, y, size) in [
        (-0.45, -0.05, 0.13),
        (-0.2, -0.08, 0.1),
        (0.66, -0.05, 0.17),
        (0.92, -0.08, 0.12),
        (-1.12, -0.04, 0.12),
    ] {
        p.stone(on(x, y), size, Tone::Rock);
    }
    for x in [-0.85, 0.44, 1.14] {
        p.tuft(on(x, -0.1), 0.16, Tone::DarkLeaf);
    }
    for (x, y, s) in [(-0.35, 1.45, 1.0), (-0.1, 1.25, 0.8), (0.78, 1.35, 0.9)] {
        line(
            p,
            &soft(&[
                (x - 0.14 * s, y + 0.05 * s),
                (x - 0.06 * s, y + 0.07 * s),
                (x, y),
                (x + 0.06 * s, y + 0.07 * s),
                (x + 0.14 * s, y + 0.05 * s),
            ]),
            0.035,
            Tone::Ink,
        );
    }
}
