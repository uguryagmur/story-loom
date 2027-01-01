//! What an editor has changed in the book and the author has not decided: a bar above the text to
//! go from one to the next, and a list beside it.

use crate::{
    cx::Cx,
    editor::{remarks, settle},
    i18n::{count, msg, tr},
    icons,
    theme::{Theme, mix, serif},
    tree, widgets,
};
use eframe::egui::{Layout as Flow, text::LayoutJob, *};
use loom_core::{Book, NodeId, Pos, TextRef, TrackedChange};
use std::{ops::Range, rc::Rc};

/// The height of a card that was not shown yet, and the space below each.
const USUAL: f32 = 92.0;
const GAP: f32 = 8.0;
/// A card shows so many characters of the old and of the new words.
const SHOWN: usize = 220;

pub type Place = (TextRef, Range<Pos>);

struct Item {
    at: TextRef,
    change: TrackedChange,
    /// The chapter and the scene it is in.
    chapter: String,
    scene: String,
}

#[derive(Default)]
pub struct Changes {
    revision: Option<u64>,
    all: Rc<Vec<Item>>,
    heights: Vec<f32>,
    /// The list is open.
    pub listed: bool,
    /// The change to go to in the text.
    pub go: Option<Place>,
    /// Somebody wants to see them: goes to the first one.
    pub start: bool,
    /// The one the cursor was in, to bring its card into view when it is another one.
    current: Option<usize>,
    /// "Reject all" was clicked and waits for an answer.
    asks: bool,
}

/// Whether there is something to decide. In the copy of an editor it is not for him to do.
pub fn wait(book: &Book) -> bool {
    book.editorial.is_none() && book.scenes().into_iter().any(|id| book.node(id).text.has_changes())
}

/// Accepts or rejects everything as one step.
pub fn settle_all(cx: &mut Cx, take: bool) {
    let n = cx.book.tracked_changes().len();
    let label = if take { msg!("accept all changes") } else { msg!("reject all changes") };
    // Apart from the words typed just before.
    cx.history.end_run();
    cx.edit(label, |b| b.settle_changes(take));
    cx.say(match take {
        true => count!(n, "Accepted {n} change.", "Accepted {n} changes."),
        false => count!(n, "Rejected {n} change.", "Rejected {n} changes."),
    });
}

fn items(book: &Book) -> Vec<Item> {
    if !wait(book) {
        return vec![];
    }
    let titles = tree::titles(book);
    let titled = |id: Option<NodeId>| id.and_then(|id| titles.get(&id));
    let item = |(at, change)| {
        let scene = titled(remarks::scene_of(at));
        let name = |f: fn(&tree::Titled) -> &String| scene.map(f).cloned().unwrap_or_default();
        Item { at, change, chapter: name(|t| &t.up), scene: name(|t| &t.name) }
    };
    book.tracked_changes().into_iter().map(item).collect()
}

/// The place in `new` of what comes after the change that was the `i`th of `old`.
fn after(old: &[Item], new: &[Item], i: usize) -> Option<usize> {
    let (at, start) = (old[i].at, old[i].change.range.start);
    let before = old.iter().take_while(|o| o.at != at).count();
    let earlier = |n: &&Item| n.at == at && n.change.range.start < start;
    let next = before + new.iter().skip(before).take_while(earlier).count();
    if next < new.len() { Some(next) } else { (!new.is_empty()).then_some(0) }
}

impl Changes {
    /// Call before anything is shown.
    pub fn update(&mut self, cx: &Cx) {
        if self.revision.replace(*cx.revision) != Some(*cx.revision) {
            self.all = Rc::new(items(cx.book));
            self.heights.resize(self.all.len(), USUAL);
            self.asks &= !self.all.is_empty();
        }
    }
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// The change that is selected or has the cursor in it.
    fn at(&self, selected: Option<&Place>) -> Option<usize> {
        let (at, r) = selected?;
        let holds = |i: &Item| {
            let c = &i.change.range;
            i.at == *at && c.start <= r.start && r.end <= c.end
        };
        // Between two neighbours the cursor belongs to the one that starts there.
        let exact = |i: &Item| holds(i) && i.change.range.start == r.start;
        self.all.iter().position(exact).or_else(|| self.all.iter().position(holds))
    }

