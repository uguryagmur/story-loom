//! Text files from any editor, as characters.

use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::{Encoding, WINDOWS_1250, WINDOWS_1252, WINDOWS_1254};

/// Text in UTF-16, with a mark at the start or recognised by its many zero bytes.
pub fn utf16(bytes: &[u8]) -> Option<String> {
    let zeros = |odd: usize| {
        let sample = &bytes[..bytes.len().min(2000)];
        sample.len() > 3 && sample.iter().skip(odd).step_by(2).filter(|b| **b == 0).count() * 3 > sample.len()
    };
    let little = match bytes {
        [0xFF, 0xFE, ..] => true,
        [0xFE, 0xFF, ..] => false,
        _ if zeros(1) => true,
        _ if zeros(0) => false,
        _ => return None,
    };
    let units = bytes.as_chunks::<2>().0.iter();
    let units = units.map(|b| if little { u16::from_le_bytes(*b) } else { u16::from_be_bytes(*b) });
    let text = char::decode_utf16(units).map(|c| c.unwrap_or('\u{FFFD}'));
    Some(text.skip_while(|c| *c == '\u{FEFF}').collect())
}

/// UTF-8, UTF-16 or one of the encodings that each language had before, guessed from the bytes.
pub fn decode(bytes: &[u8]) -> String {
    if let Some(s) = utf16(bytes) {
        return s;
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.into();
    }
    // A few broken bytes do not make a UTF-8 file a Windows file.
    let (mut good, mut bad) = (0, 0);
    for chunk in bytes.utf8_chunks() {
        good += chunk.valid().chars().filter(|c| !c.is_ascii()).count();
        bad += usize::from(!chunk.invalid().is_empty());
    }
    if good > bad {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let turkish = WINDOWS_1254.decode_without_bom_handling(bytes).0;
    if is_turkish(&turkish) && !is_icelandic(&turkish) {
        // Two places are empty in this encoding, and what stands there would vanish as a control character.
        return turkish.replace('\u{8e}', "Ž").replace('\u{9e}', "ž");
    }
    let encoding = guess(bytes);
    let text = encoding.decode_without_bom_handling(bytes).0;
    let western = encoding == WINDOWS_1252
        || encoding == WINDOWS_1254
        || encoding == WINDOWS_1250 && !is_central(&text);
    if !western {
        return text.into_owned();
    }
    // The Turkish encoding differs in Ž and ž, which it does not have, and in six letters: those of
    // Turkish names, or those of Icelandic.
    if turkish.contains(['\u{8e}', '\u{9e}']) || is_icelandic(&turkish) {
        return WINDOWS_1252.decode_without_bom_handling(bytes).0.into_owned();
    }
    turkish.into_owned()
}

fn guess(bytes: &[u8]) -> &'static Encoding {
    let mut detector = EncodingDetector::new(Iso2022JpDetection::Deny);
    detector.feed(bytes, true);
    detector.guess(None, Utf8Detection::Deny)
}

/// Whether the letters beyond ASCII are those of Turkish. In another encoding, they are a mixture.
fn is_turkish(text: &str) -> bool {
    let (mut own, mut shared, mut others) = (0, 0, 0);
    for c in text.chars().filter(|c| !c.is_ascii()) {
        match c {
            'ğ' | 'ı' | 'ş' | 'Ğ' | 'İ' | 'Ş' => own += 1,
            'ç' | 'ö' | 'ü' | 'Ç' | 'Ö' | 'Ü' | 'â' | 'î' | 'û' | 'Â' | 'Î' | 'Û' => shared += 1,
            '‘' | '’' | '“' | '”' | '–' | '—' | '…' | '•' | '€' | '«' | '»' | '\u{a0}' => {
            }
            _ => others += 1,
        }
    }
    own > 0 && others * 10 <= own + shared
}

/// Whether a text read as one from Central Europe is one. The à, å and ï of the West become letters
/// that are rare there.
fn is_central(text: &str) -> bool {
    let count = |letters: &[char]| text.matches(letters).count();
    let accents = text.chars().filter(|c| c.is_alphabetic() && !c.is_ascii()).count();
    count(&['ŕ', 'ĺ', 'ď']) * 8 <= accents || count(&['ě', 'ř']) > 0
}

