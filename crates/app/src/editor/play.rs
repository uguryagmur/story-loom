//! Writing a screenplay: Enter and Tab lead from the heading to the action, the name and what is
//! said, and names are offered.

use super::{
    Cursor, Editor, Reveal,
    edit::{self, set_shape},
    is_copy,
};
use crate::{cx::Cx, i18n::tr, widgets};
use eframe::egui::{Area, Id, Key, Modifiers, Order, Pos2, Rect, Sense, Ui, WidgetInfo, pos2, vec2};
use loom_core::{Book, Format, ParaKind, Pos, Screen, SheetKind, Text, TextRef, lang};
use std::ops::Range;

/// Names that fit what stands in the line of a name.
pub struct Offer {
    names: Vec<String>,
    /// The one chosen with the arrows.
    at: Option<usize>,
    /// The line and its words when they were looked up.
    line: (TextRef, usize, String),
    /// She does not want one.
    closed: bool,
}

const OFFERED: usize = 6;

/// What follows a line.
fn next(kind: Screen) -> Screen {
    match kind {
        Screen::Scene => Screen::Action,
        Screen::Action | Screen::Dialogue => Screen::Character,
        Screen::Character | Screen::Parenthetical => Screen::Dialogue,
        Screen::Transition => Screen::Scene,
    }
}
/// What an empty line becomes when Enter is pressed once more.
fn instead(kind: Screen) -> Screen {
    match kind {
        Screen::Action | Screen::Transition => Screen::Scene,
        _ => Screen::Action,
    }
}
/// What Tab leads to at the end of a line.
fn aside(kind: Screen) -> Screen {
    match kind {
        Screen::Character | Screen::Dialogue => Screen::Parenthetical,
        kind => next(kind),
    }
}

pub fn kind_at(t: &Text, para: usize) -> Option<Screen> {
    match t.paras().get(para)?.kind {
        ParaKind::Screen(kind) => Some(kind),
        _ => None,
    }
}
fn is_blank(t: &Text, para: usize) -> bool {
    matches!(t.para(para).text.trim(), "" | "()")
}

/// Turns a line without words into another kind and puts the cursor into it.
fn turn(t: &mut Text, para: usize, kind: Screen) -> Pos {
    let words = if kind == Screen::Parenthetical { "()" } else { "" };
    let end = Pos::new(para, t.para(para).text.len());
    edit::insert(t, Pos::new(para, 0)..end, words, Format::default());
    set_shape(t, para, ParaKind::Screen(kind), Default::default());
    Pos::new(para, words.len() / 2)
}
/// Whether only the bracket of a parenthetical is behind the place.
fn at_end(t: &Text, at: Pos) -> bool {
    let rest = &t.para(at.para).text[at.byte..];
    rest.is_empty() || (kind_at(t, at.para) == Some(Screen::Parenthetical) && rest == ")")
}
fn open(t: &mut Text, at: Pos, kind: Screen) -> Pos {
    let end = Pos::new(at.para, t.para(at.para).text.len());
    let new = t.insert(end..end, "\n", Format::default());
    turn(t, new.para, kind)
}

/// Enter in a line of a screenplay.
pub fn enter(t: &mut Text, range: Range<Pos>) -> Pos {
    let at = if range.is_empty() { t.clamp(range.start) } else { edit::delete(t, range) };
    let Some(kind) = kind_at(t, at.para) else { return edit::enter(t, at..at) };
    if is_blank(t, at.para) {
        turn(t, at.para, if kind == Screen::Parenthetical { Screen::Dialogue } else { instead(kind) })
    } else if at_end(t, at) {
        open(t, at, next(kind))
    } else {
        t.insert(at..at, "\n", Format::default())
    }
}

/// Tab: another kind for an empty line, and what stands beside it at the end of one with words.
pub fn tab(t: &mut Text, at: Pos, back: bool) -> Pos {
    let Some(kind) = kind_at(t, at.para) else { return at };
    if is_blank(t, at.para) {
        let all = Screen::ALL;
        let i = all.iter().position(|k| *k == kind).unwrap_or(0);
        turn(t, at.para, all[(i + if back { all.len() - 1 } else { 1 }) % all.len()])
    } else if at_end(t, at) && !back {
        open(t, at, aside(kind))
    } else {
        at
    }
}

