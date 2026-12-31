//! Labels and text fields of the interface in Arabic.

use super::*;
use crate::{fonts, theme::serif};
use eframe::egui::{Key, Modifiers, Response, RichText, Role, TextEdit, WidgetInfo};

struct Form {
    short: String,
    long: String,
    ready: bool,
    /// Where the short field and its text are.
    at: Rect,
}

const SHORT: &str = "مفتاح Ela رقم 25 (قديم)";
const LONG: &str = "كان المفتاح أثقل مما يبدو، ولم يكن يناسب شيئًا في Kızılada.\nثم جلست وضحكت.";

fn form(theme: ThemeKind) -> Harness<'static, Form> {
    let form = Form { short: SHORT.into(), long: LONG.into(), ready: false, at: Rect::ZERO };
    let ui = move |ui: &mut Ui, f: &mut Form| {
        let t = Theme::of(theme);
        if !std::mem::replace(&mut f.ready, true) {
            fonts::install(ui.ctx(), &[]);
            t.apply(ui.ctx());
            return ui.ctx().request_repaint();
        }
        ui.painter().rect_filled(ui.max_rect(), 0.0, t.panel);
        let font = FontId::proportional(14.0);
        let named = |r: Response, name| {
            r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, name));
            r.rect
        };
        let r =
            text_field(ui, &mut f.short, font.clone(), false, |e| e.id_salt("short").desired_width(260.0));
        f.at = named(r, "Short");
        let large = FontId::new(17.0, serif());
        let r = text_field(ui, &mut f.long, large, true, |e| e.id_salt("long").desired_width(260.0));
        named(r, "Long");
        ui.separator();
        ui.label(RichText::new(SHORT).font(font.clone()));
        ui.set_max_width(200.0);
        ui.label(RichText::new(LONG).font(font.clone()));
        ui.separator();
        // What egui does alone.
        ui.label(RichText::new(SHORT).font(font.clone()));
        named(ui.add(TextEdit::singleline(&mut f.short.clone()).font(font).desired_width(260.0)), "egui");
    };
    let harness =
        Harness::builder().with_size(vec2(300.0, 420.0)).with_pixels_per_point(2.0).with_step_dt(1.0 / 60.0);
    let mut h = harness.build_ui_state(ui, form);
    h.run();
    h
}

fn press(h: &mut Harness<Form>, key: Key) {
    h.key_press(key);
    h.run();
}
fn typed(h: &mut Harness<Form>, s: &str) {
    h.event(Event::Text(s.into()));
    h.run();
}
fn click(h: &mut Harness<Form>, pos: Pos2) {
    h.hover_at(pos);
    for pressed in [true, false] {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        h.event(Event::PointerButton { pos, button, pressed, modifiers });
    }
    h.run();
}

#[test]
fn a_field_is_written_from_the_right() {
    let mut h = form(ThemeKind::Light);
    let at = h.state().at;
    // The first letter is at the right.
    click(&mut h, at.right_center() - vec2(5.0, 0.0));
    typed(&mut h, "س");
    assert_eq!(h.state().short, format!("س{SHORT}"));
    // Left goes on in the text.
    press(&mut h, Key::ArrowLeft);
    typed(&mut h, "ل");
    assert_eq!(h.state().short, format!("سمل{}", &SHORT["م".len()..]));
    press(&mut h, Key::ArrowRight);
    press(&mut h, Key::Backspace);
    assert_eq!(h.state().short, format!("سل{}", &SHORT["م".len()..]));
    press(&mut h, Key::End);
    typed(&mut h, "!");
    assert!(h.state().short.ends_with(")!"));
}

#[test]
fn a_click_and_a_double_click_hit_the_letters() {
    let mut h = form(ThemeKind::Light);
    let at = h.state().at;
    // The left end of the text is the end of the last word.
    let laid = |h: &Harness<Form>| h.state().short.clone();
    let right = at.right() - 4.0;
    click(&mut h, pos2(right - 12.0, at.center().y));
    click(&mut h, pos2(right - 12.0, at.center().y));
    typed(&mut h, "باب");
    assert_eq!(laid(&h), SHORT.replace("مفتاح", "باب"));
    // A drag to the left over everything.
    h.hover_at(pos2(right, at.center().y));
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    h.run_steps(60);
    h.event(button(pos2(right, at.center().y), true));
    h.run_steps(2);
    h.hover_at(pos2(at.left() + 60.0, at.center().y));
    h.run_steps(2);
    h.hover_at(pos2(at.left() + 6.0, at.center().y));
    h.run_steps(2);
    h.event(button(pos2(at.left() + 6.0, at.center().y), false));
    h.run();
    typed(&mut h, "x");
    assert_eq!(laid(&h), "x");
}

#[test]
fn up_and_down_keep_the_column() {
    let mut h = form(ThemeKind::Light);
    let cursor =
        |h: &Harness<Form>| h.output().platform_output.ime.expect("the keyboard").cursor_rect.center();
    let long = h.get_by_role_and_label(Role::TextInput, "Long").rect();
    click(&mut h, long.right_top() + vec2(-90.0, 12.0));
    let mut before = cursor(&h);
    let x = before.x;
    let mut lines = 1;
    loop {
        press(&mut h, Key::ArrowDown);
        let now = cursor(&h);
        if now.y <= before.y + 1.0 {
            break;
        }
        // As near as the letters of the line allow, also after a line that is shorter.
        assert!((now.x - x).abs() < 9.0 || now.x > x, "line {lines}: {x} {now:?}");
        (before, lines) = (now, lines + 1);
    }
    assert!(lines > 2, "{lines}");
    for _ in 1..lines {
        press(&mut h, Key::ArrowUp);
    }
    assert!((cursor(&h).x - x).abs() < 9.0, "{x} {:?}", cursor(&h));
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_fields() {
    for (theme, name) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        let mut h = form(theme);
        let at = h.state().at;
        click(&mut h, at.right_center() + vec2(-60.0, 40.0));
        for _ in 0..30 {
            h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
        }
        h.run();
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
        h.render().unwrap().save(dir.join(format!("fields-{name}.png"))).unwrap();
    }
}
