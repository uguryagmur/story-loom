//! The dialogs, the loom and the publish screen in every language, and the language menu.

use eframe::egui::{CentralPanel, Event, Frame, Key, Modifiers, PointerButton, Pos2, Role, Vec2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Language, NodeId, SheetKind, story::ThreadId};
use std::path::{Path, PathBuf};
use storyloom::{
    clock,
    cx::{Command, Cx, View},
    dialogs::{Dialog, Dialogs, import::Import, password::Password, settings::Shell},
    guard::Guard,
    i18n::{self, tr},
    prefs::Prefs,
    sample,
    session::Session,
    theme::{Theme, ThemeKind, install_fonts},
    views::{Views, loom::layer::Target},
};

#[path = "dialogs/fit.rs"]
mod fit;

struct Desk {
    session: Session,
    prefs: Prefs,
    dialogs: Dialogs,
    views: Views,
    ready: bool,
}
type Ui = Harness<'static, Desk>;

fn open(size: Vec2, theme: ThemeKind) -> Ui {
    clock::fix("2027-03-14T09:30");
    let desk = Desk {
        session: Session::new(sample::series(), None, None),
        prefs: Prefs { theme, ..Prefs::default() },
        dialogs: Dialogs::default(),
        views: Views::default(),
        ready: false,
    };
    let harness = Harness::builder().with_size(size).with_pixels_per_point(1.5).with_step_dt(1.0 / 60.0);
    let mut h = harness.build_ui_state(
        |ui, d: &mut Desk| {
            let theme = Theme::of(d.prefs.theme);
            theme.apply(ui.ctx());
            if !std::mem::replace(&mut d.ready, true) {
                install_fonts(ui.ctx());
                return ui.ctx().request_repaint();
            }
            let s = &mut d.session;
            let mut cx = Cx {
                book: &mut s.book,
                history: &mut s.history,
                revision: &mut s.revision,
                counts: &mut s.counts,
                images: &mut s.images,
                speller: &s.speller,
                prefs: &mut d.prefs,
                theme,
                nav: &mut s.nav,
                commands: &mut vec![],
            };
            let shell = Shell {
                path: Some(Path::new("/home/defne/Books/The Salt Road.loom")),
                backups: Some(Path::new("/home/defne/.local/share/storyloom/backups")),
                backup_problem: Some("No space left on device"),
                guard: Some(Guard::Enforced),
                ..Shell::default()
            };
            d.dialogs.panel(ui, &mut cx, &mut d.views.write.editor);
            CentralPanel::no_frame()
                .frame(Frame::new().fill(theme.bg))
                .show(ui, |ui| d.views.ui(ui, &mut cx));
            d.dialogs.ui(ui.ctx(), &mut cx, &shell);
        },
        desk,
    );
    h.run_steps(4);
    h
}

/// What is behind a dialog. It is quick to draw.
const BEHIND: View = View::Map;

