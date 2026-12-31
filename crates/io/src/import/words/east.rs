//! Headings of Chinese, Japanese and Korean, which have no spaces: 第三章, 第3話　海, 제3장, 3장.

use super::{Apart, Heading, Kind, fold, is_separator, is_spaceless, squeeze};

const CHAPTER: [char; 9] = ['章', '回', '话', '話', '节', '節', '장', '화', '회'];
const PART: [char; 10] = ['部', '編', '编', '篇', '卷', '巻', '册', '冊', '부', '권'];
/// With a title behind them.
const NAMED: [&str; 14] = [
    "序章",
    "終章",
    "终章",
    "最終章",
    "最终章",
    "尾声",
    "尾聲",
    "楔子",
    "引子",
    "幕間",
    "幕间",
    "プロローグ",
    "エピローグ",
    "インターミッション",
];
/// Only if there is nothing else in the line.
const ALONE: [&str; 20] = [
    "序",
    "序言",
    "序文",
    "前言",
    "引言",
    "はじめに",
    "まえがき",
    "前書き",
    "おわりに",
    "あとがき",
    "後書き",
    "后记",
    "後記",
    "跋",
    "致谢",
    "致謝",
    "謝辞",
    "作者的话",
    "番外",
    "番外編",
];

fn digit(c: char) -> Option<u32> {
    Some(match c {
        '〇' | '零' => 0,
        '一' | '壱' | '壹' | '일' => 1,
        '二' | '两' | '兩' | '弐' | '贰' | '이' => 2,
        '三' | '参' | '叁' | '삼' => 3,
        '四' | '사' => 4,
        '五' | '오' => 5,
        '六' | '육' | '륙' => 6,
        '七' | '칠' => 7,
        '八' | '팔' => 8,
        '九' | '구' => 9,
        _ => return None,
    })
}
fn power(c: char) -> Option<u32> {
    Some(match c {
        '十' | '拾' | '십' => 10,
        '百' | '백' => 100,
        '千' | '천' => 1000,
        _ => return None,
    })
}

/// The number at the start of a text and what follows: 三, 十二, 二〇, 一百零三, 12, Ⅲ.
fn number(s: &str) -> Option<(u32, &str)> {
    let end = |is: &dyn Fn(char) -> bool| s.find(|c| !is(c)).unwrap_or(s.len());
    let digits = end(&|c| matches!(c, '0'..='9' | '０'..='９'));
    if digits > 0 {
        let value = fold(&s[..digits]).parse().ok().filter(|n| *n < 10_000)?;
        return Some((value, &s[digits..]));
    }
    let roman = end(&|c| matches!(c, 'I' | 'V' | 'X' | '\u{2160}'..='\u{2169}'));
    if roman > 0 {
        return Some((super::roman(&fold(&s[..roman]))?, &s[roman..]));
    }
    let end = end(&|c| digit(c).or(power(c)).is_some());
    let written = &s[..end];
    if written.is_empty() || written.chars().count() > 8 {
        return None;
    }
    let value = if written.chars().any(|c| power(c).is_some()) {
        let (mut sum, mut open) = (0, None);
        for c in written.chars() {
            match power(c) {
                Some(p) => sum += open.take().unwrap_or(1) * p,
                None => open = digit(c).filter(|d| *d > 0),
            }
        }
        sum + open.unwrap_or(0)
    } else {
        written.chars().take(4).fold(0, |sum, c| sum * 10 + digit(c).unwrap_or(0))
    };
    Some((value, &s[end..]))
}

fn is_open(c: char) -> bool {
    c.is_whitespace() || is_separator(c) || matches!(c, '【' | '《' | '「' | '『' | '〈' | '（')
}

/// "第三章の終わり" and "제3장은" are about a chapter.
fn is_particle(c: char) -> bool {
    "はのでがをにともへやまか的里裡中是了就和与與在讲講写寫、，。！？」』”".contains(c)
        || ('\u{ac00}'..='\u{d7a3}').contains(&c)
}

/// The title behind the sign for a chapter: how it is written, and whether nothing parts them.
fn title(rest: &str) -> Option<(String, bool)> {
    let close = |c: char| c.is_whitespace() || is_separator(c) || matches!(c, '】' | '》' | '〉');
    let title = rest.trim_start_matches(close).trim_end_matches(|c| close(c) && c != '）');
    let loose = rest.chars().next().is_some_and(|c| !is_open(c) && !close(c));
    if loose && rest.starts_with(is_particle) || title.chars().count() > 40 {
        return None;
    }
    Some((squeeze(title), loose))
}

