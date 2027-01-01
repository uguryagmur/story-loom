//! Images of the book as textures, decoded when first shown and dropped when unused.

use eframe::egui::{Context, TextureHandle, TextureOptions};
use image::{
    DynamicImage, ImageDecoder, ImageFormat, ImageReader, codecs::jpeg::JpegEncoder, metadata::Orientation,
};
use loom_core::{AssetId, Book};
use std::{collections::HashMap, io::Cursor, sync::Arc};

/// Frames an image stays in memory after it was last shown.
const KEEP: u64 = 600;
/// Bigger images are scaled down when they are added to a book.
pub const MAX_SIDE: u32 = 3000;
/// For photos that have to be written anew; no difference can be seen.
const JPEG_QUALITY: u8 = 92;

#[derive(Default)]
pub struct Images {
    loaded: HashMap<(AssetId, u32), Loaded>,
}

struct Loaded {
    /// What the texture was made from. After an undo another picture can get the same id.
    bytes: Option<Arc<[u8]>>,
    texture: Option<TextureHandle>,
    used: u64,
}

impl Images {
    /// The texture of an image, scaled so that its longer side has at most `side` pixels.
    /// `None` if the image is missing or broken.
    pub fn get(&mut self, ctx: &Context, book: &Book, id: AssetId, side: u32) -> Option<TextureHandle> {
        let now = ctx.cumulative_frame_nr();
        self.loaded.retain(|_, l| now - l.used < KEEP);
        // A few fixed sizes instead of one texture per window size.
        let side = side.next_power_of_two().clamp(128, 4096);
        let bytes = book.assets.get(&id).map(|a| &a.bytes);
        let same = |l: &&mut Loaded| match (&l.bytes, bytes) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (a, b) => a.is_none() && b.is_none(),
        };
        if let Some(l) = self.loaded.get_mut(&(id, side)).filter(same) {
            l.used = now;
            return l.texture.clone();
        }
        let texture = bytes.and_then(|b| load(ctx, b, side));
        self.loaded.insert((id, side), Loaded { bytes: bytes.cloned(), texture: texture.clone(), used: now });
        texture
    }
}

fn load(ctx: &Context, bytes: &[u8], side: u32) -> Option<TextureHandle> {
    let (img, _) = upright(bytes)?;
    let img = if img.width().max(img.height()) > side { img.thumbnail(side, side) } else { img }.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let pixels = eframe::egui::ColorImage::from_rgba_unmultiplied(size, &img);
    Some(ctx.load_texture("asset", pixels, TextureOptions::LINEAR))
}

/// The picture as it is meant to be seen, and whether it had to be turned for that: phones
/// store photos as the sensor saw them, with a note how to hold them.
fn upright(bytes: &[u8]) -> Option<(DynamicImage, bool)> {
    let mut decoder = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?.into_decoder().ok()?;
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder).ok()?;
    img.apply_orientation(orientation);
    Some((img, orientation != Orientation::NoTransforms))
}

/// The picture alone, written anew: photos tell where and when they were taken, and with which
/// camera. Nothing if it cannot be read.
pub fn without_traces(bytes: &[u8]) -> Option<(Vec<u8>, &'static str)> {
    let (img, _) = upright(bytes)?;
    let mut out = Cursor::new(vec![]);
    if image::guess_format(bytes).ok()? == ImageFormat::Jpeg {
        img.write_with_encoder(JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY)).ok()?;
        return Some((out.into_inner(), "image/jpeg"));
    }
    img.write_to(&mut out, ImageFormat::Png).ok()?;
    Some((out.into_inner(), "image/png"))
}

