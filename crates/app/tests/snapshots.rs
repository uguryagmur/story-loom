//! Kept versions, used like the author does.

use eframe::egui::{Event, Key, Modifiers, Role, Vec2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use loom_core::{Book, Language, NodeId, NodeKind, snapshots};
use storyloom::{
    clock,
    cx::Cx,
    dialogs::snapshots::Snapshots,
    prefs::Prefs,
    sample,
    session::Session,
    theme::{Theme, ThemeKind, install_fonts},
};

struct Desk {
    session: Session,
    dialog: Option<Snapshots>,
    ready: bool,
}
type Ui = Harness<'static, Desk>;

fn open_at(book: Book, node: Option<NodeId>, size: Vec2, theme: ThemeKind) -> Ui {
    clock::fix("2027-03-14T09:30");
    let desk =
        Desk { session: Session::new(book, None, None), dialog: Some(Snapshots::new(node)), ready: false };
    let mut h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(1.5)
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            move |ui, d: &mut Desk| {
                let theme = Theme::of(theme);
                theme.apply(ui.ctx());
                if !std::mem::replace(&mut d.ready, true) {
                    install_fonts(ui.ctx());
                    return ui.ctx().request_repaint();
                }
                ui.painter().rect_filled(ui.max_rect(), 0.0, theme.bg);
                let s = &mut d.session;
                let mut cx = Cx {
                    book: &mut s.book,
                    history: &mut s.history,
                    revision: &mut s.revision,
                    counts: &mut s.counts,
                    images: &mut s.images,
                    speller: &s.speller,
                    prefs: &mut Prefs::default(),
                    theme,
                    nav: &mut s.nav,
                    commands: &mut vec![],
                };
                if d.dialog.as_mut().is_some_and(|w| !w.ui(ui.ctx(), &mut cx)) {
                    d.dialog = None;
                }
            },
            desk,
        );
    h.run_steps(5);
    h
}
fn open(book: Book, node: Option<NodeId>) -> Ui {
    open_at(book, node, vec2(1200.0, 760.0), ThemeKind::Light)
}
fn book(h: &Ui) -> &Book {
    &h.state().session.book
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(12);
}
fn write(h: &mut Ui, field: &str, text: &str) {
    h.get_by_label(field).focus();
    h.run_steps(2);
    h.event(Event::Text(text.into()));
    h.run_steps(3);
}
fn change(h: &mut Ui, change: impl FnOnce(&mut Book)) {
    let s = &mut h.state_mut().session;
    change(&mut s.book);
    s.revision += 1;
    h.run_steps(6);
}
fn undo(h: &mut Ui) {
    let s = &mut h.state_mut().session;
    s.history.undo(&mut s.book, None).unwrap();
    s.revision += 1;
    h.run_steps(6);
}

fn turkish() -> (Book, Vec<NodeId>) {
    let mut b = Book::new("Deneme", "", Language::Turkish);
    let chapter = b.children(b.first())[0];
    for title in ["Şafak", "Öğle"] {
        let id = b.add_node(chapter, 9, NodeKind::Scene, title).unwrap();
        b.node_mut(id).text = "Şule kıyıda bekledi.\nGece çöktü.".into();
    }
    let empty = b.scenes()[0];
    b.node_mut(empty).title = "Gece".into();
    let scenes = b.scenes();
    (b, scenes)
}

#[test]
fn keeping_comparing_and_going_back() {
    let (b, scenes) = turkish();
    let mut h = open(b, None);
    assert!(h.query_by_label("No version kept yet").is_some());
    write(&mut h, "Name of the version", "İlk taslak");
    click(&mut h, "Keep this version");
    let v = book(&h).snapshots[0].clone();
    assert_eq!((v.name.as_str(), v.created.as_str(), v.scenes.len()), ("İlk taslak", "2027-03-14T09:30", 3));
    assert!(h.query_by_label("Nothing has changed").is_some());

    change(&mut h, |b| {
        b.node_mut(scenes[1]).text = "Şule köyde bekledi.\nGece çöktü.".into();
        b.node_mut(scenes[2]).text = "Yeni bir gün.".into();
    });
    let before = book(&h).clone();
    assert!(h.query_by_role_and_label(Role::Button, "Şafak").is_some());
    assert!(h.query_by_label("1 scene is the same").is_some());
    click(&mut h, "Restore Şafak");
    assert!(h.query_by_label("2 scenes are the same").is_some());
    let b = book(&h);
    assert_eq!(b.node(scenes[1]).text.plain(), "Şule kıyıda bekledi.\nGece çöktü.");
    assert_eq!(b.node(scenes[2]).text.plain(), "Yeni bir gün.");
    assert_eq!(b.snapshots.len(), 2, "today was kept");
    assert_eq!(b.snapshots[1].name, "“İlk taslak” geri yüklenmeden önce");
    assert_eq!(b.snapshots[1].scenes[0].2.plain(), "Şule köyde bekledi.\nGece çöktü.");
    undo(&mut h);
    assert_eq!(*book(&h), before, "one step back");

    click(&mut h, "Restore everything");
    assert_eq!(book(&h).node(scenes[2]).text.plain(), "Şule kıyıda bekledi.\nGece çöktü.");
    assert!(h.query_by_label("Nothing has changed").is_some());
    book(&h).check();
}

