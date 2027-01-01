//! A blank sheet of old paper with a compass, for authors who have no picture of their world yet,
//! and the pen with which `chart` draws on it.

use image::{DynamicImage, ImageFormat, Rgb, RgbImage, imageops::FilterType};
use std::f32::consts::TAU;

pub const SIZE: [u32; 2] = [1800, 1200];
/// The paper itself is soft, so it is painted this much smaller and then enlarged.
const SOFT: u32 = 6;
const PAPER: Color = [241.0, 229.0, 200.0];
const STAIN: Color = [191.0, 155.0, 100.0];
pub const INK: Color = [92.0, 64.0, 36.0];

pub type Point = [f32; 2];
type Color = [f32; 3];

/// The picture as PNG, as land or as open water. It is the same every time.
pub fn png(sea: bool) -> Vec<u8> {
    let mut img = sheet();
    if sea {
        const WATER: Color = [141.0, 185.0, 196.0];
        for p in img.pixels_mut() {
            *p = blend(p.0.map(f32::from), WATER, 0.62);
        }
    }
    frame(&mut img);
    let mut out = std::io::Cursor::new(vec![]);
    // Writing to memory cannot fail.
    _ = img.write_to(&mut out, ImageFormat::Png);
    out.into_inner()
}

/// The paper with its compass, still without the frame.
pub fn sheet() -> RgbImage {
    let [w, h] = SIZE;
    let soft = RgbImage::from_fn(w / SOFT, h / SOFT, |x, y| paper(x as f32, y as f32));
    let mut img = DynamicImage::from(soft).resize_exact(w, h, FilterType::CatmullRom).into_rgb8();
    let (w, h) = (w as f32, h as f32);
    fibres(&mut img, w, h);
    compass(&mut img, [w - 235.0, h - 235.0], 118.0);
    img
}

/// A number from 0 to 1 that looks random but belongs to the place.
pub fn chance(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}
pub fn noise(x: f32, y: f32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let soft = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (soft(x - left), soft(y - top));
    let at = |dx, dy| chance(left as i32 + dx, top as i32 + dy);
    let (above, below) = (at(0, 0) + (at(1, 0) - at(0, 0)) * u, at(0, 1) + (at(1, 1) - at(0, 1)) * u);
    above + (below - above) * v
}

fn paper(x: f32, y: f32) -> Rgb<u8> {
    let [w, h] = SIZE.map(|s| (s / SOFT) as f32);
    let clouds =
        noise(x / 61.0, y / 61.0) * 0.55 + noise(x / 23.0, y / 23.0) * 0.3 + noise(x / 7.0, y / 7.0) * 0.15;
    let edge = x.min(y).min(w - x).min(h - y) / 34.0 + (clouds - 0.5) * 0.9;
    let worn = (1.0 - edge.clamp(0.0, 1.0)).powi(2);
    let far = ((x / w - 0.5).powi(2) + (y / h - 0.5).powi(2)) * 0.55;
    let stain = (clouds - 0.42).max(0.0) * 0.42 + far + worn * 0.42;
    blend(PAPER, STAIN, stain.min(0.85))
}
fn blend(a: Color, b: Color, t: f32) -> Rgb<u8> {
    Rgb([0, 1, 2].map(|i| (a[i] + (b[i] - a[i]) * t).round().clamp(0.0, 255.0) as u8))
}

/// Mixes some ink into one pixel.
pub fn dab(img: &mut RgbImage, x: i32, y: i32, ink: f32) {
    tint(img, x, y, INK, ink);
}
/// Mixes some of a colour into one pixel; outside the picture nothing happens.
pub fn tint(img: &mut RgbImage, x: i32, y: i32, color: Color, ink: f32) {
    if ink > 0.0
        && let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y))
        && let Some(p) = img.get_pixel_mut_checked(x, y)
    {
        *p = blend(p.0.map(f32::from), color, ink.min(1.0));
    }
}
pub fn line(img: &mut RgbImage, a: Point, b: Point, width: f32, ink: f32) {
    let steep = (b[1] - a[1]).abs() > (b[0] - a[0]).abs();
    let turn = |p: Point| if steep { [p[1], p[0]] } else { p };
    let (mut a, mut b) = (turn(a), turn(b));
    if a[0] > b[0] {
        (a, b) = (b, a);
    }
    let slope = (b[1] - a[1]) / (b[0] - a[0]).max(0.001);
    let half = width / 2.0 * (1.0 + slope * slope).sqrt();
    for x in a[0].round() as i32..=b[0].round() as i32 {
        let y = a[1] + (x as f32 - a[0]) * slope;
        for y2 in (y - half - 1.0).floor() as i32..=(y + half + 1.0).ceil() as i32 {
            let cover = (half + 0.5 - (y2 as f32 - y).abs()).clamp(0.0, 1.0);
            let (px, py) = if steep { (y2, x) } else { (x, y2) };
            dab(img, px, py, ink * cover);
        }
    }
}
pub fn ring(img: &mut RgbImage, [cx, cy]: Point, radius: f32, width: f32, ink: f32) {
    let r = (radius + width) as i32 + 1;
    for y in -r..=r {
        for x in -r..=r {
            let off = ((x * x + y * y) as f32).sqrt() - radius;
            let cover = (width / 2.0 + 0.5 - off.abs()).clamp(0.0, 1.0);
            dab(img, cx as i32 + x, cy as i32 + y, ink * cover);
        }
    }
}
pub fn triangle(img: &mut RgbImage, corners: [Point; 3], ink: f32) {
    let [a, b, c] = corners;
    let side = |p: Point, q: Point, x: Point| {
        let d = [q[0] - p[0], q[1] - p[1]];
        (d[0] * (x[1] - p[1]) - d[1] * (x[0] - p[0])) / (d[0] * d[0] + d[1] * d[1]).sqrt().max(0.001)
    };
    let sign = side(a, b, c).signum();
    let range = |i: usize| {
        let all = corners.map(|p| p[i]);
        let (low, high) =
            (all.iter().copied().fold(f32::MAX, f32::min), all.iter().copied().fold(0.0, f32::max));
        low.floor() as i32..=high.ceil() as i32
    };
    for y in range(1) {
        for x in range(0) {
            let p = [x as f32, y as f32];
            let inside = [(a, b), (b, c), (c, a)].map(|(p1, p2)| side(p1, p2, p) * sign);
            let cover = inside.into_iter().fold(1.0, |m, d| f32::min(m, d + 0.5));
            dab(img, x, y, ink * cover);
        }
    }
}

