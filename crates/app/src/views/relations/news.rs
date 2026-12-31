//! What changes in the current scene, in a corner of the chart: who and what is new, what is over.

use super::{
    Act, Look, Selection, kinds,
    paint::{self, Person},
    presence,
};
use crate::{cx::Cx, i18n::tr, icons, views::publish::books::spine, widgets};
use eframe::egui::*;

/// Lines of news before the rest is only counted.
const MOST: usize = 4;
const ROW: f32 = 24.0;
const GAP: f32 = 8.0;

struct News {
    icon: &'static str,
    color: Color32,
    text: String,
    over: bool,
    select: Selection,
}

fn news(cx: &Cx, look: &Look) -> Vec<News> {
    let (t, chart) = (cx.theme, &cx.book.chart);
    let on = |id| chart.nodes.iter().any(|n| n.sheet == id) && cx.book.sheets.contains_key(&id);
    let mut out = vec![];
    for n in chart.nodes.iter().filter(|n| on(n.sheet)) {
        let state = presence::of(&n.span, look.moment);
        if state.new || state.ended {
            let does = if state.new { tr("comes into the story") } else { tr("has left the story") };
            let text = format!("{} {does}", paint::name_of(cx.book, n.sheet));
            let select = Selection::one(n.sheet);
            out.push(News { icon: icons::USER, color: t.accent, text, over: state.ended, select });
        }
    }
    let ties = chart.relations.iter().filter(|r| on(r.from) && on(r.to) && !look.hidden.contains(&r.kind));
    for r in ties {
        let state = presence::of(&r.span, look.moment);
        if state.new || state.ended {
            let (icon, color) = (kinds::icon(r.kind), kinds::color(&t, r.kind));
            let (text, select) = (paint::describe(cx.book, r), Selection::Relation(r.id));
            out.push(News { icon, color, text, over: state.ended, select });
        }
    }
    out.sort_by_key(|n| n.over);
    out
}

/// The book of the current scene and the news, where they cover the fewest `people`.
pub fn plate(ui: &Ui, cx: &Cx, canvas: Rect, look: &Look, people: &[Person], acts: &mut Vec<Act>) {
    let (t, book) = (cx.theme, look.moment.book());
    let mut all = news(cx, look);
    if look.moment.now.is_none() || (book.is_none() && all.is_empty()) {
        return;
    }
    let more = all.len().saturating_sub(MOST);
    all.truncate(MOST);
    let room = (canvas.width() * 0.42).min(330.0);
    let head = book.map(|b| (b, widgets::line(ui, widgets::title(&b.name, 14.0, t.text), room - 42.0)));
    let line = |n: &News| {
        let color = if n.over { t.muted } else { t.text };
        widgets::line(ui, widgets::text(&n.text, 12.5, 500.0, color), room - 90.0)
    };
    let lines: Vec<_> = all.iter().map(line).collect();
    let rest = (more > 0).then(|| {
        widgets::line(ui, widgets::text(format!("+{more} {}", tr("more")), 12.0, 450.0, t.muted), 90.0)
    });
    let wide = lines.iter().map(|l| l.size().x + 90.0).fold(0.0, f32::max);
    let wide = head.as_ref().map_or(wide, |h| wide.max(h.1.size().x + 42.0));
    let rows = lines.len() as f32 * ROW + if rest.is_some() { ROW } else { 0.0 };
    let top = if head.is_some() { 31.0 } else { 6.0 };
    let size = vec2(wide, top + rows + if rows > 0.0 { 6.0 } else { 0.0 });

    // Judged by a usual size, so that it stays in its corner from scene to scene.
    let (view, usual) = (canvas.shrink(GAP), vec2(room, 110.0));
    let corner = |align: Align2, size: Vec2| align.align_size_within_rect(size, view);
    let covers = |align: &Align2| {
        let rect = corner(*align, usual);
        people.iter().filter(|p| p.shown && p.rect().intersects(rect)).count()
    };
    let corners = [Align2::LEFT_TOP, Align2::RIGHT_TOP, Align2::LEFT_BOTTOM, Align2::RIGHT_BOTTOM];
    let rect = corner(corners.into_iter().min_by_key(covers).unwrap_or(corners[0]), size);
    let id = ui.scope_id().with("news");
    let r = ui.interact(rect, id, Sense::click_and_drag());
    let spoken = book.map_or(tr("New in this scene").into(), |b| format!("{} {}", tr("Scene in"), b.name));
    r.widget_info(|| WidgetInfo::labeled(Role::Note, true, &spoken));

    ui.painter().add(t.shadow(8).as_shape(rect, 10));
    ui.painter().rect(rect, 10, t.raised, Stroke::new(1.0, t.line), StrokeKind::Inside);
    if let Some((book, name)) = head {
        let y = rect.top() + 15.5;
        let x = spine(ui, ui.painter(), &t, rect.left() + 8.0, y, book);
        widgets::paint_line(ui, x + 8.0, y, name);
    }
    let row = |i: usize| {
        let top = rect.top() + top + i as f32 * ROW;
        Rect::from_x_y_ranges(rect.left() + 4.0..=rect.right() - 4.0, top..=top + ROW)
    };
    let mut painter = ui.painter().clone();
    painter.multiply_opacity(look.moment.part);
    for (i, (n, line)) in all.into_iter().zip(lines).enumerate() {
        let (rect, y) = (row(i), row(i).center().y);
        let r = ui.interact(rect, id.with(i), Sense::click());
        if r.hovered() {
            painter.rect_filled(rect, 6.0, t.hover);
            ui.set_cursor_icon(CursorIcon::PointingHand);
        }
        let (word, ink) = if n.over { (tr("Over"), t.muted) } else { (tr("New"), t.accent) };
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{word}: {}", n.text)));
        let word = widgets::line(ui, widgets::text(word, 11.0, 650.0, ink), 34.0);
        painter.galley(pos2(rect.left() + 6.0, y - word.size().y / 2.0), word, ink);
        let at = pos2(rect.left() + 48.0, y);
        painter.text(at, Align2::CENTER_CENTER, n.icon, FontId::proportional(12.5), n.color);
        let size = line.size();
        painter.galley(pos2(rect.left() + 62.0, y - size.y / 2.0), line, t.text);
        if n.over {
            let x = rect.left() + 62.0;
            painter.hline(x..=x + size.x, y, Stroke::new(1.0, t.muted));
        }
        if r.clicked() {
            acts.push(Act::Select(n.select));
        }
    }
    if let Some(rest) = rest {
        let r = row(MOST);
        painter.galley(pos2(r.left() + 6.0, r.center().y - rest.size().y / 2.0), rest, t.muted);
    }
}
