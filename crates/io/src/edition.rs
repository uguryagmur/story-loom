//! The book as the reader gets it: a flat list of sections, shared by all exports.

use crate::words;
use loom_core::{Book, Info, Language, NodeId, NodeKind, Para, ParaKind, Text, Volume};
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
    /// "Chapter 3", "Bölüm 3", "第三章", or empty.
    pub number: String,
    /// The author's title, or empty.
    pub title: String,
    /// What stands between them in one line: `: ` in English.
    pub between: &'static str,
    /// Scenes are joined with [`ParaKind::SceneBreak`].
    pub paras: Vec<Arc<Para>>,
}

impl Section {
    pub(crate) fn blank(kind: SectionKind, language: Language) -> Self {
        let between = words::words(language).between;
        Self { kind, number: String::new(), title: String::new(), between, paras: vec![] }
    }
    /// "Chapter 3: The Letter", for tables of contents and file navigation.
    pub fn heading(&self) -> String {
        match (self.number.is_empty(), self.title.is_empty()) {
            (false, false) => format!("{}{}{}", self.number, self.between, self.title),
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
    /// The volume it was made of.
    pub volume: NodeId,
    pub info: Info,
    pub sections: Vec<Section>,
}

impl Edition {
    /// One book of the project, ready to publish. Leaves out the trash, everything marked `exclude`, empty pages, and empty lines and
    /// breaks at the start and end of a scene or page.
    /// Scenes outside any chapter form a chapter without a heading.
    pub fn of(book: &Book, volume: NodeId) -> Self {
        let language = book.language;
        let words = words::words(language);
        let blank = |kind| Section::blank(kind, language);
        let mut sections = vec![];
        let mut page = |kind, title: &str, text: &Text| {
            let paras = trimmed(text).to_vec();
            if !paras.is_empty() {
                sections.push(Section { title: title.into(), paras, ..blank(kind) });
            }
        };
        let Volume { info, matter: m, .. } = book.volume(volume);
        page(SectionKind::Copyright, "", &m.copyright);
        page(SectionKind::Dedication, "", &m.dedication);
        page(SectionKind::Epigraph, "", &m.epigraph);
        if m.title_page {
            sections.insert(0, blank(SectionKind::Title));
        }
        if m.contents {
            sections.push(blank(SectionKind::Contents));
        }

        let (mut parts, mut chapters) = (0, 0);
        let mut skip_below: Option<usize> = None;
        let mut fresh = true; // the next scene opens its section
        for (depth, id) in book.walk_in(volume) {
            if skip_below.is_some_and(|d| depth > d) {
                continue;
            }
            let n = book.node(id);
            skip_below = n.exclude.then_some(depth);
            if n.exclude {
                continue;
            }
            match n.kind {
                NodeKind::Volume => {}
                NodeKind::Part => {
                    parts += 1;
                    let number = words::part(language, parts);
                    sections.push(Section { number, title: n.title.clone(), ..blank(SectionKind::Part) });
                    fresh = true;
                }
                NodeKind::Chapter => {
                    let mut number = String::new();
                    if book.is_numbered(id) {
                        chapters += 1;
                        number = words::chapter(language, chapters);
                    }
                    sections.push(Section { number, title: n.title.clone(), ..blank(SectionKind::Chapter) });
                    fresh = true;
                }
                NodeKind::Scene => {
                    // What an editor has suggested is not part of the book until the author takes it.
                    let text = n.text.settled(false);
                    let paras = trimmed(&text);
                    if paras.is_empty() {
                        continue;
                    }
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
                    let section = sections.last_mut().expect("a chapter was just added");
                    if !fresh {
                        section.paras.push(Arc::new(Para::of(ParaKind::SceneBreak, "")));
                    }
                    section.paras.extend(paras.iter().cloned());
                    fresh = false;
                }
            }
        }
        let mut page = |kind, title: &str, text: &Text| {
            let paras = trimmed(text).to_vec();
            if !paras.is_empty() {
                sections.push(Section { title: title.into(), paras, ..blank(kind) });
            }
        };
        page(SectionKind::Acknowledgements, words.acknowledgements, &m.acknowledgements);
        page(SectionKind::AboutAuthor, words.about_author, &m.about_author);
        Self { language, volume, info: info.clone(), sections }
    }
}

/// The paragraphs without empty lines and breaks at both ends.
fn trimmed(text: &Text) -> &[Arc<Para>] {
    let blank = |p: &Arc<Para>| p.kind == ParaKind::SceneBreak || (!p.is_block() && p.text.trim().is_empty());
    let paras = text.paras();
    let start = paras.iter().position(|p| !blank(p)).unwrap_or(paras.len());
    let end = paras.iter().rposition(|p| !blank(p)).map_or(start, |i| i + 1);
    &paras[start..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turkish_book_with_every_kind_of_page() {
        let mut b = Book::new("Gece", "Yazar", Language::Turkish);
        let c1 = b.children(b.first())[0];
        let s1 = b.scenes()[0];
        b.node_mut(c1).title = "Mektup".into();
        b.node_mut(s1).text = "Bir.".into();
        let s2 = b.add_node(c1, 1, NodeKind::Scene, "").unwrap();
        b.node_mut(s2).text = "İki.".into();
        let hidden = b.add_node(c1, 2, NodeKind::Scene, "").unwrap();
        b.node_mut(hidden).text = "Not.".into();
        b.node_mut(hidden).exclude = true;
        let part = b.add_node(b.first(), 9, NodeKind::Part, "").unwrap();
        let loose = b.add_node(part, 0, NodeKind::Scene, "").unwrap();
        b.node_mut(loose).text = "Üç.".into();
        b.volume_mut(b.first()).matter.dedication = "Işıl'a".into();
        b.volume_mut(b.first()).matter.about_author = "Yazar.".into();

        let e = Edition::of(&b, b.first());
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
    fn numbers_and_titles_stand_as_in_the_language() {
        for (language, heading) in [
            (Language::EnglishUk, "Chapter 1: X"),
            (Language::French, "Chapitre 1\u{a0}: X"),
            (Language::Russian, "Глава 1. X"),
            (Language::Chinese, "第一章\u{3000}X"),
            (Language::Korean, "제1장 X"),
            (Language::Arabic, "الفصل الأول: X"),
        ] {
            let mut b = Book::new("", "", language);
            let chapter = b.children(b.first())[0];
            b.node_mut(chapter).title = "X".into();
            let e = Edition::of(&b, b.first());
            assert_eq!(e.sections.last().unwrap().heading(), heading);
        }
    }

    #[test]
    fn an_excluded_chapter_takes_its_scenes_with_it() {
        let mut b = Book::new("", "", Language::EnglishUs);
        let (c, s) = (b.children(b.first())[0], b.scenes()[0]);
        b.node_mut(s).text = "Hidden".into();
        b.node_mut(c).exclude = true;
        assert!(Edition::of(&b, b.first()).sections.iter().all(|s| s.paras.is_empty()));
    }

    #[test]
    fn empty_lines_around_a_scene_and_empty_scenes_leave_no_trace() {
        let mut b = Book::new("", "", Language::EnglishUs);
        let (c, s) = (b.children(b.first())[0], b.scenes()[0]);
        let mut text = Text::from("\nOne.\n\nTwo.\n \n");
        text.replace(text.end()..text.end(), &vec![Para::of(ParaKind::SceneBreak, "")].into());
        b.node_mut(s).text = text;
        let s2 = b.add_node(c, 1, NodeKind::Scene, "").unwrap();
        b.node_mut(s2).text = "\n\n".into();
        let s3 = b.add_node(c, 2, NodeKind::Scene, "").unwrap();
        b.node_mut(s3).text = "Three.".into();
        b.add_node(b.first(), 1, NodeKind::Scene, "").unwrap();
        b.volume_mut(b.first()).matter.dedication = " \n".into();

        let e = Edition::of(&b, b.first());
        assert_eq!(e.sections.len(), 3, "title, contents and one chapter");
        let got: Vec<_> = e.sections[2].paras.iter().map(|p| (p.kind, p.text.as_str())).collect();
        use ParaKind::*;
        assert_eq!(got, [(Body, "One."), (Body, ""), (Body, "Two."), (SceneBreak, ""), (Body, "Three.")]);
    }
}
