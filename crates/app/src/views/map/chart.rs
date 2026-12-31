//! The chart of the sample books: islands of nowhere, drawn with pen and wash on old paper.

mod signs;

use super::parchment::{self, SIZE, chance, dab, line, noise, ring, tint};
use eframe::egui::ColorImage;
use image::{DynamicImage, RgbImage, codecs::jpeg::JpegEncoder};
use signs::{curve, hill, house, lighthouse, serpent, ship, trees, waves};
use std::{
    f32::consts::TAU,
    sync::{Arc, OnceLock},
};

/// Coast and water are worked out on a grid this much coarser than the picture.
const STEP: usize = 4;
/// Everything drawn ends at the frame.
const EDGE: f32 = 58.0;
const LAND: [f32; 3] = [214.0, 199.0, 148.0];
const SHORE: [f32; 3] = [178.0, 150.0, 92.0];
const WATER: [f32; 3] = [122.0, 158.0, 152.0];
const LEAF: [f32; 3] = [126.0, 140.0, 88.0];
const ROOF: [f32; 3] = [168.0, 82.0, 56.0];

/// Middle and half size of the ovals that melt into the islands.
const LANDS: [[f32; 4]; 12] = [
    // The large island with its cape in the north-west.
    [620.0, 560.0, 290.0, 175.0],
    [820.0, 480.0, 190.0, 140.0],
    [470.0, 430.0, 150.0, 120.0],
    [370.0, 335.0, 84.0, 62.0],
    // The island of the collector.
    [1240.0, 320.0, 150.0, 98.0],
    [1345.0, 275.0, 88.0, 62.0],
    // The mainland, cut off by the frame.
    [120.0, 1190.0, 400.0, 170.0],
    // Rocks and islets.
    [1030.0, 215.0, 34.0, 24.0],
    [1085.0, 250.0, 22.0, 16.0],
    [1580.0, 520.0, 60.0, 84.0],
    [1535.0, 640.0, 26.0, 20.0],
    [880.0, 1010.0, 56.0, 32.0],
];
/// The bay of the harbour is taken away again.
const BAY: [f32; 4] = [655.0, 780.0, 112.0, 100.0];
/// The island that is only there at low tide.
const MISSING: [f32; 4] = [1269.0, 690.0, 92.0, 60.0];

const HILLS: [[f32; 3]; 15] = [
    [452.0, 408.0, 34.0],
    [500.0, 430.0, 44.0],
    [556.0, 452.0, 56.0],
    [612.0, 466.0, 66.0],
    [676.0, 476.0, 52.0],
    [530.0, 492.0, 46.0],
    [584.0, 512.0, 54.0],
    [646.0, 520.0, 48.0],
    [706.0, 524.0, 36.0],
    [1300.0, 262.0, 38.0],
    [1346.0, 270.0, 48.0],
    [1384.0, 290.0, 32.0],
    [140.0, 1100.0, 44.0],
    [196.0, 1112.0, 54.0],
    [1580.0, 505.0, 44.0],
];
/// Middle and size of the woods.
const WOODS: [[f32; 4]; 5] = [
    [900.0, 520.0, 80.0, 48.0],
    [452.0, 590.0, 72.0, 44.0],
    [1175.0, 330.0, 46.0, 34.0],
    [330.0, 1105.0, 70.0, 26.0],
    [800.0, 625.0, 50.0, 22.0],
];

/// The picture as JPEG; drawn once, for it is the same every time.
pub fn jpeg() -> Arc<[u8]> {
    static DRAWN: OnceLock<Arc<[u8]>> = OnceLock::new();
    DRAWN
        .get_or_init(|| {
            let mut out = vec![];
            // Writing to memory cannot fail.
            _ = DynamicImage::from(draw()).write_with_encoder(JpegEncoder::new_with_quality(&mut out, 86));
            out.into()
        })
        .clone()
}

/// The picture for the screen, `wide` pixels wide.
pub fn picture(wide: u32) -> ColorImage {
    let small = DynamicImage::from(draw()).thumbnail(wide, wide).into_rgb8();
    ColorImage::from_rgb([small.width() as usize, small.height() as usize], &small)
}

