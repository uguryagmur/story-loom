//! The book as the reader gets it: a flat list of sections, shared by all exports.

use loom_core::{Book, Language, NodeKind, Para, ParaKind, Text};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionKind {
    Title,
    Copyright,
    Dedication,
    Epigraph,
    /// The exporter writes the table of contents itself.
    Contents,
    Part,
    Chapter,
    Acknowledgements,
    AboutAuthor,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub kind: SectionKind,
    /// "Chapter 3" / "Bölüm 3", or empty.
    pub number: String,
    /// The author's title, or empty.
    pub title: String,
    /// Scenes are joined with [`ParaKind::SceneBreak`].
    pub paras: Vec<Arc<Para>>,
}

impl Section {
    /// "Chapter 3: The Letter", for tables of contents and file navigation.
    pub fn heading(&self) -> String {
        match (self.number.is_empty(), self.title.is_empty()) {
            (false, false) => format!("{}: {}", self.number, self.title),
            (false, true) => self.number.clone(),
            _ => self.title.clone(),
        }
    }
    pub fn in_contents(&self) -> bool {
        use SectionKind::*;
        matches!(self.kind, Part | Chapter | Acknowledgements | AboutAuthor) && !self.heading().is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edition {
    pub language: Language,
    pub sections: Vec<Section>,
}

impl Edition {
    /// Leaves out the trash, everything marked `exclude`, and empty pages.
    /// Scenes outside any chapter form a chapter without a heading.
    pub fn of(book: &Book) -> Self {
        let tr = book.language == Language::Turkish;
        let word = |en: &'static str, turkish: &'static str| if tr { turkish } else { en };
        let mut sections = vec![];
        let mut page = |kind, title: &str, text: &Text| {
            if !text.is_empty() {
                let paras = text.paras().to_vec();
                sections.push(Section { kind, number: String::new(), title: title.into(), paras });
            }
        };
        let m = &book.matter;
        page(SectionKind::Copyright, "", &m.copyright);
        page(SectionKind::Dedication, "", &m.dedication);
        page(SectionKind::Epigraph, "", &m.epigraph);
        let blank = |kind| Section { kind, number: String::new(), title: String::new(), paras: vec![] };
        if m.title_page {
            sections.insert(0, blank(SectionKind::Title));
        }
        if m.contents {
            sections.push(blank(SectionKind::Contents));
        }

        let (mut parts, mut chapters) = (0, 0);
        let mut skip_below: Option<usize> = None;
        let mut fresh = true; // the next scene opens its section
        for (depth, id) in book.walk() {
            if skip_below.is_some_and(|d| depth > d) {
                continue;
            }
            let n = book.node(id);
            skip_below = n.exclude.then_some(depth);
            if n.exclude {
                continue;
            }
            match n.kind {
                NodeKind::Part => {
                    parts += 1;
                    let number = format!("{} {parts}", word("Part", "Kısım"));
                    sections.push(Section { number, title: n.title.clone(), ..blank(SectionKind::Part) });
                    fresh = true;
                }
                NodeKind::Chapter => {
                    chapters += 1;
                    let number = format!("{} {chapters}", word("Chapter", "Bölüm"));
                    sections.push(Section { number, title: n.title.clone(), ..blank(SectionKind::Chapter) });
                    fresh = true;
                }
                NodeKind::Scene => {
                    let in_chapter = depth > 0
                        && sections.last().is_some_and(|s| s.kind == SectionKind::Chapter)
                        && book.parent(id).is_some_and(|p| book.node(p).kind == NodeKind::Chapter);
                    let loose = !in_chapter
                        && !sections
                            .last()
                            .is_some_and(|s| s.kind == SectionKind::Chapter && s.heading().is_empty());
                    if loose {
                        sections.push(blank(SectionKind::Chapter));
                        fresh = true;
                    }
                    if n.text.is_empty() {
                        continue;
                    }
                    let section = sections.last_mut().expect("a chapter was just added");
                    if !fresh {
                        section.paras.push(Arc::new(Para::of(ParaKind::SceneBreak, "")));
                    }
                    section.paras.extend(n.text.paras().iter().cloned());
                    fresh = false;
                }
            }
        }
        let mut page = |kind, title: &str, text: &Text| {
            if !text.is_empty() {
                let paras = text.paras().to_vec();
                sections.push(Section { kind, number: String::new(), title: title.into(), paras });
            }
        };
        page(SectionKind::Acknowledgements, word("Acknowledgements", "Teşekkür"), &m.acknowledgements);
        page(SectionKind::AboutAuthor, word("About the Author", "Yazar Hakkında"), &m.about_author);
        Self { language: book.language, sections }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turkish_book_with_every_kind_of_page() {
        let mut b = Book::new("Gece", "Yazar", Language::Turkish);
        let c1 = b.roots()[0];
        let s1 = b.scenes()[0];
        b.node_mut(c1).title = "Mektup".into();
        b.node_mut(s1).text = "Bir.".into();
        let s2 = b.add_node(Some(c1), 1, NodeKind::Scene, "").unwrap();
        b.node_mut(s2).text = "İki.".into();
        let hidden = b.add_node(Some(c1), 2, NodeKind::Scene, "").unwrap();
        b.node_mut(hidden).text = "Not.".into();
        b.node_mut(hidden).exclude = true;
        let part = b.add_node(None, 9, NodeKind::Part, "").unwrap();
        let loose = b.add_node(Some(part), 0, NodeKind::Scene, "").unwrap();
        b.node_mut(loose).text = "Üç.".into();
        b.matter.dedication = "Işıl'a".into();
        b.matter.about_author = "Yazar.".into();

        let e = Edition::of(&b);
        let got: Vec<_> = e.sections.iter().map(|s| (s.kind, s.heading(), s.paras.len())).collect();
        use SectionKind::*;
        assert_eq!(
            got,
            [
                (Title, "".into(), 0),
                (Dedication, "".into(), 1),
                (Contents, "".into(), 0),
                (Chapter, "Bölüm 1: Mektup".into(), 3),
                (Part, "Kısım 1".into(), 0),
                (Chapter, "".into(), 1),
                (AboutAuthor, "Yazar Hakkında".into(), 1),
            ]
        );
        assert_eq!(e.sections[3].paras[1].kind, ParaKind::SceneBreak);
    }

    #[test]
    fn an_excluded_chapter_takes_its_scenes_with_it() {
        let mut b = Book::new("", "", Language::EnglishUs);
        let (c, s) = (b.roots()[0], b.scenes()[0]);
        b.node_mut(s).text = "Hidden".into();
        b.node_mut(c).exclude = true;
        assert!(Edition::of(&b).sections.iter().all(|s| s.paras.is_empty()));
    }
}
