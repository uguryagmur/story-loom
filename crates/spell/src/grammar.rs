//! What the languages with a dictionary file need besides their words: letters that are mixed up,
//! short words before an apostrophe, compounds, and the endings of names. The dictionaries cannot
//! know the names of an author, but she writes them with all endings, too.

use crate::suggest::{Cost, DOUBLE, EDIT, SLIP, SWAP};
use loom_core::{Language, Script};
use unicode_normalization::char::decompose_canonical;

/// Words that lose their last letter before a vowel: l’homme, dell’acqua.
pub fn elisions(lang: Language) -> &'static [&'static str] {
    match lang {
        Language::French => &[
            "l", "d", "j", "m", "t", "s", "n", "c", "ç", "qu", "jusqu", "lorsqu", "puisqu", "quoiqu",
            "quelqu", "presqu",
        ],
        Language::Italian => &[
            "l", "d", "c", "m", "t", "s", "v", "n", "gl", "un", "dell", "all", "dall", "nell", "sull",
            "coll", "quell", "quest", "bell", "sant", "nessun", "ciascun", "qualcun", "quant", "tutt", "com",
            "dov", "cos", "senz", "anch", "mezz", "grand", "buon", "pover", "quand", "ogn", "alcun",
            "neanch", "nient", "null", "altr", "fors", "ancor", "allor", "ond", "poc", "molt", "vent",
            "trent", "diciott", "pur", "or", "sott", "sopr", "contr", "pell", "degl", "agl", "dagl", "negl",
            "sugl", "quegl", "begl",
        ],
        Language::Portuguese => &["d", "n", "pel", "m", "t", "lh"],
        Language::Dutch => &["d", "l"],
        _ => &[],
    }
}

/// The least letters of a part of a compound, None if the language writes no words together.
pub fn shortest_part(lang: Language) -> Option<usize> {
    match lang {
        // Of Korean the letters inside of a syllable: 고통받다, 생활적.
        Language::German | Language::Swedish | Language::Korean => Some(2),
        Language::Dutch | Language::Norwegian | Language::Finnish => Some(3),
        _ => None,
    }
}

/// Bussstopp is written busstopp.
pub fn drops_third_letter(lang: Language) -> bool {
    matches!(lang, Language::Swedish | Language::Norwegian)
}

/// Of two Dutch parts whose vowels would be read as one there has to be a hyphen: zee-eend.
pub fn vowels_clash(lang: Language, last: char, first: char) -> bool {
    lang == Language::Dutch
        && matches!(
            (last, first),
            ('a', 'a' | 'e' | 'i' | 'u')
                | ('e', 'e' | 'i' | 'u')
                | ('i', 'e' | 'i' | 'j')
                | ('o', 'e' | 'i' | 'o' | 'u')
                | ('u', 'i' | 'u')
        )
}

/// Little words that are written together with the next one, each as it can stand.
pub fn prefixes(lang: Language) -> &'static [&'static str] {
    match lang {
        Language::Arabic => &[
            "و", "ف", "ب", "ل", "ك", "ال", "وال", "فال", "بال", "كال", "لل", "ول", "فل", "وب", "فب", "وك",
            "وبال", "ولل", "فلل", "أ", "يا",
        ],
        _ => &[],
    }
}

