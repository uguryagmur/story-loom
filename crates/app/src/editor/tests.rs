//! Tests that need to see inside the editor, and pictures of it.

use super::*;
use crate::{
    prefs::Prefs,
    session::Session,
    theme::{Theme, ThemeKind},
};
use eframe::egui::{Color32, Event, FontId, Galley, PointerButton, Vec2, epaint::Shape};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Language, NodeKind, Para, Text};
use std::sync::Arc;

mod fields;
mod inside;
mod scripts;

struct Desk {
    session: Session,
    prefs: Prefs,
    editor: Editor,
    texts: Vec<TextRef>,
    layout: Layout,
    /// Words to draw as misspelled, by paragraph of the first text.
    wrong: Vec<(usize, &'static str)>,
    frames: u32,
}

fn desk(texts: Vec<(&str, Text)>) -> Desk {
    let mut book = Book::new("Test", "", Language::EnglishUk);
    let chapter = book.children(book.first())[0];
    let mut refs = vec![];
    for (title, text) in texts {
        let id = book.add_node(chapter, usize::MAX, NodeKind::Scene, title).unwrap();
        book.node_mut(id).text = text;
        refs.push(TextRef::Scene(id));
    }
    Desk {
        session: Session::new(book, None, None),
        prefs: Prefs::default(),
        editor: Editor::default(),
        texts: refs,
        layout: Layout::Page,
        wrong: vec![],
        frames: 0,
    }
}

fn window(desk: Desk, size: Vec2, ppp: f32) -> Harness<'static, Desk> {
    let ui = |ui: &mut Ui, d: &mut Desk| {
        let theme = Theme::of(d.prefs.theme);
        d.frames += 1;
        if d.frames == 1 {
            crate::fonts::install(ui.ctx(), &[d.session.book.language]);
            theme.apply(ui.ctx());
            return ui.ctx().request_repaint();
        }
        // As in the app: egui follows in the next frame.
        theme.apply(ui.ctx());
        ui.painter().rect_filled(ui.max_rect(), 0.0, theme.bg);
        for (para, word) in &d.wrong {
            if let Some(slot) = d.editor.flow.slot(At { text: 0, para: *para }) {
                let ranges = slot.para.text.match_indices(word).map(|(i, w)| i..i + w.len());
                slot.misspelled = Some(ranges.collect());
            }
        }
        let s = &mut d.session;
        let mut cx = Cx {
            book: &mut s.book,
            history: &mut s.history,
            revision: &mut s.revision,
            counts: &mut s.counts,
            images: &mut s.images,
            speller: &s.speller,
            theme,
            prefs: &mut d.prefs,
            nav: &mut s.nav,
            commands: &mut vec![],
        };
        d.editor.show(ui, &mut cx, &d.texts, d.layout);
    };
    let harness = Harness::builder().with_size(size).with_pixels_per_point(ppp).with_step_dt(1.0 / 60.0);
    harness.build_ui_state(ui, desk)
}

/// The dots below misspelled words: x of the first and last one.
fn dots(h: &Harness<Desk>) -> Option<(f32, f32)> {
    let circles = h.output().shapes.iter().filter_map(|s| match &s.shape {
        Shape::Circle(c) if c.radius == 0.85 => Some(c.center.x),
        _ => None,
    });
    circles.fold(None, |r, x| Some(r.map_or((x, x), |(a, b): (f32, f32)| (a.min(x), b.max(x)))))
}

#[test]
fn misspelled_words_are_marked_unless_they_are_being_typed() {
    let mut d = desk(vec![("", "Bir yanlıs kelime".into())]);
    d.wrong = vec![(0, "yanlıs")];
    let mut h = window(d, vec2(900.0, 600.0), 1.0);
    h.run_steps(4);
    let laid = h.state().editor.flow.shown[0].laid.clone();
    let (_, from, to) = laid.spans(4..11).next().unwrap();
    let (a, b) = dots(&h).expect("the word is marked");
    let left = 900.0 / 2.0 - 660.0 / 2.0;
    assert!(a >= left + from && b <= left + to + 1.0 && b - a > (to - from) * 0.8, "{a} {b} {from} {to}");

    let text = h.state().texts[0];
    h.state_mut().editor.select(text, Pos::new(0, 11)..Pos::new(0, 11));
    h.run_steps(2);
    assert!(dots(&h).is_some(), "the cursor alone does not hide it");
    h.state_mut().editor.typing = true;
    h.run_steps(1);
    assert!(dots(&h).is_none());
}

