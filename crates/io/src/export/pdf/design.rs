//! Measures of the page and the look of the three themes.

use super::{
    PdfOptions, PdfTheme,
    fonts::{Caps, Face, Family},
    line::{CAPS_TRACK, Type},
    script,
};
use crate::IoError;
use loom_core::{Align, Language, Script};

/// Everything about a page that does not depend on its text. In points.
#[derive(Clone, Copy, Debug)]
pub struct Page {
    pub width: f32,
    pub height: f32,
    /// Margins at the spine and at the cut edge.
    pub inner: f32,
    pub outer: f32,
    /// Base line of the first line of text.
    pub first: f32,
    pub leading: f32,
    /// Lines of text on a full page.
    pub lines: usize,
    /// Width of the text.
    pub measure: f32,
}

impl Page {
    pub fn new(design: &Design, gutter: f32) -> Self {
        let Design { width, height, leading, .. } = *design;
        // Long lines are tiring: on large paper the margins take what is left.
        let edge = 0.11 * width;
        let widest = 31.0 * design.wide;
        let spare = (width - gutter - edge - widest).max(0.0);
        let mut inner = (gutter + spare * 0.45).min(width * 0.3);
        let mut outer = (edge + spare * 0.55).min(width * 0.3);
        if design.whole {
            let rest = (width - inner - outer) % design.body.size;
            (inner, outer) = (inner + rest * 0.45, outer + rest * 0.55);
        }
        // The running head and the page number stand two lines away from the text.
        let edges = 2.0 * leading + 22.0;
        let first = (0.105 * height).max(edges).min(0.6 * height);
        let last = (0.885 * height).min(height - edges);
        let lines = ((last - first) / leading).max(0.0) as usize + 1;
        Self { width, height, inner, outer, first, leading, lines, measure: width - inner - outer }
    }
    /// The same page for text with another line height.
    pub fn with_leading(self, leading: f32) -> Self {
        let depth = self.leading * (self.lines - 1) as f32;
        Self { leading, lines: (depth / leading) as usize + 1, ..self }
    }
    pub fn line(&self, number: usize) -> f32 {
        self.first + number as f32 * self.leading
    }
}

/// Room at the spine. Kindle Direct Publishing asks for at least the first number of inches.
pub fn gutter(pages: usize) -> f32 {
    let least = match pages {
        0..=150 => 0.375,
        151..=300 => 0.5,
        301..=500 => 0.625,
        501..=700 => 0.75,
        _ => 0.875,
    };
    (least + 0.2) * 72.0
}

#[derive(Clone, Copy, Debug)]
pub struct Design {
    pub theme: PdfTheme,
    pub width: f32,
    pub height: f32,
    pub leading: f32,
    /// The size that decides how long a line may be.
    pub wide: f32,
    pub body: Type,
    /// A line is a whole number of characters long, as in Chinese and Japanese.
    whole: bool,
    /// The script has italics.
    italics: bool,
}

impl Design {
    pub fn new(options: &PdfOptions, language: Language) -> Result<Self, IoError> {
        let (width, height, size) = (options.paper.width, options.paper.height, options.font_size);
        let fits = |v: f32, least: f32, most: f32| (least..=most).contains(&v);
        if !fits(width, 72.0, 7200.0) || !fits(height, 72.0, 7200.0) || !fits(size, 4.0, 72.0) {
            return Err(IoError::Failed("the paper or the font size is out of range".into()));
        }
        // Literata has larger small letters; a little smaller it looks the same size.
        let (family, size, leading) = match options.theme {
            PdfTheme::Modern => (Family::Literata, size * 0.88, size * 1.38),
            PdfTheme::Classic | PdfTheme::Romantic => (Family::Garamond, size, size * 1.34),
        };
        // Letters with much above and below them, and characters that fill their square, need more
        // room between the lines. Characters look larger than letters of the same size.
        let (smaller, higher) = match language.script() {
            Script::Arabic => (1.0, 1.24),
            Script::Devanagari => (0.94, 1.12),
            Script::Japanese | Script::Chinese => (0.92, 1.16),
            Script::Hangul => (0.92, 1.12),
            Script::Latin | Script::Cyrillic | Script::Greek => (1.0, 1.0),
        };
        let (size, leading) = (size * smaller, leading * higher);
        let body = Type { face: Face::new(family), size, track: 0.0 };
        let whole = !language.spaced();
        let italics = script::main_script(language).is_none();
        Ok(Self {
            italics,
            theme: options.theme,
            width,
            height,
            leading,
            wide: options.font_size,
            body,
            whole,
        })
    }

