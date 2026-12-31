//! How many pages a book will have, before it is laid out.

use super::design::{Design, Page, gutter};
use crate::{Edition, Section, SectionKind};
use loom_core::Script;

/// About how many pages the text would fill without any headings; there are never fewer.
pub fn filled(edition: &Edition, design: &Design) -> usize {
    let page = Page::new(design, 0.0);
    let letters: usize = edition.sections.iter().flat_map(|s| &s.paras).map(|p| p.text.chars().count()).sum();
    // How wide a character is on average.
    let em = match edition.language.script() {
        Script::Japanese | Script::Chinese => 0.95,
        Script::Hangul => 0.7,
        Script::Arabic | Script::Devanagari => 0.35,
        Script::Latin | Script::Cyrillic | Script::Greek => 0.4,
    };
    (letters as f32 * em * design.body.size / (page.lines as f32 * page.measure)) as usize
}

/// The page of a book that is not laid out yet.
pub fn expected_page(edition: &Edition, design: &Design) -> Page {
    use SectionKind::*;
    let story = |s: &&Section| matches!(s.kind, Part | Chapter | Acknowledgements | AboutAuthor);
    // Each begins far down on a right-hand page and ends anywhere on one.
    let sections = edition.sections.iter().filter(story).count();
    let front = 2 * edition.sections.len().saturating_sub(sections);
    let pages = filled(edition, design) as f32 * 1.04 + sections as f32 * 1.4;
    Page::new(design, gutter(pages as usize + front))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::{
        PdfOptions,
        pdf::{fonts::Fonts, layout::lay_out},
    };
    use loom_core::{Book, Language, Para};

    /// A letter of Hindi has three bytes, but fills no more room than another.
    #[test]
    fn the_inner_margin_fits_the_number_of_pages_in_every_script() {
        for (language, words) in [
            (Language::EnglishUs, "some quiet words "),
            (Language::Hindi, "कुछ शांत शब्द "),
            (Language::Arabic, "بعض الكلمات الهادئة "),
        ] {
            let mut b = Book::new("Title", "Author", language);
            let scene = b.scenes()[0];
            b.node_mut(scene).text = vec![Para::plain(words.repeat(25)); 480].into();
            let options = PdfOptions::default();
            let edition = Edition::of(&b, b.first());
            let design = Design::new(&options, language).unwrap();
            let layout = lay_out(&b, &edition, &design, &Fonts::new(language, &[]).unwrap()).unwrap();
            let pages = layout.sheets.len();
            assert_eq!(layout.page.inner, Page::new(&design, gutter(pages)).inner, "{language:?}: {pages}");
            let expected = expected_page(&edition, &design);
            assert!((expected.inner - layout.page.inner).abs() < 10.0, "{language:?}: {pages}");
        }
    }
}
