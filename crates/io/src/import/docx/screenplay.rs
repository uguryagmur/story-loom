//! Paragraph styles of a screenplay, which novels have, too.

use super::super::split::{Line, Role};
use loom_core::{Align, ParaKind, Screen};

/// Novels have styles called "Dialogue" or "Action", too. Only the names of the speakers with
/// their words, or headings of scenes with either, make a screenplay.
pub fn only_screenplays(lines: &mut [Line]) {
    let has = |s: Screen| lines.iter().any(|l| l.para.kind == ParaKind::Screen(s));
    let speech = has(Screen::Character) && has(Screen::Dialogue);
    let screenplay = speech || has(Screen::Scene) && (has(Screen::Action) || has(Screen::Character));
    for l in lines.iter_mut().filter(|l| matches!(l.para.kind, ParaKind::Screen(_))) {
        if screenplay {
            // Where the lines stand on the page follows from what they are.
            (l.role, l.para.align) = (Role::Text, Align::Auto);
        } else {
            l.para.kind = ParaKind::Body;
        }
    }
}
