//! The import dialog, from the file to the finished book.

use eframe::egui::{Context, DroppedFile, Event, Key, Modifiers, PointerButton, Role, Vec2, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, Language, NodeKind, SheetKind};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};
use storyloom::{
    cx::{Command, Cx, View},
    dialogs::import::Import,
    prefs::Prefs,
    sample,
    session::Session,
    theme::{Theme, ThemeKind, install_fonts},
};

struct Screen {
    session: Session,
    /// `None` after it was closed.
    dialog: Option<Import>,
    commands: Vec<Command>,
}

type Ui = Harness<'static, Screen>;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../io/tests/import").join(name)
}
fn empty() -> Book {
    Book::new("", "", Language::Turkish)
}

/// The dialog over an empty window; its question for a file is answered with `file`.
fn open_with(book: Book, file: Option<PathBuf>, size: Vec2, theme: ThemeKind) -> Ui {
    let mut ready = false;
    let theme = Theme::of(theme);
    let mut dialog = Import::default();
    dialog.choose = Box::new(move || file.clone());
    let screen = Screen { session: Session::new(book, None, None), dialog: Some(dialog), commands: vec![] };
    let harness = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).with_pixels_per_point(1.5);
    let mut h = harness.wgpu().build_ui_state(
        move |ui, s: &mut Screen| {
            if !std::mem::replace(&mut ready, true) {
                install_fonts(ui.ctx());
                theme.apply(ui.ctx());
                return;
            }
            ui.painter().rect_filled(ui.ctx().content_rect(), 0.0, theme.bg);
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
            let ctx: Context = ui.ctx().clone();
            if s.dialog.as_mut().is_some_and(|d| !d.ui(&ctx, &mut cx)) {
                s.dialog = None;
            }
        },
        screen,
    );
    h.run_steps(4);
    h
}
/// The dialog with this file already read.
fn open(book: Book, file: PathBuf) -> Ui {
    let mut h = open_with(book, Some(file), vec2(1280.0, 800.0), ThemeKind::Light);
    click(&mut h, "Choose a file…");
    h
}
fn book(h: &Ui) -> &Book {
    &h.state().session.book
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(12);
}
/// Runs until the label is there; files are read on another thread.
fn wait_for(h: &mut Ui, label: &str) {
    let start = Instant::now();
    while h.query_all_by_label_contains(label).next().is_none() {
        assert!(start.elapsed() < Duration::from_secs(20), "“{label}” never came");
        std::thread::sleep(Duration::from_millis(5));
        h.run_steps(1);
    }
    h.run_steps(6);
}
/// Presses Import as soon as the tables are counted.
fn import(h: &mut Ui) {
    let start = Instant::now();
    while h.query_by_label("It is in your book").is_none() {
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(5));
        if let Some(button) = h.query_by_label("Import") {
            button.click();
        }
        h.run_steps(2);
    }
    h.run_steps(6);
    book(h).check();
}
fn undo(h: &mut Ui) {
    let s = &mut h.state_mut().session;
    s.history.undo(&mut s.book, None);
}
fn titles(b: &Book, kind: NodeKind) -> Vec<String> {
    let ids = b.walk().into_iter().map(|(_, id)| id);
    ids.filter(|id| b.node(*id).kind == kind).map(|id| b.node(id).title.clone()).collect()
}
fn shot(h: &mut Ui, name: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
}

/// `cargo test -p storyloom --test import -- --ignored` writes target/shots/import-*.png.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let dir = tempfile::tempdir().unwrap();
    let broken = dir.path().join("Eski roman.docx");
    std::fs::write(&broken, "PK broken").unwrap();
    let full = vec2(1280.0, 800.0);
    for (theme, suffix) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        let start = |book, file: &Path, size, wait| {
            let mut h = open_with(book, Some(file.to_owned()), size, theme);
            h.get_by_label("Choose a file…").click();
            h.run_steps(4);
            wait_for(&mut h, wait);
            h
        };
        let mut h = start(empty(), &broken, full, "could not be read");
        shot(&mut h, &format!("import-1-choose-{suffix}"));
        let mut h = start(empty(), &fixture("roman.docx"), full, "This is what was found");
        shot(&mut h, &format!("import-2-manuscript-{suffix}"));
        import(&mut h);
        shot(&mut h, &format!("import-3-done-{suffix}"));
        let mut h = start(sample::book(), &fixture("notes.xlsx"), full, "for the plot");
        shot(&mut h, &format!("import-4-characters-{suffix}"));
        let tab = h.get_all_by_role(Role::Tab).nth(1).unwrap();
        tab.click();
        h.run_steps(12);
        shot(&mut h, &format!("import-5-plot-{suffix}"));
        let small = vec2(820.0, 560.0);
        let mut h = start(sample::book(), &fixture("notes.xlsx"), small, "for the plot");
        shot(&mut h, &format!("import-6-small-{suffix}"));
        let mut h = start(empty(), &fixture("roman.docx"), small, "This is what was found");
        shot(&mut h, &format!("import-7-small-{suffix}"));
        let mut h = start(sample::book(), &fixture("roman.docx"), full, "This is what was found");
        h.get_all_by_label("Join with the chapter before").nth(1).unwrap().click();
        h.run_steps(4);
        h.get_all_by_label("Leave this chapter out").nth(1).unwrap().click();
        h.run_steps(4);
        h.get_all_by_label("Rename").nth(1).unwrap().click();
        h.run_steps(12);
        shot(&mut h, &format!("import-8-repairs-{suffix}"));
        let mut h = start(sample::book(), &fixture("notes.xlsx"), full, "for the plot");
        click(&mut h, "Meaning: Yaş");
        shot(&mut h, &format!("import-9-meaning-{suffix}"));
        h.key_press(Key::Escape);
        h.run_steps(12);
        import(&mut h);
        shot(&mut h, &format!("import-10-done-{suffix}"));
    }
}

