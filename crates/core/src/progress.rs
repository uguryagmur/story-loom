//! Goals and writing history. Dates are local, written `2027-01-31`.

use crate::{Book, Day, NodeId};
use jiff::civil::Date;

/// Adds a change of the word count to a day of the history.
pub fn record(book: &mut Book, today: &str, words_before: usize, words_now: usize) {
    if words_before == words_now {
        return;
    }
    let day = book.days.entry(today.into()).or_default();
    let net = words_now as i64 - words_before as i64;
    day.net = day.net.saturating_add(net);
    day.added = day.added.saturating_add(u32::try_from(net.max(0)).unwrap_or(u32::MAX));
}
/// Adds writing time to a day of the history.
pub fn add_minutes(book: &mut Book, today: &str, minutes: u32) {
    if minutes > 0 {
        let day = book.days.entry(today.into()).or_default();
        day.minutes = day.minutes.saturating_add(minutes);
    }
}
/// Days in a row with writing, up to today or yesterday.
pub fn streak(book: &Book, today: &str) -> usize {
    let Ok(today) = today.parse::<Date>() else { return 0 };
    let wrote = |d: &Date| book.days.get(&d.to_string()).is_some_and(|d| d.added > 0);
    back_from(today).skip(usize::from(!wrote(&today))).take_while(wrote).count()
}
/// Words per day needed to reach the goal of a volume by its deadline, today included.
/// `None` without a goal, without a deadline or when the deadline has passed.
pub fn words_per_day(book: &Book, volume: NodeId, today: &str, total: usize) -> Option<u32> {
    let goal = book.node(volume).word_goal?;
    let deadline: Date = book.volume(volume).deadline.as_ref()?.parse().ok()?;
    let days = today.parse::<Date>().ok()?.until(deadline).ok()?.get_days();
    let days = u32::try_from(days).ok()? + 1;
    Some(goal.saturating_sub(u32::try_from(total).unwrap_or(u32::MAX)).div_ceil(days))
}
/// The last `n` days up to today, oldest first. Days without writing are empty.
pub fn last_days(book: &Book, today: &str, n: usize) -> Vec<(String, Day)> {
    let Ok(today) = today.parse::<Date>() else { return vec![] };
    let day = |d: Date| {
        let date = d.to_string();
        let day = book.days.get(&date).copied().unwrap_or_default();
        (date, day)
    };
    let mut out: Vec<_> = back_from(today).take(n).map(day).collect();
    out.reverse();
    out
}

fn back_from(day: Date) -> impl Iterator<Item = Date> {
    std::iter::successors(Some(day), |d| d.yesterday().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrote(days: &[&str]) -> Book {
        let mut b = Book::default();
        days.iter().for_each(|d| record(&mut b, d, 0, 10));
        b
    }

    #[test]
    fn small_changes_add_up() {
        let mut b = Book::default();
        for i in 0..500 {
            record(&mut b, "2027-01-31", i, i + 1);
        }
        record(&mut b, "2027-01-31", 500, 300);
        record(&mut b, "2027-01-31", 300, 300);
        add_minutes(&mut b, "2027-01-31", 5);
        add_minutes(&mut b, "2027-01-31", 7);
        assert_eq!(b.days["2027-01-31"], Day { net: 300, added: 500, minutes: 12 });
        record(&mut b, "2027-02-01", 300, 300);
        add_minutes(&mut b, "2027-02-01", 0);
        assert_eq!(b.days.len(), 1);
    }

    #[test]
    fn streaks() {
        let mut b = wrote(&["2028-02-27", "2028-02-28", "2028-02-29", "2028-03-01", "2028-02-20"]);
        assert_eq!(streak(&b, "2028-03-01"), 4);
        assert_eq!(streak(&b, "2028-03-02"), 4, "today can still be written");
        assert_eq!(streak(&b, "2028-03-03"), 0);
        add_minutes(&mut b, "2028-03-02", 30);
        assert_eq!(streak(&b, "2028-03-03"), 0, "time without words is no writing");
        assert_eq!(streak(&Book::default(), "2028-03-03"), 0);
    }

    #[test]
    fn words_needed_per_day() {
        let mut b = Book::default();
        assert_eq!(words_per_day(&b, b.first(), "2027-06-01", 0), None);
        let v = b.first();
        b.node_mut(v).word_goal = Some(1000);
        assert_eq!(words_per_day(&b, b.first(), "2027-06-01", 0), None);
        b.volume_mut(v).deadline = Some("2027-06-03".into());
        assert_eq!(words_per_day(&b, b.first(), "2027-06-01", 0), Some(334));
        assert_eq!(words_per_day(&b, b.first(), "2027-06-03", 400), Some(600));
        assert_eq!(words_per_day(&b, b.first(), "2027-06-03", 5000), Some(0));
        assert_eq!(words_per_day(&b, b.first(), "2027-06-04", 0), None);
        assert_eq!(words_per_day(&b, b.first(), "2026-06-04", 0), Some(3));
    }

    #[test]
    fn last_days_fill_the_gaps() {
        let b = wrote(&["2027-02-27", "2027-03-01"]);
        let days = last_days(&b, "2027-03-02", 4);
        let seen: Vec<_> = days.iter().map(|(d, day)| (d.as_str(), day.added)).collect();
        assert_eq!(seen, [("2027-02-27", 10), ("2027-02-28", 0), ("2027-03-01", 10), ("2027-03-02", 0)]);
        assert!(last_days(&b, "2027-03-02", 0).is_empty());
    }

    #[test]
    fn broken_dates_do_no_harm() {
        let mut b = wrote(&["", "2027-02-30", "gestern", "2027-02-28"]);
        let v = b.first();
        b.node_mut(v).word_goal = Some(9);
        b.volume_mut(v).deadline = Some("30 Haziran".into());
        assert_eq!(words_per_day(&b, b.first(), "2027-02-28", 0), None);
        for broken in ["", "2027-02-30", "99999-01-01"] {
            assert_eq!((streak(&b, broken), last_days(&b, broken, 3)), (0, vec![]));
            assert_eq!(words_per_day(&b, b.first(), broken, 0), None);
        }
        assert_eq!(streak(&b, "2027-02-28"), 1);
        assert_eq!(last_days(&b, "-9999-01-02", 50).len(), 0);
        assert_eq!(last_days(&b, "0000-01-02", 3).len(), 3);
    }
}
