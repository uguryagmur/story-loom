use super::*;
use crate::Language::Turkish;

/// A book that is full of secrets, and its two scenes.
fn book() -> (Book, NodeId, NodeId) {
    let mut b = Book::new("Deniz Feneri", "Ayşe", Turkish);
    b.uid = "author-book".into();
    let v = b.first();
    let chapter = b.add_node(v, 0, NodeKind::Chapter, "Gece").unwrap();
    let one = b.add_node(chapter, 0, NodeKind::Scene, "SECRET working title").unwrap();
    let two = b.add_node(chapter, 1, NodeKind::Scene, "SECRET two").unwrap();
    let out = b.add_node(chapter, 2, NodeKind::Scene, "SECRET left out").unwrap();
    b.node_mut(one).text = Text::from("Gece karanlıktı.\nDeniz sessizdi.\nRüzgâr yoktu.");
    b.node_mut(two).text = Text::from("Sabah oldu.");
    b.node_mut(out).text = Text::from("SECRET ending");
    b.node_mut(out).exclude = true;
    b.node_mut(one).synopsis = "SECRET synopsis".into();
    b.node_mut(one).notes = Text::from("SECRET notes");
    b.node_mut(one).when = "SECRET day".into();
    let sheet = b.add_sheet(SheetKind::Character, "SECRET person");
    b.node_mut(one).characters.insert(sheet);
    let comment = CommentId(b.new_id());
    b.comments.insert(comment, Comment { text: "SECRET comment".into(), ..Comment::default() });
    b.node_mut(one).text.format(Pos::new(0, 0)..Pos::new(0, 4), |f| f.comment = Some(comment));
    b.volume_mut(v).info.contact = "SECRET address".into();
    b.volume_mut(v).matter.about_author = Text::from("SECRET life");
    b.title = "SECRET series".into();
    b.dictionary.insert("SECRET".into());
    (b, one, two)
}
fn edit(b: &mut Book, scene: NodeId, old: &str, new: &str) {
    let text = b.node(scene).text.clone();
    let (para, byte) = text
        .paras()
        .iter()
        .enumerate()
        .find_map(|(i, p)| Some((i, p.text.find(old)?)))
        .expect("the words are there");
    let mut changed = text.clone();
    let cursor =
        changed.insert(Pos::new(para, byte)..Pos::new(para, byte + old.len()), new, Format::default());
    b.node_mut(scene).text = text.track(&changed, cursor, false).0;
}

#[test]
fn the_copy_has_the_story_and_no_secrets() {
    let (b, one, _) = book();
    let copy = b.for_editor(b.first(), " Deniz ", false);
    copy.check();
    let json = serde_json::to_string(&copy).unwrap();
    assert!(!json.contains("SECRET"), "{json}");
    assert_eq!(copy.node(one).text.plain(), b.node(one).text.plain());
    assert!(copy.node(one).text.comments().is_empty());
    assert_eq!(
        (copy.volume(copy.first()).info.title.as_str(), copy.scenes().len()),
        ("Deniz Feneri", b.scenes().len() - 1)
    );
}

#[test]
fn changes_come_back_and_keep_the_comments_of_the_author() {
    let (mut b, one, two) = book();
    let before = b.clone();
    let mut copy = b.for_editor(b.first(), "Deniz", false);
    edit(&mut copy, one, "karanlıktı", "zifiri karanlıktı");
    edit(&mut copy, one, "sessizdi.\n".trim_end(), "suskundu.\nVe derin.");
    // Meanwhile the author has gone on.
    let end = b.node(one).text.end();
    b.node_mut(one).text.insert(end..end, "\nYeni.", Format::default());
    let brought = b.bring_in(&copy, "2027-01-31T18:20").unwrap();
    assert_eq!((brought.scenes, brought.comments, brought.lost.len()), (1, 0, 0));
    assert_eq!(b.tracked_changes().len(), brought.changes);
    assert_eq!(b.node(one).text.comments(), before.node(one).text.comments());
    b.check();
    let mut rejected = b.clone();
    rejected.settle_changes(false);
    assert_eq!(rejected.node(one).text.plain(), "Gece karanlıktı.\nDeniz sessizdi.\nRüzgâr yoktu.\nYeni.");
    assert_eq!(rejected.node(two), before.node(two));
    b.settle_changes(true);
    assert_eq!(
        b.node(one).text.plain(),
        "Gece zifiri karanlıktı.\nDeniz suskundu.\nVe derin.\nRüzgâr yoktu.\nYeni."
    );
}

