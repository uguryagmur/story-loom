//! Forms of words that dictionaries do not list, because too many words have them or only people
//! in a novel use them.

use loom_core::{Language, Script};

/// Words that are right with a full stop after them.
pub fn abbreviations(lang: Language) -> &'static [&'static str] {
    match lang {
        Language::German => {
            &["bzw", "usw", "vgl", "ca", "bspw", "evtl", "ggf", "inkl", "dr", "nr", "hr", "fr", "hl"]
        }
        Language::Spanish => &["sr", "sra", "srta", "sres", "dr", "dra", "ud", "uds", "vd", "vds"],
        Language::Portuguese => &["sr", "sra", "srta", "dr", "dra", "prof", "profa"],
        Language::Italian => &["dott", "sig", "sigg", "prof", "ecc", "ing", "avv", "ra"],
        Language::Dutch => &["dhr", "mevr", "mej", "dr", "bijv", "enz", "nl"],
        Language::Swedish => &["bl", "kl", "dr", "nr"],
        Language::Norwegian => &["bl", "kl", "dr", "nr", "hr"],
        Language::Finnish => &["esim", "jne", "mm", "ym", "ks", "nk", "ns", "klo", "tri"],
        Language::Czech => &["např", "atd", "apod", "tzv", "tzn", "tj", "dr", "sv", "č"],
        Language::Greek => &["κλπ", "λπ", "δηλ", "κα", "δρ"],
        Language::Romanian => &["dl", "dna", "dr", "nr", "etc", "str"],
        Language::Indonesian => &["dll", "dsb", "dr", "tsb"],
        Language::Vietnamese => &["tr", "tp"],
        Language::Russian => &["ул", "др", "пр", "им", "гр"],
        Language::Ukrainian => &["вул", "ін", "др", "ім", "гр"],
        _ => &[],
    }
}

/// Hm, psst, brr: sounds that are written in many ways, none of them a word with a vowel.
pub fn is_sound(lang: Language, lower: &[char]) -> bool {
    lang.script() == Script::Latin && lower.len() < 7 && lower.iter().all(|c| "hmpstfrz".contains(*c))
}

/// What an apostrophe stands for, before a word and after it: ’ne Idee, ich hab’, να ’ρθεις, είν’.
pub fn left_out(lang: Language) -> (&'static [&'static str], &'static [&'static str]) {
    match lang {
        Language::German => (&["ei", "e"], &["e"]),
        Language::Greek => (&["ε", "έ", "εί", "η", "ή", "α", "ά"], &["ε", "α", "ο", "ι", "η", "αι", "ου"]),
        _ => (&[], &[]),
    }
}

/// Endings that make new words, each with what stands in its place in the dictionary, like
/// [`crate::grammar::endings`].
pub fn derived(lang: Language) -> &'static [(&'static str, &'static [&'static str])] {
    match lang {
        Language::Spanish => &[
            ("ito", &["o", "e", ""]),
            ("ita", &["a", "e", ""]),
            ("itos", &["o", "e", ""]),
            ("itas", &["a", "e", ""]),
            ("cito", &["", "e"]),
            ("cita", &["", "e"]),
            ("citos", &["", "e"]),
            ("citas", &["", "e"]),
            ("quito", &["co"]),
            ("quita", &["ca"]),
            ("guito", &["go"]),
            ("guita", &["ga"]),
            ("illo", &["o", "e", ""]),
            ("illa", &["a", "e", ""]),
            ("illos", &["o", "e", ""]),
            ("illas", &["a", "e", ""]),
            ("cillo", &["", "e"]),
            ("cilla", &["", "e"]),
            ("ísimo", &["o", "e", ""]),
            ("ísima", &["a", "e", ""]),
            ("ísimos", &["o", "e", ""]),
            ("ísimas", &["a", "e", ""]),
            ("quísimo", &["co"]),
            ("quísima", &["ca"]),
            // Vos in Argentina: podés.
            ("ás", &["ar"]),
            ("és", &["er"]),
            ("ís", &["ir"]),
        ],
        Language::Portuguese => &[
            ("inho", &["o", "e", ""]),
            ("inha", &["a", "e", ""]),
            ("inhos", &["o", "e", ""]),
            ("inhas", &["a", "e", ""]),
            ("zinho", &[""]),
            ("zinha", &[""]),
            ("zinhos", &[""]),
            ("zinhas", &[""]),
            ("íssimo", &["o", "e", ""]),
            ("íssima", &["a", "e", ""]),
        ],
        // जानेवाला: who goes.
        Language::Hindi => &[("वाला", &[""]), ("वाली", &[""]), ("वाले", &[""]), ("वालों", &[""])],
        Language::Norwegian => {
            &[("en", &["", "e"]), ("a", &["", "e"]), ("et", &["", "e"]), ("ene", &["", "e"])]
        }
        _ => &[],
    }
}

/// The least letters of a word that takes the endings of [`derived`].
pub fn shortest_stem(lang: Language) -> usize {
    match lang {
        // Only compounds: the list has the other words with their endings.
        Language::Norwegian => 8,
        _ => 3,
    }
}

/// Pronouns that Spanish writes together with the verb before them: diciéndole, dárselo.
pub fn pronouns(lang: Language) -> &'static [&'static str] {
    match lang {
        Language::Spanish => &["me", "te", "se", "nos", "os", "lo", "la", "los", "las", "le", "les"],
        _ => &[],
    }
}

/// Common mistakes that look like something else than what they stand for.
pub fn mistakes(lang: Language) -> &'static [(&'static str, &'static str)] {
    match lang {
        Language::French => &[("biensur", "bien sûr"), ("biensûr", "bien sûr"), ("parcontre", "par contre")],
        Language::Italian => &[("qual'è", "qual è"), ("daccordo", "d'accordo"), ("apposto", "a posto")],
        Language::Spanish => &[("osea", "o sea"), ("talvez", "tal vez"), ("aveces", "a veces")],
        Language::Portuguese => &[
            ("concerteza", "com certeza"),
            ("derrepente", "de repente"),
            ("apartir", "a partir"),
            ("porisso", "por isso"),
        ],
        Language::Czech => &[("naschledanou", "na shledanou"), ("nashledanou", "na shledanou")],
        Language::Korean => &[("몇일", "며칠"), ("역활", "역할"), ("않되다", "안 되다"), ("않돼", "안 돼")],
        _ => &[],
    }
}
