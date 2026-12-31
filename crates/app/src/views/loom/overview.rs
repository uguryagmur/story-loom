//! The whole line in one strip: where the window is, and where the scenes in focus are.

use super::{LoomView, layers::color_of};
use crate::{cx::Cx, i18n::tr, theme};
use eframe::egui::*;
use loom_core::story::Story;

const HEIGHT: f32 = 30.0;

impl LoomView {
    pub(super) fn overview(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Story) {
        let t = cx.theme;
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::click_and_drag());
        r.widget_info(|| WidgetInfo::labeled(Role::ScrollBar, true, tr("Overview")));
        let Some(axis) = self.axis.clone().filter(|a| a.len() == story.scenes.len() && !a.is_empty()) else {
            ui.ctx().request_repaint(); // drawn once the canvas knows its size
            return;
        };
        let focus = self.focus(ui.ctx(), cx, story);
        let end = axis.x(axis.len()) - axis.x(0);
        let to = |x: f32| rect.left() + (x - axis.x(0)) / end * rect.width();
        let p = ui.painter().with_clip_rect(rect);
        for book in &story.books {
            let cells = axis.cells(&book.scenes);
            let bar = Rect::from_x_y_ranges(to(cells.min)..=to(cells.max), rect.y_range());
            let color = color_of(cx.book, book.id);
            p.rect_filled(bar.shrink2(vec2(1.0, 0.0)), 5.0, theme::mix(t.wash(color), t.tint(color), 0.12));
        }
        if focus.count().is_some() {
            // One line per point at most, however many scenes there are.
            let mut last = f32::MIN;
            for i in (0..story.scenes.len()).filter(|i| focus.has(*i)) {
                let x = to(axis.middle(i)).round();
                if x > last {
                    p.vline(x, rect.shrink(5.0).y_range(), Stroke::new(1.0, t.accent));
                    last = x;
                }
            }
        }
        let window = Rect::from_x_y_ranges(
            to(axis.area.min).max(rect.left())..=to(axis.area.max).min(rect.right()),
            rect.y_range(),
        );
        for side in [rect.with_max_x(window.left()), rect.with_min_x(window.right())] {
            p.rect_filled(side, 0.0, t.panel.gamma_multiply(0.6));
        }
        p.rect_stroke(window, 5.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
        if let Some(at) = r.interact_pointer_pos().filter(|_| r.dragged() || r.clicked()) {
            let middle = (at.x - rect.left()) / rect.width() * end;
            self.camera.jump_to((axis.scale, middle - axis.area.span() / 2.0));
            ui.ctx().request_repaint();
        }
        r.on_hover_cursor(CursorIcon::Grab);
    }
}
