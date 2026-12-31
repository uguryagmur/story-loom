//! The publish screen, used like the author does.

use eframe::egui::{Event, Key, Modifiers, Role, Vec2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, Comment, Language, NodeKind, Pos, Status, TextRef};
use std::{
    cell::RefCell,
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};
use storyloom::{
    clock,
    cx::{Command, Cx},
    prefs::Prefs,
    sample,
    session::Session,
    theme::{Theme, ThemeKind, install_fonts},
    views::publish::{PublishView, System},
};

struct Screen {
    session: Session,
    view: PublishView,
    commands: Vec<Command>,
}

type Ui = Harness<'static, Screen>;

fn open_with(book: Book, system: System, size: Vec2, theme: ThemeKind) -> Ui {
    clock::fix("2027-03-14T09:30");
    let mut ready = false;
    let theme = Theme::of(theme);
    let mut view = PublishView::default();
    view.system = system;
    let screen = Screen { session: Session::new(book, None, None), view, commands: vec![] };
    let harness = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).with_pixels_per_point(1.5);
    let mut h = harness.wgpu().build_ui_state(
        move |ui, s: &mut Screen| {
            if !std::mem::replace(&mut ready, true) {
                install_fonts(ui.ctx());
                theme.apply(ui.ctx());
                return;
            }
            let session = &mut s.session;
            let mut cx = Cx {
                book: &mut session.book,
                history: &mut session.history,
                revision: &mut session.revision,
                counts: &mut session.counts,
                images: &mut session.images,
                speller: &session.speller,
                prefs: &mut Prefs::default(),
                theme,
                nav: &mut session.nav,
                commands: &mut s.commands,
            };
            s.view.ui(ui, &mut cx);
        },
        screen,
    );
    h.run_steps(4);
    h
}
/// Without files: every question is answered with "cancel".
fn silent() -> System {
    System {
        save: Box::new(|_, _, _| None),
        open_picture: Box::new(|| None),
        show_in_folder: Box::new(|_| {}),
    }
}
const WIDE: Vec2 = vec2(1204.0, 752.0);
const SMALL: Vec2 = vec2(744.0, 512.0);

fn open(book: Book) -> Ui {
    open_with(book, silent(), WIDE, ThemeKind::Light)
}
fn book(h: &Ui) -> &Book {
    &h.state().session.book
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run_steps(3);
    h.get_by_label(label).click();
    h.run_steps(12);
}
/// A card, an option or a tab.
fn pick(h: &mut Ui, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).scroll_to_me();
    h.run_steps(3);
    h.get_by_role_and_label(role, label).click();
    h.run_steps(12);
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(3);
}
/// Runs until the label is there; the work happens on another thread.
fn wait_for(h: &mut Ui, label: &str) {
    let start = Instant::now();
    while h.query_by_label_contains(label).is_none() {
        assert!(start.elapsed() < Duration::from_secs(20), "“{label}” never came");
        std::thread::sleep(Duration::from_millis(5));
        h.run_steps(1);
    }
    h.run_steps(4);
}
fn shot(h: &mut Ui, name: &str) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
}

