use super::*;
use crate::*;
use proptest::prelude::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    io::{Cursor, Write},
    sync::{Arc, mpsc},
    time::Duration,
};
use tempfile::TempDir;
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

mod editorial;
mod edits;
mod rich;

/// A book that uses every part of the model.
fn sample() -> Book {
    let mut b = Book::new("Kış Güneşi", "Işıl Çağlar", Language::Turkish);
    b.uid = "0123456789abcdef".into();
    let chapter = b.children(b.first())[0];
    let first = b.scenes()[0];
    let second = b.add_node(chapter, 1, NodeKind::Scene, "İkinci 👩‍🚀").unwrap();
    let gone = b.add_node(b.first(), 1, NodeKind::Chapter, "çöp").unwrap();
    b.add_node(gone, 0, NodeKind::Scene, "gone").unwrap();
    b.trash_node(gone);
    b.move_in_story(second, 0);
    let image = b.add_asset("Ev.png", "image/png", vec![7; 300].into());
    let photo = b.add_asset("photo", "image/jpeg", Arc::from([0xff, 0xd8, 0, 1]));
    let empty = b.add_asset("empty", "image/png", Arc::from([]));
    b.volume_mut(b.first()).info.cover = Some(photo);
    let comment = b.new_id();
    b.comments.insert(comment, Comment { text: "Neden?".into(), ..Comment::default() });
    let mut bold = Para::plain("Yağmur ");
    bold.push(
        "ığdır",
        Format { style: Style::BOLD, highlight: Some(Highlight::Pink), comment: Some(comment), change: None },
    );
    b.node_mut(first).text = vec![
        Para::of(ParaKind::Heading(2), "Gece"),
        bold,
        Para::of(ParaKind::SceneBreak, ""),
        Para::of(ParaKind::Image(image), "ev"),
    ]
    .into();
    let ada = b.add_sheet(SheetKind::Character, "Ada");
    let ev = b.add_sheet(SheetKind::Place, "Ev");
    b.sheet_mut(ada).unwrap().image = Some(image);
    b.node_mut(first).characters.insert(ada);
    b.node_mut(second).place = Some(ev);
    let (l, r, m, p, f, s) = (b.new_id(), b.new_id(), b.new_id(), b.new_id(), b.new_id(), b.new_id());
    b.links.push(Link { id: l, from: first, to: second, note: "çünkü".into() });
    let chart = Arc::make_mut(&mut b.chart);
    chart.nodes.push(ChartNode { sheet: ada, pos: [-12.5, 0.1], span: Span::default() });
    let kind = RelationKind::Other;
    chart.relations.push(Relation {
        id: r,
        from: ada,
        to: ada,
        kind,
        label: String::new(),
        span: Span::default(),
    });
    let pins = vec![Pin { id: p, target: PinTarget::Place(ev), pos: [0.25, 0.75] }];
    b.maps.push(StoryMap {
        id: m,
        name: "Köy".into(),
        image,
        pins,
        pieces: vec![],
        water: Default::default(),
    });
    let beats = vec![Beat { name: "Midpoint".into(), hint: String::new(), at: 0.5 }];
    b.structure = Some(Structure { name: "Three acts".into(), beats });
    b.filters.push(SavedFilter { id: f, name: "Ada".into(), filter: Filter::default() });
    let old = vec![Para::plain("eski"), Para::plain("metin"), Para::of(ParaKind::Image(empty), "")];
    let scenes = vec![(first, "old".into(), old.into())];
    b.snapshots.push(Arc::new(Snapshot { id: s, name: "v1".into(), created: String::new(), scenes }));
    b.days.insert("2027-01-31".into(), Day { net: -3, added: 5, minutes: 9 });
    b.dictionary.insert("İnci".into());
    b.check();
    b
}

fn retitled(title: &str) -> Book {
    let mut b = sample();
    let first = b.first();
    b.volume_mut(first).info.title = title.into();
    b
}

fn archive(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(vec![]));
    for (name, bytes) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// Reads the sample after a change of its `book.json`, without its images.
fn edited(change: impl FnOnce(&mut Value)) -> Result<Book, StoreError> {
    let mut book = sample();
    book.assets.clear();
    let mut json = json!({ "format": 1, "book": book });
    change(&mut json);
    let book = format::decode(&archive(&[("book.json", json.to_string().as_bytes())]));
    if let Ok(book) = &book {
        book.check();
    }
    book
}

/// Whether nothing but the given files is in the folder.
fn only(dir: &Path, names: &[&str]) -> bool {
    let mut found: Vec<_> =
        fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    found.sort();
    found == names
}

fn new_file(key: Option<Key>) -> (TempDir, PathBuf, BookFile) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Kitabım.loom");
    let file = BookFile::create(&path, &mut sample(), key, false).unwrap();
    (dir, path, file)
}

fn title(path: &Path, password: Option<&str>) -> String {
    BookFile::open(path, password).unwrap().1.name().to_owned()
}

// --- format ------------------------------------------------------------------------------

#[test]
fn everything_comes_back() {
    for password in [None, Some("şifre"), Some("")] {
        let (_dir, path, file) = new_file(password.map(Key::cheap));
        drop(file);
        let (file, book) = BookFile::open(&path, password).unwrap();
        book.check();
        assert_eq!(book, sample());
        assert_eq!((file.path(), file.key.is_some()), (path.as_path(), password.is_some()));
    }
}

#[test]
fn a_plain_book_can_be_read_without_the_app() {
    let bytes = format::encode(&sample()).unwrap();
    let mut zip = ZipArchive::new(Cursor::new(bytes.as_slice())).unwrap();
    let mut text = |name| std::io::read_to_string(zip.by_name(name).unwrap()).unwrap();
    assert!(text("README.txt").contains("StoryLoom"));
    let json = text("book.json");
    assert!(json.contains("Yağmur ığdır") && json.lines().count() > 100);
    let photo = zip.file_names().filter(|n| n.as_ref().unwrap().ends_with(".jpg")).count();
    assert_eq!((photo, zip.len()), (1, 5));
    for i in 2..5 {
        assert_eq!(zip.by_index(i).unwrap().compression(), zip::CompressionMethod::Stored);
    }
}

