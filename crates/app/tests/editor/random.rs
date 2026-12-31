//! Anything she can do, in any order, in several scripts. What is lost, doubled or moved is counted
//! by hand here and not with the functions of the editor.

use super::{inside::*, *};
use loom_core::find::{Query, replace_all};
use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};
use storyloom::editor::remarks;

struct Dice(u64);
impl Dice {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % n
    }
    fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.next(of.len())]
    }
}

/// How often there is something: letters and digits, those with a comment, pictures, tables, breaks.
/// Spaces and punctuation change by themselves while one types.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Thing {
    Letter(char),
    Commented(CommentId, char),
    Picture(AssetId),
    Table,
    Break,
    #[default]
    Nothing,
}
#[derive(Clone, Default, PartialEq)]
struct Stock(BTreeMap<Thing, i32>);

impl std::fmt::Debug for Stock {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.0.iter().try_for_each(|(thing, n)| write!(f, "{n}× {thing:?}, "))
    }
}
impl Stock {
    fn add(&mut self, thing: Thing, n: i32) {
        let count = self.0.entry(thing.clone()).or_default();
        *count += n;
        if *count == 0 {
            self.0.remove(&thing);
        }
    }
    fn of(text: &Text) -> Self {
        let mut all = Self::default();
        text.paras().iter().for_each(|p| all.para(p, 0, p.text.len(), true));
        all
    }
    /// Words of a paragraph with their footnotes; with `block` also the picture, table or break.
    fn para(&mut self, p: &Para, from: usize, to: usize, block: bool) {
        for (at, c) in p.text.char_indices().filter(|(at, _)| (from..to).contains(at)) {
            let mark = p.marks.iter().find(|m| m.start <= at && at < m.end);
            if c.is_alphanumeric() {
                self.add(Thing::Letter(c), 1);
                if let Some(id) = mark.and_then(|m| m.format.comment) {
                    self.add(Thing::Commented(id, c), 1);
                }
            }
            if c == NOTE {
                let n = p.text[..at].matches(NOTE).count();
                *self = self.with(&Self::of(&p.notes[n]), 1);
            }
        }
        if !block {
            return;
        }
        match p.kind {
            ParaKind::Image(id) => self.add(Thing::Picture(id), 1),
            ParaKind::SceneBreak => self.add(Thing::Break, 1),
            ParaKind::Table => self.add(Thing::Table, 1),
            _ => {}
        }
        for cell in p.table.iter().flat_map(|t| &t.rows).flatten() {
            *self = self.with(&Self::of(cell), 1);
        }
    }
    fn with(&self, other: &Self, times: i32) -> Self {
        let mut all = self.clone();
        other.0.iter().for_each(|(thing, n)| all.add(thing.clone(), n * times));
        all
    }
    fn without(&self, other: &Self) -> Self {
        self.with(other, -1)
    }
    /// What is missing of `before`.
    fn lost(&self, before: &Self) -> Self {
        Self(before.without(self).0.into_iter().filter(|(_, n)| *n > 0).collect())
    }
    fn is_in(&self, other: &Self) -> bool {
        self.0.iter().all(|(thing, n)| other.0.get(thing).is_some_and(|m| m >= n))
    }
    fn plain(&self) -> Self {
        Self(self.0.clone().into_iter().filter(|(t, _)| !matches!(t, Thing::Commented(..))).collect())
    }
}

/// What is in a selection: a picture, table or break if it begins in front of it and goes on, or if
/// it reaches from above into the caption.
fn chosen(text: &Text, a: Pos, b: Pos) -> Stock {
    let mut all = Stock::default();
    let whole = a.para < b.para && (a, b) == (text.start(), text.end());
    for i in a.para..=b.para {
        let p = text.para(i);
        let (from, to) =
            (if i == a.para { a.byte } else { 0 }, if i == b.para { b.byte } else { p.text.len() });
        let block = a.para < b.para && from == 0 && (i < b.para || to > 0 || whole);
        all.para(p, from, to, block);
    }
    all
}

/// Everything an undo has to bring back.
type State = (Vec<Text>, BTreeMap<CommentId, Comment>, BTreeMap<AssetId, Asset>);

