//! Screenplays in their usual layout, made to fit the page of a book.

use super::{
    breaks::Goal,
    flow::{Row, text_rows},
    layout::{Look, Press},
    para::{Setting, alignment},
    text::add_gap,
};
use loom_core::{Align, Language, NOTE, Para, Screen, lang};

impl Press<'_> {
    pub fn screen(&self, screen: Screen, para: &Para, look: Look, rows: &mut Vec<Row>) {
        use Screen::*;
        // Where the lines start and end, as parts of the width.
        let (start, end) = match screen {
            Scene | Action | Transition => (0.0, 1.0),
            Character => (0.37, 1.0),
            Parenthetical => (0.27, 0.72),
            Dialogue => (0.18, 0.78),
        };
        if matches!(screen, Scene | Action | Character | Transition) {
            add_gap(rows);
        }
        let kind = if screen == Scene { look.kind.bold() } else { look.kind };
        let align = match alignment(self.fonts, para) {
            Align::Auto if screen == Transition => Align::Right,
            Align::Auto => Align::Left,
            own => own,
        };
        let capitals = matches!(screen, Scene | Character | Transition)
            .then(|| in_capitals(para, self.fonts.language()));
        let measure = self.page.measure;
        let setting =
            Setting { flush: true, ..Setting::new(kind, measure * (end - start), Goal::Ragged, align) };
        let lines = self.set(capitals.as_ref().unwrap_or(para), setting);
        let mut new = text_rows(lines.into_iter().map(|l| l.shifted(measure * start)).collect());
        if matches!(screen, Scene | Character | Parenthetical) {
            new = new.into_iter().map(Row::together).collect();
        }
        rows.append(&mut new);
    }
}

fn in_capitals(para: &Para, language: Language) -> Para {
    let mut out = para.like();
    let mut notes = para.notes.iter();
    for (range, format) in para.segments() {
        for (i, part) in para.text[range].split(NOTE).enumerate() {
            if i > 0
                && let Some(note) = notes.next()
            {
                out.push_note(note.clone(), format);
            }
            out.push(&lang::upper(language, part), format);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{Format, Style, Text};

    #[test]
    fn capitals_keep_formats_and_footnotes() {
        let mut para = Para::plain("iç. ");
        para.push("ışık", Format { style: Style::ITALIC, ..Format::default() });
        para.push_note(Text::from("Note").into(), Format::default());
        para.push(" – gece", Format::default());
        let upper = in_capitals(&para, Language::Turkish);
        assert_eq!(upper.text, format!("İÇ. IŞIK{NOTE} – GECE"));
        assert_eq!((upper.notes.len(), upper.marks.len()), (1, 1));
        assert_eq!(&upper.text[upper.marks[0].start..upper.marks[0].end], "IŞIK");
    }
}
