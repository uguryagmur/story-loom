//! What stands on the chart: hills, woods, houses, ships, and what lives where the map ends.

use super::{
    super::parchment::{INK, Point, chance, line, noise, ring, tint, triangle},
    LEAF, ROOF, WATER,
};
use image::RgbImage;
use std::f32::consts::TAU;

/// A soft way through all the points, in small steps.
fn bent(points: &[Point]) -> Vec<Point> {
    const STEPS: i32 = 10;
    let last = points.len() - 1;
    let mut way = vec![points[0]];
    for i in 0..last {
        let (a, b, c, d) = (points[i.saturating_sub(1)], points[i], points[i + 1], points[(i + 2).min(last)]);
        way.extend((1..=STEPS).map(|step| {
            let t = step as f32 / STEPS as f32;
            [0, 1].map(|k| {
                let (one, two) = (c[k] - a[k], 2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]);
                b[k] + 0.5 * t * (one + t * (two + t * (3.0 * (b[k] - c[k]) + d[k] - a[k])))
            })
        }));
    }
    way
}
pub fn curve(img: &mut RgbImage, points: &[Point], width: f32, ink: f32) {
    for pair in bent(points).windows(2) {
        line(img, pair[0], pair[1], width, ink);
    }
}
/// Covers what is behind a sign, between two lines given for every column.
fn cover(
    img: &mut RgbImage,
    from: f32,
    to: f32,
    top: impl Fn(f32) -> f32,
    bottom: f32,
    color: [f32; 3],
    ink: f32,
) {
    for x in from as i32..=to as i32 {
        for y in top(x as f32) as i32..=bottom as i32 {
            tint(img, x, y, color, ink);
        }
    }
}