/// `cargo test -p storyloom --test publish -- --ignored` writes target/shots/publish-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let dir = tempfile::tempdir().unwrap();
    for (theme, suffix) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        let path = dir.path().join("The Salt Road.pdf");
        let system = System { save: Box::new(move |_, _, _| Some(path.clone())), ..silent() };
        let mut h = open_with(sample::book(), system, WIDE, theme);
        shot(&mut h, &format!("publish-1-word-{suffix}"));
        pick(&mut h, Role::RadioButton, "Print book (PDF)");
        shot(&mut h, &format!("publish-2-pdf-{suffix}"));
        for design in ["Modern", "Romantic"] {
            pick(&mut h, Role::RadioButton, design);
            shot(&mut h, &format!("publish-2-{design}-{suffix}"));
        }
        click(&mut h, "The first pages of your book");
        shot(&mut h, &format!("publish-2-large-{suffix}"));
        h.key_press(eframe::egui::Key::Escape);
        h.run_steps(8);
        for format in ["Word document for reading", "E-book (EPUB)", "Print book (PDF)"] {
            pick(&mut h, Role::RadioButton, format);
            shot(&mut h, &format!("publish-2-{}-{suffix}", &format[..4]));
        }
        click(&mut h, "Save PDF…");
        wait_for(&mut h, "Show in folder");
        pick(&mut h, Role::Tab, "Pages around the story");
        click(&mut h, "Copyright");
        click(&mut h, "Write the usual text");
        shot(&mut h, &format!("publish-3-saved-{suffix}"));
        let mut h = open_with(sample::book(), silent(), SMALL, theme);
        pick(&mut h, Role::RadioButton, "Print book (PDF)");
        shot(&mut h, &format!("publish-4-small-{suffix}"));
        pick(&mut h, Role::Tab, "Book details");
        shot(&mut h, &format!("publish-5-small-details-{suffix}"));

        let mut h = open_with(sample::series(), silent(), WIDE, theme);
        shot(&mut h, &format!("publish-7-series-{suffix}"));
        click(&mut h, "Book: The Salt Road");
        shot(&mut h, &format!("publish-8-picker-{suffix}"));
        let mut h = open_with(sample::series(), silent(), SMALL, theme);
        shot(&mut h, &format!("publish-9-series-small-{suffix}"));

        let file = dir.path().join("kapak.png");
        std::fs::write(&file, picture(400, 640)).unwrap();
        let system = System {
            save: Box::new(|_, _, _| Some("/gone/Kitap.epub".into())),
            open_picture: Box::new(move || Some(file.clone())),
            ..silent()
        };
        let mut h = open_with(sample::book(), system, WIDE, theme);
        pick(&mut h, Role::RadioButton, "E-book (EPUB)");
        click(&mut h, "Add cover…");
        wait_for(&mut h, "400 × 640 pixels");
        click(&mut h, "Save e-book…");
        wait_for(&mut h, "The file was not saved");
        click(&mut h, "3 scenes are empty");
        shot(&mut h, &format!("publish-6-failed-{suffix}"));
    }
}

/// Saves to this path and remembers what was asked and shown.
fn saving(path: PathBuf) -> (System, Rc<RefCell<Vec<String>>>) {
    let log: Rc<RefCell<Vec<String>>> = Rc::default();
    let (asked, shown) = (log.clone(), log.clone());
    let system = System {
        save: Box::new(move |_, name, _| {
            asked.borrow_mut().push(name.into());
            Some(path.clone())
        }),
        show_in_folder: Box::new(move |path| shown.borrow_mut().push(path.display().to_string())),
        ..silent()
    };
    (system, log)
}

#[test]
fn a_print_book_with_the_chosen_page_and_theme() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Kış.pdf");
    let mut b = sample::book();
    b.volume_mut(b.first()).info.title = "Kış: Işık/Gölge?".into();
    let (system, log) = saving(path.clone());
    let mut h = open_with(b, system, WIDE, ThemeKind::Light);
    pick(&mut h, Role::RadioButton, "Print book (PDF)");
    pick(&mut h, Role::RadioButton, "Romantic");
    pick(&mut h, Role::RadioButton, "Large");
    pick(&mut h, Role::Button, "Page size");
    click(&mut h, "5 × 8 in");
    click(&mut h, "Save PDF…");
    wait_for(&mut h, "Show in folder");
    let pdf = std::fs::read(&path).unwrap();
    assert!(pdf.windows(9).any(|w| w == b"0 360 576"), "5 × 8 inches");
    h.get_by_label_contains("Kış.pdf · ");
    click(&mut h, "Show in folder");
    assert_eq!(*log.borrow(), ["Kış - Işık-Gölge.pdf", path.to_str().unwrap()]);
    assert_eq!(h.state().session.revision, 0, "exporting changes nothing in the book");
}

#[test]
fn the_first_pages_are_turned_and_enlarged() {
    let mut h = open(sample::book());
    for format in ["Word manuscript for agents and editors", "Word document for reading", "E-book (EPUB)"] {
        pick(&mut h, Role::RadioButton, format);
        h.get_by_label("The first pages of your book");
    }
    pick(&mut h, Role::RadioButton, "Print book (PDF)");
    let shown = |h: &Ui| h.query_all_by_label("The first pages of your book").count();
    let right = h.get_by_label("The first pages of your book").rect().right();
    pick(&mut h, Role::Button, "Page size");
    click(&mut h, "5 × 8 in");
    assert_eq!(h.get_by_label("The first pages of your book").rect().right(), right);
    click(&mut h, "Earlier pages");
    click(&mut h, "Later pages");
    click(&mut h, "The first pages of your book");
    assert_eq!(shown(&h), 2, "a large window with the same pages");
    h.key_press(eframe::egui::Key::Escape);
    h.run_steps(8);
    assert_eq!(shown(&h), 1);
    pick(&mut h, Role::RadioButton, "Plain text");
    assert_eq!(shown(&h), 0);
}

