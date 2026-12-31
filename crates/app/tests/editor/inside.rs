//! Footnotes and tables: written, left, moved, undone.

use super::*;
use egui_kittest::kittest::NodeT;
use std::sync::Arc;

/// A paragraph with a footnote behind every “^”.
fn noted(s: &str, notes: &[&str]) -> Para {
    let mut p = Para::default();
    for (i, part) in s.split('^').enumerate() {
        if i > 0 {
            p.push_note(Arc::new(notes[i - 1].into()), Format::default());
        }
        p.push(part, Format::default());
    }
    p
}
fn table(rows: &[&str], caption: &str) -> Para {
    let rows = rows.iter().map(|r| r.split('|').map(Text::from).collect()).collect();
    Para::table(Table { rows, ..Table::default() }, caption)
}
fn desk(paras: Vec<Para>) -> H {
    open_on(OperatingSystem::Nix, Language::Turkish, vec![paras.into()])
}
/// The lines of the first scene, with footnotes in brackets and tables row by row.
fn lines(h: &H) -> Vec<String> {
    let book = &h.state().session.book;
    book.check();
    h.state().text(0).readable()
}
/// The part of the footnote or cell with the cursor.
fn inside(h: &H) -> Option<Part> {
    match h.state().editor.place()?.0 {
        TextRef::Inner(_, inner) => Some(inner.part),
        _ => None,
    }
}
fn go(h: &mut H, at: Pos) {
    let text = h.state().texts[0];
    h.state_mut().editor.select(text, at..at);
    h.run();
}
fn go_in(h: &mut H, para: usize, part: Part) {
    let TextRef::Scene(id) = h.state().texts[0] else { panic!() };
    h.state_mut().editor.select(TextRef::Inner(id, Inner { para, part }), p(0, 0)..p(0, 0));
    h.run();
}
fn redo(h: &mut H) {
    press(h, Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
}
const TAB: Modifiers = Modifiers::NONE;

#[test]
fn a_footnote_is_written_and_left_with_escape() {
    let mut h = open(&["Işık söndü. Sonra karanlık."]);
    go(&mut h, p(0, "Işık söndü.".len()));
    press(&mut h, Modifiers::COMMAND | Modifiers::ALT, Key::F);
    assert_eq!(inside(&h), Some(Part::Note(0)));
    typed(&mut h, "Şubat");
    assert_eq!(lines(&h), ["Işık söndü. [Şubat] Sonra karanlık."]);
    press(&mut h, Modifiers::COMMAND, Key::A);
    press(&mut h, Modifiers::COMMAND, Key::I);
    let TextRef::Scene(id) = h.state().texts[0] else { panic!() };
    let note = TextRef::Inner(id, Inner { para: 0, part: Part::Note(0) });
    assert!(h.state().session.book.text(note).unwrap().para(0).marks[0].format.style.has(Style::ITALIC));

    keys(&mut h, &[Key::Escape]);
    assert_eq!((inside(&h), head(&h)), (None, p(0, "Işık söndü.".len() + 3)));
    typed(&mut h, "!");
    assert_eq!(lines(&h), ["Işık söndü. [Şubat]! Sonra karanlık."]);
    // Back again, one step after the other, and forth.
    for _ in 0..4 {
        undo(&mut h);
    }
    assert_eq!(lines(&h), ["Işık söndü. Sonra karanlık."]);
    for _ in 0..4 {
        redo(&mut h);
    }
    assert_eq!(lines(&h), ["Işık söndü. [Şubat]! Sonra karanlık."]);
}

#[test]
fn an_empty_footnote_goes_away() {
    let mut h = open(&["Bir iki"]);
    go(&mut h, p(0, 3));
    apply(&mut h, Action::Footnote);
    assert_eq!(h.state().text(0).para(0).notes.len(), 1);
    keys(&mut h, &[Key::Escape]);
    assert_eq!((lines(&h), head(&h)), (vec!["Bir iki".to_owned()], p(0, 3)));
    typed(&mut h, "!");
    assert_eq!(plain(&h), "Bir! iki");
}

#[test]
fn an_empty_footnote_goes_away_wherever_she_goes() {
    let mut h = desk(vec![noted("Bir iki üç^", &["son"]), Para::plain("dört")]);
    // Straight to other words of the same line, which move up.
    go(&mut h, p(0, 3));
    apply(&mut h, Action::Footnote);
    let text = h.state().texts[0];
    let iki = "Bir".len() + 3 + 1;
    h.state_mut().editor.select(text, p(0, iki)..p(0, iki + 3));
    h.run();
    assert_eq!((lines(&h)[0].as_str(), selected(&h).as_str()), ("Bir iki üç [son]", "iki"));
    // Into the next footnote, which then is the first one.
    go(&mut h, p(0, 3));
    apply(&mut h, Action::Footnote);
    go_in(&mut h, 0, Part::Note(1));
    assert_eq!(inside(&h), Some(Part::Note(0)));
    typed(&mut h, "!");
    assert_eq!(lines(&h)[0], "Bir iki üç [!son]");
    // The book is closed.
    go(&mut h, p(1, 0));
    apply(&mut h, Action::Footnote);
    h.state_mut().with(|e, cx, _, _| e.finish(cx));
    assert_eq!(lines(&h)[1], "dört");
}

#[test]
fn a_click_on_the_number_opens_and_one_beside_it_closes() {
    let mut h = desk(vec![noted("Kar yağdı.^ Gece oldu.^", &["bir", "iki"]), Para::plain("Son")]);
    let sign = h.get_by_label("Footnote 2").rect().center();
    h.hover_at(sign);
    h.run_steps(60);
    assert!(h.query_by_label("iki").is_some(), "pointing at a number shows its words");
    click(&mut h, sign);
    assert_eq!(inside(&h), Some(Part::Note(1)));
    typed(&mut h, "!");
    assert_eq!(lines(&h)[0], "Kar yağdı. [bir] Gece oldu. [iki!]");
    wait(&mut h);
    click(&mut h, pos2(400.0, 620.0));
    assert_eq!((inside(&h), head(&h)), (None, p(0, h.state().text(0).para(0).text.len())));
}

#[test]
fn deleting_the_sign_deletes_the_footnote_and_undo_brings_both_back() {
    let mut h = desk(vec![noted("Kar^ yağdı^", &["bir", "iki"])]);
    go(&mut h, p(0, 6));
    keys(&mut h, &[Key::Backspace]);
    assert_eq!(lines(&h), ["Kar yağdı [iki]"]);
    undo(&mut h);
    assert_eq!(lines(&h), ["Kar [bir] yağdı [iki]"]);
    go_in(&mut h, 0, Part::Note(1));
    h.get_by_label("Delete footnote").click();
    h.run();
    assert_eq!(lines(&h), ["Kar [bir] yağdı"]);
    undo(&mut h);
    assert_eq!(lines(&h), ["Kar [bir] yağdı [iki]"]);
}

#[test]
fn numbers_go_on_in_the_next_scene_of_the_chapter() {
    let one: Text = vec![noted("a^ b^", &["x", "y"])].into();
    let two: Text = vec![noted("c^", &["z"])].into();
    let h = open_on(OperatingSystem::Nix, Language::Turkish, vec![one, two]);
    for n in 1..=3 {
        h.get_by_label(&format!("Footnote {n}"));
    }
}

#[test]
fn footnotes_travel_with_copied_and_carried_words() {
    let mut h = desk(vec![noted("Kar^ yağdı", &["bir"]), Para::plain("Son")]);
    let text = h.state().texts[0];
    h.state_mut().editor.select(text, p(0, 0)..p(0, 6));
    h.run();
    h.event(Event::Copy);
    h.step();
    let copied = h.output().platform_output.commands.iter().find_map(|c| match c {
        OutputCommand::CopyText(s) => Some(s.clone()),
        _ => None,
    });
    assert_eq!(copied.as_deref(), Some("Kar [bir]"), "other programs get it in brackets");
    h.run();
    go(&mut h, p(1, 3));
    together(&mut h, [Event::Paste("Kar [bir]".into())]);
    assert_eq!(lines(&h), ["Kar [bir] yağdı", "SonKar [bir]"]);
    // Into a footnote go the words alone.
    go_in(&mut h, 0, Part::Note(0));
    together(&mut h, [Event::Paste("Kar [bir]".into())]);
    assert_eq!(lines(&h)[0], "Kar [Kar [bir]bir] yağdı");
}

#[test]
fn a_footnote_is_carried_with_its_words() {
    let mut h = desk(vec![noted("Kar^ yağdı", &["bir"]), Para::plain("Son")]);
    let text = h.state().texts[0];
    h.state_mut().editor.select(text, p(0, 0)..p(0, 6));
    h.run();
    let sign = h.get_by_label("Footnote 1").rect();
    let from = pos2(sign.left() - 14.0, sign.bottom() + 4.0);
    mouse(&mut h, from, true, Modifiers::NONE);
    // To the end of the second line.
    for step in [vec2(20.0, 10.0), vec2(200.0, 32.0), vec2(300.0, 32.0)] {
        h.hover_at(from + step);
        h.run();
    }
    mouse(&mut h, from + vec2(300.0, 32.0), false, Modifiers::NONE);
    // Spaces are put right, as for any word that is carried.
    assert_eq!(lines(&h), ["yağdı", "Son Kar [bir]"]);
    undo(&mut h);
    assert_eq!(lines(&h), ["Kar [bir] yağdı", "Son"]);
}

#[test]
fn tab_goes_from_cell_to_cell_and_adds_a_row() {
    let mut h = desk(vec![Para::plain("önce"), table(&["a|b", "c|d"], ""), Para::plain("sonra")]);
    go_in(&mut h, 1, Part::Cell(0, 0));
    typed(&mut h, "1");
    press(&mut h, TAB, Key::Tab);
    typed(&mut h, "2");
    press(&mut h, TAB, Key::Tab);
    press(&mut h, TAB, Key::Tab);
    assert_eq!(inside(&h), Some(Part::Cell(1, 1)));
    press(&mut h, TAB, Key::Tab);
    typed(&mut h, "ş");
    assert_eq!(lines(&h), ["önce", "", "1a | b2", "c | d", "ş | ", "sonra"]);
    press(&mut h, Modifiers::SHIFT, Key::Tab);
    assert_eq!(inside(&h), Some(Part::Cell(1, 1)));
    undo(&mut h);
    undo(&mut h);
    assert_eq!(lines(&h), ["önce", "", "1a | b2", "c | d", "sonra"]);
}

#[test]
fn arrows_go_through_a_table_and_leave_it() {
    let mut h = desk(vec![Para::plain("önce"), table(&["a|b", "c|d"], "alt"), Para::plain("sonra")]);
    go(&mut h, p(0, 0));
    keys(&mut h, &[Key::ArrowDown]);
    assert_eq!(inside(&h), Some(Part::Cell(0, 0)));
    keys(&mut h, &[Key::ArrowDown]);
    assert_eq!(inside(&h), Some(Part::Cell(1, 0)));
    keys(&mut h, &[Key::ArrowDown]);
    assert_eq!((inside(&h), head(&h).para), (None, 1), "the caption");
    keys(&mut h, &[Key::ArrowUp, Key::ArrowUp, Key::ArrowUp]);
    assert_eq!((inside(&h), head(&h)), (None, p(0, 0)));
    // Sideways through all cells: a, b, c, d and the caption.
    go(&mut h, p(0, "önce".len()));
    keys(&mut h, &[Key::ArrowRight; 4]);
    assert_eq!((inside(&h), head(&h)), (Some(Part::Cell(0, 1)), p(0, 1)));
    keys(&mut h, &[Key::ArrowRight; 5]);
    assert_eq!((inside(&h), head(&h)), (None, p(1, 0)));
    keys(&mut h, &[Key::ArrowLeft]);
    assert_eq!((inside(&h), head(&h)), (Some(Part::Cell(1, 1)), p(0, 1)));
    keys(&mut h, &[Key::Escape]);
    assert_eq!((inside(&h), head(&h)), (None, p(1, 3)));
}

#[test]
fn rows_and_columns_come_and_go() {
    let mut h = desk(vec![table(&["a|b", "c|d"], ""), Para::plain("son")]);
    let tables = |h: &H| h.state().text(0).para(0).table.clone();
    let menu = |h: &mut H, entry: &str| {
        h.get_by_label("Change the table").click();
        h.run();
        h.get_by_label(entry).click();
        h.run();
    };
    go_in(&mut h, 0, Part::Cell(0, 1));
    menu(&mut h, "Insert row below");
    assert_eq!(
        (lines(&h), inside(&h)),
        (
            vec!["".into(), "a | b".into(), " | ".into(), "c | d".into(), "son".to_owned()],
            Some(Part::Cell(1, 1))
        )
    );
    menu(&mut h, "Delete row");
    menu(&mut h, "Insert column to the left");
    assert_eq!(lines(&h)[1..3], ["a |  | b", "c |  | d"]);
    menu(&mut h, "Delete column");
    menu(&mut h, "First row is a heading");
    assert!(tables(&h).unwrap().header);
    assert_eq!(lines(&h)[1..3], ["a | b", "c | d"]);
    menu(&mut h, "Write a caption");
    typed(&mut h, "Kış");
    assert_eq!(lines(&h)[0], "Kış");
    menu(&mut h, "Delete table");
    assert_eq!(lines(&h), ["son"]);
    undo(&mut h);
    assert_eq!(lines(&h), ["Kış", "a | b", "c | d", "son"]);
}

#[test]
fn a_border_is_dragged_as_one_step() {
    let mut h = desk(vec![table(&["a|b", "c|d"], ""), Para::plain("son")]);
    let border = h.get_by_label("Column width").rect().center();
    mouse(&mut h, border, true, Modifiers::NONE);
    for step in 1..5 {
        h.hover_at(border - vec2(30.0 * step as f32, 0.0));
        h.run();
    }
    mouse(&mut h, border - vec2(120.0, 0.0), false, Modifiers::NONE);
    let shares = h.state().text(0).para(0).table.as_ref().unwrap().shares();
    assert!(shares[0] > 0.25 && shares[0] < 0.4, "{shares:?}");
    undo(&mut h);
    assert!(h.state().text(0).para(0).table.as_ref().unwrap().widths.is_empty());
}

#[test]
fn a_click_puts_the_cursor_into_a_cell() {
    let mut h = desk(vec![table(&["uzun bir söz|b", "c|d"], ""), Para::plain("son")]);
    let border = h.get_by_label("Column width").rect();
    let cell = border.center_top() + vec2(-300.0, 16.0);
    click(&mut h, cell);
    assert_eq!(inside(&h), Some(Part::Cell(0, 0)));
    // The second click of a double click takes the word.
    click(&mut h, cell);
    assert_eq!(selected(&h), "uzun ".trim());
    typed(&mut h, "kısa");
    assert_eq!(lines(&h)[1], "kısa bir söz | b");
    wait(&mut h);
    click(&mut h, border.center_top() + vec2(60.0, 50.0));
    assert_eq!(inside(&h), Some(Part::Cell(1, 1)));
    // One click is enough to write there.
    typed(&mut h, "ş");
    assert_eq!(lines(&h)[2], "c | dş");
}

fn right_click(h: &mut H, pos: Pos2) {
    h.hover_at(pos);
    for pressed in [true, false] {
        let (button, modifiers) = (PointerButton::Secondary, Modifiers::NONE);
        h.event(Event::PointerButton { pos, button, pressed, modifiers });
        h.run();
    }
}

#[test]
fn the_menu_of_the_right_button_works_inside() {
    let mut h = desk(vec![table(&["a|b", "c|d"], ""), noted("Son.^", &["qzxw"])]);
    let border = h.get_by_label("Column width").rect();
    right_click(&mut h, border.center_top() + vec2(60.0, 16.0));
    // The entry has an icon in its name; “Table cell” is where she writes.
    h.get_all_by_label_contains("Table").find(|n| n.accesskit_node().role() == Role::Button).unwrap().click();
    h.run();
    h.get_by_label("Insert row below").click();
    h.run();
    assert_eq!((inside(&h), lines(&h)[2].as_str()), (Some(Part::Cell(1, 1)), " | "));
    typed(&mut h, "ş");
    assert_eq!(lines(&h)[2], " | ş");
    // A word in a footnote that the dictionary does not know.
    let sign = h.get_by_label("Footnote 1").rect().center();
    click(&mut h, sign);
    assert_eq!(inside(&h), Some(Part::Note(0)));
    let head = h.get_all_by_label("Footnote").map(|n| n.rect()).next_back().unwrap();
    right_click(&mut h, head.left_top() + vec2(12.0, 12.0));
    h.get_by_label("Add to dictionary").click();
    h.run();
    assert!(h.state().session.book.dictionary.contains("qzxw"));
    typed(&mut h, "!");
    assert!(lines(&h).last().unwrap().contains('!'), "she goes on writing there");
}

#[test]
fn a_new_table_starts_in_its_first_cell() {
    let mut h = open(&["Bir iki"]);
    go(&mut h, p(0, 3));
    apply(&mut h, Action::Table(2, 3));
    typed(&mut h, "Ad");
    assert_eq!(lines(&h), ["Bir", "", "Ad |  | ", " |  | ", " iki"]);
    assert!(!h.state().editor.can(Action::Table(1, 1)), "no table in a table");
    undo(&mut h);
    undo(&mut h);
    assert_eq!(lines(&h), ["Bir iki"]);
}

#[test]
fn a_selection_takes_a_table_whole() {
    let mut h = desk(vec![Para::plain("önce"), table(&["a|b", "c|d"], "alt"), Para::plain("sonra")]);
    let text = h.state().texts[0];
    h.state_mut().editor.select(text, p(0, 2)..p(2, 2));
    h.run();
    h.event(Event::Copy);
    h.run();
    keys(&mut h, &[Key::Delete]);
    assert_eq!(lines(&h), ["önra"]);
    undo(&mut h);
    assert_eq!(lines(&h), ["önce", "alt", "a | b", "c | d", "sonra"]);
}

#[test]
fn an_arabic_table_runs_from_the_right() {
    let rows = ["القارب|المالك|اليوم", "سحر|خليل|الثلاثاء"];
    let text = vec![table(&rows, ""), Para::plain("الريح")].into();
    let mut h = open_on(OperatingSystem::Nix, Language::Arabic, vec![text]);
    let borders: Vec<_> = h.get_all_by_label("Column width").map(|n| n.rect().center()).collect();
    let y = borders[0].y - 12.0;
    let right = borders.iter().map(|b| b.x).fold(0.0, f32::max);
    click(&mut h, pos2(right + 60.0, y));
    assert_eq!(inside(&h), Some(Part::Cell(0, 0)), "the first column is at the right");
    let button = h.get_by_label("Change the table").rect();
    assert!(button.right() < right, "the button is not over the start of the line above");
    // Left is onward, from cell to cell as within the words.
    keys(&mut h, &[Key::End, Key::ArrowLeft]);
    assert_eq!(inside(&h), Some(Part::Cell(0, 1)));
    h.get_by_label("Change the table").click();
    h.run();
    h.get_by_label("Insert column to the left").click();
    h.run();
    assert_eq!(lines(&h)[1], "القارب | المالك |  | اليوم");
    undo(&mut h);
    // The border beside the first column makes that one wider.
    mouse(&mut h, pos2(right, y), true, Modifiers::NONE);
    for by in [20.0, 60.0] {
        h.hover_at(pos2(right - by, y));
        h.run();
    }
    mouse(&mut h, pos2(right - 60.0, y), false, Modifiers::NONE);
    let shares = h.state().text(0).para(0).table.as_ref().unwrap().shares();
    assert!(shares[0] > shares[2] + 0.05 && shares[1] < shares[2], "{shares:?}");
}

/// Everything at once, in any order, and back again.
#[test]
fn any_series_of_changes_can_be_undone() {
    any_series(Language::Turkish);
}
#[test]
fn any_series_of_changes_can_be_undone_in_arabic() {
    any_series(Language::Arabic);
}
fn any_series(language: Language) {
    let start = || {
        let one = match language {
            Language::Arabic => noted("كان^ الميناء.^", &["منذ", "ريح"]),
            _ => noted("Kar^ yağdı.^", &["bir", "ığüş"]),
        };
        Text::from(vec![one, table(&["a|b", "ج|d"], "alt"), Para::plain("Son “söz”")])
    };
    let mut seed = 11u64;
    let mut next = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    let next_scene = Text::from(vec![noted("İkinci^ sahne", &["üç"])]);
    let mut h = open_on(OperatingSystem::Nix, language, vec![start(), next_scene.clone()]);
    for _ in 0..25 {
        for _ in 0..12 {
            match next(15) {
                0 | 1 => typed(&mut h, "ş"),
                2 => keys(&mut h, &[Key::Enter]),
                3 => keys(&mut h, &[Key::Backspace]),
                4 => keys(&mut h, &[Key::Delete]),
                5 => press(&mut h, TAB, Key::Tab),
                6 => apply(&mut h, Action::Footnote),
                7 => apply(&mut h, Action::Table(1 + next(3), 1 + next(3))),
                8 => keys(&mut h, &[Key::Escape]),
                9 => {
                    let text = h.state().text(0).clone();
                    let para = next(text.paras().len());
                    let at = text.clamp(p(para, next(12)));
                    let end = text.clamp(p(next(text.paras().len()), next(12)));
                    let at_text = h.state().texts[0];
                    h.state_mut().editor.select(at_text, at.min(end)..at.max(end));
                    h.run();
                }
                10 => {
                    keys(&mut h, &[[Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight][next(4)]])
                }
                11 => {
                    h.event(if next(2) == 0 { Event::Cut } else { Event::Copy });
                    h.run();
                }
                12 => {
                    use storyloom::editor::Change::*;
                    let change = [
                        Row { below: true },
                        Column { after: false },
                        RemoveRow,
                        RemoveColumn,
                        Header,
                        Remove,
                    ];
                    apply(&mut h, Action::InTable(change[next(6)]));
                }
                13 => {
                    // Over both scenes, or from the second one to a footnote of the first.
                    let texts = h.state().texts.clone();
                    let end = h.state().text(1).clamp(p(0, next(12)));
                    h.state_mut().editor.select(texts[1], end..end);
                    h.run();
                    press(&mut h, [CMD, CMD | SHIFT][next(2)], Key::Home);
                }
                _ => undo(&mut h),
            }
            h.state().session.book.check();
        }
        while h.state().session.history.undo_label().is_some() {
            undo(&mut h);
        }
        let text = h.state().text(0).clone();
        assert_eq!((&text, h.state().text(1)), (&start(), &next_scene), "undone to the beginning");
    }
}

// --- a screenplay ----------------------------------------------------------------------------

fn play(lines: &[(Screen, &str)]) -> H {
    desk(lines.iter().map(|(k, s)| Para::of(ParaKind::Screen(*k), *s)).collect())
}
fn shape(h: &H) -> Vec<(ParaKind, String)> {
    h.state().text(0).paras().iter().map(|p| (p.kind, p.text.clone())).collect()
}

#[test]
fn a_screenplay_is_written_with_enter_and_tab() {
    let mut h = open(&[""]);
    apply(&mut h, Action::Kind(ParaKind::Screen(Screen::Scene)));
    for line in ["İç. Ev", "Kapı.", "Işıl", "Kim o?"] {
        typed(&mut h, line);
        keys(&mut h, &[Key::Enter]);
    }
    typed(&mut h, "Ali");
    press(&mut h, TAB, Key::Tab);
    typed(&mut h, "alçak");
    keys(&mut h, &[Key::Enter]);
    typed(&mut h, "Benim.");
    use Screen::{Character, Dialogue, Parenthetical, Scene};
    let want = [
        (Scene, "İç. Ev"),
        (Screen::Action, "Kapı."),
        (Character, "Işıl"),
        (Dialogue, "Kim o?"),
        (Character, "Ali"),
        (Parenthetical, "(alçak)"),
        (Dialogue, "Benim."),
    ];
    assert_eq!(shape(&h), want.map(|(k, s)| (ParaKind::Screen(k), s.to_owned())));
}

#[test]
fn a_name_that_was_typed_before_is_offered() {
    let lines = [
        (Screen::Character, "Işıl"),
        (Screen::Dialogue, "Kim o?"),
        (Screen::Character, "İpek"),
        (Screen::Dialogue, "Ben."),
        (Screen::Character, ""),
    ];
    let mut h = play(&lines);
    go(&mut h, p(4, 0));
    assert!(h.query_by_label("Işıl").is_some() && h.query_by_label("İpek").is_some());
    // Turkish letters: “i” finds İpek and not Işıl.
    typed(&mut h, "i");
    assert!(h.query_by_label("Işıl").is_none());
    press(&mut h, TAB, Key::Tab);
    assert_eq!(shape(&h)[4].1, "İpek");
    keys(&mut h, &[Key::Enter]);
    assert_eq!(shape(&h)[5].0, ParaKind::Screen(Screen::Dialogue));
    // With the arrows, and not at all with Escape.
    undo(&mut h);
    undo(&mut h);
    go(&mut h, p(3, 0));
    go(&mut h, p(4, 0));
    keys(&mut h, &[Key::ArrowDown, Key::Enter]);
    assert_eq!(shape(&h)[4].1, "Işıl");
    let mut h = play(&lines);
    go(&mut h, p(4, 0));
    keys(&mut h, &[Key::Escape]);
    assert!(h.query_by_label("Işıl").is_none());
    typed(&mut h, "Işı");
    keys(&mut h, &[Key::Enter]);
    assert_eq!(shape(&h)[4].1, "Işı", "what she typed stays");
}

#[test]
fn a_novel_knows_nothing_of_a_screenplay() {
    let mut h = open(&["Işıl"]);
    go(&mut h, p(0, "Işıl".len()));
    press(&mut h, TAB, Key::Tab);
    keys(&mut h, &[Key::Enter]);
    typed(&mut h, "I");
    assert_eq!(shape(&h), [(ParaKind::Body, "Işıl".to_owned()), (ParaKind::Body, "I".to_owned())]);
    assert!(h.query_by_label("Işıl").is_none());
}
