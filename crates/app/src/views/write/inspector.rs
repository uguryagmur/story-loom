//! What belongs to the selected scene, chapter, part or book: its plan, notes and comments.

mod book;
mod group;
mod summary;

use super::volume::words_of;
use crate::tree;
use crate::{
    app::date_and_time,
    cx::Cx,
    editor::{Editor, Layout},
    i18n::tr,
    icons,
    theme::{Theme, serif_italic},
    widgets::{self, Choice, Pick},
};
use eframe::egui::{Layout as Flow, *};
use loom_core::{
    Book, CommentId, LabelId, Named, NodeId, NodeKind, PlotlineId, Pos, Rgb, SheetId, SheetKind, Status,
    TextRef,
};
use std::{collections::BTreeSet, ops::Range};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tab {
    #[default]
    Scene,
    Notes,
    Comments,
}

#[derive(Default)]
pub struct Inspector {
    pub tab: Tab,
    pub notes: Editor,
    /// The keywords of all scenes, and the revision they were collected at.
    keywords: (Option<u64>, BTreeSet<String>),
    /// The comment to bring into view, and whether to write in it.
    pub show_comment: Option<(CommentId, bool)>,
}

impl Inspector {
    /// `editor` is the one the author works in and `texts` what it shows.
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, texts: &[TextRef]) {
        let t = cx.theme;
        let Some(id) = cx.nav.node.filter(|id| cx.book.get(*id).is_some()) else {
            widgets::empty(ui, &t, icons::FILE_TEXT, tr("Nothing selected"), "", None);
            return;
        };
        let first = tree::kind_name(cx.book.node(id).kind);
        let tabs = [
            (Tab::Scene, first),
            (Tab::Notes, tr("Notes##what she notes about a scene")),
            (Tab::Comments, tr("Comments##on words of the text")),
        ];
        widgets::tabs(ui, &t, &mut self.tab, &tabs);
        let salt = (self.tab as u8, id);
        ScrollArea::vertical().id_salt(salt).auto_shrink([false, false]).show(ui, |ui| {
            // Every scene has its own fields, with their own cursor.
            ui.push_id(salt, |ui| match self.tab {
                Tab::Scene => {
                    if self.keywords.0 != Some(*cx.revision) {
                        self.keywords = (Some(*cx.revision), all_keywords(cx.book));
                    }
                    plan(ui, cx, id, &self.keywords.1);
                }
                Tab::Notes => {
                    ui.add_space(6.0);
                    self.notes.show(ui, cx, &[TextRef::Notes(id)], Layout::Notes);
                }
                Tab::Comments => self.comments(ui, cx, editor, texts),
            });
            ui.add_space(16.0);
        });
    }

    fn comments(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, texts: &[TextRef]) {
        let t = cx.theme;
        let found = comments(cx.book, texts);
        if found.is_empty() {
            ui.add_space(6.0);
            let body = tr("Select words in the text and choose Comment to leave yourself a note there.");
            widgets::empty(ui, &t, icons::MESSAGE_SQUARE, tr("No comments here"), body, None);
            return;
        }
        ui.add_space(6.0);
        for c in found {
            let open = editor.open_comment == Some(c.id);
            let card = widgets::card(&t).inner_margin(10);
            let card = if open { card.stroke(Stroke::new(1.0, t.accent)) } else { card };
            let r = card.show(ui, |ui| ui.push_id(c.id, |ui| self.comment(ui, cx, editor, &c)));
            if self.show_comment.is_some_and(|s| s.0 == c.id) {
                self.show_comment = None;
                r.response.scroll_to_me(None);
            }
        }
    }

    fn comment(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, c: &Found) {
        let t = cx.theme;
        ui.spacing_mut().item_spacing.y = 6.0;
        let Some(comment) = cx.book.comments.get(&c.id).cloned() else { return };
        let color = if comment.resolved { t.faint } else { t.muted };
        let quote = RichText::new(format!("“{}”", c.quote)).font(FontId::new(13.5, serif_italic()));
        let quote = Label::new(quote.color(color)).truncate().sense(Sense::click());
        let r = ui.add(quote).on_hover_cursor(CursorIcon::PointingHand);
        r.widget_info(|| WidgetInfo::labeled(Role::Link, true, &c.quote));
        if r.on_hover_text(tr("Go to these words")).clicked() {
            editor.select(c.at, c.range.clone());
        }
        let mut value = comment.text.clone();
        let r = widgets::area(ui, tr("Comment##the note itself"), tr("Write a comment"), &mut value, 1);
        if r.changed() {
            cx.edit_run("comment", None, |b| {
                if let Some(c) = b.comments.get_mut(&c.id) {
                    c.text = value;
                }
            });
        }
        if r.lost_focus() {
            cx.history.end_run();
        }
        if self.show_comment == Some((c.id, true)) {
            r.request_focus();
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let when = date_and_time(&comment.created);
            let when =
                widgets::line(ui, widgets::text(when, 11.5, 400.0, t.muted), ui.available_width() - 68.0);
            ui.label(when);
            ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, &t, icons::TRASH_2, tr("Delete comment"), false).clicked() {
                    cx.edit("delete comment", |b| remove_comment(b, c.at, c.id));
                }
                let (icon, name) = if comment.resolved {
                    (icons::ROTATE_CCW, tr("Open again##a comment that was dealt with"))
                } else {
                    (icons::CHECK, tr("Resolve##a comment that is dealt with"))
                };
                if widgets::icon_button(ui, &t, icon, name, false).clicked() {
                    cx.edit("resolve comment", |b| {
                        if let Some(c) = b.comments.get_mut(&c.id) {
                            c.resolved = !c.resolved;
                        }
                    });
                }
            });
        });
    }
}

