use super::*;
use crate::export::pdf::fonts::Family;

use loom_core::{Format, Language};

const BODY: Type = Type { face: Face::new(Family::Garamond), size: 11.0, track: 0.0 };
const TURKISH: &str = "Gece yarısına doğru İstanbul'daki eski konağın penceresinden bakan Ayşe, \
    karanlığın içinde kıpırdayan gölgeyi fark etti; yüreği ağzına geldi. “Kim var orada?” diye \
    fısıldadı, ama sesi rüzgârın uğultusunda kayboldu. Merdivenlerden aşağıya inerken \
    parmaklarının titrediğini hissediyordu — çocukluğundan beri böylesine korkmamıştı.";

fn setting(width: f32, goal: Goal, align: Align) -> Setting {
    Setting { room: Room { width, insets: vec![14.0] }, ..Setting::new(BODY, width, goal, align) }
}
/// The words again, with hyphens at line ends taken out.
fn read(lines: &[Line]) -> String {
    let mut out = String::new();
    for l in lines {
        let mut end = None;
        for s in &l.spans {
            if end.is_some_and(|e| s.x - e > 0.5) {
                out.push(' ');
            }
            out.push_str(&s.word.text);
            end = Some(s.x + s.width);
        }
        if l.divided {
            out.pop();
        } else if !out.ends_with(['—', '\'']) || l.spans.len() < 2 {
            out.push(' ');
        }
    }
    out.trim_end().into()
}

#[test]
fn no_word_is_lost_and_no_line_is_too_wide() {
    let fonts = Fonts::new(Language::Turkish, &[]).unwrap();
    let para = Para::plain(TURKISH);
    let squeeze = |s: &str| s.replace(char::is_whitespace, "");
    for width in [40.0, 75.0, 120.0, 200.0, 303.0, 500.0] {
        for goal in [Goal::Justify, Goal::Ragged] {
            let lines = set(&fonts, &para, &setting(width, goal, Align::Left));
            assert_eq!(squeeze(&read(&lines)), squeeze(TURKISH), "{width}");
            for l in &lines {
                let hang = l.spans.last().unwrap().word.hang.1 * BODY.size;
                assert!(l.end() - hang <= width + 0.3, "{} in {width}", l.end() - hang);
            }
        }
    }
}

#[test]
fn justified_lines_end_at_the_margin() {
    let fonts = Fonts::new(Language::Turkish, &[]).unwrap();
    let lines = set(&fonts, &Para::plain(TURKISH), &setting(303.0, Goal::Justify, Align::Auto));
    for l in &lines[..lines.len() - 1] {
        let hang = l.spans.last().unwrap().word.hang.1 * BODY.size;
        assert!((l.end() - hang - 303.0).abs() < 0.2, "{}", l.end() - hang);
    }
    assert!((lines[0].spans[0].x - 14.0).abs() < 0.01);
}

/// Paragraphs of random words, spaces, dashes and formats at random widths.
#[test]
fn every_sign_of_any_paragraph_is_in_its_lines_once() {
    const WORDS: [&str; 16] = [
        "a",
        "ve",
        "İstanbul'da",
        "“Kim",
        "orada?”",
        "yes,",
        "extraordinary",
        "çocukluğundan",
        "—",
        "–",
        "well-known",
        "1943",
        "https://ornek.com/yol",
        "Muvaffakiyetsizleştiricileştiriveremeyebileceklerimizdenmişsinizcesine",
        "so\u{ad}fa",
        "👩‍🚀",
    ];
    const SPACES: [&str; 8] = [" ", " ", " ", "\u{a0}", "\u{202f}", "", "\u{2028}", "\t"];
    let signs = |s: &str| -> String {
        s.chars().filter(|c| !c.is_whitespace() && !matches!(c, '-' | '\u{ad}')).collect()
    };
    let mut seed = 1u64;
    let mut random = |below: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize % below
    };
    for language in [Language::Turkish, Language::EnglishUs] {
        let fonts = Fonts::new(language, &[]).unwrap();
        for round in 0..3000 {
            let mut para = Para::default();
            // Some paragraphs have no place at all where a line may end.
            let spaces = if round % 3 == 0 { &SPACES[3..6] } else { &SPACES[..] };
            for _ in 0..=random(24) {
                let style = if random(4) == 0 { Marks(random(32) as u8) } else { Marks::default() };
                para.push(WORDS[random(WORDS.len())], Format { style, ..Format::default() });
                para.push(spaces[random(spaces.len())], Format::default());
            }
            let width = 30.0 + random(3000) as f32 / 10.0;
            let goal = [Goal::Justify, Goal::Ragged, Goal::Balance][random(3)];
            let lines = set(&fonts, &para, &setting(width, goal, Align::Left));
            let got: String = lines.iter().flat_map(|l| &l.spans).map(|s| s.word.text.as_str()).collect();
            assert_eq!(signs(&got), signs(&para.text), "{width} {goal:?} {:?}", para.text);
            for l in &lines {
                let hang = l.spans.last().map_or(0.0, |s| s.word.hang.1 * BODY.size);
                let wide = l.end() - hang - width;
                // Letters that are kerned or joined count in proportion until the line is set.
                assert!(wide < 1.0, "{wide} too wide in {width} {goal:?}: {:?}", para.text);
            }
        }
    }
}

