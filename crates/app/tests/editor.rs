//! The rich text editor, used like an author uses it.

use eframe::egui::{
    Event, ImeEvent, Key, Modifiers, OutputCommand, PointerButton, Pos2, Role, ViewportCommand,
    os::OperatingSystem, pos2, vec2,
};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::*;
use storyloom::{
    cx::{Command, Cx},
    editor::{Action, Editor, Layout},
    fonts,
    prefs::Prefs,
    session::Session,
    theme::Theme,
};

#[path = "editor/inside.rs"]
mod inside;
#[path = "editor/kept.rs"]
mod kept;
#[path = "editor/random.rs"]
mod random;
#[path = "editor/scripts.rs"]
mod scripts;
#[path = "editor/zoom.rs"]
mod zoom;

struct Desk {
    session: Session,
    prefs: Prefs,
    editor: Editor,
    commands: Vec<Command>,
    texts: Vec<TextRef>,
    layout: Layout,
    ready: bool,
    /// Milliseconds spent in the editor in each frame.
    times: Vec<f32>,
}

impl Desk {
    fn new(book: Book, texts: Vec<TextRef>) -> Self {
        Self {
            session: Session::new(book, None, None),
            prefs: Prefs::default(),
            editor: Editor::default(),
            commands: vec![],
            texts,
            layout: Layout::Page,
            ready: false,
            times: vec![],
        }
    }
    fn with<R>(&mut self, f: impl FnOnce(&mut Editor, &mut Cx, &[TextRef], Layout) -> R) -> R {
        let s = &mut self.session;
        let mut cx = Cx {
            book: &mut s.book,
            history: &mut s.history,
            revision: &mut s.revision,
            counts: &mut s.counts,
            images: &mut s.images,
            speller: &s.speller,
            theme: Theme::of(self.prefs.theme),
            prefs: &mut self.prefs,
            nav: &mut s.nav,
            commands: &mut self.commands,
        };
        f(&mut self.editor, &mut cx, &self.texts, self.layout)
    }
    fn ui(&mut self, ui: &mut eframe::egui::Ui) {
        if !std::mem::replace(&mut self.ready, true) {
            fonts::fix(include_bytes!("../../../assets/test-fonts/cjk.otf"));
            fonts::install(ui.ctx(), &[self.session.book.language]);
            Theme::of(self.prefs.theme).apply(ui.ctx());
            return ui.ctx().request_repaint();
        }
        ui.painter().rect_filled(ui.max_rect(), 0.0, Theme::of(self.prefs.theme).bg);
        let start = std::time::Instant::now();
        self.with(|e, cx, texts, layout| {
            e.zoom_by_hand(ui, cx);
            e.show(ui, cx, texts, layout);
        });
        self.times.push(start.elapsed().as_secs_f32() * 1000.0);
        // What the app does with these commands.
        for c in std::mem::take(&mut self.commands) {
            let s = &mut self.session;
            let place = match c {
                Command::Undo => s.history.undo(&mut s.book, self.editor.place()),
                Command::Redo => s.history.redo(&mut s.book, self.editor.place()),
                _ => None,
            };
            if let Some(place) = place {
                self.editor.restore(place);
                s.revision += 1;
            }
            ui.ctx().request_repaint();
        }
    }
    fn text(&self, i: usize) -> &Text {
        self.session.book.text(self.texts[i]).unwrap()
    }
}

/// A window with one scene for each text, and the keyboard in the first.
fn open_on(os: OperatingSystem, language: Language, texts: Vec<Text>) -> Harness<'static, Desk> {
    let mut book = Book::new("Test", "", language);
    let chapter = book.children(book.first())[0];
    let mut refs = vec![];
    for (i, text) in texts.into_iter().enumerate() {
        let id = book.add_node(chapter, usize::MAX, NodeKind::Scene, &format!("Scene {i}")).unwrap();
        book.node_mut(id).text = text;
        refs.push(TextRef::Scene(id));
    }
    window(os, book, refs)
}
fn window(os: OperatingSystem, book: Book, texts: Vec<TextRef>) -> Harness<'static, Desk> {
    let desk = Desk::new(book, texts);
    let mut h = Harness::builder()
        .with_size(vec2(1000.0, 700.0))
        .with_os(os)
        .with_step_dt(1.0 / 60.0)
        .with_max_steps(60)
        .build_ui_state(|ui, desk: &mut Desk| desk.ui(ui), desk);
    h.run();
    h.get_by_role(Role::MultilineTextInput).focus();
    h.run();
    h
}
fn open(texts: &[&str]) -> Harness<'static, Desk> {
    open_on(OperatingSystem::Nix, Language::Turkish, texts.iter().map(|t| Text::from(*t)).collect())
}

type H = Harness<'static, Desk>;

fn typed(h: &mut H, s: &str) {
    for c in s.chars() {
        h.event(Event::Text(c.to_string()));
    }
    h.run();
}
fn press(h: &mut H, m: Modifiers, key: Key) {
    h.key_press_modifiers(m, key);
    h.run();
}
fn keys(h: &mut H, keys: &[Key]) {
    keys.iter().for_each(|k| press(h, Modifiers::NONE, *k));
}
/// Events that arrive in the same frame.
fn together(h: &mut H, events: impl IntoIterator<Item = Event>) {
    h.input_mut().events.extend(events);
    h.step();
    h.run();
}
fn plain(h: &H) -> String {
    h.state().text(0).check();
    h.state().text(0).plain()
}
fn head(h: &H) -> Pos {
    h.state().editor.place().unwrap().1
}
fn selected(h: &H) -> String {
    let (at, range) = h.state().editor.selection().unwrap();
    h.state().session.book.text(at).unwrap().slice(range).plain()
}
fn apply(h: &mut H, action: Action) {
    h.state_mut().with(|e, cx, _, _| e.apply(cx, action));
    h.run();
}
fn state(h: &mut H) -> storyloom::editor::State {
    h.state_mut().with(|e, cx, _, _| e.state(cx))
}
fn mouse(h: &mut H, pos: Pos2, pressed: bool, modifiers: Modifiers) {
    h.hover_at(pos);
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers });
    h.run();
}
fn click(h: &mut H, pos: Pos2) {
    mouse(h, pos, true, Modifiers::NONE);
    mouse(h, pos, false, Modifiers::NONE);
}
/// Lets enough time pass that the next click is not part of a double click.
fn wait(h: &mut H) {
    h.run_steps(40);
}
fn p(para: usize, byte: usize) -> Pos {
    Pos::new(para, byte)
}
fn undo(h: &mut H) {
    press(h, Modifiers::COMMAND, Key::Z);
}
const SHIFT: Modifiers = Modifiers::SHIFT;
const CMD: Modifiers = Modifiers::COMMAND;
const NONE: Modifiers = Modifiers::NONE;
/// Left edge of the text and middle of the first line in the test window.
const LEFT: f32 = 170.0;