struct Found {
    id: CommentId,
    at: TextRef,
    range: Range<Pos>,
    quote: String,
}

/// The comments of these texts in reading order, each with the words it belongs to.
fn comments(book: &Book, texts: &[TextRef]) -> Vec<Found> {
    let mut out: Vec<Found> = vec![];
    for at in texts {
        let Some(text) = book.text(*at) else { continue };
        for (i, p) in text.paras().iter().enumerate() {
            for m in &p.marks {
                let Some(id) = m.format.comment.filter(|c| book.comments.contains_key(c)) else { continue };
                let (start, end) = (Pos::new(i, m.start), Pos::new(i, m.end));
                match out.iter_mut().find(|f| f.id == id && f.at == *at) {
                    Some(f) => f.range.end = end,
                    None => out.push(Found { id, at: *at, range: start..end, quote: String::new() }),
                }
            }
        }
    }
    for f in &mut out {
        if let Some(text) = book.text(f.at) {
            f.quote = text.slice(f.range.clone()).plain().replace('\n', " ").trim().into();
        }
    }
    out
}

fn remove_comment(book: &mut Book, at: TextRef, id: CommentId) {
    if let Some(text) = book.text_mut(at) {
        text.format(text.start()..text.end(), |f| f.comment = f.comment.filter(|c| *c != id));
    }
    book.comments.remove(&id);
}

// --- the plan of a scene -------------------------------------------------------------------

fn plan(ui: &mut Ui, cx: &mut Cx, id: NodeId, words: &BTreeSet<String>) {
    if cx.book.get_volume(id).is_some() {
        return book::ui(ui, cx, id);
    }
    let t = cx.theme;
    let scene = cx.book.node(id).kind == NodeKind::Scene;
    ui.spacing_mut().item_spacing.y = 5.0;
    widgets::section(ui, &t, tr("Synopsis"));
    long_field(ui, cx, "synopsis", tr("Synopsis"), tr("What happens, in a sentence or two"), 3, |b| {
        &mut b.node_mut(id).synopsis
    });
    if scene {
        ui.columns(2, |ui| {
            for (ui, name) in ui.iter_mut().zip([tr("Status##how far a scene is"), tr("Date in the story")]) {
                // A column would spread a long name over its whole width.
                ui.with_layout(Flow::top_down(Align::Min), |ui| widgets::section(ui, &t, name));
            }
        });
        ui.columns(2, |ui| {
            status(&mut ui[0], cx, id);
            cx.field(&mut ui[1], "date", tr("Day 2, winter…"), |b| Some(&mut b.node_mut(id).when));
        });
        let people = summary::people(cx.book, id);
        group::show(ui, &t, "people", tr("People and place"), true, &people, |ui| {
            sheets(ui, cx, id, SheetKind::Character, Part::Pov);
            sheets(ui, cx, id, SheetKind::Character, Part::Characters);
            sheets(ui, cx, id, SheetKind::Place, Part::Place);
        });
        let threads = summary::threads(cx.book, id);
        group::show(ui, &t, "threads", tr("Plot and labels"), true, &threads, |ui| {
            plotlines(ui, cx, id);
            labels(ui, cx, id);
            keywords(ui, cx, id, words);
        });
        let turn = summary::turn(cx.book, id);
        group::show(ui, &t, "turn", tr("What changes"), false, &turn, |ui| {
            widgets::section(ui, &t, tr("Before the scene"));
            let hint = tr("How things stand when it starts");
            long_field(ui, cx, "before", tr("Before the scene"), hint, 1, |b| &mut b.node_mut(id).before);
            widgets::section(ui, &t, tr("After the scene"));
            let hint = tr("What has changed");
            long_field(ui, cx, "after", tr("After the scene"), hint, 1, |b| &mut b.node_mut(id).after);
        });
    } else {
        widgets::section(ui, &t, tr("Status##how far a scene is"));
        status(ui, cx, id);
        let threads = summary::threads(cx.book, id);
        group::show(ui, &t, "labels", tr("Labels and keywords"), true, &threads, |ui| {
            labels(ui, cx, id);
            keywords(ui, cx, id, words);
        });
    }
    let written = cx.counts.words(cx.book, id);
    let length = summary::length(cx.book, id, written);
    group::show(ui, &t, "length", tr("Goal and export"), false, &length, |ui| {
        goal(ui, cx, id);
        include(ui, cx, id);
    });
}