/// Whether the ğ of a text read as Turkish is the ð of Icelandic, which often follows a consonant.
fn is_icelandic(text: &str) -> bool {
    let (mut all, mut icelandic) = (0, 0);
    let mut before = ' ';
    for c in text.chars().flat_map(char::to_lowercase) {
        if c == 'ğ' {
            all += 1;
            icelandic += usize::from(before.is_ascii_alphabetic() && !"aeiou".contains(before));
        }
        before = c;
    }
    icelandic * 10 > all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_in_every_encoding() {
        let s = "Şişli'de ığüöç İĞ “dur” – 3 €";
        let mut bom = vec![0xEF, 0xBB, 0xBF];
        bom.extend(s.as_bytes());
        let le: Vec<u8> = s.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let be: Vec<u8> =
            "\u{FEFF}".encode_utf16().chain(s.encode_utf16()).flat_map(u16::to_be_bytes).collect();
        let windows = b"\xDEi\xFEli'de \xFD\xF0\xFC\xF6\xE7 \xDD\xD0 \x93dur\x94 \x96 3 \x80";
        for bytes in [s.as_bytes(), &bom, &[&[0xFF, 0xFE], &le[..]].concat(), &be, windows] {
            assert_eq!(decode(bytes), s);
        }
    }

    #[test]
    fn utf16_without_a_mark() {
        let bytes: Vec<u8> = "Ela güldü.".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(decode(&bytes), "Ela güldü.");
    }

    #[test]
    fn one_broken_byte_does_not_spoil_the_rest() {
        assert_eq!(decode(b"\xC5\x9Fi\xC5\x9F \xFF \xC4\x9F"), "şiş \u{FFFD} ğ");
        assert_eq!(decode(b""), "");
        assert_eq!(decode(&[0xFF, 0xFE, 0x41]), "");
    }

    /// Which of two neighbours it is shows in the letters that only one of them has.
    #[test]
    fn letters_decide_between_the_encodings_of_the_west() {
        for (encoding, text) in [
            (WINDOWS_1252, "Il lisait Žižek à côté."),
            (WINDOWS_1252, "Il lisait Žižek près de Seyðisfjörður, là où il était né."),
            (
                WINDOWS_1252,
                "Der alte Fischer las Žižek am Fenster. „Es ist spät“, sagte er müde und schloß die Tür.",
            ),
            (WINDOWS_1252, "El señor leía a Žižek. —¿Dónde estás, niña? —preguntó—. ¡Mañana será tarde!"),
            (WINDOWS_1252, "He read Žižek in the café. “It’s late,” said the naïve boy."),
            (
                WINDOWS_1252,
                "Hann stóð við gluggann og horfði á hafið. Það var orðið seint, þreyttur maður og ský.",
            ),
            (WINDOWS_1252, "Þórður stand müde am Fenster und blickte über die Dächer von Seyðisfjörður."),
            (
                WINDOWS_1254,
                "Şule était très fatiguée après l’été passé là-bas. « Où est Işık ? » demanda Doğan.",
            ),
            (
                WINDOWS_1254,
                "Işık stand müde am Fenster in Beyoğlu. „Es ist spät“, sagte Şule und schloß die Tür.",
            ),
            (WINDOWS_1254, "Işık miró el mar. —¿Dónde estás, niña? —preguntó Şule—. ¡Mañana será tarde!"),
            (WINDOWS_1254, "Ayşe sat in the café. “It’s late,” said Işık, naïve as ever, and left Beyoğlu."),
        ] {
            let (bytes, _, lost) = encoding.encode(text);
            assert!(!lost, "{text}");
            assert_eq!(decode(&bytes), text, "{}", encoding.name());
        }
        // A sign that is none in Turkish does not make the rest foreign.
        let bytes = b"\xDEi\xFEli'de \x9E \xFD\xF0\xFC\xF6\xE7 \xDD\xD0 g\xFCn\xFC";
        assert_eq!(decode(bytes), "Şişli'de ž ığüöç İĞ günü");
    }

    /// A few lines as a novel has them, in the encoding of old Windows or DOS files.
    #[test]
    fn every_language_has_an_old_encoding() {
        use encoding_rs::*;
        const TEXTS: [(&Encoding, &str); 21] = [
            (
                WINDOWS_1250,
                "Kapitola první\n\nStarý námořník stál u okna a díval se na moře. „Už je pozdě,“ řekl tiše.",
            ),
            (
                WINDOWS_1250,
                "Rozdział pierwszy\n\nStary rybak stał przy oknie i patrzył na morze. „Już późno” – powiedział cicho.",
            ),
            (
                ISO_8859_2,
                "Rozdział pierwszy\n\nŚwiatło gasło. Stary rybak stał przy oknie i patrzył na morze, gdzieś daleko płynął statek.",
            ),
            (
                WINDOWS_1250,
                "Capitolul întâi\n\nBătrânul pescar stătea la fereastră şi privea marea. Aşa începe toată povestea, într-o noapte lungă.",
            ),
            (
                WINDOWS_1251,
                "Глава первая\n\nСтарый рыбак стоял у окна и смотрел на море. «Уже поздно», — сказал он.",
            ),
            (KOI8_R, "Глава первая\n\nСтарый рыбак стоял у окна и смотрел на море. Уже поздно, сказал он."),
            (
                WINDOWS_1251,
                "Розділ перший\n\nСтарий рибалка стояв біля вікна й дивився на море. «Вже пізно», — сказав він, і її серце стиснулося.",
            ),
            (
                WINDOWS_1253,
                "Κεφάλαιο πρώτο\n\nΟ γέρος ψαράς στεκόταν στο παράθυρο και κοίταζε τη θάλασσα. «Είναι αργά», είπε.",
            ),
            (
                WINDOWS_1256,
                "الفصل الأول\n\nوقف الصياد العجوز عند النافذة ونظر إلى البحر. قال بهدوء: لقد تأخر الوقت.",
            ),
            (SHIFT_JIS, "第一章\n\n年老いた漁師は窓辺に立ち、海を見ていた。「もう遅い」と彼は静かに言った。"),
            (EUC_JP, "第一章\n\n年老いた漁師は窓辺に立ち、海を見ていた。「もう遅い」と彼は静かに言った。"),
            (GB18030, "第一章\n\n老渔夫站在窗前,望着大海。“已经很晚了,”他轻声说。"),
            (BIG5, "第一章\n\n老漁夫站在窗前,望著大海。「已經很晚了,」他輕聲說。"),
            (EUC_KR, "제1장\n\n늙은 어부는 창가에 서서 바다를 바라보았다. 이미 늦었다고 그는 조용히 말했다."),
            (
                WINDOWS_1252,
                "Erstes Kapitel\n\nDer alte Fischer stand am Fenster. „Es ist spät“, sagte er müde und schloß die Tür.",
            ),
            (
                WINDOWS_1252,
                "Chapitre premier\n\nLe vieux pêcheur était à la fenêtre. « Où étais-tu ? » demanda-t-il, déçu. Ça ne va pas.",
            ),
            (
                WINDOWS_1252,
                "Capítulo primero\n\nEl pescador miró el mar. —¿Dónde estás, niña? —preguntó—. ¡Mañana será tarde!",
            ),
            (
                WINDOWS_1252,
                "Primeira parte\n\nO pescador não dormia. A manhã chegou então, e a solidão também, com as canções do mar.",
            ),
            (
                WINDOWS_1252,
                "Ensimmäinen luku\n\nVanha kalastaja seisoi ikkunassa. ”On jo myöhä”, hän sanoi hiljaa ja lähti yöhön.",
            ),
            (
                WINDOWS_1252,
                "Første kapittel\n\nDen gamle fiskeren sto ved vinduet og så på sjøen. «Det er for sent», sa han på øya.",
            ),
            (
                WINDOWS_1254,
                "Birinci bölüm\n\nYaşlı balıkçı pencerede durmuş, denize bakıyordu. “Artık çok geç,” dedi café’de.",
            ),
        ];
        for (encoding, text) in TEXTS {
            let (bytes, _, lost) = encoding.encode(text);
            assert!(!lost, "{text}");
            assert_eq!(decode(&bytes), text, "{}", encoding.name());
            let long = text.repeat(20);
            assert_eq!(decode(&encoding.encode(&long).0), long, "{}", encoding.name());
        }
    }
}
