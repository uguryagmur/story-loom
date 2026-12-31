//! Images as they are stored in the PDF.

use crate::IoError;
use image::{
    DynamicImage, ImageDecoder, ImageFormat, ImageReader, codecs::jpeg::JpegEncoder, metadata::Orientation,
};
use krilla::image::Image;
use loom_core::Asset;
use std::io::Cursor;

/// Bytes of the largest picture that is unpacked: a photo of 130 megapixels, or a page of
/// A4 at 1000 dpi in colour.
const MOST: u64 = 400_000_000;

/// Photos keep their original data. Turned photos are turned upright, and see-through images get
/// a white background, because printers reject transparency.
pub fn load(asset: &Asset) -> Result<Image, IoError> {
    read(asset).map_err(|why| IoError::Failed(format!("the image “{}” cannot be printed: {why}", asset.name)))
}

fn read(asset: &Asset) -> Result<Image, String> {
    let text = |e: image::ImageError| e.to_string();
    let bytes = &asset.bytes[..];
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().map_err(|e| e.to_string())?;
    let jpeg = reader.format() == Some(ImageFormat::Jpeg);
    let mut decoder = reader.into_decoder().map_err(text)?;
    if decoder.total_bytes() > MOST {
        let (width, height) = decoder.dimensions();
        return Err(format!("{width} × {height} pixels are too many; please use a smaller copy"));
    }
    let turn = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).map_err(text)?;
    if turn == Orientation::NoTransforms && !picture.color().has_alpha() {
        let data = bytes.to_vec().into();
        return if jpeg { Image::from_jpeg(data, true) } else { Image::from_png(data, true) };
    }
    picture.apply_orientation(turn);
    if picture.color().has_alpha() {
        picture = on_white(&picture);
    }
    let mut out = Cursor::new(vec![]);
    if jpeg {
        picture.write_with_encoder(JpegEncoder::new_with_quality(&mut out, 92)).map_err(text)?;
        Image::from_jpeg(out.into_inner().into(), true)
    } else {
        picture.write_to(&mut out, ImageFormat::Png).map_err(text)?;
        Image::from_png(out.into_inner().into(), true)
    }
}

fn on_white(picture: &DynamicImage) -> DynamicImage {
    let mut rgba = picture.to_rgba8();
    for p in rgba.pixels_mut() {
        let alpha = u32::from(p.0[3]);
        for c in &mut p.0[..3] {
            *c = ((u32::from(*c) * alpha + 255 * (255 - alpha) + 127) / 255) as u8;
        }
        p.0[3] = 255;
    }
    DynamicImage::ImageRgb8(DynamicImage::ImageRgba8(rgba).into_rgb8())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(picture: &DynamicImage, format: ImageFormat) -> Asset {
        let mut out = Cursor::new(vec![]);
        picture.write_to(&mut out, format).unwrap();
        Asset { name: "x".into(), mime: String::new(), bytes: out.into_inner().into() }
    }

    #[test]
    fn transparency_becomes_white() {
        let clear = DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(3, 2, image::Rgba([0, 0, 0, 0])));
        assert_eq!(on_white(&clear).to_rgb8().get_pixel(1, 1).0, [255; 3]);
        assert_eq!(load(&asset(&clear, ImageFormat::Png)).unwrap().size(), (3, 2));
    }

    #[test]
    fn a_turned_photo_is_turned_upright() {
        let mut a = asset(&DynamicImage::new_rgb8(30, 20), ImageFormat::Jpeg);
        assert_eq!(load(&a).unwrap().size(), (30, 20));
        // An Exif block with orientation 6 right after the start of the file.
        let exif = b"\xff\xe1\x00\x22Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
        a.bytes = [&a.bytes[..2], exif, &a.bytes[2..]].concat().into();
        assert_eq!(load(&a).unwrap().size(), (20, 30));
    }

    #[test]
    fn a_picture_too_large_to_print_is_named() {
        let mut a = asset(&DynamicImage::new_rgb8(1, 1), ImageFormat::Png);
        a.name = "map.png".into();
        let mut bytes = a.bytes.to_vec();
        // Width, height and the check sum of the first block.
        bytes[16..24].copy_from_slice(&[0, 0, 0x9c, 0x40, 0, 0, 0x9c, 0x40]);
        let sum = crc(&bytes[12..29]);
        bytes[29..33].copy_from_slice(&sum.to_be_bytes());
        a.bytes = bytes.into();
        let error = load(&a).unwrap_err().to_string();
        assert!(error.contains("map.png") && error.contains("40000 × 40000"), "{error}");
    }

    fn crc(bytes: &[u8]) -> u32 {
        !bytes.iter().fold(!0, |sum, b| {
            (0..8).fold(sum ^ u32::from(*b), |s, _| (s >> 1) ^ if s & 1 == 1 { 0xedb8_8320 } else { 0 })
        })
    }

    #[test]
    fn a_broken_image_is_named() {
        let a = Asset { name: "map.png".into(), mime: String::new(), bytes: vec![1, 2, 3].into() };
        assert!(load(&a).unwrap_err().to_string().contains("map.png"));
    }
}
