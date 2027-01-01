use super::*;
use crate::{Book, Language, NodeId, SheetId, SheetKind, TextRef};

fn book(language: Language, scenes: &[&str]) -> (Book, Vec<NodeId>) {
    let mut b = Book::new("", "", language);
    let first = b.scenes()[0];
    let chapter = b.parent(first).unwrap();
    let mut ids = vec![first];
    for i in 1..scenes.len() {
        ids.push(b.add_node(chapter, i, crate::NodeKind::Scene, "").unwrap());
    }
    for (id, text) in ids.iter().zip(scenes) {
        *b.text_mut(TextRef::Scene(*id)).unwrap() = (*text).into();
    }
    (b, ids)
}
fn read(language: Language, names: &[(&str, SheetKind)], text: &str) -> Vec<(String, Sure)> {
    let (mut b, ids) = book(language, &[text]);
    names.iter().for_each(|(n, k)| _ = b.add_sheet(*k, n));
    let found = Names::new(&b).read(&b.node(ids[0]).text);
    found.into_iter().map(|(id, sure)| (b.sheets[&id].name.clone(), sure)).collect()
}
fn sure(name: &str, sure: Sure) -> Vec<(String, Sure)> {
    vec![(name.into(), sure)]
}
use Language::{EnglishUs as En, Turkish as Tr};
use SheetKind::{Character as Who, Place as Where};

#[test]
fn who_does_something_is_there() {
    let elif = [("Elif Yılmaz", Who)];
    let t = "Elif opened the door. “Come,” said Elif.";
    assert_eq!(read(En, &elif, t), sure("Elif Yılmaz", Sure::Certain));
    let t = "Elif kapıyı açtı. “Gel,” dedi Elif. Kimse Elif’i duymadı.";
    assert_eq!(read(Tr, &elif, t), sure("Elif Yılmaz", Sure::Certain));
}

#[test]
fn who_is_only_talked_or_thought_about_is_not() {
    let elif = [("Elif", Who)];
    assert_eq!(read(En, &elif, "“Elif opened the door, and Elif ran,” he said."), []);
    assert_eq!(read(En, &elif, "He thought of Elif. He missed Elif."), sure("Elif", Sure::Named));
    assert_eq!(
        read(Tr, &elif, "Kerem hep Elif’i düşündü. Elif gelmedi. Elif yoktu."),
        sure("Elif", Sure::Named)
    );
    assert_eq!(read(Tr, &elif, "“Elif kapıyı açtı,” dedi adam."), []);
    assert_eq!(read(En, &elif, "He waited, and Elif never came. Elif called."), sure("Elif", Sure::Named));
}

#[test]
fn a_word_at_the_start_of_a_sentence_is_not_a_name() {
    let deniz = [("Deniz", Who)];
    assert_eq!(read(Tr, &deniz, "Deniz sakindi. Deniz maviydi. Kıyıda deniz kokuyordu."), []);
    assert_eq!(read(En, &[("Rose", Who)], "Rose petals fell. A rose lay there."), []);
}

#[test]
fn a_shared_or_longer_name_is_nobody_known() {
    let two = [("Elif Yılmaz", Who), ("Elif Kaya", Who)];
    assert_eq!(read(En, &two, "Then Elif sat. Elif stood."), []);
    let both = read(En, &two, "Then came Elif Kaya. Elif Kaya sat down.\nElif Kaya sighed.");
    assert_eq!(both, sure("Elif Kaya", Sure::Certain));
    assert_eq!(read(En, &[("Deniz", Who)], "He met Deniz Kaya. He met Deniz Kaya again."), []);
}

#[test]
fn a_scene_is_where_the_only_place_is() {
    let places = [("Kadıköy", Where), ("Salt Harbour", Where)];
    assert_eq!(read(Tr, &places, "Sabah Kadıköy’de yağmur vardı."), sure("Kadıköy", Sure::Certain));
    assert_eq!(read(En, &places, "They met in Salt Harbour at noon."), sure("Salt Harbour", Sure::Certain));
    assert_eq!(read(En, &places, "He dreamt of Salt Harbour."), sure("Salt Harbour", Sure::Named));
    let two = read(En, &places, "In Salt Harbour he thought of Kadıköy.");
    assert!(two.len() == 2 && two.iter().all(|f| f.1 == Sure::Named), "{two:?}");
}

#[test]
fn without_telling_capitals_nothing_is_certain() {
    let t = read(Language::German, &[("Wolf", Who)], "Da sah Wolf den Wald. Wolf lachte.");
    assert_eq!(t, sure("Wolf", Sure::Named));
}