/// The endings of names, each with what may have stood in its place: `y` for `a` in `Anny`.
pub fn endings(lang: Language) -> &'static [(&'static str, &'static [&'static str])] {
    match lang {
        Language::German => &[
            ("s", &[""]),
            ("es", &[""]),
            ("ns", &[""]),
            ("en", &[""]),
            ("n", &[""]),
            ("sche", &[""]),
            ("schen", &[""]),
            ("chen", &[""]),
            ("chens", &[""]),
            ("lein", &[""]),
        ],
        Language::Dutch => &[("s", &[""]), ("'s", &[""]), ("tje", &[""]), ("je", &[""]), ("pje", &[""])],
        Language::Swedish => &[("s", &[""]), ("en", &[""]), ("n", &[""]), ("ens", &[""])],
        Language::Norwegian => &[("s", &[""]), ("en", &[""]), ("ene", &[""])],
        Language::French | Language::Portuguese => &[("s", &[""])],
        Language::Spanish => &[("s", &[""]), ("es", &[""]), ("ito", &["o", ""]), ("ita", &["a", ""])],
        Language::Polish => &[
            ("a", &["", "o", "ek"]),
            ("owi", &["", "o"]),
            ("em", &["", "o"]),
            ("iem", &["", "o"]),
            ("ie", &["", "a", "o"]),
            ("u", &["", "o"]),
            ("y", &["", "a"]),
            ("i", &["", "a", "ja", "ya"]),
            ("ę", &["a"]),
            ("ą", &["a"]),
            ("o", &["a"]),
            ("e", &["a", ""]),
            ("owie", &["", "o"]),
            ("ów", &["", "o"]),
            ("om", &["", "a", "o"]),
            ("ami", &["", "a"]),
            ("ach", &["", "a"]),
            ("ego", &["", "i", "y"]),
            ("iego", &["i"]),
            ("emu", &["", "i", "y"]),
            ("iemu", &["i"]),
            ("m", &["i", "y", "e"]),
            ("im", &["i"]),
            ("ym", &["y"]),
            ("ich", &["i"]),
            ("ej", &["a"]),
            ("iej", &["a"]),
            ("ce", &["ka"]),
            ("rze", &["ra", "r"]),
            ("dze", &["ga"]),
            ("le", &["ł", "ła"]),
            ("cie", &["t", "ta"]),
            ("dzie", &["d", "da"]),
            ("kiem", &["ek", "k"]),
            ("ka", &["ek"]),
            ("kowi", &["ek"]),
            ("ku", &["ek"]),
        ],
        Language::Czech => &[
            ("a", &["", "o"]),
            ("ovi", &["", "a", "o"]),
            ("u", &["", "a", "o"]),
            ("em", &["", "o"]),
            ("e", &["", "a"]),
            ("ě", &["", "a"]),
            ("ům", &["", "o"]),
            ("y", &["", "a"]),
            ("i", &["", "e"]),
            ("o", &["a"]),
            ("ou", &["a", "á"]),
            ("é", &["á"]),
            ("ech", &[""]),
            ("ách", &["a"]),
            ("ami", &["a"]),
            ("ův", &["", "a"]),
            ("ova", &["", "a"]),
            ("ovo", &["", "a"]),
            ("ovy", &["", "a"]),
            ("ové", &["", "a"]),
            ("ovou", &["", "a"]),
            ("ového", &["", "a"]),
            ("ovi", &["a"]),
            ("ho", &["", "ý", "í"]),
            ("ého", &["ý"]),
            ("ému", &["ý"]),
            ("ým", &["ý"]),
            ("ém", &["ý"]),
            ("ích", &[""]),
            ("ce", &["ka"]),
            ("ze", &["ha", "ga"]),
            ("ře", &["ra", "r"]),
            ("in", &["a"]),
            ("ina", &["a"]),
            ("ka", &["ek"]),
            ("kovi", &["ek"]),
            ("kem", &["ek"]),
            ("ku", &["ek"]),
            ("ní", &["na"]),
            ("ii", &["ie"]),
        ],
        Language::Russian => &[
            ("а", &["", "о"]),
            ("у", &["", "а", "о"]),
            ("ом", &["", "о"]),
            ("ем", &["", "й", "ь", "я"]),
            ("е", &["", "а", "я", "й", "ь", "о"]),
            ("ы", &["", "а"]),
            ("и", &["", "а", "я", "й", "ь", "е"]),
            ("ой", &["а", "ая"]),
            ("ою", &["а"]),
            ("ей", &["", "а", "я", "ь"]),
            ("ею", &["я", "а"]),
            ("ю", &["я", "й", "ь"]),
            ("я", &["й", "ь"]),
            ("ии", &["ия"]),
            ("ью", &["ь"]),
            ("ым", &["", "ый"]),
            ("ов", &[""]),
            ("ев", &["й", ""]),
            ("ам", &["", "а"]),
            ("ами", &["", "а"]),
            ("ах", &["", "а"]),
            ("ых", &["", "ый"]),
            ("ого", &["ий", "ый", "ой"]),
            ("ому", &["ий", "ый", "ой"]),
            ("им", &["ий"]),
            ("ую", &["ая"]),
            ("их", &["ий"]),
            ("ка", &["ок", "ек"]),
            ("ку", &["ок", "ек"]),
            ("ком", &["ок", "ек"]),
            ("ке", &["ок", "ек"]),
            ("ин", &["а", "я"]),
            ("ина", &["а", "я"]),
            ("ины", &["а", "я"]),
            ("ину", &["а", "я"]),
            ("ино", &["а", "я"]),
            ("ь", &["я"]),
        ],
        Language::Ukrainian => &[
            ("а", &["", "о"]),
            ("у", &["", "а", "о"]),
            ("ові", &["", "о"]),
            ("еві", &["", "ь", "й"]),
            ("єві", &["й"]),
            ("ом", &["", "о"]),
            ("ем", &["", "ь", "я"]),
            ("єм", &["й"]),
            ("і", &["", "а", "я", "о", "ь"]),
            ("и", &["", "а"]),
            ("ою", &["а"]),
            ("ею", &["я", "а"]),
            ("єю", &["я"]),
            ("ю", &["я", "й", "ь"]),
            ("я", &["й", "ь"]),
            ("ї", &["я", "й"]),
            ("е", &["", "о"]),
            ("є", &["я"]),
            ("ів", &["", "о"]),
            ("їв", &["й"]),
            ("ам", &["", "а"]),
            ("ами", &["", "а"]),
            ("ах", &["", "а"]),
            ("ого", &["ий"]),
            ("ому", &["ий"]),
            ("им", &["ий"]),
            ("ої", &["а"]),
            ("ій", &["а"]),
            ("ій", &["ий"]),
            ("ка", &["ок"]),
            ("ку", &["ок"]),
            ("ком", &["ок"]),
            ("кові", &["ок"]),
            ("ці", &["ка"]),
            ("зі", &["га"]),
            ("о", &["а"]),
        ],
        Language::Greek => &[
            ("", &["ς"]),
            ("ου", &["ος", "ης", "ας"]),
            ("ο", &["ος"]),
            ("ε", &["ος"]),
            ("ς", &[""]),
            ("οι", &["ος"]),
            ("ους", &["ος"]),
            ("ων", &["ος", "ης", "ας", "α"]),
            ("ηδες", &["ης"]),
            ("αδες", &["ας"]),
            ("ις", &["η"]),
        ],
        Language::Romanian => &[
            ("ul", &["", "u"]),
            ("ului", &["", "u"]),
            ("lui", &["", "u"]),
            ("ei", &["a", "ă", ""]),
            ("e", &["a", "ă", ""]),
            ("i", &["", "a", "e"]),
            ("a", &["ă"]),
            ("ii", &["", "a"]),
            ("ilor", &["", "a"]),
            ("ule", &["", "u"]),
            ("o", &["a", "ă"]),
            ("l", &[""]),
            ("căi", &["ca"]),
            ("cii", &["ca"]),
        ],
        Language::Indonesian => {
            &[("nya", &[""]), ("ku", &[""]), ("mu", &[""]), ("lah", &[""]), ("kah", &[""]), ("pun", &[""])]
        }
        Language::Finnish => &[
            ("n", &["", "i"]),
            ("a", &[""]),
            ("ä", &[""]),
            ("ta", &[""]),
            ("tä", &[""]),
            ("ssa", &[""]),
            ("ssä", &[""]),
            ("sta", &[""]),
            ("stä", &[""]),
            ("lla", &[""]),
            ("llä", &[""]),
            ("lta", &[""]),
            ("ltä", &[""]),
            ("lle", &[""]),
            ("na", &[""]),
            ("nä", &[""]),
            ("ksi", &[""]),
            ("tta", &[""]),
            ("ttä", &[""]),
            ("t", &[""]),
            ("i", &[""]),
            ("in", &["", "i"]),
            ("an", &["a"]),
            ("än", &["ä"]),
            ("en", &["", "e"]),
            ("on", &["o"]),
            ("un", &["u"]),
            ("yn", &["y"]),
            ("ön", &["ö"]),
            ("hen", &["e"]),
            ("hin", &["i"]),
            ("ia", &["", "i"]),
            ("iä", &["", "i"]),
            ("issa", &[""]),
            ("issä", &[""]),
            ("ista", &[""]),
            ("istä", &[""]),
            ("illa", &[""]),
            ("illä", &[""]),
            ("ilta", &[""]),
            ("iltä", &[""]),
            ("ille", &[""]),
            ("iin", &[""]),
            ("ina", &[""]),
            ("inä", &[""]),
            ("iksi", &[""]),
            ("kin", &[""]),
            ("kaan", &[""]),
            ("kään", &[""]),
            ("ko", &[""]),
            ("kö", &[""]),
            ("han", &[""]),
            ("hän", &[""]),
            ("kka", &["ka"]),
        ],
        Language::Arabic => &[("ا", &[""]), ("ي", &[""])],
        Language::Korean => &[
            ("은", &[""]),
            ("는", &[""]),
            ("이", &[""]),
            ("가", &[""]),
            ("을", &[""]),
            ("를", &[""]),
            ("의", &[""]),
            ("에", &[""]),
            ("에게", &[""]),
            ("에게서", &[""]),
            ("한테", &[""]),
            ("한테서", &[""]),
            ("께", &[""]),
            ("께서", &[""]),
            ("에서", &[""]),
            ("와", &[""]),
            ("과", &[""]),
            ("랑", &[""]),
            ("로", &[""]),
            ("으로", &[""]),
            ("도", &[""]),
            ("만", &[""]),
            ("까지", &[""]),
            ("부터", &[""]),
            ("보다", &[""]),
            ("처럼", &[""]),
            ("마저", &[""]),
            ("조차", &[""]),
            ("밖에", &[""]),
            ("뿐", &[""]),
            ("아", &[""]),
            ("야", &[""]),
            ("여", &[""]),
            ("라", &[""]),
            ("라고", &[""]),
            ("라는", &[""]),
            ("란", &[""]),
            ("다", &[""]),
            ("였다", &[""]),
            ("었다", &[""]),
            ("네", &[""]),
            ("들", &[""]),
            ("씨", &[""]),
            ("님", &[""]),
            ("나", &[""]),
            ("지", &[""]),
            ("지만", &[""]),
            ("고", &[""]),
            ("며", &[""]),
            ("인", &[""]),
            ("서", &[""]),
            ("같이", &[""]),
            ("하고", &[""]),
            ("요", &[""]),
        ],
        _ => &[],
    }
}