/// Checks a file chosen by the author and prepares it for the book: PNG or JPEG, upright, not
/// larger than [`MAX_SIDE`]. Returns the bytes and their MIME type.
pub fn prepare(bytes: Vec<u8>) -> Option<(Vec<u8>, &'static str)> {
    let format = image::guess_format(&bytes).ok()?;
    let mime = match format {
        ImageFormat::Png => "image/png",
        ImageFormat::Jpeg => "image/jpeg",
        _ => return None,
    };
    let (mut img, turned) = upright(&bytes)?;
    let large = img.width().max(img.height()) > MAX_SIDE;
    if !large && !turned {
        return Some((bytes, mime));
    }
    if large {
        img = img.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Triangle);
    }
    let mut out = Cursor::new(vec![]);
    if format == ImageFormat::Jpeg {
        img.write_with_encoder(JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY)).ok()?;
    } else {
        img.write_to(&mut out, format).ok()?;
    }
    Some((out.into_inner(), mime))
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Language;

    fn picture(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
        let mut out = Cursor::new(vec![]);
        DynamicImage::new_rgb8(width, height).write_to(&mut out, format).unwrap();
        out.into_inner()
    }
    /// A photo with the note "turn me by 90 degrees" that phones write.
    fn photo(width: u32, height: u32) -> Vec<u8> {
        let mut exif = b"\xFF\xE1\x00\x22Exif\0\0II*\0\x08\0\0\0\x01\0".to_vec();
        exif.extend(b"\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0");
        let mut bytes = picture(width, height, ImageFormat::Jpeg);
        bytes.splice(2..2, exif);
        bytes
    }
    fn size(bytes: &[u8]) -> (u32, u32) {
        let img = image::load_from_memory(bytes).unwrap();
        (img.width(), img.height())
    }

    #[test]
    fn an_id_that_is_used_again_shows_the_new_picture() {
        let (ctx, mut images) = (Context::default(), Images::default());
        let before = Book::new("", "", Language::Turkish);
        let mut size = |book: &Book, id| images.get(&ctx, book, id, 512).map(|t| t.resolution());
        let mut one = before.clone();
        let first = one.add_asset("a", "image/png", picture(20, 10, ImageFormat::Png).into());
        assert_eq!(size(&one, first), Some([20, 10]));
        let mut two = before.clone(); // as after an undo
        let second = two.add_asset("b", "image/png", picture(10, 30, ImageFormat::Png).into());
        assert_eq!(first, second);
        assert_eq!(size(&before, first), None);
        assert_eq!(size(&two, second), Some([10, 30]));
        assert_eq!(size(&one, first), Some([20, 10]), "after redo");
    }

    #[test]
    fn a_photo_stands_upright() {
        let (bytes, mime) = prepare(photo(40, 20)).unwrap();
        assert_eq!((size(&bytes), mime), ((20, 40), "image/jpeg"));
        assert_eq!(prepare(bytes.clone()).unwrap().0, bytes, "turned only once");
        // One that came with a Word file is turned when it is shown.
        let (ctx, mut book) = (Context::default(), Book::new("", "", Language::Turkish));
        let id = book.add_asset("a", "image/jpeg", photo(40, 20).into());
        assert_eq!(Images::default().get(&ctx, &book, id, 512).unwrap().resolution(), [20, 40]);
    }

    #[test]
    fn a_picture_for_others_tells_nothing_else() {
        let (bytes, mime) = without_traces(&photo(40, 20)).unwrap();
        assert_eq!((size(&bytes), mime), ((20, 40), "image/jpeg"));
        assert!(!bytes.windows(4).any(|w| w == b"Exif"));
        assert_eq!(without_traces(&picture(30, 20, ImageFormat::Png)).unwrap().1, "image/png");
        assert!(without_traces(b"broken").is_none());
    }

    #[test]
    fn only_what_has_to_change_is_changed() {
        let small = picture(30, 20, ImageFormat::Png);
        assert_eq!(prepare(small.clone()).unwrap(), (small, "image/png"));
        let (large, _) = prepare(picture(MAX_SIDE * 2, 100, ImageFormat::Png)).unwrap();
        assert_eq!(size(&large), (MAX_SIDE, 50));
        assert!(prepare(b"GIF89a".to_vec()).is_none() && prepare(vec![]).is_none());
    }
}