#[test]
fn unusual_books_have_pages_too() {
    let mut b = sample::book();
    let ids = b.scenes();
    b.node_mut(ids[0]).text = "Uzunbirkelimeışığında".repeat(4000).as_str().into();
    b.node_mut(ids[1]).text = "Çok uzun bir paragraf. ".repeat(20_000).as_str().into();
    let chapter = b.parent(ids[0]).unwrap();
    b.node_mut(chapter).title = "Çok uzun bir bölüm başlığı ".repeat(30);
    b.volume_mut(b.first()).info.author = String::new();
    let mut h = open(b);
    for format in ["Word manuscript for agents and editors", "E-book (EPUB)", "Print book (PDF)"] {
        pick(&mut h, Role::RadioButton, format);
        h.get_by_label("The first pages of your book");
    }
    for theme in ["Modern", "Romantic"] {
        pick(&mut h, Role::RadioButton, theme);
        pick(&mut h, Role::RadioButton, "Large print");
    }
}

/// Chooses a book with the picker.
fn choose(h: &mut Ui, now: &str, book: &str) {
    click(h, &format!("Book: {now}"));
    pick(h, Role::MenuItem, book);
}

#[test]
fn every_book_of_a_series_is_published_by_itself() {
    assert!(open(sample::book()).query_by_label_contains("Book: ").is_none(), "one book, no picker");
    for size in [WIDE, SMALL] {
        let dir = tempfile::tempdir().unwrap();
        let (system, log) = saving(dir.path().join("Kitap"));
        let mut h = open_with(sample::series(), system, size, ThemeKind::Light);
        pick(&mut h, Role::RadioButton, "Plain text");
        click(&mut h, "Save text…");
        wait_for(&mut h, "Show in folder");
        choose(&mut h, "The Salt Road", "The Last Lamp");
        assert!(h.query_by_label("Show in folder").is_none(), "that was another book");
        click(&mut h, "Save text…");
        wait_for(&mut h, "Show in folder");
        assert_eq!(*log.borrow(), ["The Salt Road.txt", "The Last Lamp.txt"]);
        if size == SMALL {
            pick(&mut h, Role::Tab, "Book details");
        }
        h.get_by_role_and_label(Role::TextInput, "Subtitle").click();
        h.run_steps(3);
        write(&mut h, "Işık");
        let b = book(&h);
        let subtitles = |b: &Book| b.volumes().iter().map(|v| b.volume(*v).info.subtitle.clone()).collect();
        let now: Vec<String> = subtitles(b);
        assert!(now[2].contains("Işık") && !now[0].contains("Işık") && !now[1].contains("Işık"), "{now:?}");
        let s = &mut h.state_mut().session;
        s.history.undo(&mut s.book, None);
        let before: Vec<String> = subtitles(&s.book);
        assert!(!before[2].contains("Işık"));
    }
}

#[test]
fn a_cover_goes_to_the_book_it_was_chosen_for() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kapak.png");
    std::fs::write(&path, picture(1000, 1600)).unwrap();
    let system = System { open_picture: Box::new(move || Some(path.clone())), ..silent() };
    let mut h = open_with(sample::series(), system, WIDE, ThemeKind::Light);
    h.get_by_label("Add cover…").click();
    h.run_steps(1);
    let two = book(&h).volumes()[1];
    h.state_mut().session.nav.node = Some(two); // before the picture is there
    let before = sample::series().assets.len();
    let start = Instant::now();
    while book(&h).assets.len() == before {
        assert!(start.elapsed() < Duration::from_secs(20));
        h.run_steps(1);
    }
    let b = book(&h);
    let covers: Vec<bool> = b.volumes().iter().map(|v| b.volume(*v).info.cover.is_some()).collect();
    assert_eq!(covers, [true, false, false]);
}

