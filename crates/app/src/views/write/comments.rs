//! The comments of what the editor shows, and going through what an editor left in the book.

use crate::{
    cx::{Cx, View},
    editor::{
        Editor, place,
        remarks::{self, Found},
        what, who,
    },
    i18n::{count, tr},
    icons,
    theme::serif_italic,
    widgets,
};
use eframe::egui::{Layout as Flow, *};
use loom_core::{CommentId, Language, NodeId, TextRef};
use std::{collections::HashMap, rc::Rc};

#[derive(Default)]
pub struct Comments {
    /// The comment to bring into view, and whether to write in it.
    pub show: Option<(CommentId, bool)>,
    /// The one to go to in the text.
    pub go: Option<Found>,
    listed: Option<(u64, Vec<TextRef>)>,
    here: Rc<Vec<Found>>,
    /// Those of editors in the whole book.
    all: Rc<Vec<Found>>,
    /// How many of those are changes.
    changes: usize,
    heights: HashMap<CommentId, f32>,
}

/// The height of a card that was not shown yet, and the space below each.
const USUAL: f32 = 104.0;
const GAP: f32 = 8.0;

enum Do {
    Keep,
    TakeBack,
    Delete,
}

impl Comments {
    fn update(&mut self, cx: &Cx, texts: &[TextRef]) {
        if self.listed.as_ref().is_some_and(|l| l.0 == *cx.revision && l.1 == texts) {
            return;
        }
        self.listed = Some((*cx.revision, texts.to_vec()));
        self.here = Rc::new(texts.iter().flat_map(|t| remarks::in_text(cx.book, *t)).collect());
        self.all = Rc::new(remarks::from_editors(cx.book));
        self.changes = self.all.iter().filter(|f| remarks::is_change(cx.book, f.id)).count();
    }

    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, texts: &[TextRef]) {
        let t = cx.theme;
        self.update(cx, texts);
        ui.add_space(6.0);
        if !self.all.is_empty() {
            self.editors(ui, cx, editor);
        }
        let here = self.here.clone();
        if here.is_empty() {
            let body = tr("Select words in the text and choose Comment to leave yourself a note there.");
            widgets::empty(ui, &t, icons::MESSAGE_SQUARE, tr("No comments here"), body, None);
            return;
        }
        // Only the cards in view are made: an editor may leave more than a thousand.
        let view = ui.clip_rect().expand(200.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut act = None;
        for f in here.iter() {
            let height = self.heights.get(&f.id).copied().unwrap_or(USUAL);
            let place = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), height));
            let show = self.show.is_some_and(|s| s.0 == f.id);
            if !view.intersects(place) && !show {
                ui.allocate_space(place.size() + vec2(0.0, GAP));
                continue;
            }
            let open = editor.open_comment == Some(f.id);
            let card = widgets::card(&t).inner_margin(10);
            let card = if open { card.stroke(Stroke::new(1.0, t.accent)) } else { card };
            let r = card.show(ui, |ui| ui.push_id(f.id, |ui| self.card(ui, cx, editor, f)).inner);
            act = act.or(r.inner.map(|a| (a, f)));
            self.heights.insert(f.id, r.response.rect.height());
            ui.add_space(GAP);
            if show {
                self.show = None;
                r.response.scroll_to_me(None);
            }
        }
        if let Some((act, f)) = act {
            match act {
                Do::Keep => cx.edit("keep change", |b| remarks::keep(b, f)),
                Do::TakeBack => drop(cx.edit("take back change", |b| remarks::take_back(b, f))),
                Do::Delete => cx.edit("delete comment", |b| remarks::remove(b, f)),
            }
        }
    }

    /// How many there are, with the way from one to the next.
    fn editors(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &Editor) {
        let t = cx.theme;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let n = self.all.len();
            let label = match self.changes {
                0 => count!(n, "{n} comment by an editor", "{n} comments by an editor"),
                n => count!(n, "{n} change by an editor", "{n} changes by an editor"),
            };
            let room = ui.available_width() - 94.0;
            let label = WidgetText::from(widgets::text(label, 12.5, 600.0, t.text));
            ui.label(label.into_galley(ui, Some(TextWrapMode::Wrap), room, TextStyle::Body));
            ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(self.changes > 0, |ui| {
                    let more = widgets::icon_button(ui, &t, icons::ELLIPSIS, tr("Keep all changes"), false);
                    widgets::menu(&more, 230.0, |ui| self.keep_all(ui, cx));
                });
                let next = widgets::icon_button(ui, &t, icons::CHEVRON_DOWN, tr("Next in the book"), false);
                let back = widgets::icon_button(ui, &t, icons::CHEVRON_UP, tr("Previous in the book"), false);
                if next.clicked() || back.clicked() {
                    let to = remarks::beside(cx.book, &self.all, editor.selection(), next.clicked());
                    self.go = to.cloned();
                }
            });
        });
        ui.add_space(8.0);
    }
    fn keep_all(&self, ui: &mut Ui, cx: &mut Cx) {
        let scene = cx.nav.node.filter(|id| {
            let own = |f: &&Found| remarks::scene_of(f.at) == Some(*id) && remarks::is_change(cx.book, f.id);
            self.all.iter().any(|f| own(&f))
        });
        let t = cx.theme;
        ui.add_enabled_ui(scene.is_some(), |ui| {
            if widgets::menu_item(ui, &t, icons::CHECK, tr("Keep all in this scene"), None).clicked() {
                keep_all(cx, scene);
            }
        });
        if widgets::menu_item(ui, &t, icons::CHECK, tr("Keep all in the book"), None).clicked() {
            keep_all(cx, None);
        }
    }

    fn card(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, f: &Found) -> Option<Do> {
        let t = cx.theme;
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.set_width(ui.available_width());
        let comment = cx.book.comments.get(&f.id).cloned()?;
        let quote = cx.book.text(f.at)?.slice(f.range.clone()).plain().replace('\n', " ");
        let quote = quote.trim();
        let color = if comment.resolved { t.faint } else { t.muted };
        let words = RichText::new(quoted(cx.book.language, quote)).font(FontId::new(13.5, serif_italic()));
        let r = ui.add(Label::new(words.color(color)).truncate().sense(Sense::click()));
        let r = r.on_hover_cursor(CursorIcon::PointingHand);
        r.widget_info(|| WidgetInfo::labeled(Role::Link, true, quote));
        if r.on_hover_text(tr("Go to these words")).clicked() {
            editor.select(f.at, f.range.clone());
        }

        let change = what(&t, &comment);
        if let Some((icon, what, color)) = &change {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(widgets::text(*icon, 13.0, 400.0, *color));
                ui.add(Label::new(widgets::text(what, 12.5, 600.0, *color)).wrap());
            });
        }
        if change.is_none() || !comment.text.is_empty() {
            self.words(ui, cx, f.id, &comment.text);
        }

        let mut act = None;
        let when = widgets::text(who(&comment), 11.5, 400.0, t.muted);
        if change.is_some() {
            ui.label(widgets::line(ui, when, ui.available_width()));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let keep = tr("Keep##a change that an editor made");
                if widgets::quiet(ui, &t, icons::CHECK, keep).clicked() {
                    act = Some(Do::Keep);
                }
                let back = tr("Take back##a change that an editor made");
                if widgets::quiet(ui, &t, icons::UNDO_2, back).clicked() {
                    act = Some(Do::TakeBack);
                }
            });
            return act;
        }
        // With a name in front the date needs a line of its own.
        let named = comment.from.is_some();
        if named {
            ui.label(widgets::line(ui, when.clone(), ui.available_width()));
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if !named {
                ui.label(widgets::line(ui, when, ui.available_width() - 68.0));
            }
            ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, &t, icons::TRASH_2, tr("Delete comment"), false).clicked() {
                    act = Some(Do::Delete);
                }
                let (icon, name) = if comment.resolved {
                    (icons::ROTATE_CCW, tr("Open again##a comment that was dealt with"))
                } else {
                    (icons::CHECK, tr("Resolve##a comment that is dealt with"))
                };
                if widgets::icon_button(ui, &t, icon, name, false).clicked() {
                    cx.edit("resolve comment", |b| {
                        if let Some(c) = b.comments.get_mut(&f.id) {
                            c.resolved = !c.resolved;
                        }
                    });
                }
            });
        });
        act
    }

    fn words(&mut self, ui: &mut Ui, cx: &mut Cx, id: CommentId, text: &str) {
        let mut value = text.to_owned();
        let r = widgets::area(ui, tr("Comment##the note itself"), tr("Write a comment"), &mut value, 1);
        if r.changed() {
            cx.edit_run("comment", None, |b| {
                if let Some(c) = b.comments.get_mut(&id) {
                    c.text = value;
                }
            });
        }
        if r.lost_focus() {
            cx.history.end_run();
        }
        if self.show == Some((id, true)) {
            r.request_focus();
        }
    }
}

