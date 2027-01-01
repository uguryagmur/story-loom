//! Works and yards, each with what one sees from afar.

use super::modernwar_props::{At, Brush, arc};
use crate::theme::Tone;
use std::f32::consts::{PI, TAU};

/// A steelworks: a blast furnace, and steel that glows.
pub fn steelworks(b: &mut Brush) {
    b.ground(0.0, -0.02, 1.85, 0.16, Tone::Dune);
    b.chimney(1.5, 0.0, 0.26, 2.0, Tone::Roof, None);
    b.smoke(1.5, 2.06, 0.7, Tone::DarkRock);
    b.chimney(1.12, 0.0, 0.26, 1.7, Tone::Roof, None);
    // The furnace and the slope for its ore.
    b.bar(&[(-1.65, 0.0), (-0.72, 1.9)], 0.13, Tone::Iron);
    b.line(&[(-1.2, 0.0), (-1.2, 0.9)], 1.4, Tone::Ink);
    b.bar(&[(-0.5, 1.9), (-0.5, 2.26), (0.1, 2.26), (0.1, 1.2)], 0.1, Tone::Iron);
    b.shape(
        &[
            (-0.86, 0.0),
            (-0.14, 0.0),
            (-0.08, 0.72),
            (-0.26, 1.5),
            (-0.28, 1.95),
            (-0.72, 1.95),
            (-0.74, 1.5),
            (-0.92, 0.72),
        ],
        Tone::Coal,
    );
    b.flat(
        &[
            (-0.34, 0.03),
            (-0.17, 0.03),
            (-0.11, 0.72),
            (-0.285, 1.5),
            (-0.31, 1.92),
            (-0.44, 1.92),
            (-0.4, 1.5),
            (-0.3, 0.72),
        ],
        Tone::Ink,
    );
    for (y, w) in [(0.72, 0.5), (1.5, 0.34)] {
        b.bar(&[(-0.5 - w, y), (-0.5 + w, y)], 0.05, Tone::DarkRock);
    }
    b.dome(-0.55, 0.0, 0.17, 0.36, Tone::Gold);
    // The hall with the ladle.
    b.block(0.0, 0.0, 1.5, 1.05, Tone::DarkRock);
    b.shape(&[(-0.06, 1.03), (1.56, 1.03), (1.3, 1.36), (0.2, 1.36)], Tone::Roof);
    b.patch(0.14, 0.0, 1.06, 0.9, Tone::Ink);
    b.flat(&[(0.7, 0.62), (0.82, 0.62), (0.9, 0.1), (0.74, 0.1)], Tone::Gold);
    b.line(&[(0.48, 0.62), (0.48, 0.9)], 1.4, Tone::Iron);
    b.turned(0.5, 0.5, 1.0, -0.35)
        .shape(&[(-0.24, 0.2), (0.24, 0.2), (0.17, -0.2), (-0.17, -0.2)], Tone::Iron);
    b.turned(0.5, 0.5, 1.0, -0.35).patch(-0.2, 0.13, 0.42, 0.09, Tone::Lava);
    b.shape(&[(0.42, 0.0), (1.16, 0.0), (1.1, 0.14), (0.48, 0.14)], Tone::Lava);
    for (x, y) in [(0.98, 0.34), (1.08, 0.5), (0.62, 0.26)] {
        b.spot(x, y, 0.035, 0.035, Tone::Gold);
    }
    b.curve(&[(-0.55, 0.04), (-0.5, -0.1), (-0.1, -0.12), (0.5, -0.04)], 3.0, Tone::Lava);
}

/// A warehouse with its gates, a lorry and boxes.
pub fn warehouse(b: &mut Brush) {
    b.block(-1.5, 0.0, 2.9, 0.95, Tone::Smoke);
    b.shape(&[(-1.62, 0.92), (1.52, 0.92), (1.3, 1.34), (-1.4, 1.34)], Tone::Blue);
    for x in [-0.95, -0.4, 0.15, 0.7] {
        b.line(&[(x, 0.95), (x * 0.94, 1.31)], 0.7, Tone::Ink);
    }
    for (i, x) in [-1.3, -0.52, 0.26].into_iter().enumerate() {
        b.plate(x, 0.0, 0.56, 0.66, if i == 1 { Tone::Ink } else { Tone::Gold });
        if i != 1 {
            for y in [0.17, 0.33, 0.5] {
                b.line(&[(x, y), (x + 0.56, y)], 0.7, Tone::Ink);
            }
        }
    }
    b.plate(-0.42, 0.0, 0.3, 0.26, Tone::Earth);
    // The lorry.
    b.put(0.72, -0.18, 0.95).lorry();
    for (x, y, s) in [(-1.5, -0.16, 0.34), (-1.14, -0.16, 0.34), (-1.34, 0.18, 0.32)] {
        b.block(x, y, s, s, Tone::Earth);
        b.patch(x + s * 0.4, y, s * 0.16, s, Tone::Sand);
    }
}