#[test]
fn a_word_longer_than_the_line_is_divided() {
    let fonts = Fonts::new(Language::EnglishUs, &[]).unwrap();
    let text = format!("So {} there.", "a".repeat(300));
    for goal in [Goal::Justify, Goal::Ragged, Goal::Balance] {
        let lines = set(&fonts, &Para::plain(&text), &setting(120.0, goal, Align::Left));
        assert!(lines.iter().all(|l| l.end() < 124.0), "{goal:?}");
        assert_eq!(read(&lines).matches('a').count(), 300);
    }
}

#[test]
fn a_letter_wider_than_the_line_does_no_harm() {
    let fonts = Fonts::new(Language::EnglishUs, &[]).unwrap();
    let lines = set(&fonts, &Para::plain("Wide words"), &setting(4.0, Goal::Justify, Align::Auto));
    assert_eq!(read(&lines).replace(' ', ""), "Widewords");
}

#[test]
fn spaces_and_line_breaks() {
    let fonts = Fonts::new(Language::EnglishUs, &[]).unwrap();
    let at = |text: &str| set(&fonts, &Para::plain(text), &setting(300.0, Goal::Justify, Align::Auto));
    assert_eq!(read(&at("  two \t  words ")), "two words");
    assert_eq!(at("one\ntwo\n").len(), 2);
    assert!(at("").is_empty() && at(" \n ").is_empty());
    assert!(at("\u{200d}").is_empty());
}

#[test]
fn formats_change_the_face_and_not_the_place() {
    let fonts = Fonts::new(Language::EnglishUs, &[]).unwrap();
    let mut para = Para::plain("un");
    para.push("believ", Format { style: Marks::ITALIC.with(Marks::UNDERLINE, true), ..Format::default() });
    para.push("able", Format { style: Marks::BOLD, ..Format::default() });
    let lines = set(&fonts, &para, &setting(300.0, Goal::Justify, Align::Auto));
    let spans = &lines[0].spans;
    assert_eq!(spans.len(), 3);
    assert!(spans[1].kind.face.italic && spans[1].underlined() && spans[2].kind.face.bold);
    assert!((spans[0].x + spans[0].width - spans[1].x).abs() < 0.01);
}

#[test]
fn right_and_centre() {
    let fonts = Fonts::new(Language::EnglishUs, &[]).unwrap();
    let mut s = setting(300.0, Goal::Ragged, Align::Right);
    s.room.insets.clear();
    let right = set(&fonts, &Para::plain("Yours"), &s);
    assert!((right[0].end() - 300.0).abs() < 0.01);
    s.align = Align::Center;
    let l = &set(&fonts, &Para::plain("Yours"), &s)[0];
    assert!((l.end() + l.spans[0].x - 300.0).abs() < 0.01);
}

#[test]
fn a_foreign_title_starts_where_all_others_do() {
    let arabic = Fonts::new(Language::Arabic, &[]).unwrap();
    assert_eq!(as_book(&arabic, "Chapter 1", Align::Left), Align::Right);
    assert_eq!(as_book(&arabic, "الفصل 1", Align::Left), Align::Left);
    assert_eq!(as_book(&arabic, "Chapter 1", Align::Center), Align::Center);
}
