//! What keys do to a text. Plain functions on [`Text`], without cursor or window.

use loom_core::{Align, Format, Para, ParaKind, Pos, Text};
use std::{ops::Range, sync::Arc};

fn insert_para(t: &mut Text, at: usize, para: Para) {
    let mut paras = t.paras().to_vec();
    paras.insert(at, Arc::new(para));
    *t = paras.into();
}
fn remove_para(t: &mut Text, at: usize) {
    let mut paras = t.paras().to_vec();
    paras.remove(at);
    *t = paras.into();
}
/// A picture or a table, whose text is its caption.
fn is_image(p: &Para) -> bool {
    matches!(p.kind, ParaKind::Image(_) | ParaKind::Table)
}
pub fn set_shape(t: &mut Text, para: usize, kind: ParaKind, align: Align) {
    let p = t.para(para);
    if (p.kind, p.align) != (kind, align) {
        let p = t.para_mut(para);
        (p.kind, p.align) = (kind, align);
    }
}
fn end_of(t: &Text, para: usize) -> Pos {
    Pos::new(para, t.para(para).text.len())
}

/// [`Text::replace`] puts new text below an image; this puts it into the caption.
fn caption(t: &mut Text, para: usize, bytes: Range<usize>, s: &str, format: Format) -> Pos {
    let old = t.para(para);
    let mut new = old.like();
    new.push_from(old, 0..bytes.start);
    new.push(&s.replace('\n', " "), format);
    let end = new.text.len();
    new.push_from(old, bytes.end..old.text.len());
    *t.para_mut(para) = new;
    Pos::new(para, end)
}

/// Whether a selection over several paragraphs ends in front of a picture, table or break, which
/// it does not include then.
fn stops_before(t: &Text, a: Pos, b: Pos) -> bool {
    a.para < b.para && b.byte == 0 && t.para(b.para).is_block() && (a, b) != (t.start(), t.end())
}

/// What [`delete`] takes away.
pub fn selected(t: &Text, range: Range<Pos>) -> Text {
    let (a, b) = (t.clamp(range.start), t.clamp(range.end));
    let part = t.slice(a..b);
    if !stops_before(t, a, b) {
        return part;
    }
    let paras = part.paras();
    paras[..paras.len() - 1].to_vec().into()
}

/// Deletes a selection. `range` is in order.
pub fn delete(t: &mut Text, range: Range<Pos>) -> Pos {
    let (a, mut b) = (t.clamp(range.start), t.clamp(range.end));
    if a == b {
        return a;
    }
    if a == t.start() && b == t.end() && (a.para != b.para || !is_image(t.para(0))) {
        let align = t.para(0).align;
        *t = Text::default();
        set_shape(t, 0, ParaKind::Body, align);
        return a;
    }
    if a.para == b.para {
        return if is_image(t.para(a.para)) {
            caption(t, a.para, a.byte..b.byte, "", Format::default())
        } else {
            t.delete(a..b)
        };
    }
    let stops = stops_before(t, a, b);
    if stops {
        b = end_of(t, b.para - 1);
    }
    if a.byte == 0 && t.para(a.para).is_block() {
        // The paragraph that stays in its place takes what is left of the last one.
        let last = t.para(b.para);
        let shape = if stops || last.is_block() { &Para::default() } else { last };
        let place = Para { align: shape.align, ..Para::of(shape.kind, "") };
        *t.para_mut(a.para) = place;
        b = t.clamp(b);
    }
    t.delete(a..b)
}

/// Replaces a range with plain text; line breaks start new paragraphs.
pub fn insert(t: &mut Text, range: Range<Pos>, s: &str, format: Format) -> Pos {
    let at = if range.is_empty() { t.clamp(range.start) } else { delete(t, range) };
    let p = t.para(at.para);
    if is_image(p) {
        return caption(t, at.para, at.byte..at.byte, s, format);
    }
    let (kind, align, block) = (p.kind, p.align, p.is_block());
    let end = t.insert(at..at, s, format);
    if !block {
        // Text typed into an empty heading stays a heading.
        set_shape(t, at.para, kind, align);
    }
    end
}

