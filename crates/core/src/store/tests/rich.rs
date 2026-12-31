//! Books as they stand in files: with footnotes, tables, a screenplay and the remarks of an editor,
//! and from the time before all that.

use super::*;

/// The file of a book with one scene.
fn stored(scene: &Value, comments: &Value) -> Vec<u8> {
    let book = json!({ "format": 1, "book": {
        "uid": "0123456789abcdef",
        "next_id": 9,
        "language": "German",
        "shelf": [1],
        "volumes": { "1": { "info": { "title": "Salz" } } },
        "nodes": {
            "1": { "kind": "Volume", "children": [2] },
            "2": { "kind": "Chapter", "children": [3] },
            "3": { "kind": "Scene", "title": "Am Meer", "text": scene },
        },
        "story": [3],
        "comments": comments,
    }});
    archive(&[("book.json", book.to_string().as_bytes())])
}

/// Opens the file, saves the book, and gives it with its scene and comments as they are stored now.
fn saved_again(file: &[u8]) -> (Book, Value, Value) {
    let book = format::decode(file).unwrap();
    book.check();
    let bytes = format::encode(&book).unwrap();
    assert_eq!(format::decode(&bytes).unwrap(), book);
    let mut zip = ZipArchive::new(Cursor::new(&bytes[..])).unwrap();
    let json: Value = serde_json::from_reader(zip.by_name("book.json").unwrap()).unwrap();
    let book_json = &json["book"];
    (book, book_json["nodes"]["3"]["text"].clone(), book_json["comments"].clone())
}

#[test]
fn everything_a_scene_can_have_is_stored() {
    let line = |text: &str| json!([{ "kind": "Body", "align": "Auto", "text": text }]);
    let scene = json!([
        {
            "kind": "Body", "align": "Auto", "text": "Das Salz\u{fffc} der Erde",
            "marks": [{ "start": 0, "end": 3, "style": 2, "comment": 7 }, { "start": 4, "end": 8, "style": 0, "comment": 8 }],
            "notes": [line("Meersalz.")],
        },
        {
            "kind": "Table", "align": "Auto", "text": "Preise",
            "table": { "rows": [[line("Ware"), line("Preis")], [line("Salz"), line("3")]], "header": true, "widths": [2, 1] },
        },
        { "kind": { "Screen": "Character" }, "align": "Auto", "text": "EMMA" },
        { "kind": { "Screen": "Dialogue" }, "align": "Auto", "text": "Komm!" },
    ]);
    let comments = json!({
        "7": { "text": "Warum?", "created": "2027-01-31T18:20", "resolved": false, "from": { "author": "Lektorat" } },
        "8": {
            "text": "", "created": "", "resolved": true,
            "from": { "author": "Lektorat", "change": { "Deleted": "viele" } },
        },
    });
    let (book, scene_now, comments_now) = saved_again(&stored(&scene, &comments));
    assert_eq!((scene_now, comments_now), (scene, comments));

    let text = &book.node(NodeId(3)).text;
    let lines = ["Das Salz [Meersalz.] der Erde", "Preise", "Ware | Preis", "Salz | 3", "EMMA", "Komm!"];
    assert_eq!(text.readable(), lines);
    assert_eq!(text.para(2).kind, ParaKind::Screen(Screen::Character));
    let remark = book.comments[&CommentId(8)].from.clone().unwrap();
    assert_eq!(remark, Remark { author: "Lektorat".into(), change: Some(Edit::Deleted("viele".into())) });
}

#[test]
fn a_file_from_before_stays_as_it_was() {
    let scene = json!([
        { "kind": "Body", "align": "Auto", "text": "Das Salz", "marks": [{ "start": 0, "end": 3, "style": 1, "comment": 7 }] },
        { "kind": "SceneBreak", "align": "Auto", "text": "" },
    ]);
    let comments = json!({ "7": { "text": "Warum?", "created": "2027-01-31T18:20", "resolved": false } });
    let (book, scene_now, comments_now) = saved_again(&stored(&scene, &comments));
    assert_eq!((scene_now, comments_now), (scene, comments));
    assert!(book.node(NodeId(3)).text.inners().next().is_none());
    assert_eq!(book.comments[&CommentId(7)].from, None);
}
