//! Screenplays as text files, and novels that must stay novels.

use super::*;
use loom_core::Screen;

const FILM: &str = "Title: Tuz Yolu\nCredit: yazan\nAuthor: Işıl Şahin\nDraft date: 3.2.2027\nContact:\n\tIşıl\n\tİzmir\n\n\
FADE IN:\n\n# Birinci perde\n\n= Elif eve döner.\n\nİÇ. MUTFAK - GECE #1#\n\nElif *yavaşça* girer. [[Burada yağmur?]]\nIşık yanar.\n\n\
ELİF (O.S.)\n(fısıldar)\nOrada mısın?\n  \n**Anne**?\n\nANNE ^\nBuradayım.\n\n> KESME:\n\n\
.UÇAKTA\n\n!BİR SES\nduyulur.\n\n@McCay\nHello.\n\n~La la la\n\n> SON <\n\n/* Kesilmiş sahne\n\nbaşka */\n\nEXT. BEACH - DAY\n\nWaves.\n";

fn kinds(m: &Manuscript) -> Vec<(Option<Screen>, &str)> {
    let kind = |p: &Para| if let ParaKind::Screen(s) = p.kind { Some(s) } else { None };
    paras(m).into_iter().map(|p| (kind(p), p.text.as_str())).collect()
}

#[test]
fn a_fountain_file_arrives_as_a_screenplay() {
    use Screen::*;
    for m in [read_fountain(FILM.as_bytes()), read_text(FILM.replace('\n', "\r\n").as_bytes())] {
        m.chapters.iter().flat_map(|c| &c.scenes).for_each(|s| s.check());
        assert_eq!((m.title.as_str(), m.author.as_str()), ("Tuz Yolu", "Işıl Şahin"));
        assert_eq!(
            kinds(&m),
            [
                (Transition, "FADE IN:"),
                (Scene, "İÇ. MUTFAK - GECE"),
                (Action, "Elif yavaşça girer."),
                (Action, "Işık yanar."),
                (Character, "ELİF (O.S.)"),
                (Parenthetical, "(fısıldar)"),
                (Dialogue, "Orada mısın?"),
                (Dialogue, "Anne?"),
                (Character, "ANNE"),
                (Dialogue, "Buradayım."),
                (Transition, "KESME:"),
                (Scene, "UÇAKTA"),
                (Action, "BİR SES"),
                (Action, "duyulur."),
                (Character, "McCay"),
                (Dialogue, "Hello."),
                (Action, "La la la"),
                (Action, "SON"),
                (Scene, "EXT. BEACH - DAY"),
                (Action, "Waves."),
            ]
            .map(|(k, t)| (Some(k), t))
        );
        let action = paras(&m).into_iter().find(|p| p.text.starts_with("Elif")).unwrap();
        assert_eq!(with_style(action, Style::ITALIC), ["yavaşça"]);
        assert_eq!(paras(&m).iter().find(|p| p.text == "SON").unwrap().align, Align::Center);
        assert_eq!(m.chapters.last().unwrap().title, "Birinci perde");
        assert_eq!(said(&m), ["Elif eve döner.", "Burada yağmur?", "Kesilmiş sahne\n\nbaşka"]);
        let details = ["credit: yazan", "draft date: 3.2.2027", "contact: Işıl İzmir"];
        assert!(m.notes.contains(&Notice::DetailsLeftOut(details.map(String::from).into())), "{:?}", m.notes);
    }
}

#[test]
fn a_printed_screenplay_arrives_with_whole_paragraphs() {
    let far = |n: usize, s: &str| format!("{}{s}\n", " ".repeat(n));
    let film = [
        "1. INT. KITCHEN - DAY 1\n\nElif stands at the window and looks at the\nsea.\n\n".into(),
        far(20, "ELIF"),
        far(15, "(softly)"),
        far(10, "It is late, and nobody"),
        far(10, "comes."),
        "\n".into(),
        far(45, "CUT TO:"),
        "\n2. EXT. STREET - NIGHT 2\n\n".into(),
        far(20, "ANNE"),
        far(10, "Wait."),
    ];
    let texts = [
        "INT. KITCHEN - DAY",
        "Elif stands at the window and looks at the sea.",
        "ELIF",
        "(softly)",
        "It is late, and nobody comes.",
        "CUT TO:",
        "EXT. STREET - NIGHT",
        "ANNE",
        "Wait.",
    ];
    let m = read_text(film.concat().as_bytes());
    assert_eq!(kinds(&m).into_iter().map(|k| k.1).collect::<Vec<_>>(), texts);
    assert_eq!(m.chapters.iter().map(|c| c.scenes.len()).sum::<usize>(), 2);
}

#[test]
fn novels_are_no_screenplays() {
    let shouting = "KİMSE YOK MU\nDiye bağırdı.\n\nHAYIR\nDedi ses.\n\n".repeat(20);
    let prose = "Elif pencereye gitti ve denize baktı.\nSonra döndü.\n\n".repeat(30);
    let quoted = format!("{prose}INT. KITCHEN - DAY\n\nELIF\nHello.\n\nEXT. STREET\n\nANNE\nBye.\n\n{prose}");
    let doors = "İÇ KAPI\n\nİÇ odada kimse yoktu.\n\nDIŞ KAPI\n\nAçıktı.\n\n".repeat(5);
    for text in [&shouting, &prose, &quoted, &doors] {
        let m = read_text(text.as_bytes());
        assert!(kinds(&m).iter().all(|k| k.0.is_none()), "{text}");
    }
}