#[test]
fn typing_turkish_and_reading_it_back() {
    let mut h = open(&[""]);
    typed(&mut h, "Iğdır’da ışık, İstanbul’da yağmur çöşü");
    assert_eq!(plain(&h), "Iğdır’da ışık, İstanbul’da yağmur çöşü");
    let node = h.get_by_role(Role::MultilineTextInput);
    assert_eq!(node.value().as_deref(), Some(plain(&h).as_str()));
    assert!(node.is_focused());
    keys(&mut h, &[Key::Backspace, Key::Backspace, Key::Enter]);
    typed(&mut h, "ş");
    assert_eq!(plain(&h), "Iğdır’da ışık, İstanbul’da yağmur çö\nş");
    press(&mut h, SHIFT, Key::Enter);
    assert_eq!(h.state().text(0).paras().len(), 3);
    keys(&mut h, &[Key::Tab]);
    assert_eq!(h.state().text(0).paras().len(), 3);
    assert!(h.get_by_role(Role::MultilineTextInput).is_focused());
}

#[test]
fn undo_puts_the_cursor_back() {
    let mut h = open(&["Gece çöktü."]);
    press(&mut h, CMD, Key::End);
    typed(&mut h, " Sessiz");
    typed(&mut h, "ce.");
    press(&mut h, CMD, Key::Home);
    typed(&mut h, "O ");
    assert_eq!(plain(&h), "O Gece çöktü. Sessizce.");
    undo(&mut h);
    assert_eq!((plain(&h).as_str(), head(&h)), ("Gece çöktü. Sessizce.", p(0, 0)));
    undo(&mut h);
    assert_eq!((plain(&h).as_str(), head(&h)), ("Gece çöktü.", p(0, "Gece çöktü.".len())));
    press(&mut h, CMD | SHIFT, Key::Z);
    assert_eq!(plain(&h), "Gece çöktü. Sessizce.");
    press(&mut h, CMD, Key::Y);
    assert_eq!(plain(&h), "O Gece çöktü. Sessizce.");
}

#[test]
fn smart_quotes_and_one_undo() {
    for language in [Language::Turkish, Language::EnglishUk] {
        let mut h = open_on(OperatingSystem::Mac, language, vec![Text::default()]);
        typed(&mut h, "\"Ela'nın evi--orada...\" dedi 'o'.");
        assert_eq!(plain(&h), "“Ela’nın evi—orada…” dedi ‘o’.");
        typed(&mut h, " \"");
        assert!(plain(&h).ends_with(" “"));
        undo(&mut h);
        assert!(plain(&h).ends_with(" \""), "{}", plain(&h));
        assert_eq!(head(&h), h.state().text(0).end());
        typed(&mut h, "a");
        assert!(plain(&h).ends_with(" \"a"));
    }
}

#[test]
fn a_line_of_stars_is_a_scene_break() {
    let mut h = open(&[""]);
    typed(&mut h, "Bir");
    keys(&mut h, &[Key::Enter]);
    typed(&mut h, "***");
    keys(&mut h, &[Key::Enter]);
    typed(&mut h, "İki");
    assert_eq!(h.state().text(0).para(1).kind, ParaKind::SceneBreak);
    assert_eq!(plain(&h), "Bir\n\nİki");
    undo(&mut h);
    undo(&mut h);
    assert_eq!(plain(&h), "Bir\n***");
}

#[test]
fn input_methods() {
    let mut h = open(&["ab"]);
    keys(&mut h, &[Key::ArrowRight]);
    let preedit = |s: &str| {
        Event::Ime(ImeEvent::Preedit {
            text: s.into(),
            active_range_chars: Some(s.chars().count()..s.chars().count()),
        })
    };
    h.event(preedit("´"));
    h.run();
    assert_eq!(plain(&h), "ab", "nothing is in the book before it is final");
    let ime = h.output().platform_output.ime.expect("the system knows where the cursor is");
    assert!(ime.cursor_rect.left() > LEFT);
    // Keys belong to the input method while it is composing.
    keys(&mut h, &[Key::Backspace]);
    assert_eq!(plain(&h), "ab");
    h.event(preedit(""));
    h.event(Event::Ime(ImeEvent::Commit("é".into())));
    h.run();
    assert_eq!((plain(&h).as_str(), head(&h)), ("aéb", p(0, 3)));
    h.event(Event::Ime(ImeEvent::DeleteSurrounding { before_chars: 1, after_chars: 1 }));
    h.run();
    assert_eq!(plain(&h), "a");
    // A click keeps what is shown so far.
    h.event(preedit("ığ"));
    h.run();
    click(&mut h, pos2(LEFT + 300.0, 400.0));
    assert_eq!(plain(&h), "aığ");
}

#[test]
fn altgr_and_option_type_characters() {
    let mut h = open(&["ab"]);
    let key =
        |key, modifiers| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers };
    let altgr = Modifiers { alt: true, ctrl: true, command: true, ..NONE };
    together(&mut h, [key(Key::Num1, altgr), Event::Text(">".into())]);
    together(&mut h, [key(Key::B, Modifiers::ALT), Event::Text("ä".into())]);
    assert_eq!(plain(&h), ">äab");
    assert_eq!(h.state().text(0).para(0).kind, ParaKind::Body);
    press(&mut h, altgr, Key::Num1);
    assert_eq!(h.state().text(0).para(0).kind, ParaKind::Heading(1));
    press(&mut h, altgr, Key::Num0);
    assert_eq!(h.state().text(0).para(0).kind, ParaKind::Body);
}