/// The names of the play, the ones most likely to speak now first: in a conversation that is the
/// one who spoke before the last.
fn names(book: &Book, at: TextRef, para: usize) -> Vec<String> {
    let TextRef::Scene(here) = at else { return vec![] };
    let language = book.language;
    let mut out: Vec<(String, String)> = vec![];
    let mut add = |name: &str| {
        // “(V.O.)” is not part of the name.
        let name = name.split('(').next().unwrap_or_default().trim();
        let key = lang::lower(language, name);
        if !name.is_empty() && !out.iter().any(|o| o.0 == key) {
            out.push((key, name.to_owned()));
        }
    };
    let speakers = |id, lines: Range<usize>| {
        let paras = book.get(id).map_or(&[][..], |n| n.text.paras());
        let lines = lines.start.min(paras.len())..lines.end.min(paras.len());
        paras[lines].iter().rev().filter(|p| p.kind == ParaKind::Screen(Screen::Character))
    };
    speakers(here, 0..para).for_each(|p| add(&p.text));
    let scenes = book.scenes();
    let own = scenes.iter().position(|s| *s == here).unwrap_or(0);
    let others = scenes[..own].iter().rev().chain(scenes.iter().skip(own + 1));
    // The line itself is no name yet.
    speakers(here, para + 1..usize::MAX)
        .chain(others.flat_map(|s| speakers(*s, 0..usize::MAX)))
        .for_each(|p| add(&p.text));
    book.sheets.values().filter(|s| s.kind == SheetKind::Character).for_each(|s| add(&s.name));
    if out.len() > 1 && kind_before(book, at, para).is_some() {
        out.swap(0, 1);
    }
    out.into_iter().map(|o| o.1).collect()
}
/// If somebody has just spoken.
fn kind_before(book: &Book, at: TextRef, para: usize) -> Option<Screen> {
    kind_at(book.text(at)?, para.checked_sub(1)?).filter(|k| *k == Screen::Dialogue)
}

impl Editor {
    /// Enter and Tab in a screenplay, and the keys for the names that are offered.
    pub(super) fn play_key(&mut self, cx: &mut Cx, key: Key, m: Modifiers) -> bool {
        let Some(c) = self.cursor.filter(|_| !is_copy(cx.book)) else { return false };
        if m.command || m.alt || cx.book.text(c.text).and_then(|t| kind_at(t, c.head.para)).is_none() {
            return false;
        }
        if let Some(offer) = self.offer.as_mut().filter(|o| !o.closed && !o.names.is_empty() && !m.shift) {
            let last = offer.names.len() - 1;
            let chosen = match key {
                Key::ArrowDown => {
                    offer.at = Some(offer.at.map_or(0, |i| (i + 1).min(last)));
                    return true;
                }
                Key::ArrowUp if offer.at.is_some() => {
                    offer.at = offer.at.and_then(|i| i.checked_sub(1));
                    return true;
                }
                Key::Escape => {
                    offer.closed = true;
                    return true;
                }
                Key::Enter => offer.at,
                Key::Tab => offer.at.or((!offer.line.2.is_empty()).then_some(0)),
                _ => None,
            };
            if let Some(name) = chosen.and_then(|i| offer.names.get(i).cloned()) {
                self.take_name(cx, &name);
                return true;
            }
        }
        match key {
            Key::Enter if !m.shift => self.edit(cx, "typing", true, enter),
            Key::Tab => {
                cx.history.end_run();
                self.edit(cx, "screenplay", false, |t, r| tab(t, r.end, m.shift));
            }
            _ => return false,
        }
        true
    }

    fn take_name(&mut self, cx: &mut Cx, name: &str) {
        let Some(c) = self.cursor else { return };
        self.edit(cx, "typing", true, |t, _| {
            let para = c.head.para;
            let line = Pos::new(para, 0)..Pos::new(para, t.para(para).text.len());
            edit::insert(t, line, name, Format::default())
        });
        self.offer = None;
        self.wants_focus = true;
    }

    pub(super) fn close_offer(&mut self) -> bool {
        let open = self.is_offering();
        self.offer.iter_mut().for_each(|o| o.closed = true);
        open
    }
    fn is_offering(&self) -> bool {
        self.offer.as_ref().is_some_and(|o| !o.closed && !o.names.is_empty())
    }

