//! Excel workbooks that once lost rows or were too much for the memory.

use super::*;

const TITLE: &[u8] = include_bytes!("title.xlsx");
/// Written by LibreOffice.
const COMMENTS: &[u8] = include_bytes!("comments.xlsx");

/// A workbook with one sheet, given as its shared texts, the XML of its rows and merged cells.
fn xlsx(strings: &[&str], rows: &str, merged: &str) -> Vec<u8> {
    let strings: String = strings.iter().map(|s| format!("<si><t>{s}</t></si>")).collect();
    let sheet =
        format!("<worksheet><sheetData>{rows}</sheetData><mergeCells>{merged}</mergeCells></worksheet>");
    workbook(&format!("<sst>{strings}</sst>"), &sheet)
}
fn workbook(strings: &str, sheet: &str) -> Vec<u8> {
    workbook_with(strings, sheet, &[])
}
/// Also takes parts that belong to the sheet, each with name, kind and content.
fn workbook_with(strings: &str, sheet: &str, parts: &[(&str, &str, &str)]) -> Vec<u8> {
    const KIND: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let link = |kind: &str, to: &str| {
        format!("<Relationships><Relationship Id='r1' Type='{KIND}/{kind}' Target='{to}'/></Relationships>")
    };
    let book = format!(
        "<workbook xmlns:r='{KIND}'><sheets><sheet name='Sayfa1' sheetId='1' r:id='r1'/></sheets></workbook>"
    );
    let links: String = (parts.iter().enumerate())
        .map(|(i, (name, kind, _))| {
            format!("<Relationship Id='c{i}' Type='{KIND}/{kind}' Target='../{name}'/>")
        })
        .collect();
    let mut files = vec![
        ("_rels/.rels".to_owned(), link("officeDocument", "xl/workbook.xml")),
        ("xl/workbook.xml".into(), book),
        ("xl/_rels/workbook.xml.rels".into(), link("worksheet", "worksheets/sheet1.xml")),
        ("xl/sharedStrings.xml".into(), strings.into()),
        ("xl/worksheets/sheet1.xml".into(), sheet.into()),
        ("xl/worksheets/_rels/sheet1.xml.rels".into(), format!("<Relationships>{links}</Relationships>")),
    ];
    files.extend(parts.iter().map(|(name, _, content)| (format!("xl/{name}"), (*content).into())));
    zip(&files.iter().map(|(name, content)| (name.as_str(), content.as_bytes())).collect::<Vec<_>>())
}
fn cell(at: &str, text: &str) -> String {
    format!("<c r='{at}' t='inlineStr'><is><t>{text}</t></is></c>")
}
/// Rows with these cells from A on; an empty text is no cell.
fn rows(rows: &[&[&str]]) -> String {
    let line = |(i, r): (usize, &&[&str])| {
        let cells = r.iter().zip('A'..).filter(|c| !c.0.is_empty());
        let cells: String = cells.map(|(t, c)| cell(&format!("{c}{}", i + 1), t)).collect();
        format!("<row r='{}'>{cells}</row>", i + 1)
    };
    rows.iter().enumerate().map(line).collect()
}
fn table(lines: &[&[&str]]) -> (Sheet, Vec<String>) {
    let mut book = read_xlsx(&xlsx(&[], &rows(lines), "")).unwrap();
    (book.sheets.remove(0), book.left_out.remove(0))
}
fn too_big(bytes: &[u8]) -> bool {
    read_xlsx(bytes).is_err_and(|e| e == Problem::TooBig)
}
/// "XFD" for 16383.
fn letters(mut n: usize) -> String {
    let mut out = String::new();
    loop {
        out.insert(0, char::from(b'A' + (n % 26) as u8));
        if n < 26 {
            return out;
        }
        n = n / 26 - 1;
    }
}

