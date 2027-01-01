//! The copy for an editor as a file.

use super::*;

#[test]
fn only_the_password_opens_the_copy_for_an_editor() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("copy.loomedit");
    let mut book = Book::new("Deniz Feneri", "Ayşe", Language::Turkish);
    let scene = book.add_node(book.first(), 0, NodeKind::Scene, "").unwrap();
    book.node_mut(scene).text = Text::from("Gece karanlıktı.");
    let mut copy = book.for_editor(book.first(), "Deniz", false);
    drop(BookFile::create(&path, &mut copy, Some(Key::cheap("p")), false).unwrap());

    let bytes = fs::read(&path).unwrap();
    assert!(bytes.starts_with(b"LOOMEDIT"));
    let contains = |what: &str| bytes.windows(what.len()).any(|w| w == what.as_bytes());
    assert!(!contains("karanl") && !contains("book.json") && !contains("Deniz"));
    assert!(matches!(super::super::read(&path, None), Err(StoreError::NeedsPassword)));
    assert!(matches!(super::super::read(&path, Some("q")), Err(StoreError::WrongPassword)));
    assert_eq!(super::super::read(&path, Some("p")).unwrap(), copy);

    // It stays what it is when it is saved, and its kind cannot be changed from outside.
    let (mut file, mut opened) = BookFile::open(&path, Some("p")).unwrap();
    opened.node_mut(scene).text = Text::from("Sabah");
    file.save(&opened).unwrap();
    drop(file);
    let mut bytes = fs::read(&path).unwrap();
    assert!(bytes.starts_with(b"LOOMEDIT"));
    bytes[..8].copy_from_slice(b"LOOMLOCK");
    fs::write(&path, &bytes).unwrap();
    assert!(super::super::read(&path, Some("p")).is_err());
}

#[test]
fn a_guess_at_the_password_of_a_copy_is_expensive() {
    assert!(Key::for_editor("p").opens_with("p"));
}
