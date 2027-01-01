//! Harbours of old times, and what belongs to them.

use super::dragon_props::fire;
use super::harbour_more;
use super::harbour_props::{barrel, boat, crate_box, gable, quay, sailing_boat, windows};
use super::monster_props::Hand;
use super::pen::{Art, Pen};
use crate::theme::Tone;
use eframe::egui::pos2;
use std::f32::consts::PI;

pub fn harbour(n: usize) -> Art {
    let mut p = Pen::new(172, n);
    match n {
        0 => jetty(&mut p),
        1 => old_harbour(&mut p),
        2 => crane(&mut p),
        3 => dry_dock(&mut p),
        4 => great_light(&mut p),
        5 => breakwater(&mut p),
        6 => fishing_village(&mut p),
        7 => boathouse(&mut p),
        8 => harbour_more::buoy(&mut p),
        9 => harbour_more::naval_base(&mut p),
        10 => harbour_more::marina(&mut p),
        11 => harbour_more::market_quay(&mut p),
        12 => harbour_more::container_port(&mut p),
        13 => harbour_more::customs_house(&mut p),
        14 => harbour_more::bollard(&mut p),
        _ => harbour_more::ferry_landing(&mut p),
    }
    p.done()
}

// A wooden jetty with a boat at its end.
fn jetty(p: &mut Pen) {
    p.part = 0.65;
    let h = &mut Hand::new(p, 0.069);
    let land = h.soft(&[
        (-1.9, 0.3),
        (-1.85, -0.3),
        (-1.5, -0.44),
        (-1.2, -0.3),
        (-0.9, 0.1),
        (-0.8, 0.36),
        (-1.4, 0.44),
    ]);
    h.whole(Tone::Meadow, &[land]);
    for x in [-0.86, -0.3, 0.26, 0.82] {
        h.block(Tone::DarkEarth, x - 0.05, -0.5, 0.1, 0.6);
    }
    h.pool(0.15, 0.06, 1.65, 0.4);
    for x in [-0.7, -0.1, 0.5, 1.1] {
        h.block(Tone::Wood, x - 0.065, -0.66, 0.13, 0.94);
    }
    h.plate(Tone::Earth, &[(-1.5, -0.44), (-1.3, -0.62), (1.02, -0.62), (1.26, -0.4), (-1.42, -0.4)]);
    for i in 0..9 {
        let x = -1.16 + i as f32 * 0.26;
        h.ink(&[(x, -0.62), (x + 0.02, -0.4)]);
    }
    h.block(Tone::Wood, -1.44, -0.42, 2.72, 0.11);
    barrel(h, -0.62, -0.5, 0.34);
    crate_box(h, -0.28, -0.5, 0.28);
    h.pole(Tone::Wood, 0.05, &[(0.86, -0.5), (0.86, -1.3), (1.12, -1.34)]);
    h.block(Tone::Gold, 1.02, -1.3, 0.16, 0.22);
    boat(h, 0.5, 0.22, 0.8, Tone::Roof);
    h.stroke(Tone::Ink, 0.8, &[(0.98, 0.02), (1.14, 0.04), (1.12, -0.34)]);
}

// An old harbour with its houses.
fn old_harbour(p: &mut Pen) {
    let h = &mut Hand::new(p, 0.068);
    h.p.tower(pos2(0.2, 0.0), 0.36, 1.75, Some(Tone::DarkRock));
    let houses = [
        (-1.42, 0.5, 0.72, Tone::Wall, Tone::Roof),
        (-0.92, 0.48, 0.95, Tone::Sand, Tone::Earth),
        (-0.42, 0.5, 0.66, Tone::Wall, Tone::Roof),
        (0.78, 0.5, 0.88, Tone::Wall, Tone::Roof),
        (1.3, 0.5, 0.64, Tone::Sand, Tone::Earth),
    ];
    for (x, wide, high, wall, roof) in houses {
        gable(h, x, 0.0, wide, high, wall, roof);
        h.slab(Tone::Wood, x - 0.07, -0.24, 0.14, 0.24);
        windows(h, x - 0.11, -0.42, (0.22, 0.0), (2, 1), (0.09, 0.13));
        if high > 0.8 {
            windows(h, x - 0.11, -0.7, (0.22, 0.0), (2, 1), (0.09, 0.13));
        }
    }
    quay(h, -1.75, 0.04, 3.4, 0.34);
    h.pool(-0.05, 0.38, 1.85, 0.44);
    sailing_boat(h, -0.95, 0.52, 0.78, Tone::Snow);
    sailing_boat(h, 0.72, 0.58, 0.88, Tone::Roof);
}