#[test]
fn other_files_are_no_books() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("x.loom");
    let docx = archive(&[("word/document.xml", b"<w/>")]);
    for bytes in [docx.as_slice(), b"Once upon a time", b"L", &[0; 5000]] {
        fs::write(&path, bytes).unwrap();
        assert!(matches!(BookFile::open(&path, None), Err(StoreError::NotABook)));
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    assert!(matches!(BookFile::open(dir.path(), None), Err(StoreError::NotABook)));
    // A film, which must not be read into memory.
    fs::write(&path, "PK").unwrap();
    File::options().write(true).open(&path).unwrap().set_len(format::MAX_FILE + 1).unwrap();
    assert!(
        matches!(BookFile::open(&path, None), Err(StoreError::Damaged(what)) if what.contains("too big"))
    );
    fs::write(&path, "").unwrap();
    assert!(matches!(BookFile::open(&path, None), Err(StoreError::Damaged(_))));
    let missing = BookFile::open(&dir.path().join("y.loom"), None);
    assert!(matches!(missing, Err(StoreError::Io(e)) if e.kind() == ErrorKind::NotFound));
}

#[test]
fn newer_books_are_recognised() {
    assert!(matches!(edited(|j| j["format"] = 2.into()), Err(StoreError::TooNew)));
    assert!(matches!(edited(|j| *j = json!({ "format": 9, "book": "changed" })), Err(StoreError::TooNew)));
    assert!(matches!(edited(|j| j["book"] = "changed".into()), Err(StoreError::Damaged(_))));
    assert!(matches!(edited(|j| j["format"] = Value::Null), Err(StoreError::Damaged(_))));
}

#[test]
fn a_broken_structure_is_refused() {
    let chapter = |b: &Value| b["nodes"][b["shelf"][0].to_string()]["children"][0].to_string();
    let cases: [fn(&mut Value, &str); 10] = [
        |b, _| b["shelf"] = json!([]),
        |b, c| b["shelf"] = json!([c.parse::<u64>().unwrap()]),
        |b, c| b["shelf"].as_array_mut().unwrap().push(c.parse::<u64>().unwrap().into()),
        |b, _| b["volumes"] = json!({}),
        |b, _| b["shelf"].as_array_mut().unwrap().push(999.into()),
        |b, _| b["story"] = json!([]),
        |b, _| b["story"][0] = b["story"][1].clone(),
        |b, c| b["trash"] = b["nodes"][c]["children"].clone(),
        |b, c| b["nodes"][c]["children"][0] = c.parse::<u64>().unwrap().into(),
        |b, c| b["nodes"][c]["kind"] = "Scene".into(),
    ];
    for (i, case) in cases.iter().enumerate() {
        let result = edited(|j| {
            let c = chapter(&j["book"]);
            case(&mut j["book"], &c);
        });
        assert!(matches!(result, Err(StoreError::Damaged(_))), "case {i}");
    }
    let huge = edited(|j| j["book"]["labels"] = json!({ u64::MAX.to_string(): {} }));
    assert!(matches!(huge, Err(StoreError::Damaged(_))));
}

#[test]
fn harmless_damage_is_mended() {
    // A new note must never take the number, and so the place, of an older one.
    let note = json!({ "7000": { "title": "Sır" } });
    let mut book = edited(|j| (j["book"]["notes"], j["book"]["next_id"]) = (note, 5.into())).unwrap();
    assert_eq!(book.new_id::<StoryNoteId>(), StoryNoteId(7001));

    for next in [json!(0), json!(2), json!(u64::MAX)] {
        let mut book = edited(|j| j["book"]["next_id"] = next).unwrap();
        let id: u64 = book.new_id();
        assert_eq!(id, book.snapshots[0].id.0 + 1);
    }
    for uid in ["", "../../etc", "a/b", "ş"] {
        let book = edited(|j| j["book"]["uid"] = uid.into()).unwrap();
        assert!(is_safe_uid(&book.uid) && book.uid != uid);
    }
    fn matter(j: &mut Value) -> &mut Value {
        j["book"]["volumes"].as_object_mut().unwrap().values_mut().next().unwrap().get_mut("matter").unwrap()
    }
    let book = edited(|j| {
        let bold = |start: u64, end: u64| json!({ "start": start, "end": end, "style": 1 });
        matter(j)["epigraph"] = json!([
            { "text": "a\nşb", "marks": [bold(3, 99), bold(0, 1), bold(0, 4), { "start": 4, "end": 5 }] },
            { "text": "words", "kind": "SceneBreak" },
            { "text": "h", "kind": { "Heading": 200 } },
        ]);
        matter(j)["dedication"] = json!([]);
        j["book"]["structure"]["beats"][0]["at"] = 1e300.into();
    })
    .unwrap();
    let text = &book.volume(book.first()).matter.epigraph;
    text.check();
    assert_eq!(text.plain(), "a şb\nwords\nh");
    assert_eq!((text.para(1).kind, text.para(2).kind), (ParaKind::Body, ParaKind::Heading(3)));
    assert_eq!(book.volume(book.first()).matter.dedication, Text::default());
    assert_eq!(book.structure.unwrap().beats[0].at, 0.0);
}

#[test]
fn books_from_before_any_field_was_added_still_open() {
    /// Every place of a field in the file, by its path. Numbers of things are no fields.
    fn fields(value: &Value, path: &str, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => map.iter().for_each(|(name, v)| {
                let path = format!("{path}/{name}");
                if name.parse::<u64>().is_err() {
                    out.push(path.clone());
                }
                fields(v, &path, out);
            }),
            Value::Array(list) => {
                list.iter().enumerate().for_each(|(i, v)| fields(v, &format!("{path}/{i}"), out));
            }
            _ => {}
        }
    }
    let mut all = vec![];
    let mut book = sample();
    book.assets.clear();
    fields(&json!(book), "/book", &mut all);
    let mut refused = BTreeSet::new();
    for path in &all {
        let (parent, name) = path.rsplit_once('/').unwrap();
        let result = edited(|j| _ = j.pointer_mut(parent).unwrap().as_object_mut().unwrap().remove(name));
        if result.is_err() {
            refused.insert(name);
        }
    }
    // What a thing cannot be without. A new field must not appear here.
    let needed = [
        "Heading", "Image", "Place", "at", "beats", "children", "created", "end", "filter", "from", "id",
        "image", "kind", "name", "nodes", "pos", "scenes", "sheet", "start", "story", "target", "to",
        "trash",
    ];
    assert_eq!(refused.into_iter().collect::<Vec<_>>(), needed);
}

/// Fields that came later. A book that does not use them does not have them in its file.
const LATER: [&str; 6] = ["filled", "aliases", "pieces", "editorial", "received", "change"];