fn draw() -> RgbImage {
    let mut img = parchment::sheet();
    shores(&mut img, &Coast::new());
    missing_island(&mut img);
    let river = [[612.0, 520.0], [628.0, 556.0], [612.0, 590.0], [638.0, 626.0], [640.0, 672.0]];
    curve(&mut img, &river, 3.4, 0.5);
    for [x, y, size] in HILLS {
        hill(&mut img, [x, y], size);
    }
    for wood in WOODS {
        trees(&mut img, wood);
    }
    for (i, [x, y]) in
        [[590.0, 660.0], [560.0, 678.0], [700.0, 656.0], [736.0, 672.0], [556.0, 636.0], [770.0, 652.0]]
            .into_iter()
            .enumerate()
    {
        house(&mut img, [x, y], 11.0 + chance(i as i32, 7) * 4.0);
    }
    house(&mut img, [1232.0, 336.0], 19.0);
    house(&mut img, [1262.0, 342.0], 13.0);
    house(&mut img, [850.0, 456.0], 18.0);
    lighthouse(&mut img, [352.0, 322.0]);
    for [x, y] in [
        [1040.0, 460.0],
        [1130.0, 800.0],
        [430.0, 860.0],
        [760.0, 930.0],
        [1450.0, 420.0],
        [230.0, 700.0],
        [1390.0, 860.0],
        [700.0, 250.0],
        [1180.0, 1040.0],
        [160.0, 480.0],
        [900.0, 180.0],
    ] {
        waves(&mut img, [x, y]);
    }
    ship(&mut img, [1000.0, 860.0], 1.0);
    ship(&mut img, [250.0, 850.0], 0.62);
    serpent(&mut img, [560.0, 1010.0]);
    parchment::frame(&mut img);
    img
}

// --- land and water ------------------------------------------------------------------------

fn oval([x, y, wide, high]: [f32; 4], px: f32, py: f32) -> f32 {
    let far = (((px - x) / wide).powi(2) + ((py - y) / high).powi(2)).sqrt();
    (1.0 - far) * wide.min(high)
}
/// How far a point is inside of the land, roughly in pixels; below zero is water.
fn height(x: f32, y: f32) -> f32 {
    const SOFT: f32 = 26.0;
    let join = |a: f32, b: f32| {
        let h = (SOFT - (a - b).abs()).max(0.0) / SOFT;
        a.max(b) + h * h * SOFT / 4.0
    };
    let land = LANDS.iter().fold(-900.0, |land, o| join(land, oval(*o, x, y)));
    let land = -join(-land, oval(BAY, x, y));
    let rough = (noise(x / 74.0, y / 74.0) - 0.5) * 46.0
        + (noise(x / 27.0 + 40.0, y / 27.0) - 0.5) * 24.0
        + (noise(x / 11.0, y / 11.0 + 90.0) - 0.5) * 9.0;
    // Far from the coast nothing has to be rough, and small islets keep their shape.
    land + rough * (1.0 - (land.abs() / 160.0).min(1.0))
}

struct Coast {
    wide: usize,
    height: Vec<f32>,
    /// The way from every point of the water to the land.
    far: Vec<f32>,
}
impl Coast {
    fn new() -> Self {
        let [wide, high] = SIZE.map(|s| s as usize / STEP + 2);
        let height: Vec<f32> =
            (0..wide * high).map(|i| height((i % wide * STEP) as f32, (i / wide * STEP) as f32)).collect();
        let mut far: Vec<f32> =
            height.iter().map(|h| if *h >= -(STEP as f32) { (-h).max(0.0) } else { f32::MAX }).collect();
        let (one, slant) = (STEP as f32, STEP as f32 * std::f32::consts::SQRT_2);
        // Once down and once up, every point asks the neighbours that are already known.
        for back in [false, true] {
            for i in 0..wide * high {
                let i = if back { wide * high - 1 - i } else { i };
                let (x, y) = ((i % wide) as i32, (i / wide) as i32);
                let turn = if back { -1 } else { 1 };
                for (dx, dy, way) in [(-1, 0, one), (0, -1, one), (-1, -1, slant), (1, -1, slant)] {
                    let (nx, ny) = (x + dx * turn, y + dy * turn);
                    if (0..wide as i32).contains(&nx) && (0..high as i32).contains(&ny) {
                        far[i] = far[i].min(far[ny as usize * wide + nx as usize] + way);
                    }
                }
            }
        }
        Self { wide, height, far }
    }
    fn at(&self, values: &[f32], x: u32, y: u32) -> f32 {
        let (x, y) = (x as usize, y as usize);
        let (i, u, v) = (y / STEP * self.wide + x / STEP, x % STEP, y % STEP);
        let part = |n: usize| n as f32 / STEP as f32;
        let row = |i: usize| values[i] + (values[i + 1] - values[i]) * part(u);
        row(i) + (row(i + self.wide) - row(i)) * part(v)
    }
}