#[test]
fn versions_of_one_scene_leave_the_others_alone() {
    let (mut b, scenes) = turkish();
    snapshots::take(&mut b, "Hepsi", "2027-03-01T08:00", &scenes);
    snapshots::take(&mut b, "Öğle", "2027-03-02T08:00", &scenes[2..]);
    for s in &scenes {
        b.node_mut(*s).text = "başka".into();
    }
    let mut h = open(b, Some(scenes[1]));
    assert_eq!(h.get_all_by_role(Role::ListItem).count(), 1, "only versions of this scene");
    click(&mut h, "Restore");
    assert_eq!(book(&h).node(scenes[1]).text.plain(), "Şule kıyıda bekledi.\nGece çöktü.");
    assert_eq!(book(&h).node(scenes[2]).text.plain(), "başka");
    click(&mut h, "Keep this version");
    assert_eq!(book(&h).snapshots.last().unwrap().scenes.len(), 1);
    click(&mut h, "Chapter");
    assert_eq!(h.get_all_by_role(Role::ListItem).count(), 4);
    click(&mut h, "Keep this version");
    assert_eq!(book(&h).snapshots.last().unwrap().scenes.len(), 3);
}

#[test]
fn renaming_and_deleting() {
    let (mut b, scenes) = turkish();
    snapshots::take(&mut b, "Eski", "2027-03-01T08:00", &scenes);
    let mut h = open(b, None);
    write(&mut h, "Version name", " sürüm");
    assert_eq!(book(&h).snapshots[0].name, "Eski sürüm");
    undo(&mut h);
    assert_eq!(book(&h).snapshots[0].name, "Eski");
    click(&mut h, "Delete this version…");
    click(&mut h, "Cancel");
    assert_eq!(book(&h).snapshots.len(), 1);
    click(&mut h, "Delete this version…");
    h.key_press_modifiers(Modifiers::NONE, Key::Escape);
    h.run_steps(6);
    assert!(h.state().dialog.is_some(), "Escape answers only the question");
    assert_eq!(book(&h).snapshots.len(), 1);
    click(&mut h, "Delete this version…");
    click(&mut h, "Delete version");
    assert!(book(&h).snapshots.is_empty());
    undo(&mut h);
    assert_eq!(book(&h).snapshots.len(), 1);
    h.key_press_modifiers(Modifiers::NONE, Key::Escape);
    h.run_steps(6);
    assert!(h.state().dialog.is_none());
}

#[test]
fn deleted_scenes_come_back() {
    let (mut b, scenes) = turkish();
    snapshots::take(&mut b, "", "2027-03-01T08:00", &scenes);
    b.trash_node(scenes[1]);
    b.trash_node(scenes[2]);
    b.empty_trash();
    let mut h = open(b, Some(scenes[1]));
    click(&mut h, "Restore everything");
    let b = book(&h);
    b.check();
    let titles: Vec<_> = b.scenes().iter().map(|s| b.node(*s).title.clone()).collect();
    assert_eq!(titles, ["Gece", "Şafak", "Öğle"]);
    assert_eq!(b.snapshots.len(), 1, "there was nothing of today to keep");
}

#[test]
fn an_empty_book_has_nothing_to_keep() {
    let mut h = open(Book::default(), None);
    click(&mut h, "Keep this version");
    assert!(book(&h).snapshots.is_empty());
    click(&mut h, "Close");
    assert!(h.state().dialog.is_none());
}

/// A sample with a rewritten first scene, a renamed and a deleted one.
fn rich() -> Book {
    let mut b = sample::book();
    let scenes = b.scenes();
    let long = |changed: bool| {
        let mut lines: Vec<String> = (1..=14)
            .map(|i| format!("Wave number {i} came in under the pier and went out again, and nobody on the quay looked up."))
            .collect();
        if changed {
            lines[6] = "Wave number 7 came in over the pier and did not go out again, and everybody on the quay looked up at last.".into();
            lines.insert(8, "“There,” said İlyas. “That was the one.”".into());
            lines.remove(12);
        }
        lines.join("\n").as_str().into()
    };
    b.node_mut(scenes[4]).text = long(false);
    snapshots::take(&mut b, "First draft", "2027-01-09T21:14", &scenes);
    snapshots::take(&mut b, "", "2027-02-02T07:45", &scenes[2..4]);
    snapshots::take(
        &mut b,
        "Before the big cut, with the very long name that I gave it in the night",
        "2027-02-20T23:58",
        &scenes,
    );
    b.node_mut(scenes[0]).text = "The key was lighter than it looked, and it fitted nothing.\nEla tried it in the front door, the cellar door and the little iron door of the stove. Then she sat down on the lowest step of the lighthouse and wept, because that was exactly the kind of thing her father would have left her: an answer, carefully wrapped, without the question.\n“He was not well at the end,” said Suna from the window.".into();
    b.node_mut(scenes[4]).text = long(true);
    b.node_mut(scenes[3]).title = "A generous offer".into();
    b.trash_node(scenes[1]);
    b
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let shoot = |h: &mut Ui, name: &str| {
        h.run_steps(10);
        h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
    };
    for (theme, suffix) in
        [(ThemeKind::Light, "light"), (ThemeKind::Dark, "dark"), (ThemeKind::Parchment, "parchment")]
    {
        let mut h = open_at(rich(), None, vec2(1280.0, 800.0), theme);
        shoot(&mut h, &format!("snapshots-{suffix}"));
        click(&mut h, "Eleven waves");
        h.get_by_role_and_label(Role::Button, "A key without a door").click();
        h.run_steps(6);
        shoot(&mut h, &format!("snapshots-folded-{suffix}"));
    }
    let mut h = open_at(rich(), None, vec2(820.0, 560.0), ThemeKind::Light);
    shoot(&mut h, "snapshots-small");
    let mut h = open_at(sample::book(), None, vec2(1280.0, 800.0), ThemeKind::Light);
    shoot(&mut h, "snapshots-empty");
}