/// Takes them out and counts them.
fn without_later(value: &mut Value) -> usize {
    match value {
        Value::Object(map) => {
            let before = map.len();
            map.retain(|name, _| !LATER.contains(&name.as_str()));
            before - map.len() + map.values_mut().map(without_later).sum::<usize>()
        }
        Value::Array(list) => list.iter_mut().map(without_later).sum(),
        _ => 0,
    }
}

#[test]
fn a_book_without_the_later_fields_opens_and_does_not_grow_by_them() {
    let mut old = json!({ "format": 1, "book": sample_without_pictures() });
    assert_eq!(without_later(&mut old), 0, "a book that does not use them has none of them");
    let bytes = old.to_string();
    let book = format::decode(&archive(&[("book.json", bytes.as_bytes())])).unwrap();
    book.check();
    assert_eq!(book, sample_without_pictures());
    assert_eq!(json!({ "format": 1, "book": book }).to_string(), bytes, "it is saved as it was");
}

#[test]
fn a_book_that_uses_the_later_fields_opens_without_them() {
    let mut book = sample_without_pictures();
    let ada = *book.sheets.keys().next().unwrap();
    book.sheet_mut(ada).unwrap().aliases = vec!["Adacık".into()];
    let scene = book.scenes()[0];
    book.node_mut(scene).filled.insert(ada);
    let id = book.new_id();
    book.maps[0].pieces.push(Piece::new(id, "island-1", [0.5, 0.5], 0.1));
    let mut json = json!({ "format": 1, "book": book });
    assert_eq!(format::decode(&archive(&[("book.json", json.to_string().as_bytes())])).unwrap(), book);
    assert_eq!(without_later(&mut json), 3);
    let back = format::decode(&archive(&[("book.json", json.to_string().as_bytes())])).unwrap();
    assert!(back.sheets[&ada].aliases.is_empty() && back.node(scene).filled.is_empty());
    assert!(back.maps[0].pieces.is_empty());
}

#[test]
fn a_drawing_without_name_scenes_and_way_opens_and_does_not_grow_by_them() {
    let old = json!({
        "id": 7, "drawing": "island-1", "pos": [0.5, 0.25], "size": 0.5, "turn": 0.0, "flip": false
    });
    let piece: Piece = serde_json::from_value(old.clone()).unwrap();
    assert_eq!(piece, Piece::new(crate::PieceId(7), "island-1", [0.5, 0.25], 0.5));
    assert_eq!(json!(piece), old);
    let all = Piece {
        name: "Kızılada".into(),
        from: Some(NodeId(1)),
        until: Some(NodeId(2)),
        way: vec![[-0.5, 0.0], [0.5, 0.25]],
        ..piece
    };
    assert_eq!(serde_json::from_value::<Piece>(json!(all)).unwrap(), all);
}

fn sample_without_pictures() -> Book {
    let mut book = sample();
    book.assets.clear();
    book
}

#[test]
fn positions_that_are_no_numbers_do_not_make_a_file_unreadable() {
    let mut book = sample();
    Arc::make_mut(&mut book.chart).nodes[0].pos[0] = f32::NAN;
    book.maps[0].pins[0].pos[1] = f32::INFINITY;
    let back = format::decode(&format::encode(&book).unwrap()).unwrap();
    assert_eq!((back.chart.nodes[0].pos, back.maps[0].pins[0].pos), ([0.0, 0.1], [0.25, 0.0]));
}

#[test]
fn pictures_nobody_uses_are_gone_after_opening() {
    let (_dir, path, mut file) = new_file(None);
    let mut book = sample();
    let old = book.add_asset("old map", "image/png", vec![9; 50_000].into());
    file.save(&book).unwrap();
    let big = fs::metadata(&path).unwrap().len();
    drop(file);
    let (mut file, opened) = BookFile::open(&path, None).unwrap();
    assert!(!opened.assets.contains_key(&old));
    assert_eq!(opened.assets, sample().assets);
    file.save(&opened).unwrap();
    assert!(fs::metadata(&path).unwrap().len() + 50_000 <= big);
}

#[test]
fn a_missing_picture_is_reported() {
    let json = json!({ "format": 1, "book": sample() }).to_string();
    let result = format::decode(&archive(&[("book.json", json.as_bytes())]));
    assert!(matches!(result, Err(StoreError::Damaged(what)) if what.contains("Ev.png")));
}

// --- damage ------------------------------------------------------------------------------

/// Opens bytes as a file would be. Whatever is accepted must be the whole, right book.
fn read(bytes: &[u8]) -> Result<Book, StoreError> {
    let mut bytes = bytes.to_vec();
    if crypto::is_encrypted(&bytes) {
        format::decode(crypto::open(&mut bytes, Some("p"))?.0)
    } else {
        format::decode(&bytes)
    }
}

fn plain_and_encrypted() -> [Vec<u8>; 2] {
    let plain = format::encode(&sample()).unwrap().to_vec();
    let mut body = plain.clone();
    let header = crypto::seal(crypto::MAGIC, &Key::cheap("p"), &mut body).unwrap();
    [plain, [header.as_slice(), &body].concat()]
}

#[test]
fn cut_off_files_are_refused() {
    for bytes in plain_and_encrypted() {
        assert_eq!(read(&bytes).unwrap(), sample());
        for end in (0..bytes.len()).step_by(7).chain(bytes.len() - 40..bytes.len()) {
            assert!(read(&bytes[..end]).is_err(), "cut at {end} of {}", bytes.len());
        }
    }
}

#[test]
fn flipped_bits_never_give_a_wrong_book() {
    let [plain, encrypted] = plain_and_encrypted();
    for at in 0..plain.len() {
        let mut bytes = plain.clone();
        bytes[at] ^= 1 << (at % 8);
        if let Ok(book) = read(&bytes) {
            assert_eq!(book, sample(), "byte {at}");
        }
    }
    for at in 0..encrypted.len() {
        let mut bytes = encrypted.clone();
        bytes[at] ^= 1 << (at % 8);
        let result = read(&bytes);
        assert!(result.is_err(), "byte {at}");
        if at >= 10 {
            assert!(matches!(result, Err(StoreError::Damaged(_))), "byte {at}: {result:?}");
        }
    }
}