struct Run {
    h: H,
    dice: Dice,
    clip: Option<String>,
    log: Vec<String>,
}

const WORDS: &[&str] = &[
    "ş",
    "İ",
    "ığ",
    " ",
    "ا",
    "لا",
    "مَ",
    "क्या",
    "ि",
    "न",
    "\"",
    "'",
    "-",
    ".",
    "...",
    "***",
    "x",
    "7",
    "👩‍🚀",
    "e\u{301}",
];

impl Run {
    fn new(seed: u64) -> Self {
        let mut dice = Dice(seed.wrapping_mul(0x9E3779B97F4A7C15));
        let language = [Language::Turkish, Language::Arabic, Language::Hindi][seed as usize % 3];
        let mut book = Book::new("Test", "", language);
        book.uid = "one".into();
        let chapter = book.children(book.first())[0];
        let sea = book.add_asset("deniz", "image/png", b"deniz"[..].into());
        let ship = book.add_asset("gemi", "image/png", b"gemi"[..].into());
        let from = Some(Remark { author: "Şule".into(), change: Some(Edit::Inserted) });
        let ids: [CommentId; 2] = std::array::from_fn(|_| book.new_id());
        book.comments
            .insert(ids[0], Comment { from, created: "2027-01-31T18:20".into(), ..Comment::default() });
        book.comments.insert(ids[1], Comment { text: "Neden?".into(), ..Comment::default() });
        let mut inserted = Para::plain("Kapı ");
        inserted.push("ağır ağır", Format { comment: Some(ids[0]), ..Format::default() });
        inserted.push(" açıldı.", Format::default());
        let mut said = noted("كان^ الميناء هادئا", &["ريح"]);
        said.format_range(0..6, |f| f.comment = Some(ids[1]));
        let mut paras = vec![
            Para::plain("Iğdır’da ışık söndü."),
            inserted,
            said,
            noted("चाबी भारी^ थी", &["क्यों"]),
            table(&["bir|iki", "üç|dört"], "Çizelge"),
            table(&["yalnız"], ""),
            Para::of(ParaKind::Image(sea), "Eski deniz"),
            Para::of(ParaKind::Image(ship), ""),
            Para::of(ParaKind::SceneBreak, ""),
            Para::of(ParaKind::Heading(1), "Başlık"),
            Para::default(),
        ];
        let mut texts = vec![];
        for n in 0..2 {
            for i in (1..paras.len()).rev() {
                paras.swap(i, dice.next(i + 1));
            }
            let id = book.add_node(chapter, usize::MAX, NodeKind::Scene, "").unwrap();
            book.node_mut(id).text = paras.split_off(paras.len() / (2 - n) - (1 - n)).into();
            texts.push(TextRef::Scene(id));
            if paras.is_empty() {
                paras.push(Para::plain("Son"));
            }
        }
        let desk = Desk::new(book, texts);
        let mut h = Harness::builder()
            .with_size(vec2(1000.0, 2400.0))
            .with_step_dt(1.0 / 60.0)
            .build_ui_state(|ui, desk: &mut Desk| desk.ui(ui), desk);
        h.run_steps(3);
        h.get_by_role(Role::MultilineTextInput).focus();
        h.run_steps(2);
        Self { h, dice, clip: None, log: vec![] }
    }

    fn state(&self) -> State {
        let desk = self.h.state();
        let book = &desk.session.book;
        let texts = desk.texts.iter().map(|t| book.text(*t).unwrap().clone()).collect();
        (texts, book.comments.clone(), book.assets.clone())
    }
    fn stock(&self) -> Stock {
        self.state().0.iter().fold(Stock::default(), |all, t| all.with(&Stock::of(t), 1))
    }
    fn is_inside(&self) -> bool {
        matches!(self.h.state().editor.place(), Some((TextRef::Inner(..), _)))
    }
    fn selection(&self) -> (Text, Pos, Pos) {
        let (at, range) = self.h.state().editor.selection().unwrap();
        (self.h.state().session.book.text(at).unwrap().clone(), range.start, range.end)
    }
    fn chosen(&self) -> Stock {
        let (text, a, b) = self.selection();
        chosen(&text, a, b)
    }

