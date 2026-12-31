//! The comments of a document: where they are open, and which of them answer others.

use super::{Document, Problem, Xml, attr};
use quick_xml::events::{BytesStart, Event};
use std::collections::HashMap;

impl Document {
    /// Puts the answers to a comment below it, and marks those that are resolved.
    pub fn join_answers(&mut self, xml: &str) -> Result<(), Problem> {
        let mut xml = Xml::new(xml);
        let mut question: HashMap<usize, usize> = HashMap::new();
        while let Some(event) = xml.event()? {
            let Event::Start(e) = event else { continue };
            let find = |name| self.comment_paras.get(&attr(&e, name)?).copied();
            let Some(comment) = find("paraId") else { continue };
            let done = attr(&e, "done").is_some_and(|d| d == "1" || d == "true");
            self.remarks.all[comment].resolved = done;
            if let Some(to) = find("paraIdParent") {
                // Questions stand before their answers, so this ends.
                let first = question.get(&to).copied().unwrap_or(to);
                if first < comment {
                    question.insert(comment, first);
                }
            }
        }
        let mut answers: Vec<(usize, usize)> = question.iter().map(|(a, q)| (*a, *q)).collect();
        answers.sort_unstable();
        for (answer, first) in answers {
            let c = std::mem::take(&mut self.remarks.all[answer]);
            let author = c.from.map_or(String::new(), |f| f.author);
            let name = if author.is_empty() { author } else { format!("{author}: ") };
            let all = &mut self.remarks.all[first].text;
            all.push_str(&format!("{}{name}{}", if all.is_empty() { "" } else { "\n" }, c.text));
        }
        for c in self.comment_ids.values_mut() {
            *c = question.get(c).copied().unwrap_or(*c);
        }
        Ok(())
    }

    pub fn comment(&self, e: &BytesStart) -> Option<usize> {
        self.comment_ids.get(&attr(e, "id")?).copied()
    }

    pub fn close_comment(&mut self, c: usize) {
        self.open_comments.retain(|o| *o != c);
        self.around = None;
    }
}
