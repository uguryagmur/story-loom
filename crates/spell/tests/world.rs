//! The languages whose dictionary is a file: a page of prose, common slips, and what is special
//! to each.

use loom_core::{Language, lang};
use loom_spell::{Place, Speller, place};
use std::{fs, path::Path, time::Instant};

fn file(lang: Language) -> Option<Vec<u8>> {
    let Place::File(name) = place(lang) else { return None };
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/dictionaries");
    Some(fs::read(folder.join(&name)).unwrap_or_else(|e| panic!("{name}: {e}")))
}
fn speller(lang: Language) -> Speller {
    Speller::read(lang, &file(lang).unwrap())
}
fn ours(kind: &str, lang: Language) -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(kind).join(format!("{}.txt", lang.code()));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}
fn with_file() -> impl Iterator<Item = Language> {
    Language::ALL.into_iter().filter(|&l| matches!(place(l), Place::File(_)))
}
/// The words marked in a text by an author who has a character or word called `names`.
fn found<'a>(s: &Speller, text: &'a str, names: &[&str]) -> Vec<&'a str> {
    let names: Vec<String> = names.iter().map(|n| lang::lower(s.language(), n)).collect();
    let known = |word: &str| names.contains(&lang::lower(s.language(), word));
    s.misspelled(text, &known).into_iter().map(|r| &text[r]).collect()
}