#[test]
fn names_above_the_first_wide_row_are_kept() {
    let (sheet, left_out) = table(&[&["Ayşe"], &["Mehmet"], &["Zeynep", "doktor"]]);
    assert_eq!(sheet.header, ["A", "B"]);
    assert_eq!(sheet.rows, [["Ayşe", ""], ["Mehmet", ""], ["Zeynep", "doktor"]]);
    assert!(left_out.is_empty());
    // Many notes in one column, and names of columns only far below.
    let mut notes = vec![["Bir not.", ""]; 149];
    notes.push(["Ad", "Yaş"]);
    let notes: Vec<&[&str]> = notes.iter().map(|r| &r[..]).collect();
    let (sheet, left_out) = table(&notes);
    assert_eq!((sheet.rows.len(), left_out.len()), (150, 0));
}

#[test]
fn a_first_row_that_may_be_a_person_is_kept() {
    let (sheet, _) = table(&[&["Ayşe", "ressam"], &["Mehmet", "doktor"]]);
    assert_eq!(sheet.header, ["A", "B"]);
    assert_eq!(sheet.rows, [["Ayşe", "ressam"], ["Mehmet", "doktor"]]);
}

#[test]
fn a_title_above_the_column_names_is_left_out_and_said() {
    let (sheet, left_out) = table(&[&[], &["Tuz Yolu – Karakterler"], &[], &["Ad", "Yaş"], &["Işıl", "42"]]);
    assert_eq!(
        (sheet.header, sheet.rows),
        (vec!["Ad".into(), "Yaş".into()], vec![vec!["Işıl".into(), "42".into()]])
    );
    assert_eq!(left_out, ["Tuz Yolu – Karakterler"]);
    let book = read_xlsx(TITLE).unwrap();
    assert_eq!(
        (&book.sheets[0].header[..], book.sheets[0].rows.len()),
        (&["Ad", "Yaş", "Meslek"].map(String::from)[..], 2)
    );
    assert!(book.left_out[0].len() == 1 && book.left_out[0][0].starts_with("Tuz Yolu – Karakterler ve"));
    let (sheet, left_out) = table(&[&["Kahraman", "Meslek", "Göz rengi"], &["Işıl", "ressam", "ela"]]);
    assert_eq!((sheet.header[0].as_str(), sheet.rows.len(), left_out.len()), ("Kahraman", 1, 0));
}

#[test]
fn a_sheet_with_hundreds_of_merged_cells_is_read() {
    let mut lines = vec![vec!["Bölüm".to_owned(), "Sahne".into()]];
    let mut merged = String::new();
    for i in 0..200 {
        let row = 2 + i * 3;
        lines.push(vec![format!("Bölüm {i}"), "a".into()]);
        lines.extend([vec![String::new(), "b".into()], vec![String::new(), "c".into()]]);
        merged += &format!("<mergeCell ref='A{row}:A{}'/>", row + 2);
    }
    let lines: Vec<Vec<&str>> = lines.iter().map(|r| r.iter().map(String::as_str).collect()).collect();
    let lines: Vec<&[&str]> = lines.iter().map(|r| &r[..]).collect();
    let sheet = read_xlsx(&xlsx(&[], &rows(&lines), &merged)).unwrap().sheets.remove(0);
    assert_eq!(sheet.rows.len(), 600);
    for (i, r) in sheet.rows.iter().enumerate() {
        assert_eq!(r[0], format!("Bölüm {}", i / 3));
    }
}

#[test]
fn text_that_many_cells_share_does_not_fill_the_memory() {
    let long = "x".repeat(1 << 20);
    let cells: String =
        (1..=150).map(|r| format!("<row r='{r}'><c r='A{r}' t='s'><v>0</v></c></row>")).collect();
    assert!(too_big(&xlsx(&[&long], &cells, "")));
    let below: String =
        (2..=150).map(|r| format!("<row r='{r}'>{}</row>", cell(&format!("B{r}"), "b"))).collect();
    let first = format!("<row r='1'>{}</row>", cell("A1", &long));
    assert!(too_big(&xlsx(&[], &(first + &below), "<mergeCell ref='A1:A1048576'/>")));
}

