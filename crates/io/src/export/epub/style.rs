//! The look of an e-book: one sheet for all, and what a script wants to have different.

use super::super::{hyphenated, indent, slanted};
use loom_core::{Language, Script};

pub fn sheet(language: Language) -> String {
    let mut o = String::from(include_str!("style.css"));
    if !hyphenated(language) {
        o.push_str("p { -webkit-hyphens: none; hyphens: none; }\n");
    }
    if !slanted(language) {
        o.push_str("h3, h4, .title-page .subtitle, .dedication { font-style: normal; }\n");
    }
    if let Some(n) = indent(language) {
        o.push_str(&format!("p {{ text-indent: {n}em; }}\n"));
    }
    o.push_str(match language.script() {
        // Letters that join must not be pulled apart. Arabic has no slanted letters.
        Script::Arabic => {
            "p, li { line-height: 1.8; }\nh1 .number { letter-spacing: 0; }\nem { font-style: normal; font-weight: bold; }\n"
        }
        Script::Devanagari => "p, li { line-height: 1.7; }\nh1 .number { letter-spacing: 0; }\n",
        Script::Hangul => "p, li { line-height: 1.7; word-break: keep-all; }\n",
        // Dots beside the characters are what slanted letters are elsewhere.
        Script::Japanese => {
            "p, li { line-height: 1.8; }\nem { font-style: normal; -webkit-text-emphasis: filled sesame; text-emphasis: filled sesame; }\n"
        }
        Script::Chinese => {
            "p, li { line-height: 1.8; }\nem { font-style: normal; -webkit-text-emphasis: filled dot; text-emphasis: filled dot; -webkit-text-emphasis-position: under right; text-emphasis-position: under right; }\n"
        }
        Script::Latin | Script::Cyrillic | Script::Greek => "",
    });
    if language.rtl() {
        o.push_str(
            "ul, ol { padding-left: 0; padding-right: 1.8em; }\nnav ol { padding: 0; }\nnav li ol { padding-right: 1.4em; }\n\
             .character { margin-left: 0; margin-right: 38%; }\n.parenthetical { margin-left: 24%; margin-right: 28%; }\n\
             .transition { text-align: left; }\n",
        );
    }
    o
}