/// Whether something pasted into the caption of a picture or table stays there. Everything else goes
/// below it.
pub fn fits_caption(p: &Para, with: &Text) -> bool {
    is_image(p) && is_words(with)
}
fn is_words(with: &Text) -> bool {
    with.paras().len() == 1 && !with.para(0).is_block()
}

/// Replaces a range with formatted text.
pub fn paste(t: &mut Text, range: Range<Pos>, with: &Text) -> Pos {
    let mut at = if range.is_empty() { t.clamp(range.start) } else { delete(t, range) };
    let p = t.para(at.para);
    let words_only = is_words(with);
    if is_image(p) {
        if words_only {
            // The footnotes stay with the words.
            let old = t.para(at.para);
            let (mut new, words) = (old.like(), with.para(0));
            new.push_from(old, 0..at.byte);
            new.push_from(words, 0..words.text.len());
            let end = Pos::new(at.para, new.text.len());
            new.push_from(old, at.byte..old.text.len());
            *t.para_mut(at.para) = new;
            return end;
        }
        at = end_of(t, at.para);
    }
    let (kind, align) = (p.kind, p.align);
    let end = t.replace(at..at, with);
    if words_only
        && !matches!(kind, ParaKind::Body | ParaKind::SceneBreak | ParaKind::Image(_) | ParaKind::Table)
    {
        set_shape(t, at.para, kind, align);
    }
    end
}

/// Whether Enter would end a list or quotation instead of beginning a new line.
pub fn leaves_list(t: &Text, range: &Range<Pos>) -> bool {
    let p = t.para(t.clamp(range.start).para);
    range.is_empty()
        && p.text.is_empty()
        && matches!(p.kind, ParaKind::Quote | ParaKind::Bullet | ParaKind::Numbered)
}
/// Whether the place is the start of words that follow other words.
pub fn joins(t: &Text, at: Pos) -> bool {
    at.byte == 0 && at.para > 0 && !t.para(at.para).is_block() && !t.para(at.para - 1).is_block()
}

pub fn enter(t: &mut Text, range: Range<Pos>) -> Pos {
    let at = if range.is_empty() { t.clamp(range.start) } else { delete(t, range) };
    let p = t.para(at.para);
    let (kind, len) = (p.kind, p.text.len());
    match kind {
        ParaKind::Image(_) | ParaKind::Table | ParaKind::SceneBreak => {
            // Otherwise nothing could be written above a picture that starts the text.
            let above = at.para == 0 && t.paras().len() > 1;
            let new = if above { 0 } else { at.para + 1 };
            insert_para(t, new, Para::default());
            Pos::new(new, 0)
        }
        ParaKind::Body if p.text.trim() == "***" => {
            *t.para_mut(at.para) = Para::of(ParaKind::SceneBreak, "");
            open_after(t, at.para)
        }
        ParaKind::Quote | ParaKind::Bullet | ParaKind::Numbered if len == 0 => {
            t.para_mut(at.para).kind = ParaKind::Body;
            at
        }
        ParaKind::Heading(_) if at.byte == 0 => {
            insert_para(t, at.para, Para::default());
            Pos::new(at.para + 1, 0)
        }
        _ => {
            let end = t.insert(at..at, "\n", Format::default());
            if matches!(kind, ParaKind::Heading(_)) && at.byte == len {
                set_shape(t, end.para, ParaKind::Body, Align::Auto);
            }
            end
        }
    }
}

/// The start of the paragraph after this one, which is added at the end of the text.
fn open_after(t: &mut Text, para: usize) -> Pos {
    if para + 1 == t.paras().len() {
        insert_para(t, para + 1, Para::default());
    }
    Pos::new(para + 1, 0)
}

