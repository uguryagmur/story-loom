//! Writing in Arabic, Hindi, Japanese, Chinese, Korean and French.

use super::*;
use eframe::egui::Rect;

/// Right edge of the text in the test window.
const RIGHT: f32 = 1000.0 - LEFT;
const LINUX: OperatingSystem = OperatingSystem::Nix;

fn write_in(language: Language, text: &str) -> H {
    open_on(LINUX, language, vec![text.into()])
}
/// The cursor on the screen, as the system is told for its input method.
fn cursor(h: &H) -> Rect {
    h.output().platform_output.ime.expect("the editor has the keyboard").cursor_rect
}
fn compose(h: &mut H, s: &str) {
    let end = s.chars().count();
    h.event(Event::Ime(ImeEvent::Preedit { text: s.into(), active_range_chars: Some(end..end) }));
    h.run();
}

#[test]
fn arabic_is_typed_from_the_right() {
    let mut h = write_in(Language::Arabic, "");
    assert!((cursor(&h).center().x - RIGHT).abs() < 2.0, "{:?}", cursor(&h));
    let mut x = cursor(&h).left();
    for c in "\"نعم\" قال 25 Ela".chars() {
        typed(&mut h, &c.to_string());
        let to = cursor(&h).left();
        // A number and a name push what was typed to the left; the cursor stays at their right.
        assert!(
            if c.is_ascii_alphanumeric() { (to - x).abs() < 12.0 } else { to <= x + 0.5 },
            "{c}: {x} {to}"
        );
        x = to;
    }
    assert_eq!(plain(&h), "«نعم» قال 25 Ela");
    keys(&mut h, &[Key::Enter]);
    assert!((cursor(&h).center().x - RIGHT).abs() < 32.0);
    undo(&mut h);
    typed(&mut h, "،");
    assert!(plain(&h).ends_with('،'));
}

#[test]
fn arrows_go_where_they_point() {
    let mut h = write_in(Language::Arabic, "كتب Ela 25 (نعم)\nثم");
    let len = h.state().text(0).para(0).text.len();
    let mut x = cursor(&h).left();
    let mut steps = 0;
    while head(&h).para == 0 {
        keys(&mut h, &[Key::ArrowLeft]);
        steps += 1;
        assert!(head(&h).para == 1 || cursor(&h).left() < x, "step {steps} at {:?}", head(&h));
        x = cursor(&h).left();
    }
    assert_eq!((steps, head(&h)), (17, p(1, 0)));
    keys(&mut h, &[Key::ArrowRight]);
    assert_eq!(head(&h), p(0, len));
    press(&mut h, SHIFT, Key::ArrowRight);
    assert_eq!(selected(&h), ")");
    // Without Shift the selection ends at the side of the arrow.
    keys(&mut h, &[Key::ArrowLeft]);
    assert_eq!(head(&h), p(0, len));
    keys(&mut h, &[Key::Home]);
    assert_eq!(head(&h), p(0, 0));
    press(&mut h, CMD, Key::ArrowLeft);
    assert_eq!(head(&h), p(0, "كتب ".len()), "one word on");
    press(&mut h, CMD, Key::ArrowRight);
    assert_eq!(head(&h), p(0, 0));
    keys(&mut h, &[Key::End, Key::ArrowDown, Key::ArrowUp]);
    assert_eq!(head(&h), p(0, len));

    let mut h = open_on(OperatingSystem::Mac, Language::Arabic, vec!["كتب Ela".into()]);
    press(&mut h, Modifiers::MAC_CMD | CMD, Key::ArrowLeft);
    assert_eq!(head(&h), p(0, "كتب Ela".len()));
    press(&mut h, Modifiers::MAC_CMD | CMD, Key::ArrowRight);
    assert_eq!(head(&h), p(0, 0));
}

#[test]
fn arabic_with_the_mouse() {
    let mut h = write_in(Language::Arabic, "كتب Ela نعم");
    let y = cursor(&h).center().y;
    click(&mut h, pos2(RIGHT - 2.0, y));
    assert_eq!(head(&h), p(0, 0));
    wait(&mut h);
    click(&mut h, pos2(LEFT + 5.0, y));
    assert_eq!(head(&h), h.state().text(0).end());
    wait(&mut h);
    let first = pos2(RIGHT - 10.0, y);
    click(&mut h, first);
    click(&mut h, first);
    assert_eq!(selected(&h), "كتب");
    wait(&mut h);
    keys(&mut h, &[Key::End]);
    // From the right over everything, against the direction of the name.
    mouse(&mut h, pos2(RIGHT - 1.0, y), true, NONE);
    h.hover_at(pos2(LEFT, y));
    h.run();
    mouse(&mut h, pos2(LEFT, y), false, NONE);
    assert_eq!(selected(&h), "كتب Ela نعم");
    typed(&mut h, "س");
    assert_eq!(plain(&h), "س");
}

