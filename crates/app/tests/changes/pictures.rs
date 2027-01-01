//! `cargo test -p storyloom --test changes -- --ignored` writes target/shots/for-editor-*.png and
//! changes-*.png.

use super::*;

fn shot(d: &mut Desk, name: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots");
    std::fs::create_dir_all(&dir).unwrap();
    d.h.render().unwrap().save(dir.join(format!("{name}.png"))).unwrap();
}

/// The sample book with the work of an editor in it.
fn edited() -> Book {
    let mut b = sample::book();
    let mut copy = b.for_editor(b.first(), "Ayşe Çınar", false);
    let scenes: Vec<_> = b.scenes().into_iter().filter(|s| b.node(*s).text.word_count() > 20).collect();
    for (i, scene) in scenes.into_iter().take(6).enumerate() {
        let text = copy.node(scene).text.clone();
        let words: Vec<String> = text.para(0).text.split(' ').map(String::from).collect();
        let (from, to) = (2, 3 + i % 3);
        let old = words[from..to].join(" ");
        edit(&mut copy, scene, &old, ["pale and quiet", "", "a long way from home, as ever,"][i % 3]);
    }
    b.bring_in(&copy, "2027-03-14T09:30").unwrap();
    b
}

fn pictures(theme: ThemeKind, name: &str) {
    for (size, small) in [(WIDE, ""), (SMALL, "-small")] {
        let mut d = Desk::with(edited(), size, theme);
        d.fill_in();
        d.click("Make a strong password");
        let top = d.h.get_all_by_label("For an editor").next().unwrap();
        top.scroll_to_me();
        d.h.run_steps(12);
        shot(&mut d, &format!("for-editor-{name}{small}"));
        d.h.get_by_label("Bring in the changes…").scroll_to_me();
        d.h.run_steps(12);
        shot(&mut d, &format!("for-editor-end-{name}{small}"));
        d.go(View::Write);
        d.click("Next change");
        d.click("List of all changes");
        shot(&mut d, &format!("changes-{name}{small}"));

        let (mut d, one, two) = returned_to(size, theme);
        d.session().book.node_mut(one).text = "Liman bambaşka.\nIşık yavaşça söndü.".into();
        d.session().book.trash_node(two);
        d.session().revision += 1;
        d.bring_in("wrong");
        d.until_sees("That was not the right password.");
        shot(&mut d, &format!("changes-password-{name}{small}"));
        d.type_in("Password", PASSWORD);
        d.click("Bring in the changes");
        d.until_sees("The changes are in your book");
        shot(&mut d, &format!("changes-done-{name}{small}"));
    }
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn light() {
    pictures(ThemeKind::Light, "light");
}
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn dark() {
    pictures(ThemeKind::Dark, "dark");
}
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn parchment() {
    pictures(ThemeKind::Parchment, "parchment");
}