    /// Set off from the text by italics, if its script has any. Latin digits in them would be the
    /// only slanted signs of a Chinese title.
    pub fn slanted(&self, kind: Type) -> Type {
        if self.italics { kind.italic() } else { kind }
    }
    pub fn centred(&self) -> bool {
        self.theme != PdfTheme::Modern
    }
    pub fn heading_align(&self) -> Align {
        if self.centred() { Align::Center } else { Align::Left }
    }
    /// "Chapter 3" above the title.
    pub fn number(&self) -> Type {
        match self.theme {
            PdfTheme::Classic => self.body.caps(Caps::All, 0.14),
            PdfTheme::Modern => self.body.scaled(0.95).caps(Caps::All, 0.12),
            PdfTheme::Romantic => self.slanted(self.body).scaled(1.2),
        }
    }
    pub fn title(&self) -> Type {
        match self.theme {
            PdfTheme::Classic => self.body.scaled(2.0),
            PdfTheme::Modern => self.body.scaled(1.75).bold(),
            PdfTheme::Romantic => self.slanted(self.body).scaled(2.3),
        }
    }
    /// Headings inside a scene.
    pub fn heading(&self, level: u8) -> Type {
        match (level, self.theme) {
            (0 | 1, PdfTheme::Modern) => self.body.scaled(1.15).bold(),
            (0 | 1, _) => self.slanted(self.body).scaled(1.2),
            (2, _) => self.body.caps(Caps::Small, CAPS_TRACK),
            _ => self.slanted(self.body),
        }
    }
    pub fn running_head(&self) -> Type {
        match self.theme {
            PdfTheme::Romantic => self.slanted(self.body).scaled(0.92),
            _ => self.body.scaled(0.85).caps(Caps::All, 0.09),
        }
    }
    pub fn folio(&self) -> Type {
        self.body.scaled(0.92)
    }
}

#[cfg(test)]
mod tests {
    use super::{super::PaperSize, *};

    #[test]
    fn margins_meet_the_rules_on_every_paper() {
        for paper in PaperSize::ALL {
            for (pages, least) in [(24, 27.0), (151, 36.0), (301, 45.0), (501, 54.0), (828, 63.0)] {
                let design =
                    Design::new(&PdfOptions { paper, ..PdfOptions::default() }, Language::Turkish).unwrap();
                let page = Page::new(&design, gutter(pages));
                assert!(page.inner >= least && page.outer >= 18.0, "{paper:?} {pages}");
                assert!(page.lines >= 20 && page.measure > 150.0);
                assert!((page.inner + page.outer + page.measure - paper.width).abs() < 0.01);
                assert!(page.line(page.lines + 1) < paper.height - 18.0);
            }
        }
    }

    #[test]
    fn a_japanese_line_is_a_whole_number_of_characters() {
        for (paper, language) in
            PaperSize::ALL.into_iter().zip([Language::Japanese, Language::Chinese].repeat(4))
        {
            let design = Design::new(&PdfOptions { paper, ..PdfOptions::default() }, language).unwrap();
            let page = Page::new(&design, gutter(200));
            let count = page.measure / design.body.size;
            assert!((count - count.round()).abs() < 0.001, "{count}");
            assert!((page.inner + page.outer + page.measure - paper.width).abs() < 0.01);
        }
    }

    #[test]
    fn impossible_sizes_are_refused() {
        let with = |width, font_size| {
            let paper = PaperSize { name: "", width, height: 500.0 };
            Design::new(&PdfOptions { paper, font_size, ..PdfOptions::default() }, Language::Turkish).is_ok()
        };
        assert!(with(300.0, 11.0));
        assert!(
            !with(0.0, 11.0) && !with(f32::NAN, 11.0) && !with(300.0, -1.0) && !with(300.0, f32::INFINITY)
        );
    }
}
