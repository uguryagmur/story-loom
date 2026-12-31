//! The World screen, used like the author does.

use eframe::egui::{DroppedFile, Event, Key, Modifiers, PointerButton, Pos2, Role, Vec2, pos2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use loom_core::*;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use storyloom::{app::App, cx::View, prefs::Prefs, sample, session::Session, theme::ThemeKind};

type Ui = Harness<'static, Option<App>>;

fn open_as(book: Book, size: Vec2, theme: ThemeKind, pictures: bool) -> Ui {
    let mut session = Session::new(book, None, None);
    session.nav.view = View::World;
    let mut session = Some(session);
    let builder = Harness::builder().with_size(size).with_step_dt(1.0 / 60.0);
    let builder = if pictures { builder.with_pixels_per_point(1.5).wgpu() } else { builder };
    let mut h = builder.build_ui_state(
        move |ui, app: &mut Option<App>| {
            let prefs = || Prefs { theme, ..Prefs::default() };
            app.get_or_insert_with(|| App::new(ui.ctx(), prefs(), session.take())).ui(ui);
        },
        None,
    );
    h.run_steps(4);
    h
}
fn open(book: Book) -> Ui {
    open_as(book, vec2(1280.0, 800.0), ThemeKind::Light, false)
}
/// The sample with pages she has only begun: a few facts, no notes.
fn begun() -> Book {
    let mut b = sample::book();
    for (name, facts) in [("Ela Tuna", 3), ("Suna Tuna", 2), ("İlyas", 2), ("Dr Holt", 2)] {
        let id = named(&b, name);
        let sheet = b.sheet_mut(id).unwrap();
        sheet.fields.truncate(facts);
        sheet.notes = Text::default();
    }
    b
}
fn session(h: &Ui) -> &Session {
    h.state().as_ref().unwrap().session.as_ref().unwrap()
}
fn session_mut(h: &mut Ui) -> &mut Session {
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap()
}
/// The book without the record of writing time, which an undo leaves alone.
fn plan(h: &Ui) -> Book {
    without_days(book(h))
}

fn without_days(b: &Book) -> Book {
    let mut b = b.clone();
    b.days.clear();
    b
}
fn book(h: &Ui) -> &Book {
    &session(h).book
}
fn sheet(h: &Ui) -> &Sheet {
    &book(h).sheets[&session(h).nav.sheet.unwrap()]
}
fn field_names(h: &Ui) -> Vec<&str> {
    sheet(h).fields.iter().map(|f| f.name.as_str()).collect()
}
fn named(b: &Book, name: &str) -> SheetId {
    *b.sheets.iter().find(|(_, s)| s.name == name).unwrap_or_else(|| panic!("no {name}")).0
}
fn click(h: &mut Ui, label: &str) {
    h.get_by_label(label).click();
    h.run_steps(12);
}
fn click_role(h: &mut Ui, role: Role, label: &str) {
    h.get_by_role_and_label(role, label).click();
    h.run_steps(12);
}
fn row(h: &mut Ui, name: &str) {
    click_role(h, Role::ListItem, name);
}
fn row_menu(h: &mut Ui, name: &str, action: &str) {
    h.get_by_role_and_label(Role::ListItem, name).click_secondary();
    h.run_steps(12);
    click_role(h, Role::MenuItem, action);
}
fn rows(h: &Ui) -> Vec<String> {
    let mut rows: Vec<_> = h
        .get_all_by_role(Role::ListItem)
        .map(|n| (n.rect().top(), n.accesskit_node().label().unwrap_or_default()))
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|r| r.1).collect()
}
fn press(h: &mut Ui, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run_steps(4);
}
fn write(h: &mut Ui, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(3);
}
fn mouse(h: &mut Ui, pos: Pos2, pressed: bool) {
    h.event(Event::PointerMoved(pos));
    let button = PointerButton::Primary;
    h.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
    h.run_steps(2);
}
fn drag(h: &mut Ui, from: Pos2, to: Pos2) {
    mouse(h, from, true);
    for i in 1..=4 {
        h.event(Event::PointerMoved(from + (to - from) * (i as f32 / 4.0)));
        h.run_steps(1);
    }
    mouse(h, to, false);
    h.run_steps(12);
}