#[test]
fn what_the_author_takes_out_stays_out() {
    let (mut b, ids) = book(En, &["Elif sat down.\nThen she saw it, and Elif stood."]);
    let elif = b.add_sheet(Who, "Elif");
    assert_eq!(fill_all(&mut b, false), 1);
    assert!(b.node(ids[0]).characters.contains(&elif));
    b.node_mut(ids[0]).characters.clear();
    assert_eq!(fill_all(&mut b, false), 0);
    assert!(b.node(ids[0]).characters.is_empty());
    b.remove_sheet(elif);
    assert!(b.node(ids[0]).filled.is_empty());
}

const ENGLISH: &str = "Mara Lind opened the gate. Behind her stood Jonas. “Come,” said Mara.
Mara was thirty-four years old. Jonas nodded. He had met Mara in Norwick, and in Norwick it rained.
In Norwick nobody was surprised. “I know,” said Jonas. Mara’s brother Jonas, a fisherman, waited. On Monday they left Norwick.
Then Jonas laughed. The King was in Norwick. Everyone in the House of Lords knew the King.";

#[test]
fn new_names_come_with_what_the_text_says() {
    let (b, _) = book(En, &[ENGLISH]);
    let found = suggest(&b);
    let names: Vec<_> = found.iter().map(|f| (f.name.as_str(), f.kind)).collect();
    assert_eq!(names.len(), 3, "{names:?}");
    for who in [("Mara Lind", Who), ("Jonas", Who), ("Norwick", Where)] {
        assert!(names.contains(&who), "{names:?}");
    }
    let of = |name: &str| found.iter().find(|f| f.name == name).unwrap();
    assert_eq!(of("Mara Lind").facts[0].value, "34");
    assert_eq!(of("Mara Lind").facts[0].says, "Mara was thirty-four years old.");
    assert_eq!(of("Mara Lind").kin[0].word, "brother");
    assert_eq!(of("Jonas").facts[0].value, "fisherman");
}

const TURKISH: &str = "Elif kapıyı açtı. “Gel,” dedi Elif. Kemal Bey içeri girdi. Otuz dört yaşındaki Elif gülümsedi.
Elif’in kardeşi Kerem bekledi. “Olur,” dedi Kerem. Sonra Kerem’i gördüler. Balıkçı Kerem’e baktı.
Ayvalık’ta yağmur vardı. Ayvalık’ta kimse yoktu. Yazın Ayvalık’a dönerlerdi. Masada Kemal Bey vardı, Kemal Bey sustu.
Kerem balıkçıydı. Pazartesi günü İngilizce konuştular.";

#[test]
fn turkish_names_come_without_their_endings() {
    let (b, _) = book(Tr, &[TURKISH]);
    let found = suggest(&b);
    let mut names: Vec<_> = found.iter().map(|f| (f.name.as_str(), f.kind)).collect();
    names.sort_by_key(|n| n.0);
    assert_eq!(names, [("Ayvalık", Where), ("Elif", Who), ("Kemal", Who), ("Kerem", Who)]);
    let of = |name: &str| found.iter().find(|f| f.name == name).unwrap();
    assert_eq!((of("Elif").facts[0].value.as_str(), of("Elif").kin[0].word.as_str()), ("34", "kardeşi"));
    assert_eq!(of("Kerem").facts[0].value, "balıkçı");
}

#[test]
fn what_is_accepted_is_in_sheets_scenes_and_chart() {
    let (mut b, ids) = book(En, &[ENGLISH, "Nobody was there."]);
    let found = suggest(&b);
    let fields = |kind| crate::templates::fields(kind, |s| s.split("##").next().unwrap());
    let name = |about| match about {
        About::Age => "Age".to_owned(),
        About::Occupation => "Occupation".to_owned(),
    };
    let done = accept(&mut b, &found, false, fields, name);
    assert_eq!((done.characters, done.places, done.scenes), (2, 1, 1));
    assert_eq!(done.facts, 3);
    let sheet = |name: &str| -> SheetId { *b.sheets.iter().find(|(_, s)| s.name == name).unwrap().0 };
    let n = b.node(ids[0]);
    assert_eq!(n.characters, [sheet("Mara Lind"), sheet("Jonas")].into());
    assert_eq!(n.place, Some(sheet("Norwick")));
    assert_eq!(b.sheets[&sheet("Mara Lind")].fields[0].value, "34");
    assert_eq!(b.chart.relations.len(), 1);
    b.check();
    assert_eq!(suggest(&b).iter().filter(|f| f.sheet.is_none()).count(), 0, "nothing is asked twice");
}