pub fn hill(img: &mut RgbImage, [x, y]: Point, size: f32) {
    let top = |px: f32| {
        let u = (px - x) / (size * 0.72);
        let bump = (1.0 - u * u).max(0.0).powf(1.35);
        y - size * 0.86 * bump - (noise(px / 7.0, y) - 0.5) * 6.0 * bump
    };
    let (left, right) = (x - size * 0.72, x + size * 0.72);
    cover(img, left, right, top, y, [226.0, 213.0, 168.0], 0.9);
    let mut from = [left, top(left)];
    for px in (left as i32..=right as i32).step_by(3) {
        let to = [px as f32, top(px as f32)];
        line(img, from, to, if to[0] > x { 2.4 } else { 1.6 }, 0.75);
        from = to;
    }
    // The side away from the light.
    for i in 1..9 {
        let px = x + i as f32 * size * 0.075;
        let (high, long) = (top(px) + 3.0, size * (0.44 - i as f32 * 0.04));
        line(img, [px, high], [px + long * 0.35, (high + long).min(y)], 1.2, 0.45);
    }
}
pub fn trees(img: &mut RgbImage, [x, y, wide, high]: [f32; 4]) {
    let rows = (high / 9.0) as i32;
    for row in -rows..=rows {
        let reach = wide * (1.0 - (row as f32 / (rows + 1) as f32).powi(2)).sqrt();
        for i in (-reach / 17.0) as i32..=(reach / 17.0) as i32 {
            let near = |salt| (chance(i + x as i32, row * 31 + salt) - 0.5) * 9.0;
            let at = [x + i as f32 * 17.0 + near(1) + (row % 2) as f32 * 8.0, y + row as f32 * 9.0 + near(2)];
            let r = 6.4 + near(3) * 0.2;
            line(img, at, [at[0], at[1] + r + 5.0], 1.6, 0.7);
            for dy in -8..=8 {
                for dx in -8..=8 {
                    let off = ((dx * dx + dy * dy) as f32).sqrt();
                    let shade = if dx + dy > 3 { 1.0 } else { 0.86 };
                    tint(
                        img,
                        at[0] as i32 + dx,
                        at[1] as i32 + dy,
                        LEAF.map(|c| c * shade),
                        (r - off).clamp(0.0, 1.0),
                    );
                }
            }
            ring(img, at, r, 1.3, 0.7);
        }
    }
}
pub fn house(img: &mut RgbImage, [x, y]: Point, size: f32) {
    let (left, right, eaves) = (x - size * 0.8, x + size * 0.8, y - size * 0.8);
    cover(img, left, right, |_| eaves, y, [238.0, 226.0, 196.0], 0.95);
    let tip = [x, eaves - size * 0.85];
    cover(
        img,
        left - 2.0,
        right + 2.0,
        |px| tip[1] + (px - x).abs() / (right + 2.0 - x) * (eaves - tip[1]),
        eaves,
        ROOF,
        0.8,
    );
    let outline = [
        [left, y],
        [left, eaves],
        [left - 2.0, eaves],
        tip,
        [right + 2.0, eaves],
        [right, eaves],
        [right, y],
        [left, y],
    ];
    for pair in outline.windows(2) {
        line(img, pair[0], pair[1], 1.5, 0.8);
    }
    line(img, [x, y], [x, y - size * 0.42], size * 0.26, 0.75);
}
pub fn lighthouse(img: &mut RgbImage, [x, y]: Point) {
    const HIGH: f32 = 62.0;
    for i in 0..9 {
        // Rays to both sides, over the sea.
        let turn = (i as f32 - 4.0) * 0.045;
        for side in [-1.0, 1.0] {
            let to = |far: f32| [x + side * far * turn.cos(), y - HIGH - 7.0 + far * turn.sin()];
            line(img, to(20.0), to(if i % 2 == 0 { 62.0 } else { 46.0 }), 1.3, 0.4);
        }
    }
    for row in 0..HIGH as i32 {
        let half = 11.0 - row as f32 / HIGH * 4.5;
        let color = if row / 12 % 2 == 0 { [240.0, 229.0, 202.0] } else { ROOF };
        for dx in -half as i32..=half as i32 {
            tint(img, x as i32 + dx, y as i32 - row, color, 0.92);
        }
    }
    for side in [-1.0, 1.0] {
        line(img, [x + side * 11.5, y], [x + side * 7.0, y - HIGH], 1.8, 0.85);
    }
    line(img, [x - 13.0, y], [x + 13.0, y], 2.0, 0.85);
    line(img, [x - 10.0, y - HIGH], [x + 10.0, y - HIGH], 2.6, 0.9);
    cover(img, x - 5.0, x + 5.0, |_| y - HIGH - 13.0, y - HIGH - 2.0, [240.0, 196.0, 92.0], 0.95);
    for side in [-1.0, 1.0] {
        line(img, [x + side * 5.5, y - HIGH], [x + side * 5.5, y - HIGH - 13.0], 1.5, 0.85);
    }
    triangle(img, [[x - 9.0, y - HIGH - 13.0], [x + 9.0, y - HIGH - 13.0], [x, y - HIGH - 24.0]], 0.9);
}
pub fn waves(img: &mut RgbImage, [x, y]: Point) {
    for (dx, dy, humps) in [(0.0, 0.0, 3), (22.0, 11.0, 2)] {
        for i in 0..humps {
            let left = x + dx + i as f32 * 20.0;
            let points = [
                [left, y + dy],
                [left + 7.0, y + dy - 5.0],
                [left + 14.0, y + dy - 3.5],
                [left + 20.0, y + dy],
            ];
            curve(img, &points, 1.4, 0.36);
        }
    }
}
pub fn ship(img: &mut RgbImage, [x, y]: Point, size: f32) {
    let at = |dx: f32, dy: f32| [x + dx * size, y + dy * size];
    let sail = |img: &mut RgbImage, mast: f32, wide: f32, low: f32, high: f32| {
        let bulge = |t: f32| mast + (t * TAU / 2.0).sin() * wide * 0.32;
        for i in 0..=((high - low) * size) as i32 {
            let t = i as f32 / ((high - low) * size);
            let row = at(0.0, -low - t * (high - low))[1] as i32;
            let half = wide * (1.0 - t * 0.28);
            for px in at(bulge(t) - half, 0.0)[0] as i32..=at(bulge(t) + half, 0.0)[0] as i32 {
                tint(img, px, row, [246.0, 237.0, 214.0], 0.95);
            }
        }
        for side in [-1.0, 1.0] {
            let edge: Vec<Point> = (0..=4)
                .map(|i| i as f32 / 4.0)
                .map(|t| at(bulge(t) + side * wide * (1.0 - t * 0.28), -low - t * (high - low)))
                .collect();
            curve(img, &edge, 1.5, 0.8);
        }
        line(img, at(mast - wide, -low), at(mast + wide, -low), 1.6, 0.85);
        line(img, at(mast - wide * 0.72, -high), at(mast + wide * 0.72, -high), 1.6, 0.85);
    };
    for mast in [-20.0, 10.0] {
        line(img, at(mast, 0.0), at(mast, -72.0), 2.0, 0.85);
        triangle(img, [at(mast, -72.0), at(mast, -64.0), at(mast + 15.0, -68.0)], 0.8);
    }
    sail(img, -20.0, 13.0, 14.0, 34.0);
    sail(img, -20.0, 10.0, 38.0, 58.0);
    sail(img, 10.0, 15.0, 12.0, 36.0);
    sail(img, 10.0, 11.0, 40.0, 62.0);
    line(img, at(34.0, -4.0), at(58.0, -18.0), 1.8, 0.85);
    line(img, at(57.0, -18.0), at(12.0, -62.0), 1.0, 0.55);
    // The hull, plank by plank.
    for row in 0..(18.0 * size) as i32 {
        let t = row as f32 / (18.0 * size);
        let (left, right) = (at(-42.0 + t * 9.0, 0.0)[0], at(40.0 - t * t * 14.0, 0.0)[0]);
        for px in left as i32..=right as i32 {
            tint(img, px, y as i32 - (4.0 * size) as i32 + row, INK, if row % 5 == 0 { 0.85 } else { 0.62 });
        }
    }
    for i in 0..4 {
        let left = -50.0 + i as f32 * 26.0;
        curve(
            img,
            &[at(left, 16.0), at(left + 9.0, 11.0), at(left + 18.0, 13.0), at(left + 26.0, 16.0)],
            1.5,
            0.6,
        );
    }
}
/// What lives where the map ends.
pub fn serpent(img: &mut RgbImage, [x, y]: Point) {
    let body = |img: &mut RgbImage, points: &[Point], width: f32| {
        let points: Vec<Point> = points.iter().map(|p| [x + p[0], y + p[1]]).collect();
        curve(img, &points, width + 3.5, 0.85);
        wash(img, &points, width);
    };
    body(img, &[[-66.0, 14.0], [-70.0, -14.0], [-56.0, -40.0], [-34.0, -40.0]], 9.0);
    body(img, &[[-34.0, 14.0], [-22.0, -16.0], [0.0, -24.0], [20.0, -12.0], [28.0, 14.0]], 11.0);
    body(img, &[[52.0, 14.0], [62.0, -8.0], [78.0, -12.0], [92.0, 0.0], [98.0, 14.0]], 8.0);
    body(img, &[[118.0, 14.0], [126.0, -6.0], [140.0, -16.0]], 4.0);
    triangle(img, [[x + 136.0, y - 14.0], [x + 156.0, y - 30.0], [x + 154.0, y - 8.0]], 0.75);
    triangle(img, [[x - 36.0, y - 47.0], [x - 36.0, y - 33.0], [x - 14.0, y - 37.0]], 0.75);
    ring(img, [x - 40.0, y - 41.0], 0.8, 2.0, 0.95);
    for i in 0..5 {
        waves(img, [x - 92.0 + i as f32 * 42.0, y + 18.0]);
    }
}
/// Paint along the same way as `curve`, over the ink that is already there.
fn wash(img: &mut RgbImage, points: &[Point], width: f32) {
    for at in bent(points) {
        let r = width / 2.0;
        for dy in -r as i32..=r as i32 {
            for dx in -r as i32..=r as i32 {
                if ((dx * dx + dy * dy) as f32).sqrt() <= r {
                    tint(img, at[0].round() as i32 + dx, at[1].round() as i32 + dy, WATER, 0.6);
                }
            }
        }
    }
}
