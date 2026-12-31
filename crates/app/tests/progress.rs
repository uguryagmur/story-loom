//! The progress screen, used like the author does.

use eframe::egui::{Event, Role, Vec2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, Day, Language, NodeKind, Status};
use storyloom::{app::App, clock, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind};

type Ui = Harness<'static, Option<App>>;

fn open_at(book: Book, size: Vec2, theme: ThemeKind) -> Ui {
    clock::fix("2027-03-04T09:30");
    let mut session = Some(Session::new(book, None, None));
    session.as_mut().unwrap().nav.view = View::Progress;
    let prefs = Prefs { theme, ..Prefs::default() };
    let mut h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(1.5)
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            move |ui, app: &mut Option<App>| {
                app.get_or_insert_with(|| App::new(ui.ctx(), prefs.clone(), session.take())).ui(ui);
            },
            None,
        );
    h.run_steps(5);
    h
}
fn open(book: Book) -> Ui {
    open_at(book, vec2(1280.0, 1500.0), ThemeKind::Light)
}
fn session(h: &mut Ui) -> &mut Session {
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap()
}
fn due(h: &mut Ui) -> Option<String> {
    let b = &session(h).book;
    b.volume(b.first()).deadline.clone()
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(12);
}
fn deadline(h: &mut Ui) {
    h.get_by_role_and_label(Role::Button, "Deadline").click();
    h.run_steps(12);
}
fn shows(h: &Ui, label: &str) -> bool {
    h.query_by_label(label).is_some()
}

/// A book in the middle of being written.
fn rich() -> Book {
    let mut b = sample::book();
    let chapters = ["Fog", "The Lamp Room", "Salt", "What the Captain Knew", "Ebb", "The Second Key", "Kış"];
    for (i, title) in chapters.into_iter().enumerate() {
        let c = b.add_node(b.first(), 99, NodeKind::Chapter, title).unwrap();
        for s in 0..2 + i % 3 {
            let id = b.add_node(c, 99, NodeKind::Scene, "").unwrap();
            let n = b.node_mut(id);
            n.text =
                "Every eleventh wave was the big one. ".repeat(90 + (i * 53 + s * 31) % 140).as_str().into();
            n.status = Status::ALL[(i + s) % 5];
        }
    }
    for (i, id) in b.scenes().into_iter().enumerate().skip(8) {
        b.node_mut(id).pov = b.sheets.keys().nth(i % 4).copied().filter(|_| i % 5 != 0);
        b.node_mut(id).plotlines = b.plotlines.keys().copied().skip(i % 3).take(2).collect();
    }
    let mut day: jiff::civil::Date = "2027-03-04".parse().unwrap();
    for i in 0..300_i64 {
        let n = i * 7919 % 1000;
        if i < 6 || n > 330 {
            let added = if i == 0 { 320 } else { 120 + n as u32 * 7 / 10 };
            let day = Day { net: i64::from(added) - n / 9, added, minutes: added / 9 };
            b.days.insert(date(i), day);
        }
        day = day.yesterday().unwrap();
    }
    fn date(back: i64) -> String {
        let today: jiff::civil::Date = "2027-03-04".parse().unwrap();
        (today - jiff::ToSpan::days(back)).to_string()
    }
    b.volume_mut(b.first()).deadline = Some("2027-09-30".into());
    b
}

#[test]
fn goals_are_set_and_undone() {
    let mut b = Book::new("Yeni", "", Language::Turkish);
    b.uid = "new".into();
    let mut h = open(b);
    assert!(shows(&h, "No goal yet"));
    for (field, words) in
        [("Words for the book", "80000"), ("Words per day", "400"), ("Words per session", "250")]
    {
        h.get_by_role_and_label(Role::TextInput, field).click();
        h.run_steps(3);
        h.event(Event::Text(words.into()));
        h.run_steps(3);
    }
    deadline(&mut h);
    click(&mut h, "Next month");
    click(&mut h, "30 April 2027");
    let book = &session(&mut h).book;
    let (words, goals) = (book.node(book.first()).word_goal, &book.goals);
    assert_eq!((words, goals.daily_words, goals.session_words), (Some(80_000), Some(400), Some(250)));
    assert_eq!(due(&mut h).as_deref(), Some("2027-04-30"));
    assert!(shows(&h, "80,000 words to go. 1,380 words a day get you there by 30 April 2027."));
    deadline(&mut h);
    click(&mut h, "No deadline");
    assert_eq!(due(&mut h), None);
    let s = session(&mut h);
    s.history.undo(&mut s.book, None).unwrap();
    assert_eq!(s.book.volume(s.book.first()).deadline.as_deref(), Some("2027-04-30"));
}

