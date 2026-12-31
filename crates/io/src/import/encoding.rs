//! Text files from any editor, as characters.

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

/// UTF-8, UTF-16 or the Turkish Windows encoding (1254).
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
        String::from_utf8_lossy(bytes).into_owned()
    } else {
        bytes.iter().map(|b| windows_1254(*b)).collect()
    }
}

fn windows_1254(b: u8) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', '\u{8e}', '\u{8f}',
        '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', '\u{9e}', 'Ÿ',
    ];
    match b {
        0x80..=0x9F => HIGH[usize::from(b - 0x80)],
        0xD0 => 'Ğ',
        0xDD => 'İ',
        0xDE => 'Ş',
        0xF0 => 'ğ',
        0xFD => 'ı',
        0xFE => 'ş',
        _ => b.into(),
    }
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
}
