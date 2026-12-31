//! What the capitals and signs of a line in a screenplay say.

use super::super::words;

/// Inside and outside, as screenplays shorten them, with accents and case folded.
const PLACES: [&str; 40] = [
    "int",
    "ext",
    "est",
    "ic",
    "dis",
    "innen",
    "aussen",
    "interior",
    "exterior",
    "interieur",
    "exterieur",
    "interno",
    "esterno",
    "wn",
    "wnetrze",
    "pl",
    "plener",
    "sisa",
    "ulko",
    "sisalla",
    "ulkona",
    "binnen",
    "buiten",
    "инт",
    "экст",
    "нат",
    "екст",
    "павильон",
    "натура",
    "εσωτ",
    "εξωτ",
    "εσ",
    "εξ",
    "noi",
    "ngoai",
    "внутри",
    "снаружи",
    "inre",
    "yttre",
    "i",
];
/// How a scene ends or begins, for lines without "to:" at their end.
const CUTS: [&str; 10] = [
    "fade in",
    "fade out",
    "fade to",
    "cut to",
    "smash cut",
    "match cut",
    "dissolve to",
    "kararma",
    "acilma",
    "kesme",
];
/// The same in scripts without capitals, always with a mark or a space behind it.
const EAST: [&str; 8] = ["内景", "外景", "內景", "屋内", "屋外", "داخلي", "خارجي", "실내"];

/// "INT. KITCHEN - DAY", "İÇ/DIŞ ARABA - GECE", "12. EXT. BEACH". In a text that is `known` to be
/// a screenplay, "int. kitchen" is one as well.
pub fn is_scene_heading(line: &str, known: bool) -> bool {
    let line = without_number(line);
    if EAST
        .iter()
        .any(|e| line.strip_prefix(e).is_some_and(|r| r.starts_with([' ', '.', '/', '。', '　', '·', '-'])))
    {
        return true;
    }
    let end = line.find(char::is_whitespace).unwrap_or(line.len());
    // "INT.KITCHEN" and "I/E" are one word.
    let mut first = &line[..end];
    if let Some(dot) = first.rfind('.') {
        first = &first[..dot];
    } else if end == line.len() {
        return false;
    }
    let dotted = line[first.len()..].starts_with('.');
    if line[first.len()..].trim_matches(['.', ' ']).is_empty() {
        return false;
    }
    let mut parts = first.split(['/', '.']).filter(|p| !p.is_empty()).peekable();
    let single = !first.contains('/');
    let names = parts.peek().is_some()
        && parts.all(|p| {
            let p = words::fold(p);
            PLACES.contains(&p.as_str()) && !(single && p == "i") || !single && p == "e"
        });
    let capital = |s: &str| !s.chars().any(char::is_lowercase);
    // "Dış kapı" and "Est ce" begin a sentence, "I. Bölüm" a chapter.
    names && if capital(first) { dotted || capital(line) } else { known && dotted }
}

/// A line in capitals, maybe with "(V.O.)" behind it, that names who speaks.
pub fn is_speaker(line: &str) -> bool {
    let name = line.split(['(', '（']).next().unwrap_or("").trim_end_matches('^').trim();
    name.chars().count() <= 50 && name.starts_with(char::is_alphanumeric) && is_shouted(name)
}

/// "CUT TO:", "FADE OUT."
pub fn is_transition(line: &str) -> bool {
    let key = words::fold(line.trim_end_matches(['.', ':']));
    is_shouted(line) && (line.ends_with(':') || CUTS.iter().any(|c| key.starts_with(c)))
}

fn is_shouted(s: &str) -> bool {
    s.chars().any(char::is_uppercase) && !s.chars().any(char::is_lowercase)
}

/// A scene heading without the number of the scene, which the app counts itself: `#12A#` at the
/// end.
pub fn without_mark(line: &str) -> &str {
    let line = line.trim();
    if let Some((words, number)) = line.strip_suffix('#').and_then(|l| l.rsplit_once('#'))
        && !words.trim().is_empty()
        && number.contains(|c: char| c.is_ascii_digit())
        && number.chars().all(|c| c.is_ascii_alphanumeric() || "-.".contains(c))
    {
        return words.trim();
    }
    line
}

/// Also without "12." in front and maybe "12" at the end, as on paper.
pub fn without_number(line: &str) -> &str {
    let whole = line.trim();
    let line = without_mark(whole);
    if line.len() < whole.len() {
        return line;
    }
    let Some((number, rest)) = line.split_once([' ', '\t']) else { return line };
    let digits = number.trim_end_matches('.');
    let letters = digits.trim_start_matches(|c: char| c.is_ascii_digit());
    if letters.len() == digits.len() || letters.len() > 1 {
        return line;
    }
    let rest = rest.trim();
    rest.strip_suffix(digits).filter(|r| r.ends_with([' ', '\t'])).map_or(rest, str::trim_end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_of_scenes() {
        for line in [
            "INT. KITCHEN - DAY",
            "EXT. BEACH",
            "INT./EXT. CAR - NIGHT",
            "INT/EXT CAR",
            "I/E. CAR",
            "INT. Kitchen",
            "İÇ. MUTFAK - GECE",
            "DIŞ - SOKAK",
            "İÇ/DIŞ ARABA - GECE",
            "12. INT. KITCHEN",
            "12A EXT. BEACH 12A",
            "INNEN. KÜCHE - TAG",
            "ИНТ. КУХНЯ - ДЕНЬ",
            "内景 厨房 - 日",
        ] {
            assert!(is_scene_heading(line, false), "{line}");
        }
        for line in [
            "int. kitchen",
            "Dış kapı açıldı.",
            "INT",
            "INT.",
            "INTERNATIONAL WATERS",
            "I. BÖLÜM",
            "I AM HERE",
            "Est. 1920",
            "",
            "12",
            "İçeri girdi.",
        ] {
            assert!(!is_scene_heading(line, false), "{line}");
        }
        assert!(is_scene_heading("int. kitchen", true) && is_scene_heading("İç. Mutfak", true));
        assert!(!is_scene_heading("Dış kapı açıldı.", true) && !is_scene_heading("I. Bölüm", true));
    }

    #[test]
    fn numbers_of_scenes_go() {
        for (line, want) in [
            ("INT. KITCHEN #12A#", "INT. KITCHEN"),
            ("12. INT. KITCHEN", "INT. KITCHEN"),
            ("12 INT. KITCHEN 12", "INT. KITCHEN"),
            ("INT. ROOM 12", "INT. ROOM 12"),
            ("12 INT. ROOM 112", "INT. ROOM 112"),
            ("#12#", "#12#"),
            ("INT. HOUSE #1-A.#", "INT. HOUSE"),
            ("INT. HOUSE #Işık#", "INT. HOUSE #Işık#"),
        ] {
            assert_eq!(without_number(line), want);
        }
    }

    #[test]
    fn speakers_and_transitions() {
        for name in ["ELİF", "ELİF (V.O.)", "MAN #2", "R2D2 ^", "ANNE (dışarıdan)", "IŞIK (CONT’D)"] {
            assert!(is_speaker(name), "{name}");
        }
        for line in ["Elif", "23", "(ELİF)", "", "“DUR!”", "…"] {
            assert!(!is_speaker(line), "{line}");
        }
        for line in ["CUT TO:", "FADE OUT.", "KARARMA", "KESME:", "SCHNITT:"] {
            assert!(is_transition(line), "{line}");
        }
        assert!(!is_transition("Cut to:") && !is_transition("HE RUNS."));
    }
}