#[test]
fn a_dictionary_that_comes_later_marks_what_is_there() {
    let mut d = desk(vec![("", "Der Schlüsel war schwehr".into())]);
    d.session.book.language = Language::German;
    d.session.speller = loom_spell::Speller::new(Language::German);
    let mut h = window(d, vec2(900.0, 600.0), 1.0);
    h.run_steps(4);
    assert!(dots(&h).is_none(), "without a dictionary nothing is marked");
    h.state_mut().session.speller = loom_spell::Speller::open(Language::German);
    h.run_steps(2);
    assert!(dots(&h).is_some());
}

#[test]
fn the_menu_teaches_the_dictionary_a_word() {
    let mut d = desk(vec![("", "Bir yanlıs kelime".into())]);
    d.session.book.language = Language::Turkish;
    d.session.speller = loom_spell::Speller::new(Language::Turkish);
    let mut h = window(d, vec2(900.0, 600.0), 1.0);
    h.run_steps(4);
    let e = &h.state().editor;
    let (_, from, to) = e.flow.shown[0].laid.spans(4..11).next().unwrap();
    let pos = pos2(450.0 - 330.0 + (from + to) * 0.5, e.flow.shown[0].y + 15.0);
    h.hover_at(pos);
    for pressed in [true, false] {
        let modifiers = Default::default();
        h.event(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers });
    }
    h.run_steps(3);
    assert!(h.query_by_label("yanlış").is_some(), "the right word is suggested");
    h.get_by_label("Add to dictionary").click();
    h.run_steps(4);
    let session = &h.state().session;
    assert!(session.book.dictionary.contains("yanlıs"));
    assert_eq!(session.history.undo_label(), Some("add to dictionary"));
    assert!(h.state().editor.known.contains("yanlıs"));
}

/// Pictures of letters move when egui rebuilds its texture, as it does between light and dark.
#[test]
fn letters_survive_a_change_of_theme() {
    let mut h =
        window(desk(vec![("", "Rüzgâr adanın öbür yüzünden esiyordu.".into())]), vec2(900.0, 600.0), 1.0);
    h.run_steps(4);
    for kind in [ThemeKind::Dark, ThemeKind::Parchment, ThemeKind::Light, ThemeKind::Dark] {
        h.state_mut().prefs.theme = kind;
        h.run_steps(2);
        // Other letters come first in the new texture.
        for size in 20..40 {
            let font = FontId::proportional(size as f32);
            h.ctx.fonts_mut(|f| f.layout_no_wrap("Başka harfler".into(), font, Color32::WHITE));
        }
        h.run_steps(2);
        for shown in &h.state().editor.flow.shown {
            let galley = shown.laid.galley.clone().unwrap();
            let fresh = h.ctx.fonts_mut(|f| f.layout_job((*galley.job).clone()));
            let uv = |g: &Galley| -> Vec<_> {
                g.rows.iter().flat_map(|r| r.visuals.mesh.vertices.iter().map(|v| v.uv)).collect()
            };
            assert!(!uv(&fresh).is_empty());
            assert!(uv(&galley) == uv(&fresh), "letters come from the wrong place: {kind:?}");
        }
    }
}

#[test]
fn typewriter_mode_keeps_the_line_in_the_middle() {
    let mut d = desk(vec![("", vec!["Bir satır."; 80].join("\n").as_str().into())]);
    d.prefs.editor.typewriter = true;
    let mut h = window(d, vec2(900.0, 600.0), 1.0);
    h.run_steps(4);
    let text = h.state().texts[0];
    for para in [0, 1, 2, 40, 79] {
        h.state_mut().editor.select(text, Pos::new(para, 3)..Pos::new(para, 3));
        h.run_steps(60);
        let y = h.output().platform_output.ime.expect("the cursor is shown").cursor_rect.center().y;
        assert!((270.0..310.0).contains(&y), "paragraph {para} is at {y}");
    }
}

