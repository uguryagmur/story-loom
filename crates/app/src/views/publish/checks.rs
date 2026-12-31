//! What the author may want to look at before the book leaves the house.

use super::formats::Format;
use crate::i18n::{msg, tr};
use crate::tree;
use loom_core::{Book, CommentId, Node, NodeId, NodeKind, ParaKind, Status, Text, TextRef};
use loom_io::{
    Edition, SectionKind,
    export::{Spot, unprintable},
};
use std::collections::BTreeSet;

/// Where something is put right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Title,
    Author,
    Cover,
    Page(TextRef),
    Node(NodeId),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub text: String,
    /// Something is missing; otherwise it is only good to know.
    pub serious: bool,
    /// Each with a name to choose from if there are several.
    pub places: Vec<(Place, String)>,
}

/// The start of the first chapter, to show what it will look like.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Opening {
    pub number: String,
    pub title: String,
    pub text: String,
}

/// Everything that is looked up in the whole book. Made once for every revision.
#[derive(Default)]
pub struct Survey {
    pub opening: Opening,
    /// There is at least one word of the story to export.
    pub has_story: bool,
    empty: Vec<(Place, String)>,
    left_out: Vec<(Place, String)>,
    scenes_left_out: usize,
    unfinished: Vec<(Place, String)>,
    comments: Vec<(Place, String)>,
    open_comments: usize,
    /// Signs no font of the book has, each once, the word before the first one, and where they
    /// are. The fonts of the screen may not have them either, so they are not shown.
    signs: BTreeSet<String>,
    sign_after: String,
    with_signs: Vec<(Place, String)>,
}

impl Survey {
    pub fn of(book: &Book, volume: NodeId) -> Self {
        let mut s = Self::default();
        let mut skip_below: Option<usize> = None;
        for (depth, id) in book.walk_in(volume) {
            if skip_below.is_some_and(|d| depth > d) {
                continue;
            }
            let n = book.node(id);
            skip_below = n.exclude.then_some(depth);
            let place = || (Place::Node(id), name(n));
            if n.exclude {
                s.scenes_left_out += book.scenes_in(id).len();
                s.left_out.push(place());
            } else if n.kind == NodeKind::Scene {
                if is_blank(&n.text) {
                    s.empty.push(place());
                }
                if n.status != Status::Done {
                    s.unfinished.push(place());
                }
                let open = open_comments(book, &n.text);
                if open > 0 {
                    s.open_comments += open;
                    s.comments.push(place());
                }
            }
        }
        for (page, name) in PAGES {
            let at = page(volume);
            let open = book.text(at).map_or(0, |t| open_comments(book, t));
            if open > 0 {
                s.open_comments += open;
                s.comments.push((Place::Page(at), tr(name).into()));
            }
        }

        let unprintable = unprintable(book, volume);
        s.sign_after = unprintable.first().map(|u| u.after.clone()).unwrap_or_default();
        for found in unprintable {
            let place = match found.spot {
                Spot::TitlePage => (Place::Title, tr("Title page").into()),
                Spot::Heading(id) | Spot::Text(TextRef::Scene(id)) => (Place::Node(id), name(book.node(id))),
                Spot::Text(at) => {
                    let page = PAGES.iter().find(|(page, _)| page(volume) == at);
                    (Place::Page(at), page.map_or("", |p| tr(p.1)).into())
                }
            };
            if !s.with_signs.contains(&place) {
                s.with_signs.push(place);
            }
            s.signs.insert(found.sign);
        }

        let edition = Edition::of(book, volume);
        let mut chapters = edition.sections.iter().filter(|s| s.kind == SectionKind::Chapter);
        if let Some(first) = chapters.find(|s| !s.paras.is_empty()) {
            s.has_story = true;
            let words = first.paras.iter().filter(|p| !p.is_block() && !p.text.trim().is_empty());
            s.opening = Opening {
                number: first.number.clone(),
                title: first.title.trim().into(),
                text: words.take(4).map(|p| p.text.trim()).collect::<Vec<_>>().join("\n"),
            };
        }
        s
    }