/// A sawmill with logs, boards and its blade.
pub fn sawmill(b: &mut Brush) {
    b.ground(0.0, 0.0, 1.75, 0.2, Tone::Meadow);
    b.fir(-1.5, 0.1, 1.25);
    b.fir(-1.12, 0.16, 1.45);
    b.plate(-0.95, 0.06, 1.7, 0.72, Tone::Coal);
    for x in [-0.95, -0.12, 0.72] {
        b.bar(&[(x, 0.0), (x, 0.84)], 0.09, Tone::Wood);
    }
    b.shape(&[(-1.15, 0.8), (0.95, 0.8), (0.68, 1.32), (-0.9, 1.32)], Tone::Earth);
    b.flat(&[(0.5, 0.825), (0.9, 0.825), (0.66, 1.295), (0.4, 1.295)], Tone::DarkEarth);
    // The blade, half in its table.
    let teeth: Vec<At> = (0..36)
        .map(|i| (i as f32 * TAU / 36.0, if i % 2 == 0 { 0.46 } else { 0.37 }))
        .map(|(a, r)| (-0.5 + a.cos() * r, 0.32 + a.sin() * r))
        .collect();
    b.shape(&teeth, Tone::Smoke);
    b.disc(-0.5, 0.32, 0.1, Tone::Roof);
    b.bar(&[(-1.4, 0.2), (0.3, 0.2)], 0.2, Tone::Autumn);
    b.disc(0.32, 0.2, 0.125, Tone::Sand);
    for x in [-1.1, 0.06] {
        b.bar(&[(x, -0.1), (x, 0.06)], 0.07, Tone::Wood);
    }
    for (row, count) in [4, 3, 2].into_iter().enumerate() {
        for i in 0..count {
            let (x, y) = (0.72 + row as f32 * 0.15 + i as f32 * 0.3, 0.02 + row as f32 * 0.26);
            b.disc(x, y, 0.15, Tone::Sand);
            b.spot(x, y, 0.06, 0.06, Tone::Autumn);
        }
    }
}

/// A shipyard: a crane above a hull that is not finished.
pub fn shipyard(b: &mut Brush) {
    b.sea(0.55, -0.1, 1.35, 0.26);
    b.plate(-1.7, -0.14, 2.5, 0.14, Tone::Rock);
    for s in [0.0, 0.14] {
        b.bar(&[(-1.5 + s * 1.5, 0.0), (-1.3 + s, 2.0)], 0.07, Tone::Gold);
        b.bar(&[(1.5 - s * 1.5, -0.1), (1.3 - s, 2.0)], 0.07, Tone::Gold);
    }
    b.girder(-1.65, 2.02, 3.3, 0.26, Tone::Gold);
    b.block(-0.12, 1.84, 0.4, 0.26, Tone::Roof);
    for x in [-0.02, 0.18] {
        b.line(&[(x, 1.84), (x, 1.34)], 0.8, Tone::Ink);
    }
    b.block(-0.28, 1.06, 0.74, 0.3, Tone::Iron);
    // The hull; its ribs still show at the bow.
    for (x, w) in [(0.45, 0.0), (0.63, 0.05), (0.81, 0.1), (0.98, 0.16)] {
        b.curve(&[(x - 0.06, 0.18 + w), (x + 0.04, 0.5), (x + 0.1, 0.94)], 1.9, Tone::Ink);
    }
    b.curve(&[(0.3, 0.16), (0.8, 0.18), (1.04, 0.42), (1.18, 0.96)], 2.4, Tone::Ink);
    b.line(&[(0.3, 0.88), (1.18, 0.96)], 1.6, Tone::Ink);
    b.shape(&[(-1.1, 0.82), (0.38, 0.86), (0.38, 0.5), (0.3, 0.16), (-0.84, 0.16), (-1.06, 0.4)], Tone::Blue);
    b.flat(&[(-1.02, 0.36), (0.33, 0.36), (0.29, 0.185), (-0.83, 0.185)], Tone::Roof);
    b.block(-0.98, 0.84, 0.42, 0.34, Tone::Snow);
    for x in [-0.6, -0.1, 0.4, 0.8] {
        b.line(&[(x, 0.0), (x, 0.17)], 2.4, Tone::Wood);
    }
    b.spot(0.37, 0.46, 0.06, 0.06, Tone::Gold);
}

