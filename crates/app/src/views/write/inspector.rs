//! What belongs to the selected scene, chapter, part or book: its plan, notes and comments.

mod book;
mod group;
mod summary;

use super::{comments::Comments, volume};
use crate::tree;
use crate::{
    cx::Cx,
    editor::{Editor, Layout},
    i18n::tr,
    icons,
    theme::Theme,
    widgets::{self, Choice, Pick},
};
use eframe::egui::{Layout as Flow, *};
use loom_core::{
    Book, LabelId, Named, NodeId, NodeKind, PlotlineId, Rgb, SheetId, SheetKind, Status, TextRef,
};
use std::collections::BTreeSet;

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
    pub comments: Comments,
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
                Tab::Comments => self.comments.ui(ui, cx, editor, texts),
            });
            ui.add_space(16.0);
        });
    }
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
        let names = [tr("Status##how far a scene is"), tr("Date in the story")];
        let shares = shares(ui, widgets::status_name(cx.book.node(id).status), names[1]);
        pair(ui, shares, |ui, i| widgets::section(ui, &t, names[i]));
        pair(ui, shares, |ui, i| match i {
            0 => status(ui, cx, id),
            _ => _ = cx.field(ui, "date", tr("Day 2, winter…"), |b| Some(&mut b.node_mut(id).when)),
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

/// Half of the width for each of the two fields, unless the status or the name of the date is long.
fn shares(ui: &Ui, status: &str, date: &str) -> [f32; 2] {
    let wide = |s, size, weight| {
        let text = widgets::text(s, size, weight, Color32::PLACEHOLDER);
        widgets::line(ui, text, f32::INFINITY).size().x.ceil() + 1.0
    };
    let room = ui.available_width() - ui.spacing().item_spacing.x;
    // The arrow of the menu and the space around the words need the rest.
    let most = room - (wide(status, 13.0, 500.0) + 34.0).max(room * 0.4);
    let second = wide(date, 11.5, 600.0).max(room * 0.5).min(most);
    [room - second, second]
}
fn pair(ui: &mut Ui, shares: [f32; 2], mut add: impl FnMut(&mut Ui, usize)) {
    ui.horizontal_top(|ui| {
        for (i, width) in shares.into_iter().enumerate() {
            ui.allocate_ui_with_layout(vec2(width, 0.0), Flow::top_down(Align::Min), |ui| {
                ui.set_width(width);
                add(ui, i);
            });
        }
    });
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
    let language = cx.book.language;
    let (name, undo) = volume::goal_name(language);
    widgets::section(ui, &t, name);
    let mut goal = cx.book.node(id).word_goal;
    let r = widgets::number_field(ui, name, tr("No goal"), &mut goal);
    if r.changed() {
        cx.edit_run(undo, None, |b| b.node_mut(id).word_goal = goal);
    }
    if let Some(goal) = goal {
        let words = cx.counts.words(cx.book, id);
        ui.add_space(2.0);
        let width = ui.available_width();
        widgets::progress(ui, &t, words as f32 / goal as f32, width);
        let of = volume::length_of(language, &widgets::number(words), goal as usize);
        ui.label(widgets::text(of, 11.5, 400.0, t.muted));
    }
}
