//! Character notes and plot maps kept in Excel.

mod comments;
mod names;

use super::archive::{Archive, Budget};
use super::dates::{self, Moment};
use super::notice::{Office, Problem, damaged};
use super::words::{self, fold, squeeze};
use calamine::{Data, DataRef, Reader, SheetType, Xlsx};
use loom_core::{Language, NOTE, SheetKind};
use names::Meaning;
use std::{collections::BTreeMap, io::Cursor};

/// What a cell takes besides its text.
const CELL: usize = 32;
/// More lines than this above the column names are notes and no title.
const MAX_TITLES: usize = 5;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Workbook {
    pub sheets: Vec<Sheet>,
    /// For every sheet the lines above the column names that are not among its rows, and the
    /// comments on them.
    pub left_out: Vec<Vec<String>>,
}
/// One worksheet as text. The first row holds the column names; empty rows are gone. Comments on
/// cells have a column of their own at the end.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub name: String,
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// Columns without a name; the header only has their letters, such as "C".
    pub nameless: Vec<usize>,
    /// The column with the comments, which has no name yet.
    pub comments: Option<usize>,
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

pub fn read_xlsx(bytes: &[u8]) -> Result<Workbook, Problem> {
    Archive::open(bytes, Office::Excel)?.check()?;
    let mut book = Xlsx::new(Cursor::new(bytes)).map_err(damaged)?;
    let names: Vec<String> = book
        .sheets_metadata()
        .iter()
        .filter(|s| s.typ == SheetType::WorkSheet)
        .map(|s| s.name.clone())
        .collect();
    let mut budget = Budget::default();
    let mut comments = comments::read(bytes, &mut budget)?;
    let mut grids = vec![];
    for name in names {
        let mut cells: Cells = vec![];
        let mut reader = book.worksheet_cells_reader(&name).map_err(damaged)?;
        while let Some(cell) = reader.next_cell().map_err(damaged)? {
            let text = match cell.get_value() {
                DataRef::Empty => continue,
                DataRef::String(s) => s.len(),
                DataRef::SharedString(s) => s.len(),
                _ => 0,
            };
            budget.take(CELL + text)?;
            cells.push((cell.get_position(), cell.get_value().clone().into()));
        }
        drop(reader);
        grids.push((name, cells));
    }
    let language = language(&grids);

    let mut out = Workbook::default();
    for (name, cells) in grids {
        let styles = book.worksheet_style(&name).map_err(damaged)?;
        let mut rows: BTreeMap<u32, BTreeMap<u32, String>> = BTreeMap::new();
        for (at, value) in cells {
            let format = styles.get(at).and_then(|s| s.number_format.as_ref());
            // 14 and 22 follow the settings of the computer, so the code says nothing.
            let code =
                format.filter(|f| !matches!(f.format_id, Some(14 | 22))).map(|f| f.format_code.as_str());
            let text = cell_text(&value, code, language);
            if !text.is_empty() {
                rows.entry(at.0).or_default().insert(at.1, text);
            }
        }
        // A cell merged over several rows counts for each of them.
        for m in book.merge_cells_by_sheet_name(&name).map_err(damaged)? {
            let Some(value) = rows.get(&m.start.0).and_then(|r| r.get(&m.start.1)) else { continue };
            let below: Vec<u32> = rows.range(m.start.0..=m.end.0).skip(1).map(|r| *r.0).collect();
            if below.is_empty() {
                continue;
            }
            let value = value.clone();
            for row in below {
                budget.take(CELL + value.len())?;
                rows.entry(row).or_default().insert(m.start.1, value.clone());
            }
        }
        let (sheet, left_out) = {
            let comments = comments.remove(&name).unwrap_or_default();
            table(name, rows, comments, &mut budget)?
        };
        out.sheets.push(sheet);
        out.left_out.push(left_out);
    }
    Ok(out)
}

/// Rows from the top of a worksheet where names of columns are looked for.
const TOP: u32 = 10;

/// The cells of a worksheet that have something in them, by row and column.
type Cells = Vec<((u32, u32), Data)>;

