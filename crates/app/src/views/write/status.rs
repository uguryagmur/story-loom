//! The line below the text: how long everything is, today's writing, and how large the text is.

use super::{
    volume::{self, Length},
    zoom,
};
use crate::tree::{self, Row};
use crate::{clock, cx::Cx, i18n::tr, widgets};
use eframe::egui::*;
use loom_core::NodeKind;

/// Between two things, and between the left and the right half.
const GAP: f32 = 16.0;
const MIDDLE: f32 = 24.0;
const HEIGHT: f32 = 20.0;

/// Something in the line. What has a low rank stays when it gets narrow.
struct Item {
    rank: u8,
    shown: Shown,
    hint: String,
}
enum Shown {
    Text(String),
    Part(f32),
}

/// `all` are the words of all books. Returns whether the zoom was changed with the mouse: then the
/// text wants the keyboard back.
pub fn ui(ui: &mut Ui, cx: &mut Cx, rows: &[Row], all: usize) -> bool {
    let (left, right) = (lengths(cx, rows, all), today(cx));
    let t = cx.theme;
    let line = |i: &Item| match &i.shown {
        Shown::Text(s) => Some(widgets::line(ui, widgets::text(s, 12.0, 450.0, t.muted), 400.0)),
        Shown::Part(_) => None,
    };
    let measure = |items: Vec<Item>| -> Vec<_> { items.into_iter().map(|i| (line(&i), i)).collect() };
    let (left, right) = (measure(left), measure(right));
    let width = |g: &Option<std::sync::Arc<Galley>>| g.as_ref().map_or(64.0, |g| g.size().x) + GAP;

    let mut wanted: Vec<_> = left.iter().chain(&right).map(|(g, i)| (i.rank, width(g))).collect();
    wanted.sort_by_key(|w| w.0);
    // The zoom stays. Only its slider gives way to the words of the scene and of today.
    let free = ui.available_width() - MIDDLE + GAP;
    let zoom = zoom::width(free - wanted.iter().filter(|w| w.0 < 2).map(|w| w.1).sum::<f32>());
    // Everything up to the last rank for which there is room.
    let room = free - zoom;
    let mut used = 0.0;
    let fits = |(_, width): &&(u8, f32)| {
        used += width;
        used <= room
    };
    let last = wanted.iter().take_while(fits).last().map_or(0, |w| w.0);

    let (whole, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    let changed = zoom::ui(ui, cx, whole.with_min_x(whole.right() - zoom));
    let rect = whole.with_max_x(whole.right() - zoom - GAP);
    let mut place = |x: f32, (g, i): (Option<std::sync::Arc<Galley>>, Item)| {
        let width = width(&g) - GAP;
        let at = Rect::from_min_size(pos2(x, rect.top()), vec2(width, HEIGHT));
        match i.shown {
            Shown::Part(part) => {
                ui.scope_builder(UiBuilder::new().max_rect(at.with_min_y(rect.center().y - 3.0)), |ui| {
                    widgets::progress(ui, &t, part, width);
                });
            }
            Shown::Text(text) => {
                if let Some(g) = g {
                    widgets::paint_line(ui, x, rect.center().y, g);
                }
                let r = ui.interact(at, ui.scope_id().with(i.rank), Sense::hover());
                r.widget_info(|| WidgetInfo::labeled(Role::Label, true, &text));
                if !i.hint.is_empty() {
                    r.on_hover_text(i.hint);
                }
            }
        }
        width
    };
    let mut x = rect.left();
    for item in left.into_iter().filter(|(_, i)| i.rank <= last) {
        x += place(x, item) + GAP;
    }
    let right: Vec<_> = right.into_iter().filter(|(_, i)| i.rank <= last).collect();
    let mut x = rect.right() + GAP - right.iter().map(|(g, _)| width(g)).sum::<f32>();
    for item in right {
        x += place(x, item) + GAP;
    }
    changed
}

fn text(rank: u8, text: String, hint: String) -> Item {
    Item { rank, shown: Shown::Text(text), hint }
}

/// Scene, chapter, book and series.
fn lengths(cx: &mut Cx, rows: &[Row], all: usize) -> Vec<Item> {
    let mut out = vec![];
    let selected = cx.nav.node.and_then(|id| tree::find(rows, id));
    let scene = selected.filter(|i| rows[*i].kind == NodeKind::Scene);
    let chapter = selected.and_then(|i| tree::around(rows, i, NodeKind::Chapter));
    let mut add = |rank, i: usize, said: fn(String) -> String| {
        let n = widgets::number(cx.counts.words(cx.book, rows[i].id));
        out.push(text(rank, said(n), tree::name(cx.book, rows[i].id, rows[i].number)));
    };
    if let Some(i) = scene {
        add(0, i, |n| tr!("Scene {words}##how many words the scene has", words = n));
    }
    if let Some(i) = chapter {
        add(5, i, |n| tr!("Chapter {words}##how many words the chapter has", words = n));
    }
    let volume = cx.volume();
    let length = Length::of(cx, volume);
    let title = tree::name(cx.book, volume, None);
    out.push(text(
        2,
        tr!("Book {length}##such as “Book 20 of 80,000 words”", length = length.spoken(cx.book.language)),
        title,
    ));
    if let Some(part) = length.part() {
        out.push(Item { rank: 3, shown: Shown::Part(part), hint: String::new() });
    }
    if cx.book.is_series() {
        let hint = tr!("The whole series: {words}", words = volume::length(cx.book.language, all));
        let all = widgets::number(all);
        out.push(text(4, tr!("All books {words}##how many words they have", words = all), hint));
    }
    out
}

/// The words of today, the goal and the language.
fn today(cx: &Cx) -> Vec<Item> {
    let written = cx.book.days.get(&clock::today()).map_or(0, |d| d.net.max(0)) as usize;
    let mut out = vec![];
    let language = cx.book.language.native();
    out.push(Item { rank: 7, shown: Shown::Text(language.into()), hint: String::new() });
    let words = widgets::number(written);
    let mut said = tr!("Today {words}##how many words she wrote today", words = words);
    let mut part = None;
    if let Some(goal) = cx.book.goals.daily_words.filter(|g| *g > 0) {
        let goal_text = widgets::number(goal as usize);
        said = tr!(
            "Today {words} of {goal}##words written today, and the goal",
            words = words,
            goal = goal_text
        );
        part = Some(written as f32 / goal as f32);
    }
    let what = match cx.book.language.counts_characters() {
        true => tr("Characters written today##length of a text"),
        false => tr("Words written today"),
    };
    out.push(text(1, said, what.into()));
    // Behind the words, as at the length of the book.
    out.extend(part.map(|p| Item { rank: 6, shown: Shown::Part(p), hint: String::new() }));
    out
}