#[test]
fn what_both_have_changed_becomes_a_comment() {
    let (mut b, one, _) = book();
    let mut copy = b.for_editor(b.first(), "Deniz", false);
    edit(&mut copy, one, "sessizdi", "suskundu");
    edit(&mut b, one, "sessizdi", "durgundu");
    b.settle_changes(true);
    let brought = b.bring_in(&copy, "").unwrap();
    assert_eq!((brought.changes, brought.comments), (0, 1));
    assert!(b.node(one).text.plain().contains("Deniz durgundu."));
    assert!(b.comments.values().any(|c| c.text == "Deniz suskundu." && c.from.is_some()));
    // The same copy again says nothing twice.
    assert_eq!(b.bring_in(&copy, "").unwrap().comments, 0);
}

#[test]
fn a_copy_can_come_again_but_another_has_to_wait() {
    let (mut b, one, _) = book();
    let mut copy = b.for_editor(b.first(), "Deniz", false);
    edit(&mut copy, one, "yoktu", "dinmişti");
    b.bring_in(&copy, "").unwrap();
    edit(&mut copy, one, "sessizdi", "suskundu");
    assert_eq!(b.bring_in(&copy, "").unwrap().changes, 2);
    let other = b.for_editor(b.first(), "Can", false);
    assert!(!other.node(one).text.has_changes());
    assert_eq!(b.bring_in(&other, ""), Err(NotBrought::Waiting("Deniz".into())));
    b.settle_changes(true);
    assert!(b.bring_in(&other, "").is_ok());
    let (mut stranger, ..) = book();
    stranger.uid = "another".into();
    assert_eq!(stranger.bring_in(&copy, ""), Err(NotBrought::OtherBook));
    assert_eq!(stranger.clone().bring_in(&b, ""), Err(NotBrought::NoCopy));
}

#[test]
fn accepted_changes_do_not_come_twice_and_lost_scenes_are_told() {
    let (mut b, one, two) = book();
    let mut copy = b.for_editor(b.first(), "Deniz", false);
    edit(&mut copy, one, "yoktu", "dinmişti");
    b.bring_in(&copy, "").unwrap();
    b.settle_changes(true);
    assert_eq!(b.bring_in(&copy, "").unwrap(), Brought::default());
    edit(&mut copy, two, "Sabah", "Öğle");
    b.trash_node(two);
    assert_eq!(b.bring_in(&copy, "").unwrap().lost, ["Öğle oldu."]);
}

/// A scene with these paragraphs, and the copy of it.
fn scene(paras: Vec<Para>) -> (Book, Book, NodeId) {
    let (mut b, one, _) = book();
    b.node_mut(one).text = paras.into();
    let copy = b.for_editor(b.first(), "Deniz", false);
    (b, copy, one)
}
fn plain(words: &str) -> Vec<Para> {
    words.split('|').map(Para::plain).collect()
}
fn picture(caption: &str) -> Para {
    Para::of(ParaKind::Image(AssetId(7)), caption)
}
/// The editor makes the text this one.
fn becomes(copy: &mut Book, scene: NodeId, paras: Vec<Para>) {
    let text = copy.node(scene).text.clone();
    let new: Text = paras.into();
    copy.node_mut(scene).text = text.track(&new, new.end(), false).0;
}
fn remark(b: &mut Book, scene: NodeId, range: Range<Pos>, words: &str) -> CommentId {
    let id = CommentId(b.new_id());
    b.comments.insert(id, Comment { text: words.into(), ..Comment::default() });
    b.node_mut(scene).text.format(range, |f| f.comment = Some(id));
    id
}
/// Rejecting everything must give the author's text, with each of its marks.
fn rejected_is(b: &Book, scene: NodeId, own: &Text) {
    b.check();
    assert_eq!(&b.node(scene).text.settled(false), own);
}

