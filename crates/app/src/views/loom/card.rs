//! The small card beside the mouse: what is there, in a few words. And the small signs that
//! card, panel and layers share.

use super::{Names, layer::Target};
use crate::{
    cx::Cx,
    i18n::{count, tr},
    icons,
    theme::serif,
    tree,
    views::write::volume::length,
    widgets,
};
use eframe::egui::*;
use loom_core::{
    Book, NodeId, NodeKind, SheetId,
    story::{Story, Thread, ThreadId},
};
use std::sync::Arc;

const WIDTH: f32 = 290.0;
/// More people than this are counted.
const PEOPLE: usize = 6;

/// `scene` is the one under the mouse, whatever the card is about.
pub fn show(ui: &mut Ui, cx: &mut Cx, story: &Story, names: &Names, target: Target, scene: Option<usize>) {
    let t = cx.theme;
    ui.set_max_width(WIDTH);
    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
    match target {
        Target::Node(id) => node(ui, cx, story, names, id),
        Target::Thread(id) => {
            let Some(thread) = story.thread(id) else { return };
            heading(ui, icon_of(id), &named(&thread.name), t.tint(thread.color));
            if let ThreadId::Character(id) | ThreadId::Place(id) = id
                && let Some(sheet) = cx.book.sheets.get(&id).filter(|s| !s.tagline.is_empty())
            {
                small(ui, &sheet.tagline, 12.5, t.muted);
            }
            small(ui, &count!(thread.scenes.len(), "{n} scene", "{n} scenes"), 12.0, t.muted);
            if let Some(line) = scene.and_then(|at| here(cx.book, story, thread, at)) {
                small(ui, &line, 12.0, t.text);
            }
        }
        Target::Crossing(id, scene) => {
            let Some(thread) = story.thread(id) else { return };
            heading(ui, icon_of(id), &named(&thread.name), t.tint(thread.color));
            let line = tr!("Click to add “{scene}”", scene = scene_name(cx.book, scene));
            small(ui, &line, 12.5, t.text);
        }
        Target::Note(id) => {
            let Some(n) = cx.book.notes.get(&id) else { return };
            let title = if n.title.trim().is_empty() { tr("Untitled note") } else { &n.title };
            heading(ui, icons::STICKY_NOTE, title, t.tint(n.color));
            if !n.text.is_empty() {
                small(ui, &shorten(&n.text, 220), 12.5, t.text);
            }
            if let Some(range) = story.covered(&n.span) {
                let [from, to] =
                    [range.start, range.end - 1].map(|i| scene_name(cx.book, story.scenes[i].id));
                let line = if from == to { from } else { format!("{from}  –  {to}") };
                small(ui, &line, 12.0, t.muted);
            }
        }
        Target::Link(id) => {
            let Some(l) = cx.book.links.iter().find(|l| l.id == id) else { return };
            for (icon, scene) in [(icons::CIRCLE_DOT, l.from), (icons::ARROW_RIGHT, l.to)] {
                let line = format!("{icon}  {}", scene_name(cx.book, scene));
                ui.label(widgets::text(line, 13.0, 600.0, t.text));
            }
            if !l.note.is_empty() {
                small(ui, &l.note, 12.5, t.muted);
            }
        }
    }
}