proptest! {
    #[test]
    fn random_bytes_give_errors(
        bytes in prop::collection::vec(any::<u8>(), 0..400), start in 0usize..4, at in any::<prop::sample::Index>()
    ) {
        let [plain, encrypted] = plain_and_encrypted();
        let mut mixed = match start {
            0 => vec![],
            1 => crypto::MAGIC.to_vec(),
            2 => plain,
            _ => encrypted,
        };
        // In the middle of a good file, or after the magic bytes.
        let from = if start < 2 { mixed.len() } else { at.index(mixed.len()) };
        let to = mixed.len().min(from + bytes.len());
        mixed.splice(from..to, bytes);
        if let Ok(book) = read(&mixed) {
            prop_assert_eq!(book, sample());
        }
    }
}

// --- password ----------------------------------------------------------------------------

#[test]
fn passwords() {
    let (_dir, path, file) = new_file(Some(Key::cheap("doğru")));
    drop(file);
    let open = |password| BookFile::open(&path, password).map(|_| ());
    assert!(matches!(open(None), Err(StoreError::NeedsPassword)));
    for wrong in ["", "dogru", "doğru "] {
        assert!(matches!(open(Some(wrong)), Err(StoreError::WrongPassword)));
    }
    open(Some("doğru")).unwrap();
}

#[test]
fn the_real_key_is_slow_and_says_nothing() {
    let key = Key::new("gizli");
    assert_eq!(format!("{key:?}"), "Key");
    let (_dir, path, file) = new_file(Some(key));
    drop(file);
    let bytes = fs::read(&path).unwrap();
    let numbers: Vec<_> =
        bytes[10..22].chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
    assert_eq!(numbers, [64 * 1024, 3, 1]);
    assert_eq!(title(&path, Some("gizli")), "Kış Güneşi");
}

#[test]
fn a_key_knows_its_password() {
    let key = Key::cheap("doğru");
    assert!(key.opens_with("doğru"));
    for wrong in ["", "dogru", "doğru ", "DOĞRU"] {
        assert!(!key.opens_with(wrong), "{wrong}");
    }
    let (_dir, path, file) = new_file(Some(Key::cheap("")));
    drop(file);
    let key = BookFile::open(&path, Some("")).unwrap().0.key.unwrap();
    assert!(key.opens_with("") && !key.opens_with(" "));
}

/// The same words, typed on a keyboard and copied from a file name of macOS.
#[test]
fn a_password_opens_however_its_accents_are_written() {
    let (joined, apart) = ("şifré Ğ 각", "s\u{327}ifre\u{301} G\u{306} \u{1100}\u{1161}\u{11a8}");
    assert_eq!(crate::lang::composed(apart), joined);
    // Half of each, as it is when a part is pasted.
    let mixed = "s\u{327}ifré Ğ 각";
    for (made, typed) in [(joined, apart), (apart, joined), (joined, mixed), (apart, mixed)] {
        let (dir, path, file) = new_file(Some(Key::cheap(made)));
        assert!(file.key.as_ref().unwrap().opens_with(typed), "the old password of a change");
        drop(file);
        let (mut file, book) = BookFile::open(&path, Some(typed)).unwrap();
        // The file keeps the password it was made with, and so do its versions.
        file.save(&book).unwrap();
        let backups = Backups { dir: dir.path().join("backups") };
        let now = jiff::civil::date(2027, 3, 4).at(9, 30, 0, 0);
        let version = backups.keep_unsaved(&book, file.key.clone(), now).unwrap();
        drop(file);
        for path in [&path, &version] {
            assert_eq!([made, typed].map(|p| title(path, Some(p))), ["Kış Güneşi"; 2]);
            for wrong in ["sifre G 각", "ŞIFRÉ Ğ 각"] {
                assert!(matches!(BookFile::open(path, Some(wrong)), Err(StoreError::WrongPassword)));
            }
        }
    }
    // Existing books: what was typed goes first, in whatever way it was written.
    let (_dir, path, file) = new_file(Some(Key::cheap(mixed)));
    drop(file);
    assert_eq!(title(&path, Some(mixed)), "Kış Güneşi");
}

#[test]
fn an_encrypted_file_shows_nothing_and_never_repeats() {
    let (_dir, path, mut file) = new_file(Some(Key::cheap("p")));
    let first = fs::read(&path).unwrap();
    file.save(&sample()).unwrap();
    let second = fs::read(&path).unwrap();
    assert_eq!(first[..54], second[..54]);
    let same = first[54..].iter().zip(&second[54..]).filter(|(a, b)| a == b).count();
    assert!(same < first.len() / 50, "{same} of {} bytes are the same", first.len());
    for word in [&b"book.json"[..], b"PK\x03\x04", b"README", &[7; 20]] {
        assert!(!first.windows(word.len()).any(|w| w == word));
    }
}

#[test]
fn hostile_password_settings_are_refused_at_once() {
    let [_, good] = plain_and_encrypted();
    for (at, value) in [(10, u32::MAX), (14, 1 << 30), (18, 5), (10, 0), (14, 0), (18, 0)] {
        let mut bytes = good.clone();
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
        let sum = disk::hash(&[&bytes[..46]]).to_le_bytes();
        bytes[46..54].copy_from_slice(&sum);
        assert!(matches!(read(&bytes), Err(StoreError::Damaged(_))));
    }
    let mut newer = good;
    newer[8] = 2;
    assert!(matches!(read(&newer), Err(StoreError::TooNew)));
}

#[test]
fn the_password_can_be_added_changed_and_removed() {
    let (_dir, path, mut file) = new_file(None);
    for password in [Some("bir"), Some("iki"), None] {
        file.key = password.map(Key::cheap);
        file.save(&sample()).unwrap();
        drop(file);
        file = BookFile::open(&path, password).unwrap().0;
        assert_eq!(crypto::is_encrypted(&fs::read(&path).unwrap()), password.is_some());
    }
}

// --- saving ------------------------------------------------------------------------------

#[test]
fn creating() {
    let (dir, path, file) = new_file(None);
    let again = |replace| BookFile::create(&path, &mut retitled("New"), None, replace);
    assert!(matches!(again(true), Err(StoreError::AlreadyOpen)));
    drop(file);
    assert!(matches!(again(false), Err(StoreError::Io(e)) if e.kind() == ErrorKind::AlreadyExists));
    assert_eq!(title(&path, None), "Kış Güneşi");
    drop(again(true).unwrap());
    assert_eq!(title(&path, None), "New");
    assert!(only(dir.path(), &["Kitabım.loom"]));

    let mut books = [Book::new("a", "", Language::Turkish), Book::new("b", "", Language::Turkish)];
    for (i, book) in books.iter_mut().enumerate() {
        BookFile::create(&dir.path().join(i.to_string()), book, None, false).unwrap();
        assert!(is_safe_uid(&book.uid) && book.uid.len() == 32);
    }
    assert_ne!(books[0].uid, books[1].uid);
}

