//! Goals and writing history. Dates are local, written `2027-01-31`.

use crate::Book;

/// Adds a change of the word count to a day of the history.
pub fn record(book: &mut Book, today: &str, words_before: usize, words_now: usize) {
    _ = (book, today, words_before, words_now);
}
/// Days in a row with writing, up to today or yesterday.
pub fn streak(book: &Book, today: &str) -> usize {
    _ = (book, today);
    0
}
/// Words per day needed to reach the book goal by the deadline, today included.
/// `None` without a goal, without a deadline or when the deadline has passed.
pub fn words_per_day(book: &Book, today: &str, total: usize) -> Option<u32> {
    _ = (book, today, total);
    None
}
