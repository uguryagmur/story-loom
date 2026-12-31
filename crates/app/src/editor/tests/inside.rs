//! Pictures of footnotes, tables, a screenplay and the marks of an editor.

use super::*;
use crate::theme::ThemeKind;
use loom_core::{Align, Comment, Edit, Format, Inner, Part, Remark, Screen, Table};

fn words(s: &str) -> Text {
    s.into()
}
/// A paragraph with a footnote behind every “^”.
pub fn noted(s: &str, notes: &[&str]) -> Para {
    let mut p = Para::default();
    for (i, part) in s.split('^').enumerate() {
        if i > 0 {
            p.push_note(Arc::new(words(notes[i - 1])), Format::default());
        }
        p.push(part, Format::default());
    }
    p
}
fn table(rows: &[&str], caption: &str, widths: &[u16]) -> Para {
    let rows = rows.iter().map(|r| r.split('|').map(words).collect()).collect();
    Para::table(Table { rows, header: true, widths: widths.to_vec() }, caption)
}

fn novel() -> Text {
    vec![
        noted(
            "The harbour had been empty since the salt tax.^ Nobody in the town spoke about it, and nobody forgot. Suna counted the boats that were left, as her mother had done^ every morning before school.",
            &["It was raised three times in one winter, last on the 4th of March 1911.", "See the letters in the tin box."],
        ),
        Para::plain("She wrote what she knew into the back of the logbook, in the small hand she kept for numbers."),
        table(
            &["Boat|Owner|Last seen", "Yakamoz|Halil the elder|At the breakwater, the night the lamp went out", "Seher|Nobody, says Halil|Tuesday"],
            "What the logbook says",
            &[1, 2, 3],
        ),
        noted("Three names, and one of them was a lie.^ She closed the book and went out into the wind.", &["Or a mistake."]),
        Para::plain("Behind her the door did not close."),
    ]
    .into()
}

fn arabic() -> Text {
    vec![
        noted(
            "كان الميناء فارغًا منذ ضريبة الملح.^ لم يتحدث أحد في البلدة عنها.",
            &["رُفعت ثلاث مرات في شتاء واحد."],
        ),
        table(
            &["القارب|المالك|آخر مرة", "ياقوت|خليل الأكبر|عند حاجز الأمواج", "سحر|لا أحد|الثلاثاء"],
            "ما يقوله الدفتر",
            &[1, 2, 3],
        ),
        Para::plain("أغلقت الكتاب وخرجت إلى الريح."),
    ]
    .into()
}

pub fn play() -> Text {
    let p = |s, t: &str| Para::of(ParaKind::Screen(s), t);
    vec![
        p(Screen::Scene, "Ext. Harbour - night"),
        p(Screen::Action, "Wind. SUNA (30) stands at the end of the pier with a lamp that does not burn."),
        p(Screen::Character, "Suna"),
        p(Screen::Parenthetical, "(to herself)"),
        p(Screen::Dialogue, "Three boats. There were always four, and my mother never miscounted."),
        p(Screen::Character, "Halil"),
        p(Screen::Dialogue, "You are early."),
        p(Screen::Action, "She does not turn round."),
        p(Screen::Transition, "Cut to:"),
        p(Screen::Scene, "Int. Lighthouse - continuous"),
    ]
    .into()
}

fn edited() -> (Text, Vec<(CommentId, Comment)>) {
    let mut t = words(
        "The harbour had been quite empty since the salt tax. Nobody spoke about it.\nSuna counted the boats that were left.",
    );
    let mut all = vec![];
    let mut mark = |from: &str, para: usize, text: &str, change: Option<Edit>| {
        let id = CommentId(all.len() as u64 + 900);
        let at = t.para(para).text.find(from).unwrap();
        t.format(Pos::new(para, at)..Pos::new(para, at + from.len()), |f| f.comment = Some(id));
        let from = Some(Remark { author: "Deniz Aksoy".into(), change });
        all.push((
            id,
            Comment { text: text.into(), created: "2027-01-31T18:20".into(), from, ..Comment::default() },
        ));
    };
    mark("quite ", 0, "", Some(Edit::Inserted));
    mark("tax", 0, "", Some(Edit::Deleted(" of 1911".into())));
    mark("spoke", 0, "Stronger.", Some(Edit::Replaced("talked".into())));
    mark("counted", 1, "Is this the right verb?", None);
    let _ = Align::Auto;
    (t, all)
}

fn at(theme: ThemeKind, text: Text) -> Desk {
    let mut d = desk(vec![("The harbour", text)]);
    d.prefs.theme = theme;
    d
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_inside() {
    let size = vec2(900.0, 760.0);
    let small = vec2(560.0, 500.0);
    let open = |h: &mut Harness<Desk>, part, para| {
        let TextRef::Scene(id) = h.state().texts[0] else { return };
        let end = Pos::new(0, 3);
        h.state_mut().editor.select(TextRef::Inner(id, Inner { para, part }), end..end);
        h.run_steps(3);
    };
    std::thread::scope(|s| {
        for (theme, name) in
            [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
        {
            s.spawn(move || {
                show(&format!("note-{name}"), at(theme, novel()), size, 0.0, |h| open(h, Part::Note(1), 0))
            });
            s.spawn(move || {
                show(&format!("table-{name}"), at(theme, novel()), size, 0.0, |h| {
                    open(h, Part::Cell(1, 2), 2)
                })
            });
            s.spawn(move || show(&format!("play-{name}"), at(theme, play()), size, 0.0, |_| {}));
            s.spawn(move || {
                let (text, comments) = edited();
                let mut d = at(theme, text);
                d.session.book.comments.extend(comments);
                show(&format!("edits-{name}"), d, size, 0.0, |_| {});
            });
        }
        s.spawn(move || {
            show("table-small", at(ThemeKind::Light, novel()), small, 120.0, |h| open(h, Part::Cell(1, 0), 2))
        });
        s.spawn(move || {
            let mut d = at(ThemeKind::Light, arabic());
            d.session.book.language = Language::Arabic;
            show("arabic", d, size, 0.0, |h| open(h, Part::Cell(1, 1), 1));
        });
    });
}
