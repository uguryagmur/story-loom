use super::*;
use crate::{i18n, theme::install_fonts};
use eframe::egui::{Color32, FontId, RawInput, Stroke};

fn with_fonts<R>(mut of: impl FnMut(&Context) -> R) -> R {
    i18n::set(loom_core::Language::EnglishUs);
    let ctx = Context::default();
    install_fonts(&ctx);
    let mut out = None;
    for _ in 0..2 {
        ctx.run_ui(RawInput::default(), |ui| out = Some(of(ui.ctx()))).textures_delta.clear();
    }
    out.expect("a frame was drawn")
}
fn laid(ctx: &Context, job: LayoutJob) -> Arc<Galley> {
    ctx.fonts_mut(|f| f.layout_job(job))
}
fn simple(text: &str, width: f32) -> LayoutJob {
    LayoutJob::simple(text.into(), FontId::proportional(14.0), Color32::WHITE, width)
}
/// The letters of a row as one sees them, from left to right. A sign without width follows
/// its letter.
fn seen(row: &Row) -> String {
    let mut glyphs: Vec<_> = row.glyphs.iter().filter(|g| g.advance_width > 0.0).collect();
    glyphs.sort_by(|a, b| a.pos.x.total_cmp(&b.pos.x));
    glyphs.iter().map(|g| g.chr).collect::<String>().trim().to_owned()
}
fn line(text: &str, turned: bool) -> String {
    with_fonts(|ctx| {
        let galley = laid(ctx, simple(text, f32::INFINITY));
        let set = set(&galley, galley.rect, turned);
        // Nothing lies upon something else, and nothing is lost.
        assert!((set.rows[0].glyphs.len(), set.rect) == (galley.rows[0].glyphs.len(), galley.rect));
        seen(&set.rows[0].row)
    })
}

#[test]
fn words_come_in_the_order_of_reading() {
    for (text, turned, shown) in [
        ("كتب Ela نعم", true, "معن Ela بتك"),
        // The first letter decides in a window from left to right.
        ("كتب Ela نعم", false, "معن Ela بتك"),
        ("Ela كتب نعم 25", false, "Ela 25 معن بتك"),
        ("نعم (25 كتب).", true, ".(بتك 25) معن"),
        // Punctuation of an English sentence stays at its end.
        ("Where is it?", true, "Where is it?"),
        ("نعم: +5 −21", true, "−21 +5 :معن"),
    ] {
        // Brackets are turned round when they are painted, not in the text.
        let turn = |c| match c {
            '(' => ')',
            ')' => '(',
            c => c,
        };
        let real: String = line(text, turned).chars().map(turn).collect();
        assert_eq!(real, shown, "{text}");
    }
}

#[test]
fn parts_and_icons_follow_the_window() {
    assert_eq!(line("The Letter · 3 March", true), "3 March · The Letter");
    assert_eq!(line("The Letter · 3 March", false), "The Letter · 3 March");
    let save = format!("{} Save", icons::ARROW_RIGHT);
    assert_eq!(line(&save, true), format!("Save {}", icons::ARROW_RIGHT));
}

#[test]
fn lines_stand_at_the_right() {
    with_fonts(|ctx| {
        let text = "كان البحر هادئا في الميناء ولم يكن هناك أحد";
        let galley = laid(ctx, simple(text, 120.0));
        assert!(galley.rows.len() > 1);
        for turned in [true, false] {
            let set = set(&galley, galley.rect, turned);
            for (n, placed) in set.rows.iter().enumerate() {
                let row = &placed.row;
                let ink = row.visuals.mesh.calc_bounds().right() + placed.pos.x;
                assert!((ink - galley.rect.right()).abs() < 3.0, "{turned} {n} {ink}");
            }
            assert_eq!(set.job.text, text);
            assert_eq!(
                set.rows[0].row.glyphs.last().map(|g| g.chr),
                galley.rows[0].glyphs.last().map(|g| g.chr)
            );
        }
    });
}

#[test]
fn a_text_that_is_too_long_keeps_its_first_letters() {
    with_fonts(|ctx| {
        for (text, width) in [("المستكشفون", 40.0), ("المستكشفون", 60.0), ("الباب المستكشفون", 75.0)]
        {
            let mut job = simple(text, width);
            (job.wrap.max_rows, job.wrap.break_anywhere) = (1, true);
            let galley = laid(ctx, job);
            assert!(galley.elided);
            let whole = uncut(ctx, &galley);
            let set = set(&whole, galley.rect, true);
            let shown: String = seen(&set.rows[0].row).chars().rev().collect();
            let kept = shown.strip_suffix('…').unwrap_or_default().trim_end();
            assert!(kept.len() > 4 && text.starts_with(kept), "{width}: {shown}");
            assert!(whole.rect.width() <= width + 0.5);
        }
    });
}

#[test]
fn a_text_cut_off_at_an_empty_line_has_no_last_letter() {
    with_fonts(|ctx| {
        for sign in [None, Some('…')] {
            let mut job = simple("\nنعم", f32::INFINITY);
            (job.wrap.max_rows, job.wrap.overflow_character) = (1, sign);
            let galley = laid(ctx, job);
            assert!(galley.elided);
            assert_eq!(set(&galley, galley.rect, true).rows.len(), 1);
        }
    });
}

#[test]
fn lines_and_areas_go_with_their_words() {
    with_fonts(|ctx| {
        let font = FontId::proportional(14.0);
        let mut job = LayoutJob::default();
        let plain = TextFormat::simple(font.clone(), Color32::WHITE);
        let marked = TextFormat {
            background: Color32::RED,
            underline: Stroke::new(1.0, Color32::GREEN),
            ..plain.clone()
        };
        job.append("نعم ", 0.0, plain.clone());
        job.append("Ela", 0.0, marked);
        job.append(" كتب", 0.0, plain);
        let galley = laid(ctx, job);
        let set = set(&galley, galley.rect, true);
        let row = &set.rows[0].row;
        let of = |color| {
            let all = row.visuals.mesh.vertices.iter().filter(|v| v.color == color);
            all.fold(Rect::NOTHING, |r, v| r | Rect::from_pos(v.pos))
        };
        let name = row.glyphs.iter().filter(|g| "Ela".contains(g.chr));
        let name = name.fold(Rect::NOTHING, |r, g| r | g.logical_rect());
        for color in [Color32::RED, Color32::GREEN] {
            let band = of(color);
            assert!((band.left() - name.left()).abs() < 2.0 && (band.right() - name.right()).abs() < 2.0);
        }
    });
}

#[test]
fn a_text_is_set_once() {
    with_fonts(|ctx| {
        let galley = laid(ctx, simple("نعم Ela", f32::INFINITY));
        let mut letters = Letters::default();
        let mut set = || {
            let mut shape = TextShape::new(pos2(0.0, 0.0), galley.clone(), Color32::WHITE);
            letters.turn(ctx, &mut shape);
            letters.forget_unused();
            shape.galley
        };
        let first = set();
        assert!(Arc::ptr_eq(&first, &set()));
        letters.forget_unused();
        assert!(letters.made.is_empty(), "texts that are gone are not kept");
    });
}