#[derive(Debug)]
struct Dropped(PathBuf, Vec<u8>);
impl DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        Ok(self.1.clone())
    }
}
fn drop_file(h: &mut Ui, name: &str, bytes: Vec<u8>) {
    h.input_mut().dropped_files.push(Arc::new(Dropped(name.into(), bytes)));
    h.run_steps(4);
}
/// A small landscape with a sun.
fn png(sky: [u8; 3], ground: [u8; 3], size: [u32; 2]) -> Vec<u8> {
    let [w, h] = size.map(|s| s as f32);
    let image = image::RgbImage::from_fn(size[0], size[1], |x, y| {
        let (x, y) = (x as f32 / w, y as f32 / h);
        let hill = 0.62 + 0.09 * (x * 7.0).sin() + 0.04 * (x * 17.0).cos();
        let sun = ((x - 0.62) * w / h).hypot(y - 0.3) < 0.1;
        let from = if y > hill { ground } else { sky };
        let light = if sun { 1.6 } else { 0.75 + 0.5 * y };
        image::Rgb(from.map(|c| (c as f32 * light).min(255.0) as u8))
    });
    let mut out = std::io::Cursor::new(vec![]);
    image.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn an_empty_book_offers_the_first_of_everything() {
    let mut h = open(Book::default());
    click(&mut h, "New character");
    write(&mut h, "Işıl");
    press(&mut h, Modifiers::NONE, Key::Enter);
    write(&mut h, "Terzi, 34");
    assert_eq!((sheet(&h).name.as_str(), sheet(&h).tagline.as_str()), ("Işıl", "Terzi, 34"));
    assert_eq!(rows(&h), ["Işıl"]);
    assert!(h.query_by_label("1 character").is_some());
    click(&mut h, "New character");
    assert!(h.query_by_label("2 characters").is_some());
    click(&mut h, "Undo");
    for (tab, new, kind) in
        [("Places", "New place", SheetKind::Place), ("Notes", "New note", SheetKind::Note)]
    {
        click_role(&mut h, Role::Tab, tab);
        click(&mut h, new);
        assert_eq!(sheet(&h).kind, kind);
        let (one, two) =
            if kind == SheetKind::Place { ("1 place", "2 places") } else { ("1 note", "2 notes") };
        assert!(h.query_by_label(one).is_some());
        click(&mut h, new);
        assert!(h.query_by_label(two).is_some());
    }
    click_role(&mut h, Role::Tab, "Threads");
    h.get_all_by_label("New plotline").last().unwrap().click();
    h.run_steps(12);
    write(&mut h, "Kayıp ada");
    assert_eq!(book(&h).plotlines.values().next().unwrap().name, "Kayıp ada");
    click_role(&mut h, Role::Tab, "Characters");
    assert_eq!(sheet(&h).name, "Işıl", "back where she was");
}

#[test]
fn typing_is_kept_and_undone() {
    let mut h = open(sample::book());
    assert_eq!(rows(&h), ["Dr Holt", "Ela Tuna", "İlyas", "Suna Tuna"]);
    row(&mut h, "Suna Tuna");
    let id = session(&h).nav.sheet.unwrap();
    click_role(&mut h, Role::MultilineTextInput, "Secret");
    press(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "Mektubu");
    press(&mut h, Modifiers::NONE, Key::Enter);
    write(&mut h, "o yaktı");
    assert_eq!(book(&h).sheets[&id].fields[1].value, "Mektubu\no yaktı");
    click(&mut h, "Undo");
    assert_eq!(book(&h).sheets[&id].fields[1].value, "She burned the last letter");
    h.get_by_role_and_label(Role::TextInput, "Name").click();
    h.run_steps(3);
    press(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "Ada");
    assert_eq!(rows(&h)[0], "Ada", "sorted at once");
    click(&mut h, "Colour");
    click(&mut h, "Colour 5");
    assert_eq!(book(&h).sheets[&id].color, Rgb::nth(4));
}

#[test]
fn notes_are_rich_text() {
    let mut h = open(begun());
    let id = session(&h).nav.sheet.unwrap();
    let head = h.get_by_role_and_label(Role::Label, "Notes").rect();
    let below = pos2(head.left() + 20.0, head.bottom() + 18.0);
    mouse(&mut h, below, true);
    mouse(&mut h, below, false);
    press(&mut h, Modifiers::COMMAND, Key::B);
    write(&mut h, "Kırmızı palto");
    let notes = &book(&h).sheets[&id].notes;
    assert_eq!(notes.plain(), "Kırmızı palto");
    assert!(notes.para(0).marks[0].format.style.has(Style::BOLD));
}

#[test]
fn suggested_fields_and_tab_through_the_values() {
    let mut h = open(Book::new("", "", Language::Turkish));
    click(&mut h, "New character");
    click(&mut h, "Add suggested fields");
    assert_eq!(field_names(&h)[..3], ["Yaş", "Meslek", "Dış görünüş"]);
    assert!(h.query_by_label("Add suggested fields").is_none(), "nothing left to suggest");
    write(&mut h, "34");
    press(&mut h, Modifiers::NONE, Key::Tab);
    write(&mut h, "Terzi");
    press(&mut h, Modifiers::NONE, Key::Tab);
    write(&mut h, "Uzun");
    press(&mut h, Modifiers::SHIFT, Key::Tab);
    write(&mut h, "!");
    let values: Vec<_> = sheet(&h).fields[..3].iter().map(|f| f.value.as_str()).collect();
    assert_eq!((values[0], values[2]), ("34", "Uzun"));
    assert!(values[1].contains('!') && values[1].contains("Terzi"));
    click(&mut h, "Undo");
    click(&mut h, "Undo");
}

#[test]
fn a_suggested_field_is_added_alone() {
    let mut h = open(Book::new("", "", Language::Turkish));
    click(&mut h, "New character");
    let before = plan(&h);
    click(&mut h, "Add field: Sır");
    write(&mut h, "Haritayı o yaktı");
    assert_eq!(sheet(&h).fields, [Field { name: "Sır".into(), value: "Haritayı o yaktı".into() }]);
    assert!(h.query_by_label("Add field: Sır").is_none() && h.query_by_label("Add field: Yaş").is_some());
    click(&mut h, "Undo");
    click(&mut h, "Undo");
    assert_eq!(plan(&h), before);
}

#[test]
fn the_scenes_of_a_series_stand_under_their_books() {
    let mut h = open_as(sample::series(), vec2(1280.0, 1400.0), ThemeKind::Light, false);
    row(&mut h, "Ela Tuna");
    let scenes = book(&h).scenes();
    let first = book(&h).node(scenes[0]).title.clone();
    assert!(h.query_by_label(&format!("First: {first}")).is_some());
    click_role(&mut h, Role::Tab, "Threads");
    row(&mut h, "The missing island");
    let who = h
        .get_all_by_role(Role::Link)
        .find(|n| n.accesskit_node().label().is_some_and(|l| l.starts_with("Ela Tuna, ")));
    who.expect("she is on the plotline").click();
    h.run_steps(12);
    assert_eq!(sheet(&h).name, "Ela Tuna");
}

#[test]
fn a_field_of_her_own_with_the_keyboard_only() {
    let mut h = open(begun());
    row(&mut h, "İlyas");
    click_role(&mut h, Role::MultilineTextInput, "Habit");
    press(&mut h, Modifiers::NONE, Key::Tab);
    press(&mut h, Modifiers::NONE, Key::Enter);
    write(&mut h, "Işığı");
    press(&mut h, Modifiers::NONE, Key::Enter);
    write(&mut h, "Yeşil");
    let last = sheet(&h).fields.last().unwrap();
    assert_eq!((last.name.as_str(), last.value.as_str()), ("Işığı", "Yeşil"));
}

#[test]
fn fields_are_dragged_moved_and_removed() {
    let mut h = open(begun());
    row(&mut h, "Ela Tuna");
    assert_eq!(field_names(&h), ["Goal", "Fear", "Voice"]);
    let from = h.get_by_label("Move Voice").rect().center();
    let to = h.get_by_label("Move Goal").rect().center_top();
    drag(&mut h, from, to);
    assert_eq!(field_names(&h), ["Voice", "Goal", "Fear"]);
    assert_eq!(sheet(&h).fields[0].value, "Dry, precise");
    assert_eq!(session(&h).history.undo_label(), Some("move field"));
    // Dropped where it was: nothing to undo.
    let from = h.get_by_label("Move Goal").rect().center();
    drag(&mut h, from, from + vec2(3.0, 6.0));
    let steps = session(&h).revision;
    assert_eq!(field_names(&h), ["Voice", "Goal", "Fear"]);
    click(&mut h, "Move Voice");
    click(&mut h, "Move down");
    assert_eq!(field_names(&h), ["Goal", "Voice", "Fear"]);
    assert_eq!(session(&h).revision, steps + 1);
    click(&mut h, "Remove Voice");
    assert_eq!(field_names(&h), ["Goal", "Fear"]);
    click(&mut h, "Undo");
    assert_eq!(field_names(&h), ["Goal", "Voice", "Fear"]);
}

#[test]
fn field_names_come_from_another_sheet() {
    let mut h = open(begun());
    row(&mut h, "Dr Holt");
    click(&mut h, "Copy fields from…");
    click_role(&mut h, Role::MenuItem, "Suna Tuna");
    assert_eq!(field_names(&h), ["Goal", "Voice", "Secret"], "only what is missing");
    let f = &sheet(&h).fields;
    assert_eq!((f[0].value.as_str(), f[2].value.as_str()), ("Own the last map", ""));
}

#[test]
fn a_dropped_picture_is_added_changed_and_removed() {
    let mut h = open(sample::book());
    let id = session(&h).nav.sheet.unwrap();
    drop_file(&mut h, "/x/notes.pdf", b"no picture".to_vec());
    assert!(book(&h).sheets[&id].image.is_none() && !session(&h).unsaved());
    drop_file(&mut h, "/x/şapka.png", png([90, 140, 180], [40, 80, 60], [30, 40]));
    let image = book(&h).sheets[&id].image.unwrap();
    let asset = &book(&h).assets[&image];
    assert_eq!((asset.name.as_str(), asset.mime.as_str()), ("şapka.png", "image/png"));
    click(&mut h, "Change picture");
    click(&mut h, "Remove picture");
    assert!(book(&h).sheets[&id].image.is_none());
    click(&mut h, "Undo");
    assert_eq!(book(&h).sheets[&id].image, Some(image));
}

#[test]
fn the_scenes_of_a_character_open_with_a_click() {
    let mut h = open(sample::book());
    let scenes = book(&h).scenes();
    row(&mut h, "Ela Tuna");
    assert!(h.query_by_label("First: A key without a door").is_none(), "a short list shows it anyway");
    assert!(h.query_by_label("Point of view: The ferry captain").is_some());
    assert!(h.query_by_label("Point of view: Suna counts the cost").is_none());
    assert!(h.query_by_label("An offer").is_none(), "she is not in it");
    assert!(h.query_by_label("İlyas, 3 scenes").is_some());
    click_role(&mut h, Role::Link, "Low tide");
    assert_eq!((session(&h).nav.view, session(&h).nav.node), (View::Write, Some(scenes[6])));
}

#[test]
fn company_and_relations_lead_on() {
    let mut h = open_as(sample::book(), vec2(1280.0, 1400.0), ThemeKind::Light, false);
    row(&mut h, "Ela Tuna");
    click(&mut h, "Dr Holt, wants the map");
    assert_eq!(sheet(&h).name, "Dr Holt");
    click(&mut h, "Open the chart");
    assert_eq!(session(&h).nav.view, View::Relations);
}

#[test]
fn deleting_says_where_it_is_used_and_can_be_undone() {
    let mut h = open(sample::book());
    let before = book(&h).clone();
    row(&mut h, "Ela Tuna");
    row_menu(&mut h, "Ela Tuna", "Delete…");
    assert!(h.query_by_label_contains("in 6 scenes and on the chart with 4 relations").is_some());
    click(&mut h, "Cancel");
    assert_eq!(plan(&h), without_days(&before));
    press(&mut h, Modifiers::NONE, Key::Delete);
    assert!(h.query_by_label("Cancel").is_none(), "only while the list has the keyboard");
    row(&mut h, "Ela Tuna");
    press(&mut h, Modifiers::NONE, Key::Delete);
    click(&mut h, "Delete");
    let b = book(&h);
    b.check();
    assert!(!b.sheets.values().any(|s| s.name == "Ela Tuna"));
    assert_eq!(sheet(&h).name, "İlyas", "the next one is open");
    click(&mut h, "Undo");
    assert_eq!(plan(&h), without_days(&before));
    assert_eq!(sheet(&h).name, "Ela Tuna", "and she is back on screen");
}

#[test]
fn an_unused_sheet_goes_at_once_and_a_copy_stands_alone() {
    let mut h = open(begun());
    row_menu(&mut h, "İlyas", "Duplicate");
    assert_eq!(sheet(&h).name, "İlyas (copy)");
    assert_eq!(sheet(&h).fields.len(), 2);
    assert_eq!(book(&h).sheets.len(), 8);
    row_menu(&mut h, "İlyas (copy)", "Delete…");
    assert_eq!(book(&h).sheets.len(), 7);
    assert!(h.query_by_label_contains("Undo brings it back").is_some());
}

#[test]
fn the_keyboard_walks_searches_and_renames() {
    let mut h = open(sample::book());
    press(&mut h, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(sheet(&h).name, "Ela Tuna");
    press(&mut h, Modifiers::NONE, Key::End);
    assert_eq!(sheet(&h).name, "Suna Tuna");
    write(&mut h, "ferry");
    assert_eq!(rows(&h), ["İlyas"], "found by the tagline");
    press(&mut h, Modifiers::NONE, Key::Enter);
    assert_eq!(sheet(&h).name, "İlyas");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert_eq!(rows(&h).len(), 4);
    press(&mut h, Modifiers::NONE, Key::Enter);
    press(&mut h, Modifiers::COMMAND, Key::A);
    write(&mut h, "Kaptan");
    assert_eq!(sheet(&h).name, "Kaptan");
    press(&mut h, Modifiers::COMMAND, Key::N);
    write(&mut h, "Yeni");
    assert_eq!((sheet(&h).name.as_str(), book(&h).sheets.len()), ("Yeni", 8));
}

#[test]
fn turkish_names_are_sorted_and_found_the_turkish_way() {
    let mut b = Book::new("", "", Language::Turkish);
    for name in ["İlyas", "Çağla", "Işık", "Cem", "Şule", "Suna"] {
        b.add_sheet(SheetKind::Character, name);
    }
    let mut h = open(b);
    assert_eq!(rows(&h), ["Cem", "Çağla", "Işık", "İlyas", "Suna", "Şule"]);
    write(&mut h, "ış");
    assert_eq!(rows(&h), ["Işık"]);
}

#[test]
fn labels_are_made_on_a_page_and_filter_the_list() {
    let mut h = open(sample::book());
    row(&mut h, "Dr Holt");
    click(&mut h, "Add: Labels");
    write(&mut h, "Şüpheli");
    click(&mut h, "Create “Şüpheli”");
    press(&mut h, Modifiers::NONE, Key::Escape);
    assert_eq!(sheet(&h).labels.len(), 1);
    click(&mut h, "Filter by label");
    click_role(&mut h, Role::MenuItem, "Şüpheli");
    assert_eq!(rows(&h), ["Dr Holt"]);
    // A new sheet is never hidden by the filter.
    press(&mut h, Modifiers::COMMAND, Key::N);
    assert_eq!(rows(&h).len(), 5);
}

#[test]
fn a_sheet_asked_for_elsewhere_opens_on_its_tab() {
    let mut h = open(sample::book());
    let (sea, ela) = (named(book(&h), "Open sea"), named(book(&h), "Ela Tuna"));
    write(&mut h, "holt");
    let ask = |h: &mut Ui, id| {
        // What the app does for `Command::OpenSheet`.
        let nav = &mut session_mut(h).nav;
        (nav.sheet, nav.view) = (Some(id), View::World);
        h.run_steps(4);
    };
    ask(&mut h, sea);
    assert_eq!(rows(&h), ["Kızılada harbour", "Open sea", "The lighthouse"]);
    ask(&mut h, ela);
    assert_eq!(rows(&h).len(), 4);
    click_role(&mut h, Role::Tab, "Threads");
    ask(&mut h, ela);
    assert_eq!((sheet(&h).name.as_str(), rows(&h).len()), ("Ela Tuna", 4), "also the one from before");
    // One that is gone: the first is shown instead.
    ask(&mut h, SheetId(9999));
    assert!(session(&h).nav.sheet.is_some_and(|id| book(&h).sheets.contains_key(&id)));
}

#[test]
fn the_write_view_opens_a_sheet_here() {
    let mut h = open(sample::book());
    session_mut(&mut h).nav.view = View::Write;
    h.run_steps(4);
    click(&mut h, "Show something beside it");
    click_role(&mut h, Role::MenuItem, "The lighthouse");
    h.get_by_label("Open in World").scroll_to_me();
    h.run_steps(6);
    click(&mut h, "Open in World");
    assert_eq!((session(&h).nav.view, sheet(&h).name.as_str()), (View::World, "The lighthouse"));
    assert!(rows(&h).contains(&"Open sea".to_owned()), "on the tab with the places");
}

#[test]
fn the_figures_of_one_scene_and_of_several_have_their_words() {
    for (n, scenes, words) in [(1, "scene", "word"), (2, "scenes", "words")] {
        let mut b = Book::new("Kış", "", Language::Turkish);
        let line: loom_core::PlotlineId = b.new_id();
        b.plotlines.insert(line, loom_core::Named { name: "Işık".into(), color: Rgb::nth(1) });
        let chapter = b.children(b.first())[0];
        b.add_node(chapter, usize::MAX, NodeKind::Scene, "Kar").unwrap();
        for s in b.scenes().into_iter().take(n) {
            b.node_mut(s).plotlines.insert(line);
        }
        let first = b.scenes()[0];
        b.node_mut(first).text = vec!["kar"; n].join(" ").as_str().into();
        let mut h = open(b);
        click_role(&mut h, Role::Tab, "Threads");
        row(&mut h, "Işık");
        assert!(h.query_by_label(scenes).is_some(), "{n} {scenes}");
        assert!(h.query_by_label(words).is_some(), "{n} {words}");
    }
}

#[test]
fn plotlines_and_labels() {
    let mut h = open(sample::book());
    click_role(&mut h, Role::Tab, "Threads");
    assert_eq!(rows(&h), ["The debt", "The missing island", "The sisters", "Clue", "Turning point"]);
    row(&mut h, "The sisters");
    let line = |h: &Ui| book(h).plotlines.values().find(|p| p.name.contains("sisters")).unwrap().clone();
    click(&mut h, "Colour 8");
    assert_eq!(line(&h).color, Rgb::nth(7));
    press(&mut h, Modifiers::NONE, Key::F2);
    press(&mut h, Modifiers::NONE, Key::End);
    write(&mut h, "!");
    assert!(line(&h).name.contains('!'));
    row_menu(&mut h, "Clue", "Delete…");
    assert!(h.query_by_label_contains("in 2 scenes").is_some());
    click(&mut h, "Delete");
    assert_eq!(book(&h).labels.len(), 1);
    assert!(book(&h).scenes().iter().all(|s| book(&h).node(*s).labels.len() <= 1));
    click(&mut h, "New label");
    write(&mut h, "Araştır");
    row_menu(&mut h, "Araştır", "Delete…");
    assert_eq!(book(&h).labels.len(), 1, "unused: no question");
    click(&mut h, "Undo");
    assert_eq!(book(&h).labels.len(), 2);
    row(&mut h, "The debt");
    click_role(&mut h, Role::Link, "Low tide");
    assert_eq!(session(&h).nav.view, View::Write);
}

fn big_book() -> Book {
    let mut b = Book::new("Uzun", "", Language::Turkish);
    let photo: Arc<[u8]> = png([200, 160, 120], [90, 70, 60], [60, 80]).into();
    let people: Vec<_> = (0..150)
        .map(|i| {
            let id = b.add_sheet(SheetKind::Character, &format!("Kişi {i}"));
            let image = b.add_asset("foto.png", "image/png", photo.clone());
            b.sheet_mut(id).unwrap().image = Some(image);
            id
        })
        .collect();
    let chapter = b.children(b.first())[0];
    for i in 0..600 {
        let id = b.add_node(chapter, usize::MAX, NodeKind::Scene, &format!("Sahne {i}")).unwrap();
        b.node_mut(id).characters = [people[0], people[i % 150]].into();
    }
    b
}

#[test]
fn many_sheets_draw_only_the_rows_on_screen() {
    let mut h = open(big_book());
    assert!(rows(&h).len() < 15);
    assert_eq!(rows(&h)[1], "Kişi 1");
    press(&mut h, Modifiers::NONE, Key::End);
    assert!(rows(&h).contains(&"Kişi 149".to_owned()), "scrolled along");
    press(&mut h, Modifiers::NONE, Key::Home);
    assert!(h.get_all_by_role(Role::Link).count() < 30, "not all 600 scenes at first");
    let label = "Show all 600 scenes";
    h.get_by_label(label).scroll_to_me();
    h.run_steps(20);
    click(&mut h, label);
    assert!(h.get_all_by_role(Role::Link).count() < 60, "and only what is visible after that");
}

#[test]
fn very_long_and_missing_names_fit_a_small_window() {
    let mut b = sample::book();
    let ela = named(&b, "Ela Tuna");
    let long = "Çokuzunbirisim ".repeat(20);
    let s = b.sheet_mut(ela).unwrap();
    (s.name, s.tagline) = (long.trim().into(), long.clone());
    s.fields[0] = Field { name: long.clone(), value: long.repeat(5) };
    s.image = Some(AssetId(4711));
    b.add_sheet(SheetKind::Character, "");
    b.chart = Arc::new(Chart {
        relations: vec![Relation {
            id: RelationId(1),
            from: ela,
            to: SheetId(4712),
            kind: RelationKind::Love,
            label: String::new(),
            span: Span::default(),
        }],
        ..Chart::default()
    });
    let mut h = open_as(b, vec2(820.0, 560.0), ThemeKind::Light, false);
    assert!(rows(&h).contains(&"Without a name".to_owned()));
    row(&mut h, long.trim());
    h.run_steps(5);
    for n in h.get_all_by_role(Role::Button) {
        assert!(n.rect().right() <= 820.5, "{:?} is cut off", n.accesskit_node().label());
    }
}

// --- pictures ------------------------------------------------------------------------------

fn rich_book() -> Book {
    let mut b = sample::book();
    let ela = named(&b, "Ela Tuna");
    let light = named(&b, "The lighthouse");
    for (id, sky, ground, size) in [
        (ela, [150, 180, 190], [70, 60, 80], [900, 1200]),
        (light, [230, 170, 120], [60, 80, 100], [1600, 900]),
        (named(&b, "İlyas"), [120, 160, 200], [40, 70, 90], [600, 600]),
    ] {
        let image = b.add_asset("picture.png", "image/png", png(sky, ground, size).into());
        b.sheet_mut(id).unwrap().image = Some(image);
    }
    let labels: Vec<_> = b.labels.keys().copied().collect();
    let s = b.sheet_mut(ela).unwrap();
    s.labels.insert(labels[0]);
    let more = [
        (
            "Appearance",
            "Ink on her left hand, always. Wears her father’s coat, which is two sizes too large, and never the hood.",
        ),
        ("Secret", "She has redrawn one coastline from memory and sold it as a survey."),
    ];
    s.fields.extend(more.map(|(n, v)| Field { name: n.into(), value: v.into() }));
    s.notes = "She counts steps when she is afraid. Forty-one from the door to the lamp.\nDoes not say “home”; says “the lighthouse”, until the last chapter.".into();
    let s = b.sheet_mut(light).unwrap();
    s.tagline = "Eleven rooms, nine of them leak".into();
    s.fields = vec![
        Field { name: "Where it is".into(), value: "At the northern end of Kızılada".into() },
        Field {
            name: "Sounds and smells".into(),
            value: "Paraffin, wet rope, a door that never quite closes".into(),
        },
    ];
    let note = b.add_sheet(SheetKind::Note, "Tides and currents");
    b.sheet_mut(note).unwrap().notes = "Low tide lasts about an hour.".into();
    b.add_sheet(SheetKind::Character, "Deniz");
    b
}

/// Takes one picture after `at` has gone where it should be.
fn shoot(name: &str, theme: ThemeKind, size: Vec2, at: impl Fn(&mut Ui)) {
    shoot_book(name, theme, size, rich_book(), at);
}
fn shoot_book(name: &str, theme: ThemeKind, size: Vec2, book: Book, at: impl Fn(&mut Ui)) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let mut h = open_as(book, size, theme, true);
    at(&mut h);
    // Pictures are read beside the screen.
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.run_steps(1);
    }
    h.run_steps(20);
    h.render().unwrap().save(dir.join(format!("world-{name}-{theme:?}.png"))).unwrap();
}
fn shoot_theme(theme: ThemeKind) {
    let normal = vec2(1280.0, 800.0);
    shoot("ela", theme, normal, |h| row(h, "Ela Tuna"));
    shoot("empty", theme, normal, |h| row(h, "Deniz"));
    shoot("place", theme, normal, |h| {
        click_role(h, Role::Tab, "Places");
        row(h, "The lighthouse");
    });
    shoot("threads", theme, normal, |h| {
        click_role(h, Role::Tab, "Threads");
        row(h, "The missing island");
    });
    shoot("small", theme, vec2(820.0, 560.0), |h| row(h, "Ela Tuna"));
    shoot_book("series", theme, normal, sample::series(), |h| row(h, "Suna Tuna"));
    shoot_book("series-plot", theme, normal, sample::series(), |h| {
        click_role(h, Role::Tab, "Threads");
        row(h, "The missing island");
    });
    shoot_book("huge", theme, normal, sample::huge(5), |_| {});
    shoot_book("none", theme, normal, Book::default(), |_| {});
}