#[test]
fn a_missing_folder_is_an_error() {
    let (dir, path, mut file) = new_file(None);
    let nowhere = dir.path().join("no/book.loom");
    let result = BookFile::create(&nowhere, &mut sample(), None, false);
    assert!(matches!(result, Err(StoreError::Io(e)) if e.kind() == ErrorKind::NotFound));
    fs::remove_file(&path).unwrap();
    fs::remove_dir(dir.path()).unwrap();
    assert!(matches!(file.save(&sample()), Err(StoreError::Io(_))));
    // The folder comes back, for example with the memory stick it is on.
    fs::create_dir(dir.path()).unwrap();
    file.save(&retitled("Back")).unwrap();
    drop(file);
    assert_eq!(title(&path, None), "Back");
}

#[cfg(unix)]
#[test]
fn a_read_only_folder_is_an_error_and_keeps_the_book() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, path, mut file) = new_file(None);
    let allow = |mode| fs::set_permissions(dir.path(), fs::Permissions::from_mode(mode)).unwrap();
    allow(0o500);
    if File::create(dir.path().join("probe")).is_ok() {
        return; // The administrator may write everywhere.
    }
    let result = file.save(&retitled("New"));
    assert!(matches!(result, Err(StoreError::Io(e)) if e.kind() == ErrorKind::PermissionDenied));
    drop(file);
    let (mut file, book) = BookFile::open(&path, None).unwrap();
    assert_eq!(book, sample());
    allow(0o700);
    file.save(&retitled("New")).unwrap();
    assert!(only(dir.path(), &["Kitabım.loom"]));
}

#[cfg(unix)]
#[test]
fn permissions_and_symlinks_stay() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let (dir, path, file) = new_file(None);
    drop(file);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    let links = tempfile::tempdir().unwrap();
    let link = links.path().join("link.loom");
    symlink(&path, &link).unwrap();
    let (mut file, _) = BookFile::open(&link, None).unwrap();
    assert!(matches!(BookFile::open(&path, None), Err(StoreError::AlreadyOpen)));
    file.save(&retitled("New")).unwrap();
    drop(file);
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(title(&path, None), "New");
    assert!(only(links.path(), &["link.loom"]) && only(dir.path(), &["Kitabım.loom"]));
}

#[test]
fn leftovers_of_a_crash_are_removed_once_the_book_is_open() {
    let (dir, path, file) = new_file(Some(Key::cheap("p")));
    drop(file);
    let temp = dir.path().join(".Kitabım.loom.saving");
    fs::write(&temp, "half a book").unwrap();
    assert!(BookFile::open(&path, Some("x")).is_err());
    assert!(temp.exists());
    BookFile::open(&path, Some("p")).unwrap();
    assert!(only(dir.path(), &["Kitabım.loom"]));
}

#[test]
fn changes_from_outside_are_noticed_and_kept() {
    let (dir, path, mut file) = new_file(None);
    let theirs = format::encode(&retitled("Theirs")).unwrap();
    fs::write(&path, &theirs).unwrap();
    for _ in 0..2 {
        assert!(matches!(file.save(&retitled("Mine")), Err(StoreError::ChangedOutside)));
        assert_eq!(fs::read(&path).unwrap(), *theirs);
        assert!(only(dir.path(), &["Kitabım.loom"]));
    }
    file.save_over(&retitled("Mine")).unwrap();
    // Nothing to keep this time, then once more within the same minute.
    file.save_over(&retitled("Mine 2")).unwrap();
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    fs::write(&path, &theirs).unwrap();
    file.save_over(&retitled("Mine 3")).unwrap();
    file.save(&retitled("Mine 4")).unwrap();
    drop(file);
    assert_eq!(title(&path, None), "Mine 4");
    let others: Vec<_> =
        fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().path()).filter(|p| *p != path).collect();
    assert_eq!(others.len(), 2);
    for other in others {
        let name = other.file_name().unwrap().to_str().unwrap();
        assert!(name.starts_with("Kitabım (other version 20") && name.ends_with(".loom"), "{name}");
        assert_eq!(title(&other, None), "Theirs");
    }
}

#[test]
fn the_app_names_the_version_from_outside() {
    let (dir, path, mut file) = new_file(None);
    fs::write(&path, format::encode(&retitled("Theirs")).unwrap()).unwrap();
    file.other_version = "{book} (andere Fassung {when})".into();
    file.save_over(&retitled("Mine")).unwrap();
    let names = fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap());
    let names: Vec<String> = names.filter(|n| *n != "Kitabım.loom").collect();
    assert!(names.len() == 1 && names[0].starts_with("Kitabım (andere Fassung 20"), "{names:?}");
}

#[test]
fn a_version_set_aside_for_nothing_goes_back() {
    let (dir, path, _file) = new_file(None);
    let before = fs::read(&path).unwrap();
    // The new version could not replace the old one, which is still there …
    let other = disk::set_aside(&path, OTHER_VERSION).unwrap();
    disk::put_back(&other, &path);
    assert!(only(dir.path(), &["Kitabım.loom"]));
    // … or had to make room on a disk without links …
    let other = disk::set_aside(&path, OTHER_VERSION).unwrap();
    fs::remove_file(&path).unwrap();
    disk::put_back(&other, &path);
    assert!(only(dir.path(), &["Kitabım.loom"]));
    assert_eq!(fs::read(&path).unwrap(), before);
    // … or a third version came in between.
    let other = disk::set_aside(&path, OTHER_VERSION).unwrap();
    fs::remove_file(&path).unwrap();
    fs::write(&path, "third").unwrap();
    disk::put_back(&other, &path);
    assert_eq!((fs::read(&other).unwrap(), fs::read(&path).unwrap()), (before, b"third".to_vec()));
}