#[test]
fn a_changed_caption_keeps_its_picture() {
    let (mut b, mut copy, one) = scene(vec![Para::plain("a"), picture("The old house")]);
    let own = b.node(one).text.clone();
    becomes(&mut copy, one, vec![Para::plain("a"), picture("The new house")]);
    assert_eq!(b.bring_in(&copy, "").unwrap(), Brought { scenes: 1, changes: 1, ..Brought::default() });
    rejected_is(&b, one, &own);
    b.settle_changes(true);
    assert_eq!(b.node(one).text, vec![Para::plain("a"), picture("The new house")].into());
}

#[test]
fn a_new_paragraph_before_a_picture_or_a_heading_comes_as_what_it_is() {
    for next in [picture("cap"), Para::of(ParaKind::Heading(1), "Title"), Para::of(ParaKind::SceneBreak, "")]
    {
        let (mut b, mut copy, one) = scene(vec![Para::plain("a"), next.clone()]);
        let own = b.node(one).text.clone();
        let wanted = vec![Para::plain("a"), Para::plain("new"), next];
        becomes(&mut copy, one, wanted.clone());
        let brought = b.bring_in(&copy, "").unwrap();
        assert_eq!((brought.changes, brought.comments), (1, 0));
        rejected_is(&b, one, &own);
        b.settle_changes(true);
        assert_eq!(b.node(one).text, wanted.into());
    }
}

#[test]
fn two_changes_at_one_paragraph_are_one_comment_beside_that_of_the_author() {
    let (mut b, mut copy, one) = scene(plain("The sea was calm.|The wind was cold."));
    edit(&mut copy, one, "calm", "still");
    edit(&mut copy, one, "cold", "icy");
    b.node_mut(one).text = Text::from("All of it is new now, every word.");
    let mine = remark(&mut b, one, Pos::new(0, 0)..Pos::new(0, 10), "mine");
    let brought = b.bring_in(&copy, "").unwrap();
    assert_eq!((brought.changes, brought.comments, brought.lost.len()), (0, 2, 0));
    let comments = b.node(one).text.comments();
    assert!(comments.contains(&mine) && comments.len() == 2);
    let theirs = b.comments.values().find(|c| c.from.is_some()).unwrap();
    assert_eq!(theirs.text, "The sea was still.\n\nThe wind was icy.");
    assert_eq!(b.bring_in(&copy, "").unwrap(), Brought::default());
    // Where no words are free, she is told.
    let (mut b, mut copy, one) = scene(plain("The sea was calm."));
    edit(&mut copy, one, "calm", "still");
    b.node_mut(one).text = Text::from("Other.");
    remark(&mut b, one, Pos::new(0, 0)..Pos::new(0, 6), "mine");
    assert_eq!(b.bring_in(&copy, "").unwrap().lost, ["The sea was still."]);
}

#[test]
fn a_deletion_is_never_dropped_in_silence() {
    // She has touched the paragraph that the editor took out.
    let (mut b, mut copy, one) = scene(plain("one|The second one.|three"));
    becomes(&mut copy, one, plain("one|three"));
    edit(&mut b, one, "second", "2nd");
    b.settle_changes(true);
    let brought = b.bring_in(&copy, "").unwrap();
    assert_eq!((brought.changes, brought.comments), (0, 1));
    assert!(b.comments.values().any(|c| c.text == "The second one.\nthree → three"));
    // What is left of it stands elsewhere, too.
    let (mut b, mut copy, one) = scene(plain("Yes. No.|Yes.|end"));
    edit(&mut copy, one, " No.", "");
    edit(&mut b, one, "No.", "No!");
    b.settle_changes(true);
    assert_eq!(b.bring_in(&copy, "").unwrap().comments, 1);
    // One of two that are the same.
    let (mut b, mut copy, one) = scene(plain("a|same|same|b"));
    becomes(&mut copy, one, plain("a|same|b"));
    assert_eq!(b.bring_in(&copy, "").unwrap().changes, 1);
    b.settle_changes(true);
    assert_eq!(b.node(one).text.plain(), "a\nsame\nb");
    assert_eq!(b.bring_in(&copy, "").unwrap(), Brought::default());
}