pub fn heading(line: &str) -> Option<Heading> {
    let line = line.trim_matches(|c: char| {
        c.is_whitespace() || is_separator(c) || matches!(c, '【' | '】' | '《' | '》' | '〈' | '〉')
    });
    if !line.chars().next().is_some_and(|c| is_spaceless(c) || is_hangul(c) || c.is_numeric()) {
        return None;
    }
    let made = |kind, number, title: String, loose| Heading {
        kind,
        number,
        title,
        loose,
        comma: false,
        apart: if loose { Apart::Neighbour } else { Apart::Always },
    };
    if ALONE.contains(&line) {
        return Some(made(Kind::Named, None, line.into(), true));
    }
    if let Some(rest) = NAMED.iter().find_map(|n| line.strip_prefix(n)) {
        let whole = rest.is_empty() || rest.starts_with(is_open);
        return whole.then(|| made(Kind::Named, None, squeeze(line), false));
    }
    let kind =
        |c: char| CHAPTER.contains(&c).then_some(Kind::Chapter).or(PART.contains(&c).then_some(Kind::Part));
    // 卷三
    if let Some(rest) = line.strip_prefix(['卷', '巻']) {
        let (value, rest) = number(rest.trim_start())?;
        let (title, loose) = title(rest)?;
        return (!loose).then(|| made(Kind::Part, Some(value), title, false));
    }
    let counted = line.strip_prefix(['第', '제']);
    let (value, rest) = number(counted.unwrap_or(line).trim_start())?;
    let rest = rest.trim_start();
    let sign = rest.chars().next()?;
    let kind = kind(sign)?;
    // "3장" are also three sheets, and 三回 is three times.
    let bare = counted.is_none();
    if bare && !(matches!(sign, '章' | '장' | '화' | '부') && line.starts_with(char::is_numeric)) {
        return None;
    }
    let after = &rest[sign.len_utf8()..];
    let (title, mut loose) = title(after)?;
    let marked = after.trim_start().starts_with(is_separator);
    loose |= bare && !title.is_empty() && !marked;
    Some(made(kind, Some(value), title, loose))
}

fn is_hangul(c: char) -> bool {
    ('\u{ac00}'..='\u{d7a3}').contains(&c)
}

/// "三" or "三、海" on a line: the number and the title.
pub fn numbered(line: &str) -> Option<(u32, String)> {
    let line = line.trim_matches(|c: char| c.is_whitespace() || is_separator(c));
    let (value, rest) = number(line).filter(|_| line.starts_with(is_spaceless))?;
    let apart = rest.is_empty() || rest.starts_with(is_separator);
    let (title, _) = title(rest).filter(|_| apart && (1..=300).contains(&value))?;
    Some((value, title))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapters() {
        for (line, number, title) in [
            ("第三章", 3, ""),
            ("第3章", 3, ""),
            ("第１２章　海", 12, "海"),
            ("第二十一章：海", 21, "海"),
            ("第一百零三回 风雪", 103, "风雪"),
            ("第二〇章", 20, ""),
            ("第Ⅲ章", 3, ""),
            ("【第十話】", 10, ""),
            ("第 5 章 「海」", 5, "「海」"),
            ("제3장", 3, ""),
            ("제 3 장 바다", 3, "바다"),
            ("제이십일장", 21, ""),
            ("3장", 3, ""),
            ("3장. 바다", 3, "바다"),
        ] {
            let h = heading(line).unwrap_or_else(|| panic!("{line}"));
            let found = (h.kind, h.number, h.title.as_str(), h.loose);
            assert_eq!(found, (Kind::Chapter, Some(number), title, false), "{line}");
        }
        for line in ["第二部", "第二卷", "卷二", "제2부", "第2巻"] {
            let h = heading(line).unwrap_or_else(|| panic!("{line}"));
            assert_eq!((h.kind, h.number), (Kind::Part, Some(2)), "{line}");
        }
        for line in ["序章", "エピローグ", "終章　海", "尾声", "后记", "あとがき"] {
            assert_eq!(heading(line).unwrap().kind, Kind::Named, "{line}");
        }
        assert!(heading("第一章初见").unwrap().loose);
        assert!(heading("3장 바다").unwrap().loose);
    }

    #[test]
    fn sentences() {
        for line in [
            "第三章の終わりに彼は死んだ。",
            "第三章是最长的。",
            "제3장은 길었다.",
            "三回も言った。",
            "3회 했다.",
            "一人の男がいた。",
            "第三の男",
            "序章に戻る",
            "二部屋ある",
            "",
        ] {
            assert_eq!(heading(line), None, "{line}");
        }
        assert_eq!(numbered("三"), Some((3, String::new())));
        assert_eq!(numbered("十二、海"), Some((12, "海".into())));
        assert_eq!(numbered("一人の男"), None);
    }
}
