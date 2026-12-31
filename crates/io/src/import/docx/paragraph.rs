//! One paragraph: from its runs to lines of the book.

use super::*;
use crate::import::{
    split::Role,
    styles::{Side, Style},
};
use changes::place;
use loom_core::{Edit, Format};

/// A paragraph while it is read.
#[derive(Default)]
pub struct Open {
    pub para: Para,
    pub style: Style,
    pub props: Props,
    /// Pictures before the first word.
    pub before: Vec<Line>,
    /// Pictures and text boxes that go below the paragraph.
    pub after: Vec<Line>,
    /// Remarks on a place and not on words.
    pub places: Vec<(usize, usize)>,
    /// The end of the paragraph is new or was deleted.
    pub end: Option<Change>,
    pub joins_next: bool,
    pub ends_section: bool,
}

impl Open {
    /// Takes the text away. Remarks on places in it are on the start of what follows.
    fn take_text(&mut self) -> Para {
        self.places.iter_mut().for_each(|(at, _)| *at = 0);
        std::mem::take(&mut self.para)
    }
}

impl Document {
    fn open(&mut self) -> &mut Open {
        // Text goes on after a paragraph inside a paragraph, as in shapes from PowerPoint.
        self.para.get_or_insert_with(|| Open { style: self.styles.get(None), ..Open::default() })
    }

    /// The pile for words at the current place.
    fn around(&mut self) -> Result<Option<CommentId>, Problem> {
        let change = self.changes.insert(&mut self.remarks);
        if self.open_comments.is_empty() && change.is_none() {
            return Ok(None);
        }
        if let Some((of, pile)) = self.around
            && of == change
        {
            return Ok(Some(pile));
        }
        let now = self.open_comments.iter().copied().chain(change);
        let pile = self.remarks.pile(now.map(|remark| On { remark, beside: false }).collect())?;
        self.around = Some((change, pile));
        Ok(Some(pile))
    }

    pub fn push(&mut self, text: &str) -> Result<(), Problem> {
        // The sign of a footnote, such as "*".
        let sign = self.own_sign && text.trim().chars().count() < 4;
        if self.fields.contains(&true) || text.is_empty() || sign {
            return Ok(());
        }
        self.found();
        if self.changes.deleting() {
            let words = text.replace('\u{2028}', "\n");
            if let Some(remark) = self.changes.delete(&words, &mut self.remarks) {
                self.beside(remark);
            }
            return Ok(());
        }
        let comment = self.around()?;
        let (run, run_style) = (self.run.clone(), self.run_style.clone());
        let p = self.open();
        let titled = matches!(p.style.purpose, Purpose::Heading(_) | Purpose::Title);
        let mut format = if titled {
            run.format(&run_style, &Props::default())
        } else {
            run.format(&run_style, &p.style.props)
        };
        format.comment = comment;
        if text.contains(['\n', '\r']) {
            p.para.push(&text.replace("\r\n", " ").replace(['\n', '\r'], " "), format);
        } else {
            p.para.push(text, format);
        }
        Ok(())
    }

    /// A reference to a footnote or endnote, by kind and number.
    pub fn push_note(&mut self, id: &(bool, String)) -> Result<(), Problem> {
        if self.fields.contains(&true) {
            return Ok(());
        }
        // A note can be referred to more than once.
        let Some(note) = self.notes.get(id) else { return Ok(()) };
        let (text, changes) = (note.text.clone(), note.changes.clone());
        self.budget.take(
            size(&note.pictures) + pieces::bytes(&Para { notes: vec![text.clone()], ..Para::default() }),
        )?;
        let pictures = note.pictures.clone();
        changes.into_iter().for_each(|c| self.beside(c));
        if self.changes.deleting() {
            return if text.is_empty() {
                Ok(())
            } else {
                self.push(&format!(" [{}]", text.readable().join(" ")))
            };
        }
        let comment = self.around()?;
        let p = self.open();
        p.after.extend(pictures);
        if !text.is_empty() {
            p.para.push_note(text, Format { comment, ..Format::default() });
        }
        Ok(())
    }

    /// Something was said about this place, not about words.
    pub fn beside(&mut self, remark: usize) {
        let Some(p) = &mut self.para else {
            self.waiting.push(remark);
            return;
        };
        let place = (p.para.text.len(), remark);
        if p.places.last() != Some(&place) {
            p.places.push(place);
        }
    }

    pub fn page_break(&mut self) -> Result<(), Problem> {
        let Some(p) = &mut self.para else { return Ok(()) };
        if p.para.text.trim().is_empty() && p.before.is_empty() && p.after.is_empty() {
            // Spaces and empty lines before a new page say nothing.
            let spaces = p.take_text();
            self.waiting.extend(self.remarks.taken_from(&spaces).iter().map(|on| on.remark));
            self.new_page = true;
            return Ok(());
        }
        // What follows in the same paragraph goes to the next page, and so does its end.
        let rest = Open {
            style: p.style.clone(),
            props: p.props.clone(),
            end: p.end.take(),
            joins_next: std::mem::take(&mut p.joins_next),
            ends_section: std::mem::take(&mut p.ends_section),
            ..Open::default()
        };
        self.end_para()?;
        self.new_page = true;
        self.para = Some(rest);
        Ok(())
    }