/// Puts an image or a break at the cursor.
pub fn insert_block(t: &mut Text, range: Range<Pos>, block: ParaKind) -> Pos {
    insert_para_block(t, range, Para::of(block, ""))
}
/// Puts a footnote at a place. The words around it keep their formats.
pub fn insert_note(t: &mut Text, at: Pos, note: Arc<Text>) {
    let old = t.para(at.para);
    let mut new = old.like();
    new.push_from(old, 0..at.byte);
    new.push_note(note, old.typing_format(at.byte));
    new.push_from(old, at.byte..old.text.len());
    *t.para_mut(at.para) = new;
}
/// Takes away an image, a break or a table with its caption.
pub fn remove_block(t: &mut Text, para: usize) -> Pos {
    if t.paras().len() == 1 {
        *t = Text::default();
        return t.start();
    }
    remove_para(t, para);
    if para < t.paras().len() { Pos::new(para, 0) } else { end_of(t, para - 1) }
}

/// Like [`insert_block`] with a paragraph that is made already, such as a table.
pub fn insert_para_block(t: &mut Text, range: Range<Pos>, block: Para) -> Pos {
    let at = if range.is_empty() { t.clamp(range.start) } else { delete(t, range) };
    let p = t.para(at.para);
    let place = if p.is_block() {
        at.para + 1
    } else if p.text.is_empty() {
        *t.para_mut(at.para) = block;
        return open_after(t, at.para);
    } else if at.byte == 0 {
        at.para
    } else {
        if at.byte < p.text.len() {
            t.insert(at..at, "\n", Format::default());
        }
        at.para + 1
    };
    insert_para(t, place, block);
    open_after(t, place)
}

/// What the backspace key deletes. In Arabic and Hindi a syllable is typed with several keys, so
/// the last sign goes first and not the whole syllable.
fn before(t: &Text, at: Pos) -> Pos {
    let last = t.para(at.para).text[..at.byte].chars().next_back();
    match last.filter(|c| ('\u{590}'..='\u{109F}').contains(c)) {
        Some(c) => Pos::new(at.para, at.byte - c.len_utf8()),
        None => t.prev(at),
    }
}

pub fn backspace(t: &mut Text, at: Pos) -> Pos {
    let at = t.clamp(at);
    let p = t.para(at.para);
    if at.byte > 0 {
        return delete(t, before(t, at)..at);
    }
    match p.kind {
        ParaKind::Heading(_) | ParaKind::Quote | ParaKind::Bullet | ParaKind::Numbered => {
            t.para_mut(at.para).kind = ParaKind::Body;
            return at;
        }
        ParaKind::SceneBreak | ParaKind::Image(_) if p.text.is_empty() => {
            remove_para(t, at.para);
            return if at.para > 0 { end_of(t, at.para - 1) } else { at };
        }
        _ if at.para == 0 => return at,
        _ => {}
    }
    let before = t.para(at.para - 1);
    if before.kind == ParaKind::SceneBreak || (before.text.is_empty() && !before.is_block()) {
        remove_para(t, at.para - 1);
        return Pos::new(at.para - 1, 0);
    }
    if before.is_block() {
        // A picture is not deleted by accident: first the cursor goes into its caption.
        if p.text.is_empty() && !p.is_block() {
            remove_para(t, at.para);
        }
        return end_of(t, at.para - 1);
    }
    if p.is_block() { end_of(t, at.para - 1) } else { t.delete(t.prev(at)..at) }
}

pub fn delete_forward(t: &mut Text, at: Pos) -> Pos {
    let at = t.clamp(at);
    let p = t.para(at.para);
    if at.byte < p.text.len() {
        return delete(t, at..t.next(at));
    }
    let next = t.paras().get(at.para + 1).map(|p| p.kind);
    if p.kind == ParaKind::SceneBreak || (p.text.is_empty() && !p.is_block() && next.is_some()) {
        remove_para(t, at.para);
        return t.clamp(at);
    }
    match next {
        Some(ParaKind::SceneBreak) => remove_para(t, at.para + 1),
        Some(ParaKind::Image(_) | ParaKind::Table) | None => {}
        Some(_) if p.is_block() => {}
        Some(_) => _ = t.delete(at..t.next(at)),
    }
    at
}

