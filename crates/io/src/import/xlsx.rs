//! Character notes and plot maps kept in Excel.

use super::archive::{Archive, damaged, too_big};
use super::dates::{self, Moment};
use super::words::{self, fold, squeeze};
use crate::IoError;
use calamine::{Data, DataRef, Reader, SheetType, Xlsx};
use loom_core::SheetKind;
use std::{collections::BTreeMap, io::Cursor};

const MAX_CELLS: usize = 2_000_000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Workbook {
    pub sheets: Vec<Sheet>,
}
/// One worksheet as text. The first row holds the column names; empty rows are gone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub name: String,
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// What the rows of a worksheet become.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Sheets(SheetKind),
    Scenes,
    Skip,
}

/// What a column of the table means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Skip,
    /// Name of a sheet, or title of a scene.
    Name,
    /// Tagline of a sheet, or synopsis of a scene.
    Summary,
    Notes,
    /// Sheets: a field with this name. Scenes: a line "name: value" in the notes.
    Field(String),
    // Scenes only:
    Chapter,
    When,
    Place,
    /// Names split at commas, semicolons and line breaks. Missing characters are added.
    Characters,
    Pov,
    Plotlines,
    Keywords,
    /// A plot map laid out as a grid: every filled cell of this column is a scene of its own on
    /// this plotline. If the book has a character with this name, the scene is about them.
    Plotline(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mapping {
    pub target: Target,
    pub columns: Vec<Column>,
}

pub fn read_xlsx(bytes: &[u8]) -> Result<Workbook, IoError> {
    Archive::open(bytes, "Excel (.xlsx)")?.check()?;
    let mut book = Xlsx::new(Cursor::new(bytes)).map_err(damaged)?;
    let names: Vec<String> = book
        .sheets_metadata()
        .iter()
        .filter(|s| s.typ == SheetType::WorkSheet)
        .map(|s| s.name.clone())
        .collect();
    let mut left = MAX_CELLS;
    let mut grids = vec![];
    for name in names {
        let mut cells: Vec<((u32, u32), Data)> = vec![];
        let mut reader = book.worksheet_cells_reader(&name).map_err(damaged)?;
        while let Some(cell) = reader.next_cell().map_err(damaged)? {
            if !matches!(cell.get_value(), DataRef::Empty) {
                left = left.checked_sub(1).ok_or_else(too_big)?;
                cells.push((cell.get_position(), cell.get_value().clone().into()));
            }
        }
        drop(reader);
        grids.push((name, cells));
    }
    let is_turkish = |s: &str| s.contains(['ğ', 'Ğ', 'ı', 'İ', 'ş', 'Ş']);
    let turkish = grids.iter().any(|(name, cells)| {
        is_turkish(name) || cells.iter().any(|c| matches!(&c.1, Data::String(s) if is_turkish(s)))
    });

    let mut out = Workbook::default();
    for (name, cells) in grids {
        let styles = book.worksheet_style(&name).map_err(damaged)?;
        let mut rows: BTreeMap<u32, BTreeMap<u32, String>> = BTreeMap::new();
        for (at, value) in cells {
            let format = styles.get(at).and_then(|s| s.number_format.as_ref());
            // 14 and 22 follow the settings of the computer, so the code says nothing.
            let code =
                format.filter(|f| !matches!(f.format_id, Some(14 | 22))).map(|f| f.format_code.as_str());
            let text = cell_text(&value, code, turkish);
            if !text.is_empty() {
                rows.entry(at.0).or_default().insert(at.1, text);
            }
        }
        // A cell merged over several rows counts for each of them.
        for m in book.merge_cells_by_sheet_name(&name).map_err(damaged)? {
            let Some(value) = rows.get(&m.start.0).and_then(|r| r.get(&m.start.1)).cloned() else { continue };
            let below: Vec<u32> = rows.range(m.start.0..=m.end.0).skip(1).map(|r| *r.0).collect();
            for row in below {
                rows.entry(row).or_default().insert(m.start.1, value.clone());
            }
        }
        out.sheets.push(table(name, rows));
    }
    Ok(out)
}

/// A cell as the author sees it.
fn cell_text(value: &Data, code: Option<&str>, turkish: bool) -> String {
    let number = |n: f64| {
        let (n, percent) = if code.is_some_and(|c| c.contains('%')) { (n * 100.0, "%") } else { (n, "") };
        // Excel shows 15 digits at most, which hides 0.30000000000000004.
        let n = format!("{n:.14e}").parse().unwrap_or(n);
        let text = n.to_string();
        (if turkish { text.replace('.', ",") } else { text }) + percent
    };
    match value {
        Data::Empty | Data::Error(_) => String::new(),
        Data::String(s) => loom_core::lang::composed(s)
            .replace("_x000D_", "")
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .trim()
            .into(),
        Data::Int(n) => number(*n as f64),
        Data::Float(n) => number(*n),
        Data::Bool(b) => b.to_string().to_uppercase(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.trim_end_matches("T00:00:00").replace('T', " "),
        Data::DateTime(d) if d.is_duration() => {
            let minutes = (d.as_f64() * 1440.0).round();
            format!("{}:{:02}", (minutes / 60.0).trunc(), (minutes % 60.0).abs())
        }
        Data::DateTime(d) => {
            let (year, month, day, hour, minute, second, _) = d.to_ymd_hms_milli();
            let moment = Moment { year, month, day, hour, minute, second, no_date: d.as_f64() < 1.0 };
            code.map_or_else(|| moment.plain(), |c| moment.format(c, turkish))
        }
    }
}

fn table(name: String, rows: BTreeMap<u32, BTreeMap<u32, String>>) -> Sheet {
    // The first row with two cells holds the names; titles above it are not part of the table.
    let narrow = rows.values().all(|r| r.len() < 2);
    let mut rows = rows.into_values().skip_while(|r| !narrow && r.len() < 2).peekable();
    let is_header = rows.peek().is_some_and(looks_like_header);
    let names = if is_header { rows.next().unwrap_or_default() } else { BTreeMap::new() };
    let rows: Vec<_> = rows.collect();
    let mut columns: Vec<u32> = rows.iter().chain([&names]).flat_map(|r| r.keys().copied()).collect();
    columns.sort_unstable();
    columns.dedup();
    let header = columns
        .iter()
        .map(|c| names.get(c).map_or_else(|| format!("Column {}", letters(*c)), |n| squeeze(n)))
        .collect();
    let cells =
        |mut r: BTreeMap<u32, String>| columns.iter().map(|c| r.remove(c).unwrap_or_default()).collect();
    Sheet { name, header, rows: rows.into_iter().map(cells).collect() }
}

/// Column names are short, different from each other and no numbers.
fn looks_like_header(row: &BTreeMap<u32, String>) -> bool {
    if row.values().any(|v| meaning(v).is_some()) {
        return true;
    }
    let mut seen = std::collections::BTreeSet::new();
    let name = |v: &String| {
        v.chars().count() <= 40 && !v.contains('\n') && !v.ends_with('.') && dates::key(v, false).is_none()
    };
    row.len() > 1 && row.values().all(|v| name(v) && seen.insert(fold(v)))
}

/// Name of a column in Excel: A, B, .., Z, AA.
fn letters(mut n: u32) -> String {
    let mut out = String::new();
    loop {
        out.insert(0, char::from(b'A' + (n % 26) as u8));
        if n < 26 {
            return out;
        }
        n = n / 26 - 1;
    }
}

/// What a column name means in a table of scenes.
fn meaning(name: &str) -> Option<Column> {
    let words: Vec<String> = words::tokens(name).into_iter().map(|t| t.word).collect();
    let name = words.join(" ");
    let name = name.trim_end_matches([' ', '1', '2', '3']);
    Some(match name {
        "name" | "names" | "full name" | "first name" | "last name" | "surname" | "ad" | "adi" | "isim"
        | "ismi" | "ad soyad" | "adi soyadi" | "soyad" | "soyadi" | "title" | "baslik" | "character"
        | "character name" | "karakter" | "karakter adi" | "karakterin adi" | "kisi" | "scene"
        | "scene title" | "scene name" | "sahne" | "sahne adi" | "sahne basligi" | "yer adi"
        | "mekan adi" | "place name" => Column::Name,
        "summary" | "synopsis" | "ozet" | "sahne ozeti" | "kisa ozet" | "description" | "aciklama"
        | "tanim" | "what happens" | "ne olur" | "ne oluyor" | "olay" | "olaylar" | "event" | "events"
        | "action" | "konu" | "tagline" => Column::Summary,
        "note" | "notes" | "not" | "notlar" | "comment" | "comments" | "yorum" | "remarks" | "ek notlar" => {
            Column::Notes
        }
        "chapter" | "chapters" | "chapter no" | "chapter number" | "bolum" | "bolumler" | "bolum no"
        | "bolum numarasi" | "bolum adi" => Column::Chapter,
        "date" | "dates" | "time" | "when" | "day" | "year" | "story date" | "tarih" | "zaman" | "gun"
        | "yil" | "ne zaman" | "tarih saat" | "timeline" => Column::When,
        "place" | "places" | "location" | "locations" | "setting" | "where" | "mekan" | "mekanlar"
        | "yer" | "yerler" | "nerede" | "konum" => Column::Place,
        "characters"
        | "karakterler"
        | "kisiler"
        | "people"
        | "who"
        | "cast"
        | "kim"
        | "kimler"
        | "sahnedeki karakterler" => Column::Characters,
        "pov" | "point of view" | "viewpoint" | "narrator" | "pov character" | "bakis acisi" | "bakis"
        | "anlatici" | "anlatan" => Column::Pov,
        "plot" | "plotline" | "plotlines" | "plot line" | "plot lines" | "storyline" | "storylines"
        | "subplot" | "thread" | "arc" | "hikaye" | "hikaye cizgisi" | "hikaye cizgileri" | "olay orgusu"
        | "olay cizgisi" | "yan hikaye" => Column::Plotlines,
        "keyword" | "keywords" | "tag" | "tags" | "etiket" | "etiketler" | "anahtar kelime"
        | "anahtar kelimeler" | "theme" | "themes" | "tema" | "temalar" | "motif" => Column::Keywords,
        _ => return None,
    })
}

/// What the name of a worksheet says about it.
fn target_by_name(name: &str) -> Option<Target> {
    let words: Vec<String> = words::tokens(name).into_iter().map(|t| t.word).collect();
    let has = |starts: &[&str]| words.iter().any(|w| starts.iter().any(|s| w.starts_with(s)));
    if has(&["karakter", "character", "kisi", "people", "cast"]) {
        Some(Target::Sheets(SheetKind::Character))
    } else if has(&[
        "sahne", "scene", "bolum", "chapter", "plot", "olay", "kurgu", "outline", "timeline", "zaman",
    ]) {
        Some(Target::Scenes)
    } else if has(&["mekan", "place", "location", "setting"])
        || words.iter().any(|w| w == "yer" || w == "yerler")
    {
        Some(Target::Sheets(SheetKind::Place))
    } else if has(&["not", "arastirma", "research", "world", "dunya"]) {
        Some(Target::Sheets(SheetKind::Note))
    } else {
        None
    }
}

/// What the columns say when the worksheet is only called "Sheet1".
fn target_by_columns(header: &[String], meanings: &[Option<Column>]) -> Target {
    use Column::*;
    let has = |c: Column| meanings.contains(&Some(c));
    let signs =
        [Chapter, Pov, Plotlines, Characters, When, Place].into_iter().filter(|c| has(c.clone())).count();
    let first = header.first().map_or(String::new(), |h| fold(h));
    if first.starts_with("sahne") || first.starts_with("scene") || has(Chapter) || signs > 1 {
        Target::Scenes
    } else if meanings.first() == Some(&Some(Place)) {
        Target::Sheets(SheetKind::Place)
    } else if has(Name) || !header.iter().any(|h| !h.starts_with("Column ")) {
        Target::Sheets(SheetKind::Character)
    } else {
        Target::Sheets(SheetKind::Note)
    }
}

/// A plot map with chapters or dates down the side and plotlines or characters across.
fn grid(sheet: &Sheet, meanings: &[Option<Column>]) -> Option<Vec<Column>> {
    let first = match meanings.first()? {
        Some(c @ (Column::Chapter | Column::When)) => c.clone(),
        Some(_) => return None,
        None => {
            let filled = || sheet.rows.iter().filter_map(|r| r.first()).filter(|v| !v.is_empty());
            let most = |n: usize| n * 10 >= filled().count() * 7 && n > 1;
            let chapters =
                |v: &&String| words::heading(v).is_some_and(|h| !h.loose) || words::numbered(v).is_some();
            if most(filled().filter(chapters).count()) {
                Column::Chapter
            } else if most(filled().filter(|v| dates::key(v, false).is_some()).count()) {
                Column::When
            } else {
                return None;
            }
        }
    };
    // A grid needs names above its columns.
    if sheet.header[1..].iter().any(|h| h.starts_with("Column ")) {
        return None;
    }
    let unknown = meanings[1..].iter().filter(|m| m.is_none()).count();
    let known = |m: &Option<Column>| matches!(m, Some(Column::Name | Column::Summary));
    if unknown == 0 || unknown * 2 < meanings.len() - 1 || meanings[1..].iter().any(known) {
        return None;
    }
    let columns = sheet.header[1..].iter().zip(&meanings[1..]).map(|(name, m)| match m {
        Some(c @ (Column::When | Column::Chapter | Column::Notes | Column::Place | Column::Keywords)) => {
            c.clone()
        }
        _ => Column::Plotline(name.clone()),
    });
    Some([first].into_iter().chain(columns).collect())
}

/// A first guess from the English or Turkish names of worksheet and columns.
pub fn guess_mapping(sheet: &Sheet) -> Mapping {
    if sheet.rows.is_empty() || sheet.header.is_empty() {
        return Mapping { target: Target::Skip, columns: vec![Column::Skip; sheet.header.len()] };
    }
    let meanings: Vec<Option<Column>> = sheet.header.iter().map(|h| meaning(h)).collect();
    let by_name = target_by_name(&sheet.name);
    if matches!(by_name, None | Some(Target::Scenes))
        && let Some(columns) = grid(sheet, &meanings)
    {
        return Mapping { target: Target::Scenes, columns };
    }
    let target = by_name.unwrap_or_else(|| target_by_columns(&sheet.header, &meanings));
    let scenes = target == Target::Scenes;
    let mut columns: Vec<Column> = vec![];
    for (name, meaning) in sheet.header.iter().zip(&meanings) {
        let is_surname = matches!(fold(name).as_str(), "surname" | "last name" | "soyad" | "soyadi");
        columns.push(match meaning {
            // First name and surname belong together; a second title does not.
            Some(Column::Name) if columns.contains(&Column::Name) && !is_surname => {
                Column::Field(name.clone())
            }
            Some(c @ (Column::Name | Column::Summary | Column::Notes)) => c.clone(),
            Some(c) if scenes => c.clone(),
            _ => Column::Field(name.clone()),
        });
    }
    if !columns.contains(&Column::Name) {
        // "Mekan" names the places in a table of places; otherwise the first column with words.
        let own = |m: &Option<Column>| match target {
            Target::Sheets(SheetKind::Place) => *m == Some(Column::Place),
            Target::Sheets(SheetKind::Character) => *m == Some(Column::Characters),
            _ => false,
        };
        let is_text = |i: usize| {
            let filled = || sheet.rows.iter().filter_map(|r| r.get(i)).filter(|v| !v.is_empty());
            let words = filled().filter(|v| dates::key(v, false).is_none()).count();
            words > 0 && words * 2 >= filled().count()
        };
        let free = |i: &usize| matches!(columns[*i], Column::Field(_)) && is_text(*i);
        let known = meanings.iter().position(own);
        // Scenes get a title from their summary if they have one.
        let guess =
            || (0..columns.len()).find(free).filter(|_| !scenes || !columns.contains(&Column::Summary));
        if let Some(i) = known.or_else(guess) {
            columns[i] = Column::Name;
        }
    }
    Mapping { target, columns }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Column::*;

    fn sheet(name: &str, rows: &[&[&str]]) -> Sheet {
        let rows = rows.iter().enumerate().map(|(i, r)| {
            let cells = r.iter().enumerate().filter(|c| !c.1.is_empty());
            (i as u32, cells.map(|(c, v)| (c as u32, (*v).to_owned())).collect())
        });
        table(name.into(), rows.collect())
    }
    fn field(s: &str) -> Column {
        Field(s.into())
    }
    fn plotline(s: &str) -> Column {
        Plotline(s.into())
    }

    #[test]
    fn header_rows() {
        let s =
            sheet("x", &[&["MY NOVEL"], &["Ad", "", "Göz rengi"], &["Işıl", "", "ela"], &["", "", "mavi"]]);
        assert_eq!(s.header, ["Ad", "Göz rengi"]);
        assert_eq!(s.rows, [["Işıl", "ela"], ["", "mavi"]]);
        let s = sheet("x", &[&["Işıl", "42", "Painter"], &["Can", "", "Sailor"]]);
        assert_eq!(s.header, ["Column A", "Column B", "Column C"]);
        assert_eq!(s.rows.len(), 2);
        let s = sheet("x", &[&["Işıl"], &["Can"]]);
        assert_eq!((s.header.len(), s.rows.len()), (1, 2));
        assert_eq!(sheet("x", &[&["İsim"], &["Can"]]).header, ["İsim"]);
        assert_eq!(sheet("x", &[]), Sheet { name: "x".into(), ..Sheet::default() });
        assert_eq!([0, 25, 26, 701, 702].map(letters), ["A", "Z", "AA", "ZZ", "AAA"]);
    }

    #[test]
    fn guesses_for_sheets() {
        let s = sheet(
            "KARAKTERLER",
            &[&["Ad", "Soyad", "Yaş", "Özet", "Notlar"], &["Işıl", "Er", "42", "x", "y"]],
        );
        let m = guess_mapping(&s);
        assert_eq!(m.target, Target::Sheets(SheetKind::Character));
        assert_eq!(m.columns, [Name, Name, field("Yaş"), Summary, Notes]);

        let s = sheet("Mekanlar", &[&["Mekan", "Tarih"], &["Fener", "1890"]]);
        let m = guess_mapping(&s);
        assert_eq!((m.target, m.columns), (Target::Sheets(SheetKind::Place), vec![Name, field("Tarih")]));

        let s = sheet("Sayfa1", &[&["42", "Işıl"], &["17", "Can"]]);
        let m = guess_mapping(&s);
        assert_eq!(m.target, Target::Sheets(SheetKind::Character));
        assert_eq!(m.columns, [field("Column A"), Name]);
        assert_eq!(guess_mapping(&sheet("Sheet2", &[])).target, Target::Skip);
    }

    #[test]
    fn guesses_for_scenes() {
        let head: &[&str] = &[
            "Bölüm",
            "Sahne",
            "ÖZET",
            "Tarih",
            "Mekân",
            "Kişiler",
            "Bakış Açısı",
            "Olay Örgüsü",
            "Etiketler",
            "Hava",
        ];
        let row: &[&str] = &["1", "Fırtına", "a", "1943", "Fener", "Işıl", "Işıl", "Ada", "x", "kar"];
        let m = guess_mapping(&sheet("Sheet1", &[head, row]));
        assert_eq!(m.target, Target::Scenes);
        assert_eq!(
            m.columns,
            [Chapter, Name, Summary, When, Place, Characters, Pov, Plotlines, Keywords, field("Hava")]
        );
        let m = guess_mapping(&sheet("Plot", &[&["Chapter", "What happens"], &["1", "Storm"]]));
        assert_eq!(m.columns, [Chapter, Summary]);
    }

    #[test]
    fn guesses_for_grids() {
        let rows: &[&[&str]] = &[&["", "Ana hikâye", "Aşk"], &["Bölüm 1", "a", ""], &["Bölüm 2", "", "b"]];
        let m = guess_mapping(&sheet("Sayfa2", rows));
        assert_eq!(m.target, Target::Scenes);
        assert_eq!(m.columns, [Chapter, plotline("Ana hikâye"), plotline("Aşk")]);
        let rows: &[&[&str]] = &[&["Date", "Ela", "Can", "Notes"], &["Kış", "a", "", "n"]];
        assert_eq!(
            guess_mapping(&sheet("Plot map", rows)).columns,
            [When, plotline("Ela"), plotline("Can"), Notes]
        );
    }

    #[test]
    fn numbers_as_the_author_sees_them() {
        assert_eq!(cell_text(&Data::Float(42.0), None, true), "42");
        assert_eq!(cell_text(&Data::Float(0.1 + 0.2), None, false), "0.3");
        assert_eq!(cell_text(&Data::Float(1.5), None, true), "1,5");
        assert_eq!(cell_text(&Data::Float(0.25), Some("0%"), false), "25%");
        assert_eq!(cell_text(&Data::String(" a\r\nb ".into()), None, false), "a\nb");
    }
}