fn shores(img: &mut RgbImage, coast: &Coast) {
    let [w, h] = SIZE;
    let edge = EDGE as u32;
    for y in edge..h - edge {
        for x in edge..w - edge {
            let (px, py) = (x as i32, y as i32);
            let height = coast.at(&coast.height, x, y);
            if height > 0.0 {
                tint(img, px, py, LAND, 0.5);
                tint(img, px, py, SHORE, 0.42 * (1.0 - height / 30.0));
            } else {
                let far = coast.at(&coast.far, x, y);
                tint(img, px, py, WATER, 0.16 + 0.4 * (1.0 - far / 95.0).max(0.0).powi(2));
                // Lines that follow the coast and fade away from it.
                for (at, ink) in [(9.0, 0.42), (19.0, 0.3), (31.0, 0.2), (45.0, 0.12)] {
                    dab(img, px, py, ink * (1.3 - (far - at).abs()).clamp(0.0, 1.0));
                }
            }
            if height.abs() < 14.0 {
                let slope = |x2, y2| coast.at(&coast.height, x2, y2) - height;
                let (dx, dy) = (slope(x + 1, y), slope(x, y + 1));
                let steep = (dx * dx + dy * dy).sqrt().max(0.25);
                // Heavier where the land throws its shadow, to the south-east.
                let width = 1.3 + 1.5 * (-(dx + dy) / steep).max(0.0);
                dab(img, px, py, 0.85 * (width + 0.5 - (height / steep).abs()).clamp(0.0, 1.0));
            }
        }
    }
}

/// Only a dashed line and some dots: nobody knows whether it is there.
fn missing_island(img: &mut RgbImage) {
    let [x, y, wide, high] = MISSING;
    let shape = |turn: f32, size: f32| {
        let (dx, dy) = ((turn * TAU).cos(), (turn * TAU).sin());
        let size = size * (0.82 + 0.4 * noise(dx * 1.9 + 9.0, dy * 1.9 + 9.0));
        [x + dx * wide * size, y + dy * high * size]
    };
    for i in 0..180 {
        let (from, to) = (i as f32 / 180.0, (i + 1) as f32 / 180.0);
        if i % 5 < 3 {
            line(img, shape(from, 1.0), shape(to, 1.0), 2.4, 0.8);
        }
        if i % 5 == 0 {
            line(img, shape(from, 1.2), shape(to, 1.2), 1.2, 0.35);
        }
    }
    for i in 0..130 {
        let at = shape(chance(i, 50), chance(i, 51).sqrt() * 0.9);
        ring(img, at, 0.6, 1.0, 0.4);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn it_is_a_picture_a_book_can_hold() {
        let (bytes, mime) = crate::images::prepare(super::jpeg().to_vec()).unwrap();
        assert_eq!(mime, "image/jpeg");
        assert!(bytes.len() < 1_500_000, "{} bytes", bytes.len());
        let img = image::load_from_memory(&bytes).unwrap();
        assert_eq!([img.width(), img.height()], super::SIZE);
        if let Ok(path) = std::env::var("CHART") {
            std::fs::write(path, bytes).unwrap();
        }
    }

    /// It is drawn when the screen without a map opens.
    #[test]
    #[ignore = "timing: tools/test.py --speed"]
    fn speed_of_drawing() {
        let mut times: Vec<_> = (0..9)
            .map(|_| {
                let start = std::time::Instant::now();
                assert_eq!(super::picture(1200).resolution()[0], 1200);
                start.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        times.sort_by(f64::total_cmp);
        println!("drawing the chart: median {:.0} ms", times[4]);
        assert!(times[4] < 200.0);
    }
}
