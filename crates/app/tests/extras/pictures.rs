//! `cargo test -p storyloom --test extras pictures -- --ignored` writes
//! target/shots/extras-*.png.

use super::*;

fn novel() -> (Book, NodeId) {
    let mut b = Book::new("The Salt Road", "Ela Aydın", Language::EnglishUk);
    let id = b.scenes()[0];
    b.node_mut(b.parent(id).unwrap()).title = "The harbour".into();
    b.node_mut(id).title = "Three boats".into();
    b.node_mut(id).text = vec![
        noted(
            "The harbour had been empty since the salt tax.^ Nobody in the town spoke about it, and nobody forgot. Suna counted the boats that were left, as her mother had done^ every morning before school.",
            &["It was raised three times in one winter, last on the 4th of March 1911.", "See the letters in the tin box."],
        ),
        Para::plain("She wrote what she knew into the back of the logbook, in the small hand she kept for numbers."),
        table(
            &["Boat|Owner|Last seen", "Yakamoz|Halil the elder|At the breakwater, the night the lamp went out", "Seher|Nobody, says Halil|Tuesday"],
            "What the logbook says",
        ),
        noted("Three names, and one of them was a lie.^ She closed the book and went out into the wind.", &["Or a mistake."]),
        Para::plain("Behind her the door did not close."),
    ]
    .into();
    (b, id)
}
fn script() -> (Book, NodeId) {
    let (mut b, id) = novel();
    b.node_mut(id).text = vec![
        play(Screen::Scene, "Ext. Harbour - night"),
        play(Screen::Action, "Wind. SUNA (30) stands at the end of the pier with a lamp that does not burn."),
        play(Screen::Character, "Suna"),
        play(Screen::Parenthetical, "(to herself)"),
        play(Screen::Dialogue, "Three boats. There were always four, and my mother never miscounted."),
        play(Screen::Character, "Halil"),
        play(Screen::Dialogue, "You are early."),
        play(Screen::Character, "S"),
    ]
    .into();
    (b, id)
}
fn remarks() -> (Book, NodeId) {
    let (mut b, id) = novel();
    let at = TextRef::Scene(id);
    mark(&mut b, at, "in the town ", "", Some(Edit::Inserted));
    mark(&mut b, at, "forgot", "", Some(Edit::Deleted(" anything".into())));
    mark(&mut b, at, "counted", "Stronger, I think.", Some(Edit::Replaced("looked at".into())));
    mark(&mut b, at, "small hand", "Do we know this from chapter one?", None);
    (b, id)
}
fn arabic() -> (Book, NodeId) {
    let mut b = Book::new("طريق الملح", "", Language::Arabic);
    let id = b.scenes()[0];
    b.node_mut(id).title = "الميناء".into();
    b.node_mut(id).text = vec![
        noted(
            "كان الميناء فارغًا منذ ضريبة الملح.^ لم يتحدث أحد في البلدة عنها.",
            &["رُفعت ثلاث مرات في شتاء واحد."],
        ),
        table(
            &["القارب|المالك|آخر مرة", "ياقوت|خليل الأكبر|عند حاجز الأمواج", "سحر|لا أحد|الثلاثاء"],
            "ما يقوله الدفتر",
        ),
        Para::plain("أغلقت الكتاب وخرجت إلى الريح."),
    ]
    .into();
    (b, id)
}