/// Clicks what has this label in the language of the menus.
fn click(h: &mut Ui, label: &str) {
    find(h, None, label, 0);
}
fn pick(h: &mut Ui, role: Role, label: &str) {
    find(h, Some(role), label, 0);
}
fn find(h: &mut Ui, role: Option<Role>, label: &str, nth: usize) {
    let node = |h: &Ui, act: &dyn Fn(&egui_kittest::Node)| {
        let node = match role {
            Some(role) => h.query_all_by_role_and_label(role, label).nth(nth).map(|n| act(&n)),
            None => h.query_all_by_label(label).nth(nth).map(|n| act(&n)),
        };
        node.unwrap_or_else(|| panic!("“{label}” is not there in {:?}", i18n::language()));
    };
    node(h, &|n| n.scroll_to_me());
    h.run_steps(3);
    node(h, &|n| n.click());
    h.run_steps(12);
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(12);
}
fn press(h: &mut Ui, key: Key) {
    h.key_press(key);
    h.run_steps(12);
}
/// Runs until the label is there; files are read on another thread.
fn wait_for(h: &mut Ui, label: &str) {
    let start = std::time::Instant::now();
    while h.query_all_by_label_contains(label).next().is_none() {
        assert!(start.elapsed().as_secs() < 30, "“{label}” never came");
        std::thread::yield_now();
        h.run_steps(1);
    }
    h.run_steps(8);
}
fn show(h: &mut Ui, view: View, dialog: Option<Dialog>) {
    h.state_mut().session.nav.view = view;
    h.state_mut().dialogs.open = dialog;
    h.run_steps(8);
}
fn command(h: &mut Ui, command: Command) {
    show(h, BEHIND, None);
    h.state_mut().dialogs.run(&command);
    h.run_steps(8);
}
fn import(h: &mut Ui, files: &[&str]) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../io/tests/import");
    let files: Vec<PathBuf> = files.iter().map(|f| folder.join(f)).collect();
    let mut import = Import::default();
    import.choose = Box::new(move || files.clone());
    show(h, BEHIND, Some(Dialog::Import(import)));
}
fn select(h: &mut Ui, target: Target) {
    let spot = h.state().views.loom.find(target);
    let pos: Pos2 = spot.unwrap_or_else(|| panic!("{target:?} is not on the screen")).center();
    h.event(Event::PointerMoved(pos));
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.step();
    }
    h.run_steps(30);
}

/// Goes through all dialogs, the loom and the publish screen; `look` is called at every station.
fn tour(h: &mut Ui, mut look: impl FnMut(&mut Ui, &str)) {
    command(h, Command::Settings);
    look(h, "settings-1-appearance");
    click(h, tr("Language"));
    look(h, "settings-1-languages");
    press(h, Key::Escape);
    let pages = [tr("Writing"), tr("This series"), tr("Safety"), tr("About")];
    for (i, page) in pages.into_iter().enumerate() {
        click(h, page);
        look(h, &format!("settings-{}", i + 2));
    }

    command(h, Command::Palette);
    look(h, "palette");

    command(h, Command::Find);
    look(h, "find-1");
    write(h, "the");
    look(h, "find-2");
    click(h, tr("Replace##verb"));
    look(h, "find-3-replace");
    click(h, tr("All…##replace every match"));
    look(h, "find-4-all");
    press(h, Key::Escape);

    for locked in [false, true] {
        show(h, BEHIND, Some(Dialog::Password(Password::new(locked))));
        look(h, if locked { "password-2" } else { "password-1" });
    }

    command(h, Command::Snapshots(None));
    look(h, "versions-1");
    click(h, tr("Keep this version"));
    let s = &mut h.state_mut().session;
    let scene = s.book.scenes()[3];
    s.book.node_mut(scene).text = "Nothing is as it was.".into();
    s.revision += 1;
    h.run_steps(8);
    look(h, "versions-2");
    let s = &mut h.state_mut().session;
    s.history.undo(&mut s.book, None);
    s.revision += 1;

    import(h, &[]);
    look(h, "import-1");
    for (name, files) in [
        ("import-2-manuscript", &["typed.docx"][..]),
        ("import-3-tables", &["notes.xlsx"]),
        ("import-4-several", &["typed.docx", "roman.docx", "notes.xlsx"]),
    ] {
        import(h, files);
        click(h, tr("Choose a file…"));
        wait_for(h, tr("This is what was found"));
        if name.contains("tables") {
            wait_for(h, tr("Import##verb"));
        }
        look(h, name);
    }
    import(h, &["typed.docx"]);
    click(h, tr("Choose a file…"));
    wait_for(h, tr("This is what was found"));
    find(h, Some(Role::Button), tr("Import##verb"), 0);
    look(h, "import-5-done");
    let s = &mut h.state_mut().session;
    s.history.undo(&mut s.book, None);
    s.revision += 1;

    let book = &h.state().session.book;
    let (volume, scene) = (book.volumes()[0], book.scenes()[5]);
    let sheet = |kind| *book.sheets.iter().find(|s| s.1.kind == kind).expect("the sample has all").0;
    let (person, place) = (sheet(SheetKind::Character), sheet(SheetKind::Place));
    let plotline = *book.plotlines.keys().next().expect("the sample has some");
    show(h, View::Loom, None);
    look(h, "loom-1");
    for (name, target) in [
        ("loom-2-book", Target::Node(volume)),
        ("loom-3-plotline", Target::Thread(ThreadId::Plotline(plotline))),
        ("loom-4-person", Target::Thread(ThreadId::Character(person))),
        ("loom-5-place", Target::Thread(ThreadId::Place(place))),
    ] {
        if h.state().views.loom.find(target).is_some() {
            select(h, target);
        }
        look(h, name);
        press(h, Key::Escape);
    }
    go(h, scene);
    look(h, "loom-6-scene");

    show(h, View::Publish, None);
    let formats = [
        tr("Word manuscript for agents and editors"),
        tr("Word document for reading"),
        tr("E-book (EPUB)"),
        tr("Print book (PDF)"),
        tr("Markdown"),
        tr("Plain text"),
    ];
    for (i, format) in formats.into_iter().enumerate() {
        pick(h, Role::RadioButton, format);
        look(h, &format!("publish-{}", i + 1));
    }
    for (name, tab) in
        [("publish-7-details", tr("Book details")), ("publish-8-pages", tr("Pages around the story"))]
    {
        pick(h, Role::Tab, tab);
        look(h, name);
    }
}
fn go(h: &mut Ui, scene: NodeId) {
    h.state_mut().session.nav.node = Some(scene);
    h.run_steps(30);
}