#[test]
fn a_deletion_of_what_she_has_rewritten_is_told() {
    let long = "他走了很久很久才回到家里".repeat(12);
    for (old, new) in [("He left.", "Gone, at last, was Tom."), (&*long, &*format!("{long}。天黑了"))] {
        let (mut b, mut copy, one) = scene(plain(&format!("one|{old}|three")));
        becomes(&mut copy, one, plain("one|three"));
        b.node_mut(one).text = plain(&format!("one|{new}|three")).into();
        assert_eq!(b.bring_in(&copy, "").unwrap().comments, 1, "{new}");
    }
}

#[test]
fn a_comment_always_says_what_was_changed() {
    let (mut b, mut copy, one) = scene(plain("The old one.|end"));
    becomes(&mut copy, one, plain("|end"));
    edit(&mut b, one, "old", "new");
    b.settle_changes(true);
    b.bring_in(&copy, "").unwrap();
    assert!(b.comments.values().any(|c| c.text == "The old one. → –"));
    let paras = |s: &str| vec![Para::of(ParaKind::SceneBreak, ""), Para::plain(s), Para::plain("end")];
    let (mut b, mut copy, one) = scene(paras("d e"));
    becomes(&mut copy, one, plain("d e|end"));
    b.node_mut(one).text = plain("x y z|end").into();
    b.bring_in(&copy, "").unwrap();
    assert!(b.comments.values().any(|c| c.text == "***\nd e → d e"), "{:?}", b.comments);
}

#[test]
fn the_same_words_at_another_place_are_a_new_comment() {
    let (mut b, mut copy, one) = scene(plain("The first long one|middle|Another thing here"));
    let first = copy.clone();
    b.node_mut(one).text = plain("The first long ones|middle|Another thing there").into();
    becomes(&mut copy, one, plain("Yes.|middle|Another thing here"));
    assert_eq!(b.bring_in(&copy, "").unwrap().comments, 1);
    let mut copy = first;
    becomes(&mut copy, one, plain("The first long one|middle|Yes."));
    assert_eq!(b.bring_in(&copy, "").unwrap().comments, 1);
    assert_eq!(b.bring_in(&copy, "").unwrap(), Brought::default());
}

#[test]
#[ignore = "a timing test"]
fn speed_of_a_scene_that_both_have_rewritten() {
    let text = |end: &str| -> Vec<Para> {
        (0..600).map(|i| Para::plain(format!("Paragraph number {i} tells what happened then{end}"))).collect()
    };
    let (mut b, mut copy, one) = scene(text("."));
    let mut new = copy.node(one).text.clone();
    for i in (0..600).step_by(2) {
        let p = Text::from(vec![new.para(i).clone()]);
        let t =
            p.track(&Text::from(format!("Paragraph number {i} says it.").as_str()), Pos::new(0, 0), false).0;
        *new.para_mut(i) = t.para(0).clone();
    }
    copy.node_mut(one).text = new;
    b.node_mut(one).text = text(", at last.").into();
    let start = std::time::Instant::now();
    let brought = b.bring_in(&copy, "").unwrap();
    let time = start.elapsed();
    println!("600 paragraphs: {time:?}");
    assert_eq!(brought.comments, 300);
    assert!(cfg!(debug_assertions) || time.as_millis() < 100, "{time:?}");
}

