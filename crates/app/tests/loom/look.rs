//! Opens the app in any language, and finds texts that do not fit, in whatever is on the screen.
//! Also used by the tests of the board.

use eframe::egui::{
    Event, Key, Modifiers, PointerButton, Pos2, Rect, Shape, Vec2, epaint::ClippedShape, vec2,
};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, Language};
use storyloom::{
    app::App,
    cx::View,
    fonts,
    i18n::{self, tr},
    prefs::Prefs,
    session::Session,
    theme::ThemeKind,
};

pub type Ui = Harness<'static, Option<App>>;

pub const WIDE: Vec2 = vec2(1280.0, 800.0);
pub const SMALL: Vec2 = vec2(820.0, 560.0);

#[derive(Clone, Copy)]
pub struct Look {
    pub language: Language,
    pub size: Vec2,
    pub theme: ThemeKind,
    pub picture: bool,
}

impl Look {
    /// `hidden` are the layers of the loom that are switched off.
    pub fn open(&self, book: Book, view: View, hidden: &[&str]) -> Ui {
        fonts::fix(include_bytes!("../../../../assets/test-fonts/cjk.otf"));
        i18n::set(self.language);
        let mut prefs = Prefs { theme: self.theme, interface: Some(self.language), ..Prefs::default() };
        prefs.loom.hidden = hidden.iter().map(|l| (*l).into()).collect();
        let mut session = Session::new(book, None, None);
        session.nav.view = view;
        let mut session = Some(session);
        let builder = Harness::builder().with_size(self.size).with_step_dt(1.0 / 15.0);
        let builder = if self.picture { builder.with_pixels_per_point(1.5).wgpu() } else { builder };
        let mut h = builder.build_ui_state(
            move |ui, app: &mut Option<App>| {
                app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take())).ui(ui);
            },
            None,
        );
        settle(&mut h);
        h
    }
}

/// Until everything that glides stands still. The steps are long, because there are many languages.
pub fn settle(h: &mut Ui) {
    h.run_steps(8);
}
pub fn click(h: &mut Ui, label: &str) {
    h.get_all_by_label(label).next().unwrap_or_else(|| panic!("no {label}")).click();
    settle(h);
}
pub fn press(h: &mut Ui, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    settle(h);
}
pub fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    settle(h);
}
pub fn click_at(h: &mut Ui, pos: Pos2, button: PointerButton) {
    h.hover_at(pos);
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        h.step();
    }
    settle(h);
}

type Seen<'a> = &'a mut dyn FnMut(&mut Ui, &str);

