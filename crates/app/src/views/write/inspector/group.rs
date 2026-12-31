//! A part of the inspector that folds away. Folded, it still says in a line what is in it, so
//! that nothing is forgotten there. What is folded stays so until the program ends.

use crate::{theme::Theme, widgets};
use eframe::egui::{collapsing_header::CollapsingState, *};

const ROW: f32 = 32.0;

/// `key` is its name in the memory of the window; `open` whether it is open the first time.
pub fn show(
    ui: &mut Ui,
    t: &Theme,
    key: &str,
    name: &str,
    open: bool,
    summary: &str,
    add: impl FnOnce(&mut Ui),
) {
    let mut state = CollapsingState::load_with_default_open(ui.ctx(), Id::unique(("inspector", key)), open);
    ui.add_space(5.0);
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let lit = r.hovered() || r.has_focus();
    ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, t.line));
    let (y, color) = (rect.center().y + 1.0, if lit { t.text } else { t.muted });
    let label = widgets::line(ui, widgets::text(name, 12.5, 600.0, t.text), rect.width() - 24.0);
    let end = widgets::paint_line(ui, rect.left(), y, label);

    let how = state.openness(ui.ctx());
    let middle = pos2(rect.right() - 8.0, y);
    let turn = emath::Rot2::from_angle((how - 1.0) * std::f32::consts::FRAC_PI_2);
    let arrow = [vec2(-3.5, -1.8), vec2(0.0, 1.8), vec2(3.5, -1.8)].map(|v| middle + turn * v);
    ui.painter().add(Shape::line(arrow.to_vec(), Stroke::new(1.4, color)));
    if how < 1.0 && !summary.is_empty() {
        let room = middle.x - 14.0 - (end + 12.0);
        let quiet = widgets::text(summary, 12.0, 400.0, t.muted.gamma_multiply(1.0 - how));
        let g = widgets::line(ui, quiet, room.max(0.0));
        widgets::paint_line(ui, middle.x - 14.0 - g.size().x, y, g);
    }
    r.widget_info(|| WidgetInfo::selected(Role::Button, true, state.is_open(), name));
    if r.clicked() {
        state.toggle(ui);
    }
    let opening = state.is_open() && how < 1.0;
    if let Some(body) = state.show_body_unindented(ui, add)
        && opening
    {
        // What opens at the lower edge comes into view.
        body.response.scroll_to_me(None);
    }
}