#[test]
fn what_was_accepted_stays_and_the_rest_still_waits() {
    let (mut b, mut copy, one) = scene(plain("one|The old house was very big.|two"));
    edit(&mut copy, one, "old", "new");
    edit(&mut copy, one, "big", "small");
    let text = copy.node(one).text.clone();
    let mut new = text.clone();
    new.insert(Pos::new(0, 3)..Pos::new(0, 3), "\ninserted", Format::default());
    copy.node_mut(one).text = text.track(&new, Pos::new(1, 8), false).0;
    assert_eq!(b.bring_in(&copy, "").unwrap().changes, 3);
    for _ in 0..2 {
        let (at, change) = b.tracked_changes().remove(0);
        b.settle_change(at, Some(&change.range), true);
    }
    let own = b.node(one).text.settled(false);
    assert_eq!(own.plain(), "one\ninserted\nThe new house was very big.\ntwo");
    let brought = b.bring_in(&copy, "").unwrap();
    assert_eq!((brought.changes, brought.comments), (1, 0));
    rejected_is(&b, one, &own);
    b.settle_changes(true);
    assert_eq!(b.node(one).text.plain(), "one\ninserted\nThe new house was very small.\ntwo");
}

#[test]
fn comments_in_footnotes_and_tables_stay() {
    let mut words = Para::plain("Sea");
    words.push_note(Arc::new("An old word".into()), Format::default());
    let mut table = Table::new(1, 2);
    table.rows[0] = vec!["An old cell".into(), "Other".into()];
    let (mut b, mut copy, one) = scene(vec![words, Para::table(table, "cap"), Para::plain("end")]);
    let inners: Vec<Inner> = b.node(one).text.inners().map(|(at, _)| at).collect();
    let id = CommentId(b.new_id());
    b.comments.insert(id, Comment::default());
    for at in &inners {
        let text = b.node_mut(one).text.inner_mut(*at).unwrap();
        text.format(Pos::new(0, 0)..Pos::new(0, 2), |f| f.comment = Some(id));
    }
    let own = b.node(one).text.clone();
    for at in &inners[..2] {
        let text = copy.node_mut(one).text.inner_mut(*at).unwrap();
        let mut new = text.clone();
        let cursor = new.insert(Pos::new(0, 3)..Pos::new(0, 6), "new", Format::default());
        *text = text.track(&new, cursor, false).0;
    }
    assert_eq!(b.bring_in(&copy, "").unwrap().changes, 2);
    rejected_is(&b, one, &own);
    b.settle_changes(true);
    assert_eq!(b.node(one).text.inner(inners[1]).unwrap().plain(), "An new cell");
    assert!(b.node(one).text.inner(inners[1]).unwrap().comments().contains(&id));
}

#[test]
fn a_copy_that_was_tampered_with_breaks_nothing() {
    let mut words = Para::plain("A longer paragraph here");
    words.push_note(Arc::new("note".into()), Format::default());
    let (b, copy, one) = scene(vec![words, picture("cap"), Para::plain("end")]);
    let own = b.node(one).text.clone();
    for change in [Tracked::Added, Tracked::Removed] {
        for i in 0..3 {
            let mut copy = copy.clone();
            copy.node_mut(one).text.para_mut(i).change = Some(change);
            let mut b = b.clone();
            b.bring_in(&copy, "").unwrap();
            let words: String = b.node(one).text.settled(false).readable().join("|");
            assert_eq!(words, own.readable().join("|"));
            assert_eq!(b.node(one).text.settled(false).paras().len(), 3);
        }
    }
}

mod random {
    use super::*;
    use proptest::prelude::*;