#[test]
fn broken_screenplays_never_panic() {
    let film = FILM.as_bytes();
    for end in 0..film.len() {
        read_fountain(&film[..end]);
        read_fountain(&[&film[..end], b"\xFF[[*_/*\\", &film[film.len() - end..]].concat());
    }
    for odd in
        ["", "[[only a note]]", "= only a summary", "# [[x]]", "Title:", "@", ">", "><", ".", "\\", "*\\"]
    {
        let m = read_fountain(odd.as_bytes());
        let words = odd.trim_matches(['[', ']', '=', ' ']);
        assert!(
            !words.starts_with("only") || m.notes == [Notice::LostComment(words.into())],
            "{:?}",
            m.notes
        );
    }
}

/// Lines whose words do not say what they are, in every script.
#[test]
fn an_exported_screenplay_comes_back_with_the_same_lines() {
    use Screen::*;
    let line = |kind, words: &str| Para::of(ParaKind::Screen(kind), words);
    let film = |native: &str| {
        vec![
            line(Scene, "INT. EV - GECE"),
            line(Action, "Yağmur."),
            line(Scene, &format!("“{native}”")),
            line(Scene, "12 KIZGIN ADAM"),
            line(Action, "KAPI ÇALAR:"),
            line(Action, "INT. yazar levhada."),
            line(Action, "#1 numara = @ev a_b_c 2*3*4 \\*"),
            line(Action, "Date: yarın"),
            line(Action, "...ve > sonra"),
            line(Character, native),
            line(Dialogue, "#merhaba"),
            line(Dialogue, "= mi?"),
            line(Dialogue, "(güler)"),
            line(Parenthetical, "(sessizce)"),
            line(Dialogue, "DUR!"),
            line(Character, "ELİF"),
            line(Dialogue, "*Yıldız* ~ _alt_"),
            line(Character, "23"),
            line(Transition, "sonra"),
            line(Transition, "KESME:"),
            Para { align: Align::Center, ..line(Action, "SON") },
        ]
    };
    for (language, native) in [
        (Language::Turkish, "ışıl"),
        (Language::EnglishUs, "McCoy"),
        (Language::Arabic, "ليلى"),
        (Language::Japanese, "花子"),
        (Language::Hindi, "मीरा"),
    ] {
        let mut book = Book::new("Tuz", "Ada", language);
        let (v, chapter, scene) = (book.first(), book.children(book.first())[0], book.scenes()[0]);
        book.node_mut(chapter).title = "Perde".into();
        book.node_mut(scene).text = film(native).into();
        let second = book.add_node(chapter, 1, loom_core::NodeKind::Scene, "").unwrap();
        book.node_mut(second).text = film(native).into();
        let file = loom_io::export::text(&book, v);
        for m in [read_text(file.as_bytes()), read_fountain(file.as_bytes())] {
            m.chapters.iter().flat_map(|c| &c.scenes).for_each(|s| s.check());
            assert_eq!((m.title.as_str(), m.author.as_str(), m.chapters.len()), ("Tuz", "Ada", 1), "{file}");
            assert_eq!(m.chapters[0].title, "Perde");
            let all: Vec<Para> = [film(native), film(native)].concat();
            let wanted = all.iter().map(|p| match p.kind {
                ParaKind::Screen(s @ (Scene | Character | Transition)) => {
                    (Some(s), loom_core::lang::upper(language, &p.text))
                }
                ParaKind::Screen(s) => (Some(s), p.text.clone()),
                _ => unreachable!(),
            });
            let got = kinds(&m).into_iter().map(|(k, t)| (k, t.to_owned())).collect::<Vec<_>>();
            assert_eq!(got, wanted.collect::<Vec<_>>(), "{file}");
            assert_eq!(paras(&m).last().unwrap().align, Align::Center);
        }
    }
}

/// The slowest of these once took a minute.
#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_many_notes() {
    for piece in ["/*", "[[", "/* a */", "[[a]]", "[[a]]b", "[[a]] b ", "[[a /* b\n", "x /*\n\n"] {
        let source = format!("INT. EV\n\n{}\n\n[[ /* */", piece.repeat(100_000));
        let start = std::time::Instant::now();
        assert!(!read_fountain(source.as_bytes()).chapters.is_empty());
        println!("{piece:?}: {:?}", start.elapsed());
        assert!(start.elapsed().as_secs_f32() < 1.5, "{piece:?}: {:?}", start.elapsed());
    }
}

/// No sign makes a scene of them, but they must not become a chapter or a comment.
#[test]
fn a_scene_that_begins_with_a_sign_stays_in_the_story() {
    let mut book = Book::new("Tuz", "Ada", Language::Turkish);
    let scene = book.scenes()[0];
    let line = |kind, words: &str| Para::of(ParaKind::Screen(kind), words);
    let film = vec![
        line(Screen::Scene, "INT. EV"),
        line(Screen::Character, "ELA"),
        line(Screen::Dialogue, "Gel."),
        line(Screen::Scene, "# SAHİL"),
        line(Screen::Scene, "= DENİZ"),
    ];
    book.node_mut(scene).text = film.into();
    let m = read_text(loom_io::export::text(&book, book.first()).as_bytes());
    let words: Vec<_> = kinds(&m).into_iter().map(|(_, t)| t.to_owned()).collect();
    assert_eq!(words, ["INT. EV", "ELA", "Gel.", "# SAHİL", "= DENİZ"]);
    assert!(m.comments.is_empty());
}