fn node(ui: &mut Ui, cx: &mut Cx, story: &Story, names: &Names, id: NodeId) {
    let t = cx.theme;
    let Some(n) = cx.book.get(id).cloned() else { return };
    let volume = cx.book.volume_of(id);
    let name = |id: NodeId| names.name(cx.book, id).unwrap_or_default();
    // Where it is, from the book down.
    let mut path = vec![];
    let mut up = cx.book.parent(id);
    while let Some(above) = up {
        path.push(name(above));
        up = cx.book.parent(above);
    }
    path.retain(|p| !p.is_empty());
    path.reverse();
    if !path.is_empty() {
        let color = t.tint(tree::color_of(cx.book, volume));
        ui.label(widgets::text(path.join("  ·  "), 11.5, 600.0, color));
    }
    let mut title = name(id);
    if title.is_empty() && n.kind == NodeKind::Volume {
        title = cx.book.name().to_owned();
    }
    ui.label(widgets::title(title, 16.0, t.text));
    if !n.synopsis.is_empty() {
        small(ui, &shorten(&n.synopsis, 180), 12.5, t.muted);
    }
    let words = cx.counts.words(cx.book, id);
    if n.kind == NodeKind::Scene {
        people(ui, cx, n.pov, &n.characters.iter().copied().collect::<Vec<_>>());
        if let Some(place) = n.place.and_then(|p| cx.book.sheets.get(&p)) {
            let line = format!("{}  {}", icons::MAP_PIN, named(&place.name));
            ui.label(widgets::text(line, 12.0, 500.0, t.tint(place.color)));
        }
    }
    ui.add_space(1.0);
    ui.horizontal(|ui| {
        if n.kind == NodeKind::Scene {
            let (dot, _) = ui.allocate_exact_size(vec2(9.0, 14.0), Sense::hover());
            widgets::status_dot(ui.painter(), &t, dot.center(), n.status);
            ui.label(widgets::text(widgets::status_name(n.status), 12.0, 500.0, t.muted));
        } else {
            let scenes = story.scenes.iter().filter(|s| s.book == book_index(cx.book, volume));
            let scenes = match n.kind {
                NodeKind::Volume => scenes.count(),
                _ => cx.book.scenes_in(id).len(),
            };
            ui.label(widgets::text(count!(scenes, "{n} scene", "{n} scenes"), 12.0, 500.0, t.muted));
        }
        let words = length(cx.book.language, words);
        ui.label(widgets::text(format!("·  {words}"), 12.0, 500.0, t.muted));
    });
}

/// Everybody in the scene as a coloured dot with the name, the one who tells it first.
fn people(ui: &mut Ui, cx: &Cx, teller: Option<SheetId>, all: &[SheetId]) {
    let t = cx.theme;
    let others = all.iter().copied().filter(|p| Some(*p) != teller);
    let here: Vec<_> =
        teller.into_iter().chain(others).filter_map(|id| Some((id, cx.book.sheets.get(&id)?))).collect();
    if here.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 2.0);
        for (id, sheet) in here.iter().take(PEOPLE) {
            let tells = teller == Some(*id);
            let ink = t.tint(sheet.color);
            let name = widgets::text(named(&sheet.name), 12.0, if tells { 650.0 } else { 450.0 }, t.text);
            let name = widgets::line(ui, name, 150.0);
            let (rect, _) = ui.allocate_exact_size(vec2(name.size().x + 20.0, 17.0), Sense::hover());
            let at = pos2(rect.left() + 6.0, rect.center().y);
            if tells {
                let font = FontId::proportional(12.0);
                ui.painter().text(at, Align2::CENTER_CENTER, icons::FEATHER, font, ink);
            } else {
                ui.painter().circle_filled(at, 4.0, ink);
            }
            widgets::paint_line(ui, rect.left() + 14.0, rect.center().y, name);
        }
        if here.len() > PEOPLE {
            ui.label(widgets::text(format!("+{}", here.len() - PEOPLE), 12.0, 500.0, t.muted));
        }
    });
}

/// What is with a thread at one scene: in it, or away since when.
fn here(book: &Book, story: &Story, thread: &Thread, at: usize) -> Option<String> {
    let scene = |i: u32| scene_name(book, story.scenes[i as usize].id);
    let next = thread.scenes.partition_point(|s| (*s as usize) < at);
    let after = thread.scenes.get(next).copied();
    if after == Some(at as u32) {
        return Some(tr!("Here in “{scene}”", scene = scene(at as u32)));
    }
    let before = thread.scenes.get(next.checked_sub(1)?).copied()?;
    let line = match after {
        Some(after) => away((after - before - 1) as usize, &scene(before)),
        None => tr!("Last seen in “{scene}”", scene = scene(before)),
    };
    Some(line)
}