    fn look_up(&mut self, cx: &Cx) {
        let line =
            self.cursor.filter(|c| c.is_empty() && self.had_focus && self.preedit.is_none()).and_then(|c| {
                let text = cx.book.text(c.text)?;
                let words = &text.para(c.head.para).text;
                let here =
                    kind_at(text, c.head.para) == Some(Screen::Character) && c.head.byte == words.len();
                here.then(|| (c.text, c.head.para, words.clone()))
            });
        let Some(line) = line else {
            self.offer = None;
            return;
        };
        if self.offer.as_ref().is_some_and(|o| o.line == line) {
            return;
        }
        let language = cx.book.language;
        let typed = lang::lower(language, line.2.trim_start());
        let closed = self.offer.take().is_some_and(|o| o.closed && (o.line.0, o.line.1) == (line.0, line.1));
        let mut names = names(cx.book, line.0, line.1);
        let whole = names.iter().any(|n| lang::lower(language, n) == typed);
        names.retain(|n| !whole && lang::lower(language, n).starts_with(&typed));
        names.truncate(OFFERED);
        self.offer = Some(Offer { names, at: None, line, closed });
    }

    /// The names below the line.
    pub(super) fn offer_names(&mut self, ui: &mut Ui, cx: &mut Cx, id: Id, origin: Pos2, screen: Rect) {
        if is_copy(cx.book) {
            return;
        }
        self.look_up(cx);
        if !self.is_offering() {
            return;
        }
        let (Some((text, c)), Some(offer), Some(look)) = (self.here(), &self.offer, self.flow.look) else {
            return;
        };
        let Some(s) = self.flow.shown.iter().find(|s| (s.at.text, s.at.para) == (text, c.head.para)) else {
            return;
        };
        let t = cx.theme;
        let row = 27.0;
        let height = row * offer.names.len() as f32 + 8.0;
        let top = origin.y + s.y;
        let below = top + s.laid.line_height + 4.0;
        let y = if below + height > screen.bottom() { top - height - 4.0 } else { below };
        let (left, right) = look.insets(s.laid.para.kind, s.laid.stands_right());
        let x = if s.laid.stands_right() { look.width - right - 210.0 } else { left - 12.0 };
        let x = origin.x + x;
        let mut taken = None;
        let area = Area::new(id.with("names")).order(Order::Foreground).fixed_pos(pos2(x, y)).fade_in(false);
        area.show(ui.ctx(), |ui| {
            widgets::card(&t).fill(t.raised).inner_margin(4).shadow(t.shadow(14)).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, name) in offer.names.iter().enumerate() {
                    let (rect, r) = ui.allocate_exact_size(vec2(212.0, row), Sense::click());
                    r.widget_info(|| WidgetInfo::labeled(eframe::egui::Role::Button, true, name));
                    if offer.at == Some(i) || r.hovered() {
                        let fill = if offer.at == Some(i) { t.selection } else { t.hover };
                        ui.painter().rect_filled(rect, 6.0, fill);
                    }
                    let name_line = widgets::line(ui, widgets::text(name, 13.0, 500.0, t.text), 160.0);
                    widgets::paint_line(ui, rect.left() + 8.0, rect.center().y, name_line);
                    // How to take it with the keyboard.
                    let key = match offer.at {
                        Some(at) => (at == i).then(|| tr("Enter##key")),
                        None => (i == 0 && !offer.line.2.is_empty()).then(|| tr("Tab##key")),
                    };
                    if let Some(key) = key {
                        let key = widgets::line(ui, widgets::text(key, 11.0, 500.0, t.muted), 44.0);
                        let x = rect.right() - 8.0 - key.size().x;
                        widgets::paint_line(ui, x, rect.center().y, key);
                    }
                    if r.clicked() {
                        taken = Some(name.clone());
                    }
                }
            });
        });
        if let Some(name) = taken {
            self.take_name(cx, &name);
            ui.ctx().request_repaint();
        }
    }
}

/// Styles from the menu: a line that becomes a parenthetical gets its brackets.
pub fn set_screen(t: &mut Text, range: Range<Pos>, kind: Screen) {
    for para in range.start.para..range.end.para + 1 {
        if t.para(para).is_block() {
            continue;
        }
        set_shape(t, para, ParaKind::Screen(kind), Default::default());
        let words = t.para(para).text.trim();
        if kind == Screen::Parenthetical && !words.is_empty() && !words.starts_with('(') {
            t.insert(Pos::new(para, 0)..Pos::new(para, 0), "(", Format::default());
            let end = Pos::new(para, t.para(para).text.len());
            t.insert(end..end, ")", Format::default());
        }
    }
}

