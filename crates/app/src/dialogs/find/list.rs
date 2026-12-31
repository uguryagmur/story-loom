//! The list of all matches, by book and chapter.

use super::{
    Find,
    results::{Row, around},
};
use crate::{
    cx::Cx,
    editor::{Editor, SIGN},
    i18n::tr,
    icons,
    views::publish::books::spine,
    widgets::{self, number, text},
};
use eframe::egui::{text::LayoutJob, *};
use loom_core::{Inner, NOTE, Part, TextRef};

impl Find {
    pub(super) fn list(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        let t = cx.theme;
        if self.results.count == 0 {
            ui.add_space(8.0);
            let quiet = |s: &str| text(s, 13.0, 400.0, t.muted);
            if self.query.text.is_empty() {
                ui.label(quiet(tr(
                    "Type a word or a sentence. Enter goes to the next match, Shift+Enter to the one before.",
                )));
            } else if self.typed.is_none() {
                let one = cx.book.is_series() && self.one;
                let nothing = if one { tr("Nothing found in this book") } else { tr("Nothing found") };
                ui.label(text(nothing, 14.0, 600.0, t.text));
                if one && widgets::quiet(ui, &t, icons::LIBRARY, tr("Search all books")).clicked() {
                    self.one = false;
                }
                if self.query.match_case || self.query.whole_word {
                    ui.label(quiet(tr("Capital letters or whole words may be too strict.")));
                } else if !self.more && !one {
                    ui.label(quiet(tr("It may be in your notes and sheets.")));
                    if widgets::quiet(ui, &t, icons::NOTEBOOK_PEN, tr("Search there, too")).clicked() {
                        self.more = true;
                    }
                }
            }
            return;
        }
        let current = self.current(editor);
        let mut clicked = None;
        ScrollArea::vertical().auto_shrink(false).show_viewport(ui, |ui, view| {
            let (top, width) = (ui.max_rect().min, ui.available_width());
            ui.set_height(self.results.height + 16.0);
            let place = |y: f32, h: f32| Rect::from_min_size(top + vec2(0.0, y), vec2(width, h));
            if std::mem::take(&mut self.reveal)
                && let Some((y, row)) = self.results.rows.iter().find(|(_, r)| self.is_at(r, current))
            {
                ui.scroll_to_rect(place(*y - 60.0, row.height() + 120.0), None);
            }
            let first = self.results.rows.partition_point(|r| r.0 + r.1.height() < view.top());
            for (y, row) in &self.results.rows[first..] {
                if *y > view.bottom() {
                    break;
                }
                let rect = place(*y, row.height());
                match row {
                    Row::Book(book, count) => {
                        let y = rect.bottom() - 17.0;
                        let edge = Stroke::new(1.0, t.line);
                        if rect.top() > top.y + 1.0 {
                            ui.painter().hline(rect.x_range(), rect.top() + 5.0, edge);
                        }
                        let x = spine(ui, ui.painter(), &t, rect.left() + 2.0, y, book) + 8.0;
                        let count = widgets::line(ui, text(number(*count), 11.5, 500.0, t.muted), 60.0);
                        let right = rect.right() - 6.0 - count.size().x;
                        widgets::paint_line(ui, right, y, count);
                        let name = widgets::title(&book.name, 14.5, t.text);
                        widgets::paint_line(ui, x, y, widgets::line(ui, name, right - x - 8.0));
                        let r = ui.interact(rect, ui.scope_id().with(book.id), Sense::hover());
                        r.widget_info(|| WidgetInfo::labeled(Role::Heading, true, &book.name));
                    }
                    Row::Series => {
                        let y = rect.bottom() - 17.0;
                        ui.painter().hline(rect.x_range(), rect.top() + 5.0, Stroke::new(1.0, t.line));
                        let sign = widgets::line(ui, text(icons::LIBRARY, 16.0, 400.0, t.accent), 20.0);
                        widgets::paint_line(ui, rect.left() + 2.0, y, sign);
                        let name = widgets::title(tr("For all books"), 14.5, t.text);
                        widgets::paint_line(ui, rect.left() + 27.0, y, widgets::line(ui, name, width - 40.0));
                        let r = ui.interact(rect, ui.scope_id().with("series"), Sense::hover());
                        r.widget_info(|| WidgetInfo::labeled(Role::Heading, true, tr("For all books")));
                    }
                    Row::Group(name) => {
                        let l = widgets::line(ui, text(name, 11.5, 600.0, t.muted), width - 8.0);
                        widgets::paint_line(ui, rect.left() + 2.0, rect.bottom() - 11.0, l);
                    }
                    Row::Text(i, title) => {
                        let count = number(self.results.texts[*i].hits.len());
                        let count = widgets::line(ui, text(count, 11.5, 500.0, t.faint), 60.0);
                        let room = width - count.size().x - 18.0;
                        let l = widgets::line(ui, text(title, 13.0, 600.0, t.text), room);
                        widgets::paint_line(ui, rect.left() + 2.0, rect.center().y, l);
                        let x = rect.right() - 6.0 - count.size().x;
                        widgets::paint_line(ui, x, rect.center().y, count);
                    }
                    Row::Hit(i, hit) => {
                        let index = self.results.texts[*i].before + hit;
                        let on = current == Some(index);
                        if self.hit(ui, &t, rect, *i, *hit, on).clicked() {
                            clicked = Some(index);
                        }
                    }
                }
            }
        });
        if let Some(i) = clicked {
            self.go(cx, editor, i);
            self.reveal = false;
        }
    }