    fn paras() -> impl Strategy<Value = Vec<Para>> {
        let para = prop_oneof![
            4 => "[abc ]{0,6}".prop_map(Para::plain),
            1 => "[ab]{0,2}".prop_map(|s| picture(&s)),
            1 => Just(Para::of(ParaKind::SceneBreak, "")),
            1 => "[ab]{1,3}".prop_map(|s| Para::of(ParaKind::Heading(1), s)),
        ];
        prop::collection::vec(para, 1..7)
    }
    /// "Body a[-b-]" for each paragraph, with ¶ for a marked end.
    fn show(t: &Text) -> String {
        let sign = |change, s: &str| match change {
            None => s.to_string(),
            Some(Tracked::Added) => format!("[+{s}+]"),
            Some(Tracked::Removed) => format!("[-{s}-]"),
        };
        let para = |p: &Arc<Para>| {
            let words: String = p.segments().into_iter().map(|(r, f)| sign(f.change, &p.text[r])).collect();
            format!("{:?} {words}{}", p.kind, p.change.map_or(String::new(), |c| sign(Some(c), "¶")))
        };
        t.paras().iter().map(para).collect::<Vec<_>>().join(" | ")
    }
    /// Edits words, paragraphs and breaks, as an editor can.
    fn edited(text: &Text, edits: &[(usize, usize, String)], tracks: bool) -> Text {
        let mut text = text.clone();
        for (from, len, s) in edits {
            let mut a = text.start();
            (0..*from).for_each(|_| a = text.next(a));
            let mut b = a;
            (0..*len).for_each(|_| b = text.next(b));
            let mut new = text.clone();
            let cursor = if a.para == b.para && text.para(a.para).kind == ParaKind::Image(AssetId(7)) {
                // In a caption, where Enter does nothing.
                let s = s.replace('\n', "");
                let p = new.para_mut(a.para);
                let old = std::mem::replace(p, p.like());
                p.push_from(&old, 0..a.byte);
                p.push(&s, Format::default());
                p.push_from(&old, b.byte..old.text.len());
                Pos::new(a.para, a.byte + s.len())
            } else {
                new.insert(a..b, s, Format::default())
            };
            text = if tracks { text.track(&new, cursor, false).0 } else { new };
        }
        text
    }

    proptest! {
        /// Whatever both have done, in whatever order she decides: her text is never touched, and
        /// nothing that she has accepted comes again.
        #[test]
        fn nothing_of_the_author_is_lost(
            start in paras(),
            hers in prop::collection::vec((0_usize..25, 0_usize..4, "[xy\n]{0,2}"), 1..6),
            mine in prop::collection::vec((0_usize..25, 0_usize..4, "[zw\n]{0,2}"), 0..3),
            takes in prop::collection::vec(any::<bool>(), 8),
        ) {
            let (mut b, mut copy, one) = scene(start);
            // Same as in the program: what the copy shows is where its edits begin.
            let text = edited(&copy.node(one).text, &hers, true);
            prop_assert_eq!(&text.settled(false), &copy.node(one).text, "{}", show(&text));
            copy.node_mut(one).text = text;
            let own = edited(&b.node(one).text, &mine, false);
            b.node_mut(one).text = own.clone();
            let brought = b.bring_in(&copy, "").unwrap();
            let bare = |t: &Text| bare_text(t);
            prop_assert_eq!(bare(&b.node(one).text.settled(false)), bare(&own), "{}\n into {}", show(&copy.node(one).text), show(&b.node(one).text));
            if mine.is_empty() {
                prop_assert_eq!((brought.comments, brought.lost.len()), (0, 0), "{}", show(&copy.node(one).text));
                let wanted = copy.node(one).text.settled(true);
                prop_assert_eq!(b.node(one).text.settled(true).readable(), wanted.readable(), "{}", show(&copy.node(one).text));
                // She accepts some of them, and the copy comes again.
                for take in takes {
                    if let Some((at, change)) = b.tracked_changes().into_iter().next_back().filter(|_| take) {
                        b.settle_change(at, Some(&change.range), true);
                    }
                }
                let now = b.node(one).text.settled(false);
                b.bring_in(&copy, "").unwrap();
                prop_assert_eq!(bare(&b.node(one).text.settled(false)), bare(&now));
            }
        }
    }
}
