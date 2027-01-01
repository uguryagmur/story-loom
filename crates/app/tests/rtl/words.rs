//! Writing in both directions, in the text and in fields.

use super::*;
use eframe::egui::pos2;
use i18n::tr;
use pictures::arabic_book;
use storyloom::sample;

/// The text of the scene that is open.
fn page(h: &Ui) -> Rect {
    let b = book(h);
    place(h, Role::MultilineTextInput, b.title_of(session(h).nav.node.unwrap()))
}
fn first_line(h: &Ui) -> String {
    let b = book(h);
    b.node(session(h).nav.node.unwrap()).text.para(0).text.clone()
}
/// The cursor on the screen, as the system is told for its input method.
fn cursor(h: &Ui) -> Rect {
    h.output().platform_output.ime.expect("a text has the keyboard").cursor_rect
}

/// The page looks and works the same in both windows; only the panels beside it change places.
#[test]
fn the_page_keeps_the_direction_of_the_book() {
    for menus in [Language::EnglishUs, Language::Arabic] {
        for (text, at_right) in [(sample::book(), false), (arabic_book(), true)] {
            let mut h = open(menus, text, View::Write);
            let before = first_line(&h);
            let page = page(&h);
            // Beside the beginning of the first line, on the paper.
            let x = if at_right { page.right() - 50.0 } else { page.left() + 50.0 };
            click_at(&mut h, pos2(x, page.top() + 72.0), PointerButton::Primary);
            let start = cursor(&h).center();
            assert_eq!(start.x > page.center().x, at_right, "{menus:?} {start:?}");
            let (letter, on) = if at_right { ("س", Key::ArrowLeft) } else { ("x", Key::ArrowRight) };
            write(&mut h, letter);
            assert_eq!(first_line(&h), format!("{letter}{before}"));
            assert_eq!(cursor(&h).center().x < start.x, at_right, "the cursor goes on");
            // Arrows go where they point.
            let from = cursor(&h).center().x;
            press(&mut h, Modifiers::NONE, on);
            assert_eq!(cursor(&h).center().x < from, at_right);
            press(&mut h, Modifiers::NONE, Key::Backspace);
            assert_eq!(first_line(&h).chars().count(), before.chars().count());
            // The selection reaches from where the mouse was pressed to where it was let go.
            let y = cursor(&h).center().y;
            let (from, to) = (pos2(page.center().x - 60.0, y), pos2(page.center().x + 60.0, y));
            drag(&mut h, from, to);
            assert!((cursor(&h).center().x - to.x).abs() < 14.0, "{menus:?} {:?} {to:?}", cursor(&h));
        }
    }
}

#[test]
fn a_field_stands_at_the_right_and_is_written() {
    let mut h = open(Language::Arabic, sample::book(), View::Write);
    let field = place(&h, Role::MultilineTextInput, tr("Synopsis"));
    click_at(&mut h, field.right_top() + vec2(-12.0, 14.0), PointerButton::Primary);
    press(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "قال: ");
    let after = cursor(&h);
    assert!(field.contains(after.center()) && after.center().x > field.center().x, "{after:?}");
    write(&mut h, "«Ela» (25)");
    assert!(cursor(&h).center().x < after.center().x);
    let id = session(&h).nav.node.unwrap();
    assert_eq!(book(&h).node(id).synopsis, "قال: «Ela» (25)");
    // English stands at the right as well, and is written from the left.
    press(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "Ela waits");
    assert!((cursor(&h).center().x - field.right()).abs() < 16.0, "{:?} {field:?}", cursor(&h));
    let end = cursor(&h).center().x;
    press(&mut h, Modifiers::NONE, Key::ArrowLeft);
    assert!(cursor(&h).center().x < end);
    write(&mut h, "!");
    assert_eq!(book(&h).node(id).synopsis, "Ela wait!s");
}

#[test]
fn an_arabic_name_is_written_in_an_english_window() {
    let mut h = open(Language::EnglishUs, sample::book(), View::Write);
    let field = place(&h, Role::TextInput, "Title");
    click_at(&mut h, field.center(), PointerButton::Primary);
    press(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "رسالة");
    let x = cursor(&h).center().x;
    assert!(x > field.center().x, "it goes from right to left");
    write(&mut h, " من Ela");
    let id = session(&h).nav.node.unwrap();
    assert_eq!(book(&h).node(id).title, "رسالة من Ela");
    press(&mut h, Modifiers::NONE, Key::Home);
    assert!(cursor(&h).center().x > x);
}

/// In the window from right to left the smaller end of the slider is at the right.
#[test]
fn the_zoom_of_the_text_goes_to_the_left() {
    let mut h = open(Language::Arabic, sample::book(), View::Write);
    let zoom = |h: &Ui| h.state().as_ref().unwrap().prefs.editor.percent();
    click(&mut h, Role::Button, tr("Zoom in"));
    assert_eq!(zoom(&h), 110);
    let line = h.get_by_role(Role::Slider).rect();
    assert!(line.center().x < WIDTH / 2.0);
    drag(&mut h, line.center(), line.left_center());
    assert_eq!(zoom(&h), 300);
    drag(&mut h, line.left_center() + vec2(7.0, 0.0), line.right_center());
    assert_eq!(zoom(&h), 50);
}
