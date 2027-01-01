//! What lies about in a harbour: boats, quays, crates and barrels.

use super::monster_props::{Hand, dark};
use crate::theme::Tone;

/// A quay of stone; `x` and `y` are its upper left corner.
pub fn quay(h: &mut Hand, x: f32, y: f32, wide: f32, high: f32) {
    h.block(Tone::Rock, x, y, wide, high);
    h.slab(Tone::DarkRock, x + wide * 0.86, y, wide * 0.14 - h.w * 0.5, high);
    let rows = (high / 0.17).round().max(1.0);
    for row in 1..rows as usize {
        let at = y + row as f32 / rows * high;
        h.ink(&[(x, at), (x + wide, at)]);
    }
    for i in 0..(wide / 0.42) as usize {
        let row = i % rows as usize;
        let at = x + 0.24 + i as f32 * 0.42;
        h.ink(&[(at, y + row as f32 / rows * high), (at, y + (row + 1) as f32 / rows * high)]);
    }
    h.block(Tone::Wall, x - 0.04, y - 0.07, wide + 0.08, 0.1);
}

/// An open boat around the middle of its water line.
pub fn boat(h: &mut Hand, x: f32, y: f32, s: f32, color: Tone) {
    let on = |a: f32, b: f32| (x + a * s, y + b * s);
    h.plate(dark(color), &[on(-0.56, -0.24), on(0.0, -0.3), on(0.56, -0.24), on(0.0, -0.1)]);
    let edge = h.soft(&[
        on(-0.62, -0.3),
        on(-0.3, -0.18),
        on(0.3, -0.18),
        on(0.62, -0.28),
        on(0.44, 0.08),
        on(0.2, 0.14),
        on(-0.2, 0.14),
        on(-0.42, 0.08),
    ]);
    h.whole(color, &[edge]);
    h.ink(&[on(-0.48, -0.06), on(0.0, 0.0), on(0.48, -0.06)]);
}

/// A boat with one mast and two sails.
pub fn sailing_boat(h: &mut Hand, x: f32, y: f32, s: f32, sail: Tone) {
    let on = |a: f32, b: f32| (x + a * s, y + b * s);
    h.pole(Tone::Wood, 0.02, &[on(0.0, -0.1), on(0.0, -1.24)]);
    h.plate(sail, &[on(0.06, -1.16), on(0.06, -0.34), on(0.56, -0.34)]);
    h.plate(Tone::Snow, &[on(-0.06, -1.04), on(-0.06, -0.34), on(-0.46, -0.34)]);
    boat(h, x, y, s, Tone::Wood);
}

/// A barrel that stands on this point.
pub fn barrel(h: &mut Hand, x: f32, y: f32, s: f32) {
    let on = |a: f32, b: f32| (x + a * s, y + b * s);
    let edge =
        h.soft(&[on(-0.3, 0.0), on(-0.4, -0.5), on(-0.3, -1.0), on(0.3, -1.0), on(0.4, -0.5), on(0.3, 0.0)]);
    h.whole(Tone::Wood, &[edge]);
    for b in [-0.24, -0.76] {
        h.stroke(Tone::Iron, 1.0, &[on(-0.36, b), on(0.36, b)]);
    }
}

/// A crate that stands on this point.
pub fn crate_box(h: &mut Hand, x: f32, y: f32, s: f32) {
    h.block(Tone::Earth, x - s * 0.5, y - s, s, s);
    h.ink(&[(x - s * 0.5, y - s), (x + s * 0.5, y)]);
    h.ink(&[(x + s * 0.5, y - s), (x - s * 0.5, y)]);
}

/// A house with a gable to the front; `x` is the middle of its foot.
pub fn gable(h: &mut Hand, x: f32, y: f32, wide: f32, high: f32, wall: Tone, roof: Tone) {
    let w = wide / 2.0;
    h.plate(wall, &[(x - w, y), (x - w, y - high), (x, y - high - w * 1.1), (x + w, y - high), (x + w, y)]);
    h.slab(dark(wall), x + w * 0.5, y - high, w * 0.5 - h.w * 0.5, high);
    let top = y - high - w * 1.1;
    h.plate(
        roof,
        &[
            (x, top - 0.1),
            (x + w * 1.24, y - high + w * 0.16),
            (x + w * 1.1, y - high + w * 0.34),
            (x, top + 0.14),
            (x - w * 1.1, y - high + w * 0.34),
            (x - w * 1.24, y - high + w * 0.16),
        ],
    );
}

/// Windows in rows and columns; `x` and `y` are the middle of the first.
pub fn windows(h: &mut Hand, x: f32, y: f32, step: (f32, f32), count: (usize, usize), size: (f32, f32)) {
    for row in 0..count.1 {
        for k in 0..count.0 {
            let (x, y) = (x + k as f32 * step.0, y + row as f32 * step.1);
            h.slab(Tone::Ink, x - size.0 / 2.0, y - size.1 / 2.0, size.0, size.1);
        }
    }
}