/// Words of the book in its own quotation marks, if they do not bring some along.
fn quoted(language: Language, words: &str) -> String {
    let q = language.quotes();
    let marks = [q.open, q.inner_open, "“", "„", "«", "\"", "—"];
    match marks.iter().any(|m| words.starts_with(m)) {
        true => words.into(),
        false => format!("{}{words}{}", q.open, q.close),
    }
}

/// Goes to what an editor left next in the book, from any screen.
pub fn go_on(ctx: &Context, cx: &mut Cx, forward: bool) {
    let all = remarks::from_editors(cx.book);
    let here = place::last_place(ctx).map(|(at, pos)| (at, pos..pos));
    if let Some(found) = remarks::beside(cx.book, &all, here, forward) {
        (cx.nav.node, cx.nav.view) = (remarks::scene_of(found.at), View::Write);
        place::go_back_to(ctx, (found.at, found.range.end));
    }
}

/// Keeps every change of a scene or of the book as one step.
pub fn keep_all(cx: &mut Cx, scene: Option<NodeId>) {
    let found = match scene {
        Some(id) => {
            let scenes = cx.book.scenes_in(id).into_iter();
            scenes.flat_map(|id| remarks::in_text(cx.book, TextRef::Scene(id))).collect()
        }
        None => remarks::from_editors(cx.book),
    };
    let count = cx.edit("keep all changes", |b| remarks::keep_all(b, &found));
    cx.say(count!(count, "Kept {n} change.", "Kept {n} changes."));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_get_the_marks_of_the_book_only_once() {
        assert_eq!(quoted(Language::German, "der Schlüssel"), "„der Schlüssel“");
        assert_eq!(
            quoted(Language::German, "„Es ging ihm nicht gut“, sagte Suna"),
            "„Es ging ihm nicht gut“, sagte Suna"
        );
        assert_eq!(quoted(Language::Turkish, "ışık"), "“ışık”");
        assert_eq!(quoted(Language::Russian, "— Нет"), "— Нет");
    }
}