impl Editor {
    /// A new line of a parenthetical begins between its brackets.
    pub(super) fn set_screen_kind(&mut self, cx: &mut Cx, kind: Screen) {
        let Some(c) = self.cursor else { return };
        let blank = cx.book.text(c.text).is_some_and(|t| is_blank(t, c.head.para));
        if c.is_empty() && blank && !cx.book.text(c.text).is_some_and(|t| t.para(c.head.para).is_block()) {
            self.edit(cx, "screenplay", false, |t, r| turn(t, r.start.para, kind));
            return;
        }
        let parts = self.parts(cx.book);
        self.each(cx, "screenplay", &parts, |t, r| set_screen(t, r, kind));
        if let Some(text) = cx.book.text(c.text) {
            // The brackets may have moved the words.
            self.put(Cursor { head: text.clamp(c.head), anchor: text.clamp(c.anchor), ..c }, Reveal::Near);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{Language, Para};

    fn shape(t: &Text) -> Vec<(Option<Screen>, &str)> {
        t.check();
        (0..t.paras().len()).map(|i| (kind_at(t, i), t.para(i).text.as_str())).collect()
    }
    fn write(t: &mut Text, at: Pos, s: &str) -> Pos {
        edit::insert(t, at..at, s, Format::default())
    }

    #[test]
    fn enter_leads_through_a_scene() {
        use Screen::*;
        let mut t: Text = vec![Para::of(ParaKind::Screen(Scene), "")].into();
        let mut at = t.start();
        for words in ["İç. Ev - gece", "Kapı açılır.", "Işıl", "Kim o?", "Ali"] {
            at = write(&mut t, at, words);
            at = enter(&mut t, at..at);
        }
        at = tab(&mut t, at, true);
        at = write(&mut t, at, "fısıldar");
        at = enter(&mut t, at..at);
        at = write(&mut t, at, "Benim.");
        at = enter(&mut t, at..at);
        // Nobody else speaks, and then the scene is over.
        at = enter(&mut t, at..at);
        enter(&mut t, at..at);
        assert_eq!(
            shape(&t),
            [
                (Some(Scene), "İç. Ev - gece"),
                (Some(Action), "Kapı açılır."),
                (Some(Character), "Işıl"),
                (Some(Dialogue), "Kim o?"),
                (Some(Character), "Ali"),
                (Some(Parenthetical), "(fısıldar)"),
                (Some(Dialogue), "Benim."),
                (Some(Scene), ""),
            ]
        );
    }

    #[test]
    fn tab_goes_round_and_leaves_words_alone() {
        let mut t: Text = vec![Para::of(ParaKind::Screen(Screen::Scene), "")].into();
        let mut at = t.start();
        for kind in Screen::ALL.iter().skip(1).chain([&Screen::Scene]) {
            at = tab(&mut t, at, false);
            assert_eq!(kind_at(&t, 0), Some(*kind));
        }
        assert_eq!(t.para(0).text, "");
        let mut t: Text = vec![Para::of(ParaKind::Screen(Screen::Character), "Işıl")].into();
        let same = t.clone();
        assert_eq!((tab(&mut t, Pos::new(0, 1), false), &t), (Pos::new(0, 1), &same));
        assert_eq!(tab(&mut t, Pos::new(0, "Işıl".len()), false), Pos::new(1, 1));
        assert_eq!(t.para(1).text, "()");
    }

    #[test]
    fn whoever_spoke_before_the_last_comes_first() {
        let mut b = Book::new("", "", Language::Turkish);
        let scene = b.scenes()[0];
        let p = |k, s: &str| Para::of(ParaKind::Screen(k), s);
        b.node_mut(scene).text = vec![
            p(Screen::Character, "Işıl"),
            p(Screen::Dialogue, "Kim o?"),
            p(Screen::Character, "IŞIL (dışarıdan)"),
            p(Screen::Dialogue, "Aç!"),
            p(Screen::Character, "Ali"),
            p(Screen::Dialogue, "Benim."),
            p(Screen::Character, ""),
        ]
        .into();
        b.add_sheet(SheetKind::Character, "İpek");
        assert_eq!(names(&b, TextRef::Scene(scene), 6), ["IŞIL", "Ali", "İpek"]);
    }
}
