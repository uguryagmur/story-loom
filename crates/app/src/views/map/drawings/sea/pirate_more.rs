//! More of the pirates: from the rum to the boarding of a ship.

use super::pen::{Art, Pen};
use super::ship_props::{FINE, Hand, Hat};
use crate::theme::Tone;

/// The drawings from 9 on.
pub fn more(mut p: Pen, n: usize) -> Art {
    let mut h = Hand::new(&mut p).bold(if n == 15 { 1.5 } else { 1.15 });
    match n {
        // A barrel of rum, a bottle and a mug.
        9 => {
            h.soft(
                &[
                    (-0.5, -1.5),
                    (0.5, -1.5),
                    (0.72, -1.1),
                    (0.76, -0.75),
                    (0.72, -0.4),
                    (0.5, 0.0),
                    (-0.5, 0.0),
                    (-0.72, -0.4),
                    (-0.76, -0.75),
                    (-0.72, -1.1),
                ],
                Tone::Wood,
            );
            h.smear(
                &[
                    (0.3, -1.47),
                    (0.5, -1.45),
                    (0.68, -1.1),
                    (0.72, -0.75),
                    (0.68, -0.4),
                    (0.5, -0.05),
                    (0.3, -0.03),
                    (0.42, -0.75),
                ],
                Tone::DarkEarth,
            );
            for x in [-0.36, 0.0, 0.36] {
                h.curve(&[(x * 0.8, -1.46), (x * 1.15, -0.75), (x * 0.8, -0.04)], FINE, Tone::Ink);
            }
            for (y, w) in [(-1.24, 0.66), (-0.28, 0.66)] {
                h.curve(&[(-w, y), (0.0, y + 0.06), (w, y)], 0.17, Tone::Ink);
                h.curve(&[(-w, y), (0.0, y + 0.06), (w, y)], 0.1, Tone::Iron);
            }
            h.oval(0.0, -1.52, (0.5, 0.1), Tone::Earth);
            h.skull(0.0, -0.76, 0.5);
            let bottle = [
                (0.9, 0.08),
                (0.9, -0.62),
                (1.02, -0.78),
                (1.02, -1.1),
                (1.18, -1.1),
                (1.18, -0.78),
                (1.3, -0.62),
                (1.3, 0.08),
            ];
            h.poly(&bottle, Tone::DarkLeaf);
            h.plain(&[(1.17, -0.6), (1.27, -0.6), (1.27, 0.05), (1.17, 0.05)], Tone::Pine);
            h.block(0.91, -0.46, 0.38, 0.28, Tone::Wall);
            h.block(1.03, -1.22, 0.14, 0.14, Tone::Dune);
            h.hose(&[(-0.95, -0.36), (-0.72, -0.32), (-0.72, -0.08), (-0.95, -0.04)], 0.06, Tone::Iron);
            h.poly(&[(-1.4, -0.46), (-0.94, -0.46), (-0.9, 0.08), (-1.44, 0.08)], Tone::Iron);
            h.cloud(&[(-1.32, -0.5, 0.1), (-1.16, -0.55, 0.12), (-1.01, -0.5, 0.1)], Tone::Snow);
        }
        // The cove: a ship hides behind a gate of rock.
        10 => {
            let rock = [
                (-1.6, 0.1),
                (-1.55, -0.6),
                (-1.3, -0.95),
                (-1.15, -1.5),
                (-0.6, -1.72),
                (-0.1, -1.95),
                (0.5, -1.8),
                (1.0, -1.55),
                (1.25, -1.0),
                (1.55, -0.7),
                (1.65, 0.1),
            ];
            h.palm(-0.75, -1.6, 0.75, -0.15);
            h.palm(0.62, -1.7, 0.6, 0.15);
            h.poly(&rock, Tone::Rock);
            h.plain(
                &[
                    (0.5, -1.77),
                    (0.98, -1.53),
                    (1.23, -0.98),
                    (1.52, -0.68),
                    (1.62, 0.1),
                    (1.0, 0.1),
                    (0.95, -0.8),
                ],
                Tone::DarkRock,
            );
            let gate = [
                (-0.95, 0.1),
                (-0.95, -0.6),
                (-0.72, -1.1),
                (-0.2, -1.42),
                (0.35, -1.36),
                (0.82, -1.0),
                (0.98, -0.5),
                (1.0, 0.1),
            ];
            h.poly(&gate, Tone::Coal);
            h.plain(
                &[
                    (-0.72, 0.1),
                    (-0.7, -0.55),
                    (-0.5, -0.95),
                    (-0.12, -1.18),
                    (0.3, -1.14),
                    (0.64, -0.88),
                    (0.76, -0.48),
                    (0.78, 0.1),
                ],
                Tone::Foam,
            );
            h.to(0.0, 0.04, 0.5, 0.0).brig(Tone::DarkEarth, Tone::Coal, Tone::Lava);
            h.line(&[(-1.35, -0.55), (-1.2, -0.75), (-1.22, -0.35)], FINE, Tone::Ink);
            h.line(&[(-0.8, -1.35), (-0.55, -1.5)], FINE, Tone::Ink);
            h.line(&[(1.2, -0.6), (1.32, -0.35), (1.25, -0.15)], FINE, Tone::Ink);
            h.stone(-1.25, 0.05, 0.28);
            h.stone(1.3, 0.08, 0.25);
            h.sea(-1.8, 1.8, 0.1);
        }
        // The empty gallows on the shore, as a warning.
        11 => {
            h.soft(
                &[
                    (-1.35, 0.3),
                    (-1.0, 0.02),
                    (-0.3, -0.1),
                    (0.5, -0.08),
                    (1.1, 0.06),
                    (1.35, 0.3),
                    (0.0, 0.42),
                ],
                Tone::Sand,
            );
            h.bar((-0.62, 0.0), (-0.62, -2.1), 0.15, Tone::Wood);
            h.bar((-0.6, -1.5), (-0.12, -1.98), 0.1, Tone::Wood);
            h.bar((-0.85, -2.05), (0.75, -2.05), 0.15, Tone::Wood);
            h.line(&[(0.48, -1.98), (0.48, -1.5)], 0.1, Tone::Ink);
            h.line(&[(0.48, -1.98), (0.48, -1.5)], 0.05, Tone::Dune);
            let noose = [
                (0.48, -1.46),
                (0.3, -1.26),
                (0.34, -1.02),
                (0.48, -0.94),
                (0.62, -1.02),
                (0.66, -1.26),
                (0.48, -1.46),
            ];
            h.hose(&noose, 0.05, Tone::Dune);
            h.bar((0.48, -1.62), (0.48, -1.42), 0.12, Tone::Dune);
            h.block(-0.2, -0.5, 1.15, 0.1, Tone::Earth);
            for x in [-0.08, 0.76] {
                h.block(x, -0.4, 0.1, 0.42, Tone::Wood);
            }
            h.block(-0.42, -0.24, 0.28, 0.26, Tone::Earth);
            // A crow waits on the beam.
            h.soft(
                &[
                    (-0.56, -2.24),
                    (-0.3, -2.5),
                    (-0.02, -2.66),
                    (0.16, -2.6),
                    (0.14, -2.4),
                    (-0.05, -2.24),
                    (-0.3, -2.18),
                ],
                Tone::Ink,
            );
            h.plain(&[(0.12, -2.64), (0.4, -2.5), (0.12, -2.46)], Tone::Ink);
            h.dot(0.08, -2.56, 0.03, Tone::Snow);
            h.line(&[(-0.16, -2.26), (-0.14, -2.1)], 0.04, Tone::Ink);
            h.skull(1.0, -0.04, 0.3);
            h.sea(-1.5, 1.5, 0.3);
        }
        // Somebody has to walk the plank.
        12 => {
            let side = [(-1.6, -0.95), (-0.55, -0.95), (-0.68, 0.1), (-1.6, 0.1)];
            h.person((-1.0, -0.95), 0.85, Tone::Roof, Hat::Tricorn, [(-0.3, -0.5), (0.34, -0.66)]);
            h.cutlass(-0.72, -1.52, 0.42, 1.3);
            h.bar((-0.95, -0.9), (0.95, -0.84), 0.09, Tone::Sand);
            h.poly(&side, Tone::Wood);
            h.line(&[(-1.58, -0.65), (-0.6, -0.65)], FINE, Tone::Ink);
            h.line(&[(-1.58, -0.3), (-0.65, -0.3)], FINE, Tone::Ink);
            h.block(-1.3, -0.56, 0.3, 0.24, Tone::Ink);
            h.bar((-1.6, -0.95), (-0.52, -0.95), 0.1, Tone::Gold);
            h.person((0.62, -0.88), 0.9, Tone::Snow, Hat::Hair, [(-0.1, -0.44), (0.1, -0.44)]);
            h.bar((0.5, -1.28), (0.74, -1.28), 0.06, Tone::Dune);
            h.bar((0.5, -1.69), (0.74, -1.69), 0.06, Tone::Lava);
            h.poly(&[(0.5, 0.1), (0.62, -0.22), (0.9, -0.38), (0.86, 0.1)], Tone::Iron);
            h.poly(&[(1.1, 0.1), (1.18, -0.1), (1.36, -0.2), (1.33, 0.1)], Tone::Iron);
            h.sea(-1.75, 1.6, 0.06);
        }
        // A spyglass of brass.
        13 => {
            let mut h = h.to(0.0, 0.0, 1.0, -0.42);
            for (x, w, r, color) in
                [(-1.35, 0.8, 0.2, Tone::Gold), (-0.6, 0.85, 0.28, Tone::Gold), (0.2, 1.1, 0.37, Tone::Wood)]
            {
                h.poly(&[(x, -r), (x + w, -r), (x + w, r), (x, r)], color);
                let dark = if color == Tone::Gold { Tone::Autumn } else { Tone::DarkEarth };
                h.patch(x + 0.03, r * 0.3, w - 0.06, r * 0.62, dark);
                h.patch(x + 0.03, -r * 0.62, w - 0.06, r * 0.24, Tone::Sand);
            }
            for (x, r) in [(-1.42, 0.26), (-0.62, 0.32), (0.2, 0.41), (1.22, 0.45)] {
                h.poly(&[(x - 0.08, -r), (x + 0.08, -r), (x + 0.08, r), (x - 0.08, r)], Tone::Gold);
            }
            h.oval(1.33, 0.0, (0.13, 0.42), Tone::Ice);
            h.line(&[(1.32, -0.24), (1.28, 0.02)], 0.05, Tone::Snow);
        }
        // A haven of pirates: huts on stilts, a tower, a landing stage.
        14 => {
            for (x, high) in [
                (-1.35, 0.75),
                (-0.95, 0.75),
                (-0.55, 0.75),
                (-0.05, 1.0),
                (0.4, 1.0),
                (0.9, 0.6),
                (1.4, 0.6),
            ] {
                h.bar((x, 0.1), (x, -high), 0.07, Tone::Wood);
            }
            h.bar((-0.05, -0.1), (0.4, -0.6), 0.04, Tone::Wood);
            h.bar((0.4, -0.1), (-0.05, -0.6), 0.04, Tone::Wood);
            // The lookout.
            h.block(-0.1, -1.5, 0.55, 0.55, Tone::Earth);
            h.block(0.06, -1.4, 0.22, 0.2, Tone::Ink);
            h.poly(&[(-0.25, -1.5), (0.6, -1.5), (0.18, -1.95)], Tone::Dune);
            h.bar((0.18, -1.92), (0.18, -2.5), 0.04, Tone::Wood);
            h.poly(&[(0.2, -2.5), (0.82, -2.44), (0.78, -2.05), (0.2, -2.08)], Tone::Coal);
            h.skull(0.5, -2.26, 0.27);
            // The tavern.
            h.block(-1.35, -1.15, 0.85, 0.6, Tone::Earth);
            h.block(-1.05, -0.95, 0.24, 0.4, Tone::Ink);
            h.block(-0.74, -0.95, 0.14, 0.16, Tone::Gold);
            h.poly(&[(-1.55, -1.1), (-0.32, -1.1), (-0.6, -1.6), (-1.25, -1.6)], Tone::Roof);
            h.line(&[(-1.1, -1.55), (-1.25, -1.15)], FINE, Tone::Ink);
            h.line(&[(-0.75, -1.55), (-0.62, -1.15)], FINE, Tone::Ink);
            // A hut, and the stage in front of all.
            h.block(0.88, -0.98, 0.56, 0.45, Tone::Wall);
            h.block(1.07, -0.82, 0.2, 0.28, Tone::Ink);
            h.poly(&[(0.72, -0.94), (1.6, -0.94), (1.38, -1.34), (0.94, -1.34)], Tone::Dune);
            h.block(-1.6, -0.56, 3.25, 0.12, Tone::Sand);
            h.bar((0.62, 0.1), (0.62, -0.5), 0.05, Tone::Wood);
            h.disc(-0.3, -0.68, 0.11, Tone::Wood);
            h.soft(&[(-1.2, -0.16), (-0.75, -0.1), (-0.3, -0.16), (-0.42, 0.18), (-1.08, 0.18)], Tone::Roof);
            h.sea(-1.8, 1.8, 0.08);
        }
        // Pirates board a merchant ship.
        _ => {
            board_ship(&mut h.to(-1.15, 0.0, 1.0, 0.0), Tone::DarkEarth, Tone::Coal);
            board_ship(&mut h.to(1.15, 0.0, 1.0, 0.0).mirrored(), Tone::Autumn, Tone::Snow);
            h.skull(-1.36, -1.72, 0.42);
            h.bar((-0.62, -0.78), (0.66, -0.78), 0.07, Tone::Sand);
            h.person((-0.3, -0.8), 0.62, Tone::Lava, Hat::Scarf(Tone::Gold), [(-0.3, -0.5), (0.34, -0.86)]);
            h.cutlass(-0.08, -1.35, 0.3, 0.5);
            h.person((0.88, -0.66), 0.62, Tone::Blue, Hat::Hair, [(-0.34, -0.8), (0.3, -0.5)]);
            h.cutlass(0.67, -1.17, 0.3, -0.5);
            // One of them comes by rope.
            h.line(&[(-1.3, -2.48), (-0.05, -2.01), (0.2, -1.75)], 0.05, Tone::Ink);
            let mut flying = h.to(0.3, -1.45, 1.0, -0.5);
            flying.person((0.0, 0.0), 0.6, Tone::Roof, Hat::Scarf(Tone::Snow), [(-0.06, -1.1), (0.34, -0.6)]);
            h.sea(-2.3, 2.3, 0.04);
        }
    }
    p.done()
}

/// Half of a battle: a ship with one mast, its bow on the right.
fn board_ship(h: &mut Hand, hull: Tone, cloth: Tone) {
    h.mast(-0.15, -0.5, -2.5);
    h.sail(-0.2, -2.3, -0.95, 0.66, cloth);
    h.poly(
        &[
            (-1.05, -1.0),
            (-0.6, -0.95),
            (-0.55, -0.62),
            (0.3, -0.62),
            (0.72, -0.86),
            (0.62, 0.12),
            (-0.9, 0.12),
        ],
        hull,
    );
    h.line(&[(-0.98, -0.5), (0.68, -0.44)], 0.06, Tone::Gold);
    h.row((-0.62, -0.22), (0.36, -0.2), 3, 0.16, Tone::Ink);
}
