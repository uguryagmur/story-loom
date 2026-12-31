//! A short book in each of the 24 languages, typed without styles and read as plain text.

use super::*;

/// Part, two chapters, an epilogue.
const BOOKS: [(&str, [&str; 4]); 22] = [
    ("Arabic", ["الجزء الأول", "الفصل الأول: البحر", "الفصل الثاني", "الخاتمة"]),
    ("Chinese", ["第一部", "第一章 海", "第二章", "尾声"]),
    ("Czech", ["První část", "Kapitola první: Moře", "2. kapitola", "Epilog"]),
    ("Dutch", ["Deel een", "Hoofdstuk 1: Zee", "Tweede hoofdstuk", "Epiloog"]),
    ("Finnish", ["Ensimmäinen osa", "1. luku: Meri", "Toinen luku", "Epilogi"]),
    ("French", ["Première partie", "Chapitre premier : La mer", "Chapitre II", "Épilogue"]),
    ("German", ["Erster Teil", "Erstes Kapitel: Meer", "Kapitel zwei", "Epilog"]),
    ("Greek", ["Μέρος πρώτο", "Κεφάλαιο 1: Θάλασσα", "Κεφάλαιο Δεύτερο", "Επίλογος"]),
    ("Hindi", ["पहला भाग", "अध्याय एक: समुद्र", "अध्याय २", "उपसंहार"]),
    ("Indonesian", ["Bagian Satu", "Bab 1: Laut", "Bab Kedua", "Epilog"]),
    ("Italian", ["Parte prima", "Capitolo primo: Mare", "Capitolo due", "Epilogo"]),
    ("Japanese", ["第一部", "第１章　海", "第二話", "エピローグ"]),
    ("Korean", ["제1부", "제1장 바다", "2장", "에필로그"]),
    ("Norwegian", ["Første del", "Kapittel 1: Hav", "Andre kapittel", "Epilog"]),
    ("Polish", ["Część pierwsza", "Rozdział pierwszy: Morze", "Rozdział II", "Epilog"]),
    ("Portuguese", ["Primeira parte", "Capítulo um: Mar", "Segundo capítulo", "Epílogo"]),
    ("Romanian", ["Partea întâi", "Capitolul întâi: Marea", "Capitolul al doilea", "Epilog"]),
    ("Russian", ["Часть первая", "Глава первая. Море", "2-я глава", "Эпилог"]),
    ("Spanish", ["Primera parte", "Capítulo primero: Mar", "Capítulo dos", "Epílogo"]),
    ("Swedish", ["Första delen", "Kapitel ett: Hav", "Andra kapitlet", "Epilog"]),
    ("Ukrainian", ["Частина перша", "Розділ перший. Море", "Розділ 2", "Епілог"]),
    ("Vietnamese", ["Phần thứ nhất", "Chương 1: Biển", "Chương hai", "Lời kết"]),
];

#[test]
fn a_book_in_every_language() {
    for (language, [part, one, two, end]) in BOOKS {
        // As in a file with page breaks.
        let source = format!("{part}\n\n{one}\n\nx x x.\n\n{two}\n\ny y y.\n\u{c}{end}\n\nz z z.");
        let m = read_text(source.as_bytes());
        let titles: Vec<&str> = m.chapters.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles.len(), 3, "{language}: {titles:?}");
        assert!(m.chapters[0].part.as_deref() == Some(""), "{language}: {:?}", m.chapters[0].part);
        assert!(
            !titles[0].is_empty() && one.ends_with(titles[0]) && titles[0].len() < one.len(),
            "{language}: {titles:?}"
        );
        assert_eq!(titles[1..], ["", end], "{language}");
        assert_eq!(m.chapters[2].scenes[0].plain(), "z z z.", "{language}");
    }
}
