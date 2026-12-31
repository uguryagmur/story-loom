use crate::{
    Book, Filter, NodeId,
    find::{Query, Search},
    moment::takes_part,
};

impl Filter {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
    /// Whether a scene passes: every part of the filter that is set must match, and within
    /// one part any of its values is enough. `text` looks in title, synopsis and text with its
    /// footnotes and tables.
    pub fn matches(&self, book: &Book, scene: NodeId) -> bool {
        let Some(n) = book.get(scene) else { return false };
        let words = self.text.trim();
        (self.labels.is_empty() || !self.labels.is_disjoint(&n.labels))
            && (self.keywords.is_empty() || !self.keywords.is_disjoint(&n.keywords))
            && (self.statuses.is_empty() || self.statuses.contains(&n.status))
            && (self.characters.is_empty() || self.characters.iter().any(|c| takes_part(n, *c)))
            && (self.places.is_empty() || n.place.is_some_and(|p| self.places.contains(&p)))
            && (self.plotlines.is_empty() || !self.plotlines.is_disjoint(&n.plotlines))
            && (words.is_empty() || {
                let wanted = Search::new(&Query { text: words.into(), ..Query::default() }, book.language);
                wanted.is_in(&n.title) || wanted.is_in(&n.synopsis) || wanted.is_in_text(&n.text)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Format, LabelId, Language, Para, SheetId, Status, Table};
    use std::sync::Arc;

    #[test]
    fn all_parts_must_match_with_any_of_their_values() {
        let mut b = Book::new("", "", Language::Turkish);
        let id = b.scenes()[0];
        let n = b.node_mut(id);
        n.labels = [LabelId(1), LabelId(2)].into();
        n.keywords = ["deniz".to_string()].into();
        n.status = Status::Draft;
        n.pov = Some(SheetId(5));
        n.characters = [SheetId(6)].into();
        n.place = Some(SheetId(7));

        let all = Filter {
            labels: [LabelId(2), LabelId(3)].into(),
            keywords: ["deniz".to_string(), "kum".to_string()].into(),
            statuses: [Status::Draft, Status::Done].into(),
            characters: [SheetId(5)].into(),
            places: [SheetId(7)].into(),
            ..Filter::default()
        };
        assert!(Filter::default().is_empty() && !all.is_empty());
        assert!(Filter::default().matches(&b, id) && all.matches(&b, id));
        assert!(Filter { characters: [SheetId(6)].into(), ..Filter::default() }.matches(&b, id));
        for wrong in [
            Filter { labels: [LabelId(3)].into(), ..all.clone() },
            Filter { keywords: ["kum".to_string()].into(), ..all.clone() },
            Filter { statuses: [Status::Idea].into(), ..all.clone() },
            Filter { characters: [SheetId(7)].into(), ..all.clone() },
            Filter { places: [SheetId(5)].into(), ..all.clone() },
            Filter { plotlines: [crate::PlotlineId(1)].into(), ..all.clone() },
            Filter { text: "yok".into(), ..all.clone() },
        ] {
            assert!(!wrong.matches(&b, id), "{wrong:?}");
        }
        assert!(!Filter::default().matches(&b, NodeId(999)));
    }

    #[test]
    fn text_looks_in_footnotes_and_tables() {
        let mut b = Book::new("", "", Language::German);
        let id = b.scenes()[0];
        let mut p = Para::plain("Text");
        p.push_note(Arc::new("Eine Fußnote".into()), Format::default());
        let mut table = Table::new(1, 2);
        table.rows[0][1] = "Zelle".into();
        b.node_mut(id).text = vec![p, Para::table(table, "")].into();
        let matches = |s: &str| Filter { text: s.into(), ..Filter::default() }.matches(&b, id);
        assert!(matches("fussnote") && matches("ZELLE") && !matches("Zeile"));
    }

    #[test]
    fn text_looks_in_title_synopsis_and_text() {
        let mut b = Book::new("", "", Language::Turkish);
        let id = b.scenes()[0];
        let n = b.node_mut(id);
        (n.title, n.synopsis, n.text) = ("Isparta".into(), "İzmir yolu".into(), "Gece\nÇığlık".into());
        let matches = |s: &str| Filter { text: s.into(), ..Filter::default() }.matches(&b, id);
        assert!(matches("ısparta") && matches(" izmir YOLU ") && matches("çığ") && matches("  "));
        assert!(!matches("isparta") && !matches("gece çığlık"));
    }
}