#[test]
fn backspace_takes_a_sign_and_delete_a_syllable() {
    for (language, text, last) in [
        (Language::Arabic, "كتبَ", "كتب"),
        (Language::Hindi, "चूल्हे", "चूल्ह"),
        (Language::Korean, "등대", "등"),
        (Language::Vietnamese, "được", "đượ"),
        (Language::Japanese, "灯が", "灯"),
    ] {
        let mut h = write_in(language, text);
        keys(&mut h, &[Key::End, Key::Backspace]);
        assert_eq!(plain(&h), last);
    }
    let mut h = write_in(Language::Hindi, "चूल्हे के");
    keys(&mut h, &[Key::ArrowRight]);
    assert_eq!(head(&h), p(0, "चू".len()));
    keys(&mut h, &[Key::Delete]);
    assert_eq!(plain(&h), "चू के");
    undo(&mut h);
    assert_eq!(plain(&h), "चूल्हे के");
}

#[test]
fn composing_in_japanese() {
    let mut h = write_in(Language::Japanese, "海の本");
    keys(&mut h, &[Key::ArrowRight]);
    let x = cursor(&h).left();
    compose(&mut h, "とう");
    assert_eq!(plain(&h), "海の本");
    let wide = cursor(&h).left() - x;
    assert!(wide > 30.0, "the window of the input method is behind what is composed: {wide}");
    h.event(Event::Ime(ImeEvent::Commit("灯台".into())));
    h.run();
    assert_eq!((plain(&h).as_str(), head(&h)), ("海灯台の本", p(0, "海灯台".len())));
    typed(&mut h, "「...」");
    assert_eq!(plain(&h), "海灯台「...」の本", "nothing is changed that was typed in Japanese");
}

#[test]
fn composing_in_an_arabic_paragraph() {
    let mut h = write_in(Language::Arabic, "كتب ");
    keys(&mut h, &[Key::End]);
    let x = cursor(&h).left();
    compose(&mut h, "نعم");
    assert!(cursor(&h).left() < x - 15.0, "{x} {:?}", cursor(&h));
    compose(&mut h, "");
    assert_eq!(cursor(&h).left(), x);
}

#[test]
fn quotes_of_the_language() {
    for (language, keys, text) in [
        (Language::German, "\"Ich hab's\", sagte sie - leise.", "„Ich hab’s“, sagte sie – leise."),
        (Language::French, "\"Quoi?\" dit-elle", "«\u{A0}Quoi\u{202F}?\u{A0}» dit-elle"),
        (Language::Chinese, "他说：\"我不去...\"", "他说：“我不去……”"),
        (Language::Russian, "\"Да\"", "«Да»"),
    ] {
        let mut h = write_in(language, "");
        typed(&mut h, keys);
        assert_eq!(plain(&h), text);
        // The same when it comes as one piece, as from dictation.
        let mut h = write_in(language, "");
        h.event(Event::Text(keys.into()));
        h.run();
        assert_eq!(plain(&h), text);
        undo(&mut h);
        assert_ne!(plain(&h), text);
    }
}

#[test]
fn a_foreign_word_in_a_turkish_book() {
    let mut h = open(&["Fener: 灯台, منارة, प्रकाश."]);
    keys(&mut h, &[Key::End]);
    let end = cursor(&h).left();
    assert!(end > LEFT + 150.0);
    typed(&mut h, "x");
    assert!(plain(&h).ends_with(".x"));
}

#[test]
fn a_table_and_a_footnote_stay_whole() {
    let mut first = Para::plain("Bir");
    first.push_note(std::sync::Arc::new("Not.".into()), Format::default());
    let table = Table::new(2, 2);
    let paras = vec![first, Para::table(table.clone(), "Liste"), Para::plain("Son")];
    let mut h = open_on(LINUX, Language::Turkish, vec![paras.into()]);
    typed(&mut h, "x");
    // Through the two rows to the caption.
    keys(&mut h, &[Key::ArrowDown, Key::ArrowDown, Key::ArrowDown, Key::End]);
    typed(&mut h, "!");
    keys(&mut h, &[Key::Enter]);
    typed(&mut h, "Ara");
    let text = h.state().text(0);
    text.check();
    let kinds: Vec<_> = text.paras().iter().map(|p| (p.kind, p.text.as_str())).collect();
    assert_eq!(kinds[1], (ParaKind::Table, "Liste!"));
    assert_eq!(kinds[2..], [(ParaKind::Body, "Ara"), (ParaKind::Body, "Son")]);
    assert_eq!(text.para(1).table.as_deref(), Some(&table));
    assert_eq!(text.para(0).notes.len(), 1);
    // Behind the footnote it takes one key to delete it, and one to have it back.
    keys(&mut h, &[Key::ArrowUp, Key::ArrowUp, Key::ArrowUp, Key::ArrowUp, Key::End, Key::Backspace]);
    assert_eq!(h.state().text(0).para(0).notes.len(), 0);
    undo(&mut h);
    assert_eq!(h.state().text(0).para(0).notes.len(), 1);
}