    fn visit(&mut self, i: usize) {
        self.go = self.all.get(i).map(|item| (item.at, item.change.range.clone()));
    }
    fn step(&mut self, cx: &Cx, selected: Option<&Place>, forward: bool) {
        let last = self.all.len().saturating_sub(1);
        let to = match self.at(selected) {
            Some(i) if forward => {
                if i == last {
                    0
                } else {
                    i + 1
                }
            }
            Some(i) => i.checked_sub(1).unwrap_or(last),
            None => self.nearest(cx, selected, forward),
        };
        self.visit(to);
    }
    /// From a cursor outside of every change.
    fn nearest(&self, cx: &Cx, selected: Option<&Place>, forward: bool) -> usize {
        let last = self.all.len().saturating_sub(1);
        let start = if forward { 0 } else { last };
        let Some((at, r)) = selected else { return start };
        let Some(scene) = remarks::scene_of(*at) else { return start };
        let scenes = cx.book.scenes();
        let rank = |at: TextRef, pos: Pos| {
            let id = remarks::scene_of(at)?;
            let text = cx.book.text(TextRef::Scene(id))?;
            Some((scenes.iter().position(|s| *s == id)?, remarks::order(text, at, pos)))
        };
        let here = rank(TextRef::Scene(scene), r.start).filter(|_| *at == TextRef::Scene(scene));
        let here = here.or_else(|| rank(*at, r.start));
        // Those in footnotes stand behind the others of their scene in the list.
        let near = self.all.iter().enumerate().filter_map(|(i, item)| {
            let there = rank(item.at, item.change.range.start);
            (if forward { there > here } else { there < here }).then_some((there, i))
        });
        let found = if forward { near.min() } else { near.max() };
        found.map_or(start, |f| f.1)
    }

    /// Accepts or rejects one and goes on to the next.
    fn decide(&mut self, cx: &mut Cx, i: usize, take: bool) {
        let old = self.all.clone();
        let Some(item) = old.get(i) else { return };
        settle::decide(cx, item.at, &item.change.range, take);
        if i < self.heights.len() {
            self.heights.remove(i);
        }
        self.update(cx);
        match after(&old, &self.all, i) {
            Some(next) => self.visit(next),
            None => cx.say(tr("All changes are decided.")),
        }
    }