#[test]
fn keyboard_on_windows_and_linux() {
    let mut h = open(&["Bir iki, üç\nDört"]);
    press(&mut h, CMD, Key::ArrowRight);
    assert_eq!(head(&h), p(0, 4));
    press(&mut h, CMD | SHIFT, Key::ArrowRight);
    assert_eq!(selected(&h), "iki, ");
    keys(&mut h, &[Key::ArrowLeft]);
    assert_eq!(head(&h), p(0, 4));
    press(&mut h, CMD, Key::ArrowDown);
    assert_eq!(head(&h), p(1, 0));
    press(&mut h, CMD, Key::Backspace);
    assert_eq!(plain(&h), "Bir iki, üçDört");
    press(&mut h, CMD, Key::Delete);
    assert_eq!(plain(&h), "Bir iki, üç");
    press(&mut h, CMD, Key::Backspace);
    assert_eq!(plain(&h), "Bir iki, ");
    keys(&mut h, &[Key::Home, Key::Delete]);
    assert_eq!(plain(&h), "ir iki, ");
    press(&mut h, SHIFT, Key::End);
    assert_eq!(selected(&h), "ir iki, ");
    press(&mut h, CMD | SHIFT, Key::Home);
    assert_eq!(selected(&h), "");
}

#[test]
fn keyboard_on_a_mac() {
    let mut h = open_on(OperatingSystem::Mac, Language::Turkish, vec!["Bir iki, üç\nDört".into()]);
    let cmd = Modifiers::MAC_CMD | CMD;
    press(&mut h, Modifiers::ALT, Key::ArrowRight);
    assert_eq!(head(&h), p(0, 3));
    press(&mut h, cmd, Key::ArrowRight);
    assert_eq!(head(&h), p(0, "Bir iki, üç".len()));
    press(&mut h, Modifiers::ALT, Key::Backspace);
    assert_eq!(plain(&h), "Bir iki, \nDört");
    press(&mut h, Modifiers::CTRL, Key::A);
    assert_eq!(head(&h), p(0, 0));
    press(&mut h, Modifiers::CTRL, Key::E);
    assert_eq!(head(&h), p(0, 9));
    press(&mut h, cmd, Key::Backspace);
    assert_eq!(plain(&h), "\nDört");
    press(&mut h, cmd, Key::ArrowDown);
    assert_eq!(head(&h), p(1, 5));
    press(&mut h, cmd | SHIFT, Key::ArrowUp);
    assert_eq!(selected(&h), "\nDört");
    press(&mut h, cmd, Key::A);
    press(&mut h, Modifiers::CTRL, Key::B);
    assert!(!state(&mut h).style.has(Style::BOLD), "Ctrl+B is no shortcut on a Mac");
    press(&mut h, cmd, Key::B);
    assert!(state(&mut h).style.has(Style::BOLD));
}

const LONG: &str = "Fenerin en alt basamağına oturdu ve güldü, çünkü babasının ona bırakacağı şey tam olarak buydu: \
özenle sarılmış bir cevap, ama sorusu olmayan bir cevap; ve kapının ardında, yıllardır kimsenin açmadığı odada, \
denizin sesini dinleyen eski bir harita duruyordu.";

#[test]
fn up_and_down_keep_the_column() {
    let mut h = open(&[&format!("{LONG}\nkısa\n{LONG}"), LONG]);
    press(&mut h, NONE, Key::End);
    for _ in 0..12 {
        keys(&mut h, &[Key::ArrowLeft]);
    }
    let start = head(&h);
    let mut seen = vec![];
    for _ in 0..12 {
        keys(&mut h, &[Key::ArrowDown]);
        seen.push(h.state().editor.place().unwrap());
    }
    let second = h.state().texts[1];
    assert!(seen.iter().any(|(_, at)| *at == p(1, "kısa".len())), "{seen:?}");
    assert!(seen.iter().any(|(text, _)| *text == second), "goes on into the next text");
    for _ in 0..12 {
        keys(&mut h, &[Key::ArrowUp]);
    }
    assert_eq!(head(&h), start);
    for _ in 0..20 {
        press(&mut h, SHIFT, Key::ArrowDown);
    }
    assert_eq!(h.state().editor.place().unwrap(), (h.state().texts[1], h.state().text(1).end()));
}

#[test]
fn the_end_of_a_wrapped_line() {
    let mut h = open(&[LONG]);
    keys(&mut h, &[Key::End]);
    let end = head(&h).byte;
    assert!(LONG[end..].starts_with(' '), "the cursor stays in front of the space");
    keys(&mut h, &[Key::End]);
    assert_eq!(head(&h).byte, end);
    keys(&mut h, &[Key::ArrowRight, Key::Home]);
    assert_eq!(head(&h).byte, end + 1);
    // A word without spaces is broken anywhere; its line ends still are on their line.
    let mut h = open(&["ğ".repeat(400).as_str()]);
    keys(&mut h, &[Key::End]);
    let end = head(&h).byte;
    assert!(end > 0 && end < 800);
    keys(&mut h, &[Key::End]);
    assert_eq!(head(&h).byte, end);
    keys(&mut h, &[Key::Home]);
    assert_eq!(head(&h).byte, 0);
}

#[test]
fn selecting_with_the_mouse() {
    let mut h = open(&[&format!("Bir iki üç\n{LONG}"), "Son metin"]);
    let y = 125.0;
    click(&mut h, pos2(LEFT + 1.0, y));
    assert_eq!(head(&h), p(0, 0));
    wait(&mut h);
    click(&mut h, pos2(LEFT + 45.0, y));
    click(&mut h, pos2(LEFT + 45.0, y));
    let word = selected(&h);
    assert_eq!(word, "iki");
    click(&mut h, pos2(LEFT + 45.0, y));
    assert_eq!(selected(&h), "Bir iki üç");
    wait(&mut h);
    click(&mut h, pos2(LEFT + 1.0, y));
    mouse(&mut h, pos2(LEFT + 600.0, y), true, SHIFT);
    mouse(&mut h, pos2(LEFT + 600.0, y), false, SHIFT);
    assert_eq!(selected(&h), "Bir iki üç");
    wait(&mut h);
    // Dragging goes on into the next text.
    click(&mut h, pos2(LEFT + 300.0, y));
    wait(&mut h);
    mouse(&mut h, pos2(LEFT + 1.0, y), true, NONE);
    h.hover_at(pos2(LEFT + 200.0, 690.0));
    h.run_steps(3);
    mouse(&mut h, pos2(LEFT + 200.0, 690.0), false, NONE);
    assert_eq!(h.state().editor.place().unwrap().0, h.state().texts[1]);
    assert_eq!(copied(&mut h), format!("Bir iki üç\n{LONG}\nSon metin"));
}

