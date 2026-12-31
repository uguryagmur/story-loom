//! Every language with its own words: case, alphabet, searching and counting.

use super::{compare, lower, upper};
use crate::{
    Language::{self, *},
    Pos, Text,
    find::{Query, find},
};

struct Sample {
    lang: Language,
    /// As written, in small letters, in capitals.
    case: [&'static str; 3],
    /// In the order of its alphabet.
    names: &'static str,
    /// A text, and words that are in it in another spelling, each with how often they are.
    text: &'static str,
    wanted: &'static [(&'static str, usize)],
    /// Words of the text, or characters where those are counted.
    count: usize,
}

#[rustfmt::skip]
const SAMPLES: [Sample; 25] = [
    Sample {
        lang: EnglishUs, case: ["The Isle", "the isle", "THE ISLE"],
        names: "Adam Émile Frank Zoe Zoë",
        text: "“Emma’s isle,” he said. ISLE!", wanted: &[("Isle", 2), ("\"emma's", 1)], count: 5,
    },
    Sample {
        lang: EnglishUk, case: ["The Grey Isle", "the grey isle", "THE GREY ISLE"],
        names: "Adam Émile Frank Zoe Zoë",
        text: "‘Grey isn’t GREY,’ she said.", wanted: &[("'grey", 1), ("grey", 2)], count: 5,
    },
    Sample {
        lang: Turkish, case: ["Işıklı İğde", "ışıklı iğde", "IŞIKLI İĞDE"],
        names: "Can Çağla Gül Ğ Hale Irmak İzmir Oya Ömer Suna Şule Umut Ülkü",
        text: "Işık, İstanbul’un IŞIĞI. Isik!", wanted: &[("ışı", 2), ("istanbul'un", 1)], count: 4,
    },
    Sample {
        lang: Indonesian, case: ["Laut Biru", "laut biru", "LAUT BIRU"],
        names: "Ayu Budi Citra Dewi",
        text: "Anak-anak pergi ke LAUT.", wanted: &[("anak", 2), ("laut", 1)], count: 5,
    },
    Sample {
        lang: Czech, case: ["Žluťoučký Kůň", "žluťoučký kůň", "ŽLUŤOUČKÝ KŮŇ"],
        names: "Cyril Čapek Dana Hana Chrudim Ivan Rudolf Řehoř Sára Šárka Zuzana Žofie",
        text: "„Kůň,“ řekl. KŮŇ běží.", wanted: &[("kůň", 2), ("\"kůň", 1), ("kun", 0)], count: 4,
    },
    Sample {
        lang: German, case: ["Schöne Grüße", "schöne grüße", "SCHÖNE GRÜSSE"],
        names: "Adler Ärger Azur Ofen Öl Otto Strasse Straße Strauch",
        text: "„Die Straße“, sagte er. DIE STRASSE!", wanted: &[("strasse", 2), ("\"die", 1), ("straße", 1)], count: 6,
    },
    Sample {
        lang: Spanish, case: ["El Niño Águila", "el niño águila", "EL NIÑO ÁGUILA"],
        names: "Ana Ávila Azul Nadia Nube Ñandú Oscar",
        text: "«¿Mañana?», dijo. ¡MAÑANA!", wanted: &[("mañana", 2), ("\"¿mañana", 1)], count: 3,
    },
    Sample {
        lang: French, case: ["Été à l’Œuvre", "été à l’œuvre", "ÉTÉ À L’ŒUVRE"],
        names: "cote coté côte côté Odile Œdipe Olga",
        text: "«\u{a0}Ma sœur\u{202f}!\u{a0}» dit-il. SŒUR.",
        wanted: &[("soeur", 2), ("sœur", 2), ("\"ma soeur!\"", 1), ("\" Ma", 1)], count: 5,
    },
    Sample {
        lang: Italian, case: ["Perché Città", "perché città", "PERCHÉ CITTÀ"],
        names: "Dario Èlia Enzo Ugo",
        text: "«L’isola», disse. L'ISOLA.", wanted: &[("l'isola", 2), ("\"l", 1)], count: 3,
    },
    Sample {
        lang: Dutch, case: ["IJsland en Één", "ijsland en één", "IJSLAND EN ÉÉN"],
        names: "Hugo IJsbrand Ilse Jan",
        text: "‘Het IJs,’ zei ze. Het ijs.", wanted: &[("ijs", 2), ("'het", 1)], count: 6,
    },
    Sample {
        lang: Norwegian, case: ["Blåbær og Øl", "blåbær og øl", "BLÅBÆR OG ØL"],
        names: "Anna Zara Ærlig Øystein Åse",
        text: "«Åse», sa han. ÅSE!", wanted: &[("åse", 2), ("\"åse\"", 1), ("ase", 0)], count: 4,
    },
    Sample {
        lang: Polish, case: ["Zażółć Gęślą Jaźń", "zażółć gęślą jaźń", "ZAŻÓŁĆ GĘŚLĄ JAŹŃ"],
        names: "Cezary Ćma Dorota Lucyna Łukasz Zofia Źrebak Żaneta",
        text: "„Łódź”, mówi. ŁÓDŹ!", wanted: &[("łódź", 2), ("\"łódź\"", 1)], count: 3,
    },
    Sample {
        lang: Portuguese, case: ["São Coração", "são coração", "SÃO CORAÇÃO"],
        names: "Abel Átila Bia Érica Eva",
        text: "“Não”, disse. NÃO!", wanted: &[("não", 2), ("\"não\"", 1)], count: 3,
    },
    Sample {
        lang: Romanian, case: ["Știință în Țară", "știință în țară", "ȘTIINȚĂ ÎN ȚARĂ"],
        names: "Azur Ăla Âna Bucur Ion Înger Sorin Ștefan Toma Țepeș",
        text: "„Țara”, zise. ȚARA!", wanted: &[("țara", 2), ("\"țara\"", 1)], count: 3,
    },
    Sample {
        lang: Finnish, case: ["Yötyö ja Äiti", "yötyö ja äiti", "YÖTYÖ JA ÄITI"],
        names: "Antti Zorro Åke Äiti Öljy",
        text: "”Äiti”, hän sanoi. ÄITI!", wanted: &[("äiti", 2), ("\"äiti\"", 1), ("aiti", 0)], count: 4,
    },
    Sample {
        lang: Swedish, case: ["Ångström och Älg", "ångström och älg", "ÅNGSTRÖM OCH ÄLG"],
        names: "Anders Zlatan Åsa Ängla Örjan",
        text: "”Ön”, sa hon. ÖN!", wanted: &[("ön", 2), ("\"ön\"", 1), ("on", 1)], count: 4,
    },
    Sample {
        lang: Vietnamese, case: ["Đường Về Nhà", "đường về nhà", "ĐƯỜNG VỀ NHÀ"],
        names: "an ăn ân bà dao đao em êm ma mà mả mã má mạ on ôn ơn tu tư",
        text: "“Đường về,” anh nói. ĐƯỜNG!", wanted: &[("đường", 2), ("\"đường", 1), ("duong", 0)], count: 5,
    },
    Sample {
        lang: Greek, case: ["Ο Οδυσσέας", "ο οδυσσέας", "Ο ΟΔΥΣΣΕΑΣ"],
        names: "Άννα Αντώνης Βασίλης Έλενα Ζωή Ωραία",
        text: "«Ο Οδυσσέας», είπε. ΟΔΥΣΣΕΑΣ;", wanted: &[("οδυσσεας", 2), ("Οδυσσέας", 1), ("\"ο", 1)], count: 4,
    },
    Sample {
        lang: Russian, case: ["Съёмка Ёжика", "съёмка ёжика", "СЪЁМКА ЁЖИКА"],
        names: "Анна Егор Ёж Елена Ждан Иван Йод Яна",
        text: "«Ёлка», — сказал он. ЕЛКА!", wanted: &[("елка", 2), ("ёлка", 1), ("\"елка\"", 1)], count: 4,
    },
    Sample {
        lang: Ukrainian, case: ["Їжак і Ґанок", "їжак і ґанок", "ЇЖАК І ҐАНОК"],
        names: "Гук Ґава Дарина Еней Євген Жук Ирій Іван Їжак Йосип Юрій Ярина",
        text: "«Ім’я», — каже їжак. ІМ'Я!", wanted: &[("ім'я", 2), ("їжак", 1), ("іжак", 0)], count: 4,
    },
    Sample {
        lang: Arabic, case: ["البيت القديم", "البيت القديم", "البيت القديم"],
        names: "إبراهيم أحمد بدر تمر خالد سارة ليلى ياسر",
        text: "«الوَلَدُ»، قال أحمد. إلى البيت.",
        wanted: &[("الولد", 1), ("\"الولد\"", 1), ("احمد", 1), ("الي", 1)], count: 5,
    },
    Sample {
        lang: Hindi, case: ["पुराना घर", "पुराना घर", "पुराना घर"],
        names: "अनिल आशा कमल गीता मीरा राम सीता",
        text: "“हिन्दी की सड़क,” उसने कहा। सड\u{93c}क", wanted: &[("सड़क", 2), ("हिन्\u{200d}दी", 1), ("\"हि", 1)], count: 6,
    },
    Sample {
        lang: Korean, case: ["서울의 밤", "서울의 밤", "서울의 밤"],
        names: "강민 김수 나리 박지 하늘",
        text: "“나는 서울에서 산다.” 서울!", wanted: &[("서울", 2), ("\"나는", 1)], count: 4,
    },
    Sample {
        lang: Japanese, case: ["東京のタワー", "東京のタワー", "東京のタワー"],
        names: "あき イヌ うみ カード かい ガム さくら",
        text: "「東京タワーへ行く。」ﾀﾜｰ、たわー", wanted: &[("タワー", 2), ("\"東京", 1), ("たわー", 1)], count: 14,
    },
    Sample {
        lang: Chinese, case: ["北京的夜", "北京的夜", "北京的夜"],
        names: "阿明 北京 陈红 李雷 上海 王芳 张伟",
        text: "他说：“你好，世界！”ＡＢＣ", wanted: &[("你好,世界!", 1), ("\"你", 1), ("abc", 1)], count: 7,
    },
];