/// The language of a workbook, by its letters and the names of its columns.
fn language(grids: &[(String, Cells)]) -> Language {
    let is_turkish = |s: &str| s.contains(['ğ', 'Ğ', 'ı', 'İ', 'ş', 'Ş']);
    let texts = |cells: &'_ [((u32, u32), Data)]| -> Vec<(u32, String)> {
        let text = |c: &((u32, u32), Data)| match &c.1 {
            Data::String(s) => Some((c.0.0, s.clone())),
            _ => None,
        };
        cells.iter().filter_map(text).collect()
    };
    let mut foreign: Vec<(Language, usize)> = vec![];
    let (mut own, mut turkish) = (0, false);
    for (name, cells) in grids {
        let texts = texts(cells);
        turkish |= is_turkish(name) || texts.iter().any(|t| is_turkish(&t.1));
        let top = || texts.iter().take_while(|t| t.0 < TOP).map(|t| t.1.as_str());
        own += top().filter(|w| is_known(w)).count();
        foreign.extend(names::best(top()).map(|b| (b.0, b.1)));
    }
    match foreign.into_iter().max_by_key(|f| f.1).filter(|f| f.1 > own) {
        // Files from before 2007 write Romanian with the Turkish ş.
        Some((language, _)) if !turkish || language == Language::Romanian => language,
        _ if turkish => Language::Turkish,
        _ => Language::EnglishUs,
    }
}

/// A cell as the author sees it.
fn cell_text(value: &Data, code: Option<&str>, language: Language) -> String {
    use Language::*;
    let point = matches!(language, EnglishUs | EnglishUk | Arabic | Chinese | Hindi | Japanese | Korean);
    let number = |n: f64| {
        let (n, percent) = if code.is_some_and(|c| c.contains('%')) { (n * 100.0, "%") } else { (n, "") };
        // Excel shows 15 digits at most, which hides 0.30000000000000004.
        let n = format!("{n:.14e}").parse().unwrap_or(n);
        let text = n.to_string();
        (if point { text } else { text.replace('.', ",") }) + percent
    };
    match value {
        Data::Empty | Data::Error(_) => String::new(),
        Data::String(s) => loom_core::lang::composed(s)
            .replace("_x000D_", "")
            .replace(NOTE, "")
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
            code.map_or_else(|| moment.plain(), |c| moment.format(c, language))
        }
    }
}

/// The sheet, and the lines above its column names.
fn table(
    name: String,
    rows: BTreeMap<u32, BTreeMap<u32, String>>,
    comments: comments::Comments,
    budget: &mut Budget,
) -> Result<(Sheet, Vec<String>), Problem> {
    let (mut numbers, mut rows): (Vec<u32>, Vec<BTreeMap<u32, String>>) = rows.into_iter().unzip();
    // A title above the table is not part of it, but only names that are known show where it starts.
    let above = rows.iter().take_while(|r| r.len() < 2).count();
    let is_title = above <= MAX_TITLES && rows.get(above).is_some_and(has_known_name);
    let above = if is_title { above } else { 0 };
    let mut left_out: Vec<String> = rows.drain(..above).flat_map(BTreeMap::into_values).collect();
    let names = if starts_with_names(&rows) { rows.remove(0) } else { BTreeMap::new() };
    let first = numbers.drain(..numbers.len() - rows.len()).next_back().map_or(0, |last| last + 1);
    let mut columns: Vec<u32> = rows.iter().chain([&names]).flat_map(|r| r.keys().copied()).collect();
    columns.sort_unstable();
    columns.dedup();
    budget.take(columns.len().saturating_mul(rows.len()).saturating_mul(CELL))?;
    let mut header: Vec<String> =
        columns.iter().map(|c| names.get(c).map_or_else(|| letters(*c), |n| squeeze(n))).collect();
    let nameless = (0..columns.len()).filter(|i| !names.contains_key(&columns[*i])).collect();
    let cells =
        |mut r: BTreeMap<u32, String>| columns.iter().map(|c| r.remove(c).unwrap_or_default()).collect();
    let mut rows: Vec<Vec<String>> = rows.into_iter().map(cells).collect();

    let mut beside: BTreeMap<u32, String> = BTreeMap::new();
    for ((row, column), text) in comments {
        let text = match columns.binary_search(&column) {
            Ok(i) if names.contains_key(&column) => format!("{}: {text}", header[i]),
            _ => text,
        };
        if row < first {
            left_out.push(text);
        } else {
            let all = beside.entry(row).or_default();
            *all = if all.is_empty() { text } else { format!("{all}\n{text}") };
        }
    }
    let comments = (!beside.is_empty()).then_some(columns.len());
    if !beside.is_empty() {
        budget.take((rows.len() + beside.len() * (columns.len() + 1)).saturating_mul(CELL))?;
        header.push(String::new());
        rows.iter_mut().for_each(|r| r.push(String::new()));
        for (row, text) in beside {
            let at = numbers.binary_search(&row).unwrap_or_else(|at| {
                numbers.insert(at, row);
                rows.insert(at, vec![String::new(); header.len()]);
                at
            });
            rows[at][columns.len()] = text;
        }
    }
    Ok((Sheet { name, header, rows, nameless, comments }, left_out))
}