#[test]
fn dragging_out_of_the_window_scrolls() {
    let text = vec![LONG; 40].join("\n");
    let mut h = open(&[&text]);
    mouse(&mut h, pos2(LEFT + 1.0, 300.0), true, NONE);
    h.hover_at(pos2(LEFT + 1.0, 760.0));
    h.run_steps(60);
    let far = head(&h);
    h.run_steps(60);
    assert!(head(&h) > far && far.para > 4, "{far:?} {:?}", head(&h));
}

#[test]
fn select_all_formats_and_pastes() {
    let mut h = open(&["Bir iki", "Üç"]);
    press(&mut h, CMD, Key::A);
    assert_eq!(selected(&h), "Bir iki", "the scene first");
    press(&mut h, CMD, Key::B);
    press(&mut h, CMD, Key::I);
    let s = state(&mut h);
    assert!(s.style.has(Style::BOLD) && s.style.has(Style::ITALIC) && s.has_selection);
    assert_eq!(h.state().session.history.undo_label(), Some("italic"));

    // Our own formats survive the clipboard, other text is taken as it is.
    h.event(Event::Copy);
    h.run();
    keys(&mut h, &[Key::ArrowRight, Key::Enter]);
    h.event(Event::Paste("Bir iki".into()));
    h.run();
    assert_eq!(plain(&h), "Bir iki\nBir iki");
    assert_eq!(h.state().text(0).para(1).marks.len(), 1);
    press(&mut h, CMD, Key::A);
    h.event(Event::Paste("a\r\nb\r\n\r\nc\n".into()));
    h.run();
    assert_eq!((plain(&h).as_str(), head(&h)), ("a\nb\n\nc", p(3, 1)));
    undo(&mut h);
    assert_eq!(plain(&h), "Bir iki\nBir iki");
    press(&mut h, CMD, Key::A);
    h.event(Event::Cut);
    h.run();
    assert_eq!(plain(&h), "");
    assert_eq!(h.state().text(1).plain(), "Üç");
}

#[test]
fn formats_without_a_selection_apply_to_what_is_typed() {
    let mut h = open(&["ab"]);
    keys(&mut h, &[Key::ArrowRight]);
    press(&mut h, CMD, Key::B);
    assert!(state(&mut h).style.has(Style::BOLD));
    typed(&mut h, "xy");
    press(&mut h, CMD, Key::B);
    typed(&mut h, "z");
    assert_eq!(plain(&h), "axyzb");
    let marks = &h.state().text(0).para(0).marks;
    assert_eq!((marks.len(), marks[0].start, marks[0].end), (1, 1, 3));
}

#[test]
fn paragraph_kinds() {
    let mut h = open(&[""]);
    apply(&mut h, Action::Kind(ParaKind::Numbered));
    typed(&mut h, "bir");
    keys(&mut h, &[Key::Enter]);
    typed(&mut h, "iki");
    keys(&mut h, &[Key::Enter]);
    let kinds = |h: &H| h.state().text(0).paras().iter().map(|p| p.kind).collect::<Vec<_>>();
    assert_eq!(kinds(&h), [ParaKind::Numbered; 3]);
    // Enter in an empty item and Backspace at the start of one both end the list.
    keys(&mut h, &[Key::Enter]);
    assert_eq!(kinds(&h)[2], ParaKind::Body);
    keys(&mut h, &[Key::ArrowUp, Key::Home, Key::Backspace]);
    assert_eq!((kinds(&h)[1], plain(&h).as_str()), (ParaKind::Body, "bir\niki\n"));
    keys(&mut h, &[Key::Backspace]);
    assert_eq!(plain(&h), "biriki\n");
    apply(&mut h, Action::Align(Align::Center));
    assert_eq!(state(&mut h).align, Align::Center);
    apply(&mut h, Action::Align(Align::Center));
    assert_eq!(state(&mut h).align, Align::Auto);
}

#[test]
fn several_texts() {
    let mut h = open(&["Bir", "İki"]);
    let texts = h.state().texts.clone();
    keys(&mut h, &[Key::ArrowDown]);
    assert_eq!(h.state().editor.place(), Some((texts[1], p(0, 0))));
    keys(&mut h, &[Key::Backspace]);
    assert_eq!((h.state().text(0).plain(), h.state().text(1).plain()), ("Bir".into(), "İki".into()));
    assert_eq!(h.state().session.history.undo_label(), None);
    keys(&mut h, &[Key::ArrowLeft]);
    assert_eq!(h.state().editor.place(), Some((texts[0], p(0, 3))));
    keys(&mut h, &[Key::ArrowRight]);
    typed(&mut h, "x");
    assert_eq!(h.state().text(1).plain(), "xİki");
    assert_eq!(h.get_by_role(Role::MultilineTextInput).value().as_deref(), Some("xİki"));
}

#[test]
fn changes_from_outside() {
    let mut h = open(&["Bir\nİki\nÜç", "x"]);
    press(&mut h, CMD, Key::A);
    let scene = h.state().texts[0];
    for text in ["ş", "", "a\nb\nc\nd"] {
        *h.state_mut().session.book.text_mut(scene).unwrap() = text.into();
        h.run();
        let (at, range) = h.state().editor.selection().unwrap();
        assert_eq!(h.state().session.book.text(at).unwrap().clamp(range.end), range.end);
        press(&mut h, SHIFT, Key::ArrowDown);
    }
    // The scene is deleted while the cursor is in it.
    h.state_mut().editor.select(scene, p(0, 0)..p(0, 0));
    h.run();
    let TextRef::Scene(id) = scene else { unreachable!() };
    h.state_mut().session.book.trash_node(id);
    h.state_mut().session.book.empty_trash();
    h.run();
    h.run_steps(5);
    typed(&mut h, "y");
    assert_eq!(h.state().text(1).plain(), "yx");
}

