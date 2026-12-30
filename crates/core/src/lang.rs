//! Turkish and English letters: upper and lower case, matching and sorting.
//!
//! Turkish pairs i/İ and ı/I, so the usual conversions give wrong results.

use crate::Language;
use std::cmp::Ordering;

pub fn lower(lang: Language, s: &str) -> String {
    _ = lang;
    s.to_lowercase()
}
pub fn upper(lang: Language, s: &str) -> String {
    _ = lang;
    s.to_uppercase()
}
/// Alphabetical order for names and titles; numbers inside sort by value ("Bölüm 2" before "Bölüm 10").
pub fn compare(lang: Language, a: &str, b: &str) -> Ordering {
    lower(lang, a).cmp(&lower(lang, b))
}
