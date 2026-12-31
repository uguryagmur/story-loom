//! Ready-made story structures and character sheets.
//!
//! Every text in quotes here is a message for the translators of the app: what follows `##` tells
//! them the meaning. The English avoids words that are spelled differently in the US and the UK.

use crate::{Beat, Field, SheetKind, Structure};

/// Three acts, Hero's Journey, fifteen beats, seven points and others. `say` puts a text into the
/// language of the book.
pub fn structures(say: impl Fn(&'static str) -> &'static str) -> Vec<Structure> {
    let beat = |(at, name, hint): &(f32, &'static str, &'static str)| Beat {
        name: say(name).into(),
        hint: say(hint).into(),
        at: *at,
    };
    STRUCTURES
        .iter()
        .map(|(name, beats)| Structure { name: say(name).into(), beats: beats.iter().map(beat).collect() })
        .collect()
}
/// Empty fields for a new sheet: for a character "Age", "Goal", "Fear", "Voice", …
pub fn fields(kind: SheetKind, say: impl Fn(&'static str) -> &'static str) -> Vec<Field> {
    let names = match kind {
        SheetKind::Character => CHARACTER,
        SheetKind::Place => PLACE,
        SheetKind::Note => NOTE,
    };
    names.iter().map(|n| Field { name: say(n).into(), value: String::new() }).collect()
}

const CHARACTER: &[&str] = &[
    "Age##about a character",
    "Occupation##about a character",
    "Appearance##about a character",
    "Goal##about a character",
    "Motivation##about a character",
    "Fear##about a character",
    "Secret##about a character",
    "Voice##about a character",
    "Change over the story##about a character",
];
const PLACE: &[&str] = &[
    "Where it is##about a place",
    "Appearance##about a place",
    "Sounds and smells##about a place",
    "Mood##about a place",
    "Past##about a place",
    "People here##about a place",
    "Role in the story##about a place",
];
const NOTE: &[&str] = &["Topic##about a note", "Source##about a note", "Use in the story##about a note"];

/// Where in the story, from 0 to 1, the name of the beat, and what happens in it.
type Beats = &'static [(f32, &'static str, &'static str)];

const STRUCTURES: &[(&str, Beats)] = &[
    ("Three acts##kind of story structure", THREE_ACTS),
    ("Hero’s Journey", HERO),
    ("Fifteen beats", FIFTEEN),
    ("Seven points", SEVEN),
    ("Mystery and crime", MYSTERY),
    ("Romance##kind of novel", ROMANCE),
    ("Kishōtenketsu (four parts)", KISHOTENKETSU),
];

const THREE_ACTS: Beats = &[
    (0.0, "Opening##of a story", "We see the main character’s everyday life and what is missing from it."),
    (0.12, "Inciting incident", "Something upsets that life and cannot be ignored."),
    (0.25, "First turning point", "The character makes a choice, and there is no way back."),
    (0.37, "Rising trouble", "Every attempt costs more, and the other side shows its strength."),
    (0.5, "Midpoint##of a story", "A discovery or a reversal puts everything so far in a new light."),
    (0.75, "Second turning point", "The worst setback leaves only one hard way forward."),
    (0.88, "Climax##of a story", "The character faces the main conflict, and it is decided for good."),
    (0.97, "Resolution##end of three acts", "We see the new life and what the struggle has changed."),
];

const HERO: Beats = &[
    (0.0, "Ordinary world", "The hero is at home in a familiar life that has become too small."),
    (0.08, "Call to adventure", "News, a stranger or a loss asks the hero to leave."),
    (0.13, "Refusal of the call##the hero says no", "Fear or duty holds the hero back for a while."),
    (0.18, "Meeting the mentor", "Someone with experience gives advice, a gift or a push."),
    (0.25, "Crossing the threshold", "The hero steps into a world with different rules."),
    (
        0.36,
        "Tests, allies and enemies",
        "Trials show who can be trusted and what the hero still has to learn.",
    ),
    (
        0.45,
        "Approach##the hero comes closer to what is feared",
        "The hero prepares for the place or person feared most.",
    ),
    (
        0.5,
        "Ordeal##the hardest test of the hero",
        "The hero comes close to death, or loses what mattered most, and is changed by it.",
    ),
    (0.6, "Reward##after the hardest test", "The hero wins an object, a truth or a new strength."),
    (0.75, "The road back", "Going home turns out to be dangerous, for the past follows."),
    (0.88, "Resurrection##the old self of the hero dies", "In a last test the hero lets the old self go."),
    (0.97, "Return with the gift", "The hero comes home with something that helps others too."),
];

const FIFTEEN: Beats = &[
    (0.0, "First picture", "One scene shows the mood of the story and the character before the change."),
    (0.04, "A hint of the theme", "Someone says in passing what the character will have to learn."),
    (0.07, "Life as it is", "We meet the people, habits and faults that cannot stay as they are."),
    (0.1, "The jolt##event that ends the old life", "One event ends the old life."),
    (
        0.15,
        "Hesitation##before the decision",
        "The character looks for a way around it and weighs what is at stake.",
    ),
    (0.2, "The decision", "By free choice the character enters an unfamiliar situation."),
    (0.23, "A second thread", "A new relationship begins, and it carries the theme."),
    (0.35, "In the new world", "The story delivers the scenes that its idea made readers look forward to."),
    (
        0.5,
        "The middle turn",
        "A great success or a great failure raises the stakes, and neither is what it seems.",
    ),
    (0.62, "The net tightens", "Pressure from outside grows while doubts and quarrels grow within."),
    (0.75, "Rock bottom", "Something or someone is lost, and the goal seems out of reach."),
    (0.78, "Facing the truth", "In the quiet afterwards the character sees their own part in it."),
    (0.82, "A new idea", "What was learned from the second thread shows another way."),
    (0.9, "The last effort", "The character acts on the lesson and settles the conflict."),
    (1.0, "Last picture", "A scene that mirrors the first one shows how much has changed."),
];

const SEVEN: Beats = &[
    (
        0.0,
        "Hook##start that catches the reader",
        "The character starts out as the opposite of who they will be in the end.",
    ),
    (0.2, "First plot turn", "An event brings in the conflict and sets the story moving."),
    (
        0.37,
        "First pinch##pressure from the other side",
        "The opposing force strikes and makes the character act.",
    ),
    (0.5, "Midpoint##of a story", "The character stops reacting and starts to take the lead."),
    (
        0.62,
        "Second pinch##pressure from the other side",
        "A heavier blow takes away help, hope or certainty.",
    ),
    (0.8, "Second plot turn", "The character finds the last thing needed to win."),
    (0.95, "Resolution##the conflict ends", "The conflict ends, and the character has become someone else."),
];

const MYSTERY: Beats = &[
    (0.02, "The crime", "A crime or a riddle breaks the peace and raises the main question."),
    (0.1, "Taking the case", "The investigator gets involved and has a personal reason to go on."),
    (0.18, "First clues", "Traces and statements do not quite fit together."),
    (0.27, "Circle of suspects", "Several people had a motive, and each of them hides something."),
    (0.38, "False trail", "A convincing explanation leads in the wrong direction."),
    (0.5, "The case turns", "A second crime or a new fact overturns the theory."),
    (0.63, "Danger comes close", "The culprit feels hunted and turns against the investigator."),
    (
        0.75,
        "Dead end##of an investigation",
        "The evidence is gone or the case is taken away, and the culprit seems to win.",
    ),
    (0.82, "The missing piece", "A detail that readers have seen before suddenly makes sense."),
    (0.9, "The truth comes out", "The culprit is confronted, and we learn how and why it was done."),
    (0.97, "Aftermath##of a crime story", "Order returns, but not everyone gets back what they lost."),
];

const ROMANCE: Beats = &[
    (0.0, "Two lives", "We see what each of the two longs for and will not admit."),
    (0.1, "First meeting", "They meet, and something about it stays with both of them."),
    (0.17, "Reasons against it", "Pride, duty or an old wound speaks against this love."),
    (0.25, "Thrown together", "Circumstances give them no choice but to spend time together."),
    (0.37, "Growing closer", "They let each other see sides that nobody else knows."),
    (0.5, "No longer just friends", "A kiss, a night or a confession changes everything between them."),
    (0.63, "Old fears", "The closer they get, the louder the old doubts become."),
    (0.75, "The break##between two lovers", "A lie, a choice or a misunderstanding drives them apart."),
    (0.83, "Apart##two lovers", "Alone, each of them understands what has to change."),
    (0.91, "Taking the risk", "One of them gives up the old protection and says what is true."),
    (0.98, "Together##two lovers", "They choose each other, and we get a glimpse of their life to come."),
];

const KISHOTENKETSU: Beats = &[
    (
        0.0,
        "Introduction (ki)",
        "We get to know the people, the place and the mood, without any conflict yet.",
    ),
    (0.25, "Development (shō)", "We look closer, and what we know becomes richer, but nothing breaks."),
    (
        0.5,
        "Turn (ten)##third part of a story",
        "Something unexpected appears that seems to have nothing to do with the rest.",
    ),
    (
        0.75,
        "Coming together (ketsu)",
        "The turn and the beginning meet, and together they gain a new meaning.",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structures_are_complete_and_in_order() {
        let all = structures(|text| text);
        assert_eq!(all.iter().map(|s| s.beats.len()).collect::<Vec<_>>(), [8, 12, 15, 7, 11, 11, 4]);
        for s in &all {
            assert!(s.beats.iter().all(|b| (0.0..=1.0).contains(&b.at)));
            assert!(s.beats.windows(2).all(|w| w[0].at < w[1].at), "{}", s.name);
            for b in &s.beats {
                assert!(!b.name.is_empty() && !b.name.ends_with('.'));
                assert!(b.hint.ends_with('.') && b.hint.matches('.').count() == 1, "{}", b.hint);
            }
        }
    }

    #[test]
    fn every_text_goes_through_the_translator() {
        let all = structures(|_| "…");
        assert!(all.iter().all(|s| s.name == "…" && s.beats.iter().all(|b| b.name == "…" && b.hint == "…")));
        for (kind, count) in [(SheetKind::Character, 9), (SheetKind::Place, 7), (SheetKind::Note, 3)] {
            let fields = fields(kind, |_| "…");
            assert_eq!(fields.len(), count);
            assert!(fields.iter().all(|f| f.name == "…" && f.value.is_empty()));
        }
    }
}