#[test]
fn an_empty_book_becomes_the_manuscript_and_one_undo_takes_it_back() {
    let mut h = open(empty(), fixture("roman.docx"));
    wait_for(&mut h, "This is what was found");
    h.get_by_label_contains("4 chapters");
    h.get_by_label("1 table was turned into text");
    h.get_by_role_and_label(Role::TextInput, "Author").click();
    h.run_steps(3);
    h.event(Event::Text("Işıl Şen".into()));
    h.run_steps(3);
    assert!(*book(&h) == empty(), "nothing changes before Import");
    import(&mut h);
    let b = book(&h);
    assert_eq!(
        (b.volume(b.first()).info.title.as_str(), b.volume(b.first()).info.author.as_str()),
        ("Tuz Yolu", "Işıl Şen")
    );
    assert_eq!(titles(b, NodeKind::Chapter), ["Fırtına", "", "Deniz & Ada", "Epilog"]);
    assert!(b.trash().is_empty());
    let first = b.scenes()[0];
    click(&mut h, "Go to the text");
    assert!(h.state().dialog.is_none());
    assert_eq!(h.state().commands, [Command::Write(first)]);
    undo(&mut h);
    assert_eq!(book(&h).scenes().len(), 1);
    assert_eq!(
        (book(&h).volume(book(&h).first()).info.title.as_str(), h.state().session.history.undo_label()),
        ("", None)
    );
}

#[test]
fn chapters_are_renamed_joined_and_left_out_before_the_import() {
    let mut h = open(empty(), fixture("roman.docx"));
    wait_for(&mut h, "This is what was found");
    // Rows: Part, Chapter 1, Chapter 2, Part, Chapter 3, Epilog.
    h.get_all_by_label("Rename").nth(1).unwrap().click();
    h.run_steps(4);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(Event::Text("Işığın Ağıdı".into()));
    h.key_press(Key::Enter);
    h.run_steps(4);
    h.get_by_label("Işığın Ağıdı");
    h.get_all_by_label("Rename").nth(4).unwrap().click();
    h.run_steps(4);
    h.event(Event::Text("Falsch".into()));
    h.key_press(Key::Escape);
    h.run_steps(4);
    h.get_by_label("Deniz & Ada");
    assert!(h.state().dialog.is_some(), "Escape ends only the input");

    h.get_all_by_label("Join with the chapter before").nth(1).unwrap().click();
    h.run_steps(4);
    h.get_by_label_contains("3 chapters");
    h.get_all_by_label("Leave this chapter out").nth(2).unwrap().click();
    h.run_steps(4);
    h.get_by_label_contains("2 chapters");
    import(&mut h);
    let b = book(&h);
    assert_eq!(titles(b, NodeKind::Chapter), ["Işığın Ağıdı", "Deniz & Ada"]);
    assert_eq!((b.scenes_in(b.children(b.first())[0]).len(), titles(b, NodeKind::Part).len()), (3, 2));
}

#[test]
fn starting_over_brings_every_chapter_back() {
    let mut h = open(empty(), fixture("roman.docx"));
    wait_for(&mut h, "This is what was found");
    h.get_all_by_label("Join with the chapter before").nth(1).unwrap().click();
    h.run_steps(4);
    click(&mut h, "Undo my changes here");
    h.get_by_label_contains("4 chapters");
    assert!(h.query_by_label("Undo my changes here").is_none());
}

#[test]
fn a_started_book_keeps_its_name_and_gets_the_chapters_at_the_end() {
    let mut h = open(sample::book(), fixture("typed.docx"));
    wait_for(&mut h, "This is what was found");
    h.get_by_label_contains("after the 4 chapters");
    h.get_by_label("The Sea");
    assert!(h.query_by_role_and_label(Role::TextInput, "Title").is_none());
    import(&mut h);
    let b = book(&h);
    assert_eq!(b.name(), sample::book().name());
    assert_eq!(titles(b, NodeKind::Chapter)[3..], ["The Island", "The Sea", "THE ISLAND"]);
    assert_eq!(b.comments.len(), 1);
    click(&mut h, "Take it back");
    assert_eq!(h.state().commands, [Command::Undo]);
    undo(&mut h);
    assert!(*book(&h) == sample::book());
}