#[test]
fn finding_a_place_far_away() {
    let mut texts = vec![LONG.repeat(3); 60];
    texts[50] = "Burada İnci var.".into();
    let mut h = open(&texts.iter().map(String::as_str).collect::<Vec<_>>());
    let at = h.state().texts[50];
    h.state_mut().editor.found = vec![(at, p(0, 7)..p(0, 12))];
    h.state_mut().editor.select(at, p(0, 7)..p(0, 12));
    h.run();
    assert_eq!(selected(&h), "İnci");
    let ime = h.output().platform_output.ime.expect("the cursor is on the screen");
    assert!((100.0..600.0).contains(&ime.cursor_rect.top()), "{:?}", ime.cursor_rect);
    typed(&mut h, "Can");
    assert_eq!(h.state().text(50).plain(), "Burada Can var.");
}

#[test]
fn a_place_in_a_text_that_opens_later() {
    let mut h = open(&["Bir", "İki kelime"]);
    let texts = h.state().texts.clone();
    h.state_mut().texts = vec![texts[0]];
    h.run();
    h.state_mut().editor.select(texts[1], p(0, 5)..p(0, 11));
    h.step();
    h.state_mut().texts = vec![texts[1]];
    h.run();
    assert_eq!(selected(&h), "kelime");
    assert!(h.get_by_role(Role::MultilineTextInput).is_focused());
}

/// Scrolling up over paragraphs with a wrong estimate must not move the visible ones.
#[test]
fn scrolling_does_not_jump() {
    // Far from the average width of a letter, so every estimate is wrong.
    let text = vec!["iiiii lllll ".repeat(60); 200].join("\n");
    let mut h = open(&[&text]);
    let scene = h.state().texts[0];
    h.state_mut().editor.select(scene, p(120, 0)..p(120, 0));
    h.run();
    let y = |h: &H| h.output().platform_output.ime.map(|i| i.cursor_rect.top());
    let mut before = y(&h).unwrap();
    h.hover_at(pos2(500.0, 300.0));
    h.run();
    let mut moved = 0.0;
    for _ in 0..12 {
        h.event(Event::MouseWheel {
            unit: eframe::egui::MouseWheelUnit::Point,
            delta: vec2(0.0, 20.0),
            phase: eframe::egui::TouchPhase::Move,
            source: eframe::egui::MouseWheelSource::Wheel,
            modifiers: NONE,
        });
        h.step();
        for _ in 0..4 {
            let Some(now) = y(&h) else { break };
            assert!((-0.1..=21.0).contains(&(now - before)), "jumped by {}", now - before);
            moved += now - before;
            before = now;
            h.step();
        }
    }
    assert!(moved > 100.0, "{moved}");
}

#[test]
fn comments_and_the_menu() {
    let mut h = open(&["Bir iki üç"]);
    keys(&mut h, &[Key::ArrowRight]);
    apply(&mut h, Action::Comment);
    let id = h.state().editor.open_comment.expect("the new comment is open");
    assert!(h.state().session.book.comments.contains_key(&id));
    assert_eq!(h.state().text(0).para(0).marks[0].end, 3);
    press(&mut h, CMD, Key::End);
    assert_eq!(h.state().editor.open_comment, None);
    press(&mut h, CMD, Key::Home);
    assert_eq!(h.state().editor.open_comment, Some(id));

    h.get_by_role(Role::MultilineTextInput).click_secondary();
    h.run();
    h.get_by_label("Paste").click();
    let mut asked = false;
    for _ in 0..4 {
        h.step();
        let views = &h.output().viewport_output;
        asked |= views.values().any(|v| v.commands.contains(&ViewportCommand::RequestPaste));
    }
    assert!(asked, "the system is asked for the clipboard");
    h.event(Event::Paste("Ah, ".into()));
    h.run();
    assert!(plain(&h).contains("Ah, "));
    undo(&mut h);
    press(&mut h, CMD, Key::A);
    h.get_by_role(Role::MultilineTextInput).click_secondary();
    h.run();
    press(&mut h, CMD, Key::A);
    h.get_by_label("Bold").click();
    h.run();
    assert!(h.state().text(0).all_have(p(0, 0)..p(0, 5), Style::BOLD));
    assert!(h.get_by_role(Role::MultilineTextInput).is_focused());
}

#[test]
fn a_resting_editor_does_not_repaint() {
    let mut h = open(&[LONG]);
    let frames = h.run();
    assert!(frames <= 2, "{frames} frames");
}

#[test]
fn notes_grow_with_their_text() {
    let mut h = open(&["Not"]);
    h.state_mut().layout = Layout::Notes;
    h.run();
    let height = |h: &H| h.get_by_role(Role::MultilineTextInput).rect().height();
    let before = height(&h);
    press(&mut h, CMD, Key::End);
    for _ in 0..6 {
        keys(&mut h, &[Key::Enter]);
        typed(&mut h, "satır");
    }
    assert!(height(&h) > before + 60.0);
    click(&mut h, pos2(5.0, 12.0));
    assert_eq!(head(&h), p(0, 0));
    apply(&mut h, Action::ClearFormat);
    assert_eq!(h.state().text(0).paras().len(), 7);
}

#[test]
fn clearing_formats_keeps_comments() {
    let mut h = open(&["Bir iki"]);
    press(&mut h, CMD, Key::A);
    apply(&mut h, Action::Comment);
    apply(&mut h, Action::Highlight(Some(Highlight::Green)));
    apply(&mut h, Action::Toggle(Style::SMALL_CAPS));
    assert_eq!(state(&mut h).highlight, Some(Highlight::Green));
    apply(&mut h, Action::ClearFormat);
    let marks = &h.state().text(0).para(0).marks;
    assert!(marks.len() == 1 && marks[0].format.comment.is_some() && marks[0].format.highlight.is_none());
    assert_eq!(marks[0].format.style, Style::default());
}