    /// The lines of "Before you publish" for this format.
    pub fn checks(&self, book: &Book, volume: NodeId, format: Format) -> Vec<Check> {
        let info = &book.volume(volume).info;
        let mut out = vec![];
        let mut add = |serious, text: String, places: Vec<(Place, String)>| {
            out.push(Check { text, serious, places });
        };
        let one = |place| vec![(place, String::new())];
        if info.title.trim().is_empty() {
            add(true, tr("The book has no title").into(), one(Place::Title));
        }
        if info.author.trim().is_empty() {
            add(true, tr("The author's name is missing").into(), one(Place::Author));
        }
        if format == Format::Epub && info.cover.is_none_or(|id| !book.assets.contains_key(&id)) {
            add(true, tr("The e-book has no cover").into(), one(Place::Cover));
        }
        if !self.empty.is_empty() {
            let text = count(self.empty.len(), tr("scene is empty"), tr("scenes are empty"));
            add(true, text, self.empty.clone());
        }
        if self.open_comments > 0 {
            let n = self.open_comments;
            let text = if format.has_comments() {
                count(
                    n,
                    tr("open comment will be visible in the document"),
                    tr("open comments will be visible in the document"),
                )
            } else {
                count(n, tr("open comment"), tr("open comments"))
            };
            add(format.has_comments(), text, self.comments.clone());
        }
        if !self.signs.is_empty() && matches!(format, Format::Pdf | Format::Epub) {
            // The PDF brings its fonts along; an e-reader uses its own and may have the sign.
            let print = format == Format::Pdf;
            let n = self.signs.len();
            let mut text = if print {
                count(n, tr("sign prints as an empty box"), tr("signs print as empty boxes"))
            } else {
                count(n, tr("sign may be missing on e-readers"), tr("signs may be missing on e-readers"))
            };
            if !self.sign_after.is_empty() {
                let after = if n == 1 { tr("after") } else { tr("the first after") };
                text += &format!(", {after} “{}”", self.sign_after);
            }
            add(print, text, self.with_signs.clone());
        }
        if self.scenes_left_out > 0 || !self.left_out.is_empty() {
            let text = count(self.scenes_left_out, tr("scene is left out"), tr("scenes are left out"));
            add(false, text, self.left_out.clone());
        }
        if !self.unfinished.is_empty() {
            let text = count(
                self.unfinished.len(),
                tr("scene is not marked Done"),
                tr("scenes are not marked Done"),
            );
            add(false, text, self.unfinished.clone());
        }
        out
    }
}

/// Finds the text of a page in a book of the series.
type Page = fn(NodeId) -> TextRef;

/// The pages with a text of their own, in the order of the book.
pub const PAGES: [(Page, &str); 5] = [
    (TextRef::Copyright, msg!("Copyright")),
    (TextRef::Dedication, msg!("Dedication")),
    (TextRef::Epigraph, msg!("Epigraph")),
    (TextRef::Acknowledgements, msg!("Acknowledgements")),
    (TextRef::AboutAuthor, msg!("About the author")),
];

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", crate::widgets::number(n), if n == 1 { one } else { many })
}

fn name(n: &Node) -> String {
    let named = [&n.title, &n.synopsis].into_iter().map(|s| s.trim()).find(|s| !s.is_empty());
    named.map_or_else(|| tree::stand_in(n.kind, None), Into::into)
}

fn is_blank(text: &Text) -> bool {
    text.paras().iter().all(|p| p.kind == ParaKind::SceneBreak || (!p.is_block() && p.text.trim().is_empty()))
}

