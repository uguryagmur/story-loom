//! When a drawing is on the map: from one scene on, until another.

use crate::{
    cx::Cx,
    i18n::{number, tr},
    views::map::{MapView, canvas::Look, scene_name},
};
use eframe::egui::lerp;
use loom_core::Piece;

/// The scenes with which a drawing appears and vanishes, as places in the whole story, also when
/// only one book is shown.
pub type Span = [Option<usize>; 2];

/// How strongly one sees what is not there now, to change it.
const PALE: f32 = 0.25;
/// Letters of the name of a scene in the line above the buttons.
const SHORT: usize = 20;

/// Whether it is there at this place of the story. One that vanishes before it appears is away in between: a
/// bridge that falls and is built again.
fn is_there([from, until]: Span, now: Option<usize>) -> bool {
    let Some(now) = now else { return true };
    match (from, until) {
        (Some(from), Some(until)) if until <= from => now < until || now >= from,
        _ => from.is_none_or(|from| now >= from) && until.is_none_or(|until| now < until),
    }
}

impl MapView {
    /// How strongly a drawing shows at the moment.
    pub(super) fn presence(&self, piece: &Piece, look: &Look) -> f32 {
        let Some(span) = self.stage.spans.get(&piece.id) else { return 1.0 };
        let at = |step: Option<usize>| {
            let now = step.and_then(|step| self.stage.line.place(step));
            if is_there(*span, now) { 1.0 } else { 0.0 }
        };
        let part = lerp(at(look.before)..=at(look.now), look.part);
        if self.desk.on { PALE + (1.0 - PALE) * part } else { part }
    }

    /// "From scene 12 to scene 30"
    pub(super) fn when(&self, cx: &Cx, piece: &Piece) -> Option<String> {
        let [from, until] = *self.stage.spans.get(&piece.id)?;
        let name = |place: usize| {
            let Some(id) = self.stage.line.order.get(place) else { return String::new() };
            let name = scene_name(cx.book, *id);
            let mut short: String = name.chars().take(SHORT).collect();
            if short.len() < name.len() {
                short = format!("{}…", short.trim_end());
            }
            // The numbers are those of the scenes that are shown.
            match self.stage.order.iter().position(|s| s == id) {
                Some(step) => format!("{} · {short}", number(step + 1)),
                None => short,
            }
        };
        Some(match (from, until) {
            (Some(from), Some(until)) if until <= from => tr!(
                "Away from scene {until} to scene {from}##a drawing on a map; the scenes are numbers with names",
                until = name(until),
                from = name(from)
            ),
            (Some(from), Some(until)) => tr!(
                "From scene {from} to scene {until}##a drawing on a map; the scenes are numbers with names",
                from = name(from),
                until = name(until)
            ),
            (Some(from), None) => {
                tr!(
                    "From scene {from} on##a drawing on a map; the scene is a number with a name",
                    from = name(from)
                )
            }
            (None, Some(until)) => {
                tr!(
                    "Until scene {until}##a drawing on a map; the scene is a number with a name",
                    until = name(until)
                )
            }
            (None, None) => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_there_from_one_scene_until_before_the_other() {
        let there = |span| (0..6).filter(|i| is_there(span, Some(*i))).collect::<Vec<_>>();
        assert_eq!(there([Some(2), Some(4)]), [2, 3]);
        assert_eq!(there([Some(4), None]), [4, 5]);
        assert_eq!(there([None, Some(1)]), [0]);
        assert_eq!(there([Some(4), Some(2)]), [0, 1, 4, 5], "away in between");
        assert!(is_there([Some(4), None], None), "the whole story shows all");
    }
}
