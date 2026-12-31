//! Kills a program again and again while it saves. The book must survive every time.

use loom_core::{
    Book, Language, NodeId, NodeKind, Text,
    store::{BookFile, Key},
};
use std::{
    env,
    io::{BufRead, BufReader, Read},
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const KILLS: usize = 30;
const PASSWORD: &str = "şifre";

/// Every scene holds the number of the version, so that a mixture of two would be seen.
fn set_version(book: &mut Book, version: u64) {
    book.info.title = version.to_string();
    for scene in book.scenes() {
        book.node_mut(scene).text = Text::from(format!("{version} yağmur ").repeat(300).as_str());
    }
    for image in book.assets.values_mut() {
        image.bytes = vec![version as u8; 100_000].into();
    }
}

fn version(book: &Book) -> u64 {
    book.check();
    let version = book.info.title.parse().unwrap();
    let mut expected = book.clone();
    set_version(&mut expected, version);
    assert!(*book == expected, "the book mixes two versions");
    version
}

/// Not a test of its own: this is what the killed program does.
#[test]
fn child() {
    let Some(path) = env::var_os("LOOM_CRASH_BOOK") else { return };
    let password = env::var("LOOM_CRASH_PASSWORD").ok();
    let (mut file, mut book) = BookFile::open(Path::new(&path), password.as_deref()).unwrap();
    let mut n = version(&book);
    loop {
        n += 1;
        set_version(&mut book, n);
        file.save(&book).unwrap();
        println!("\nsaved {n}");
    }
}

fn survives(password: Option<&str>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Kitabım.loom");
    let mut book = Book::new("", "", Language::Turkish);
    let chapter: NodeId = book.roots()[0];
    for _ in 0..20 {
        book.add_node(Some(chapter), 0, NodeKind::Scene, "").unwrap();
    }
    book.add_asset("map", "image/png", [].into());
    set_version(&mut book, 0);
    drop(BookFile::create(&path, &mut book, password.map(Key::new), false).unwrap());

    let temp = dir.path().join(".Kitabım.loom.saving");
    let mut last = 0;
    let mut leftovers = 0;
    for kill in 0..KILLS {
        let mut command = Command::new(env::current_exe().unwrap());
        command.args(["--exact", "child", "--nocapture"]).env("LOOM_CRASH_BOOK", &path);
        if let Some(password) = password {
            command.env("LOOM_CRASH_PASSWORD", password);
        }
        let mut child = command.stdout(Stdio::piped()).spawn().unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        let mut said = String::new();
        while !said.contains("saved") {
            assert!(output.read_line(&mut said).unwrap() > 0, "the child stopped: {said}");
        }
        let mut random = [0; 2];
        getrandom::fill(&mut random).unwrap();
        thread::sleep(Duration::from_micros(u64::from(u16::from_le_bytes(random)) / 2));
        // Writing is short compared to preparing it: every second kill waits for it.
        let writing = Instant::now();
        while kill % 2 == 1 && !temp.exists() && writing.elapsed() < Duration::from_secs(5) {}
        child.kill().unwrap();
        child.wait().unwrap();
        output.read_to_string(&mut said).unwrap();
        let confirmed = said.lines().filter_map(|l| l.strip_prefix("saved ")?.parse().ok()).max();

        let count = || std::fs::read_dir(dir.path()).unwrap().count();
        leftovers += count() - 1;
        let (file, book) = BookFile::open(&path, password).unwrap();
        let found = version(&book);
        assert!(Some(found) >= confirmed && found > last, "kill {kill}: {found} after {confirmed:?}");
        assert_eq!(count(), 1, "a temporary file stayed after kill {kill}");
        last = found;
        drop(file);
    }
    assert!(leftovers > 0, "no kill hit an unfinished file");
    println!("{last} versions saved, {leftovers} of {KILLS} kills hit an unfinished file");
}

#[test]
fn a_plain_book_survives_being_killed() {
    survives(None);
}

#[test]
fn an_encrypted_book_survives_being_killed() {
    survives(Some(PASSWORD));
}