#[test]
fn every_format_is_saved() {
    for (card, button, ending) in [
        ("Word manuscript for agents and editors", "Save Word document…", "docx"),
        ("Word document for reading", "Save Word document…", "docx"),
        ("E-book (EPUB)", "Save e-book…", "epub"),
        ("Markdown", "Save Markdown…", "md"),
        ("Plain text", "Save text…", "txt"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        // Without an ending, as some systems return it.
        let (system, log) = saving(dir.path().join("Kitap"));
        let mut h = open_with(sample::book(), system, SMALL, ThemeKind::Dark);
        pick(&mut h, Role::RadioButton, card);
        click(&mut h, button);
        wait_for(&mut h, "Show in folder");
        assert!(dir.path().join(format!("Kitap.{ending}")).exists());
        assert!(log.borrow()[0].ends_with(ending));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}

#[test]
fn a_file_that_cannot_be_written_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let (system, _) = saving(dir.path().join("gone/Kitap.docx"));
    let mut h = open_with(sample::book(), system, WIDE, ThemeKind::Light);
    click(&mut h, "Save Word document…");
    wait_for(&mut h, "The file was not saved");
    h.get_by_label_contains("The folder does not exist any more.");
    assert!(h.query_by_label("Show in folder").is_none());
    pick(&mut h, Role::RadioButton, "Plain text");
    assert!(h.query_by_label("The file was not saved").is_none());

    let mut h = open(sample::book());
    click(&mut h, "Save Word document…");
    assert!(h.query_by_label("Making your book…").is_none(), "she pressed Cancel");
}

#[test]
fn the_checklist_leads_to_the_place() {
    let mut b = sample::book();
    b.volume_mut(b.first()).info.author.clear();
    let (first, scenes) = (b.children(b.first())[0], b.scenes());
    for id in &scenes {
        b.node_mut(*id).status = Status::Done;
    }
    b.node_mut(scenes[7]).text = "Kapı açıldı.".into();
    b.node_mut(first).exclude = true;
    let comment = b.new_id();
    b.comments.insert(comment, Comment::default());
    b.volume_mut(b.first()).matter.dedication = "Işıl'a".into();
    b.volume_mut(b.first())
        .matter
        .dedication
        .format(Pos::new(0, 0)..Pos::new(0, 4), |f| f.comment = Some(comment));
    for size in [WIDE, SMALL] {
        let mut h = open_with(b.clone(), silent(), size, ThemeKind::Light);
        assert!(h.query_by_label_contains("cover").is_none_or(|_| size == WIDE));
        click(&mut h, "2 scenes are empty");
        click(&mut h, "Low tide");
        assert_eq!(std::mem::take(&mut h.state_mut().commands), [Command::Write(scenes[6])]);
        click(&mut h, "2 scenes are left out");
        assert_eq!(std::mem::take(&mut h.state_mut().commands), [Command::Write(first)]);
        assert!(h.query_by_label_contains("not marked “Done”").is_none());

        click(&mut h, "1 open comment will be visible in the document");
        assert!(h.query_by_label("“For …”, on a page of its own.").is_some());
        if size == SMALL {
            pick(&mut h, Role::Tab, "Export");
        }
        click(&mut h, "The author’s name is missing");
        write(&mut h, "Işıl Şen");
        assert_eq!(book(&h).volume(book(&h).first()).info.author, "Işıl Şen");
        if size == SMALL {
            pick(&mut h, Role::Tab, "Export");
        }
        assert!(h.query_by_label("The author’s name is missing").is_none());
        pick(&mut h, Role::RadioButton, "E-book (EPUB)");
        click(&mut h, "The e-book has no cover");
        h.get_by_label("Add cover…");
    }
}

#[test]
fn an_empty_book_has_nothing_to_export() {
    let mut h = open(Book::new("", "", Language::Turkish));
    h.get_by_label("There is no text to export yet.");
    h.get_by_label("The book has no title");
    pick(&mut h, Role::RadioButton, "Print book (PDF)");
    click(&mut h, "Save PDF…");
    assert!(h.query_by_label("Making your book…").is_none());
    open(Book::default()).get_by_label("There is no text to export yet.");
}

#[test]
fn pages_around_the_story() {
    let mut b = sample::book();
    b.language = Language::Turkish;
    let mut h = open(b);
    pick(&mut h, Role::Tab, "Pages around the story");
    click(&mut h, "Dedication");
    write(&mut h, "Işıl'a");
    assert_eq!(book(&h).text(TextRef::Dedication(book(&h).first())).unwrap().plain(), "Işıl’a");
    click(&mut h, "Copyright");
    click(&mut h, "Write the usual text");
    assert!(
        book(&h)
            .volume(book(&h).first())
            .matter
            .copyright
            .plain()
            .starts_with("© 2027 Defne Aydın\n\nTüm hakları saklıdır.")
    );
    assert!(h.query_by_label("Write the usual text").is_none(), "it never replaces words");
    let s = &mut h.state_mut().session;
    s.history.undo(&mut s.book, None);
    assert!(
        s.book.volume(s.book.first()).matter.copyright.is_empty()
            && !s.book.volume(s.book.first()).matter.dedication.is_empty()
    );
    pick(&mut h, Role::CheckBox, "Contents");
    assert!(
        !book(&h).volume(book(&h).first()).matter.contents
            && book(&h).volume(book(&h).first()).matter.title_page
    );
}

fn picture(width: u32, height: u32) -> Vec<u8> {
    let mut out = std::io::Cursor::new(vec![]);
    image::RgbImage::new(width, height).write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn the_cover_is_added_changed_and_removed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kapak.png");
    std::fs::write(&path, picture(200, 320)).unwrap();
    let file = path.clone();
    let system = System { open_picture: Box::new(move || Some(file.clone())), ..silent() };
    let mut h = open_with(sample::book(), system, WIDE, ThemeKind::Light);
    click(&mut h, "Add cover…");
    wait_for(&mut h, "200 × 320 pixels. Shops will show it blurred");
    std::fs::write(&path, picture(1000, 1600)).unwrap();
    click(&mut h, "Change cover…");
    wait_for(&mut h, "Good for an e-book");
    let (b, before) = (book(&h), sample::book().assets.len());
    assert_eq!(
        (b.assets.len(), b.assets[&b.volume(b.first()).info.cover.unwrap()].name.as_str()),
        (before + 1, "kapak.png")
    );

    std::fs::write(&path, "no picture").unwrap();
    click(&mut h, "Change cover…");
    let start = Instant::now();
    while h.state().commands.is_empty() {
        assert!(start.elapsed() < Duration::from_secs(20));
        h.run_steps(1);
    }
    assert!(matches!(&h.state().commands[0], Command::Say(s) if s.contains("Only PNG and JPEG")));
    h.run_steps(4);
    assert!(book(&h).volume(book(&h).first()).info.cover.is_some());
    click(&mut h, "Remove cover");
    assert!(book(&h).volume(book(&h).first()).info.cover.is_none() && book(&h).assets.len() == before);
    let s = &mut h.state_mut().session;
    s.history.undo(&mut s.book, None);
    assert!(
        s.book.assets.contains_key(&s.book.volume(s.book.first()).info.cover.unwrap()),
        "undo brings it back"
    );
}

#[test]
fn isbn_and_language() {
    let mut h = open(sample::book());
    h.get_by_role_and_label(Role::TextInput, "ISBN").click();
    h.run_steps(3);
    write(&mut h, "978-0-306-40615-8");
    h.get_by_label_contains("The digits do not add up.");
    h.key_press_modifiers(Modifiers::NONE, Key::Backspace);
    write(&mut h, "7");
    h.get_by_label("The number is complete.");
    assert_eq!(book(&h).volume(book(&h).first()).info.isbn, "978-0-306-40615-7");
    pick(&mut h, Role::Button, "Language");
    click(&mut h, "Türkçe");
    assert_eq!(book(&h).language, Language::Turkish);
}

#[test]
fn very_long_names_stay_inside() {
    let mut b = sample::book();
    b.volume_mut(b.first()).info.title = "Çok uzun bir başlık ".repeat(30);
    let chapter = b.children(b.first())[0];
    b.node_mut(chapter).title = "Şiirsel ".repeat(60);
    b.add_node(chapter, 0, NodeKind::Scene, &"Işık ".repeat(80)).unwrap();
    let mut h = open_with(b, silent(), SMALL, ThemeKind::Parchment);
    pick(&mut h, Role::RadioButton, "Print book (PDF)");
    let right = h.get_by_label("Romantic").rect().right();
    assert!(right < SMALL.x - 20.0, "{right}");
    click(&mut h, "4 scenes are empty");
    h.get_by_label("Low tide");
}
