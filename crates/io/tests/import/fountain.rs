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