// A crane that men drive with a wheel, as in the Middle Ages.
fn crane(p: &mut Pen) {
    p.part = 0.75;
    let h = &mut Hand::new(p, 0.065);
    quay(h, -0.5, 0.0, 1.75, 0.42);
    h.pool(-0.1, 0.38, 1.75, 0.36);
    // The jib and its load.
    h.pole(Tone::Wood, 0.1, &[(0.3, -1.2), (-1.22, -2.28)]);
    h.pole(Tone::Wood, 0.06, &[(-0.02, -0.9), (-0.72, -1.9)]);
    h.stroke(Tone::Ink, 1.0, &[(-1.18, -2.28), (-1.18, -0.9)]);
    h.stroke(Tone::Ink, 0.8, &[(-1.18, -1.1), (-1.38, -0.86)]);
    h.stroke(Tone::Ink, 0.8, &[(-1.18, -1.1), (-0.98, -0.86)]);
    crate_box(h, -1.18, -0.42, 0.44);
    h.disc(Tone::Iron, -1.18, -2.26, 0.1, 0.1);
    h.plate(Tone::Earth, &[(-0.16, 0.0), (-0.04, -1.5), (0.86, -1.5), (1.0, 0.0)]);
    h.cut(Tone::DarkEarth, &[(0.72, -0.02), (0.64, -1.48), (0.84, -1.48), (0.96, -0.02)]);
    h.plate(Tone::Roof, &[(-0.26, -1.44), (1.1, -1.44), (0.72, -2.14), (0.16, -2.14)]);
    h.cut(Tone::DarkEarth, &[(0.8, -1.47), (1.04, -1.47), (0.7, -2.1), (0.56, -2.1)]);
    h.disc(Tone::Wood, 0.42, -0.66, 0.56, 0.56);
    h.disc(Tone::Ink, 0.42, -0.66, 0.43, 0.43);
    for i in 0..4 {
        let a = i as f32 * PI / 4.0 + 0.2;
        let d = (a.cos() * 0.46, a.sin() * 0.46);
        h.stroke(Tone::Earth, 1.5, &[(0.42 - d.0, -0.66 - d.1), (0.42 + d.0, -0.66 + d.1)]);
    }
    h.disc(Tone::Iron, 0.42, -0.66, 0.09, 0.09);
    boat(h, -1.1, 0.42, 1.1, Tone::Wood);
}

// A ship grows in the dry dock.
fn dry_dock(p: &mut Pen) {
    p.part = 0.85;
    let h = &mut Hand::new(p, 0.074);
    h.plate(
        Tone::Rock,
        &[
            (-2.0, -0.5),
            (-1.72, -0.5),
            (-1.72, -0.2),
            (-1.5, -0.2),
            (-1.5, 0.12),
            (1.5, 0.12),
            (1.5, -0.2),
            (1.72, -0.2),
            (1.72, -0.5),
            (2.0, -0.5),
            (2.0, 0.42),
            (-2.0, 0.42),
        ],
    );
    h.slab(Tone::DarkRock, -1.96, 0.28, 3.92, 0.12);
    for x in [-0.9, -0.3, 0.3, 0.9] {
        h.block(Tone::DarkEarth, x - 0.12, -0.08, 0.24, 0.2);
    }
    // Bare ribs above, planks below.
    for i in 0..9 {
        let x = -1.1 + i as f32 * 0.27;
        h.pole(Tone::Sand, 0.055, &[(x * 0.9, -0.4), (x, -0.8), (x * 1.04, -1.24 - (x * 0.5).powi(2) * 0.5)]);
    }
    h.beast(
        Tone::Wood,
        &[
            &[(-1.26, -0.5, 0.06), (-1.42, -0.95, 0.06), (-1.62, -1.5, 0.06)],
            &[(1.16, -0.4, 0.06), (1.3, -0.9, 0.06), (1.34, -1.56, 0.06)],
        ],
        &[],
    );
    let planks = h.soft(&[
        (-1.48, -0.94),
        (-0.8, -0.78),
        (0.0, -0.72),
        (0.8, -0.78),
        (1.32, -0.9),
        (1.2, -0.3),
        (1.02, -0.1),
        (0.0, -0.08),
        (-0.94, -0.1),
        (-1.24, -0.34),
    ]);
    h.whole(Tone::Wood, &[planks]);
    h.patch(
        Tone::DarkEarth,
        &[(1.28, -0.84), (1.18, -0.3), (1.0, -0.12), (0.0, -0.1), (-0.8, -0.12), (0.4, -0.26), (1.0, -0.5)],
    );
    for y in [0.0, 0.2, 0.4] {
        h.ink(&[(-1.38 + y * 0.4, -0.72 + y), (0.0, -0.54 + y * 0.9), (1.26 - y * 0.2, -0.7 + y)]);
    }
    for s in [-1.0, 1.0] {
        h.pole(Tone::Earth, 0.06, &[(s * 1.62, -0.24), (s * 1.18, -0.62)]);
    }
    // The scaffold and its ladder.
    for x in [-0.5, 0.44] {
        h.pole(Tone::Earth, 0.05, &[(x, 0.08), (x, -1.66)]);
    }
    h.block(Tone::Earth, -0.66, -1.34, 1.26, 0.09);
    for i in 0..5 {
        h.stroke(Tone::Ink, 1.0, &[(0.22, -0.1 - i as f32 * 0.24), (0.44, -0.1 - i as f32 * 0.24)]);
    }
    h.stroke(Tone::Ink, 1.2, &[(0.22, 0.1), (0.22, -1.24)]);
}