#[test]
fn endless_merged_cells_do_not_hang() {
    let lines: String =
        (1..=3000).map(|r| format!("<row r='{r}'>{}</row>", cell(&format!("A{r}"), "a"))).collect();
    assert!(too_big(&xlsx(&[], &lines, &"<mergeCell ref='A1:A1048576'/>".repeat(3000))));
}

#[test]
fn a_few_cells_far_apart_do_not_fill_the_memory() {
    let diagonal: String = (0..3000)
        .map(|i| format!("<row r='{0}'>{1}</row>", i + 1, cell(&format!("{}{}", letters(i), i + 1), "a")))
        .collect();
    assert!(too_big(&xlsx(&[], &diagonal, "")));
}

#[test]
fn a_workbook_that_ends_in_the_middle_is_an_error() {
    let strings = "<sst><si><t>Işıl</t></si></sst>";
    let sheet = "<worksheet><sheetData><row r='1'><c r='A1' t='s'><v>0</v></c></row></sheetData>";
    assert_eq!(read_xlsx(&workbook(strings, sheet)).unwrap().sheets[0].rows, [["Işıl"]]);
    for (cut, _) in sheet.char_indices() {
        assert!(read_xlsx(&workbook(strings, &sheet[..cut])).is_err(), "{}", &sheet[..cut]);
    }
    for (cut, _) in strings.char_indices() {
        assert!(read_xlsx(&workbook(&strings[..cut], sheet)).is_err(), "{}", &strings[..cut]);
    }
}

#[test]
fn comments_on_cells_come_along() {
    let book = read_xlsx(COMMENTS).unwrap();
    let sheet = &book.sheets[0];
    assert_eq!(sheet.header, ["Ad", "Yaş", ""]);
    assert_eq!(sheet.rows[0], ["Işıl", "42", "Yaş: İkinci kitapta 43 oluyor\nDoğum günü kışın"]);
    assert_eq!(sheet.rows[1], ["Can", "17", ""]);
    assert_eq!(book.left_out[0], ["Yaş: İlk kitabın başında"]);
    assert_eq!(guess_mapping(sheet).columns[2], Column::Notes);
}

/// The form Excel writes: the author in front, and conversations a second time in a newer part.
#[test]
fn comments_as_excel_writes_them() {
    let old = "<comments><authors><author>Elif Kaya</author><author>tc={1}</author></authors><commentList>
        <comment ref='B2' authorId='0'><text><r><rPr><b/></rPr><t>Elif Kaya:</t></r><r><t xml:space='preserve'>
she lies &amp; knows it</t></r></text></comment>
        <comment ref='A3' authorId='1'><text><t>[Threaded comment] Your version of Excel … Comment: dies?</t></text></comment>
        <comment ref='C5' authorId='0'><text><t>beside nothing</t></text></comment></commentList></comments>";
    let new = "<ThreadedComments><threadedComment ref='A3' id='{1}'><text>dies?</text></threadedComment>
        <threadedComment ref='A3' id='{2}' parentId='{1}'><text>No, in book two</text></threadedComment></ThreadedComments>";
    let cells =
        rows(&[&["Chapter", "The debt", "The sisters"], &["1", "Signed", ""], &["2", "", "They meet"]]);
    let sheet = format!("<worksheet><sheetData>{cells}</sheetData></worksheet>");
    let parts = [
        ("comments1.xml", "comments", old),
        ("threadedComments/threadedComment1.xml", "threadedComment", new),
    ];
    let sheet = read_xlsx(&workbook_with("<sst/>", &sheet, &parts)).unwrap().sheets.remove(0);
    assert_eq!(sheet.header, ["Chapter", "The debt", "The sisters", ""]);
    assert_eq!(
        sheet.rows,
        [
            ["1", "Signed", "", "The debt: she lies & knows it"],
            ["2", "", "They meet", "Chapter: dies?\nNo, in book two"],
            ["", "", "", "The sisters: beside nothing"]
        ]
    );
    // It is still a plot map, and the comments are no plotline.
    let plotline = |s: &str| Column::Plotline(s.into());
    assert_eq!(
        guess_mapping(&sheet).columns,
        [Column::Chapter, plotline("The debt"), plotline("The sisters"), Column::Notes]
    );
}

