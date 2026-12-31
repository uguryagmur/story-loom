//! Today and now in the author's time zone. Tests can stop the clock.

use crate::i18n::{fill, msg, tr};
use jiff::civil::Date;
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

// Whole dates, because many languages change the name of the month inside one.

/// "14 March 2027" for a date or a time as above. Here and below, other text comes back unchanged.
pub fn spoken(date: &str) -> String {
    say(date, &FULL)
}
/// "14 March 2027, 09:30"; without a time only the date.
pub fn moment(time: &str) -> String {
    let date = spoken(time);
    match time.get(11..16) {
        Some(time) => tr!("{date}, {time}##14 March 2027, 09:30", date = date, time = time),
        None => date,
    }
}
/// "14 March"
pub fn day_month(date: &str) -> String {
    say(date, &DAY)
}
/// "14 Mar"
pub fn short(date: &str) -> String {
    say(date, &SHORT)
}
/// "March 2027"
pub fn month_year(date: &str) -> String {
    say(date, &YEAR)
}
/// "March"
pub fn month(date: &str) -> String {
    say(date, &MONTH)
}
/// "Mar"
pub fn short_month(date: &str) -> String {
    say(date, &SHORT_MONTH)
}

fn say(date: &str, months: &[&'static str; 12]) -> String {
    let Some(d) = date.get(..10).and_then(|d| d.parse::<Date>().ok()) else { return date.into() };
    let month = usize::from(d.month().unsigned_abs()) - 1;
    fill(tr(months[month]), &[("day", &d.day()), ("year", &d.year())])
}

const FULL: [&str; 12] = [
    msg!("{day} January {year}"),
    msg!("{day} February {year}"),
    msg!("{day} March {year}"),
    msg!("{day} April {year}"),
    msg!("{day} May {year}"),
    msg!("{day} June {year}"),
    msg!("{day} July {year}"),
    msg!("{day} August {year}"),
    msg!("{day} September {year}"),
    msg!("{day} October {year}"),
    msg!("{day} November {year}"),
    msg!("{day} December {year}"),
];
const DAY: [&str; 12] = [
    msg!("{day} January"),
    msg!("{day} February"),
    msg!("{day} March"),
    msg!("{day} April"),
    msg!("{day} May"),
    msg!("{day} June"),
    msg!("{day} July"),
    msg!("{day} August"),
    msg!("{day} September"),
    msg!("{day} October"),
    msg!("{day} November"),
    msg!("{day} December"),
];
const SHORT: [&str; 12] = [
    msg!("{day} Jan##short for January"),
    msg!("{day} Feb##short for February"),
    msg!("{day} Mar##short for March"),
    msg!("{day} Apr##short for April"),
    msg!("{day} May##short for May"),
    msg!("{day} Jun##short for June"),
    msg!("{day} Jul##short for July"),
    msg!("{day} Aug##short for August"),
    msg!("{day} Sep##short for September"),
    msg!("{day} Oct##short for October"),
    msg!("{day} Nov##short for November"),
    msg!("{day} Dec##short for December"),
];
const YEAR: [&str; 12] = [
    msg!("January {year}"),
    msg!("February {year}"),
    msg!("March {year}"),
    msg!("April {year}"),
    msg!("May {year}"),
    msg!("June {year}"),
    msg!("July {year}"),
    msg!("August {year}"),
    msg!("September {year}"),
    msg!("October {year}"),
    msg!("November {year}"),
    msg!("December {year}"),
];
const MONTH: [&str; 12] = [
    msg!("January##month alone"),
    msg!("February##month alone"),
    msg!("March##month alone"),
    msg!("April##month alone"),
    msg!("May##month alone"),
    msg!("June##month alone"),
    msg!("July##month alone"),
    msg!("August##month alone"),
    msg!("September##month alone"),
    msg!("October##month alone"),
    msg!("November##month alone"),
    msg!("December##month alone"),
];
const SHORT_MONTH: [&str; 12] = [
    msg!("Jan##short for January"),
    msg!("Feb##short for February"),
    msg!("Mar##short for March"),
    msg!("Apr##short for April"),
    msg!("May##short for May"),
    msg!("Jun##short for June"),
    msg!("Jul##short for July"),
    msg!("Aug##short for August"),
    msg!("Sep##short for September"),
    msg!("Oct##short for October"),
    msg!("Nov##short for November"),
    msg!("Dec##short for December"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_readable() {
        fix("2027-03-04T09:30");
        assert_eq!((today().as_str(), spoken(&now()).as_str()), ("2027-03-04", "4 March 2027"));
        assert_eq!(moment(&now()), "4 March 2027, 09:30");
        assert_eq!(moment(&today()), "4 March 2027");
        assert_eq!((spoken("soon"), spoken("")), ("soon".into(), String::new()));
    }

    #[test]
    fn a_date_can_be_said_in_parts() {
        let date = "2026-05-31";
        assert_eq!(day_month(date), "31 May");
        assert_eq!(month_year(date), "May 2026");
        assert_eq!((month("2026-12-01"), short_month("2026-12-01")), ("December".into(), "Dec".into()));
        assert_eq!((short("2026-01-09"), month("winter")), ("9 Jan".into(), "winter".into()));
    }
}