// The great lighthouse of antiquity.
fn great_light(p: &mut Pen) {
    p.part = 0.8;
    let h = &mut Hand::new(p, 0.065);
    h.rock(0.0, 0.1, 1.35, 0.42);
    h.block(Tone::Wall, -0.86, -0.52, 1.72, 0.36);
    h.slab(Tone::Rock, 0.56, -0.5, 0.28, 0.32);
    for i in 0..6 {
        h.block(Tone::Wall, -0.9 + i as f32 * 0.32, -0.64, 0.18, 0.14);
    }
    for (wide, low, high) in [(0.5, -0.52, 1.1), (0.34, -1.68, 0.62), (0.2, -2.34, 0.34)] {
        h.plate(
            Tone::Wall,
            &[(-wide, low), (-wide * 0.88, low - high), (wide * 0.88, low - high), (wide, low)],
        );
        h.cut(
            Tone::Rock,
            &[
                (wide * 0.45, low - 0.02),
                (wide * 0.4, low - high + 0.02),
                (wide * 0.84, low - high + 0.02),
                (wide * 0.95, low - 0.02),
            ],
        );
        h.block(Tone::Sand, -wide * 1.1, low - high - 0.06, wide * 2.2, 0.1);
    }
    windows(h, -0.2, -0.86, (0.28, -0.36), (2, 2), (0.09, 0.17));
    windows(h, -0.03, -1.98, (0.0, 0.0), (1, 1), (0.1, 0.2));
    h.slab(Tone::Wood, -0.13, -0.44, 0.26, 0.28);
    fire(h, 0.0, -2.72, 0.58);
    h.pool(0.0, 0.08, 1.75, 0.34);
}

// Waves break on the mole.
fn breakwater(p: &mut Pen) {
    p.part = 0.85;
    let h = &mut Hand::new(p, 0.077);
    h.pool(0.0, 0.0, 2.0, 0.66);
    let spray = h.soft(&[
        (-1.66, 0.14),
        (-1.72, -0.3),
        (-1.5, -0.24),
        (-1.42, -0.76),
        (-1.2, -0.5),
        (-0.98, -0.96),
        (-0.84, -0.52),
        (-0.6, -0.62),
        (-0.56, 0.1),
    ]);
    h.whole(Tone::Foam, &[spray]);
    h.stroke(Tone::Sea, 1.2, &[(-1.4, 0.0), (-1.3, -0.34), (-1.16, -0.1)]);
    h.stroke(Tone::Sea, 1.2, &[(-1.0, -0.1), (-0.94, -0.5), (-0.76, -0.2)]);
    sailing_boat(h, 1.0, -0.02, 1.0, Tone::Roof);
    h.plate(Tone::Wall, &[(-0.98, -0.12), (1.96, -0.12), (1.96, 0.16), (-1.02, 0.16)]);
    h.slab(Tone::Rock, -0.96, 0.02, 2.9, 0.12);
    for i in 0..9 {
        let x = -1.28 + i as f32 * 0.4;
        let (r, y) = (h.p.between(0.23, 0.29), h.p.between(0.24, 0.3));
        h.p.stone(pos2(x, y), r, if i % 3 == 1 { Tone::DarkRock } else { Tone::Rock });
    }
    // The light at its head.
    h.plate(Tone::DarkLeaf, &[(-0.72, -0.12), (-0.62, -0.96), (-0.22, -0.96), (-0.12, -0.12)]);
    h.cut(Tone::Pine, &[(-0.3, -0.14), (-0.36, -0.94), (-0.24, -0.94), (-0.15, -0.14)]);
    h.block(Tone::Wall, -0.72, -1.04, 0.6, 0.1);
    h.block(Tone::Gold, -0.56, -1.3, 0.28, 0.26);
    h.plate(Tone::DarkLeaf, &[(-0.66, -1.28), (-0.42, -1.54), (-0.18, -1.28)]);
}

