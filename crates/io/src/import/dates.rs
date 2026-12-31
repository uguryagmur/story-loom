//! Dates the author wrote in her own words, compared well enough to see how a table is sorted.

mod calendars;

use super::words::{fold, is_spaceless, tokens};
use calendars::Calendar;
use loom_core::Language;
use std::borrow::Cow;

/// How months begin in English and Turkish.
const MONTHS: [[&str; 2]; 12] = [
    ["jan", "oca"],
    ["feb", "sub"],
    ["mar", "mart"],
    ["apr", "nis"],
    ["may", "mayis"],
    ["jun", "haz"],
    ["jul", "tem"],
    ["aug", "agu"],
    ["sep", "eyl"],
    ["oct", "eki"],
    ["nov", "kas"],
    ["dec", "ara"],
];
/// Year, month, day, minutes. Sorts like time; "Day 2" and "2. Gün" count from the year 0.
pub type Key = [u32; 4];

/// Reads "1943-05-03", "3.5.1943 14:30", "3 Mayıs 1943", "May 1943", "1943", "Day 2", "2. Hafta".
/// "1943年5月3日" and "3 tháng 5 năm 1943" say what each number is.
pub fn key(s: &str, month_first: bool) -> Option<Key> {
    let s = &*east(s);
    let t = tokens(s);
    let mut month = None;
    let mut unit = None;
    let mut minutes = 0;
    let mut numbers: Vec<(u32, usize)> = vec![];
    let mut skip = false;
    for (i, token) in t.iter().enumerate() {
        if std::mem::take(&mut skip) {
            continue;
        }
        let w = token.word.as_str();
        if let Ok(n) = w.parse::<u32>() {
            let clock = t.get(i + 1).filter(|next| s[token.at.end..next.at.start] == *":");
            match clock.and_then(|next| next.word.parse::<u32>().ok()) {
                Some(m) if n < 24 && m < 60 => {
                    minutes = n * 60 + m;
                    skip = true;
                }
                _ => numbers.push((n, w.len())),
            }
        } else if let Some(m) = month_of(w) {
            month = month.or(Some(m + 1));
        } else {
            unit = unit.or(calendars::unit(w));
        }
    }
    let is_year = |(n, digits): &(u32, usize)| *digits > 2 && *n < 10_000;
    if let Some(m) = month {
        let year = numbers.iter().find(|n| is_year(n)).map_or(0, |n| n.0);
        let day = numbers.iter().find(|n| !is_year(n) && n.0 <= 31).map_or(0, |n| n.0);
        return Some([year, m, day, minutes]);
    }
    let sane = |y, m, d| (m <= 12 && d <= 31).then_some([y, m, d, minutes]);
    match (&numbers[..], unit) {
        ([(n, _)], Some(0)) => Some([*n, 0, 0, minutes]),
        ([(n, _)], Some(days)) => Some([0, 0, n.checked_mul(days)?, minutes]),
        ([y, m, d], None) if is_year(y) => sane(y.0, m.0, d.0),
        ([a, b, y], None) => {
            if month_first {
                sane(y.0, a.0, b.0)
            } else {
                sane(y.0, b.0, a.0)
            }
        }
        ([m, y], None) if is_year(y) => sane(y.0, m.0, 0),
        ([y], None) if is_year(y) => Some([y.0, 0, 0, minutes]),
        ([d], None) => Some([0, 0, d.0, minutes]),
        _ => None,
    }
}

fn month_of(word: &str) -> Option<u32> {
    let own = || MONTHS.iter().position(|m| m.iter().any(|n| word.starts_with(n) && word.len() < 10));
    // The whole name first: "marraskuu" is November in Finnish.
    calendars::month(word).or_else(|| own().map(|m| m as u32)).or_else(|| calendars::shortened_month(word))
}