#[test]
fn lines_are_broken_well() {
    let mut prefs = Prefs::default().editor;
    prefs.justify = true;
    let mut ready = false;
    let mut h = Harness::builder().allow_missing_glyphs().build_ui(move |ui| {
        if !std::mem::replace(&mut ready, true) {
            return crate::fonts::install(ui.ctx(), &[]);
        }
        let look = |width| {
            Look::new(Layout::Page, &prefs, Theme::of(ThemeKind::Light), Language::Turkish, width, 2.0)
        };
        let words =
            "Fenerin en alt basamağına oturdu—ve güldü, çünkü babasının ona bırakacağı şey buydu. ".repeat(4);
        let para = Arc::new(Para::plain(words.trim_end()));
        for width in [120.0, 200.0, 333.0, 660.0] {
            let laid = layout::lay(ui.ctx(), &look(width), &para, false, 1, None, None);
            let mut next = 0;
            for (i, l) in laid.lines.iter().enumerate() {
                assert_eq!(l.start(), next, "every byte is in exactly one line");
                next = l.stops.last().unwrap().0;
                assert!(l.stops.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 <= w[1].1 + 0.01));
                let part = &para.text[l.start()..next];
                assert!(i + 1 == laid.lines.len() || part.ends_with([' ', '—']), "{part:?}");
                let end = l.start() + part.trim_end().len();
                let right = l.stops.iter().find(|s| s.0 == end).unwrap().1;
                assert!(right <= width + 0.6, "{right} is outside of {width}");
                if width > 600.0 && i + 1 < laid.lines.len() {
                    assert!(right > width - 1.0, "justified: {right} of {width}");
                }
            }
            assert_eq!(next, para.text.len());
            let first = laid.lines[0].stops[0].1;
            assert!(first > 20.0 && laid.lines[1].stops[0].1 < 0.1, "first-line indent");
        }
        // The cursor never stands inside a character.
        let para = Arc::new(Para::plain("e\u{301}👩‍🚀x"));
        let laid = layout::lay(ui.ctx(), &look(300.0), &para, true, 1, None, None);
        let bytes: Vec<usize> = laid.lines[0].stops.iter().map(|s| s.0).collect();
        assert_eq!(bytes, [0, 3, 14, 15]);
        // Small capitals keep the length of the text, also where a capital is longer.
        let mut para = Para::default();
        para.push("ışığı ŉ ß", Format { style: Style::SMALL_CAPS, ..Format::default() });
        let laid = layout::lay(ui.ctx(), &look(300.0), &Arc::new(para.clone()), true, 1, None, None);
        assert_eq!(laid.lines[0].stops.len(), para.text.chars().count() + 1);
    });
    h.run_steps(3);
}

#[test]
fn a_hint_in_an_empty_text() {
    let hint = |h: &Harness<Desk>| {
        h.output()
            .shapes
            .iter()
            .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text().starts_with("Start writing")))
    };
    let mut h = window(desk(vec![("", Text::default())]), vec2(900.0, 600.0), 1.0);
    h.run_steps(4);
    assert!(hint(&h));
    let text = h.state().texts[0];
    *h.state_mut().session.book.text_mut(text).unwrap() = "a".into();
    h.run_steps(2);
    assert!(!hint(&h));
}

fn picture() -> Arc<[u8]> {
    let img = image::RgbImage::from_fn(900, 420, |x, y| {
        let sea = 230.0 + 16.0 * (x as f32 / 70.0).sin();
        let (light, day) = (((x as f32 - 640.0).hypot(y as f32 - 150.0) < 46.0), y as f32 / 420.0);
        if light {
            image::Rgb([244, 214, 140])
        } else if y as f32 > sea {
            image::Rgb([30, (70.0 + 60.0 * (1.0 - day)) as u8, 84])
        } else {
            image::Rgb([(120.0 + 110.0 * day) as u8, (140.0 + 60.0 * day) as u8, 150])
        }
    });
    let mut out = std::io::Cursor::new(vec![]);
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner().into()
}

/// `**bold**`, `*italic*`, `_underlined_`, `~struck~`, `^small capitals^`, `=marked=`, `#comment#`.
fn marked(kind: ParaKind, s: &str) -> Para {
    let mut p = Para { kind, ..Para::default() };
    let mut f = Format::default();
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        let mut flip = |style| f.style = f.style.with(style, !f.style.has(style));
        let len = match c {
            '*' if rest.starts_with("**") => {
                flip(Style::BOLD);
                2
            }
            '*' => {
                flip(Style::ITALIC);
                1
            }
            '_' => {
                flip(Style::UNDERLINE);
                1
            }
            '~' => {
                flip(Style::STRIKE);
                1
            }
            '^' => {
                flip(Style::SMALL_CAPS);
                1
            }
            '=' => {
                f.highlight = if f.highlight.is_some() { None } else { Some(Highlight::Yellow) };
                1
            }
            '#' => {
                f.comment = if f.comment.is_some() { None } else { Some(CommentId(900)) };
                1
            }
            _ => {
                let end = rest.find(['*', '_', '~', '^', '=', '#']).unwrap_or(rest.len());
                p.push(&rest[..end], f);
                end
            }
        };
        rest = &rest[len..];
    }
    p
}

