//! Who and what the text itself says is in a scene, without guessing.
//!
//! Only the narration counts: somebody that others talk about need not be there. What is
//! [`Sure::Certain`] is filled in by itself; everything else is a question to the author.

mod deeds;
mod found;
mod known;
mod lists;
mod words;

pub use found::{About, Done, Fact, Found, Kin, accept, fill_all, suggest};
pub use known::{Names, Sure};

/// Whether new names can be found in this language. Names with a sheet are found in all.
pub fn finds_new(language: crate::Language) -> bool {
    lists::of(language).is_some()
}

#[cfg(test)]
mod measure;
#[cfg(test)]
mod tests;
