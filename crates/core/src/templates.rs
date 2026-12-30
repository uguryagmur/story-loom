//! Ready-made story structures and character sheets, in the language of the book.

use crate::{Field, Language, SheetKind, Structure};

/// Three acts, Hero's Journey, Save-the-Cat-style beats, seven points and others.
pub fn structures(lang: Language) -> Vec<Structure> {
    _ = lang;
    vec![]
}
/// Empty fields for a new sheet: for a character "Age", "Goal", "Fear", "Voice", …
pub fn fields(lang: Language, kind: SheetKind) -> Vec<Field> {
    _ = (lang, kind);
    vec![]
}
