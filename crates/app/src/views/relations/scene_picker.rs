//! Choosing the scene in which something starts or ends.

use crate::{i18n::tr, icons, playback::Moment, theme::Theme, widgets};
use eframe::egui::*;
use loom_core::{Book, NodeId, NodeKind, lang};
use std::collections::HashMap;

const ROW: f32 = 30.0;

pub fn title(book: &Book, id: NodeId) -> String {
    match book.get(id) {
        Some(n) if n.title.trim().is_empty() => tr("Untitled scene").into(),
        Some(n) => n.title.clone(),
        None => tr("Deleted scene").into(),
    }
}

/// The name of the chapter, or part, that each scene is in.
fn chapters(book: &Book) -> HashMap<NodeId, String> {
    let (mut out, mut now, mut number) = (HashMap::new(), String::new(), 0);
    for (depth, id) in book.walk() {
        let n = book.node(id);
        match n.kind {
            NodeKind::Scene if depth > 0 => _ = out.insert(id, now.clone()),
            NodeKind::Scene => {}
            kind => {
                let counts = kind == NodeKind::Chapter && book.is_numbered(id);
                number += usize::from(counts);
                now = match n.title.trim() {
                    "" if counts => format!("{} {number}", tr("Chapter")),
                    title => title.into(),
                };
            }
        }
    }
    out
}

/// A button with the chosen scene that opens a list of all scenes in the current order.
/// `open` is the name of an open end. Returns the new choice.
pub fn show(
    ui: &mut Ui,
    t: &Theme,
    book: &Book,
    moment: &Moment,
    name: &'static str,
    open: &str,
    value: Option<NodeId>,
) -> Option<Option<NodeId>> {
    let label = value.map_or(open.to_owned(), |id| title(book, id));
    let r = widgets::dropdown(ui, t, "", name, &label, ui.available_width());
    ui.painter().rect_stroke(r.rect, 8.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
    let popup = Popup::from_toggle_button_response(&r)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .gap(4.0)
        .width(330.0);
    let id = popup.get_id();
    let shown = popup.show(|ui| {
        ui.set_width(330.0);
        list(ui, t, book, moment, id, open, value)
    });
    let Some(shown) = shown else {
        ui.data_mut(|d| d.remove::<String>(id));
        return None;
    };
    if shown.inner.is_some() {
        Popup::close_id(ui.ctx(), id);
    }
    shown.inner.filter(|new| *new != value)
}

fn list(
    ui: &mut Ui,
    t: &Theme,
    book: &Book,
    moment: &Moment,
    id: Id,
    open: &str,
    value: Option<NodeId>,
) -> Option<Option<NodeId>> {
    let kept = ui.data(|d| d.get_temp::<String>(id));
    let just_opened = kept.is_none();
    let mut query = kept.unwrap_or_default();
    let input = widgets::search(ui, t, tr("Find a scene"), tr("Find a scene or chapter"), &mut query);
    if just_opened {
        input.request_focus();
    }
    let enter = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    let mut picked = None;
    ui.spacing_mut().item_spacing.y = 1.0;

    let wanted = lang::lower(book.language, query.trim());
    let chapters = chapters(book);
    let chapter = |id: &NodeId| chapters.get(id).map_or("", String::as_str);
    let has = |s: &str| lang::lower(book.language, s).contains(&wanted);
    let found: Vec<NodeId> = moment
        .order
        .iter()
        .copied()
        .filter(|id| wanted.is_empty() || has(&title(book, *id)) || has(chapter(id)))
        .collect();
    if wanted.is_empty() {
        if widgets::menu_choice(ui, t, icons::CIRCLE, open, value.is_none()).clicked() {
            picked = Some(None);
        }
        if let Some(now) = moment.scene() {
            let label = format!("{} {}", tr("Now:"), title(book, now));
            if widgets::menu_choice(ui, t, icons::CIRCLE_DOT, &label, false).clicked() {
                picked = Some(Some(now));
            }
        }
        widgets::menu_line(ui, t);
    } else if enter && let Some(first) = found.first() {
        picked = Some(Some(*first));
    }
    if found.is_empty() {
        ui.label(widgets::text(tr("No scene matches."), 12.5, 400.0, t.muted));
    }
    let mut area = ScrollArea::vertical().max_height(270.0);
    if just_opened && let Some(at) = found.iter().position(|s| Some(*s) == value) {
        area = area.vertical_scroll_offset((at as f32 - 3.0).max(0.0) * (ROW + 1.0));
    }
    area.show_rows(ui, ROW, found.len(), |ui, rows| {
        for id in &found[rows] {
            if row(ui, t, &title(book, *id), chapter(id), Some(*id) == value).clicked() {
                picked = Some(Some(*id));
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id, query));
    picked
}

fn row(ui: &mut Ui, t: &Theme, title: &str, chapter: &str, on: bool) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    if on || r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 7.0, if on { t.selection } else { t.hover });
    }
    let (y, room) = (rect.center().y, rect.width() - 30.0);
    let place = widgets::line(ui, widgets::text(chapter, 11.5, 400.0, t.muted), room * 0.4);
    let name = widgets::text(title, 13.0, if on { 600.0 } else { 450.0 }, t.text);
    let name = widgets::line(ui, name, room - place.size().x - 10.0);
    widgets::paint_line(ui, rect.left() + 10.0, y, name);
    widgets::paint_line(ui, rect.right() - 14.0 - place.size().x, y, place);
    r.widget_info(|| WidgetInfo::selected(Role::MenuItem, true, on, title));
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Language;

    #[test]
    fn scenes_know_their_chapter() {
        let mut b = Book::new("", "", Language::Turkish);
        let prologue = b.add_node(b.first(), 0, NodeKind::Chapter, "Önsöz").unwrap();
        let first = b.add_node(prologue, 0, NodeKind::Scene, "Işık").unwrap();
        let loose = b.add_node(b.first(), 0, NodeKind::Scene, "").unwrap();
        let c = chapters(&b);
        assert_eq!((c[&first].as_str(), c[&b.scenes()[2]].as_str()), ("Önsöz", "Chapter 1"));
        assert!(!c.contains_key(&loose));
        assert_eq!(
            (title(&b, loose), title(&b, NodeId(99))),
            ("Untitled scene".into(), "Deleted scene".into())
        );
    }
}