    fn is_at(&self, row: &Row, current: Option<usize>) -> bool {
        matches!(row, Row::Hit(t, h) if current == Some(self.results.texts[*t].before + h))
    }

    fn hit(&self, ui: &Ui, t: &crate::theme::Theme, rect: Rect, i: usize, hit: usize, on: bool) -> Response {
        let source = &self.results.texts[i];
        let (at, range) = &source.hits[hit];
        let text_of = source.source.text();
        let text_of = match at {
            TextRef::Inner(_, inner) => text_of.inner(*inner).unwrap_or(text_of),
            _ => text_of,
        };
        let para = &text_of.para(range.start.para).text;
        let bytes = range.start.byte..range.end.byte;
        // The signs of footnotes are nothing to read here.
        let bare = |s: &str| s.replace(NOTE, "");
        let (before, after) = around(para, bytes.clone());
        let (before, found, after) = (bare(&before), bare(&para[bytes]), bare(after));
        // Where it is, if it is not simply in the text.
        let icon = match at {
            TextRef::Inner(_, Inner { part: Part::Cell(..), .. }) => icons::TABLE_2,
            TextRef::Inner(..) => SIGN,
            _ => "",
        };
        let before = if icon.is_empty() { before } else { format!("{icon}  {before}") };
        let r = ui.interact(rect, ui.scope_id().with((source.source.at(), hit)), Sense::click());
        let name = format!("{before}{found}{after}");
        r.widget_info(|| WidgetInfo::selected(Role::ListItem, true, on, &name));
        let back = rect.shrink2(vec2(0.0, 1.0));
        if on || r.hovered() || r.has_focus() {
            ui.painter().rect_filled(back, 7.0, if on { t.selection } else { t.hover });
        }
        let mut job = LayoutJob::default();
        job.wrap.max_width = rect.width() - 20.0;
        job.wrap.max_rows = 2;
        let quiet = if on { t.text } else { t.muted };
        for (s, weight, color) in
            [(before.as_str(), 400.0, quiet), (&*found, 700.0, t.accent), (&*after, 400.0, quiet)]
        {
            text(s, 12.5, weight, color).append_to(
                &mut job,
                ui.style(),
                FontSelection::Default,
                Align::Center,
            );
        }
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let y = rect.center().y - galley.size().y / 2.0;
        ui.painter().galley(pos2(rect.left() + 12.0, y), galley, quiet);
        r.on_hover_cursor(CursorIcon::PointingHand)
    }
}
