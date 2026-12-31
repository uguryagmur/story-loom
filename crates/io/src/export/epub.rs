mod package;
mod page;

use super::{Parts, Picture, pack, picture};
use crate::{Edition, IoError, Section, SectionKind};
use loom_core::{AssetId, Book, Language, NodeId, ParaKind};
use std::collections::BTreeMap;

/// EPUB 3 that passes the official checker. `now` is the UTC time, `2027-01-31T18:20:00Z`.
pub fn epub(book: &Book, volume: NodeId, now: &str) -> Result<Vec<u8>, IoError> {
    let mut edition = Edition::of(book, volume);
    if !edition.sections.iter().any(|s| s.kind != SectionKind::Contents) {
        let title = SectionKind::Title;
        let page = Section { kind: title, number: String::new(), title: String::new(), paras: vec![] };
        edition.sections.insert(0, page);
    }
    let cover = edition.info.cover.and_then(|id| Some((id, picture(book, id)?)));
    let mut images: BTreeMap<AssetId, Picture> = BTreeMap::new();
    let mut described = true;
    for p in edition.sections.iter().flat_map(|s| &s.paras) {
        if let ParaKind::Image(id) = p.kind
            && let Some(image) = picture(book, id)
        {
            described &= !p.text.trim().is_empty();
            images.insert(id, image);
        }
    }
    let e = Epub { book, lang: Words::of(book.language), edition, cover, images, described };

    let mut parts: Parts = vec![
        ("mimetype".into(), b"application/epub+zip".into()),
        ("META-INF/container.xml".into(), CONTAINER.as_bytes().into()),
        ("OEBPS/content.opf".into(), e.package(now).into_bytes().into()),
        ("OEBPS/nav.xhtml".into(), e.nav().into_bytes().into()),
        ("OEBPS/toc.ncx".into(), e.ncx().into_bytes().into()),
        ("OEBPS/style.css".into(), include_bytes!("epub/style.css").into()),
    ];
    if let Some((_, image)) = &e.cover {
        parts.push(("OEBPS/cover.xhtml".into(), e.cover_page().into_bytes().into()));
        parts.push((format!("OEBPS/{}", cover_file(image)), image.bytes.into()));
    }
    for (i, s) in e.edition.sections.iter().enumerate() {
        if s.kind != SectionKind::Contents {
            parts.push((format!("OEBPS/{}", file(i)), e.section(s).into_bytes().into()));
        }
    }
    for (id, image) in &e.images {
        parts.push((format!("OEBPS/{}", image_file(*id, image)), image.bytes.into()));
    }
    pack(&parts)
}

const CONTAINER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>
"#;

struct Epub<'a> {
    book: &'a Book,
    lang: &'static Words,
    /// Never without a page.
    edition: Edition,
    cover: Option<(AssetId, Picture<'a>)>,
    images: BTreeMap<AssetId, Picture<'a>>,
    /// Every image has a caption.
    described: bool,
}

struct Words {
    code: &'static str,
    contents: &'static str,
    cover: &'static str,
    image: &'static str,
    start: &'static str,
    title_page: &'static str,
    access: &'static str,
}
impl Words {
    fn of(language: Language) -> &'static Self {
        const TR: Words = Words {
            code: "tr",
            contents: "İçindekiler",
            cover: "Kapak",
            image: "Görsel",
            start: "Metnin başı",
            title_page: "Başlık sayfası",
            access: "Metin yeniden akar; yazı tipi, boyut ve renkler okura göre ayarlanabilir. \
                     İçindekiler ve başlıklarla gezinilebilir.",
        };
        const US: Words = Words {
            code: "en-US",
            contents: "Contents",
            cover: "Cover",
            image: "Image",
            start: "Start of the text",
            title_page: "Title page",
            access: "The text reflows, and font, size and colours can be changed by the reader. \
                     Contents and headings can be used to navigate.",
        };
        const UK: Words = Words { code: "en-GB", ..US };
        match language {
            Language::Turkish => &TR,
            Language::EnglishUs => &US,
            Language::EnglishUk => &UK,
        }
    }
}

/// The file of the section at `index` of the edition.
fn file(index: usize) -> String {
    format!("section-{:04}.xhtml", index + 1)
}
fn cover_file(image: &Picture) -> String {
    format!("cover.{}", extension(image))
}
fn image_file(id: AssetId, image: &Picture) -> String {
    format!("image-{}.{}", id.0, extension(image))
}
fn extension(image: &Picture) -> &'static str {
    if image.jpeg { "jpg" } else { "png" }
}