    pub fn push_picture(&mut self, line: Line) {
        let p = self.open();
        if p.para.text.trim().is_empty() {
            let spaces = p.take_text();
            p.before.push(line);
            self.waiting.extend(self.remarks.taken_from(&spaces).iter().map(|on| on.remark));
        } else {
            p.after.push(line);
        }
    }

    /// Gives remarks on places the word before them, or the first one of the paragraph.
    fn place_remarks(&mut self, p: &mut Open) -> Result<(), Problem> {
        if p.para.text.trim().is_empty() {
            for (_, remark) in p.places.drain(..) {
                if let Some(Edit::Deleted(words)) = self.remarks.change(remark) {
                    words.push('\n');
                }
                self.waiting.push(remark);
            }
            return Ok(());
        }
        let mut on = vec![];
        let waiting = self.waiting.drain(..).map(|remark| (0, remark));
        for (at, remark) in waiting.chain(p.places.drain(..)) {
            let word = place(self.remarks.change(remark), &p.para.text, at);
            self.budget.take(word.len())?;
            on.push((word, remark));
        }
        let on = on.into_iter().map(|(word, remark)| (word, On { remark, beside: true })).collect();
        self.remarks.put(&mut p.para, on)
    }

    /// Ends a paragraph that was to go on in the next one.
    pub fn end_joined(&mut self) -> Result<(), Problem> {
        if let Some(p) = self.joined.take() {
            self.para = Some(p);
            self.end_para()?;
        }
        Ok(())
    }

    pub fn end_para(&mut self) -> Result<(), Problem> {
        // Field codes stay within a paragraph; a missing end must not hide the rest.
        self.fields.iter_mut().for_each(|f| *f = false);
        let Some(mut p) = self.para.take() else { return Ok(()) };
        match p.end.take() {
            Some(change) => {
                let remark = self.changes.end_of_para(&change, &mut self.remarks);
                let place = (p.para.text.len(), remark);
                if p.places.last() != Some(&place) {
                    p.places.push(place);
                }
            }
            None => self.changes.untouched(),
        }
        if std::mem::take(&mut p.joins_next) {
            self.joined = Some(p);
            return Ok(());
        }
        self.place_remarks(&mut p)?;

        let style = &p.style;
        if style.purpose == Purpose::Contents && !p.para.text.trim().is_empty() {
            self.dropped.contents = true;
            self.waiting.extend(self.remarks.taken_from(&p.para).iter().map(|on| on.remark));
            return Ok(());
        }
        let is_caption = style.purpose == Purpose::Caption && p.before.is_empty();
        if is_caption {
            self.dropped.notes += p.para.notes.len();
            p.para = pieces::without_notes(std::mem::take(&mut p.para));
        }
        if is_caption
            && let Some(last) = self.sinks.last_mut().and_then(|s| s.last_mut())
            && matches!(last.para.kind, ParaKind::Image(_) | ParaKind::Table)
            && last.para.text.is_empty()
        {
            for (at, format) in p.para.segments() {
                last.para.push(&p.para.text[at].replace('\u{2028}', " "), format);
            }
            return self.emit(p.after);
        }

        let ends_section = p.ends_section;
        let list = self.lists.get(&p.props, &style.props);
        let role = match (p.props.outline, style.purpose, style.props.outline) {
            (Some(n @ 0..9), ..) => Role::Heading(n + 1),
            (Some(_), ..) => Role::Text,
            (None, Purpose::Heading(n), _) => Role::Heading(n),
            (None, Purpose::Title, _) => Role::Title,
            (None, _, Some(n @ 0..9)) => Role::Heading(n + 1),
            _ if list.chapter => Role::Heading(1),
            _ => Role::Text,
        };
        p.para.kind = match style.purpose {
            Purpose::Quote => ParaKind::Quote,
            Purpose::Screen(kind) => ParaKind::Screen(kind),
            _ => list.kind,
        };
        p.para.align = match p.props.side.or(style.props.side) {
            Some(Side::Center) => Align::Center,
            Some(Side::Right) => Align::Right,
            Some(Side::Left) => {
                self.left += 1;
                Align::Left
            }
            Some(Side::Both) => {
                self.justified += 1;
                Align::Auto
            }
            None => Align::Auto,
        };
        let new_page =
            std::mem::take(&mut self.new_page) || p.props.new_page.or(style.props.new_page).unwrap_or(false);
        let numbered = role != Role::Text && (list.chapter || list.kind == ParaKind::Numbered);
        let mut lines = p.before;
        let empty = p.para.text.trim().is_empty();
        if role == Role::Text {
            let mut own = pieces::lines(p.para);
            if !lines.is_empty() && own[0].text.trim().is_empty() {
                own.remove(0);
            }
            lines.extend(own.into_iter().map(|para| Line { para, ..Line::default() }));
        } else if !lines.is_empty() && empty && !numbered {
            // A picture in a heading style is no heading.
        } else {
            lines.push(Line { para: p.para, role, numbered, ..Line::default() });
        }
        if let Some(l) = lines.first_mut() {
            l.new_page = new_page;
        }
        self.new_page = ends_section;
        let alone = is_caption && lines.len() == 1 && p.after.is_empty();
        lines.append(&mut p.after);
        self.emit(lines)?;
        if alone {
            self.caption = self.sinks.last().map(|s| (self.sinks.len(), s.len()));
        }
        Ok(())
    }
}