fn heading(ui: &mut Ui, icon: &str, name: &str, color: Color32) {
    ui.label(widgets::text(format!("{icon}  {name}"), 13.5, 600.0, color));
}
fn small(ui: &mut Ui, s: &str, size: f32, color: Color32) {
    ui.label(widgets::text(s, size, 400.0, color));
}
fn shorten(s: &str, most: usize) -> String {
    if s.chars().count() <= most {
        return s.into();
    }
    let cut: String = s.chars().take(most).collect();
    format!("{}…", cut.trim_end())
}

// --- shared by card, panel and layers ------------------------------------------------------

pub fn icon_of(id: ThreadId) -> &'static str {
    match id {
        ThreadId::Plotline(_) => icons::SPLINE,
        ThreadId::Character(_) => icons::USER,
        ThreadId::Place(_) => icons::MAP_PIN,
    }
}
pub fn named(name: &str) -> String {
    if name.trim().is_empty() { tr("Without a name").into() } else { name.into() }
}
/// The title of a scene, also of one that was deleted.
pub fn scene_name(book: &Book, id: NodeId) -> String {
    if book.get(id).is_some() { tree::name(book, id, None) } else { tr("Deleted scene").into() }
}
/// How long someone is not in the story, and since which scene.
pub fn away(scenes: usize, since: &str) -> String {
    count!(scenes, "Away for {n} scene after “{scene}”", "Away for {n} scenes after “{scene}”", scene = since)
}
/// The room short words before a list of fields need, so that the fields begin below each other.
pub fn column(ui: &Ui, words: &[&str], size: f32) -> f32 {
    let width = |s: &&str| widgets::line(ui, widgets::text(*s, size, 500.0, Color32::BLACK), 90.0).size().x;
    words.iter().map(width).fold(28.0, f32::max) + 10.0
}
pub fn book_index(book: &Book, volume: NodeId) -> usize {
    book.volumes().iter().position(|v| *v == volume).unwrap_or(0)
}

/// The number of a book, its sign wherever there is no room for the name.
pub fn numeral(p: &Painter, at: Pos2, number: usize, size: f32, color: Color32) {
    p.text(at, Align2::CENTER_CENTER, number, FontId::new(size, serif()), color);
}
/// One line of text for a painter, cut off with "…" at `width`.
pub fn line(p: &Painter, text: RichText, width: f32) -> Arc<Galley> {
    lines(p, text, width, 1)
}
/// The same with several lines.
pub fn lines(p: &Painter, text: RichText, width: f32, rows: usize) -> Arc<Galley> {
    let mut job = text::LayoutJob::default();
    text.append_to(&mut job, &Style::default(), FontSelection::Default, Align::Center);
    job.wrap = text::TextWrapping { max_width: width.max(1.0), max_rows: rows, ..Default::default() };
    job.wrap.break_anywhere = rows == 1;
    p.layout_job(job)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;
    use loom_core::{Counts, moment::Order};

    #[test]
    fn a_thread_says_where_it_is() {
        let b = sample::book();
        let story = Story::new(&b, Order::Reading, &mut Counts::default(), |_| true);
        let suna = &story.characters[1];
        assert_eq!(suna.scenes, [0, 1, 3, 5, 7]);
        let title = |i: usize| scene_name(&b, story.scenes[i].id);
        let here = |at| here(&b, &story, suna, at).unwrap();
        assert_eq!(here(3), format!("Here in “{}”", title(3)));
        assert_eq!(here(4), format!("Away for 1 scene after “{}”", title(3)));
        let last = story.scenes.len() - 1;
        assert_eq!(here(last), if last == 7 { here(7) } else { format!("Last seen in “{}”", title(7)) });
        let late = Thread { scenes: vec![5], ..suna.clone() };
        assert_eq!(super::here(&b, &story, &late, 2), None, "not met yet");
        assert_eq!(away(4, "Fog"), "Away for 4 scenes after “Fog”");
        assert_eq!(shorten("Işık söner", 4), "Işık…");
    }
}