fn picture(
    name: &str,
    (book, _): (Book, NodeId),
    size: Vec2,
    theme: ThemeKind,
    prepare: impl FnOnce(&mut Ui),
) {
    clock::fix("2027-02-01T10:00");
    let mut first = Some(Session::new(book, None, None));
    let mut h: Ui = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(1.5)
        .with_step_dt(1.0 / 60.0)
        .wgpu()
        .build_ui_state(
            move |ui, app: &mut Option<App>| {
                if let Some(session) = first.take() {
                    let prefs = Prefs { theme, ..Prefs::default() };
                    *app = Some(App::new(ui.ctx(), prefs, Some(session)));
                }
                app.as_mut().unwrap().ui(ui);
            },
            None,
        );
    h.run_steps(8);
    prepare(&mut h);
    h.run_steps(20);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    h.render().unwrap().save(dir.join(format!("extras-{name}.png"))).unwrap();
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let wide = vec2(1280.0, 800.0);
    let small = vec2(820.0, 560.0);
    let inner = |id, para, part| TextRef::Inner(id, Inner { para, part });
    std::thread::scope(|s| {
        for (theme, t) in
            [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
        {
            s.spawn(move || {
                let b = novel();
                let at = inner(b.1, 0, Part::Note(1));
                picture(&format!("note-{t}"), b, wide, theme, |h| select(h, at, p(0, 31)..p(0, 31)));
            });
            s.spawn(move || {
                let b = novel();
                let at = inner(b.1, 2, Part::Cell(1, 2));
                picture(&format!("table-small-{t}"), b, small, theme, |h| {
                    select(h, at, p(0, 3)..p(0, 3));
                    if theme == ThemeKind::Light {
                        click(h, "Change the table");
                    }
                });
            });
            s.spawn(move || {
                let b = script();
                let at = TextRef::Scene(b.1);
                picture(&format!("play-{t}"), b, wide, theme, |h| select(h, at, p(7, 1)..p(7, 1)));
            });
            s.spawn(move || {
                let b = remarks();
                let at = TextRef::Scene(b.1);
                picture(&format!("remarks-{t}"), b, wide, theme, |h| select(h, at, p(0, 62)..p(0, 62)));
            });
        }
        for (theme, t) in [(ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")] {
            s.spawn(move || {
                // The sentence is at the bottom of the window: the card goes above it.
                let b = novel();
                let (at, note) = (TextRef::Scene(b.1), inner(b.1, 3, Part::Note(0)));
                picture(&format!("note-small-{t}"), b, small, theme, |h| {
                    select(h, at, p(3, 5)..p(3, 5));
                    select(h, note, p(0, 0)..p(0, 13));
                });
            });
            s.spawn(move || {
                let b = remarks();
                let at = TextRef::Scene(b.1);
                picture(&format!("remarks-small-{t}"), b, small, theme, |h| {
                    select(h, at, p(1, 0)..p(1, 0));
                    let sign = h.get_by_label("Footnote 1").rect();
                    h.hover_at(sign.center() + vec2(120.0, 8.0));
                    h.run_steps(60);
                });
            });
        }
        s.spawn(move || {
            let b = novel();
            let at = TextRef::Scene(b.1);
            picture("selection", b, wide, ThemeKind::Light, |h| select(h, at, p(0, 60)..p(2, 8)));
        });
        s.spawn(move || {
            let b = arabic();
            let at = inner(b.1, 1, Part::Cell(1, 1));
            picture("arabic", b, wide, ThemeKind::Light, |h| select(h, at, p(0, 0)..p(0, 0)));
        });
        s.spawn(move || {
            let b = novel();
            let at = TextRef::Scene(b.1);
            picture("size", b, vec2(1700.0, 800.0), ThemeKind::Light, |h| {
                select(h, at, p(1, 0)..p(1, 0));
                click(h, "Table");
                let square = h.get_by_label("Table: 3 × 4").rect().center();
                h.hover_at(square);
            });
        });
        s.spawn(move || {
            let b = script();
            let at = TextRef::Scene(b.1);
            picture("styles-small", b, small, ThemeKind::Dark, |h| {
                select(h, at, p(4, 0)..p(4, 0));
                click(h, "Paragraph style");
            });
        });
        s.spawn(move || {
            let b = novel();
            let at = inner(b.1, 0, Part::Note(0));
            picture("focus", b, small, ThemeKind::Parchment, |h| {
                h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav.focus = true;
                select(h, at, p(0, 2)..p(0, 2));
            });
        });
    });
}