/// Chapter, title, date, place, people; then name, age, role, goal, notes.
const TABLES: [(&str, [&str; 5], [&str; 5]); 22] = [
    (
        "Szenen",
        ["Kapitel", "Szene", "Datum", "Ort", "Figuren"],
        ["Name", "Alter", "Rolle", "Ziel", "Notizen"],
    ),
    ("Scènes", ["Chapitre", "Scène", "Date", "Lieu", "Personnages"], ["Nom", "Âge", "Rôle", "But", "Notes"]),
    (
        "Escenas",
        ["Capítulo", "Escena", "Fecha", "Lugar", "Personajes"],
        ["Nombre", "Edad", "Papel", "Objetivo", "Notas"],
    ),
    (
        "Cenas",
        ["Capítulo", "Cena", "Data", "Lugar", "Personagens"],
        ["Nome", "Idade", "Papel", "Objetivo", "Notas"],
    ),
    (
        "Scene",
        ["Capitolo", "Scena", "Data", "Luogo", "Personaggi"],
        ["Nome", "Età", "Ruolo", "Obiettivo", "Note"],
    ),
    ("Scene", ["Capitol", "Scenă", "Dată", "Loc", "Personaje"], ["Nume", "Vârstă", "Rol", "Scop", "Note"]),
    (
        "Scènes",
        ["Hoofdstuk", "Scène", "Datum", "Plaats", "Personages"],
        ["Naam", "Leeftijd", "Rol", "Doel", "Notities"],
    ),
    (
        "Scener",
        ["Kapitel", "Scen", "Datum", "Plats", "Karaktärer"],
        ["Namn", "Ålder", "Roll", "Mål", "Anteckningar"],
    ),
    (
        "Scener",
        ["Kapittel", "Scene", "Dato", "Sted", "Karakterer"],
        ["Navn", "Alder", "Rolle", "Mål", "Notater"],
    ),
    (
        "Kohtaukset",
        ["Luku", "Kohtaus", "Päivämäärä", "Paikka", "Hahmot"],
        ["Nimi", "Ikä", "Rooli", "Tavoite", "Muistiinpanot"],
    ),
    (
        "Sceny",
        ["Rozdział", "Scena", "Data", "Miejsce", "Postacie"],
        ["Imię", "Wiek", "Rola", "Cel", "Notatki"],
    ),
    (
        "Scény",
        ["Kapitola", "Scéna", "Datum", "Místo", "Postavy"],
        ["Jméno", "Věk", "Role", "Cíl", "Poznámky"],
    ),
    (
        "Adegan",
        ["Bab", "Adegan", "Tanggal", "Tempat", "Tokoh"],
        ["Nama", "Umur", "Peran", "Tujuan", "Catatan"],
    ),
    (
        "Cảnh",
        ["Chương", "Cảnh", "Ngày", "Địa điểm", "Nhân vật"],
        ["Tên", "Tuổi", "Vai trò", "Mục tiêu", "Ghi chú"],
    ),
    (
        "Σκηνές",
        ["Κεφάλαιο", "Σκηνή", "Ημερομηνία", "Τόπος", "Χαρακτήρες"],
        ["Όνομα", "Ηλικία", "Ρόλος", "Στόχος", "Σημειώσεις"],
    ),
    (
        "Сцены",
        ["Глава", "Сцена", "Дата", "Место", "Персонажи"],
        ["Имя", "Возраст", "Роль", "Цель", "Заметки"],
    ),
    ("Сцени", ["Розділ", "Сцена", "Дата", "Місце", "Персонажі"], ["Ім’я", "Вік", "Роль", "Мета", "Нотатки"]),
    (
        "المشاهد",
        ["الفصل", "المشهد", "التاريخ", "المكان", "الشخصيات"],
        ["الاسم", "العمر", "الدور", "الهدف", "ملاحظات"],
    ),
    ("दृश्य", ["अध्याय", "दृश्य", "तारीख", "स्थान", "पात्र"], ["नाम", "उम्र", "भूमिका", "लक्ष्य", "टिप्पणियाँ"]),
    ("장면", ["장", "장면", "날짜", "장소", "등장인물"], ["이름", "나이", "역할", "목표", "메모"]),
    ("シーン", ["章", "シーン", "日付", "場所", "登場人物"], ["名前", "年齢", "役割", "目標", "メモ"]),
    ("场景", ["章节", "场景", "日期", "地点", "人物"], ["姓名", "年龄", "角色", "目标", "备注"]),
];

