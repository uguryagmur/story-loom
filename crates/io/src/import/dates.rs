//! Dates the author wrote in her own words, compared well enough to see how a table is sorted.

use super::words::tokens;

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
const MONTH_NAMES: [[&str; 2]; 12] = [
    ["January", "Ocak"],
    ["February", "Şubat"],
    ["March", "Mart"],
    ["April", "Nisan"],
    ["May", "Mayıs"],
    ["June", "Haziran"],
    ["July", "Temmuz"],
    ["August", "Ağustos"],
    ["September", "Eylül"],
    ["October", "Ekim"],
    ["November", "Kasım"],
    ["December", "Aralık"],
];
const DAY_NAMES: [[&str; 2]; 7] = [
    ["Sunday", "Pazar"],
    ["Monday", "Pazartesi"],
    ["Tuesday", "Salı"],
    ["Wednesday", "Çarşamba"],
    ["Thursday", "Perşembe"],
    ["Friday", "Cuma"],
    ["Saturday", "Cumartesi"],
];

/// Year, month, day, minutes. Sorts like time; "Day 2" and "2. Gün" count from the year 0.
pub type Key = [u32; 4];

/// Reads "1943-05-03", "3.5.1943 14:30", "3 Mayıs 1943", "May 1943", "1943", "Day 2", "2. Hafta".
pub fn key(s: &str, month_first: bool) -> Option<Key> {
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
        } else if let Some(m) =
            MONTHS.iter().position(|names| names.iter().any(|n| w.starts_with(n) && w.len() < 10))
        {
            month = month.or(Some(m as u32 + 1));
        } else {
            unit = unit.or(match w {
                "day" | "gun" => Some(1),
                "week" | "hafta" => Some(7),
                "year" | "yil" => Some(0),
                _ => None,
            });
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
    pub fn format(&self, code: &str, turkish: bool) -> String {
        let turkish = if code.contains("[$-") { code.to_uppercase().contains("41F]") } else { turkish };
        let lang = usize::from(turkish);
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
                    let name = DAY_NAMES[self.weekday()][lang];
                    match run {
                        1 | 2 => out += &pad(self.day.into()),
                        3 => out.extend(name.chars().take(3)),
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
                    let name = MONTH_NAMES[usize::from(self.month.clamp(1, 12)) - 1][lang];
                    match run {
                        1 | 2 if last == 'h' || next.is_some_and(|c| c.eq_ignore_ascii_case(&'s')) => {
                            out += &pad(self.minute.into());
                        }
                        1 | 2 => out += &pad(self.month.into()),
                        3 => out.extend(name.chars().take(3)),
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
            assert_eq!(m.format(code, false), want, "{code}");
        }
        assert_eq!(m.plain(), "2021-01-01 15:04");
    }
}