fn found(sample: &Sample, words: &str) -> usize {
    let query = Query { text: words.into(), ..Query::default() };
    find(&sample.text.into(), &query, sample.lang).len()
}

#[test]
fn every_language_is_tested() {
    for lang in Language::ALL {
        assert!(SAMPLES.iter().any(|s| s.lang == lang), "{lang:?}");
    }
}

#[test]
fn case() {
    for Sample { lang, case: [written, small, capitals], .. } in &SAMPLES {
        assert_eq!(lower(*lang, written), *small, "{lang:?}");
        assert_eq!(upper(*lang, written), *capitals, "{lang:?}");
    }
}

#[test]
fn alphabets() {
    for s in &SAMPLES {
        let names: Vec<_> = s.names.split(' ').collect();
        let mut sorted = names.clone();
        sorted.sort_unstable();
        sorted.sort_by(|a, b| compare(s.lang, a, b));
        assert_eq!(sorted, names, "{:?}", s.lang);
    }
}

#[test]
fn searching() {
    for s in &SAMPLES {
        for (words, times) in s.wanted {
            assert_eq!(found(s, words), *times, "{:?}: {words} in {}", s.lang, s.text);
        }
    }
}

#[test]
fn counting() {
    for s in &SAMPLES {
        assert_eq!(Text::from(s.text).word_count(), s.count, "{:?}: {}", s.lang, s.text);
    }
    let by_characters = Language::ALL.into_iter().filter(|l| l.counts_characters());
    assert_eq!(by_characters.collect::<Vec<_>>(), [Japanese, Chinese]);
    for (text, count) in [("2024年3月", 4), ("か\u{3099}ｶﾞ", 2), ("人々、〇！", 3), ("OK！。", 1), ("", 0)]
    {
        assert_eq!(Text::from(text).word_count(), count, "{text}");
    }
}

