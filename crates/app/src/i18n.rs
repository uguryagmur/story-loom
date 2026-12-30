//! Every text the author sees goes through [`tr`], so that a translation is one table away.

/// The text in the language of the interface. English for now; see TODO.md.
pub fn tr(text: &'static str) -> &'static str {
    text
}
