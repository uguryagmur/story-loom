//! Today and now in the author's time zone. Tests can stop the clock.

use std::cell::RefCell;

thread_local!(static FIXED: RefCell<Option<String>> = const { RefCell::new(None) });

/// Stops the clock of this thread, for tests and screenshots: `2027-03-14T09:30`.
pub fn fix(now: &str) {
    FIXED.with(|f| *f.borrow_mut() = Some(now.into()));
}
/// `2027-03-14T09:30`
pub fn now() -> String {
    FIXED
        .with(|f| f.borrow().clone())
        .unwrap_or_else(|| jiff::Zoned::now().strftime("%Y-%m-%dT%H:%M").to_string())
}
/// `2027-03-14`
pub fn today() -> String {
    now()[..10].into()
}
/// "14 March 2027" for a date or a time as above; other text comes back unchanged.
pub fn spoken(date: &str) -> String {
    let day = date.get(..10).and_then(|d| d.parse::<jiff::civil::Date>().ok());
    day.map_or(date.into(), |d| d.strftime("%-d %B %Y").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_readable() {
        fix("2027-03-04T09:30");
        assert_eq!((today().as_str(), spoken(&now()).as_str()), ("2027-03-04", "4 March 2027"));
        assert_eq!((spoken("soon"), spoken("")), ("soon".into(), String::new()));
    }
}