/// Where the cursor stops on its way through a text, word by word.
#[test]
fn steps_of_the_cursor() {
    for (text, words) in [
        ("İstanbul'da, yağmur", "İstanbul'da yağmur"),
        ("«Ο Οδυσσέας»", "Ο Οδυσσέας"),
        ("Ім’я — їжак", "Ім’я їжак"),
        ("ذهب الوَلَدُ إلى البيت.", "ذهب الوَلَدُ إلى البيت"),
        ("हिन्दी की किताब।", "हिन्दी की किताब"),
        ("나는 서울에서 산다.", "나는 서울에서 산다"),
        ("東京タワーへ行く。らーめん", "東京 タワー へ 行 く らーめん"),
        ("ｶﾞﾑを、２個", "ｶﾞﾑ を ２ 個"),
        ("他说：“你好，世界！”", "他说 你好 世界"),
    ] {
        let t = Text::from(text);
        let words: Vec<_> = words.split(' ').collect();
        let (mut at, mut ends) = (t.start(), vec![]);
        for word in &words {
            at = t.next_word(at);
            ends.push(at);
            assert_eq!(t.slice(t.word_at(at)).plain(), *word, "{text}");
            assert!(text[..at.byte].ends_with(word), "{text}: {word}");
        }
        for (word, end) in words.iter().zip(ends).rev() {
            let start = t.prev_word(end);
            assert_eq!(start, Pos::new(0, end.byte - word.len()), "{text}: {word}");
        }
    }
}