fn has_known_name(row: &BTreeMap<u32, String>) -> bool {
    row.values().any(|v| is_known(v)) || names::names_columns(row.values().map(String::as_str))
}
/// In English or Turkish.
fn is_known(name: &str) -> bool {
    meaning(name).is_some() || DETAILS.split('|').any(|d| d == plain(name))
}

/// Whether the first row holds the names of the columns. In doubt it is a row like the others,
/// because "Ayşe | painter" must not be lost.
fn starts_with_names(rows: &[BTreeMap<u32, String>]) -> bool {
    let Some((first, below)) = rows.split_first() else { return false };
    if has_known_name(first) {
        return true;
    }
    // Names are short, different from each other and no numbers.
    let like_a_name = |v: &String| {
        v.chars().count() <= 40 && !v.contains('\n') && !v.ends_with('.') && dates::key(v, false).is_none()
    };
    let mut seen = std::collections::BTreeSet::new();
    if first.len() < 2 || !first.values().all(|v| like_a_name(v) && seen.insert(fold(v))) {
        return false;
    }
    // A plot map has nothing in its corner.
    let corner = below.iter().filter_map(|r| r.keys().next()).min() < first.keys().next();
    let holds_no_names = |c: &u32| {
        let mut values = below.iter().filter_map(|r| r.get(c));
        values.clone().count() > 2 && !values.any(like_a_name)
    };
    !below.is_empty() && (corner || first.keys().any(holds_no_names))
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

/// A column name for comparing: folded, without signs and without the number at the end.
fn plain(name: &str) -> String {
    let words: Vec<String> = words::tokens(name).into_iter().map(|t| t.word).collect();
    words.join(" ").trim_end_matches([' ', '1', '2', '3']).into()
}

/// Other names of columns that authors use in tables of characters.
const DETAILS: &str = "age|birthday|date of birth|occupation|job|profession|role|gender|eyes|eye color|eye colour|hair|\
    hair color|hair colour|height|weight|nickname|personality|appearance|background|backstory|goal|\
    goals|motivation|fears|strengths|weaknesses|relationships|family|yas|yasi|dogum tarihi|\
    dogum yeri|dogum gunu|meslek|meslegi|rol|rolu|cinsiyet|goz rengi|sac rengi|kilo|takma ad|lakap|\
    kisilik|ozellikler|gorunum|fiziksel ozellikler|gecmis|gecmisi|amac|amaci|motivasyon|korkulari|\
    guclu yonleri|zayif yonleri|iliskiler|aile";

/// What each column means. The language that knows most of the names decides, because a German "Tag"
/// is a day and an English one a keyword.
fn meanings(sheet: &Sheet) -> Vec<Option<Meaning>> {
    let own = |h: &String| {
        let surname = matches!(fold(h).as_str(), "surname" | "last name" | "soyad" | "soyadi");
        let scene = ["sahne", "scene"].iter().any(|s| fold(h).starts_with(s));
        match meaning(h) {
            Some(Column::Name) if surname => Some(Meaning::Surname),
            Some(Column::Name) if scene => Some(Meaning::Scene),
            Some(c) => Some(Meaning::Is(c)),
            None => is_known(h).then_some(Meaning::Detail),
        }
    };
    let own: Vec<_> = sheet.header.iter().map(own).collect();
    let known = own.iter().flatten().count();
    let foreign = names::best(sheet.header.iter().map(String::as_str)).filter(|b| b.1 > known);
    let mut out = match foreign {
        Some((.., foreign)) => foreign.into_iter().zip(own).map(|(f, own)| f.or(own)).collect(),
        None => own,
    };
    for i in &sheet.nameless {
        out[*i] = None;
    }
    if let Some(i) = sheet.comments {
        out[i] = Some(Meaning::Is(Column::Notes));
    }
    out
}

/// What a column name means in a table of scenes.
fn meaning(name: &str) -> Option<Column> {
    Some(match plain(name).as_str() {
        "name" | "names" | "full name" | "first name" | "last name" | "surname" | "ad" | "adi" | "isim"
        | "ismi" | "ad soyad" | "adi soyadi" | "soyad" | "soyadi" | "title" | "baslik" | "character"
        | "character name" | "karakter" | "karakter adi" | "karakterin adi" | "kisi" | "scene"
        | "scene title" | "scene name" | "sahne" | "sahne adi" | "sahne basligi" | "yer adi"
        | "mekan adi" | "place name" => Column::Name,
        "summary" | "synopsis" | "ozet" | "sahne ozeti" | "kisa ozet" | "description" | "aciklama"
        | "tanim" | "what happens" | "ne olur" | "ne oluyor" | "olay" | "olaylar" | "event" | "events"
        | "action" | "konu" | "tagline" => Column::Summary,
        "note" | "notes" | "not" | "notlar" | "comment" | "comments" | "yorum" | "remarks" | "ek notlar"
        | "yorumlar" => Column::Notes,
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
        names::target(name)
    }
}

/// What the columns say when the worksheet is only called "Sheet1".
fn target_by_columns(sheet: &Sheet, meanings: &[Option<Column>], first: Option<&Meaning>) -> Target {
    use Column::*;
    let has = |c: Column| meanings.contains(&Some(c));
    let signs =
        [Chapter, Pov, Plotlines, Characters, When, Place].into_iter().filter(|c| has(c.clone())).count();
    let name = sheet.header.first().map_or(String::new(), |h| fold(h));
    let scene = first == Some(&Meaning::Scene) || name.starts_with("sahne") || name.starts_with("scene");
    if scene || has(Chapter) || signs > 1 {
        Target::Scenes
    } else if meanings.first() == Some(&Some(Place)) {
        Target::Sheets(SheetKind::Place)
    } else if has(Name) || sheet.nameless.len() == sheet.header.len() {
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
    if sheet.nameless.iter().any(|i| *i > 0) {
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

/// A first guess from the names of worksheet and columns.
pub fn guess_mapping(sheet: &Sheet) -> Mapping {
    if sheet.rows.is_empty() || sheet.header.is_empty() {
        return Mapping { target: Target::Skip, columns: vec![Column::Skip; sheet.header.len()] };
    }
    let words = meanings(sheet);
    let meanings: Vec<Option<Column>> = words.iter().map(|w| w.as_ref().and_then(Meaning::column)).collect();
    let by_name = target_by_name(&sheet.name);
    if matches!(by_name, None | Some(Target::Scenes))
        && let Some(columns) = grid(sheet, &meanings)
    {
        return Mapping { target: Target::Scenes, columns };
    }
    let target = by_name
        .unwrap_or_else(|| target_by_columns(sheet, &meanings, words.first().and_then(Option::as_ref)));
    let scenes = target == Target::Scenes;
    let mut columns: Vec<Column> = vec![];
    for ((name, meaning), word) in sheet.header.iter().zip(&meanings).zip(&words) {
        columns.push(match meaning {
            // First name and surname belong together; a second title does not.
            Some(Column::Name) if columns.contains(&Column::Name) && *word != Some(Meaning::Surname) => {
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
        table(name.into(), rows.collect(), BTreeMap::new(), &mut Budget::default()).unwrap().0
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
        assert_eq!(s.header, ["A", "B", "C"]);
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
        assert_eq!(m.columns, [field("A"), Name]);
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
        assert_eq!(cell_text(&Data::Float(42.0), None, Language::Turkish), "42");
        assert_eq!(cell_text(&Data::Float(0.1 + 0.2), None, Language::EnglishUs), "0.3");
        assert_eq!(cell_text(&Data::Float(1.5), None, Language::Turkish), "1,5");
        assert_eq!(cell_text(&Data::Float(0.25), Some("0%"), Language::EnglishUs), "25%");
        assert_eq!(cell_text(&Data::String(" a\r\nb ".into()), None, Language::EnglishUs), "a\nb");
    }
}
