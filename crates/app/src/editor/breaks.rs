//! Where a line may end.

use crate::fonts::{is_hangul, is_wide};

/// May not begin a line of Chinese or Japanese.
const NOT_FIRST: &str = "、。，．・：；？！‼⁇⁈⁉゛゜ヽヾゝゞ々〻ー～〜‐–—―‥…”’）〕］｝〉》」』】〙〗｠»°′″℃％‰%,.:;!?)]}\
                         ァィゥェォッャュョヮヵヶぁぃぅぇぉっゃゅょゎゕゖㇰㇱㇲㇳㇴㇵㇶㇷㇸㇹㇺㇻㇼㇽㇾㇿ｡｣､･ｰﾞﾟ";
/// May not end one.
const NOT_LAST: &str = "“‘（〔［｛〈《「『【〘〖｟«([{｢￥＄￡$£¥";

/// Chinese and Japanese characters, between which a line may end without a space.
pub fn stands_alone(c: char) -> bool {
    is_wide(c) && !is_hangul(c)
}
pub fn is_space(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{A0}' | '\u{202F}' | '\u{2007}')
}

/// Whether a line may end between `a` and `b`; `before` is in front of them.
pub fn can_break(before: char, a: char, b: char) -> bool {
    let opens = b.is_alphanumeric() || matches!(b, '“' | '‘' | '"' | '(');
    match a {
        _ if is_space(b) => false,
        _ if is_space(a) => true,
        _ if stands_alone(a) || stands_alone(b) => {
            !NOT_FIRST.contains(b) && !NOT_LAST.contains(a) && !matches!(a, '\u{A0}' | '\u{202F}')
        }
        '-' | '–' | '/' => before.is_alphabetic() && b.is_alphabetic(),
        '—' | '…' => opens && !is_space(before),
        _ => false,
    }
}

/// Whether a justified line may be stretched behind `a`.
pub fn can_stretch(a: char, b: char) -> bool {
    a == ' ' || (stands_alone(a) && stands_alone(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text with a stroke wherever a line may end.
    fn chances(text: &str) -> String {
        let chars: Vec<char> = text.chars().collect();
        let mut out = String::new();
        for (i, c) in chars.iter().enumerate() {
            if i > 0 && can_break(if i > 1 { chars[i - 2] } else { ' ' }, chars[i - 1], *c) {
                out.push('|');
            }
            out.push(*c);
        }
        out
    }

    #[test]
    fn lines_end_where_each_script_wants_it() {
        for text in [
            "Bir |iki—|üç, |deniz-|altı |(beş)",
            // Japanese: not before 。、」ー and small kana, not behind 「.
            "「赤|い|灯|台」、|と|書|い|て|あっ|た。",
            "コー|ヒー|を|『二|杯』|も！？",
            // Chinese quotes are not wide by themselves; pairs of dots and dashes stay together.
            "他|说：|“灯|塔|的|钥|匙”。",
            "灯|塔……|她|想——|不。",
            // Korean only at spaces, also beside punctuation.
            "그녀는 |등대의 |열쇠를 |“보았다”. |그리고",
            // A foreign word or a number stays in one piece.
            "彼|女|は|Ela|と|2027|年",
            "وجدت |المفتاح، |ثم |ضحكت.",
            "उसने |चाबी |देखी। |फिर",
        ] {
            let plain = text.replace('|', "");
            assert_eq!(chances(&plain), text);
        }
    }
}
