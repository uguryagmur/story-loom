//! The facts of a sheet: a form of names and values she arranges herself.

use super::{inline, one_line, outdent, typed};
use crate::{
    cx::Cx,
    i18n::{tr, tr_in},
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, Field, Language, SheetId, SheetKind, lang, templates};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Name,
    Value,
}

#[derive(Default)]
pub struct Fields {
    drag: Option<usize>,
    /// Gets the keyboard in the next frame.
    focus: Option<(usize, Part)>,
    /// "Add a field" in the last frame.
    add: Option<Id>,
}

#[derive(Clone, Copy)]
enum Change {
    Remove(usize),
    /// To this place, counted before the move.
    Move(usize, usize),
}

/// The names that `have` does not contain yet, compared without upper and lower case.
fn missing(language: Language, have: &[Field], names: Vec<String>) -> Vec<Field> {
    let low = |s: &str| lang::lower(language, s.trim());
    let mut known: Vec<String> = have.iter().map(|f| low(&f.name)).collect();
    let new = |name: &String| {
        let n = low(name);
        let new = !n.is_empty() && !known.contains(&n);
        known.push(n);
        new
    };
    names.into_iter().filter(new).map(|name| Field { name, value: String::new() }).collect()
}

fn names(fields: &[Field]) -> Vec<String> {
    fields.iter().map(|f| f.name.clone()).collect()
}

fn move_field(fields: &mut Vec<Field>, from: usize, to: usize) {
    if from < fields.len() {
        let f = fields.remove(from);
        fields.insert(if to > from { to - 1 } else { to }.min(fields.len()), f);
    }
}

fn field(b: &mut Book, id: SheetId, i: usize) -> Option<&mut Field> {
    b.sheet_mut(id)?.fields.get_mut(i)
}

