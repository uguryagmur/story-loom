use super::*;
use Language::*;
use proptest::prelude::*;

fn found<'a>(text: &'a str, words: &str, lang: Language) -> Vec<&'a str> {
    let search = Search::new(&Query { text: words.into(), ..Query::default() }, lang);
    search.all(text).into_iter().map(|m| &text[m]).collect()
}
fn whole(text: &str, word: &str, lang: Language) -> usize {
    Search::new(&Query { text: word.into(), whole_word: true, ..Query::default() }, lang).all(text).len()
}
fn exact(text: &str, words: &str, lang: Language) -> usize {
    Search::new(&Query { text: words.into(), match_case: true, ..Query::default() }, lang).all(text).len()
}

#[test]
fn quotation_marks_of_all_languages_are_equal() {
    for lang in Language::ALL {
        let q = lang.quotes();
        let text = format!("{}a {}b{}{}", q.open, q.inner_open, q.inner_close, q.close);
        // Dutch, Polish and others have inside what others have outside.
        let sign = |mark: &str| if mark.contains(['‘', '’', '‚', '『', '』']) { '\'' } else { '"' };
        let typed = [sign(q.open), 'a', ' ', sign(q.inner_open), 'b', sign(q.inner_close), sign(q.close)];
        assert_eq!(found(&text, &String::from_iter(typed), lang), [&text], "{lang:?}");
    }
}

#[test]
fn letters_with_two_spellings() {
    assert_eq!(found("Masse Maße MASSE", "masse", German), ["Masse", "Maße", "MASSE"]);
    assert_eq!(found("Masse Maße MASSE", "maße", German), ["Maße"]);
    assert_eq!(found("Maß", "mas", German), [""; 0]);
    assert_eq!(exact("Maße", "Masse", German), 0);
    assert_eq!(found("Μάιος ΜΑΙΟΣ μαϊος", "μαιοσ", Greek), ["Μάιος", "ΜΑΙΟΣ", "μαϊος"]);
    assert_eq!(found("καλή καλη", "καλή", Greek), ["καλή"]);
    assert_eq!(found("cœur Læticia", "coeur", French), ["cœur"]);
    assert_eq!(found("cœur Læticia", "LAETI", French), ["Læti"]);
}

#[test]
fn arabic_without_vowel_signs() {
    // The signs on the last letter belong to it.
    assert_eq!(found("كِتَابٌ وكتاب", "كتاب", Arabic), ["كِتَابٌ", "كتاب"]);
    assert_eq!(found("كتاب", "كِتَابٌ", Arabic), ["كتاب"]);
    assert_eq!(found("كتـــاب", "كتاب", Arabic), ["كتـــاب"]);
    assert_eq!(found("آدم أدم إدم ادم", "أدم", Arabic).len(), 4);
    assert_eq!(found("ليلى ليلي", "ليلي", Arabic).len(), 2);
    assert_eq!(exact("ليلى ليلي", "ليلي", Arabic), 1);
    assert_eq!(found("كتاب", "\u{64e}", Arabic), [""; 0]);
}

#[test]
fn kana_of_every_width() {
    let half: String = ('\u{ff61}'..='\u{ff9f}').collect();
    let full: String = half.chars().map(|c| FULL_WIDTH.chars().nth(c as usize - 0xff61).unwrap()).collect();
    assert_eq!(found(&half, &full, Japanese), [&half]);
    assert_eq!(found("ｶﾞﾗｽ ガラス", "ガラス", Japanese), ["ｶﾞﾗｽ", "ガラス"]);
    assert_eq!(found("ガラス", "ｶﾞﾗｽ", Japanese), ["ガラス"]);
    assert_eq!(found("ガラス ｶﾞﾗｽ か\u{3099}", "カ", Japanese), [""; 0]);
    assert_eq!(found("がらす", "ガラス", Japanese), [""; 0]);
    assert_eq!(found("ＡＢ１　２", "ab1 2", Japanese), ["ＡＢ１　２"]);
}

#[test]
fn hindi_letters_with_a_dot() {
    let (one, two) = ("\u{95c}", "\u{921}\u{93c}");
    assert_eq!(found(&format!("{one} {two}"), one, Hindi), [one, two]);
    assert_eq!(found(&format!("{one} {two}"), two, Hindi), [one, two]);
    assert_eq!(found(&format!("{one} {two} \u{921}"), "\u{921}", Hindi), ["\u{921}"]);
}

#[test]
fn endings_do_not_make_another_word() {
    for (lang, text, word, times) in [
        (Turkish, "Ankara’da Ankaralı", "ankara", 1),
        (EnglishUs, "Emma’s Emmas Emma'sit", "emma", 1),
        (German, "Andrea’s Andreas", "andrea", 1),
        (Dutch, "Emma’s Emmas", "emma", 1),
        (Polish, "Kennedy’ego", "kennedy", 1),
        (Finnish, "EU:n EU’n EUn", "eu", 2),
        (Swedish, "EU:s EUs", "eu", 1),
        (French, "l’homme hommes", "homme", 1),
        (Italian, "dell’arte arte", "arte", 2),
        (Portuguese, "d’água", "água", 1),
        (Ukrainian, "м’ята", "м", 0),
        (Spanish, "sol, soles", "sol", 1),
        (Arabic, "كِتَابٌ كتابه", "كتاب", 1),
        (Korean, "서울 서울에서", "서울", 1),
    ] {
        assert_eq!(whole(text, word, lang), times, "{lang:?}: {word} in {text}");
    }
}

#[test]
fn whole_words_mean_nothing_without_spaces() {
    assert_eq!(whole("東京タワーへ行く", "タワ", Japanese), 1);
    assert_eq!(whole("他说你好", "说你", Chinese), 1);
    // A Japanese name in an English book.
    assert_eq!(whole("the 東京 tower", "京", EnglishUs), 1);
}

proptest! {
    #[test]
    fn every_match_is_one_by_itself(
        text in "[aAsSßeœŒάαςσΣиёاأىَكガカｶﾞ\u{3099}ड\u{93c}\u{95c}\u{200d}Ａ「『«» \u{a0}'\u{fffc}京]{0,16}",
        wanted in "[aAsSßeœάαςσиёاأىَガカｶﾞड\u{93c}\u{95c}\u{200d}Ａ「『» \u{a0}'京]{1,3}",
        lang in 0..Language::ALL.len(), match_case: bool,
    ) {
        let search = |whole_word| Search::new(&Query { text: wanted.clone(), match_case, whole_word }, Language::ALL[lang]);
        let all = search(false).all(&text);
        prop_assert!(all.windows(2).all(|m| m[0].end <= m[1].start));
        let by_itself = |m: &Range<usize>| search(false).all(&text[m.clone()]).first() == Some(&(0..m.len()));
        prop_assert!(all.iter().all(by_itself));
        prop_assert!(search(true).all(&text).iter().all(by_itself));
    }
}