    fn any_text(&mut self) -> TextRef {
        let desk = self.h.state();
        let all: Vec<TextRef> = desk
            .texts
            .iter()
            .flat_map(|at| {
                let TextRef::Scene(id) = *at else { panic!() };
                let inner = desk.session.book.text(*at).unwrap().inners();
                inner.map(move |(i, _)| TextRef::Inner(id, i)).collect::<Vec<_>>()
            })
            .collect();
        let scenes = self.h.state().texts.clone();
        if !all.is_empty() && self.dice.next(5) == 0 { self.dice.one(&all) } else { self.dice.one(&scenes) }
    }
    fn any_pos(&mut self, at: TextRef) -> Pos {
        let text = self.h.state().session.book.text(at).unwrap().clone();
        let para = self.dice.next(text.paras().len());
        let len = text.para(para).text.len();
        // The ends of a paragraph are where most goes wrong.
        let byte = match self.dice.next(4) {
            0 => 0,
            1 => len,
            _ => self.dice.next(len + 1),
        };
        text.clamp(p(para, byte))
    }
    fn select(&mut self, at: TextRef, a: Pos, b: Pos) {
        self.h.state_mut().editor.select(at, a.min(b)..a.max(b));
        self.h.run_steps(2);
    }
    /// From a place in the first scene to the end of the second.
    fn select_on(&mut self, a: Pos) -> Stock {
        let text = self.h.state().texts[0];
        // From the end of the first, one key goes to the end of the second.
        let steps = if a == self.h.state().text(0).end() { 1 } else { 2 };
        self.select(text, a, a);
        (0..steps).for_each(|_| self.key(CMD | SHIFT, Key::End));
        let state = self.state().0;
        let part = |text: &Text, a, b| if a == b { Stock::default() } else { chosen(text, a, b) };
        part(&state[0], a, state[0].end()).with(&part(&state[1], p(0, 0), state[1].end()), 1)
    }
    fn go_anywhere(&mut self) {
        let at = self.any_text();
        let pos = self.any_pos(at);
        self.select(at, pos, pos);
    }
    fn event(&mut self, e: Event) {
        self.h.event(e);
        for _ in 0..2 {
            self.h.step();
            let commands = &self.h.output().platform_output.commands;
            if let Some(s) = commands.iter().find_map(|c| match c {
                OutputCommand::CopyText(s) => Some(s.clone()),
                _ => None,
            }) {
                self.clip = Some(s);
            }
        }
    }
    fn key(&mut self, m: Modifiers, key: Key) {
        self.h.key_press_modifiers(m, key);
        self.h.run_steps(2);
    }
    /// Undo and redo, also while something else has the keyboard.
    fn command(&mut self, command: Command) {
        self.h.state_mut().commands.push(command);
        self.h.run_steps(2);
    }
    fn button(&mut self, pos: Pos2, pressed: bool, modifiers: Modifiers) {
        self.h.hover_at(pos);
        self.h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers });
        self.h.run_steps(2);
    }
    fn on_screen(&mut self, at: TextRef, pos: Pos) -> Option<Pos2> {
        self.select(at, pos, pos);
        Some(self.h.output().platform_output.ime?.cursor_rect.center())
    }

    /// One thing she does, and whether what is there afterwards is right.
    fn act(&mut self) -> Result<(), String> {
        self.h.state_mut().session.history.end_run();
        // One over both scenes is tried by itself.
        let (at, here) = self.h.state().editor.selection().unwrap();
        if here.is_empty() && state(&mut self.h).has_selection {
            self.select(at, here.start, here.end);
        }
        let before = self.stock();
        let nothing = Stock::default();
        let what = self.dice.next(16);
        self.log.push(format!("{what} at {:?}", self.h.state().editor.selection()));
        let ok = |good: bool, why: &str, now: &Stock| match good {
            true => Ok(()),
            false => Err(format!("{why}\n  gone: {:?}\n  new: {:?}", now.lost(&before), before.lost(now))),
        };
        match what {
            0..=2 => {
                let word = self.dice.one(WORDS);
                let chosen = self.chosen();
                let by_input_method = self.dice.next(3) == 0;
                self.event(match by_input_method {
                    true => Event::Ime(ImeEvent::Commit(word.into())),
                    false => Event::Text(word.into()),
                });
                let now = self.stock();
                ok(now.lost(&before).is_in(&chosen), "typing", &now)
            }
            3 | 4 => {
                let forward = self.dice.next(2) == 0;
                let m = self.dice.one(&[NONE, NONE, CMD]);
                let (text, a, b) = self.selection();
                let mut allowed = chosen(&text, a, b);
                if a == b {
                    let to = match (forward, m == NONE) {
                        (true, true) => text.next(a),
                        // Other systems than macOS take the space behind a word along.
                        (true, false) => p(a.para, text.para(a.para).text.len()),
                        (false, true) => text.prev(a),
                        (false, false) => text.prev_word(a),
                    };
                    if to.para == a.para {
                        allowed.para(text.para(a.para), a.min(to).byte, a.max(to).byte, false);
                    }
                    // A break goes with one key, and a picture without a caption at the cursor.
                    let beside = if forward { a.para + 1 } else { a.para.wrapping_sub(1) };
                    let is_break =
                        |i: &usize| text.paras().get(*i).is_some_and(|p| p.kind == ParaKind::SceneBreak);
                    if let Some(i) = [a.para, beside].into_iter().find(is_break) {
                        allowed.para(text.para(i), 0, 0, true);
                    }
                    let own = text.para(a.para);
                    if !forward && own.text.is_empty() && matches!(own.kind, ParaKind::Image(_)) {
                        allowed.para(own, 0, 0, true);
                    }
                }
                self.key(m, if forward { Key::Delete } else { Key::Backspace });
                let now = self.stock();
                ok(now.lost(&before).is_in(&allowed), "deleting", &now)
            }
            5 => {
                let chosen = self.chosen();
                self.key(NONE, Key::Enter);
                let now = self.stock();
                ok(now.lost(&before).is_in(&chosen), "Enter", &now)
            }
            6 => {
                let key = self.dice.one(&[
                    Key::ArrowLeft,
                    Key::ArrowRight,
                    Key::ArrowUp,
                    Key::ArrowDown,
                    Key::Home,
                    Key::End,
                    Key::Tab,
                    Key::Escape,
                    Key::A,
                ]);
                let m = self.dice.one(&[NONE, SHIFT, CMD, CMD | SHIFT]);
                self.key(m, key);
                let now = self.stock();
                ok(now == before, "moving", &now)
            }
            7 | 8 => {
                // Cut and put back somewhere else, sometimes twice.
                let chosen = self.chosen();
                self.clip = None;
                self.event(Event::Cut);
                let now = self.stock();
                ok(now == before.without(&chosen), "cut", &now)?;
                let Some(clip) = self.clip.clone() else { return ok(chosen == nothing, "clipboard", &now) };
                self.go_anywhere();
                let simple = self.is_inside();
                self.event(Event::Paste(clip.clone()));
                let now = self.stock();
                if simple {
                    // Only the words have room in a footnote or cell.
                    let letters = |s: &Stock| {
                        let letters = s.0.iter().filter(|(t, _)| matches!(t, Thing::Letter(_)));
                        letters.map(|(t, n)| (t.clone(), *n)).collect::<Vec<_>>()
                    };
                    return ok(letters(&now) == letters(&before), "cut and paste inside", &now);
                }
                ok(now == before, "cut and paste", &now)?;
                self.go_anywhere();
                if self.dice.next(3) == 0 && !self.is_inside() {
                    self.event(Event::Paste(clip));
                    let now = self.stock();
                    // A comment that is on other words as well may come with each of them.
                    let good = now.plain() == before.with(&chosen, 1).plain();
                    ok(good, "pasted twice", &now)?;
                }
                Ok(())
            }
            9 => {
                let chosen = self.chosen();
                self.clip = None;
                self.event(Event::Copy);
                let Some(clip) = self.clip.clone() else {
                    return ok(chosen == nothing, "clipboard", &before);
                };
                self.go_anywhere();
                if self.is_inside() {
                    return Ok(());
                }
                self.event(Event::Paste(clip));
                let now = self.stock();
                ok(now == before.with(&chosen.plain(), 1), "copy and paste", &now)
            }
            10 | 11 => {
                // Carried with the mouse, from and to where the letters are on the screen.
                let texts = self.h.state().texts.clone();
                let (at, other) = (self.dice.one(&texts), self.dice.one(&texts));
                let (a, b) = (self.any_pos(at), self.any_pos(at));
                let (a, b, to) = (a.min(b), a.max(b), self.any_pos(other));
                let copy = self.dice.next(3) == 0;
                let (Some(from), Some(to)) = (self.on_screen(at, a), self.on_screen(other, to)) else {
                    return Err("no cursor".into());
                };
                self.select(at, a, b);
                let mut chosen = self.chosen();
                if at == texts[0] && self.dice.next(3) == 0 {
                    chosen = self.select_on(a);
                }
                let chosen = chosen.plain();
                let m = if copy { Modifiers::CTRL | CMD } else { NONE };
                self.button(from + vec2(1.0, 0.0), true, m);
                self.h.hover_at(to);
                self.h.run_steps(2);
                self.button(to, false, m);
                let now = self.stock();
                let good = now == before || copy && now == before.with(&chosen, 1);
                ok(good, "carried", &now)
            }
            12 => {
                let text = self.h.state().texts[0];
                let id = |book: &Book| {
                    let all = remarks::in_text(book, text);
                    all.into_iter().find(|f| remarks::is_change(book, f.id))
                };
                let Some(found) = id(&self.h.state().session.book) else { return Ok(()) };
                self.h.state_mut().with(|_, cx, _, _| {
                    cx.edit("take back change", |b| _ = remarks::take_back(b, &found));
                });
                self.h.run_steps(2);
                let now = self.stock();
                let mine = |t: &Thing| match t {
                    Thing::Commented(c, letter) if *c == found.id => Some(Thing::Letter(*letter)),
                    _ => None,
                };
                let mut allowed = Stock::default();
                for (thing, n) in &before.0 {
                    if let Some(letter) = mine(thing) {
                        allowed.add(letter, *n);
                        allowed.add(thing.clone(), *n);
                    }
                }
                ok(now.lost(&before).is_in(&allowed), "taken back", &now)
            }
            13 => {
                let (old, new) = self.dice.one(&[("ığ", "xy"), ("a", "bc"), ("ağır a", "z"), ("ي", "و")]);
                let query = Query { text: old.into(), match_case: true, whole_word: false };
                let mut n = 0;
                self.h.state_mut().with(|_, cx, _, _| {
                    let scenes = cx.book.scenes();
                    n = cx.edit("replace", |b| replace_all(b, &scenes, &query, new)) as i32;
                });
                self.h.run_steps(2);
                let now = self.stock();
                let letters = |s: &str| {
                    let mut all = Stock::default();
                    all.para(&Para::plain(s), 0, s.len(), false);
                    all
                };
                let expect = before.plain().with(&letters(old), -n).with(&letters(new), n);
                ok(now.plain() == expect, "replaced", &now)
            }
            14 => {
                let chosen = self.chosen();
                let picture = *self.h.state().session.book.assets.keys().next().unwrap();
                use storyloom::editor::Change;
                let action = self.dice.one(&[
                    Action::Toggle(Style::ITALIC),
                    Action::Kind(ParaKind::Quote),
                    Action::Kind(ParaKind::Heading(2)),
                    Action::Align(Align::Center),
                    Action::ClearFormat,
                    Action::Footnote,
                    Action::SceneBreak,
                    Action::Table(1, 2),
                    Action::Image(picture),
                    Action::InTable(Change::Row { below: true }),
                    Action::InTable(Change::Column { after: false }),
                ]);
                let replaces = matches!(action, Action::SceneBreak | Action::Table(..) | Action::Image(_));
                self.h.state_mut().with(|e, cx, _, _| e.apply(cx, action));
                self.h.run_steps(2);
                let now = self.stock();
                let allowed = if replaces { &chosen } else { &nothing };
                ok(now.lost(&before).is_in(allowed), &format!("{action:?}"), &now)
            }
            _ => {
                // From one scene into the next, over everything between.
                let text = self.h.state().texts[0];
                let a = self.any_pos(text);
                let all = self.select_on(a);
                if self.dice.next(3) == 0 {
                    self.event(Event::Text("ş".into()));
                    let now = self.stock();
                    return ok(now.lost(&before).is_in(&all), "typing over two scenes", &now);
                }
                self.clip = None;
                self.event(Event::Cut);
                let now = self.stock();
                ok(now == before.without(&all), "cut over two scenes", &now)?;
                let Some(clip) = self.clip.clone() else { return Ok(()) };
                self.event(Event::Paste(clip));
                let now = self.stock();
                ok(now == before, "back from two scenes", &now)
            }
        }
    }

    /// No picture and no comment that the book does not have, and no broken text.
    fn check(&self) {
        let desk = self.h.state();
        desk.session.book.check();
        for t in self.state().0 {
            t.check();
            assert!(t.comments().iter().all(|c| desk.session.book.comments.contains_key(c)), "comment");
            let pictures = t.paras().iter().filter_map(|p| match p.kind {
                ParaKind::Image(id) => Some(id),
                _ => None,
            });
            pictures.for_each(|id| assert!(desk.session.book.assets.contains_key(&id), "picture"));
        }
    }

    fn undo_label(&self) -> Option<&'static str> {
        self.h.state().session.history.undo_label()
    }
    /// Exactly what was there before, and exactly what is there now.
    fn back_and_forth(&mut self, before: &State) -> Result<(), String> {
        let after = self.state();
        if after == *before {
            return Ok(());
        }
        let mut steps = 0;
        while self.state() != *before {
            if steps == 24 || self.undo_label().is_none() {
                return Err(format!("not undone:\n  was {:?}\n  now {:?}", before.0, self.state().0));
            }
            self.command(Command::Undo);
            steps += 1;
        }
        (0..steps).for_each(|_| self.command(Command::Redo));
        match self.state() == after {
            true => Ok(()),
            false => Err("not done again".into()),
        }
    }

    fn go(&mut self, acts: usize) -> Result<(), String> {
        let start = self.state();
        for n in 0..acts {
            if self.dice.next(2) == 0 {
                let at = self.any_text();
                let (a, b) = (self.any_pos(at), self.any_pos(at));
                let b = if self.dice.next(3) == 0 { a } else { b };
                self.select(at, a, b);
            }
            if self.h.ctx.memory(|m| m.focused().is_none()) {
                return Err(format!("no keyboard after {:?}", self.log));
            }
            let before = self.state();
            self.act()?;
            self.check();
            if n % 3 == 0 {
                self.back_and_forth(&before)?;
            }
        }
        let end = self.state();
        while self.undo_label().is_some() {
            self.command(Command::Undo);
        }
        if self.state() != start {
            return Err("not undone to the beginning".into());
        }
        while self.h.state().session.history.redo_label().is_some() {
            self.command(Command::Redo);
        }
        if self.state() == end { Ok(()) } else { Err("not done again to the end".into()) }
    }
}