fn fibres(img: &mut RgbImage, w: f32, h: f32) {
    for i in 0..900 {
        let [x, y, angle, length] = [0, 1, 2, 3].map(|k| chance(i, 1000 + k));
        let (a, length) = ([x * w, y * h], 6.0 + length * 26.0);
        let b = [a[0] + (angle * TAU).cos() * length, a[1] + (angle * TAU).sin() * length];
        line(img, a, b, 1.0, 0.07);
    }
}

/// A double line with a scale of light and dark pieces, like the edge of an old chart.
pub fn frame(img: &mut RgbImage) {
    let [w, h] = SIZE.map(|s| s as f32);
    const PIECE: f32 = 60.0;
    for (inset, width) in [(34.0, 2.4), (48.0, 1.2), (56.0, 0.9)] {
        let (r, b) = (w - inset, h - inset);
        let corners = [[inset, inset], [r, inset], [r, b], [inset, b]];
        for i in 0..4 {
            line(img, corners[i], corners[(i + 1) % 4], width, 0.6);
        }
    }
    let (near, across, down) = (41.0, (w / PIECE) as usize, (h / PIECE) as usize);
    let piece = |i: usize, all: f32| ((i as f32 * PIECE).max(near), ((i + 1) as f32 * PIECE).min(all - near));
    for i in (1..across - 1).step_by(2) {
        let (from, to) = piece(i, w);
        line(img, [from, near], [to, near], 9.0, 0.42);
        line(img, [from, h - near], [to, h - near], 9.0, 0.42);
    }
    for i in (1..down - 1).step_by(2) {
        let (from, to) = piece(i, h);
        line(img, [near, from], [near, to], 9.0, 0.42);
        line(img, [w - near, from], [w - near, to], 9.0, 0.42);
    }
}

fn compass(img: &mut RgbImage, at: Point, size: f32) {
    let to = |turn: f32, far: f32| [at[0] + (turn * TAU).sin() * far, at[1] - (turn * TAU).cos() * far];
    // Fine lines over the whole sheet, as sailors drew them.
    let edge = 57.0;
    for i in 0..32 {
        let (turn, w, h) = (i as f32 / 32.0, SIZE[0] as f32, SIZE[1] as f32);
        let d = [(turn * TAU).sin(), -(turn * TAU).cos()];
        let reach = |from: f32, d: f32, all: f32| match d {
            d if d > 1e-4 => (all - edge - from) / d,
            d if d < -1e-4 => (edge - from) / d,
            _ => f32::MAX,
        };
        let far = reach(at[0], d[0], w).min(reach(at[1], d[1], h));
        line(img, to(turn, size * 0.86), to(turn, far), 0.9, if i % 4 == 0 { 0.16 } else { 0.08 });
    }
    for (radius, width) in [(0.86, 2.0), (0.8, 0.9), (0.46, 0.9)] {
        ring(img, at, size * radius, width, 0.55);
    }
    for i in 0..64 {
        line(img, to(i as f32 / 64.0, size * 0.8), to(i as f32 / 64.0, size * 0.86), 1.0, 0.5);
    }
    // The short points first, the four long ones over them; north is the longest.
    for (offset, far, waist) in [(0.125, 0.7, 0.17), (0.0, 1.0, 0.2)] {
        for i in 0..4 {
            let turn = offset + i as f32 / 4.0;
            let far = if turn == 0.0 { far * 1.22 } else { far };
            let (tip, left, right) =
                (to(turn, size * far), to(turn - 0.125, size * waist), to(turn + 0.125, size * waist));
            triangle(img, [at, left, tip], 0.18);
            triangle(img, [at, right, tip], 0.78);
            line(img, left, tip, 1.2, 0.6);
            line(img, at, tip, 1.0, 0.5);
        }
    }
    ring(img, at, size * 0.05, size * 0.05, 0.8);
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_is_a_picture_a_book_can_hold() {
        let (bytes, mime) = crate::images::prepare(super::png(false)).unwrap();
        assert_eq!(mime, "image/png");
        assert!(bytes.len() < 3_000_000, "{} bytes", bytes.len());
        let img = image::load_from_memory(&bytes).unwrap();
        assert_eq!([img.width(), img.height()], super::SIZE);
    }
}