#[test]
fn tables_in_every_language() {
    use Column::*;
    for (name, plot, people) in TABLES {
        let (mut sheet, _) = table(&[&plot, &["1", "x", "1943", "y", "Ela"]]);
        for name in [name, "Tabelle1"] {
            sheet.name = name.into();
            let guess = guess_mapping(&sheet);
            assert_eq!(guess.target, Target::Scenes, "{plot:?}");
            assert_eq!(guess.columns, [Chapter, Name, When, Place, Characters], "{plot:?}");
        }
        let (sheet, _) = table(&[&people, &["Ela", "42", "x", "y", "z"]]);
        assert_eq!(sheet.header, people);
        let guess = guess_mapping(&sheet);
        assert_eq!(guess.target, Target::Sheets(SheetKind::Character), "{people:?}");
        let field = |i: usize| Field(people[i].into());
        assert_eq!(guess.columns, [Name, field(1), field(2), field(3), Notes], "{people:?}");
    }
}

#[test]
fn a_person_with_the_name_of_a_column_stays_a_person() {
    // "Dan" and "Tag" are days in other languages, "Ora" an hour.
    for first in [["Dan", "painter"], ["Ora", "sailor"], ["Mesto", "ressam"]] {
        let (sheet, _) = table(&[&first, &["Can", "doktor"]]);
        assert_eq!(sheet.rows.len(), 2, "{first:?}");
    }
    let (sheet, _) = table(&[&["Ad", "Yaş", "Ten", "Notlar"], &["Can", "1,5", "a", "b"]]);
    assert_eq!(guess_mapping(&sheet).columns[2], Column::Field("Ten".into()));
}

#[test]
fn numbers_have_the_comma_of_their_language() {
    let cell = |head: &[&str]| {
        let row = "<row r='2'><c r='A2'><v>1.5</v></c></row>";
        read_xlsx(&xlsx(&[], &(rows(&[head]) + row), "")).unwrap().sheets[0].rows[0][0].clone()
    };
    assert_eq!(cell(&["Größe", "Name", "Alter"]), "1,5");
    assert_eq!(cell(&["Height", "Name", "Age"]), "1.5");
    assert_eq!(cell(&["身長", "名前"]), "1.5");
}

/// Excel does not know it, but texts from other programs bring it along.
#[test]
fn the_sign_of_a_footnote_does_not_come_from_a_cell() {
    let lines = rows(&[&["Ad", "Notlar"], &["Ela\u{fffc}", "Uzun\u{fffc} boylu"]]);
    let comment = "<comments><commentList><comment ref='B2'><text><t>Emin\u{fffc} misin?</t></text></comment></commentList></comments>";
    let sheet = format!("<worksheet><sheetData>{lines}</sheetData></worksheet>");
    let parts = [("comments1.xml", "comments", comment)];
    let book = read_xlsx(&workbook_with("<sst/>", &sheet, &parts)).unwrap();
    assert_eq!(book.sheets[0].rows, [["Ela", "Uzun boylu", "Notlar: Emin misin?"]]);
}
