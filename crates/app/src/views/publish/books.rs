//! The books of a series: how they look in lists, and the picker for one of them.

use crate::{
    cx::Cx,
    i18n::tr,
    icons,
    theme::{Theme, mix},
    tree,
    widgets::{self, line, paint_line, text},
};
use eframe::egui::*;
use loom_core::{Book, NodeId, Rgb};

/// Width of the button of [`choose`] without a name.
pub const COMPACT: f32 = 54.0;

const SPINE: Vec2 = vec2(17.0, 21.0);

/// A book on the shelf of the project.
#[derive(Clone, Debug, PartialEq)]
pub struct Shelved {
    pub id: NodeId,
    pub name: String,
    /// The first book of the series is number one.
    pub number: usize,
    pub color: Rgb,
}

/// The books of the project in their order.
pub fn shelf(book: &Book) -> Vec<Shelved> {
    let shelved = |(i, id): (usize, &NodeId)| Shelved {
        id: *id,
        name: tree::name(book, *id, Some(i + 1)),
        number: i + 1,
        // The same as on the loom.
        color: book.get_volume(*id).and_then(|v| v.color).unwrap_or(Rgb::nth(i + 1)),
    };
    book.volumes().iter().enumerate().map(shelved).collect()
}

/// A small book with its number, its left edge at `x`. Returns where it ends.
pub fn spine(ui: &Ui, painter: &Painter, t: &Theme, x: f32, y: f32, book: &Shelved) -> f32 {
    let rect = Rect::from_min_size(pos2(x, y - SPINE.y / 2.0), SPINE);
    let color = t.tint(book.color);
    painter.rect_filled(rect, CornerRadius { nw: 2, sw: 2, ne: 4, se: 4 }, color);
    let fold = Rect::from_x_y_ranges(x + 2.5..=x + 3.5, rect.y_range());
    painter.rect_filled(fold, 0.0, mix(color, t.raised, 0.5));
    let number = line(ui, text(book.number.to_string(), 11.0, 700.0, t.raised), f32::INFINITY);
    let at = pos2(rect.center().x + 1.5, y) - number.size() / 2.0;
    painter.galley(at, number, t.raised);
    rect.right()
}

/// The book the screen is about. Shown only in a series.
pub fn picker(ui: &mut Ui, cx: &mut Cx, width: f32) {
    if !cx.book.is_series() {
        return;
    }
    let now = cx.volume();
    if let Some(Some(volume)) = choose(ui, &cx.theme, tr("Book"), &shelf(cx.book), Some(now), false, width) {
        cx.open_volume(volume);
    }
}

/// A button with the chosen book, at most so wide, and a menu with the others. With `all`,
/// all books together (`None`) can be chosen, too. Returns a new choice.
pub fn choose(
    ui: &mut Ui,
    t: &Theme,
    name: &str,
    shelf: &[Shelved],
    now: Option<NodeId>,
    all: bool,
    width: f32,
) -> Option<Option<NodeId>> {
    let book = now.and_then(|id| shelf.iter().find(|b| b.id == id));
    let title = book.map_or(tr("All books"), |b| &b.name);
    let label = (width > COMPACT).then(|| line(ui, text(title, 13.0, 600.0, t.text), width - 68.0));
    let size = vec2(label.as_ref().map_or(COMPACT, |l| l.size().x + 68.0), 34.0);
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&r));
    let how = ui.ctx().animate_bool(r.id, r.hovered() || r.has_focus() || open);
    let edge = Stroke::new(1.0, mix(t.line, t.accent, how));
    ui.painter().rect(rect, 9.0, mix(t.raised, t.hover, how * 0.6), edge, StrokeKind::Inside);
    let y = rect.center().y;
    sign(ui, t, rect.left() + 11.0, y, book);
    if let Some(label) = label {
        paint_line(ui, rect.left() + 38.0, y, label);
    }
    let font = FontId::proportional(12.0);
    let arrow = pos2(rect.right() - 15.0, y);
    ui.painter().text(arrow, Align2::CENTER_CENTER, icons::CHEVRON_DOWN, font, t.muted);
    let said = format!("{name}: {title}");
    r.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, &said));
    let mut chosen = None;
    widgets::menu(&r, 220.0, |ui| {
        ui.set_max_width(340.0);
        ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            if all {
                if item(ui, t, None, now.is_none()).clicked() {
                    chosen = Some(None);
                }
                widgets::menu_line(ui, t);
            }
            for book in shelf {
                if item(ui, t, Some(book), now == Some(book.id)).clicked() {
                    chosen = Some(Some(book.id));
                }
            }
        });
    });
    r.on_hover_text(said).on_hover_cursor(CursorIcon::PointingHand);
    chosen.filter(|c| *c != now)
}

fn sign(ui: &Ui, t: &Theme, x: f32, y: f32, book: Option<&Shelved>) {
    match book {
        Some(book) => _ = spine(ui, ui.painter(), t, x, y, book),
        None => {
            _ = paint_line(ui, x, y, line(ui, text(icons::LIBRARY, 16.0, 400.0, t.accent), 20.0));
        }
    }
}

/// A line of the menu: a book, or all of them.
fn item(ui: &mut Ui, t: &Theme, book: Option<&Shelved>, on: bool) -> Response {
    let name = book.map_or(tr("All books"), |b| &b.name);
    let label = line(ui, text(name, 13.0, if on { 600.0 } else { 450.0 }, t.text), 270.0);
    let wanted = label.size().x + 56.0;
    let width = if ui.is_sizing_pass() { wanted } else { ui.available_width() };
    let (rect, r) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    if on || r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 7.0, if on { t.selection } else { t.hover });
    }
    let y = rect.center().y;
    sign(ui, t, rect.left() + 10.0, y, book);
    paint_line(ui, rect.left() + 38.0, y, label);
    r.widget_info(|| WidgetInfo::selected(Role::MenuItem, true, on, name));
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample;

    #[test]
    fn books_have_numbers_colours_and_names() {
        let mut b = sample::series();
        let two = b.volumes()[1];
        *b.title_mut(two) = " ".into();
        b.volume_mut(two).color = Some(Rgb([1, 2, 3]));
        let shelf = shelf(&b);
        let seen: Vec<_> = shelf.iter().map(|s| (s.number, s.name.as_str())).collect();
        assert_eq!(seen, [(1, "The Salt Road"), (2, "Book 2"), (3, "The Last Lamp")]);
        assert_eq!(shelf[1].color, Rgb([1, 2, 3]));
        assert_ne!(shelf[0].color, shelf[2].color);
    }
}