/// Dates of Chinese, Japanese, Korean and Vietnamese with signs between the numbers.
fn east(s: &str) -> Cow<'_, str> {
    let digit = |c: char| c.is_ascii_digit() || ('０'..='９').contains(&c);
    // The number before a sign, and where the sign ends.
    let before = |signs: &[char]| {
        let (at, sign) = s.char_indices().find(|(_, c)| signs.contains(c))?;
        let number = s[..at].trim_end().rsplit(|c| !digit(c)).next().filter(|n| !n.is_empty())?;
        Some((fold(number), at + sign.len_utf8()))
    };
    if let Some((month, end)) = before(&['月', '월']) {
        let (year, _) = before(&['年', '년']).unwrap_or(("0".into(), 0));
        let (day, end) = before(&['日', '号', '號', '일']).unwrap_or(("0".into(), end));
        return format!("{year:0>4}-{month}-{day} {}", &s[end..]).into();
    }
    if s.contains(|c| is_spaceless(c) || ('가'..='힣').contains(&c)) {
        // "2日" is a number and a word.
        let mut out = String::new();
        for c in s.chars() {
            if out.chars().next_back().is_some_and(|last| digit(last) != digit(c)) {
                out.push(' ');
            }
            out.push(c);
        }
        return out.into();
    }
    if !s.contains(['t', 'T']) {
        return s.into();
    }
    let lower = s.to_lowercase();
    let after = |word: &str| -> Option<u32> {
        let rest = lower.split_once(word)?.1.trim_start();
        rest[..rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len())].parse().ok()
    };
    if let Some(month) = after("tháng").filter(|m| (1..=12).contains(m)) {
        let before = lower.split_once("tháng").map_or("", |l| l.0);
        let day: String = before.chars().filter(char::is_ascii_digit).collect();
        let day = if day.is_empty() { "0" } else { &day };
        return format!("{}-{month}-{day}", after("năm").map_or("0000".into(), |y| format!("{y:04}"))).into();
    }
    s.into()
}

/// Whether the dates never go back. Unreadable ones are passed over.
pub fn ascending<'a>(dates: impl Iterator<Item = &'a str> + Clone) -> bool {
    [false, true].into_iter().any(|month_first| dates.clone().filter_map(|d| key(d, month_first)).is_sorted())
}

/// A date and time from a cell.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    /// The cell holds a time only.
    pub no_date: bool,
}

impl Moment {
    /// The date in a form that is the same everywhere: 1943-05-03 14:30.
    pub fn plain(&self) -> String {
        let time = if self.second > 0 {
            format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
        } else {
            format!("{:02}:{:02}", self.hour, self.minute)
        };
        let date = format!("{:04}-{:02}-{:02}", self.year, self.month, self.day);
        match (self.no_date, (self.hour, self.minute, self.second) == (0, 0, 0)) {
            (true, _) => time,
            (_, true) => date,
            _ => format!("{date} {time}"),
        }
    }

