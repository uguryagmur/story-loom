//! Images of the book as textures, decoded when first shown and dropped when unused.

use eframe::egui::{Context, TextureHandle, TextureOptions};
use loom_core::{Asset, AssetId, Book};
use std::collections::HashMap;

/// Frames an image stays in memory after it was last shown.
const KEEP: u64 = 600;
/// Bigger images are scaled down when they are added to a book.
pub const MAX_SIDE: u32 = 3000;

#[derive(Default)]
pub struct Images {
    loaded: HashMap<(AssetId, u32), (Option<TextureHandle>, u64)>,
}

impl Images {
    /// The texture of an image, scaled so that its longer side has at most `side` pixels.
    /// `None` if the image is missing or broken.
    pub fn get(&mut self, ctx: &Context, book: &Book, id: AssetId, side: u32) -> Option<TextureHandle> {
        let now = ctx.cumulative_frame_nr();
        self.loaded.retain(|_, (_, used)| now - *used < KEEP);
        // A few fixed sizes instead of one texture per window size.
        let side = side.next_power_of_two().clamp(128, 4096);
        let entry =
            self.loaded.entry((id, side)).or_insert_with(|| (load(ctx, book.assets.get(&id), side), now));
        entry.1 = now;
        entry.0.clone()
    }
    pub fn clear(&mut self) {
        self.loaded.clear();
    }
}

fn load(ctx: &Context, asset: Option<&Asset>, side: u32) -> Option<TextureHandle> {
    let img = image::load_from_memory(&asset?.bytes).ok()?;
    let img = if img.width().max(img.height()) > side { img.thumbnail(side, side) } else { img }.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let pixels = eframe::egui::ColorImage::from_rgba_unmultiplied(size, &img);
    Some(ctx.load_texture("asset", pixels, TextureOptions::LINEAR))
}

/// Checks a file chosen by the author and prepares it for the book: PNG or JPEG, not
/// larger than [`MAX_SIDE`]. Returns the bytes and their MIME type.
pub fn prepare(bytes: Vec<u8>) -> Option<(Vec<u8>, &'static str)> {
    let format = image::guess_format(&bytes).ok()?;
    let mime = match format {
        image::ImageFormat::Png => "image/png",
        image::ImageFormat::Jpeg => "image/jpeg",
        _ => return None,
    };
    let img = image::load_from_memory(&bytes).ok()?;
    if img.width().max(img.height()) <= MAX_SIDE {
        return Some((bytes, mime));
    }
    let mut out = std::io::Cursor::new(vec![]);
    img.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Triangle).write_to(&mut out, format).ok()?;
    Some((out.into_inner(), mime))
}
