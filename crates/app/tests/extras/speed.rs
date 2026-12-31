//! Writing in a long book with footnotes, tables and the marks of an editor.

use super::*;

/// 150,000 words with 300 footnotes, 50 tables and so many changes.
fn long(changes: usize) -> Book {
    let mut b = Book::new("Uzun", "", Language::Turkish);
    let volume = b.first();
    let line =
        "Suna limana indi ve kalan tekneleri saydı, sonra defterini açıp fenerin söndüğü geceyi yazdı. ";
    let (mut notes, mut tables, mut marks) = (0, 0, 0);
    for c in 0..30 {
        let chapter = b.add_node(volume, usize::MAX, NodeKind::Chapter, &format!("Bölüm {c}")).unwrap();
        for s in 0..10 {
            let id = b.add_node(chapter, usize::MAX, NodeKind::Scene, &format!("Sahne {s}")).unwrap();
            let mut paras: Vec<Para> = (0..7).map(|i| Para::plain(line.repeat(5 + i % 2))).collect();
            if notes < 300 {
                paras[1].push_note(Arc::new("Mektuplarda böyle yazıyor.".into()), Format::default());
                notes += 1;
            }
            if tables < 50 && s % 6 == 0 {
                paras.push(table(&["Tekne|Sahibi|Gün", "Yakamoz|Halil|Salı", "Seher|Kimse|Cuma"], "Defter"));
                tables += 1;
            }
            let at = TextRef::Scene(id);
            b.node_mut(id).text = paras.into();
            for i in 0..changes.div_ceil(300).min(changes - marks.min(changes)) {
                let id = b.new_id();
                let change = [Edit::Inserted, Edit::Deleted(" hemen".into())][i % 2].clone();
                let from = Some(Remark { author: "Deniz".into(), change: Some(change) });
                b.comments
                    .insert(id, Comment { from, created: "2027-01-31T18:20".into(), ..Comment::default() });
                let from = p(i % 7, 5 + 20 * i);
                let t = b.text_mut(at).unwrap();
                let range = t.word_at(t.clamp(from));
                t.format(range, |f| f.comment = Some(id));
                marks += 1;
            }
        }
    }
    b
}

/// Milliseconds per frame while she types in the whole book: half of them and 99 of 100.
fn typing(book: Book, comments: bool) -> (f32, f32) {
    let scene = book.scenes()[151];
    let mut h = open(book);
    h.state_mut().as_mut().unwrap().session.as_mut().unwrap().nav.node = Some(scene);
    h.run_steps(5);
    click(&mut h, "Whole book");
    if comments {
        click(&mut h, "Comments");
    }
    let note = TextRef::Inner(scene, Inner { para: 1, part: Part::Note(0) });
    let mut times = vec![];
    for at in [TextRef::Scene(scene), note] {
        view(&mut h).editor.select(at, p(0, 3)..p(0, 3));
        h.run_steps(30);
        for _ in 0..150 {
            h.event(Event::Text("ş".into()));
            let start = Instant::now();
            h.step();
            times.push(start.elapsed().as_secs_f32() * 1000.0);
        }
    }
    times.sort_by(f32::total_cmp);
    (times[times.len() / 2], times[times.len() * 99 / 100])
}

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_of_a_book_with_footnotes_and_tables() {
    let words = |b: &Book| b.scenes().iter().map(|s| b.node(*s).text.word_count()).sum::<usize>();
    let book = long(0);
    assert!(words(&book) > 150_000, "{}", words(&book));
    let (half, most) = typing(book, false);
    println!("footnotes and tables: half {half:.2} ms, 99 % {most:.2} ms");
    assert!(half < 4.0, "{half} ms");
}

#[test]
#[ignore = "timing: tools/test.py --speed"]
fn speed_with_many_changes() {
    let book = long(1500);
    assert_eq!(book.comments.len(), 1500);
    let (half, most) = typing(book.clone(), true);
    println!("1,500 changes: half {half:.2} ms, 99 % {most:.2} ms");
    assert!(half < 4.0, "{half} ms");
    let mut h = open(book);
    let start = Instant::now();
    let found = storyloom::editor::remarks::from_editors(&session(&h).book);
    assert_eq!(found.len(), 1500);
    let mut b = session(&h).book.clone();
    storyloom::editor::remarks::keep_all(&mut b, &found);
    let took = start.elapsed().as_secs_f32() * 1000.0;
    println!("finding and keeping all: {took:.1} ms");
    assert!(took < 100.0 && b.comments.is_empty(), "{took} ms");
    h.run_steps(1);
}