#[test]
fn ugly_texts() {
    let mut paras = vec![
        Para::of(ParaKind::SceneBreak, ""),
        Para::of(ParaKind::Image(AssetId(99)), ""),
        Para::plain(""),
        Para::plain("\tx\u{301}y \u{A0}z   "),
        Para::plain("w".repeat(5000)),
        Para::of(ParaKind::Heading(9), "h"),
        Para::of(ParaKind::Image(AssetId(99)), "caption"),
    ];
    paras.extend((0..5).map(|_| Para::of(ParaKind::SceneBreak, "")));
    let mut h = open_on(OperatingSystem::Nix, Language::Turkish, vec![paras.into()]);
    for key in [Key::ArrowDown, Key::ArrowRight, Key::ArrowUp, Key::PageDown, Key::ArrowLeft, Key::PageUp] {
        for m in [NONE, SHIFT, CMD] {
            for _ in 0..12 {
                press(&mut h, m, key);
            }
        }
    }
    press(&mut h, CMD, Key::End);
    for _ in 0..30 {
        keys(&mut h, &[Key::Backspace]);
        plain(&h);
    }
    h.state_mut().layout = Layout::Notes;
    h.run();
    h.state_mut().texts.clear();
    h.run();
    typed(&mut h, "x");
}

/// What Cmd+C puts on the clipboard.
fn copied(h: &mut H) -> String {
    h.event(Event::Copy);
    let mut found = None;
    for _ in 0..3 {
        h.step();
        found = found.or(h.output().platform_output.commands.iter().find_map(|c| match c {
            OutputCommand::CopyText(s) => Some(s.clone()),
            _ => None,
        }));
    }
    found.unwrap_or_default()
}
fn on_a_mac(texts: &[&str]) -> H {
    open_on(OperatingSystem::Mac, Language::Turkish, texts.iter().map(|t| Text::from(*t)).collect())
}
const MAC: Modifiers = Modifiers { mac_cmd: true, command: true, ..Modifiers::NONE };

#[test]
fn a_selection_over_several_scenes() {
    let texts = ["Bir iki", "Üç dört", "Beş altı"];
    let all = |h: &H| (0..3).map(|i| h.state().text(i).plain()).collect::<Vec<_>>();
    let mut h = on_a_mac(&texts);
    // From “iki” to “Beş” with the keyboard.
    press(&mut h, Modifiers::ALT, Key::ArrowRight);
    for _ in 0..2 {
        press(&mut h, SHIFT, Key::ArrowDown);
    }
    press(&mut h, SHIFT | Modifiers::ALT, Key::ArrowLeft);
    press(&mut h, SHIFT | Modifiers::ALT, Key::ArrowRight);
    assert_eq!(h.state().editor.place(), Some((h.state().texts[2], p(0, "Beş".len()))));
    assert_eq!(copied(&mut h), " iki\nÜç dört\nBeş");

    press(&mut h, MAC, Key::B);
    assert!(state(&mut h).style.has(Style::BOLD) && state(&mut h).has_selection);
    assert!(h.state().text(1).all_have(p(0, 0)..p(0, 5), Style::BOLD));
    assert!(!h.state().text(0).all_have(p(0, 0)..p(0, 2), Style::BOLD));
    undo(&mut h);
    assert!(h.state().text(1).para(0).marks.is_empty() && h.state().text(2).para(0).marks.is_empty());

    // Typing over it empties what was selected; the scenes stay, and one undo brings it back.
    let first = h.state().texts[0];
    h.state_mut().editor.select(first, p(0, 3)..p(0, 3));
    h.run();
    press(&mut h, SHIFT, Key::ArrowDown);
    press(&mut h, SHIFT, Key::ArrowDown);
    typed(&mut h, "ş");
    assert_eq!(all(&h), ["Birş", "", "altı"].map(|s| if s == "altı" { " altı" } else { s }));
    undo(&mut h);
    assert_eq!(all(&h), texts);

    press(&mut h, MAC, Key::A);
    press(&mut h, MAC, Key::A);
    assert_eq!(copied(&mut h), texts.join("\n"), "the second time everything on the page");
    h.event(Event::Cut);
    h.run();
    assert_eq!(all(&h), ["", "", ""]);
    h.event(Event::Paste(texts.join("\n")));
    h.run();
    assert_eq!(plain(&h), texts.join("\n"));
}

#[test]
fn shift_and_click_reach_into_another_scene() {
    let mut h = open(&["Bir iki", "Üç"]);
    mouse(&mut h, pos2(LEFT + 600.0, 690.0), true, SHIFT);
    mouse(&mut h, pos2(LEFT + 600.0, 690.0), false, SHIFT);
    assert_eq!(copied(&mut h), "Bir iki\nÜç");
    // A plain arrow leaves the selection on its side.
    keys(&mut h, &[Key::ArrowLeft]);
    assert_eq!(h.state().editor.place(), Some((h.state().texts[0], p(0, 0))));
}

#[test]
fn arrows_of_a_mac_start_at_the_edge_of_the_selection() {
    let mut h = on_a_mac(&["Bir iki üç dört", "Son"]);
    let scene = h.state().texts[0];
    let mut from = |key, m| {
        // Selected backwards: the cursor is in front of “iki”.
        h.state_mut().editor.select(scene, p(0, 7)..p(0, 4));
        h.run();
        press(&mut h, m, key);
        assert_eq!(selected(&h), "");
        head(&h)
    };
    assert_eq!(from(Key::ArrowRight, Modifiers::ALT), p(0, "Bir iki üç".len()));
    assert_eq!(from(Key::ArrowLeft, Modifiers::ALT), p(0, 0));
    assert_eq!(from(Key::ArrowRight, NONE), p(0, 7));
    assert_eq!(from(Key::ArrowLeft, NONE), p(0, 4));
    assert_eq!(from(Key::ArrowRight, MAC), p(0, "Bir iki üç dört".len()));
    // Down goes to the end of the scene, and from there to the end of the page.
    press(&mut h, MAC, Key::ArrowDown);
    assert_eq!(h.state().editor.place(), Some((h.state().texts[1], p(0, 3))));
    press(&mut h, MAC, Key::ArrowUp);
    press(&mut h, MAC, Key::ArrowUp);
    assert_eq!(h.state().editor.place(), Some((scene, p(0, 0))));
}