impl Fields {
    pub fn focus_first(&mut self) {
        self.focus = Some((0, Part::Value));
    }

    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, id: SheetId) {
        let t = cx.theme;
        let Some(sheet) = cx.book.sheets.get(&id).cloned() else { return };
        ui.label(widgets::title(tr("Profile##facts about a character or place"), 17.0, t.text));
        let suggested = names(&templates::fields(sheet.kind, |text| tr_in(cx.book.language, text)));
        if sheet.fields.is_empty() {
            let what = match sheet.kind {
                SheetKind::Character => tr("Facts to keep in mind while you write:"),
                SheetKind::Place => tr("What makes this place feel real:"),
                SheetKind::Note => tr("Facts at a glance:"),
            };
            ui.label(widgets::text(what, 13.0, 400.0, t.muted));
        }

        let base = ui.make_persistent_id("fields");
        let at = |i: usize, part: Part| base.with((i, part == Part::Value));
        self.step(ui, sheet.fields.len(), at);
        let mut change = None;
        let mut rows = vec![];
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            for (i, f) in sheet.fields.iter().enumerate() {
                let r = ui.scope(|ui| self.row(ui, cx, id, i, f, sheet.fields.len(), at)).inner;
                rows.push(r.0);
                change = r.1.or(change);
            }
        });
        change = self.dragging(ui, &t, &rows, &sheet.fields).or(change);
        match change {
            Some(Change::Remove(i)) => {
                cx.edit("remove field", |b| {
                    if let Some(s) = b.sheet_mut(id).filter(|s| i < s.fields.len()) {
                        s.fields.remove(i);
                    }
                });
                let f = &sheet.fields[i];
                if !f.value.trim().is_empty() {
                    cx.say(tr!("“{name}” was removed. Undo brings it back.", name = f.name));
                }
            }
            Some(Change::Move(from, to)) => {
                cx.edit("move field", |b| {
                    if let Some(s) = b.sheet_mut(id) {
                        move_field(&mut s.fields, from, to);
                    }
                });
            }
            None => {}
        }

        ui.add_space(4.0);
        let empty = sheet.fields.is_empty();
        let new = missing(cx.book.language, &sheet.fields, suggested);
        let row = Layout::left_to_right(Align::Center).with_main_wrap(true);
        if !new.is_empty() {
            outdent(ui, 0.0, row, |ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for f in &new {
                    if suggestion(ui, &t, &f.name).clicked() {
                        self.append(cx, id, vec![f.clone()], Part::Value);
                    }
                }
            });
            ui.add_space(4.0);
        }
        // Buttons without a frame line up by their text.
        outdent(ui, if empty { 0.0 } else { 12.0 }, row, |ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            if new.len() > 1 && button(ui, &t, empty, icons::SPARKLES, tr("Add suggested fields")).clicked() {
                self.append(cx, id, new, Part::Value);
            }
            let r = button(ui, &t, false, icons::PLUS, tr("Add a field"));
            self.add = Some(r.id);
            if r.clicked() {
                self.append(cx, id, vec![Field::default()], Part::Name);
            }
            self.copy_menu(ui, cx, id);
        });
    }

    fn append(&mut self, cx: &mut Cx, id: SheetId, new: Vec<Field>, part: Part) {
        cx.edit("add fields", |b| {
            if let Some(s) = b.sheet_mut(id) {
                self.focus = Some((s.fields.len(), part));
                s.fields.extend(new);
            }
        });
    }

    /// Takes over the field names of another sheet of the same kind, not what is in them.
    fn copy_menu(&mut self, ui: &mut Ui, cx: &mut Cx, id: SheetId) {
        let t = cx.theme;
        let Some(sheet) = cx.book.sheets.get(&id).cloned() else { return };
        let others = |book: &Book| -> Vec<(SheetId, String)> {
            let useful = book.sheets.iter().filter(|(other, s)| {
                **other != id && s.kind == sheet.kind && s.fields.iter().any(|f| !f.name.trim().is_empty())
            });
            useful.map(|(id, _)| (*id, super::Item::Sheet(*id).name(book).to_owned())).collect()
        };
        if others(cx.book).is_empty() {
            return;
        }
        let r = button(ui, &t, false, icons::COPY, tr("Copy fields from…"));
        let r = r.on_hover_text(tr("Takes over the names of the fields, not what is in them"));
        widgets::menu(&r, 220.0, |ui| {
            let mut others = others(cx.book);
            others.sort_by(|a, b| lang::compare(cx.book.language, &a.1, &b.1));
            ScrollArea::vertical().max_height(300.0).show_rows(ui, 30.0, others.len(), |ui, range| {
                for (other, name) in &others[range] {
                    if widgets::menu_item(ui, &t, super::picture::icon(sheet.kind), name, None).clicked() {
                        let theirs = names(&cx.book.sheets[other].fields);
                        let new = missing(cx.book.language, &sheet.fields, theirs);
                        if new.is_empty() {
                            cx.say(tr("All of these fields are here already."));
                        } else {
                            self.append(cx, id, new, Part::Value);
                        }
                    }
                }
            });
        });
    }

    /// Tab goes from value to value, like in a table, and after the last to "Add a field".
    fn step(&mut self, ui: &Ui, count: usize, at: impl Fn(usize, Part) -> Id) {
        if let Some((i, part)) = self.focus.take()
            && i < count
        {
            ui.memory_mut(|m| m.request_focus(at(i, part)));
            return;
        }
        let Some(focused) = ui.memory(|m| m.focused()) else { return };
        let Some(i) = (0..count).find(|i| at(*i, Part::Value) == focused) else { return };
        let (tab, back) = ui.input(|i| (i.key_pressed(Key::Tab), i.modifiers.shift));
        let to = match i.checked_sub(1) {
            _ if !tab => None,
            Some(before) if back => Some(at(before, Part::Value)),
            None if back => None,
            _ if i + 1 < count => Some(at(i + 1, Part::Value)),
            _ => self.add,
        };
        if let Some(to) = to {
            ui.memory_mut(|m| {
                m.request_focus(to);
                // Otherwise the same Tab goes on to the widget after that.
                m.move_focus(FocusDirection::None);
            });
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn row(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        id: SheetId,
        i: usize,
        f: &Field,
        count: usize,
        at: impl Fn(usize, Part) -> Id,
    ) -> (Rect, Option<Change>) {
        // The text of the names lines up with the heading; the handle stands in the margin.
        const INSET: f32 = 8.0;
        const REMOVE: f32 = 30.0;
        const PAD: f32 = 4.0;
        let t = cx.theme;
        let mut change = None;
        let all = ui.available_rect_before_wrap();
        // No word is cut in two.
        let names = cx.book.sheets.get(&id).into_iter().flat_map(|s| &s.fields);
        let words = names.flat_map(|f| f.name.split_whitespace());
        let wide = |w: &str| widgets::line(ui, widgets::text(w, 13.0, 400.0, t.muted), 160.0).size().x;
        let longest = words.map(wide).fold(0.0, f32::max) + 2.0 * INSET + 2.0;
        let name_width = (all.width() * 0.27).max(longest).clamp(88.0, 160.0);
        let shown_name = if f.name.trim().is_empty() { tr("Field without a name") } else { f.name.trim() };
        let column = |ui: &mut Ui, x: f32, width: f32, add: &mut dyn FnMut(&mut Ui) -> Response| {
            let rect = Rect::from_min_size(pos2(x, all.top() + PAD), vec2(width, f32::INFINITY));
            add(&mut ui.new_child(UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::Min))))
        };

        let mut name = f.name.clone();
        let r = column(ui, all.left() - INSET, name_width, &mut |ui| {
            let edit = TextEdit::multiline(&mut name)
                .id(at(i, Part::Name))
                .hint_text(tr("Name"))
                .text_color(t.muted)
                .font(FontId::proportional(13.0))
                .return_key(None)
                .desired_rows(1);
            inline(ui, &t, tr("Field name"), edit)
        });
        one_line(&mut name);
        if r.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            self.focus = Some((i, Part::Value));
            ui.ctx().request_repaint();
        }
        if r.gained_focus() {
            r.scroll_to_me(None);
        }
        typed(cx, &r, "field name", |b| {
            if let Some(f) = field(b, id, i) {
                f.name = name;
            }
        });

        let mut value = f.value.clone();
        let left = all.left() + name_width + 6.0;
        let v = column(ui, left, all.right() - REMOVE - left, &mut |ui| {
            let edit = TextEdit::multiline(&mut value)
                .id(at(i, Part::Value))
                .hint_text("…")
                .font(FontId::proportional(14.0))
                .desired_rows(1);
            inline(ui, &t, shown_name, edit)
        });
        if v.gained_focus() {
            v.scroll_to_me(None);
        }
        typed(cx, &v, "field##undo", |b| {
            if let Some(f) = field(b, id, i) {
                f.value = value;
            }
        });

        let height = r.rect.height().max(v.rect.height()) + 2.0 * PAD;
        let rect = Rect::from_min_size(all.min, vec2(all.width(), height));
        ui.advance_cursor_after_rect(rect);
        ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, t.line.gamma_multiply(0.7)));

        let middle = all.top() + PAD + 15.0;
        let grip = Rect::from_center_size(pos2(all.left() - INSET - 5.0, middle), vec2(14.0, 28.0));
        let near = ui.rect_contains_pointer(rect.with_min_x(grip.left())) && self.drag.is_none();
        let icon = |ui: &Ui, r: &Response, icon: &str| {
            if r.hovered() || r.has_focus() {
                ui.painter().rect_filled(r.rect.shrink2(vec2(0.0, 2.0)), 6.0, t.hover);
            }
            let color = if r.hovered() || r.has_focus() { t.text } else { t.faint };
            if near || r.has_focus() || r.is_pointer_button_down_on() {
                let font = FontId::proportional(14.0);
                ui.painter().text(r.rect.center(), Align2::CENTER_CENTER, icon, font, color);
            }
        };
        let g = ui.interact(grip, at(i, Part::Name).with("grip"), Sense::click_and_drag());
        g.widget_info(|| {
            WidgetInfo::labeled(
                Role::Button,
                true,
                tr!("Move {field}##a line of the profile", field = shown_name),
            )
        });
        icon(ui, &g, icons::GRIP_VERTICAL);
        if g.drag_started_by(PointerButton::Primary) {
            self.drag = Some(i);
        }
        let g = g.on_hover_cursor(CursorIcon::Grab).on_hover_text(tr("Drag to move, click for more"));
        widgets::menu(&g, 170.0, |ui| {
            let mut item = |ui: &mut Ui, on: bool, icon, label, to| {
                if ui.add_enabled_ui(on, |ui| widgets::menu_item(ui, &t, icon, label, None)).inner.clicked() {
                    change = Some(Change::Move(i, to));
                }
            };
            item(ui, i > 0, icons::ARROW_UP, tr("Move up"), i.saturating_sub(1));
            item(ui, i + 1 < count, icons::ARROW_DOWN, tr("Move down"), i + 2);
            widgets::menu_line(ui, &t);
            if widgets::menu_danger(ui, &t, icons::X, tr("Remove field")).clicked() {
                change = Some(Change::Remove(i));
            }
        });
        let x = Rect::from_center_size(pos2(all.right() - 13.0, middle), vec2(26.0, 28.0));
        let x = ui.interact(x, at(i, Part::Name).with("remove"), Sense::click());
        x.widget_info(|| {
            WidgetInfo::labeled(
                Role::Button,
                true,
                tr!("Remove {field}##a line of the profile", field = shown_name),
            )
        });
        icon(ui, &x, icons::X);
        if x.on_hover_text(tr("Remove field")).clicked() {
            change = Some(Change::Remove(i));
        }
        (rect, change)
    }

    fn dragging(&mut self, ui: &Ui, t: &Theme, rows: &[Rect], fields: &[Field]) -> Option<Change> {
        let from = self.drag?;
        let (pointer, down) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
        let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let (Some(p), Some(f), false) = (pointer, fields.get(from), escape) else {
            self.drag = None;
            return None;
        };
        let to = rows.iter().filter(|r| r.center().y < p.y).count();
        let stays = to == from || to == from + 1;
        if !down {
            self.drag = None;
            return (!stays).then_some(Change::Move(from, to));
        }
        ui.painter().rect_filled(rows[from], 6.0, t.hover.gamma_multiply(0.7));
        if !stays {
            let y = rows.get(to).map_or(rows[rows.len() - 1].bottom(), |r| r.top());
            ui.painter().hline(rows[0].x_range(), y, Stroke::new(2.0, t.accent));
        }
        let ctx = ui.ctx();
        ctx.set_cursor_icon(CursorIcon::Grabbing);
        // The page scrolls on when the pointer comes near its edge.
        let clip = ui.clip_rect();
        let edge = (clip.top() + 32.0 - p.y).max(0.0) - (p.y - clip.bottom() + 32.0).max(0.0);
        if edge != 0.0 {
            let step = edge.clamp(-40.0, 40.0) * 14.0 * ctx.input(|i| i.stable_dt.min(0.05));
            ui.scroll_with_delta_animation(vec2(0.0, step), style::ScrollAnimation::none());
            ctx.request_repaint();
        }
        let name = if f.name.trim().is_empty() { tr("Field without a name") } else { f.name.trim() };
        Area::new(Id::unique("field-drag"))
            .order(Order::Tooltip)
            .interactable(false)
            .fixed_pos(p + vec2(12.0, 6.0))
            .show(ctx, |ui| {
                let frame = widgets::card(t).corner_radius(8).inner_margin(Margin::symmetric(10, 5));
                frame.shadow(t.shadow(12)).show(ui, |ui| {
                    let text = widgets::line(ui, widgets::text(name, 13.0, 500.0, t.text), 260.0);
                    ui.label(text);
                });
            });
        None
    }
}