    /// Above the text. Returns whether the list was opened or closed.
    pub fn bar(&mut self, ui: &mut Ui, cx: &mut Cx, selected: Option<Place>, listed: bool) -> bool {
        let t = cx.theme;
        let now = self.at(selected.as_ref());
        if std::mem::take(&mut self.start) {
            self.visit(now.unwrap_or(0));
        }
        let (accept, reject) = (tr("Accept##a change"), tr("Reject##a change"));
        let (accept_all, reject_all) = (tr("Accept all##changes"), tr("Reject all##changes"));
        let width = |label: &str| {
            widgets::line(ui, widgets::text(label, 13.5, 500.0, t.text), 300.0).size().x
                + 2.0 * ui.spacing().button_padding.x
                + 24.0
        };
        const LABEL: f32 = 130.0;
        let icons = 4.0 * 34.0;
        let named = LABEL + icons + width(accept) + width(reject);
        let room = ui.available_width();
        let words = room >= named;
        let all = room >= named + width(accept_all) + width(reject_all) + 60.0;
        let (mut toggled, mut settled) = (false, None);
        ui.allocate_ui_with_layout(vec2(room, 34.0), Flow::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if widgets::icon_button(ui, &t, icons::LIST, tr("List of all changes"), listed).clicked() {
                toggled = true;
            }
            if all {
                if widgets::quiet(ui, &t, "", reject_all).clicked() {
                    self.asks = true;
                }
                if widgets::quiet(ui, &t, "", accept_all).clicked() {
                    settled = Some(true);
                }
                let (line, _) = ui.allocate_exact_size(vec2(9.0, 20.0), Sense::hover());
                ui.painter().vline(line.center().x, line.y_range(), Stroke::new(1.0, t.line));
            } else {
                let more = widgets::icon_button(ui, &t, icons::ELLIPSIS, tr("All changes at once"), false);
                widgets::menu(&more, 200.0, |ui| {
                    if widgets::menu_item(ui, &t, icons::CHECK, accept_all, None).clicked() {
                        settled = Some(true);
                    }
                    if widgets::menu_item(ui, &t, icons::X, reject_all, None).clicked() {
                        self.asks = true;
                    }
                });
            }
            ui.add_enabled_ui(now.is_some(), |ui| {
                for (take, icon, label) in [(false, icons::X, reject), (true, icons::CHECK, accept)] {
                    let r = match words {
                        true => widgets::secondary(ui, &t, icon, label),
                        false => widgets::icon_button(ui, &t, icon, label, false),
                    };
                    let hint = tr("Go to a change first, with the arrows or in the list");
                    if r.on_disabled_hover_text(hint).clicked()
                        && let Some(i) = now
                    {
                        self.decide(cx, i, take);
                    }
                }
            });
            if widgets::icon_button(ui, &t, icons::CHEVRON_DOWN, tr("Next change"), false).clicked() {
                self.step(cx, selected.as_ref(), true);
            }
            if widgets::icon_button(ui, &t, icons::CHEVRON_UP, tr("Previous change"), false).clicked() {
                self.step(cx, selected.as_ref(), false);
            }
            ui.with_layout(Flow::left_to_right(Align::Center), |ui| self.label(ui, cx, now));
        });
        if let Some(take) = settled {
            settle_all(cx, take);
        }
        if self.asks {
            let head = tr("Reject all changes?");
            let body = tr(
                "Your text stays as it was before the editor worked on it. One undo brings the changes back.",
            );
            match widgets::confirm(ui.ctx(), &t, "reject-changes", head, body, tr("Reject all##changes")) {
                Some(true) => {
                    self.asks = false;
                    settle_all(cx, false);
                }
                Some(false) => self.asks = false,
                None => {}
            }
        }
        toggled
    }

    fn label(&self, ui: &mut Ui, cx: &Cx, now: Option<usize>) {
        let t = cx.theme;
        let n = self.all.len();
        let many = match now {
            Some(i) => tr!("Change {n} of {all}", n = i + 1, all = n),
            None => count!(n, "{n} change", "{n} changes"),
        };
        let name = cx.book.received.as_ref().map(|r| r.editor.trim()).filter(|e| !e.is_empty());
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.add(Label::new(widgets::text(many, 13.0, 600.0, t.text)).truncate());
        if let Some(name) = name.filter(|_| ui.available_width() > 60.0) {
            ui.add(Label::new(widgets::text(name, 12.5, 400.0, t.muted)).truncate());
        }
    }

    /// The list beside the text. Returns whether it stays.
    pub fn list(&mut self, ui: &mut Ui, cx: &mut Cx, selected: Option<Place>) -> bool {
        let t = cx.theme;
        let now = self.at(selected.as_ref());
        let moved = std::mem::replace(&mut self.current, now) != now;
        let mut stays = true;
        ui.horizontal(|ui| {
            ui.label(widgets::title(tr("Changes##by an editor"), 16.0, t.text));
            ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                stays = !widgets::icon_button(ui, &t, icons::X, tr("Close the list"), false).clicked();
            });
        });
        ui.add_space(4.0);
        let all = self.all.clone();
        let mut act = None;
        ScrollArea::vertical().id_salt("changes").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            // Only the cards in view are made: an editor may leave thousands.
            let view = ui.clip_rect().expand(200.0);
            let mut chapter = None;
            for (i, item) in all.iter().enumerate() {
                if chapter != Some(&item.chapter) {
                    chapter = Some(&item.chapter);
                    ui.add_space(if i == 0 { 0.0 } else { 8.0 });
                    let above = if item.chapter.is_empty() { &item.scene } else { &item.chapter };
                    ui.add(Label::new(widgets::text(above, 12.0, 600.0, t.muted)).truncate());
                    ui.add_space(6.0);
                }
                let height = self.heights.get(i).copied().unwrap_or(USUAL);
                let place = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), height));
                let show = moved && now == Some(i);
                if !view.intersects(place) && !show {
                    ui.allocate_space(place.size() + vec2(0.0, GAP));
                    continue;
                }
                let r = ui.push_id(i, |ui| card(ui, &t, item, now == Some(i))).inner;
                act = act.or(r.inner.map(|a| (i, a)));
                if let Some(h) = self.heights.get_mut(i) {
                    *h = r.response.rect.height();
                }
                ui.add_space(GAP);
                if show {
                    r.response.scroll_to_me(None);
                }
            }
        });
        match act {
            Some((i, Act::Go)) => self.visit(i),
            Some((i, Act::Decide(take))) => self.decide(cx, i, take),
            None => {}
        }
        stays
    }
}