#[test]
fn control_keys_of_a_mac() {
    let mut h = on_a_mac(&["Işık\nSöndü"]);
    for (key, to) in
        [(Key::F, p(0, 1)), (Key::F, p(0, 3)), (Key::B, p(0, 1)), (Key::N, p(1, 0)), (Key::F, p(1, 1))]
    {
        press(&mut h, Modifiers::CTRL, key);
        assert_eq!(head(&h), to, "{key:?}");
    }
    press(&mut h, Modifiers::CTRL, Key::H);
    press(&mut h, Modifiers::CTRL, Key::P);
    press(&mut h, Modifiers::CTRL, Key::A);
    press(&mut h, Modifiers::CTRL, Key::D);
    assert_eq!(plain(&h), "şık\nöndü");
}

#[test]
fn dictation_brings_sentences_and_paragraphs() {
    let mut h = on_a_mac(&["Önce."]);
    press(&mut h, MAC, Key::ArrowDown);
    h.event(Event::Ime(ImeEvent::Commit(" İlk cümle. İkinci...\nYeni \"paragraf\".".into())));
    h.run();
    assert_eq!(plain(&h), "Önce. İlk cümle. İkinci…\nYeni “paragraf”.");
    together(&mut h, [Event::Text("\n".into())]);
    assert_eq!(h.state().text(0).paras().len(), 2, "the character of the Enter key is not text");
}

#[test]
fn a_dead_key_is_kept_when_the_cursor_goes_elsewhere() {
    let compose = |h: &mut H, s: &str| {
        let chars = s.chars().count();
        h.event(Event::Ime(ImeEvent::Preedit { text: s.into(), active_range_chars: Some(chars..chars) }));
        h.run();
    };
    let mut h = on_a_mac(&["kağıt", "Son"]);
    press(&mut h, MAC, Key::ArrowRight);
    compose(&mut h, "ığ");
    h.ctx.memory_mut(|m| m.stop_text_input());
    h.run();
    assert_eq!(plain(&h), "kağıtığ", "another field took the keyboard");

    h.get_by_role(Role::MultilineTextInput).focus();
    h.run();
    compose(&mut h, "´");
    let second = h.state().texts[1];
    let first = std::mem::replace(&mut h.state_mut().texts, vec![second])[0];
    h.run();
    assert_eq!(h.state().session.book.text(first).unwrap().plain(), "kağıtığ´", "another scene was opened");
}

#[test]
fn selected_words_are_dragged_to_another_place() {
    let mut h = on_a_mac(&["Ela dün adaya gitti.", "Son"]);
    let y = 125.0;
    let x = |h: &mut H, byte: usize| {
        let scene = h.state().texts[0];
        h.state_mut().editor.select(scene, p(0, byte)..p(0, byte));
        h.run();
        h.output().platform_output.ime.unwrap().cursor_rect.center().x
    };
    let (ela, adaya) = (x(&mut h, 1), x(&mut h, "Ela dün ".len()));
    let double = |h: &mut H| {
        wait(h);
        click(h, pos2(ela, y));
        click(h, pos2(ela, y));
        assert_eq!(selected(h), "Ela");
        wait(h);
    };
    let carry = |h: &mut H, m: Modifiers, to: Pos2| {
        mouse(h, pos2(ela, y), true, m);
        h.hover_at(to);
        h.run();
        assert!(h.state().text(0).plain().starts_with("Ela"), "nothing moves before the drop");
        mouse(h, to, false, m);
    };
    double(&mut h);
    carry(&mut h, NONE, pos2(adaya, y));
    assert_eq!((plain(&h).as_str(), selected(&h).as_str()), ("dün Ela adaya gitti.", "Ela"));
    undo(&mut h);
    assert_eq!(plain(&h), "Ela dün adaya gitti.");

    double(&mut h);
    carry(&mut h, Modifiers::ALT, pos2(adaya, y));
    assert_eq!(plain(&h), "Ela dün Ela adaya gitti.", "Option leaves the word where it was");
    undo(&mut h);

    double(&mut h);
    carry(&mut h, NONE, pos2(LEFT + 600.0, 690.0));
    assert_eq!(
        (h.state().text(0).plain(), h.state().text(1).plain()),
        ("dün adaya gitti.".into(), "Son Ela".into())
    );
    undo(&mut h);
    assert_eq!(h.state().text(1).plain(), "Son", "both scenes with one step");

    // Escape leaves everything as it was; a click without a drag only moves the cursor.
    double(&mut h);
    mouse(&mut h, pos2(ela, y), true, NONE);
    h.hover_at(pos2(adaya, y));
    h.run();
    keys(&mut h, &[Key::Escape]);
    mouse(&mut h, pos2(adaya, y), false, NONE);
    assert_eq!((plain(&h).as_str(), selected(&h).as_str()), ("Ela dün adaya gitti.", "Ela"));
    wait(&mut h);
    click(&mut h, pos2(ela, y));
    assert_eq!((selected(&h).as_str(), head(&h)), ("", p(0, 1)));
}

#[test]
fn a_long_session_can_be_undone_to_its_beginning() {
    let mut h = on_a_mac(&["Işık."]);
    press(&mut h, MAC, Key::ArrowDown);
    for i in 0..40 {
        typed(&mut h, " ığüşöç İĞÜŞÖÇ");
        match i % 4 {
            0 => keys(&mut h, &[Key::Enter]),
            1 => press(&mut h, Modifiers::ALT, Key::Backspace),
            2 => {
                h.event(Event::Paste("Word’den\r\niki satır\u{A0}…\r\n".into()));
                h.run();
            }
            _ => press(&mut h, SHIFT | Modifiers::ALT, Key::ArrowLeft),
        }
    }
    let end = plain(&h);
    assert!(end.contains("Word’den\niki satır"));
    while h.state().session.history.undo_label().is_some() {
        undo(&mut h);
    }
    assert_eq!((plain(&h).as_str(), head(&h)), ("Işık.", p(0, "Işık.".len())));
    while h.state().session.history.redo_label().is_some() {
        press(&mut h, MAC | SHIFT, Key::Z);
    }
    assert_eq!(plain(&h), end);
}