fn run(seed: u64) {
    let mut run = Run::new(seed);
    let start = run.state().0;
    if let Err(why) = run.go(24) {
        let last = &run.log[run.log.len().saturating_sub(4)..];
        panic!("seed {seed}: {why}\n  last: {last:#?}\n  start: {start:?}");
    }
}

#[test]
fn nothing_is_lost_whatever_she_does() {
    (0..45).for_each(run);
}

/// `cargo test -p storyloom --test editor a_minute -- --ignored --nocapture`; `SEED=1005` before it
/// repeats one run.
#[test]
#[ignore = "takes a minute"]
fn a_minute_of_anything() {
    if let Some(seed) = std::env::var("SEED").ok().and_then(|s| s.parse().ok()) {
        return run(seed);
    }
    let start = Instant::now();
    let next = std::sync::atomic::AtomicU64::new(1000);
    let failed = std::sync::Mutex::new(BTreeSet::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while start.elapsed() < Duration::from_secs(55) && failed.lock().unwrap().len() < 6 {
                    let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if std::panic::catch_unwind(|| run(seed)).is_err() {
                        failed.lock().unwrap().insert(seed);
                    }
                }
            });
        }
    });
    println!("{} runs", next.into_inner() - 1000);
    assert!(failed.lock().unwrap().is_empty(), "seeds {:?}", failed.lock().unwrap());
}