#[derive(Clone, Copy)]
enum Act {
    Go,
    Decide(bool),
}

fn card(ui: &mut Ui, t: &Theme, item: &Item, on: bool) -> InnerResponse<Option<Act>> {
    let card = widgets::card(t).inner_margin(10);
    let card = if on { card.stroke(Stroke::new(1.0, t.accent)) } else { card };
    card.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 4.0;
        let mut act = None;
        ui.add(Label::new(widgets::text(&item.scene, 11.5, 400.0, t.muted)).truncate());
        let words = ui.add(Label::new(marked(t, &item.change)).wrap().sense(Sense::click()));
        let plain = [&item.change.removed, &item.change.added].map(|s| s.trim()).join(" ");
        words.widget_info(|| WidgetInfo::labeled(Role::Link, true, plain.trim()));
        let words = words.on_hover_cursor(CursorIcon::PointingHand);
        if words.on_hover_text(tr("Go to these words")).clicked() {
            act = Some(Act::Go);
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let accept = tr("Accept this change##of an editor");
            if widgets::quiet_named(ui, t, icons::CHECK, tr("Accept##a change"), accept, None).clicked() {
                act = Some(Act::Decide(true));
            }
            let reject = tr("Reject this change##of an editor");
            if widgets::quiet_named(ui, t, icons::X, tr("Reject##a change"), reject, None).clicked() {
                act = Some(Act::Decide(false));
            }
        });
        act
    })
}

/// The old words struck out and the new ones red and underlined, as in the text.
fn marked(t: &Theme, change: &TrackedChange) -> LayoutJob {
    let font = FontId::new(14.0, serif());
    let mut job = LayoutJob::default();
    if !change.removed.is_empty() {
        let strikethrough = Stroke::new(1.0, t.danger);
        let old = TextFormat { font_id: font.clone(), color: t.muted, strikethrough, ..Default::default() };
        job.append(&shown(&change.removed), 0.0, old);
    }
    if !change.added.is_empty() {
        let underline = Stroke::new(1.0, mix(t.raised, t.danger, 0.6));
        let new = TextFormat { font_id: font, color: t.danger, underline, ..Default::default() };
        job.append(&shown(&change.added), if job.is_empty() { 0.0 } else { 6.0 }, new);
    }
    if change.blocks > 0 {
        let what = count!(change.blocks, "{n} picture, table or break", "{n} pictures, tables or breaks");
        let look = TextFormat { font_id: FontId::proportional(13.0), color: t.muted, ..Default::default() };
        job.append(&what, if job.is_empty() { 0.0 } else { 6.0 }, look);
    }
    job
}

/// On a few lines, with a sign for the end of a paragraph.
fn shown(words: &str) -> String {
    let words = words.replace('\n', " ¶ ");
    let words = if words.trim().is_empty() { "␣".into() } else { words };
    match words.char_indices().nth(SHOWN) {
        Some((end, _)) => format!("{}…", words[..end].trim_end()),
        None => words,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(scene: u64, byte: usize) -> Item {
        let range = Pos::new(0, byte)..Pos::new(0, byte + 1);
        let change = TrackedChange { range, ..TrackedChange::default() };
        Item { at: TextRef::Scene(NodeId(scene)), change, chapter: String::new(), scene: String::new() }
    }

    #[test]
    fn after_a_decision_comes_the_next_one() {
        let old = [item(1, 2), item(1, 9), item(2, 4)];
        assert_eq!(after(&old, &[item(1, 8), item(2, 4)], 0), Some(0));
        assert_eq!(after(&old, &[item(1, 2), item(2, 4)], 1), Some(1), "in the next scene");
        assert_eq!(after(&old, &[item(1, 2), item(1, 9)], 2), Some(0), "round to the first");
        assert_eq!(after(&old[..1], &[], 0), None);
    }

    #[test]
    fn long_changes_are_cut_and_spaces_are_seen() {
        assert_eq!(shown("ış\nık"), "ış ¶ ık");
        assert_eq!(shown(" "), "␣");
        assert_eq!(shown(&"ş".repeat(900)).chars().count(), SHOWN + 1);
    }
}