/// Every text has room in the smallest window, in every language.
fn in_languages(part: usize) {
    // Those of a system would differ from one computer to the next.
    storyloom::fonts::fix(include_bytes!("../../../assets/test-fonts/cjk.otf"));
    for language in Language::ALL.into_iter().skip(part).step_by(4) {
        i18n::set(language);
        let mut h = open(vec2(820.0, 560.0), ThemeKind::Light);
        let mut stations = 0;
        tour(&mut h, |h, name| {
            stations += 1;
            // The loom looks after its own texts, and matches are cut to one line.
            if !name.starts_with("loom") && !name.starts_with("find") {
                fit::check(
                    &h.output().shapes,
                    &[tr("The whole story"), tr("Everyone##instead of following one character")],
                    &format!("{language:?}, {name}"),
                );
            }
        });
        assert_eq!(stations, 34);
        assert_eq!(i18n::language(), language, "nothing leaves another language behind");
    }
}
// Four tests, so that they run side by side.
#[test]
fn every_language_can_be_shown_1() {
    in_languages(0);
}
#[test]
fn every_language_can_be_shown_2() {
    in_languages(1);
}
#[test]
fn every_language_can_be_shown_3() {
    in_languages(2);
}
#[test]
fn every_language_can_be_shown_4() {
    in_languages(3);
}

#[test]
fn the_buttons_of_a_question_stay_in_sight_in_a_low_window() {
    i18n::set(Language::German);
    let size = vec2(820.0, 400.0);
    let mut h = open(size, ThemeKind::Light);
    show(&mut h, BEHIND, Some(Dialog::Password(Password::new(true))));
    let cancel = h.get_by_role_and_label(Role::Button, tr("Cancel")).rect();
    assert!(cancel.bottom() < size.y - 20.0 && cancel.height() > 28.0, "{cancel:?}");
    // The mouse, not an action: a field below must not get the click.
    for pressed in [true, false] {
        let button = PointerButton::Primary;
        h.event(Event::PointerMoved(cancel.center()));
        h.event(Event::PointerButton { pos: cancel.center(), button, pressed, modifiers: Modifiers::NONE });
        h.run_steps(2);
    }
    assert!(h.state().dialogs.open.is_none());
}