// Huts on piles, nets and fish.
fn fishing_village(p: &mut Pen) {
    let h = &mut Hand::new(p, 0.07);
    for (x, y, s) in [(-0.05, -0.62, 0.9), (-1.12, -0.42, 1.0), (1.02, -0.44, 1.0)] {
        for k in [-0.36, -0.12, 0.14, 0.38] {
            h.pole(Tone::DarkEarth, 0.045, &[(x + k * s, y), (x + k * s, 0.16)]);
        }
        gable(h, x, y, 0.72 * s, 0.44 * s, Tone::Earth, if x.abs() > 0.5 { Tone::Dune } else { Tone::Roof });
        h.slab(Tone::Ink, x - 0.1 * s, y - 0.34 * s, 0.2 * s, 0.34 * s);
        h.block(Tone::Wood, x - 0.48 * s, y - 0.02, 0.98 * s, 0.09);
    }
    h.block(Tone::Wood, -0.68, -0.42, 1.24, 0.08);
    h.pool(0.0, 0.06, 1.9, 0.5);
    // A net between poles.
    for x in [0.34, 1.3] {
        h.pole(Tone::Wood, 0.045, &[(x, 0.34), (x, -0.3)]);
    }
    h.cut(Tone::Sand, &[(0.36, -0.26), (0.82, -0.16), (1.28, -0.26), (1.28, 0.1), (0.82, 0.22), (0.36, 0.1)]);
    for i in 0..6 {
        let x = 0.36 + i as f32 * 0.16;
        h.ink(&[(x, -0.22), (x + 0.12, 0.13)]);
        h.ink(&[(x + 0.12, -0.22), (x, 0.13)]);
    }
    boat(h, -0.66, 0.3, 0.86, Tone::Deep);
    for (x, y) in [(-0.84, 0.08), (-0.62, 0.05), (-0.44, 0.08)] {
        let fish = h.soft(&[
            (x - 0.12, y),
            (x, y - 0.06),
            (x + 0.1, y),
            (x + 0.17, y - 0.06),
            (x + 0.17, y + 0.06),
            (x, y + 0.05),
        ]);
        h.whole(Tone::Ice, &[fish]);
    }
}

// A boathouse with its boat.
fn boathouse(p: &mut Pen) {
    p.part = 0.6;
    let h = &mut Hand::new(p, 0.066);
    h.p.conifer(pos2(-1.1, 0.0), 1.3, Tone::DarkLeaf, false);
    h.p.conifer(pos2(1.16, 0.02), 1.5, Tone::DarkLeaf, false);
    for x in [-0.72, 0.72] {
        h.block(Tone::DarkEarth, x - 0.06, -0.1, 0.12, 0.34);
    }
    gable(h, 0.0, 0.0, 1.64, 0.82, Tone::Roof, Tone::Coal);
    for x in [-0.66, -0.54, 0.54, 0.66] {
        h.ink(&[(x, -0.02), (x, -0.86)]);
    }
    h.plate(
        Tone::Ink,
        &[(-0.46, 0.14), (-0.46, -0.6), (-0.3, -0.76), (0.3, -0.76), (0.46, -0.6), (0.46, 0.14)],
    );
    h.disc(Tone::Snow, 0.0, -1.08, 0.13, 0.13);
    h.stroke(Tone::Ink, 0.8, &[(0.0, -1.2), (0.0, -0.96)]);
    h.stroke(Tone::Ink, 0.8, &[(-0.12, -1.08), (0.12, -1.08)]);
    h.pool(0.0, 0.1, 1.55, 0.42);
    // The boat seen from its bow.
    let hull = h.soft(&[(-0.34, -0.26), (0.0, -0.34), (0.34, -0.26), (0.24, 0.1), (0.0, 0.3), (-0.24, 0.1)]);
    h.whole(Tone::Snow, &[hull]);
    h.patch(Tone::Ice, &[(0.03, -0.1), (0.3, -0.2), (0.22, 0.08), (0.02, 0.26)]);
    h.patch(Tone::Wood, &[(-0.28, -0.25), (0.0, -0.31), (0.28, -0.25), (0.0, -0.16)]);
    h.ink(&[(0.0, -0.16), (0.0, 0.28)]);
    for a in [0.0, 1.0] {
        h.block(Tone::Earth, -1.12 + a * 1.66, 0.02, 0.58, 0.1);
    }
}