/// Prints the table of the report: `cargo test -p loom-spell --test world -- --nocapture prose`.
#[test]
fn prose_is_right_and_slips_are_found() {
    let mut failed = vec![];
    println!(
        "language | packed KB | memory MB | load ms | accepted % | found | first | among five | slowest ms"
    );
    for lang in with_file() {
        let bytes = file(lang).unwrap();
        let start = Instant::now();
        let s = Speller::read(lang, &bytes);
        let load = start.elapsed().as_secs_f64() * 1e3;

        let page = ours("pages", lang);
        let (source, text) = page.split_once('\n').unwrap();
        // The characters, whom an author has in her book.
        let names: Vec<&str> =
            source.split_once(" | ").map_or(vec![], |(_, names)| names.split(' ').collect());
        let words = text.split_whitespace().filter(|w| w.chars().any(char::is_alphabetic)).count();
        let wrong = found(&s, text, &names);
        let accepted = 100.0 - 100.0 * wrong.len() as f64 / words as f64;

        let slips = ours("slips", lang);
        let slips: Vec<_> = slips.lines().map(|l| l.split_once(" > ").unwrap()).collect();
        let (mut marked, mut first, mut five, mut slowest) = (0, 0, 0, 0.0f64);
        let mut missed = vec![];
        for (wrong, right) in &slips {
            marked += usize::from(!s.check(wrong));
            let start = Instant::now();
            let all = s.suggest(wrong, 5);
            slowest = slowest.max(start.elapsed().as_secs_f64() * 1e3);
            first += usize::from(all.first().is_some_and(|w| w == right));
            five += usize::from(all.iter().any(|w| w == right));
            if !all.iter().any(|w| w == right) {
                missed.push(format!("{wrong} > {right}: {all:?}"));
            }
        }
        println!(
            "{} | {} | {:.1} | {load:.0} | {accepted:.1} | {marked}/{n} | {first}/{n} | {five}/{n} | {slowest:.0}",
            lang.name(),
            bytes.len() / 1000,
            s.memory() as f64 / 1e6,
            n = slips.len(),
        );
        println!("    of {words} words marked: {wrong:?}\n    missed: {missed:?}");
        let n = slips.len();
        if words < 240
            || accepted < 97.0
            || n < 14
            || marked * 10 < n * 9
            || five * 10 < n * 8
            || first * 2 < n
        {
            failed.push(lang);
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn what_belongs_to_a_language_is_right() {
    use Language::*;
    let right = [
        (
            French,
            "L’homme s’est levé ; aujourd’hui, qu’est-ce qu’il y a, jusqu’à quand ? D’ACCORD, a-t-il dit.",
        ),
        (French, "À l’école, L’ÉCOLE, L’ECOLE. Les XVIIIe et 21e siècles."),
        (Italian, "Dell’acqua, un po’ di vino, l’amica, quell’uomo, c’è, com’era, nell’ombra, CITTÀ."),
        (Portuguese, "Disse-lhe que fá-lo-ia, uma gota d’água, guarda-chuva, dá-me."),
        (Spanish, "¿Dónde está? ¡Dámelo! Vos tenés razón, tú tienes razón. Dígaselo."),
        (
            German,
            "Haustürschlüssel, Küchenfensterbrett, Haupt- und Nebensatz, STRASSE, Straßenbahnhaltestelle.",
        ),
        (German, "Die 20-jährige Frau aus dem 19. Jahrhundert, Nord-Süd-Achse, z. B. im 3. Stock."),
        (Dutch, "IJsberg, 's avonds, foto's, keukentafel, zee-eend, schooldeur, België, Griekenland."),
        (Swedish, "Köksbordet, skolgården, sommarkvällen, bussstopp eller busstopp?"),
        (Norwegian, "Kjøkkenbordet, skolegården, sommerkvelden, byens lys."),
        (Finnish, "Keittiönpöytä, koulunpiha, taloissammekin, tuletko, EI."),
        (Polish, "Powiedziałbym, żebyśmy poszli, biało-czerwony."),
        (Russian, "Ёлка и елка, по-русски, кто-нибудь, ЖЁЛТЫЙ, пошёл, пошел."),
        (Ukrainian, "Пам’ятати, п'ять, будь-хто, З’ЇСТИ."),
        (Greek, "Ο ΝΙΚΟΣ ΗΡΘΕ ΑΠΟ ΤΟ ΣΠΙΤΙ. Το σπίτι, απ’ όλα, ό,τι."),
        (Romanian, "Într-o zi, s-a dus, m-am gândit, dintr-un; aşa, și."),
        (Arabic, "وَالكِتَابُ بالبيت، وللمدرسة كتابٌ جديد. الـكـتاب"),
        (Hindi, "ज़िंदगी, जिंदगी, लड़का, किताबें, जाऊँगा।"),
        (Vietnamese, "Hòa bình, hoà bình, thủy, thuỷ, NGƯỜI VIỆT."),
        (
            Korean,
            "사람들은 학교에서 책을 읽었다. 만 원짜리 두 장씩. 그들은 불을 켰다. 문득 떠올랐다. 어두워졌다.",
        ),
        (
            Korean,
            "고통받는 사람, 여성차별, 생활적인 이야기, 죄송합니다만 둘이서 가려던 길입니다. 안녕히 계십시오.",
        ),
        (Indonesian, "Anak-anak, rumahnya, bukuku, pertanyaannya."),
        (Czech, "Řekl bych, že ne-li, česko-slovenský, NEJKRÁSNĚJŠÍ."),
        // Talk, short forms and what many words can become.
        (German, "Hab’ ich’s nicht gesagt? Wie geht’s? Er hat ’ne Idee, ’nen Plan. Ich könnt’ schwören."),
        (German, "Toms Auto, rübergehen, runtergefallen, usw. bzw. Dr. Weiß. Hm, hmm, pst, psst."),
        (
            Spanish,
            "¿Podés venir? Vámonos, permítame, hagámoslo, confesarlo, diciéndole, dárselo, Uds. y Sra. Gil.",
        ),
        (Spanish, "Gatito, niñita, golpecitos, poquito, cariñito, dignísimo, tristísimo."),
        (Portuguese, "Rapazinhos, devagarzinho, belíssima, Sr. e Sra. Lima."),
        (Greek, "Στ’ αλήθεια, είν’ εδώ, να ’ρθεις, να ’χω, φέρ’ το, πάρ’ το, κ.λπ."),
        (Russian, "Умён, впечатлён, изумлён."),
        (Norwegian, "Soveromsdøren, soveromsdøra."),
        (Hindi, "जानेवाला, करनेवाले."),
        (Finnish, "Yht’äkkiä, vaa’an, esim. jne."),
        (Czech, "Např. atd. apod."),
        (Italian, "Il sig. Rossi, il dott. Bianchi, l’avv. Verdi, ecc."),
        (Dutch, "Dhr. en mevr. Jansen, mej. de Vries, bijv. enz."),
        (Swedish, "Kl. sju, dr. Berg, nr. 5."),
        (Romanian, "Dl. și dna. Pop, dr. Pop, nr. 5, str. Lungă, etc."),
        (Indonesian, "Dll. dsb. tsb. dr."),
        (Vietnamese, "Tr. 5, tp. Hồ Chí Minh."),
    ];
    for (lang, text) in right {
        let marked = found(&speller(lang), text, &[]);
        assert!(marked.is_empty(), "{lang:?}: {marked:?}");
    }
    let wrong = [
        (German, "Ich’s geht, gehtt’s", "gehtt’s"),
        (German, "bzw das", "bzw"),
        (Spanish, "mirandolo, mirándolo", "mirandolo"),
        (Spanish, "gattito", "gattito"),
        (Greek, "είνθ’ εδώ", "είνθ"),
        (Russian, "умьён", "умьён"),
        (French, "l’homne", "homne"),
        (Italian, "dell’aqcua", "aqcua"),
        (German, "Haustürschlüsel", "Haustürschlüsel"),
        (Dutch, "keukentaffel", "keukentaffel"),
        (Greek, "σπιτι", "σπιτι"),
        (Vietnamese, "ngưòi", "ngưòi"),
        (Korean, "떠오랐다", "떠오랐다"),
        (Arabic, "المدرصة", "المدرصة"),
    ];
    for (lang, text, word) in wrong {
        assert_eq!(found(&speller(lang), text, &[]), [word], "{lang:?}");
    }
}

/// Old keyboards, other programs and careful hands write the same word with other characters.
#[test]
fn characters_that_only_look_different_make_no_mistakes() {
    use Language::*;
    for (lang, text) in [
        (Romanian, "ŞTIU, ştiinţă, ţară, Ţara, Şcoala."),
        (Dutch, "Ĳsberg, ĳs, tĳd, ĲS."),
        (Arabic, "ٱلكتاب ٱلمدرسة"),
        (Russian, "За\u{301}мок, замо\u{301}к."),
        (French, "E\u{301}cole, mai\u{ad}son, a\u{300} l’e\u{301}cole."),
        (Vietnamese, "Ho\u{300}a bi\u{300}nh."),
        // Another script is not ours to judge.
        (German, "Er sagte слово, λόγος und 言葉."),
    ] {
        assert_eq!(found(&speller(lang), text, &[]), [""; 0], "{lang:?}");
    }
    assert_eq!(found(&speller(Romanian), "ştinţă", &[]), ["ştinţă"]);
    assert_eq!(found(&speller(Dutch), "ĳsbreg", &[]), ["ĳsbreg"]);
}

/// Names bend like other words, but no dictionary knows those of an author.
#[test]
fn names_of_the_book_take_endings() {
    use Language::*;
    let names = [
        (Polish, "Zorbek Elaya", "Zorbka Zorbkowi Zorbkiem Elai Elayą Elayę"),
        (Czech, "Zorbek Elaya", "Zorbka Zorbkovi Zorbkem Elayu Elayou"),
        (Russian, "Зорбек Элайна", "Зорбека Зорбеку Зорбеком Элайны Элайну Элайной"),
        (Ukrainian, "Зорбан Елайна", "Зорбана Зорбанові Зорбаном Елайни Елайну Елайною"),
        (Greek, "Ζόρμπεκος", "Ζόρμπεκου Ζόρμπεκο Ζόρμπεκε"),
        (Finnish, "Elaya Zorbek", "Elayan Elayalle Elayassakin Zorbekin Zorbekille"),
        (German, "Elaya", "Elayas"),
        (Swedish, "Elaya", "Elayas"),
        (Dutch, "Elaya", "Elaya’s Elaya's"),
        (French, "Elaya", "d’Elaya l'Elaya"),
        (Italian, "Elaya", "d’Elaya dell'Elaya"),
        (Portuguese, "Elaya", "d’Elaya n'Elaya"),
        (Romanian, "Zorbek", "Zorbekul Zorbekului"),
        (Indonesian, "Elaya", "Elayanya"),
        (Korean, "엘라야 조르벡", "엘라야는 엘라야에게 조르벡이 조르벡을 조르벡에게는"),
        (Arabic, "زوربك", "وزوربك لزوربك وبزوربك"),
    ];
    for (lang, names, forms) in names {
        let (s, names) = (speller(lang), names.split(' ').collect::<Vec<_>>());
        assert_eq!(found(&s, forms, &names), [""; 0], "{lang:?}");
        assert!(!found(&s, forms, &[]).is_empty(), "{lang:?} knows them anyway");
    }
    assert_eq!(found(&speller(Polish), "Zorbkxa", &["Zorbek"]), ["Zorbkxa"]);
}

#[test]
fn corrections_keep_the_case() {
    use Language::*;
    let first = |lang, word: &str| speller(lang).suggest(word, 5).into_iter().next().unwrap_or_default();
    assert_eq!(first(Spanish, "Corazon"), "Corazón");
    assert_eq!(first(Russian, "СЕРЦЕ"), "СЕРДЦЕ");
    assert_eq!(first(German, "fenser"), "Fenster", "a noun has a capital");
    assert_eq!(first(Dutch, "Ijsbeg"), "IJsberg");
    assert_eq!(first(German, "Haustührschlüssel"), "Haustürschlüssel", "a compound that is in no list");
    assert_eq!(first(French, "l’homne"), "l’homme");
    assert_eq!(first(French, "Soeur"), "Sœur");
    assert_eq!(first(Portuguese, "Derrepente"), "De repente");
    assert_eq!(first(Korean, "몇일"), "며칠");
}

#[test]
fn a_damaged_file_is_refused() {
    let good = file(Language::Spanish).unwrap();
    let is_refused = |bytes: &[u8]| Speller::read(Language::Spanish, bytes).is_broken();
    assert!(!is_refused(&good));
    assert!(is_refused(b"") && is_refused(b"no dictionary") && is_refused(&good[..good.len() / 2]));
    let mut bad = good;
    let middle = bad.len() / 2;
    bad[middle] ^= 0xff;
    assert!(is_refused(&bad));
    let broken = Speller::read(Language::Spanish, &bad);
    assert!(broken.check("corazom") && broken.suggest("corazom", 5).is_empty());
    assert_eq!(broken.memory(), 0);
}

#[test]
fn without_a_file_nothing_is_marked() {
    for lang in [Language::Japanese, Language::Chinese] {
        assert_eq!(place(lang), Place::Nowhere);
        assert!(!Speller::new(lang).is_ready() && Speller::new(lang).check("xyzw"));
    }
    let waiting = Speller::new(Language::French);
    assert!(!waiting.is_ready() && waiting.check("maisson") && waiting.suggest("maisson", 5).is_empty());
    assert!(speller(Language::French).is_ready() && Speller::new(Language::Turkish).is_ready());
}

/// A paragraph is checked once and the marks are kept, so a page of new text is the worst a frame
/// has to bear. The limits are far above what a slow debug build needs.
#[test]
fn a_page_is_checked_quickly() {
    for lang in with_file() {
        let (s, page) = (speller(lang), ours("pages", lang));
        // The fastest of three: the other tests run at the same time and may take the processor.
        let times = [(); 3].map(|()| {
            let start = Instant::now();
            s.misspelled(&page, &|_| false);
            start.elapsed().as_secs_f64() * 1e3
        });
        let took = times.into_iter().fold(f64::MAX, f64::min);
        assert!(took < 40.0, "{lang:?}: {took} ms, all: {times:?}");
    }
}