#[test]
fn the_menus_speak_another_language_at_once() {
    let mut h = open(vec2(1100.0, 720.0), ThemeKind::Light);
    command(&mut h, Command::Settings);
    assert_eq!(h.state().prefs.interface, None);
    click(&mut h, "Language");
    for language in Language::ALL {
        assert!(h.query_by_label(language.native()).is_some(), "{language:?} is in the list");
    }
    click(&mut h, "Türkçe");
    assert_eq!(h.state().prefs.interface, Some(Language::Turkish));
    assert_eq!(i18n::language(), Language::Turkish);
    assert_eq!(h.state().session.book.language, sample::series().language, "the book stays as it is");
    assert!(h.query_by_label("Deutsch").is_none(), "the menu closes");
}

#[test]
fn letters_go_to_a_language() {
    let mut h = open(vec2(1100.0, 720.0), ThemeKind::Light);
    command(&mut h, Command::Settings);
    click(&mut h, "This series");
    pick(&mut h, Role::Button, "Language");
    let focused = |h: &Ui| {
        let all = Language::ALL.into_iter().filter(|l| h.get_by_label(l.native()).is_focused());
        all.collect::<Vec<_>>()
    };
    let now = h.state().session.book.language;
    assert_eq!(focused(&h), [now], "it begins at the present one");
    write(&mut h, "p");
    write(&mut h, "o");
    assert_eq!(focused(&h), [Language::Polish]);
    write(&mut h, "r");
    assert_eq!(focused(&h), [Language::Portuguese], "the letters belong together");
    h.run_steps(70);
    write(&mut h, "ΕΛ");
    assert_eq!(focused(&h), [Language::Greek], "after a pause a new word begins");
    h.run_steps(70);
    write(&mut h, "german");
    assert_eq!(focused(&h), [Language::German], "the English name is known, too");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().session.book.language, Language::German);
    let s = &mut h.state_mut().session;
    s.history.undo(&mut s.book, None).expect("one step");
    assert_eq!(s.book.language, now);
}

/// `SHOTS=themes`, `SHOTS=small` or `SHOTS=stretched` (or several) writes target/shots/words-*.png, and with
/// `MENUS=de,ar` target/shots/<code>/words-*.png in these languages.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let wanted = std::env::var("SHOTS").unwrap_or("themes,small,stretched".into());
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    let menus = std::env::var("MENUS").unwrap_or("en".into());
    let menus: Vec<_> =
        Language::ALL.into_iter().filter(|l| menus.split(',').any(|m| m == l.code())).collect();
    let (normal, small) = (vec2(1280.0, 800.0), vec2(820.0, 560.0));
    let mut kinds = vec![];
    if wanted.contains("themes") {
        kinds.push(("light", ThemeKind::Light, normal, false));
        kinds.push(("dark", ThemeKind::Dark, normal, false));
        kinds.push(("parchment", ThemeKind::Parchment, normal, false));
    }
    if wanted.contains("small") {
        kinds.push(("small", ThemeKind::Light, small, false));
    }
    if wanted.contains("stretched") {
        kinds.push(("long", ThemeKind::Light, normal, true));
        kinds.push(("long-small", ThemeKind::Light, small, true));
    }
    std::thread::scope(|s| {
        for (kind, theme, size, long) in kinds {
            let (dir, menus) = (&dir, &menus);
            s.spawn(move || {
                storyloom::fonts::fix(include_bytes!("../../../assets/test-fonts/cjk.otf"));
                for language in menus {
                    // English stands in the folder itself.
                    let dir = if menus.len() == 1 && language.code() == "en" {
                        dir
                    } else {
                        &dir.join(language.code())
                    };
                    std::fs::create_dir_all(dir).unwrap();
                    i18n::set(*language);
                    i18n::stretch(long);
                    let mut h = open(size, theme);
                    tour(&mut h, |h, name| {
                        h.render().unwrap().save(dir.join(format!("words-{name}-{kind}.png"))).unwrap();
                    });
                }
            });
        }
    });
}