/// Gives paragraphs a kind. Quotes and lists that already have it become body text.
pub fn set_kind(t: &mut Text, paras: Range<usize>, kind: ParaKind) {
    let list = matches!(kind, ParaKind::Quote | ParaKind::Bullet | ParaKind::Numbered);
    let off = list && paras.clone().all(|i| t.para(i).is_block() || t.para(i).kind == kind);
    for i in paras {
        let p = t.para(i);
        if !p.is_block() {
            set_shape(t, i, if off { ParaKind::Body } else { kind }, p.align);
        }
    }
}

/// Aligns paragraphs, or resets them if they already are aligned like that.
pub fn set_align(t: &mut Text, paras: Range<usize>, align: Align) {
    let off = paras.clone().all(|i| t.para(i).align == align);
    for i in paras {
        let kind = t.para(i).kind;
        set_shape(t, i, kind, if off { Align::Auto } else { align });
    }
}

/// Text from another program with one line per paragraph and nothing invisible.
pub fn clean(s: &str) -> String {
    loom_core::lang::composed(s)
        .replace("\r\n", "\n")
        .replace(['\r', '\u{B}', '\u{C}', '\u{2028}', '\u{2029}'], "\n")
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .filter(|c| !matches!(c, '\u{FEFF}' | '\u{AD}'))
        .collect()
}