/// Goes through the screens in every fourth language, and says what does not fit. `over` are the
/// names of those where a window lies on other words. `CODE=de` takes one language.
pub fn check(part: usize, over: &[&str], walk: fn(&Look, Seen)) {
    let only = std::env::var("CODE").unwrap_or_default();
    let mut out = vec![];
    for language in Language::ALL.into_iter().skip(part).step_by(4) {
        if !only.is_empty() && !only.split(',').any(|c| c == language.code()) {
            continue;
        }
        for size in [WIDE, SMALL] {
            let look = Look { language, size, theme: ThemeKind::Light, picture: false };
            walk(&look, &mut |h, name| {
                let over = over.iter().any(|n| name.starts_with(n));
                let within = if over { Rect::EVERYTHING } else { bars(size) };
                let book = &h.state().as_ref().unwrap().session.as_ref().unwrap().book;
                let found = faults(&h.output().shapes, book, Rect::from_min_size(Pos2::ZERO, size), within);
                let found = found.into_iter().filter(|f| !over || !f.starts_with("on each other"));
                out.extend(found.map(|f| format!("{} {} {name}: {f}", language.code(), size.x)));
            });
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// Writes target/shots/<code>/<kind>-*.png for the languages in `MENUS`: `SIZE=small` those of the
/// smallest window, `THEME=dark` in other colours, `ONLY=menu` some of them.
pub fn pictures(kind: &str, walk: fn(&Look, Seen)) {
    let set = |name: &str| std::env::var(name).unwrap_or_default();
    let theme = match set("THEME").as_str() {
        "dark" => ThemeKind::Dark,
        "parchment" => ThemeKind::Parchment,
        _ => ThemeKind::Light,
    };
    let (small, only, menus) = (set("SIZE") == "small", set("ONLY"), set("MENUS"));
    let size = if small { "small".into() } else { format!("{theme:?}").to_lowercase() };
    let codes: Vec<&str> = menus.split(',').collect();
    std::thread::scope(|s| {
        for part in codes.chunks(codes.len().div_ceil(4)) {
            let (only, size) = (&only, &size);
            s.spawn(move || {
                for code in part {
                    let language = Language::ALL.into_iter().find(|l| l.code() == *code).expect("a language");
                    let shots = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
                    let folder = shots.join(code);
                    std::fs::create_dir_all(&folder).unwrap();
                    let look =
                        Look { language, size: if small { SMALL } else { WIDE }, theme, picture: true };
                    walk(&look, &mut |h, name| {
                        if only.is_empty() || only.split(',').any(|o| name.starts_with(o)) {
                            let file = folder.join(format!("{kind}-{name}-{size}.png"));
                            h.render().unwrap().save(file).unwrap();
                        }
                    });
                }
            });
        }
    });
}

/// A text on the screen: what was to be written, where it stands, what is seen of it, and whether
/// it ends with "…".
struct Text {
    words: String,
    place: Rect,
    seen: Rect,
    short: bool,
}

fn texts(shapes: &[ClippedShape]) -> Vec<Text> {
    fn collect(shape: &Shape, clip: Rect, out: &mut Vec<Text>) {
        match shape {
            Shape::Vec(all) => all.iter().for_each(|s| collect(s, clip, out)),
            Shape::Text(t) if t.angle == 0.0 && t.opacity_factor > 0.0 => {
                let words = t.galley.job.text.trim().to_owned();
                let place = t.visual_bounding_rect();
                // Single signs are icons and numerals.
                if words.chars().count() > 1 && place.is_positive() {
                    let seen = place.intersect(clip);
                    out.push(Text { words, place, seen, short: t.galley.elided });
                }
            }
            _ => {}
        }
    }
    let mut out = vec![];
    shapes.iter().for_each(|s| collect(&s.shape, s.clip_rect, &mut out));
    out
}

/// The words of the app that end with "…", and `within` a part of the screen those that are cut off
/// at the side or lie on each other. Names and texts of the book may be as long as the author likes.
fn faults(shapes: &[ClippedShape], book: &Book, screen: Rect, within: Rect) -> Vec<String> {
    // What the author wrote, here or in a search field, and a name that is given to a new note.
    let own = serde_json::to_string(book).unwrap() + "Sunaxyz" + tr("New note");
    let own = |t: &Text| t.words.split(" · ").all(|part| own.contains(part));
    let mut all = texts(shapes);
    all.retain(|t| t.seen.is_positive());
    let mut out = vec![];
    for t in all.iter().filter(|t| t.short && !own(t)) {
        out.push(format!("too long: {}", t.words));
    }
    all.retain(|t| within.contains_rect(t.seen) && !t.short);
    for (i, t) in all.iter().enumerate() {
        // A table that scrolls goes on behind the edge of the window.
        let scrolls = !screen.shrink(12.0).x_range().contains(t.place.left())
            || t.place.right() > screen.right() - 12.0;
        if t.seen.width() < t.place.width() - 1.5 && !scrolls && !own(t) {
            out.push(format!("cut: {}", t.words));
        }
        for other in &all[..i] {
            let both = t.seen.intersect(other.seen);
            if both.width() > 1.0 && both.height() > 3.0 {
                out.push(format!("on each other: {} / {}", other.words, t.words));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The upper part of the window beside the rail, where the bars are.
fn bars(size: Vec2) -> Rect {
    Rect::from_min_size(Default::default(), vec2(size.x, 150.0))
}