fn open_comments(book: &Book, text: &Text) -> usize {
    let marks = text.paras().iter().flat_map(|p| &p.marks);
    let ids: BTreeSet<CommentId> = marks.filter_map(|m| m.format.comment).collect();
    ids.iter().filter(|id| book.comments.get(id).is_some_and(|c| !c.resolved)).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{Comment, Language, Pos};

    fn texts(book: &Book, format: Format) -> Vec<String> {
        Survey::of(book, book.first())
            .checks(book, book.first(), format)
            .into_iter()
            .map(|c| c.text)
            .collect()
    }

    #[test]
    fn an_empty_book_misses_everything() {
        let b = Book::new(" ", "", Language::Turkish);
        assert!(!Survey::of(&b, b.first()).has_story);
        assert_eq!(
            texts(&b, Format::Epub),
            [
                "The book has no title",
                "The author's name is missing",
                "The e-book has no cover",
                "1 scene is empty",
                "1 scene is not marked Done"
            ]
        );
        assert_eq!(texts(&b, Format::Pdf).len(), 4);
        assert!(texts(&Book::default(), Format::Pdf).len() == 2);
    }

    #[test]
    fn a_finished_book_has_nothing_to_check() {
        let mut b = Book::new("Işık", "Ela", Language::Turkish);
        let (chapter, scene) = (b.children(b.first())[0], b.scenes()[0]);
        b.node_mut(chapter).title = "Mektup".into();
        b.node_mut(scene).text = "\nBir.\nİki.".into();
        b.node_mut(scene).status = Status::Done;
        let s = Survey::of(&b, b.first());
        assert!(s.has_story && s.checks(&b, b.first(), Format::Pdf).is_empty());
        let opening =
            Opening { number: "Bölüm 1".into(), title: "Mektup".into(), text: "Bir.\nİki.".into() };
        assert_eq!(s.opening, opening);
    }

    #[test]
    fn signs_without_a_letter_in_the_fonts_are_named_with_their_scenes() {
        let mut b = Book::new("Işık", "Ela", Language::Turkish);
        let (v, scene) = (b.first(), b.scenes()[0]);
        b.node_mut(scene).title = "Mesaj".into();
        b.node_mut(scene).text = "“Şimdi…” 🙂\nâ — 漢 🙂".into();
        b.volume_mut(v).info.author = "Ela ॐ".into();
        b.volume_mut(v).matter.epigraph = "漢".into();
        let find = |b: &Book, format| {
            let checks = Survey::of(b, v).checks(b, v, format);
            checks.into_iter().find(|c| c.text.contains("sign"))
        };
        let print = find(&b, Format::Pdf).unwrap();
        assert_eq!(
            (print.text.as_str(), print.serious),
            ("3 signs print as empty boxes, the first after “Ela”", true)
        );
        let places = [
            (Place::Title, "Title page".to_owned()),
            (Place::Page(TextRef::Epigraph(v)), "Epigraph".into()),
            (Place::Node(scene), "Mesaj".into()),
        ];
        assert_eq!(print.places, places);
        let e_book = find(&b, Format::Epub).unwrap();
        assert_eq!(
            (e_book.text.as_str(), e_book.serious),
            ("3 signs may be missing on e-readers, the first after “Ela”", false)
        );
        assert_eq!(find(&b, Format::Manuscript), None);

        b.volume_mut(v).info.author = "Ela".into();
        b.volume_mut(v).matter.epigraph = "".into();
        b.node_mut(scene).text = "Şimdi 🙂 🙂".into();
        assert_eq!(find(&b, Format::Pdf).unwrap().text, "1 sign prints as an empty box, after “Şimdi”");
        b.node_mut(scene).text = "🙂".into();
        assert_eq!(find(&b, Format::Pdf).unwrap().text, "1 sign prints as an empty box");
    }

    #[test]
    fn scenes_left_out_are_not_asked_for_words_or_comments() {
        let mut b = Book::new("Işık", "Ela", Language::Turkish);
        let (chapter, scene) = (b.children(b.first())[0], b.scenes()[0]);
        let second = b.add_node(chapter, 1, NodeKind::Scene, "İkinci").unwrap();
        for (i, at) in [scene, scene, second].into_iter().enumerate() {
            let id = b.new_id();
            b.comments.insert(id, Comment { resolved: i == 0, ..Comment::default() });
            let text = &mut b.node_mut(at).text;
            if text.is_empty() {
                *text = "bir iki".into();
            }
            let from = if i == 0 { 0 } else { 4 };
            text.format(Pos::new(0, from)..Pos::new(0, from + 3), |f| f.comment = Some(id));
        }
        let word = Survey::of(&b, b.first()).checks(&b, b.first(), Format::Manuscript);
        assert_eq!(word[0].text, "2 open comments will be visible in the document");
        assert_eq!(word[0].places.len(), 2);
        assert!(word[0].serious && !Survey::of(&b, b.first()).checks(&b, b.first(), Format::Text)[0].serious);
        b.node_mut(chapter).exclude = true;
        assert_eq!(texts(&b, Format::Text), ["2 scenes are left out"]);
        assert!(!Survey::of(&b, b.first()).has_story);
    }
}
