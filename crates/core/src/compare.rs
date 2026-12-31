//! What changed between two versions of a scene.

use crate::{Text, lang::words::is_unspaced};
use similar::{Algorithm, DiffTag, capture_diff_slices};
use std::hash::{DefaultHasher, Hash, Hasher};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Same,
    Added,
    Removed,
}
use Change::{Added, Removed, Same};

/// One paragraph of the comparison, as stretches of equal change. Never empty: an empty
/// paragraph is one stretch without text.
pub type Line = Vec<(Change, String)>;

/// Paragraphs that share at least this part of their words are versions of each other.
const ALIKE: f32 = 0.5;
/// Longer stretches of changed paragraphs are paired in halves (old × new paragraphs).
const MOST_PAIRS: usize = 250_000;

/// Word-by-word comparison, paragraph by paragraph; character by character in Chinese and Japanese.
pub fn compare(old: &Text, new: &Text) -> Vec<Line> {
    let (old, new) = (old.readable(), new.readable());
    let (old, new): (Vec<_>, Vec<_>) =
        (old.iter().map(String::as_str).collect(), new.iter().map(String::as_str).collect());
    let mut out = vec![];
    for op in capture_diff_slices(Algorithm::Myers, &old, &new) {
        if op.tag() == DiffTag::Equal {
            out.extend(old[op.old_range()].iter().map(|p| vec![(Same, p.to_string())]));
        } else {
            pair(&old[op.old_range()], &new[op.new_range()], &mut out);
        }
    }
    out
}

/// Compares each old paragraph with the new one it became, keeping the order of both.
fn pair(old: &[&str], new: &[&str], out: &mut Vec<Line>) {
    if old.len() * new.len() > MOST_PAIRS {
        let ((o1, o2), (n1, n2)) = (old.split_at(old.len() / 2), new.split_at(new.len() / 2));
        pair(o1, n1, out);
        pair(o2, n2, out);
        return;
    }
    let old_words: Vec<_> = old.iter().map(|p| word_hashes(p)).collect();
    let new_words: Vec<_> = new.iter().map(|p| word_hashes(p)).collect();
    // `best[at(i, j)]`: how much can be paired from old paragraph i and new paragraph j on.
    let at = |i: usize, j: usize| i * (new.len() + 1) + j;
    let mut best = vec![0.0_f32; at(old.len(), new.len()) + 1];
    let paired = |best: &[f32], i: usize, j: usize| {
        let alike = likeness(&old_words[i], &new_words[j]);
        (alike >= ALIKE).then(|| alike + best[at(i + 1, j + 1)])
    };
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            let apart = best[at(i + 1, j)].max(best[at(i, j + 1)]);
            best[at(i, j)] = paired(&best, i, j).map_or(apart, |p| p.max(apart));
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        let here = best[at(i, j)];
        if i < old.len() && j < new.len() && paired(&best, i, j) == Some(here) {
            out.push(words(old[i], new[j]));
            (i, j) = (i + 1, j + 1);
        } else if i < old.len() && (j == new.len() || here == best[at(i + 1, j)]) {
            out.push(vec![(Removed, old[i].into())]);
            i += 1;
        } else {
            out.push(vec![(Added, new[j].into())]);
            j += 1;
        }
    }
}

fn word_hashes(p: &str) -> Vec<u64> {
    let hash = |w: &dyn Fn(&mut DefaultHasher)| {
        let mut h = DefaultHasher::new();
        w(&mut h);
        h.finish()
    };
    let mut out: Vec<u64> = vec![];
    let mut before = None;
    for word in p.unicode_words() {
        out.push(hash(&|h| word.hash(h)));
        // All Chinese paragraphs share many characters, but only versions of one also share pairs.
        let single = is_unspaced(word).then_some(word);
        if let (Some(a), Some(b)) = (before, single) {
            out.push(hash(&|h| (a, b).hash(h)));
        }
        before = single;
    }
    out.sort_unstable();
    out
}

