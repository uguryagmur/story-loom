//! Boxes, dialogs, panels, and what an empty screen shows.

use super::{danger, primary, secondary, text, title};
use crate::{i18n::tr, theme::Theme};
use eframe::egui::*;

/// A raised box.
pub fn card(t: &Theme) -> Frame {
    Frame::new().fill(t.raised).stroke(Stroke::new(1.0, t.line)).corner_radius(12).inner_margin(16)
}
/// What a screen shows while there is nothing on it. Returns whether the button was clicked.
pub fn empty(
    ui: &mut Ui,
    t: &Theme,
    icon: &str,
    head: &str,
    body: &str,
    action: Option<(&str, &str)>,
) -> bool {
    let mut clicked = false;
    let top = ((ui.available_height() - 220.0) * 0.42).max(16.0);
    ui.vertical_centered(|ui| {
        ui.add_space(top);
        let (rect, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 36.0, t.hover);
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, FontId::proportional(30.0), t.accent);
        ui.add_space(6.0);
        ui.label(title(head, 21.0, t.text));
        ui.scope(|ui| {
            let body = text(body, 14.0, 400.0, t.muted);
            ui.set_max_width(balanced(ui, &body, ui.available_width().min(420.0)));
            ui.label(body);
        });
        if let Some((icon, label)) = action {
            ui.add_space(8.0);
            clicked = primary(ui, t, icon, label).clicked();
        }
    });
    clicked
}
/// The least width in which a text needs no more lines than in `most`: so its last line is not
/// a single word.
fn balanced(ui: &Ui, text: &RichText, most: f32) -> f32 {
    let lines = |width: f32| {
        let text = WidgetText::from(text.clone());
        text.into_galley(ui, Some(TextWrapMode::Wrap), width, TextStyle::Body).rows.len()
    };
    let (wanted, mut low, mut high) = (lines(most), most * 0.5, most);
    if wanted < 2 {
        return most;
    }
    for _ in 0..5 {
        let middle = ((low + high) / 2.0).round();
        if lines(middle) > wanted { low = middle } else { high = middle }
    }
    high
}
/// The widths of dialogs: for a few fields or a list, and for lists with something beside them.
pub const DIALOG: f32 = 560.0;
pub const WIDE_DIALOG: f32 = 760.0;
/// A dialog in the middle of the window. Returns `None` once it should close
/// (Escape or a click outside).
pub fn dialog<R>(ctx: &Context, id: &str, width: f32, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let r = Modal::new(Id::unique(id)).frame(Frame::window(&ctx.global_style())).show(ctx, |ui| {
        ui.set_width(width.min(ui.ctx().content_rect().width() - 60.0));
        add(ui)
    });
    (!r.should_close()).then_some(r.inner)
}
/// Asks before something that cannot be taken back. `None` while the question is open.
pub fn confirm(ctx: &Context, t: &Theme, id: &str, head: &str, body: &str, action: &str) -> Option<bool> {
    dialog(ctx, id, 400.0, |ui| {
        ui.label(title(head, 20.0, t.text));
        ui.label(text(body, 13.5, 400.0, t.muted));
        ui.add_space(10.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if danger(ui, t, "", action).clicked() {
                return Some(true);
            }
            secondary(ui, t, "", tr("Cancel")).clicked().then_some(false)
        })
        .inner
    })
    .unwrap_or(Some(false))
}
/// Gives a side panel the common look and a width the author can change, `width` at first.
/// Show it with [`Panel::show_collapsible`] to let her hide it, too.
pub fn side(t: &Theme, panel: Panel, width: f32) -> Panel {
    let frame = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(12, 10));
    let inner = width - 24.0;
    panel.default_size(inner).size_range(inner * 0.8..=inner * 1.7).frame(frame)
}
/// Two areas side by side with a divider to drag. `ratio` is the share of the left one,
/// `min` the least width of both.
pub fn split(ui: &mut Ui, t: &Theme, name: &str, ratio: &mut f32, min: f32) -> [Rect; 2] {
    const GAP: f32 = 9.0;
    let all = ui.available_rect_before_wrap();
    let room = (all.width() - GAP).max(1.0);
    let least = (min / room).min(0.5);
    let at = |ratio: f32| all.left() + room * ratio.clamp(least, 1.0 - least);
    let bar = |x: f32| Rect::from_x_y_ranges(x..=x + GAP, all.y_range());
    let r = ui.interact(bar(at(*ratio)), ui.make_persistent_id(name), Sense::drag());
    if let Some(p) = r.interact_pointer_pos().filter(|_| r.dragged()) {
        *ratio = ((p.x - GAP / 2.0 - all.left()) / room).clamp(least, 1.0 - least);
    }
    if r.double_clicked() {
        *ratio = 0.5;
    }
    let bar = bar(at(*ratio));
    let active = r.hovered() || r.dragged();
    let stroke = if active { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, t.line) };
    ui.painter().vline(bar.center().x, bar.y_range(), stroke);
    let r = r.on_hover_and_drag_cursor(CursorIcon::ResizeHorizontal);
    r.widget_info(|| WidgetInfo::labeled(Role::Splitter, true, name));
    [all.with_max_x(bar.left()), all.with_min_x(bar.right())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_as_narrow_as_its_lines_allow() {
        let rows = |ui: &Ui, text: &RichText, width| {
            let text = WidgetText::from(text.clone());
            text.into_galley(ui, Some(TextWrapMode::Wrap), width, TextStyle::Body).rows.len()
        };
        let body = RichText::new("Every scene is a card. Add one, and move the cards until it works.");
        let mut out = Context::default().run_ui(RawInput::default(), |ui| {
            let whole = body.clone();
            let most = (100..2000).map(|w| w as f32).find(|w| rows(ui, &whole, *w) == 1).unwrap() - 5.0;
            assert_eq!(rows(ui, &body, most), 2);
            let width = balanced(ui, &body, most);
            assert!(width < most * 0.7, "{width} of {most}");
            assert_eq!(rows(ui, &body, width), 2);
            assert_eq!(balanced(ui, &RichText::new("Short"), 420.0), 420.0);
        });
        out.textures_delta.clear();
    }
}