/// Endings that fit almost every word and that the list of words does not have.
pub fn free_endings(lang: Language) -> &'static [&'static str] {
    match lang {
        Language::Indonesian => &["nya", "ku", "mu", "lah", "kah", "pun"],
        // The genitive: byens, minutters.
        Language::Norwegian => &["s"],
        Language::Finnish => {
            &["han", "hän", "kin", "kaan", "kään", "pa", "pä", "pas", "päs", "ko", "kö", "kohan", "köhän"]
        }
        // What follows numbers, and pairs of particles.
        Language::Korean => &[
            "만",
            "요",
            "뿐만",
            "에다",
            "에다가",
            "에게로",
            "한테로",
            "까지나",
            "로부터",
            "으로부터",
            "만으로",
            "만으로는",
            "만으로도",
            "씩",
            "씩은",
            "씩을",
            "씩이나",
            "쯤",
            "쯤은",
            "쯤에",
            "쯤이야",
            "쯤에는",
            "짜리",
            "짜리가",
            "짜리를",
            "짜리의",
            "짜리는",
            "까지든지",
            "인가를",
            "인가가",
            "인가에",
            "이라는",
            "라는",
            "이라고는",
            "라고는",
            "이라든가",
            "라든가",
            "이라도",
            "라도",
            "서도",
            "만은",
            "만을",
            "만이",
            "만의",
            "만도",
            "부터의",
            "부터는",
            "부터도",
            "까지의",
            "까지는",
            "까지도",
            "까지를",
            "에서부터",
            "에서의",
            "에서도",
            "에의",
            "에를",
            "에만",
            "에게만",
            "에게서도",
            "으로의",
            "으로만",
            "로의",
            "로만",
            "보다도",
            "보다는",
            "마다의",
            "밖에는",
            "거니와",
            "이거니와",
            "이건만",
            "이언만",
            "이든지",
            "든지",
            "이든가",
        ],
        _ => &[],
    }
}