/// Part of the words that two paragraphs have in common, 0 to 1.
fn likeness(a: &[u64], b: &[u64]) -> f32 {
    let share = |common: usize| 2.0 * common as f32 / (a.len() + b.len()).max(1) as f32;
    if share(a.len().min(b.len())) < ALIKE {
        return 0.0;
    }
    let (mut i, mut j, mut common) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        let order = a[i].cmp(&b[j]);
        common += usize::from(order.is_eq());
        i += usize::from(order.is_le());
        j += usize::from(order.is_ge());
    }
    share(common)
}

fn words(old: &str, new: &str) -> Line {
    let old: Vec<&str> = old.split_word_bounds().collect();
    let new: Vec<&str> = new.split_word_bounds().collect();
    let ops = capture_diff_slices(Algorithm::Myers, &old, &new);
    // A single character that stayed by chance between two changed ones only makes them hard to read.
    let by_chance = |i: usize| {
        let word = &old[ops[i].old_range()];
        ops[i].tag() == DiffTag::Equal
            && (0 < i && i + 1 < ops.len())
            && matches!(word, [w] if is_unspaced(w) && w.chars().nth(1).is_none())
    };
    let mut out = Line::new();
    let mut push = |change, words: &[&str]| match out.last_mut() {
        _ if words.is_empty() => {}
        Some((last, s)) if *last == change => s.extend(words.iter().copied()),
        _ => out.push((change, words.concat())),
    };
    let mut i = 0;
    while i < ops.len() {
        if ops[i].tag() == DiffTag::Equal {
            push(Same, &old[ops[i].old_range()]);
        } else {
            let first = &ops[i];
            while i + 2 < ops.len() && by_chance(i + 1) {
                i += 2;
            }
            push(Removed, &old[first.old_range().start..ops[i].old_range().end]);
            push(Added, &new[first.new_range().start..ops[i].new_range().end]);
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Format, Para, Table};
    use proptest::prelude::*;
    use std::{
        sync::Arc,
        time::{Duration, Instant},
    };

    fn diff(old: &str, new: &str) -> Vec<Line> {
        compare(&old.into(), &new.into())
    }
    /// The version that has the stretches marked `side`, one line per paragraph.
    fn version(lines: &[Line], side: Change) -> String {
        let has = |c: Change| c == Same || c == side;
        let part = |l: &Line| l.iter().filter(|s| has(s.0)).map(|s| s.1.as_str()).collect::<String>();
        let of_side = lines.iter().filter(|l| l.iter().any(|s| has(s.0)));
        of_side.map(part).collect::<Vec<_>>().join("\n")
    }
    fn part(change: Change, s: &str) -> (Change, String) {
        (change, s.into())
    }

    #[test]
    fn one_changed_word_is_one_changed_word() {
        assert_eq!(
            diff(
                "Gece çöktü.\nŞule kıyıda, tek başına bekledi.",
                "Gece çöktü.\nŞule köyde, tek başına bekledi."
            ),
            [
                vec![part(Same, "Gece çöktü.")],
                vec![
                    part(Same, "Şule "),
                    part(Removed, "kıyıda"),
                    part(Added, "köyde"),
                    part(Same, ", tek başına bekledi.")
                ],
            ]
        );
    }

    #[test]
    fn without_spaces_characters_are_compared() {
        assert_eq!(
            diff("他昨天去了北京，很高兴。", "他昨天去了上海，很高兴。"),
            [[
                part(Same, "他昨天去了"),
                part(Removed, "北京"),
                part(Added, "上海"),
                part(Same, "，很高兴。")
            ]]
        );
        // The one character that both have in the middle stays with its neighbours.
        assert_eq!(
            diff("今日は東の京へ行った。", "今日は西の都へ行った。"),
            [[
                part(Same, "今日は"),
                part(Removed, "東の京"),
                part(Added, "西の都"),
                part(Same, "へ行った。")
            ]]
        );
        // Other sentences share characters, but not their neighbourhood.
        assert_eq!(diff("他说他不知道我们去了哪里", "我们知道的事他都不说了").len(), 2);
    }

    #[test]
    fn footnotes_and_tables_show_their_changes() {
        let text = |note: &str, cell: &str| -> Text {
            let mut p = Para::plain("The sea");
            p.push_note(Arc::new(note.into()), Format::default());
            let mut table = Table::new(1, 2);
            (table.rows[0][0], table.rows[0][1]) = ("Depth of the sea".into(), cell.into());
            vec![p, Para::table(table, "Numbers")].into()
        };
        assert_eq!(
            compare(&text("Black water", "20"), &text("Blue water", "30")),
            [
                vec![
                    part(Same, "The sea ["),
                    part(Removed, "Black"),
                    part(Added, "Blue"),
                    part(Same, " water]")
                ],
                vec![part(Same, "Numbers")],
                vec![part(Same, "Depth of the sea | "), part(Removed, "20"), part(Added, "30")],
            ]
        );
    }

    #[test]
    fn changed_paragraphs_find_their_partner() {
        let lines =
            diff("The sea was calm that night.\nHe left.", "A new start.\nThe sea was wild that night.");
        assert_eq!(lines[0], [part(Added, "A new start.")]);
        assert_eq!(lines[1].len(), 4);
        assert_eq!(lines[2], [part(Removed, "He left.")]);
    }

    #[test]
    fn empty_paragraphs_and_texts() {
        assert_eq!(diff("", ""), [vec![part(Same, "")]]);
        assert_eq!(diff("a", "a\n"), [vec![part(Same, "a")], vec![part(Added, "")]]);
        assert_eq!(version(&diff("", "bir\n\niki"), Added), "bir\n\niki");
        assert_eq!(version(&diff("", "bir\n\niki"), Removed), "");
    }

    #[test]
    fn long_texts_with_changes_everywhere() {
        let old: Vec<String> = (0..1200).map(|i| format!("satır {i} aynı kalan sözler")).collect();
        let new: Vec<String> = (0..1200).map(|i| format!("satır {i} aynı kalan şeyler")).collect();
        let lines = diff(&old.join("\n"), &new.join("\n"));
        assert_eq!(lines.len(), 1200);
        assert!(lines.iter().all(|l| l.len() == 3));

        // One huge paragraph of which every second word changed.
        let old: String = (0..40_000).map(|i| format!("o{i} aynı ")).collect();
        let new: String = (0..40_000).map(|i| format!("n{i} aynı ")).collect();
        let lines = diff(&old, &new);
        assert_eq!((version(&lines, Removed), version(&lines, Added)), (old, new));
    }

    #[test]
    #[ignore = "timing: tools/test.py --speed"]
    fn speed_of_comparing() {
        let text = |tag: &str, paras: usize, words: usize| -> Text {
            let para = |p| (0..words).map(|w| format!("{tag}{p}-{w} aynı ")).collect::<String>();
            (0..paras).map(para).collect::<Vec<_>>().join("\n").as_str().into()
        };
        for (paras, words) in [(1, 40_000), (2000, 20), (200, 20)] {
            let (old, new) = (text("o", paras, words), text("n", paras, words));
            let start = Instant::now();
            compare(&old, &new);
            let took = start.elapsed();
            println!("{paras} paragraphs of {} words: {took:?}", words * 2);
            assert!(took < Duration::from_secs(2));
        }
    }

    proptest! {
        #[test]
        fn both_versions_can_be_read_back(
            old in "([abış日本の]{1,2}|[ ,.’\n]|👩‍🚀){0,40}", new in "([abış日本の]{1,2}|[ ,.’\n]|👩‍🚀){0,40}",
            cut in 0usize..40, mixed: bool,
        ) {
            // Half of the time the new text continues like the old one, as real versions do.
            let tail: String = old.chars().skip(cut).collect();
            let new = if mixed { format!("{new}{tail}") } else { new };
            let lines = diff(&old, &new);
            prop_assert_eq!(version(&lines, Removed), old);
            prop_assert_eq!(version(&lines, Added), new);
            for l in &lines {
                prop_assert!(!l.is_empty());
                prop_assert!(l.len() == 1 || l.iter().all(|s| !s.1.is_empty()));
                prop_assert!(l.windows(2).all(|w| w[0].0 != w[1].0));
            }
        }
    }
}