/// Memory of this process that no other one shares, in MB.
fn memory() -> f32 {
    let s = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    let line = s.lines().find(|l| l.starts_with("Anonymous:")).and_then(|l| l.split_whitespace().nth(1));
    line.and_then(|n| n.parse::<f32>().ok()).unwrap_or_default() / 1024.0
}

const ARABIC: &str =
    "كان المفتاح أثقل مما يبدو، ولم يكن يناسب «شيئًا». جرّبته Ela في الباب (الأمامي) عام 1987 ثم ضحكت.";
const HINDI: &str = "चाबी जितनी दिखती थी उससे भारी थी, और वह किसी ताले में नहीं लगी। क्योंकि यह बिल्कुल वैसा ही था।";

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_the_editor() {
    let slow = speed(Language::Turkish, LONG);
    assert!(slow < 2.0, "{slow} ms");
}
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_other_scripts() {
    for (language, text) in [
        (Language::Arabic, ARABIC),
        (Language::Hindi, HINDI),
        (
            Language::Japanese,
            "海は青く、 空は高い。 「この本は、 どこの？」と、 父の声が 聞こえた。 小さな 島の 灯台に 行った。",
        ),
    ] {
        let slow = speed(language, text);
        assert!(slow < 4.0, "{language:?}: {slow} ms");
    }
}
/// One scene of a long series is open. What a letter changes must not depend on all the others.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_typing_beside_many_scenes() {
    let book = storyloom::sample::huge(5);
    let scenes = book.scenes();
    let mut h = window(OperatingSystem::Nix, book, vec![TextRef::Scene(scenes[scenes.len() / 2])]);
    h.state_mut().times.clear();
    for i in 0..100 {
        h.event(Event::Text(["ğ", "a", " ", "ş", "."][i % 5].into()));
        h.step();
    }
    let times = &mut h.state_mut().times;
    times.sort_by(f32::total_cmp);
    println!("{} scenes: typing, half {:.2} ms, 99% {:.2}", scenes.len(), times[50], times[98]);
    assert!(scenes.len() > 3000 && times[50] < 2.0, "{} ms", times[50]);
}
/// A paragraph that goes over several pages, as in a stream of thoughts.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_in_a_long_paragraph() {
    for (language, text, letters) in [
        (Language::Turkish, LONG, ["ğ", "a", " ", "ş", "."]),
        (Language::Arabic, ARABIC, ["ن", "ع", " ", "م", "."]),
        (Language::Hindi, HINDI, ["क", "ि", " ", "म", "।"]),
    ] {
        let words = text.split(' ').cycle().take(600).collect::<Vec<_>>().join(" ");
        let texts = vec![vec![Para::plain(words)].into()];
        let mut h = open_on(OperatingSystem::Nix, language, texts);
        let at = h.state().texts[0];
        h.state_mut().editor.select(at, p(0, 0)..p(0, 0));
        h.run_steps(5);
        h.state_mut().times.clear();
        for i in 0..100 {
            h.event(Event::Text(letters[i % 5].into()));
            h.step();
        }
        let times = &mut h.state_mut().times;
        times.sort_by(f32::total_cmp);
        println!("{language:?}: 600 words, half {:.2} ms, 99% {:.2}", times[50], times[98]);
        assert!(times[50] < 4.0, "{language:?}: {} ms", times[50]);
    }
}

/// Writes and scrolls in 150,000 words. The slowest of a hundred frames in milliseconds.
fn speed(language: Language, words: &str) -> f32 {
    println!("{language:?}");
    let words = words.split(' ').collect::<Vec<_>>();
    let mut count = 0;
    let texts: Vec<Text> = (0..600)
        .map(|scene| {
            let paras = (0..6).map(|i| {
                let len = 12 + (scene * 7 + i * 31) % 62;
                count += len;
                Para::plain(
                    (0..len).map(|w| words[(w * 3 + scene + i) % words.len()]).collect::<Vec<_>>().join(" "),
                )
            });
            paras.collect::<Vec<_>>().into()
        })
        .collect();
    let report = |what: &str, times: &mut Vec<f32>| {
        let first = times.first().copied().unwrap_or_default();
        times.sort_by(f32::total_cmp);
        let at = |part: f32| times[((times.len() - 1) as f32 * part) as usize];
        println!(
            "{what}: first {first:.2} ms, half {:.2}, 99% {:.2}, longest {:.2}",
            at(0.5),
            at(0.99),
            at(1.0)
        );
        let slow = at(0.99);
        times.clear();
        slow
    };
    let before = memory();
    let mut h = open_on(OperatingSystem::Nix, language, texts);
    println!("{count} words, 3600 paragraphs, {:.1} MB more with the window open", memory() - before);
    report("opening", &mut h.state_mut().times);
    let at = h.state().texts[300];
    h.state_mut().editor.select(at, p(3, 20)..p(3, 20));
    h.run_steps(5);
    report("jump to the middle", &mut h.state_mut().times);
    for i in 0..400 {
        let letters = match language {
            Language::Arabic => ["ن", "ع", " ", "م", "."],
            Language::Hindi => ["क", "ि", " ", "म", "।"],
            Language::Japanese => ["海", "は", "、", "本", "。"],
            _ => ["ğ", "a", " ", "ş", "."],
        };
        h.event(Event::Text(letters[i % 5].into()));
        h.step();
    }
    let typing = report("typing", &mut h.state_mut().times);
    h.hover_at(pos2(500.0, 300.0));
    h.run_steps(2);
    h.state_mut().times.clear();
    for _ in 0..400 {
        h.event(Event::MouseWheel {
            unit: eframe::egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -90.0),
            phase: eframe::egui::TouchPhase::Move,
            source: eframe::egui::MouseWheelSource::Wheel,
            modifiers: NONE,
        });
        h.step();
    }
    let scrolling = report("scrolling", &mut h.state_mut().times);
    println!("{:.1} MB more in the end", memory() - before);
    typing.max(scrolling)
}