/// One field she might want, added with a click.
fn suggestion(ui: &mut Ui, t: &Theme, name: &str) -> Response {
    let label = widgets::text(format!("{}  {name}", icons::PLUS), 12.0, 500.0, t.muted);
    let b = Button::new(label).fill(Color32::TRANSPARENT).stroke(Stroke::new(1.0, t.line));
    let r = ui.add(b.corner_radius(12).min_size(vec2(0.0, 24.0)).wrap_mode(TextWrapMode::Extend));
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, tr!("Add field: {name}", name = name)));
    r
}

fn button(ui: &mut Ui, t: &Theme, strong: bool, icon: &str, label: &str) -> Response {
    if strong { widgets::secondary(ui, t, icon, label) } else { widgets::quiet(ui, t, icon, label) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(names: &[&str]) -> Vec<Field> {
        names.iter().map(|n| Field { name: (*n).into(), value: String::new() }).collect()
    }

    #[test]
    fn only_new_names_are_added() {
        let have = fields(&["YAŞ", "Sır"]);
        let theirs = ["Yaş", "sır", "Işık", "", "IŞIK", "Amaç"].map(String::from).to_vec();
        assert_eq!(missing(Language::Turkish, &have, theirs), fields(&["Işık", "Amaç"]));
    }

    #[test]
    fn moving_counts_places_before_the_move() {
        let moved = |from, to| {
            let mut f = fields(&["a", "b", "c"]);
            move_field(&mut f, from, to);
            names(&f).concat()
        };
        assert_eq!([moved(0, 3), moved(2, 0), moved(0, 2), moved(1, 1)], ["bca", "cab", "bac", "abc"]);
        assert_eq!(moved(9, 0), "abc");
    }
}