fn include(ui: &mut Ui, cx: &mut Cx, id: NodeId) {
    ui.add_space(8.0);
    let mut include = !cx.book.node(id).exclude;
    if widgets::switch(ui, &cx.theme, tr("Include in export"), &mut include).changed() {
        cx.edit("include in export", |b| b.node_mut(id).exclude = !include);
    }
}

/// A longer text of the book. `undo` names the change in the undo menu.
fn long_field(
    ui: &mut Ui,
    cx: &mut Cx,
    undo: &'static str,
    name: &str,
    hint: &str,
    rows: usize,
    get: impl Fn(&mut Book) -> &mut String,
) {
    let mut value = get(cx.book).clone();
    let r = widgets::area(ui, name, hint, &mut value, rows);
    if r.changed() {
        cx.edit_run(undo, None, |b| *get(b) = value);
    }
    if r.lost_focus() {
        cx.history.end_run();
    }
}

fn status(ui: &mut Ui, cx: &mut Cx, id: NodeId) {
    let t = cx.theme;
    let now = cx.book.node(id).status;
    let width = ui.available_width();
    let r = widgets::dropdown(ui, &t, "", tr("Status##how far a scene is"), widgets::status_name(now), width);
    ui.painter().rect_stroke(r.rect, 8.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
    widgets::menu(&r, width.max(150.0), |ui| {
        for s in Status::ALL {
            let name = widgets::status_name(s);
            if widgets::menu_color(ui, &t, widgets::status_color(&t, s), name, s == now).clicked() {
                cx.edit("status", |b| b.node_mut(id).status = s);
            }
        }
    });
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Pov,
    Characters,
    Place,
}

fn sheets(ui: &mut Ui, cx: &mut Cx, id: NodeId, kind: SheetKind, role: Part) {
    let n = cx.book.node(id);
    let (name, undo, chosen): (_, _, Vec<SheetId>) = match role {
        Part::Pov => (tr("Point of view"), "point of view", n.pov.into_iter().collect()),
        Part::Characters => {
            (tr("Characters##people of the story"), "characters", n.characters.iter().copied().collect())
        }
        Part::Place => (tr("Place##where a scene is set"), "place", n.place.into_iter().collect()),
    };
    let options: Vec<_> = cx
        .book
        .sheets
        .iter()
        .filter(|(_, s)| s.kind == kind)
        .map(|(key, s)| Choice { key: *key, name: s.name.clone(), color: s.color })
        .collect();
    let many = role == Part::Characters;
    picker(ui, cx, name, undo, many, &chosen, &options, |b, pick| {
        let (sheet, on) = match pick {
            Pick::Add(s) => (s, true),
            Pick::Remove(s) => (s, false),
            Pick::Create(name) => (b.add_sheet(kind, &name), true),
        };
        let n = b.node_mut(id);
        match role {
            Part::Pov => {
                n.pov = on.then_some(sheet);
                // Whoever tells the scene is in it.
                if on {
                    n.characters.insert(sheet);
                }
            }
            Part::Characters => toggle(&mut n.characters, sheet, on),
            Part::Place => n.place = on.then_some(sheet),
        }
    });
}

fn toggle<K: Ord>(set: &mut BTreeSet<K>, key: K, on: bool) {
    if on {
        set.insert(key);
    } else {
        set.remove(&key);
    }
}

fn plotlines(ui: &mut Ui, cx: &mut Cx, id: NodeId) {
    let chosen: Vec<PlotlineId> = cx.book.node(id).plotlines.iter().copied().collect();
    let options = named(cx.book.plotlines.iter());
    picker(ui, cx, tr("Plotlines"), "plotlines", true, &chosen, &options, |b, pick| {
        let (key, on) = match pick {
            Pick::Add(k) => (k, true),
            Pick::Remove(k) => (k, false),
            Pick::Create(name) => {
                let (key, color) = (b.new_id(), Rgb::nth(b.plotlines.len()));
                b.plotlines.insert(key, Named { name, color });
                (key, true)
            }
        };
        toggle(&mut b.node_mut(id).plotlines, key, on);
    });
}

fn labels(ui: &mut Ui, cx: &mut Cx, id: NodeId) {
    let chosen: Vec<LabelId> = cx.book.node(id).labels.iter().copied().collect();
    let options = named(cx.book.labels.iter());
    picker(ui, cx, tr("Labels##coloured marks for scenes"), "labels", true, &chosen, &options, |b, pick| {
        let (key, on) = match pick {
            Pick::Add(k) => (k, true),
            Pick::Remove(k) => (k, false),
            Pick::Create(name) => {
                let (key, color) = (b.new_id(), Rgb::nth(b.labels.len()));
                b.labels.insert(key, Named { name, color });
                (key, true)
            }
        };
        toggle(&mut b.node_mut(id).labels, key, on);
    });
}

fn named<'a, K: Copy + 'a>(all: impl Iterator<Item = (&'a K, &'a Named)>) -> Vec<Choice<K>> {
    all.map(|(key, n)| Choice { key: *key, name: n.name.clone(), color: n.color }).collect()
}

fn all_keywords(book: &Book) -> BTreeSet<String> {
    book.walk().into_iter().flat_map(|(_, id)| book.node(id).keywords.iter().cloned()).collect()
}
fn keywords(ui: &mut Ui, cx: &mut Cx, id: NodeId, all: &BTreeSet<String>) {
    let chosen: Vec<String> = cx.book.node(id).keywords.iter().cloned().collect();
    let grey = Rgb::PALETTE[9];
    let options: Vec<_> =
        all.iter().map(|k| Choice { key: k.clone(), name: k.clone(), color: grey }).collect();
    picker(ui, cx, tr("Keywords"), "keywords", true, &chosen, &options, |b, pick| {
        let (key, on) = match pick {
            Pick::Add(k) | Pick::Create(k) => (k, true),
            Pick::Remove(k) => (k, false),
        };
        toggle(&mut b.node_mut(id).keywords, key, on);
    });
}

#[allow(clippy::too_many_arguments)]
fn picker<K: Clone + PartialEq>(
    ui: &mut Ui,
    cx: &mut Cx,
    name: &str,
    undo: &'static str,
    many: bool,
    chosen: &[K],
    options: &[Choice<K>],
    change: impl FnOnce(&mut Book, Pick<K>),
) {
    let (t, language) = (cx.theme, cx.book.language);
    widgets::section(ui, &t, name);
    let pick = ui.push_id(name, |ui| widgets::chips(ui, &t, name, language, many, chosen, options)).inner;
    if let Some(pick) = pick {
        cx.edit(undo, |b| change(b, pick));
    }
}

fn goal(ui: &mut Ui, cx: &mut Cx, id: NodeId) {
    let t: Theme = cx.theme;
    widgets::section(ui, &t, tr("Word goal"));
    let mut goal = cx.book.node(id).word_goal;
    let r = widgets::number_field(ui, tr("Word goal"), tr("No goal"), &mut goal);
    if r.changed() {
        cx.edit_run("word goal", None, |b| b.node_mut(id).word_goal = goal);
    }
    if let Some(goal) = goal {
        let words = cx.counts.words(cx.book, id);
        ui.add_space(2.0);
        let width = ui.available_width();
        widgets::progress(ui, &t, words as f32 / goal as f32, width);
        let of = words_of(&widgets::number(words), goal as usize);
        ui.label(widgets::text(of, 11.5, 400.0, t.muted));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::{Comment, Language};

    #[test]
    fn comments_come_in_reading_order_with_their_words() {
        let mut b = Book::new("", "", Language::Turkish);
        let at = TextRef::Scene(b.scenes()[0]);
        let (one, two, stale) = (b.new_id::<CommentId>(), b.new_id::<CommentId>(), CommentId(99));
        b.comments.insert(one, Comment::default());
        b.comments.insert(two, Comment::default());
        let t = b.text_mut(at).unwrap();
        *t = "Işık söndü.\nGece çöktü.".into();
        let end = "Gece".len();
        t.format(Pos::new(0, "Işık ".len())..Pos::new(1, end), |f| f.comment = Some(two));
        t.format(Pos::new(0, 0)..Pos::new(0, "Işık".len()), |f| f.comment = Some(one));
        t.format(Pos::new(1, end)..Pos::new(1, end + 1), |f| f.comment = Some(stale));
        let found = comments(&b, &[at]);
        let words: Vec<_> = found.iter().map(|f| (f.id, f.quote.as_str())).collect();
        assert_eq!(words, [(one, "Işık"), (two, "söndü. Gece")]);
        remove_comment(&mut b, at, one);
        assert_eq!(comments(&b, &[at]).len(), 1);
        b.check();
    }
}