#[test]
fn a_workbook_becomes_characters_and_scenes() {
    let mut h = open(empty(), fixture("notes.xlsx"));
    wait_for(&mut h, "3 characters, 1 place, 3 scenes for the plot");
    assert!(*book(&h) == empty());
    import(&mut h);
    let b = book(&h);
    assert_eq!(titles(b, NodeKind::Scene), ["Mektup", "Fırtına", "Kaçış"]);
    let first = *b.sheets.keys().next().unwrap();
    assert_eq!(b.sheets[&first].fields[0].value, "42");
    click(&mut h, "Look at the characters");
    assert_eq!(h.state().commands, [Command::OpenSheet(first)]);
    undo(&mut h);
    assert!(book(&h).sheets.is_empty() && h.state().session.history.undo_label().is_none());
}

#[test]
fn the_meaning_of_columns_and_sheets_can_be_changed() {
    let mut h = open(empty(), fixture("notes.xlsx"));
    wait_for(&mut h, "3 characters");
    click(&mut h, "Meaning: Yaş");
    h.key_press(Key::Escape);
    h.run_steps(12);
    assert!(h.state().dialog.is_some(), "Escape closes only the menu");
    click(&mut h, "Meaning: Yaş");
    click(&mut h, "Leave out");
    wait_for(&mut h, "3 characters");
    h.get_all_by_role(Role::Tab).nth(1).unwrap().click();
    h.run_steps(8);
    h.get_by_role_and_label(Role::RadioButton, "left out").click();
    h.run_steps(8);
    wait_for(&mut h, "2 characters");
    assert!(h.query_by_label_contains("for the plot").is_none());
    h.get_by_role_and_label(Role::RadioButton, "a note").click();
    h.run_steps(8);
    wait_for(&mut h, "2 characters, 3 notes");
    import(&mut h);
    let b = book(&h);
    assert!(b.sheets.values().filter(|s| s.kind == SheetKind::Character).all(|s| s.fields.is_empty()));
    let notes: Vec<_> = b.sheets.values().filter(|s| s.kind == SheetKind::Note).collect();
    assert!(notes.iter().any(|s| s.name == "Fırtına") && notes[0].fields.iter().any(|f| f.name == "Tarih"));
}

#[test]
fn a_plot_map_as_a_grid_leads_to_the_timeline() {
    let mut h = open(empty(), fixture("grid.xlsx"));
    wait_for(&mut h, "4 scenes for the plot");
    import(&mut h);
    let first = book(&h).scenes()[0];
    click(&mut h, "See the plot");
    let nav = &h.state().session.nav;
    assert_eq!((nav.view, nav.node), (View::Timeline, Some(first)));
}

#[derive(Debug)]
struct Dropped(PathBuf);
impl DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        Err("the dialog reads the file itself".into())
    }
}

#[test]
fn a_broken_file_is_explained_and_the_next_one_can_be_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let broken = dir.path().join("Işık.docx");
    let whole = std::fs::read(fixture("roman.docx")).unwrap();
    std::fs::write(&broken, &whole[..whole.len() / 2]).unwrap();
    let mut h = open(sample::book(), broken);
    wait_for(&mut h, "“Işık.docx” could not be read");
    h.get_by_label_contains("The file is damaged.");
    assert!(*book(&h) == sample::book());
    h.input_mut().dropped_files.push(Arc::new(Dropped(fixture("typed.docx"))));
    h.run_steps(2);
    wait_for(&mut h, "The Sea");
}

#[test]
fn only_escape_or_a_button_leaves_the_preview() {
    let mut h = open(empty(), fixture("roman.docx"));
    wait_for(&mut h, "This is what was found");
    for pressed in [true, false] {
        let (pos, button) = (pos2(5.0, 5.0), PointerButton::Primary);
        h.event(Event::PointerMoved(pos));
        h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        h.run_steps(3);
    }
    h.get_by_label("This is what was found");
    click(&mut h, "Choose another file");
    h.get_by_label("Choose a file…");
    h.key_press(Key::Escape);
    h.run_steps(4);
    assert!(h.state().dialog.is_none() && *book(&h) == empty());
}

#[test]
fn a_question_without_an_answer_changes_nothing() {
    let mut h = open_with(empty(), None, vec2(820.0, 560.0), ThemeKind::Dark);
    click(&mut h, "Choose a file…");
    click(&mut h, "Cancel");
    assert!(h.state().dialog.is_none());
}

#[test]
fn a_long_novel_shows_only_the_rows_in_view() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Uzun.txt");
    let chapter =
        |n: usize| format!("Bölüm {n}: {}\n\nŞule kıyıda uzun uzun bekledi.\n\n", "Çok uzun ".repeat(4));
    std::fs::write(&path, (1..=600).map(chapter).collect::<String>()).unwrap();
    let mut h = open(empty(), path);
    wait_for(&mut h, "600 chapters");
    assert!(h.get_all_by_label("Rename").count() < 30);
    import(&mut h);
    assert_eq!(book(&h).scenes().len(), 600);
}