fn rich() -> Vec<Para> {
    use ParaKind::*;
    vec![
        marked(Heading(1), "The Salt Road"),
        marked(
            Body,
            "The key was heavier than it looked, and it fitted nothing. Ela tried it in the front door, the cellar door and the little iron door of the stove. Then she sat down on the lowest step of the lighthouse and laughed, because that was *exactly* the kind of thing her father would have left her: an answer, carefully wrapped, without the question.",
        ),
        marked(Body, "“He was not well at the end,” said Suna from the window."),
        marked(
            Body,
            "“He was never well. He was **accurate**.” She turned the key over—once, twice—and found the =tiny letters= on its shaft: ^Kızılada, iii^. It was #the only word# he had ever _underlined_ in his ~letters~ charts.",
        ),
        marked(SceneBreak, ""),
        marked(
            Body,
            "Iğdır’dan gelen mektup masanın üstünde duruyordu. Işık söndüğünde, denizin sesi büsbütün yaklaştı; çünkü ada, her gece olduğu gibi, yavaşça karanlığın içine çekiliyordu. *Şimdi değil,* diye düşündü Ela. *Şimdi olmaz.*",
        ),
        marked(
            Quote,
            "Whoever drew this did not look at the sea. He listened to it, and wrote down what it said.",
        ),
        marked(Heading(2), "What was in the box"),
        marked(
            Numbered,
            "a map of Kızılada harbour, folded so often that the island had almost disappeared in the crease between two squares",
        ),
        marked(Numbered, "eleven matches"),
        marked(Bullet, "and nothing else"),
        marked(Heading(3), "The harbour at dusk"),
        marked(Image(AssetId(901)), "The lamp over Kızılada, from Ela’s notebook"),
        marked(
            Body,
            "Every eleventh wave was the big one. İlyas counted them aloud, softly, the way other people pray.",
        ),
        Para { align: Align::Center, ..marked(Body, "*For the one who counts*") },
    ]
}

fn show(name: &str, d: Desk, size: Vec2, offset: f32, prepare: impl FnOnce(&mut Harness<Desk>)) {
    let mut h = window(d, size, 2.0);
    h.run_steps(4);
    if offset > 0.0 {
        h.state_mut().editor.flow.scroll(offset);
        h.run_steps(2);
    }
    prepare(&mut h);
    h.run_steps(4);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    h.render().unwrap().save(dir.join(format!("editor-{name}.png"))).unwrap();
}

fn rich_desk(theme: ThemeKind) -> Desk {
    let mut d = desk(vec![("A key without a door", rich().into())]);
    d.prefs.theme = theme;
    let b = &mut d.session.book;
    let asset = loom_core::Asset { name: "sea".into(), mime: "image/png".into(), bytes: picture() };
    b.assets.insert(AssetId(901), asset);
    b.comments.insert(CommentId(900), loom_core::Comment::default());
    d.wrong = vec![(1, "cellar"), (5, "büsbütün")];
    d
}

/// `cargo test -p storyloom --lib pictures -- --ignored` writes target/shots/editor-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let size = vec2(940.0, 860.0);
    std::thread::scope(|s| {
        for (theme, name) in
            [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
        {
            s.spawn(move || {
                show(name, rich_desk(theme), size, 0.0, |h| {
                    let text = h.state().texts[0];
                    let e = &mut h.state_mut().editor;
                    e.found = vec![
                        (text, Pos::new(1, 4)..Pos::new(1, 7)),
                        (text, Pos::new(3, 80)..Pos::new(3, 83)),
                    ];
                    e.select(text, Pos::new(2, 12)..Pos::new(2, 28));
                    e.reveal = None;
                });
            });
            s.spawn(move || show(&format!("{name}-2"), rich_desk(theme), size, 640.0, |_| {}));
        }
        s.spawn(move || {
            let mut paras = rich();
            paras.truncate(4);
            paras.remove(0);
            let texts = vec![
                ("A key without a door", Text::from(paras.clone())),
                ("Suna counts the cost", Text::default()),
                ("", Text::from(paras)),
            ];
            let mut d = desk(texts);
            d.prefs.editor.justify = true;
            show("chapter", d, size, 0.0, |h| {
                let text = h.state().texts[1];
                h.state_mut().editor.select(text, Pos::default()..Pos::default());
                h.state_mut().editor.reveal = None;
            });
        });
        s.spawn(move || {
            let mut d = rich_desk(ThemeKind::Light);
            d.layout = Layout::Notes;
            show("notes", d, vec2(380.0, 860.0), 0.0, |_| {});
        });
        s.spawn(move || {
            let mut d = rich_desk(ThemeKind::Light);
            (d.prefs.editor.serif, d.prefs.editor.indent) = (false, false);
            show("menu", d, size, 0.0, |h| {
                let pos = pos2(300.0, 300.0);
                h.hover_at(pos);
                for pressed in [true, false] {
                    let modifiers = Default::default();
                    h.event(Event::PointerButton {
                        pos,
                        button: PointerButton::Secondary,
                        pressed,
                        modifiers,
                    });
                }
                h.run_steps(4);
            });
        });
    });
}