/// A gasometer in its frame.
pub fn gasometer(b: &mut Brush) {
    b.ground(0.0, 0.0, 1.3, 0.24, Tone::Dune);
    b.line(&arc((0.0, 1.62), 1.02, 0.14, 0.0, PI, 16), 1.5, Tone::Ink);
    b.cylinder(0.0, 0.0, 1.84, 0.5, Tone::Iron);
    b.cylinder(0.0, 0.5, 1.6, 0.56, Tone::Roof);
    b.soft(
        &[
            (-0.8, 1.06),
            (-0.45, 1.24),
            (0.0, 1.3),
            (0.45, 1.24),
            (0.8, 1.06),
            (0.45, 0.94),
            (0.0, 0.9),
            (-0.45, 0.94),
        ],
        Tone::Roof,
    );
    b.line(&arc((0.0, 0.3), 0.92, 0.18, PI, TAU, 14), 0.7, Tone::Ink);
    for y in [0.9, 1.62] {
        b.line(&arc((0.0, y), 1.02, 0.18, PI, TAU, 16), 1.5, Tone::Ink);
    }
    for i in 0..6 {
        let a = PI + i as f32 * PI / 5.0;
        let (x, y) = (a.cos() * 1.02, a.sin() * 0.18);
        b.bar(&[(x, y), (x, y + 1.66)], 0.06, if i > 3 { Tone::Coal } else { Tone::DarkRock });
    }
}

/// A brewery with its copper kettles.
pub fn brewery(b: &mut Brush) {
    b.chimney(1.2, 0.3, 0.26, 1.7, Tone::Roof, None);
    b.smoke(1.2, 2.08, 0.6, Tone::Smoke);
    b.block(-1.4, 0.0, 0.95, 1.5, Tone::Roof);
    b.shape(&[(-1.5, 1.48), (-0.35, 1.48), (-0.92, 2.0)], Tone::DarkRock);
    b.block(-0.45, 0.0, 1.85, 1.0, Tone::Roof);
    b.plate(-0.45, 0.98, 1.92, 0.12, Tone::Wall);
    // The kettles behind a wide window.
    b.plate(-0.3, 0.12, 1.3, 0.76, Tone::Ice);
    for x in [0.03, 0.66] {
        b.bar(&[(x, 0.5), (x, 0.84)], 0.06, Tone::Autumn);
        b.dome(x, 0.42, 0.25, 0.26, Tone::Autumn);
        b.block(x - 0.25, 0.14, 0.5, 0.29, Tone::Autumn);
    }
    // A mug as the sign.
    b.disc(-0.93, 1.02, 0.36, Tone::Wall);
    b.curve(&[(-0.78, 1.1), (-0.66, 1.08), (-0.67, 0.92), (-0.78, 0.9)], 1.6, Tone::Ink);
    b.plate(-1.1, 0.82, 0.32, 0.34, Tone::Gold);
    b.puffs(&[(-1.08, 1.17, 0.06), (-0.94, 1.2, 0.07), (-0.8, 1.17, 0.06)], Tone::Snow);
    b.dome(-0.93, 0.0, 0.2, 0.46, Tone::Wood);
    for (x, y) in [(1.0, 0.08), (1.38, 0.08), (1.19, 0.4)] {
        b.disc(x, y, 0.18, Tone::Earth);
        b.line(&arc((x, y), 0.12, 0.12, 0.0, TAU, 12), 0.7, Tone::Ink);
        b.spot(x, y, 0.035, 0.035, Tone::Ink);
    }
}