/// Where a word to the right goes: macOS stops behind a word, other systems before the next.
pub fn word_right(t: &Text, at: Pos, mac: bool) -> Pos {
    let end = t.next_word(at);
    if mac || end.para != at.para {
        return end;
    }
    let rest = &t.para(end.para).text[end.byte..];
    Pos::new(end.para, end.byte + rest.find(char::is_alphanumeric).unwrap_or(rest.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ParaKind::*;
    use loom_core::{AssetId, Style, Table};

    fn p(para: usize, byte: usize) -> Pos {
        Pos::new(para, byte)
    }
    fn text(paras: &[(ParaKind, &str)]) -> Text {
        paras.iter().map(|(k, s)| Para::of(*k, *s)).collect::<Vec<_>>().into()
    }
    fn kinds(t: &Text) -> Vec<ParaKind> {
        t.check();
        t.paras().iter().map(|p| p.kind).collect()
    }
    const PIC: ParaKind = Image(AssetId(7));

    #[test]
    fn typing_keeps_the_kind_of_the_paragraph() {
        for kind in [Heading(2), Quote, Bullet, Numbered] {
            let mut t = text(&[(kind, "")]);
            assert_eq!(insert(&mut t, p(0, 0)..p(0, 0), "ağ", Format::default()), p(0, 3));
            assert_eq!(kinds(&t), [kind]);
        }
        let mut t = text(&[(PIC, "old")]);
        assert_eq!(insert(&mut t, p(0, 0)..p(0, 3), "a\nb", Format::default()), p(0, 3));
        assert_eq!((t.plain().as_str(), kinds(&t)), ("a b", vec![PIC]));
    }

    #[test]
    fn enter() {
        let go = |paras: &[(ParaKind, &str)], at| {
            let mut t = text(paras);
            let end = super::enter(&mut t, at..at);
            (kinds(&t), t.plain(), end)
        };
        assert_eq!(go(&[(Heading(1), "One")], p(0, 3)), (vec![Heading(1), Body], "One\n".into(), p(1, 0)));
        assert_eq!(go(&[(Heading(1), "One")], p(0, 0)), (vec![Body, Heading(1)], "\nOne".into(), p(1, 0)));
        assert_eq!(go(&[(Bullet, "One")], p(0, 3)), (vec![Bullet, Bullet], "One\n".into(), p(1, 0)));
        assert_eq!(go(&[(Bullet, "")], p(0, 0)), (vec![Body], String::new(), p(0, 0)));
        assert_eq!(go(&[(Body, "***")], p(0, 3)), (vec![SceneBreak, Body], "\n".into(), p(1, 0)));
        assert_eq!(go(&[(Body, "***"), (Body, "x")], p(0, 3)).2, p(1, 0));
        assert_eq!(go(&[(PIC, "cap")], p(0, 1)), (vec![PIC, Body], "cap\n".into(), p(1, 0)));
        assert_eq!(go(&[(PIC, ""), (Body, "x")], p(0, 0)), (vec![Body, PIC, Body], "\n\nx".into(), p(0, 0)));
    }

    #[test]
    fn backspace_at_the_start() {
        let go = |paras: &[(ParaKind, &str)], at| {
            let mut t = text(paras);
            let end = backspace(&mut t, at);
            (kinds(&t), t.plain(), end)
        };
        assert_eq!(go(&[(Body, "a"), (Quote, "b")], p(1, 0)), (vec![Body, Body], "a\nb".into(), p(1, 0)));
        assert_eq!(go(&[(Body, "a"), (Body, "b")], p(1, 0)), (vec![Body], "ab".into(), p(0, 1)));
        assert_eq!(go(&[(Body, "b")], p(0, 0)), (vec![Body], "b".into(), p(0, 0)));
        assert_eq!(go(&[(SceneBreak, ""), (Body, "b")], p(1, 0)), (vec![Body], "b".into(), p(0, 0)));
        assert_eq!(go(&[(SceneBreak, "")], p(0, 0)), (vec![Body], String::new(), p(0, 0)));
        assert_eq!(go(&[(PIC, "cap"), (Body, "b")], p(1, 0)), (vec![PIC, Body], "cap\nb".into(), p(0, 3)));
        assert_eq!(go(&[(PIC, "cap"), (Body, "")], p(1, 0)), (vec![PIC], "cap".into(), p(0, 3)));
        assert_eq!(go(&[(Body, "a"), (PIC, "cap")], p(1, 0)), (vec![Body, PIC], "a\ncap".into(), p(0, 1)));
        // A table without a caption is not an empty paragraph.
        for first in [Para::of(PIC, "cap"), Para::table(Table::new(1, 1), "cap")] {
            let start: Text = vec![first, Para::table(Table::new(1, 2), ""), Para::plain("b")].into();
            let mut t = start.clone();
            assert_eq!(backspace(&mut t, p(1, 0)), p(0, 3));
            assert_eq!(t, start);
        }
    }

    #[test]
    fn deleting_across_pictures_and_breaks() {
        let all = [(Body, "one"), (PIC, "cap"), (Body, "two")];
        let mut t = text(&all);
        assert_eq!(delete(&mut t, p(0, 1)..p(1, 0)), p(0, 1));
        assert_eq!((t.plain().as_str(), kinds(&t)), ("o\ncap\ntwo", vec![Body, PIC, Body]));
        let mut t = text(&all);
        assert_eq!(delete(&mut t, p(1, 0)..p(2, 1)), p(1, 0));
        assert_eq!((t.plain().as_str(), kinds(&t)), ("one\nwo", vec![Body, Body]));
        let mut t = text(&[(SceneBreak, ""), (PIC, "cap")]);
        delete(&mut t, p(0, 0)..p(1, 3));
        assert!(t.is_empty());
        // From in front of a break or picture into the caption of the next: both go, and what is left
        // of the caption stays as words.
        let mut t = text(&[(SceneBreak, ""), (PIC, "caption"), (Body, "two")]);
        assert_eq!(delete(&mut t, p(0, 0)..p(1, 3)), p(0, 0));
        assert_eq!((t.plain().as_str(), kinds(&t)), ("tion\ntwo", vec![Body, Body]));
        // Up to the front of the next one: only the first goes.
        let mut t = text(&[(SceneBreak, ""), (PIC, "cap")]);
        assert_eq!(delete(&mut t, p(0, 0)..p(1, 0)), p(0, 0));
        assert_eq!(kinds(&t), [Body, PIC]);
        let mut t = text(&[(PIC, "one"), (PIC, "two"), (PIC, "cap")]);
        assert_eq!(delete(&mut t, p(0, 0)..p(2, 0)), p(0, 0));
        assert_eq!((t.plain().as_str(), kinds(&t)), ("\ncap", vec![Body, PIC]));
        // A heading that is cut in two stays one.
        let mut t = text(&[(SceneBreak, ""), (Heading(2), "title")]);
        delete(&mut t, p(0, 0)..p(1, 2));
        assert_eq!((t.plain().as_str(), kinds(&t)), ("tle", vec![Heading(2)]));
        // Nothing selected, nothing gone.
        let mut t = text(&[(SceneBreak, "")]);
        delete(&mut t, p(0, 0)..p(0, 0));
        assert_eq!(kinds(&t), [SceneBreak]);
        let mut t = text(&all);
        assert_eq!(delete_forward(&mut t, p(0, 3)), p(0, 3));
        assert_eq!(t, text(&all));
        let mut t = text(&[(Body, "a"), (SceneBreak, ""), (Body, "b")]);
        delete_forward(&mut t, p(0, 1));
        delete_forward(&mut t, p(0, 1));
        assert_eq!(t.plain(), "ab");
    }

    #[test]
    fn blocks_go_between_words() {
        let go = |s: &str, at| {
            let mut t = Text::from(s);
            let end = insert_block(&mut t, at..at, SceneBreak);
            (kinds(&t), t.plain(), end)
        };
        assert_eq!(go("", p(0, 0)), (vec![SceneBreak, Body], "\n".into(), p(1, 0)));
        assert_eq!(go("ab", p(0, 0)), (vec![SceneBreak, Body], "\nab".into(), p(1, 0)));
        assert_eq!(go("ab", p(0, 1)), (vec![Body, SceneBreak, Body], "a\n\nb".into(), p(2, 0)));
        assert_eq!(go("ab\nc", p(0, 2)), (vec![Body, SceneBreak, Body], "ab\n\nc".into(), p(2, 0)));
    }

    #[test]
    fn rich_words_do_not_change_a_heading() {
        let mut t = text(&[(Heading(1), "")]);
        let mut with = Text::from("bold");
        with.format(p(0, 0)..p(0, 4), |f| f.style = Style::BOLD);
        paste(&mut t, p(0, 0)..p(0, 0), &with);
        assert_eq!((kinds(&t), t.para(0).marks.len()), (vec![Heading(1)], 1));
    }

    #[test]
    fn cleaning() {
        assert_eq!(clean("a\r\nb\rc\u{B}d\0\u{FEFF}\te"), "a\nb\nc\nd\te");
    }

    #[test]
    fn any_series_of_keys_keeps_the_text_valid() {
        let mut seed = 7u64;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        let start =
            [(Body, "ağ é"), (PIC, "👩‍🚀 x"), (Heading(1), "İı"), (SceneBreak, ""), (Bullet, ""), (Quote, "q")];
        for _ in 0..300 {
            let mut t = text(&start);
            for _ in 0..25 {
                let mut at = || t.clamp(p(next(t.paras().len()), next(12)));
                let (a, b) = (at(), at());
                let (a, b) = (a.min(b), a.max(b));
                let end = match next(9) {
                    0 => insert(&mut t, a..b, "ş", Format::default()),
                    1 => insert(&mut t, a..a, "x\ny", Format::default()),
                    2 => super::enter(&mut t, a..a),
                    3 => super::enter(&mut t, a..b),
                    4 => backspace(&mut t, a),
                    5 => delete_forward(&mut t, a),
                    6 => insert_block(&mut t, a..a, PIC),
                    7 => paste(&mut t, a..b, &text(&start)),
                    _ => delete(&mut t, a..b),
                };
                t.check();
                assert_eq!(t.clamp(end), end);
            }
        }
    }
}