#[test]
fn a_new_date_alone_is_no_change() {
    let (_dir, path, mut file) = new_file(Some(Key::cheap("p")));
    let touch = |seconds| {
        let time = SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
        File::options().write(true).open(&path).unwrap().set_modified(time).unwrap();
    };
    touch(1_000_000_000);
    file.save(&sample()).unwrap();
    // The same size with another content is one.
    let mut bytes = fs::read(&path).unwrap();
    *bytes.last_mut().unwrap() ^= 1;
    fs::write(&path, bytes).unwrap();
    touch(1_000_000_000);
    assert!(matches!(file.save(&sample()), Err(StoreError::ChangedOutside)));
}

#[test]
fn a_file_that_disappeared_is_written_again() {
    let (_dir, path, mut file) = new_file(None);
    fs::remove_file(&path).unwrap();
    file.save(&retitled("Back")).unwrap();
    drop(file);
    assert_eq!(title(&path, None), "Back");
}

#[test]
fn a_book_opens_only_once() {
    let (_dir, path, file) = new_file(None);
    assert!(matches!(BookFile::open(&path, None), Err(StoreError::AlreadyOpen)));
    drop(file);
    let first = BookFile::open(&path, None).unwrap();
    assert!(matches!(BookFile::open(&path, None), Err(StoreError::AlreadyOpen)));
    drop(first);
    BookFile::open(&path, None).unwrap();
}

// --- saver -------------------------------------------------------------------------------

fn wait(saver: &Saver, ready: &mpsc::Receiver<()>) -> Saved {
    ready.recv_timeout(Duration::from_secs(20)).expect("a result comes");
    saver.poll().expect("notify is called when a result is there")
}

fn saver(file: BookFile, backups: Option<Backups>) -> (Saver, mpsc::Receiver<()>) {
    let (send, ready) = mpsc::channel();
    (Saver::new(file, backups, move || _ = send.send(())), ready)
}

#[test]
fn the_newest_request_wins() {
    let (_dir, path, file) = new_file(None);
    let (saver, ready) = saver(file, None);
    for revision in 1..=50 {
        saver.save(retitled(&revision.to_string()), revision);
    }
    let mut seen = 0;
    while seen < 50 {
        let saved = wait(&saver, &ready);
        assert!(saved.result.is_ok() && saved.backup_error.is_none() && saved.revision > seen);
        seen = saved.revision;
    }
    assert!(saver.poll().is_none());
    assert!(matches!(BookFile::open(&path, None), Err(StoreError::AlreadyOpen)));
    saver.finish().unwrap();
    assert_eq!(title(&path, None), "50");
}

#[test]
fn finishing_and_dropping_write_what_is_queued() {
    let (_dir, path, file) = new_file(None);
    let (first, _ready) = saver(file, None);
    first.save(retitled("one"), 1);
    first.set_key(Some(Key::cheap("p")));
    first.save(retitled("two"), 2);
    first.finish().unwrap();
    assert_eq!(title(&path, Some("p")), "two");
    let (second, _ready) = saver(BookFile::open(&path, Some("p")).unwrap().0, None);
    second.save(retitled("three"), 3);
    drop(second);
    assert_eq!(title(&path, Some("p")), "three");
    let (idle, _ready) = saver(BookFile::open(&path, Some("p")).unwrap().0, None);
    idle.finish().unwrap();
}

#[test]
fn failures_come_back_and_are_tried_again_at_the_end() {
    let (dir, path, file) = new_file(None);
    let (first, ready) = saver(file, None);
    let theirs = format::encode(&retitled("Theirs")).unwrap();
    fs::write(&path, &theirs).unwrap();
    first.save(retitled("one"), 1);
    let saved = wait(&first, &ready);
    assert!(matches!(saved.result, Err(StoreError::ChangedOutside)));
    assert!(matches!(first.finish(), Err(StoreError::ChangedOutside)));
    assert_eq!(fs::read(&path).unwrap(), *theirs);

    let (second, ready) = saver(BookFile::open(&path, None).unwrap().0, None);
    let away = dir.path().with_extension("away");
    fs::rename(dir.path(), &away).unwrap();
    second.save(retitled("two"), 2);
    assert!(matches!(wait(&second, &ready).result, Err(StoreError::Io(_))));
    fs::rename(&away, dir.path()).unwrap();
    second.finish().unwrap();
    assert_eq!(title(&path, None), "two");
}

#[test]
fn a_saver_that_stopped_says_so_at_the_next_save() {
    let (_dir, _path, file) = new_file(None);
    let saver = Saver::new(file, None, || panic!("the window is gone"));
    saver.save(retitled("one"), 1);
    let answer = || loop {
        match saver.poll() {
            Some(saved) => break saved,
            None => std::thread::yield_now(),
        }
    };
    assert!(answer().result.is_ok());
    for revision in 2..4 {
        saver.save(retitled("two"), revision);
        let saved = answer();
        assert!(saved.revision == revision && matches!(saved.result, Err(StoreError::Io(_))));
        assert!(saver.poll().is_none());
    }
    assert!(saver.finish().is_err());
}