// `cargo test -p storyloom --test world -- --ignored` writes target/shots/world-*.png,
// one test per theme so that they are taken at the same time.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn shots_light() {
    shoot_theme(ThemeKind::Light);
}
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn shots_dark() {
    shoot_theme(ThemeKind::Dark);
}
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn shots_parchment() {
    shoot_theme(ThemeKind::Parchment);
}
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn shots_of_special_moments() {
    let (theme, normal) = (ThemeKind::Light, vec2(1280.0, 800.0));
    shoot("tall", theme, vec2(1440.0, 1300.0), |h| row(h, "Ela Tuna"));
    shoot("note", theme, normal, |h| {
        click_role(h, Role::Tab, "Notes");
        row(h, "Tides and currents");
    });
    shoot("delete", theme, normal, |h| row_menu(h, "Ela Tuna", "Delete…"));
    shoot("drag", theme, normal, |h| {
        row(h, "Ela Tuna");
        let from = h.get_by_label("Move Secret").rect().center();
        mouse(h, from, true);
        h.event(Event::PointerMoved(from - vec2(-20.0, 60.0)));
        h.run_steps(1);
        h.event(Event::PointerMoved(from - vec2(-60.0, 165.0)));
    });
    shoot("colour", theme, normal, |h| {
        row(h, "Ela Tuna");
        click(h, "Colour");
    });
}