#[test]
fn two_ages_are_none() {
    let (b, _) = book(
        En,
        &["Ann was ten years old. Ann was twenty years old. Ann sat. He saw Ann. He saw Ann. Ann ran."],
    );
    let found = suggest(&b);
    assert_eq!(found[0].facts, []);
}

#[test]
fn a_memory_is_not_the_scene() {
    let nell = [("Nell", Who)];
    let t = "He thought of Nell at his age. Nell climbed out of the window. Nell walked away.\nHe saw Nell.";
    assert_eq!(read(En, &nell, t), sure("Nell", Sure::Named));
    let t = "Yıllar önce Nil de buradaydı. Nil oturdu. Nil ağladı.\nNil gelse otururdu. Nil hep otururdu.";
    assert_eq!(read(Tr, &[("Nil", Who)], t), sure("Nil", Sure::Named));
}

#[test]
fn a_voice_on_the_phone_is_not_there() {
    let t = "The phone rang. “Yes?” said Ann.\nAnn sat down.\nAnn opened the window.\n“It is me,” said Tom. He heard Tom breathe.";
    let found = read(En, &[("Ann", Who), ("Tom", Who)], t);
    assert_eq!(found, [("Ann".into(), Sure::Certain), ("Tom".into(), Sure::Named)]);
}

#[test]
fn a_name_with_a_hyphen_is_one_name() {
    let t = "“Come,” said Anne-Marie. Anne-Marie sat down.\nThen Anne-Marie Dupont laughed. “No,” said Anne-Marie.";
    let (b, _) = book(En, &[t]);
    assert_eq!(suggest(&b).iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Anne-Marie Dupont"]);
    assert_eq!(read(En, &[("Anne", Who)], t), []);
    assert_eq!(
        read(En, &[("Anne-Marie", Who)], "“Come,” said Anne-Marie. Anne-Marie sat."),
        sure("Anne-Marie", Sure::Certain)
    );
}

#[test]
fn a_family_shares_its_name() {
    let t = "Mr. Calloway sat down.\n“Well,” said Mr. Calloway.\nMrs. Calloway stood by the door.";
    assert_eq!(read(En, &[("Hope Calloway", Who)], t), [], "her father is not Hope");
    let both = read(En, &[("Mr Calloway", Who), ("Mrs Calloway", Who)], t);
    assert_eq!(both, [("Mr Calloway".into(), Sure::Certain), ("Mrs Calloway".into(), Sure::Named)]);
}

#[test]
fn a_place_somebody_remembers_is_not_the_scene() {
    let places = [("Norwick", Where), ("Kadıköy", Where)];
    let named = |name| sure(name, Sure::Named);
    assert_eq!(read(En, &places, "Ann had been happy in Norwick."), named("Norwick"));
    assert_eq!(read(En, &places, "The doctor in Norwick was old."), named("Norwick"));
    assert_eq!(read(En, &places, "It rained.\nIn Norwick it was warm."), named("Norwick"));
    assert_eq!(read(Tr, &places, "Kadıköy’de bir kızı vardı."), named("Kadıköy"));
    assert_eq!(read(Tr, &places, "Kadıköy’de yaşayan adam sustu."), named("Kadıköy"));
}

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_a_long_series() {
    use std::{hint::black_box, time::Instant};
    // Five thick novels, with 150 people and a scene of 3,000 words.
    let text = ENGLISH.repeat(8);
    let (mut b, ids) = book(En, &vec![text.as_str(); 1500]);
    *b.text_mut(TextRef::Scene(ids[0])).unwrap() = ENGLISH.repeat(40).as_str().into();
    let words: usize = b.scenes().iter().map(|id| b.node(*id).text.plain().split_whitespace().count()).sum();
    let start = Instant::now();
    black_box(suggest(&b));
    let suggested = start.elapsed();
    (0..150).for_each(|i| _ = b.add_sheet(Who, &format!("Person{i} Family{i}")));
    b.add_sheet(Who, "Mara Lind");
    let once = || {
        let start = Instant::now();
        black_box(Names::new(&b).missing(b.node(ids[0])));
        start.elapsed()
    };
    let typing = (0..20).map(|_| once()).min().unwrap();
    let start = Instant::now();
    fill_all(&mut b, true);
    let filled = start.elapsed();
    println!("{words} words: suggested in {suggested:?}, filled in {filled:?}, one scene {typing:?}");
    assert!(typing.as_secs_f32() < 0.01 && suggested.as_secs_f32() < 4.0 && filled.as_secs_f32() < 1.0);
}