#[test]
fn a_day_in_the_past_cannot_be_chosen() {
    let mut h = open(Book::new("", "", Language::Turkish));
    deadline(&mut h);
    click(&mut h, "3 March 2027");
    assert_eq!(due(&mut h), None);
    click(&mut h, "4 March 2027");
    assert_eq!(due(&mut h).as_deref(), Some("2027-03-04"));
}

#[test]
fn the_numbers_of_the_book() {
    let mut b = Book::new("Sayılar", "", Language::Turkish);
    let scene = b.scenes()[0];
    b.node_mut(scene).text = "bir iki üç dört beş".into();
    b.node_mut(b.first()).word_goal = Some(10);
    b.goals.daily_words = Some(4);
    b.days.insert("2027-03-03".into(), Day { net: 2, added: 2, minutes: 50 });
    b.days.insert("2027-03-04".into(), Day { net: 3, added: 7, minutes: 20 });
    let mut h = open(b);
    for label in
        ["50 % of the goal", "5 of 10 words", "of 4 words", "2 days", "1 h 10 min", "20 min of it today"]
    {
        assert!(shows(&h, label), "{label}");
    }
    assert!(shows(&h, "Idea: 1, 100 %"));
    // The last column is today.
    let chart = h.get_by_label("Words of the last weeks").rect();
    h.hover_at(chart.right_center() - vec2(60.0, 0.0));
    h.run_steps(40);
    assert!(shows(&h, "7 written, 4 taken out"));
    let s = session(&mut h);
    s.book.node_mut(scene).text = "bir iki üç dört beş altı yedi sekiz dokuz on".into();
    s.revision += 1;
    h.run_steps(3);
    assert!(shows(&h, "You have reached your goal. What a moment!"));
}

#[test]
fn a_wide_window_keeps_the_page_in_the_middle() {
    let h = open_at(rich(), vec2(2400.0, 1500.0), ThemeKind::Light);
    let chart = h.get_by_label("Calendar of writing days").rect();
    let middle = f32::midpoint(76.0, 2400.0);
    assert!((chart.center().x - middle).abs() < 2.0 && chart.width() < 1080.0, "{chart:?}");
}

#[test]
fn a_chapter_opens_from_its_column() {
    let mut h = open(rich());
    let b = &session(&mut h).book;
    let chapters = b.children(b.first()).to_vec();
    let charts = h.get_all_by_role_and_label(Role::Image, "Words per chapter").next().unwrap();
    let rect = charts.rect();
    charts.click();
    h.run_steps(5);
    assert!(rect.width() > 500.0);
    let nav = &session(&mut h).nav;
    assert_eq!((nav.view, nav.node), (View::Write, Some(chapters[5])));
}

#[test]
fn empty_and_strange_books_are_shown() {
    open(Book::default());
    let mut b = sample::book();
    b.volume_mut(b.first()).deadline = Some("30 Haziran".into());
    b.node_mut(b.first()).word_goal = Some(1);
    let first = b.children(b.first())[0];
    b.node_mut(first).title = "Çok uzun bir bölüm başlığı ".repeat(20);
    for i in 0..150 {
        let c = b.add_node(b.first(), 99, NodeKind::Chapter, "").unwrap();
        let s = b.add_node(c, 0, NodeKind::Scene, "").unwrap();
        b.node_mut(s).text = "a ".repeat(i).as_str().into();
    }
    let h = open_at(b, vec2(820.0, 560.0), ThemeKind::Dark);
    assert!(shows(&h, "You have reached your goal. What a moment!"));
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let shoot = |h: &mut Ui, name: &str| {
        h.run_steps(40);
        h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
    };
    for (theme, suffix) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        let mut h = open_at(rich(), vec2(1280.0, 1560.0), theme);
        shoot(&mut h, &format!("progress-rich-{suffix}"));
    }
    let mut h = open_at(rich(), vec2(820.0, 1900.0), ThemeKind::Light);
    let chart = h.get_by_label("Words of the last weeks").rect();
    h.hover_at(chart.center());
    shoot(&mut h, "progress-small");
    let mut h = open_at(Book::new("Yeni", "", Language::Turkish), vec2(1280.0, 800.0), ThemeKind::Light);
    deadline(&mut h);
    shoot(&mut h, "progress-new");
}