#[test]
fn saving_over_stays_decided_when_newer_text_comes() {
    let (dir, path, file) = new_file(None);
    fs::write(&path, format::encode(&retitled("Theirs")).unwrap().as_slice()).unwrap();
    let (saver, _ready) = saver(file, None);
    saver.save_over(retitled("one"), 1);
    saver.save(retitled("two"), 2);
    saver.finish().unwrap();
    assert_eq!(title(&path, None), "two");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

#[test]
fn what_is_discarded_is_not_tried_again() {
    let (dir, path, file) = new_file(None);
    let theirs = format::encode(&retitled("Theirs")).unwrap();
    fs::write(&path, &theirs).unwrap();
    let blocked = disk::temp_path(&path);
    fs::create_dir(&blocked).unwrap();
    let (saver, ready) = saver(file, None);
    saver.save_over(retitled("mine"), 1);
    assert!(wait(&saver, &ready).result.is_err());
    fs::remove_dir(&blocked).unwrap();
    saver.discard();
    saver.save(retitled("mine, later"), 2);
    assert!(matches!(wait(&saver, &ready).result, Err(StoreError::ChangedOutside)), "not over theirs");
    saver.discard();
    saver.finish().unwrap();
    assert_eq!(fs::read(&path).unwrap(), *theirs);
    assert!(only(dir.path(), &[path.file_name().unwrap().to_str().unwrap()]));
}

#[test]
fn a_disk_that_does_not_answer_is_not_waited_for() {
    let (_dir, _path, file) = new_file(None);
    let (go_on, wait) = mpsc::channel::<()>();
    let saver = Saver::new(file, None, move || _ = wait.recv());
    saver.save(retitled("one"), 1);
    while saver.poll().is_none() {
        std::thread::yield_now();
    }
    let result = saver.finish_within(Duration::from_millis(50));
    assert!(matches!(result, Err(StoreError::Io(e)) if e.kind() == ErrorKind::TimedOut));
    drop(go_on);
}

#[test]
fn a_file_that_has_gone_is_made_again_and_told_once() {
    let (_dir, path, file) = new_file(None);
    let (saver, ready) = saver(file, None);
    fs::rename(&path, path.with_extension("moved")).unwrap();
    for (revision, was_gone) in [(1, true), (2, false)] {
        saver.save(retitled("mine"), revision);
        let saved = wait(&saver, &ready);
        assert!(saved.result.is_ok());
        assert_eq!(saved.was_gone, was_gone);
    }
}

#[test]
fn the_uid_of_a_file_is_found_with_the_key_of_the_book() {
    let (_dir, path, file) = new_file(Some(Key::cheap("p")));
    let (key, uid) = (file.key.clone(), sample().uid);
    assert_eq!(uid_of(&path, key.as_ref()).unwrap(), uid);
    for other in [None, Some(Key::cheap("p"))] {
        assert!(matches!(uid_of(&path, other.as_ref()), Err(StoreError::NeedsPassword)));
    }
    let (_dir, path, _file) = new_file(None);
    assert_eq!(uid_of(&path, None).unwrap(), uid);
    assert_eq!(uid_of(&path, key.as_ref()).unwrap(), uid);
    fs::write(&path, "no book").unwrap();
    assert!(uid_of(&path, None).is_err());
}

// --- backups -----------------------------------------------------------------------------

fn backups(dir: &TempDir) -> (Backups, String) {
    (Backups { dir: dir.path().join("backups") }, sample().uid)
}

#[test]
fn opening_makes_a_backup_only_if_something_is_new() {
    let (dir, path, file) = new_file(Some(Key::cheap("p")));
    let (store, uid) = backups(&dir);
    assert!(store.list(&uid).is_empty());
    saver(file, Some(store.clone())).0.finish().unwrap();
    let first = store.list(&uid);
    assert_eq!(first.len(), 1);
    assert_eq!(fs::read(&first[0].path).unwrap(), fs::read(&path).unwrap());
    assert_eq!(first[0].bytes, fs::metadata(&path).unwrap().len());
    assert_eq!(first[0].created.len(), 16);
    saver(BookFile::open(&path, Some("p")).unwrap().0, Some(store.clone())).0.finish().unwrap();
    assert_eq!(store.list(&uid), first);

    // Saved within the ten minutes: no new backup until the book is opened again.
    let (third, _ready) = saver(BookFile::open(&path, Some("p")).unwrap().0, Some(store.clone()));
    third.save(retitled("New"), 1);
    third.finish().unwrap();
    assert_eq!(store.list(&uid), first);
    saver(BookFile::open(&path, Some("p")).unwrap().0, Some(store.clone())).0.finish().unwrap();
    let both = store.list(&uid);
    assert_eq!((both.len(), &both[1]), (2, &first[0]));
    assert!(both[0].created > both[1].created);
    assert_eq!(title(&both[0].path, Some("p")), "New");
}

#[test]
fn a_failing_backup_is_reported_and_does_not_stop_the_save() {
    let (dir, path, file) = new_file(None);
    let (store, uid) = backups(&dir);
    fs::write(&store.dir, "a file where the folder should be").unwrap();
    let (saver, ready) = saver(file, Some(store.clone()));
    for revision in 1..3 {
        saver.save(retitled("New"), revision);
        let saved = wait(&saver, &ready);
        assert!(saved.result.is_ok() && saved.backup_error.is_some());
    }
    fs::remove_file(&store.dir).unwrap();
    saver.save(retitled("Newer"), 3);
    assert!(wait(&saver, &ready).backup_error.is_none());
    assert_eq!(store.list(&uid).len(), 1);
    saver.finish().unwrap();
    assert_eq!(title(&path, None), "Newer");
}

#[test]
fn old_backups_go_and_other_files_stay() {
    let (dir, path, _file) = new_file(None);
    let (store, uid) = backups(&dir);
    let folder = store.dir.join(&uid);
    fs::create_dir_all(&folder).unwrap();
    let names = ["2020-05-01T10-00.loom", "2020-05-01T11-00.loom", "2020-05-01T11-00 copy.loom", "notes.txt"];
    for name in names {
        fs::write(folder.join(name), name).unwrap();
    }
    fs::write(folder.join(".2027-01-31T18-10.loom.saving"), "half").unwrap();
    let now = jiff::civil::date(2027, 1, 31).at(18, 20, 59, 0);
    store.add(&uid, &path, now).unwrap();
    store.add(&uid, &path, now).unwrap();
    assert!(only(&folder, &[names[2], names[1], "2027-01-31T18-20.loom", names[3]]));
    assert_eq!(store.list(&uid)[0].created, "2027-01-31T18:20");
}

#[test]
fn a_uid_cannot_lead_out_of_the_backup_folder() {
    let (dir, path, _file) = new_file(None);
    let (store, _) = backups(&dir);
    let now = jiff::civil::date(2027, 1, 31).at(18, 20, 0, 0);
    for uid in ["", ".", "..", "../x", "/tmp", "a\\b", "c:x"] {
        assert!(store.add(uid, &path, now).is_err());
        assert!(store.list(uid).is_empty());
    }
    assert!(!store.dir.exists());
}

#[test]
fn a_backup_that_is_read_at_the_same_time_is_encrypted_too() {
    // They meet in about one of twelve rounds.
    for _ in 0..60 {
        encrypt_while_reading();
    }
}
fn encrypt_while_reading() {
    let (dir, path, mut file) = new_file(None);
    let (store, uid) = backups(&dir);
    let now = jiff::civil::date(2027, 1, 31).at(18, 20, 0, 0);
    for minute in 0..60 {
        file.save(&retitled(&minute.to_string())).unwrap();
        store.add(&uid, &path, now + jiff::Span::new().minutes(minute)).unwrap();
    }
    let done = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while !done.load(std::sync::atomic::Ordering::Relaxed) {
                    // In the order of the encryption, to meet it often.
                    store.list(&uid).iter().rev().for_each(|b| _ = BookFile::open(&b.path, None));
                }
            });
        }
        let result = store.encrypt_all(&uid, &Key::cheap("p"));
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        result.unwrap();
    });
    for backup in store.list(&uid) {
        assert!(matches!(BookFile::open(&backup.path, None), Err(StoreError::NeedsPassword)));
    }
}