    fn weekday(&self) -> usize {
        let shift = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4][usize::from(self.month.clamp(1, 12)) - 1];
        let y = usize::from(self.year.max(1)) - usize::from(self.month < 3);
        (y + y / 4 - y / 100 + y / 400 + shift + usize::from(self.day)) % 7
    }

    /// The date as Excel shows it with this format code, for example `d mmmm yyyy`.
    pub fn format(&self, code: &str, language: Language) -> String {
        let language = if code.contains("[$-") { language_of(code) } else { language };
        let names = Calendar::of(language);
        // Three letters are not enough in most languages: "juin" and "juillet".
        let short = matches!(language, Language::EnglishUs | Language::EnglishUk | Language::Turkish);
        let lower = code.to_lowercase();
        let half_day = lower.contains("am/pm");
        let chars: Vec<char> = code.chars().collect();
        let mut out = String::new();
        let mut last = ' ';
        let mut i = 0;
        while let Some(&c) = chars.get(i) {
            let c = c.to_ascii_lowercase();
            let run = chars[i..].iter().take_while(|x| x.eq_ignore_ascii_case(&c)).count();
            let mut used = run;
            let pad = |n: u16| if run > 1 { format!("{n:02}") } else { n.to_string() };
            match c {
                ';' => break,
                '[' => used = chars[i..].iter().position(|c| *c == ']').map_or(1, |p| p + 1),
                '"' => {
                    let text: String = chars[i + 1..].iter().take_while(|c| **c != '"').collect();
                    used = text.chars().count() + 2;
                    out.push_str(&text);
                }
                '\\' => {
                    used = 2;
                    out.extend(chars.get(i + 1));
                }
                '_' | '*' => used = 2,
                '@' => {}
                'y' if run > 2 => out += &format!("{:04}", self.year),
                'y' => out += &format!("{:02}", self.year % 100),
                'd' => {
                    let name = names.day(self.weekday());
                    match run {
                        1 | 2 => out += &pad(self.day.into()),
                        3 if short => out.extend(name.chars().take(3)),
                        _ => out += name,
                    }
                }
                'h' => {
                    let hour = if half_day { (self.hour + 11) % 12 + 1 } else { self.hour };
                    out += &pad(hour.into());
                }
                's' => out += &pad(self.second.into()),
                'm' => {
                    let next = chars[i + run..].iter().find(|c| c.is_alphabetic());
                    let name = names.month(usize::from(self.month.clamp(1, 12)) - 1, last == 'd');
                    match run {
                        1 | 2 if last == 'h' || next.is_some_and(|c| c.eq_ignore_ascii_case(&'s')) => {
                            out += &pad(self.minute.into());
                        }
                        1 | 2 => out += &pad(self.month.into()),
                        3 if short => out.extend(name.chars().take(3)),
                        5 => out.extend(name.chars().take(1)),
                        _ => out += name,
                    }
                }
                'a' if chars[i..].iter().collect::<String>().to_lowercase().starts_with("am/pm") => {
                    used = 5;
                    out += if self.hour < 12 { "AM" } else { "PM" };
                }
                _ => {
                    used = 1;
                    out.extend(chars.get(i));
                }
            }
            if matches!(c, 'y' | 'm' | 'd' | 'h' | 's') {
                last = c;
            }
            i += used;
        }
        out.trim().into()
    }
}

