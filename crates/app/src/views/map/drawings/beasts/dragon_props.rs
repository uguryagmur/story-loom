//! What dragons and their kin have in common: heads, and wings of skin or feathers.

use super::monster_props::{Hand, Node, dark};
use crate::theme::Tone;

/// A dragon out of tubes, whose head at this place looks to the left.
pub fn drake(h: &mut Hand, color: Tone, head: (f32, f32, f32), tubes: &[&[Node]]) {
    let (x, y, s) = head;
    let on = |nodes: &[Node]| nodes.iter().map(|n| (x + n.0 * s, y + n.1 * s, n.2 * s)).collect::<Vec<_>>();
    for horn in [
        [(0.0, -0.1), (0.3, -0.36), (0.6, -0.44), (0.16, 0.06)],
        [(0.08, 0.0), (0.4, -0.14), (0.66, -0.12), (0.12, 0.16)],
    ] {
        h.plate(Tone::Sand, &horn.map(|(a, b)| (x + a * s, y + b * s)));
    }
    let skull = on(&[(0.06, 0.0, 0.2), (-0.14, -0.02, 0.19), (-0.42, 0.04, 0.12), (-0.64, 0.05, 0.1)]);
    let jaw = on(&[(0.0, 0.1, 0.13), (-0.3, 0.22, 0.07), (-0.54, 0.24, 0.045)]);
    let all = [tubes, &[&jaw[..], &skull]].concat();
    h.beast(color, &all, &[]);
    h.ink(&[(x - 0.66 * s, y + 0.15 * s), (x - 0.4 * s, y + 0.16 * s), (x - 0.12 * s, y + 0.12 * s)]);
    h.dot(Tone::Gold, x - 0.14 * s, y - 0.06 * s, 0.075 * s);
    h.dot(Tone::Ink, x - 0.15 * s, y - 0.06 * s, 0.035 * s);
    h.dot(Tone::Ink, x - 0.64 * s, y + 0.01 * s, 0.025 * s);
}

/// The tips of the fingers in the wing of a dragon, and how deep the skin hangs between them.
const TIPS: [(f32, f32); 4] = [(1.2, -1.3), (1.36, -0.7), (1.14, -0.16), (0.44, 0.06)];
const WRIST: (f32, f32) = (0.16, -1.0);

/// A wing of skin that grows from this place, up and to the right.
pub fn bat_wing(h: &mut Hand, place: [f32; 4], bone: Tone, skin: Tone) {
    let [x, y, wide, high] = place;
    h.go(x, y, wide, high);
    let mut edge = vec![(-0.1, 0.0), (-0.06, -0.55), WRIST, (0.6, -1.3)];
    for k in 0..3 {
        let (a, b) = (TIPS[k], TIPS[k + 1]);
        let pull = ((a.0 + b.0) / 2.0 * 0.66 + WRIST.0 * 0.34, (a.1 + b.1) / 2.0 * 0.78 + WRIST.1 * 0.22);
        edge.extend((0..6).map(|i| i as f32 / 6.0).map(|t| {
            let u = 1.0 - t;
            let on = |a: f32, m: f32, b: f32| a * u * u + m * 2.0 * t * u + b * t * t;
            (on(a.0, pull.0, b.0), on(a.1, pull.1, b.1))
        }));
    }
    edge.push(TIPS[3]);
    h.plate(skin, &edge);
    for (tx, ty) in &TIPS[1..3] {
        h.ink(&[WRIST, ((WRIST.0 + tx) * 0.52, (WRIST.1 + ty) * 0.53), (*tx, *ty)]);
    }
    h.beast(
        bone,
        &[&[
            (-0.02, 0.0, 0.1),
            (-0.02, -0.5, 0.06),
            (WRIST.0, WRIST.1, 0.055),
            (0.6, -1.3, 0.035),
            (1.16, -1.3, 0.012),
        ]],
        &[],
    );
    h.go(0.0, 0.0, 1.0, 1.0);
}

/// A wing of feathers that grows from this place, up and to the right.
pub fn feather_wing(h: &mut Hand, place: [f32; 4], color: Tone, cover: Tone) {
    let [x, y, wide, high] = place;
    h.go(x, y, wide, high);
    let tips = [(1.16, -1.5), (1.3, -1.2), (1.32, -0.92), (1.22, -0.64), (1.04, -0.38), (0.8, -0.16)];
    let mut edge = vec![(-0.16, 0.0), (-0.16, -0.5), (0.06, -0.95), (0.5, -1.3)];
    for (k, (tx, ty)) in tips.into_iter().enumerate() {
        edge.extend([(tx, ty), (tx - 0.26, ty + 0.2 - k as f32 * 0.01)]);
    }
    edge.push((0.3, 0.1));
    h.plate(color, &edge);
    for (tx, ty) in &tips[1..] {
        h.ink(&[(tx * 0.5 - 0.02, ty * 0.66 - 0.16), (tx - 0.24, ty - 0.06)]);
    }
    h.patch(
        cover,
        &[
            (-0.12, -0.02),
            (-0.1, -0.5),
            (0.1, -0.88),
            (0.52, -1.2),
            (0.56, -0.92),
            (0.44, -0.5),
            (0.22, -0.02),
        ],
    );
    h.patch(
        dark(cover),
        &[(0.52, -1.1), (0.56, -0.9), (0.44, -0.5), (0.22, -0.04), (0.14, -0.2), (0.36, -0.6)],
    );
    h.go(0.0, 0.0, 1.0, 1.0);
}

/// Flames from this foot, as high as `high`.
pub fn fire(h: &mut Hand, x: f32, y: f32, high: f32) {
    for (s, color) in [(1.0, Tone::Lava), (0.66, Tone::Autumn), (0.36, Tone::Gold)] {
        let s = s * high;
        let edge = h.soft(&[
            (x, y),
            (x - 0.34 * s, y - 0.12 * s),
            (x - 0.36 * s, y - 0.5 * s),
            (x - 0.2 * s, y - 0.44 * s),
            (x - 0.02 * s, y - s),
            (x + 0.14 * s, y - 0.54 * s),
            (x + 0.3 * s, y - 0.66 * s),
            (x + 0.34 * s, y - 0.14 * s),
        ]);
        if color == Tone::Lava {
            h.whole(color, &[edge]);
        } else {
            h.fill(color, &edge);
        }
    }
}