/// How many of the endings can follow each other.
pub fn chain(lang: Language) -> usize {
    match lang {
        Language::Korean => 4,
        Language::Finnish => 3,
        Language::Indonesian => 2,
        _ => 1,
    }
}

/// The letter without its accent.
pub fn base(c: char) -> char {
    if c.is_ascii() {
        return c;
    }
    let mut first = None;
    decompose_canonical(c, |part| {
        first.get_or_insert(part);
    });
    first.unwrap_or(c)
}

/// The cost of one letter instead of the other.
pub fn change(lang: Language, a: char, b: char) -> Cost {
    if a == b {
        return 0;
    }
    let (x, y) = (base(a), base(b));
    // A missing accent is the most common slip of all; й is a letter of its own.
    if x == y {
        return SLIP;
    }
    let alike = |pairs: &[&str]| pairs.iter().any(|p| p.contains(x) && p.contains(y));
    let (near, close, vowels): (&[&str], &[&str], &str) = match lang.script() {
        Script::Cyrillic => (
            &["иі", "гґ", "еє", "ії", "ьъ"],
            &["оа", "еи", "иы", "бп", "дт", "гк", "вф", "зс", "жш", "шщ", "еэ", "гх"],
            "аеиоуыэюяіїє",
        ),
        Script::Greek => (&["ηιυ", "οω", "σς"], &["εα", "θτ", "γχ", "κχ", "βφ"], "αεηιουω"),
        Script::Arabic => (
            &["اأإآء", "هة", "يىئ", "وؤ", "ءئؤ"],
            &["ضظد", "صس", "طت", "ذزد", "ثست", "قك", "حخج", "بتثن", "رز", "سش", "عغ", "فق"],
            "",
        ),
        Script::Devanagari => (
            &["ि\u{940}", "ुू", "ेै", "ोौ", "ंँ", "इई", "उऊ", "एऐ", "ओऔ"],
            &["शषस", "नणङञं", "बव", "डड़ढ", "तट", "दड", "थठ", "रऋृ", "कख", "गघ", "चछ", "जझ", "पफ", "बभ"],
            "ािीुूेैोौ",
        ),
        Script::Hangul => (
            &["\u{1162}\u{1166}", "\u{1164}\u{1168}", "\u{116b}\u{116c}\u{1170}"],
            &["ᄀᄁᄏ", "ᄃᄄᄐ", "ᄇᄈᄑ", "ᄉᄊ", "ᄌᄍᄎ", "ᆨᆩᆿ", "ᆺᆻᆮᆽᆾᇀ", "ᆸᇁᆹ", "ᆫᆭᆬ", "ᅥᅩ", "ᅳᅮ"],
            "ᅡᅣᅥᅧᅩᅭᅮᅲᅳᅵᅢᅤᅦᅨᅪᅫᅬᅯᅰᅱᅴ",
        ),
        _ => (
            match lang {
                Language::Polish => &["łl"],
                Language::Vietnamese => &["đd"],
                Language::Norwegian => &["øo"],
                _ => &["øo", "łl"],
            },
            match lang {
                Language::Polish => &["uo", "bp", "dt", "gk", "sz", "wf", "yi"],
                Language::Spanish => &["bv", "sz", "cz", "sc", "gj", "yl", "ck"],
                Language::German => &["ae", "bp", "dt", "gk", "sß", "sz", "fv", "vw", "ck", "yü"],
                Language::Swedish | Language::Norwegian => {
                    &["ao", "ae", "bp", "dt", "gk", "ck", "vf", "æe", "ij"]
                }
                _ => &["bp", "dt", "gk", "sz", "ck", "fv", "vw", "iy", "gj"],
            },
            "aeiouyæø",
        ),
    };
    if alike(near) {
        SLIP
    } else if alike(close) {
        DOUBLE
    } else if vowels.contains(x) && vowels.contains(y) {
        SWAP
    } else {
        EDIT
    }
}