/// The language in a format such as `[$-41F]d mmmm`: the number that Windows gives it, or its code.
fn language_of(code: &str) -> Language {
    use Language::*;
    let name = code.split_once("[$-").map_or("", |c| c.1);
    let name = name.split([']', ',']).next().unwrap_or("");
    let Ok(number) = u32::from_str_radix(name, 16) else {
        return Language::from_locale(name).unwrap_or(EnglishUs);
    };
    // The settings of the computer, whatever they are.
    if matches!(number, 0xF400 | 0xF800) {
        return EnglishUs;
    }
    match number & 0xFF {
        0x01 => Arabic,
        0x04 => Chinese,
        0x05 => Czech,
        0x07 => German,
        0x08 => Greek,
        0x0A => Spanish,
        0x0B => Finnish,
        0x0C => French,
        0x10 => Italian,
        0x11 => Japanese,
        0x12 => Korean,
        0x13 => Dutch,
        0x14 => Norwegian,
        0x15 => Polish,
        0x16 => Portuguese,
        0x18 => Romanian,
        0x19 => Russian,
        0x1D => Swedish,
        0x1F => Turkish,
        0x21 => Indonesian,
        0x22 => Ukrainian,
        0x2A => Vietnamese,
        0x39 => Hindi,
        _ => EnglishUs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_in_many_forms() {
        for (s, k) in [
            ("1943-05-03", [1943, 5, 3, 0]),
            ("3.5.1943 14:30", [1943, 5, 3, 870]),
            ("3 Mayıs 1943", [1943, 5, 3, 0]),
            ("May 3, 1943", [1943, 5, 3, 0]),
            ("AĞUSTOS 1922", [1922, 8, 0, 0]),
            ("1943", [1943, 0, 0, 0]),
            ("Day 2", [0, 0, 2, 0]),
            ("2. Gün", [0, 0, 2, 0]),
            ("2. Hafta", [0, 0, 14, 0]),
            ("Year 3", [3, 0, 0, 0]),
            ("5/1943", [1943, 5, 0, 0]),
        ] {
            assert_eq!(key(s, false), Some(k), "{s}");
        }
        assert_eq!(key("Kış", false), None);
        assert_eq!(key("", false), None);
        assert_eq!(key("99999999999 5 Week 4000000000", false), None);
        assert!(ascending(["1/20/1943", "Kış", "2/3/1943"].into_iter()));
        assert!(!ascending(["Day 2", "Day 1"].into_iter()));
    }

    #[test]
    fn dates_in_every_language() {
        for s in [
            "3. Mai 1943",
            "3 mai 1943",
            "3 de mayo de 1943",
            "3 de maio de 1943",
            "3 maggio 1943",
            "3 mei 1943",
            "3 maj 1943",
            "3. mai 1943",
            "3. toukokuuta 1943",
            "3 maja 1943",
            "3. května 1943",
            "3 Mei 1943",
            "ngày 3 tháng 5 năm 1943",
            "3 Μαΐου 1943",
            "3 мая 1943",
            "3 травня 1943",
            "3 مايو 1943",
            "٣ مايو ١٩٤٣",
            "3 मई 1943",
            "1943년 5월 3일",
            "1943年5月3日",
            "１９４３年５月３日",
            "3 трав. 1943",
        ] {
            assert_eq!(key(s, false), Some([1943, 5, 3, 0]), "{s}");
        }
        for (s, k) in [
            ("2. Tag", [0, 0, 2, 0]),
            ("Semaine 2", [0, 0, 14, 0]),
            ("День 2", [0, 0, 2, 0]),
            ("2日", [0, 0, 2, 0]),
            ("marraskuu 1943", [1943, 11, 0, 0]),
            ("maaliskuu 1943", [1943, 3, 0, 0]),
            ("févr. 1943", [1943, 2, 0, 0]),
            ("tháng 5", [0, 5, 0, 0]),
            ("5月3日", [0, 5, 3, 0]),
            ("1943年5月", [1943, 5, 0, 0]),
            ("1943年", [1943, 0, 0, 0]),
            ("1943년 5월 3일 14:30", [1943, 5, 3, 870]),
        ] {
            assert_eq!(key(s, false), Some(k), "{s}");
        }
        assert_eq!((key("月曜日", false), key("日", false), key("tháng", false)), (None, None, None));
        let m = Moment { year: 1943, month: 5, day: 3, hour: 0, minute: 0, second: 0, no_date: false };
        for (code, language, want) in [
            ("d mmmm yyyy", Language::Russian, "3 мая 1943"),
            ("mmmm yyyy", Language::Russian, "май 1943"),
            ("[$-407]d. mmmm yyyy", Language::EnglishUs, "3. Mai 1943"),
            ("[$-FC19]d mmmm yyyy", Language::EnglishUs, "3 мая 1943"),
            ("[$-pl-PL]dddd, d mmmm", Language::EnglishUs, "poniedziałek, 3 maja"),
            ("[$-F800]dddd", Language::German, "Monday"),
            ("d mmm", Language::French, "3 mai"),
            ("yyyy\"年\"m\"月\"d\"日\"", Language::Japanese, "1943年5月3日"),
        ] {
            assert_eq!(m.format(code, language), want, "{code}");
        }
    }

    #[test]
    fn dates_as_excel_shows_them() {
        let m = Moment { year: 2021, month: 1, day: 1, hour: 15, minute: 4, second: 0, no_date: false };
        for (code, want) in [
            ("d mmmm yyyy", "1 January 2021"),
            ("[$-41F]d mmmm yyyy, dddd;@", "1 Ocak 2021, Cuma"),
            ("dd\\.mm\\.yy", "01.01.21"),
            ("mmm d \"at\" h:mm AM/PM", "Jan 1 at 3:04 PM"),
            ("hh:mm:ss", "15:04:00"),
            ("\"open", "open"),
            ("\\", ""),
            ("[", ""),
        ] {
            assert_eq!(m.format(code, Language::EnglishUs), want, "{code}");
        }
        assert_eq!(m.plain(), "2021-01-01 15:04");
    }
}