#[test]
fn readable_backups_can_be_encrypted_later() {
    let (dir, path, mut file) = new_file(None);
    let (store, uid) = backups(&dir);
    let now = jiff::civil::date(2027, 1, 31).at(18, 20, 0, 0);
    let key = Key::cheap("p");
    store.encrypt_all(&uid, &key).unwrap();
    for hour in 0..3 {
        file.save(&retitled(&hour.to_string())).unwrap();
        store.add(&uid, &path, now + jiff::Span::new().hours(hour)).unwrap();
    }
    file.key = Some(Key::cheap("older password"));
    file.save(&retitled("3")).unwrap();
    store.add(&uid, &path, now + jiff::Span::new().hours(3)).unwrap();
    let folder = store.dir.join(&uid);
    fs::write(folder.join(".2027-01-31T18-10.loom.saving"), "half").unwrap();
    fs::write(folder.join("notes.txt"), "mine").unwrap();

    store.encrypt_all(&uid, &key).unwrap();
    store.encrypt_all(&uid, &key).unwrap();
    let all = store.list(&uid);
    assert_eq!(all.len(), 4);
    assert_eq!(title(&all[0].path, Some("older password")), "3");
    for (hour, backup) in all[1..].iter().rev().enumerate() {
        assert!(matches!(BookFile::open(&backup.path, None), Err(StoreError::NeedsPassword)));
        assert_eq!(title(&backup.path, Some("p")), hour.to_string());
    }
    assert_eq!(fs::read(folder.join("notes.txt")).unwrap(), b"mine");
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 5);
}

#[test]
fn unsaved_changes_stay_for_good_and_keep_their_time() {
    let (dir, path, _file) = new_file(None);
    let (store, uid) = backups(&dir);
    let then = jiff::civil::date(2020, 5, 1).at(10, 0, 0, 0);
    let kept = store.keep_unsaved(&retitled("kept"), None, then).unwrap();
    let again = store.keep_unsaved(&retitled("kept, too"), None, then).unwrap();
    fs::copy(&path, store.dir.join(&uid).join("2020-05-01T11-00.loom")).unwrap();
    store.add(&uid, &path, jiff::civil::date(2027, 1, 31).at(18, 20, 0, 0)).unwrap();
    let list = store.list(&uid);
    let seen: Vec<_> = list.iter().map(|b| (b.created.as_str(), b.unsaved)).collect();
    // The regular copy of that day is the same as the book, so there was nothing to add.
    assert_eq!(seen, [("2020-05-01T11:00", false), ("2020-05-01T10:01", true), ("2020-05-01T10:00", true)]);
    fs::write(&path, format::encode(&retitled("New")).unwrap().as_slice()).unwrap();
    store.add(&uid, &path, jiff::civil::date(2027, 1, 31).at(18, 20, 0, 0)).unwrap();
    assert!(kept.exists() && again.exists());

    let time = std::time::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
    fs::File::options().write(true).open(&kept).unwrap().set_modified(time).unwrap();
    store.encrypt_all(&uid, &Key::cheap("p")).unwrap();
    assert_eq!(title(&kept, Some("p")), "kept");
    assert_eq!(fs::metadata(&kept).unwrap().modified().unwrap(), time);
}

#[test]
fn unsaved_changes_that_are_being_written_are_no_leftover() {
    let (dir, path, _file) = new_file(None);
    let (store, uid) = backups(&dir);
    let now = jiff::civil::date(2027, 1, 31).at(18, 20, 0, 0);
    let kept = fs::canonicalize(store.keep_unsaved(&retitled("kept"), None, now).unwrap()).unwrap();
    let half = disk::temp_path(&kept);
    fs::write(&half, "half").unwrap();
    let lock = Lock::take(&kept).unwrap();
    store.add(&uid, &path, now).unwrap();
    assert!(half.exists());
    drop(lock);
    store.encrypt_all(&uid, &Key::cheap("p")).unwrap();
    assert!(!half.exists());
}

/// Somebody looks at a version while all of them are encrypted: saving must not wait for that.
#[test]
fn a_new_backup_does_not_wait_for_the_encryption_of_the_old_ones() {
    let (dir, path, _file) = new_file(None);
    let (store, uid) = backups(&dir);
    let now = jiff::civil::date(2027, 1, 31).at(18, 20, 0, 0);
    store.add(&uid, &path, now).unwrap();
    let read = BookFile::open(&store.list(&uid)[0].path, None).unwrap();
    std::thread::scope(|scope| {
        let work = scope.spawn(|| store.encrypt_all(&uid, &Key::cheap("p")));
        std::thread::sleep(Duration::from_millis(100));
        let start = std::time::Instant::now();
        fs::write(&path, format::encode(&retitled("New")).unwrap().as_slice()).unwrap();
        store.add(&uid, &path, now + jiff::Span::new().hours(1)).unwrap();
        let took = start.elapsed();
        drop(read);
        work.join().unwrap().unwrap();
        assert!(took < Duration::from_secs(3), "{took:?}");
    });
    assert_eq!(store.list(&uid).len(), 2);
}

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_opening_and_saving() {
    let mut book = sample();
    let chapter = book.children(book.first())[0];
    let text = "Işık, İstanbul'un üstünde ağır ağır sönerken Şule kıyıda bekliyordu.\n".repeat(28);
    for _ in 0..600 {
        let scene = book.add_node(chapter, usize::MAX, NodeKind::Scene, "").unwrap();
        book.node_mut(scene).text = text.as_str().into();
    }
    assert!(Counts::default().total(&book) >= 150_000);
    let dir = tempfile::tempdir().unwrap();
    for (name, key) in [("plain", None), ("encrypted", Some(Key::cheap("p")))] {
        let path = dir.path().join(name);
        let mut file = BookFile::create(&path, &mut book, key, false).unwrap();
        let start = std::time::Instant::now();
        file.save(&book).unwrap();
        let saved = start.elapsed();
        drop(file);
        let start = std::time::Instant::now();
        let (_file, back) = BookFile::open(&path, Some("p")).unwrap();
        let opened = start.elapsed();
        println!("{name}: saved in {saved:?}, opened in {opened:?}");
        assert!(back == book);
        assert!(saved < Duration::from_millis(500) && opened < Duration::from_millis(200));
    }
}