/// A chemical plant that poisons the river.
pub fn chemical_plant(b: &mut Brush) {
    b.chimney(-1.25, 0.2, 0.28, 1.9, Tone::Snow, Some(Tone::DarkLeaf));
    b.smoke(-1.25, 2.16, 0.8, Tone::Purple);
    b.chimney(-0.82, 0.2, 0.26, 1.4, Tone::Snow, Some(Tone::DarkLeaf));
    b.smoke(-0.82, 1.64, 0.7, Tone::Marsh);
    for x in [0.62, 1.22] {
        for s in [-0.2, 0.2] {
            b.line(&[(x + s, 0.1), (x + s, 0.7)], 1.6, Tone::Ink);
        }
        b.disc(x, 0.82, 0.29, Tone::Gold);
        b.flat(
            &[arc((x, 0.82), 0.265, 0.265, -1.3, 1.1, 10), arc((x, 0.82), 0.1, 0.26, 1.1, -1.3, 8)].concat(),
            Tone::Autumn,
        );
    }
    b.bar(&[(0.62, 1.14), (0.62, 1.36), (1.22, 1.36), (1.22, 1.14)], 0.05, Tone::DarkLeaf);
    b.cylinder(0.12, 0.2, 0.46, 1.15, Tone::Ice);
    b.bar(&[(0.12, 1.4), (0.12, 1.56), (0.9, 1.56), (0.9, 1.38)], 0.05, Tone::Roof);
    b.block(-1.5, 0.1, 1.35, 0.74, Tone::Wall);
    b.plate(-1.56, 0.82, 1.47, 0.1, Tone::DarkLeaf);
    b.windows((-1.46, 0.4), (0.98, 0.34), 4, 1, Tone::Deep);
    b.plate(-1.6, -0.06, 3.15, 0.2, Tone::Rock);
    b.ground(0.2, -0.38, 1.65, 0.19, Tone::Sea);
    b.soft_flat(
        &[(0.2, -0.3), (0.75, -0.24), (1.3, -0.36), (1.45, -0.46), (0.7, -0.5), (0.1, -0.42)],
        Tone::Purple,
    );
    b.flat(&[(0.56, 0.0), (0.76, 0.0), (0.84, -0.34), (0.48, -0.34)], Tone::Purple);
    b.disc(0.66, 0.02, 0.14, Tone::Coal);
    b.flat(&arc((0.66, 0.02), 0.09, 0.09, PI, TAU, 8), Tone::Purple);
}

/// A factory that was given up long ago.
pub fn ruin(b: &mut Brush) {
    b.ground(0.0, 0.0, 1.7, 0.16, Tone::Marsh);
    b.shape(&[(0.94, 0.0), (1.26, 0.0), (1.2, 1.2), (1.14, 1.06), (1.08, 1.32), (1.0, 1.16)], Tone::Earth);
    b.flat(&[(1.12, 0.03), (1.235, 0.03), (1.18, 1.14), (1.12, 1.02)], Tone::DarkEarth);
    // What is left of the roof.
    for (x, y) in [(0.02, 0.86), (0.42, 0.72)] {
        b.line(&[(x, 0.6), (x, y + 0.3), (x + 0.42, y)], 1.3, Tone::Ink);
    }
    b.shape(&[(-1.0, 0.8), (-0.42, 0.8), (-0.42, 0.9), (-1.0, 1.3)], Tone::DarkRock);
    let wall = [
        (-1.5, 0.0),
        (0.9, 0.0),
        (0.9, 0.52),
        (0.74, 0.44),
        (0.6, 0.66),
        (0.4, 0.62),
        (0.24, 0.84),
        (0.0, 0.72),
        (-0.2, 0.86),
        (-1.0, 0.86),
        (-1.0, 1.1),
        (-1.16, 1.24),
        (-1.26, 1.1),
        (-1.5, 1.36),
    ];
    b.shape(&wall, Tone::Earth);
    b.flat(&[(0.56, 0.03), (0.87, 0.03), (0.87, 0.47), (0.73, 0.4), (0.58, 0.62)], Tone::DarkEarth);
    for (x, y) in [(-1.4, 0.72), (-0.82, 0.36), (-0.36, 0.36), (0.1, 0.36)] {
        b.patch(x, y, 0.3, 0.28, Tone::Ink);
        b.flat(&[(x, y), (x + 0.15, y), (x + 0.05, y + 0.12), (x, y + 0.24)], Tone::Ice);
    }
    b.patch(-1.34, 0.0, 0.3, 0.46, Tone::Ink);
    b.bar(&[(-1.4, 0.12), (-0.98, 0.34)], 0.06, Tone::Wood);
    b.bar(&[(-1.4, 0.34), (-0.98, 0.14)], 0.06, Tone::Wood);
    for (x, y, r) in
        [(-0.98, 0.86, 0.12), (-0.94, 0.68, 0.09), (-0.96, 0.52, 0.07), (0.42, 0.58, 0.1), (0.46, 0.42, 0.07)]
    {
        b.spot(x, y, r, r * 0.9, Tone::DarkLeaf);
    }
    b.tree(0.66, -0.02, 0.95);
    for (x, s) in [(1.42, 0.13), (1.2, 0.09), (-0.5, 0.1)] {
        b.shape(&[(x - s, -0.06), (x + s, -0.06), (x + s * 0.7, s), (x - s * 0.4, s * 1.2)], Tone::Roof);
    }
    for x in [-1.5, -0.2, 0.25, 1.0] {
        b.line(&[(x, -0.1), (x - 0.06, 0.1)], 1.1, Tone::DarkLeaf);
        b.line(&[(x + 0.04, -0.1), (x + 0.09, 0.12)], 1.1, Tone::DarkLeaf);
    }
}
