//! The books to show, the layers to show, order and zoom, and the signs on the canvas that
//! tell when something is switched off or selected.

use super::{LoomView, card, layer::Target};
use crate::{
    cx::Cx,
    filter_bar::dropdown_width,
    i18n::{count, fill, tr},
    icons,
    theme::Theme,
    tree, widgets,
};
use eframe::egui::*;
use loom_core::{NodeId, moment::Order, story::Story};

/// Width of a switch for a layer without its name.
const SWITCH: f32 = 30.0;

struct BookSwitch {
    id: NodeId,
    name: String,
    color: Color32,
    on: bool,
}

/// What a click on one of several switches asks for.
#[derive(Clone, Copy)]
enum Wish {
    Switch(bool),
    Only,
}
fn wish(ui: &Ui, r: &Response, on: bool) -> Option<Wish> {
    if r.double_clicked() || (r.clicked() && ui.input(|i| i.modifiers.command)) {
        Some(Wish::Only)
    } else {
        r.clicked().then_some(Wish::Switch(!on))
    }
}

impl LoomView {
    pub(super) fn toolbar(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        let wide = ui.available_width() > 880.0;
        // The height is known from the start, so that all of it is on one line.
        let row = vec2(ui.available_width(), 34.0);
        ui.allocate_ui_with_layout(row, Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = if wide { 6.0 } else { 2.0 };
            if widgets::icon_button(ui, &t, icons::ZOOM_IN, tr("Zoom in"), false).clicked() {
                self.zoom(1.6);
            }
            if widgets::icon_button(ui, &t, icons::MAXIMIZE, tr("Show everything"), false).clicked() {
                self.show_all();
            }
            if widgets::icon_button(ui, &t, icons::ZOOM_OUT, tr("Zoom out"), false).clicked() {
                self.zoom(1.0 / 1.6);
            }
            let by_length = cx.prefs.loom.by_length;
            let hint = tr("Show long scenes wider");
            if widgets::icon_button(ui, &t, icons::RULER, hint, by_length).clicked() {
                cx.prefs.loom.by_length = !by_length;
            }
            order(ui, cx, wide);
            self.layers(ui, cx, wide);
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| self.books(ui, cx));
        });
        ui.add_space(6.0);
    }

    // --- layers ----------------------------------------------------------------------------

    /// One switch for every layer, side by side. A raised one is on.
    fn layers(&mut self, ui: &mut Ui, cx: &mut Cx, wide: bool) {
        let t = cx.theme;
        let names = ui.available_width() > 1300.0;
        let mut wished = None;
        // The surrounding row runs from right to left.
        let row = Layout::left_to_right(Align::Center);
        let count = self.rows.len() - 1;
        let frame = Frame::new().fill(t.hover).corner_radius(9).inner_margin(3);
        let size = vec2(count as f32 * (SWITCH + 2.0) + 4.0, 32.0);
        let add = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (i, row) in self.rows.iter().enumerate().skip(1) {
                let about = row.layer.about();
                let on = Self::shows(cx.prefs, &*row.layer);
                let r = layer_switch(ui, &t, about.icon, about.name, on, names);
                let hint = tr("Click to show or hide. Double-click to see only this layer.");
                let r = r.on_hover_ui(|ui| {
                    ui.set_max_width(260.0);
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(widgets::text(about.name, 13.0, 600.0, t.text));
                    ui.label(widgets::text(about.hint, 12.5, 400.0, t.muted));
                    ui.label(widgets::text(hint, 11.5, 400.0, t.faint));
                });
                if let Some(wish) = wish(ui, &r, on) {
                    wished = Some((i, wish));
                }
            }
        };
        if names {
            frame.show(ui, |ui| ui.with_layout(row, add));
        } else {
            ui.allocate_ui_with_layout(size, row, |ui| frame.show(ui, |ui| ui.horizontal(add)));
        }
        ui.add_space(if wide { 6.0 } else { 0.0 });
        match wished {
            Some((i, Wish::Switch(on))) => self.switch_layer(cx, i, on),
            Some((i, Wish::Only)) => self.only_layer(cx, i),
            None => {}
        }
    }
    pub(super) fn switch_layer(&mut self, cx: &mut Cx, layer: usize, on: bool) {
        let id = self.rows[layer].layer.about().id;
        if on {
            cx.prefs.loom.hidden.remove(id);
            self.seek = Some(layer);
        } else {
            cx.prefs.loom.hidden.insert(id.into());
        }
    }
    pub(super) fn only_layer(&mut self, cx: &mut Cx, layer: usize) {
        let others = self.rows.iter().enumerate().skip(1).filter(|(i, _)| *i != layer);
        cx.prefs.loom.hidden = others.map(|(_, r)| r.layer.about().id.into()).collect();
    }

    // --- books -----------------------------------------------------------------------------

    /// One switch for every book of the series, or a menu if they do not fit.
    fn books(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if !cx.book.is_series() {
            return;
        }
        let t = cx.theme;
        let volumes = cx.book.volumes().iter().enumerate();
        let switches: Vec<_> = volumes
            .map(|(i, id)| BookSwitch {
                id: *id,
                name: tree::name(cx.book, *id, Some(i + 1)),
                color: t.tint(tree::color_of(cx.book, *id)),
                on: !self.hidden.contains(id),
            })
            .collect();
        let widths = |most: f32| -> f32 {
            let width = |b: &BookSwitch| widgets::line(ui, switch_name(&t, b), most).size().x + 40.0;
            switches.iter().map(width).sum()
        };
        let room = ui.available_width() - 4.0;
        let mut wished = None;
        if let Some(most) = [190.0, 110.0, 74.0].into_iter().find(|most| widths(*most) <= room) {
            for (i, b) in switches.iter().enumerate() {
                let r = book_switch(ui, &t, i + 1, b, most);
                let r = r.on_hover_ui(|ui| {
                    ui.label(widgets::text(&b.name, 13.0, 600.0, t.text));
                    let others = switches.iter().filter(|b| b.on).count();
                    let hint = match (b.on, others) {
                        (true, 1) => tr("Click to see all books again."),
                        (true, n) if n < switches.len() => tr("Click to hide this book."),
                        (true, _) => tr("Click to see only this book. Then click others to add them."),
                        _ => tr("Click to add this book."),
                    };
                    ui.label(widgets::text(hint, 11.5, 400.0, t.faint));
                });
                if let Some(wish) = wish(ui, &r, b.on) {
                    wished = Some((b.id, wish));
                }
            }
        } else {
            let on = switches.iter().filter(|b| b.on).count();
            let all = switches.len();
            let label = if on == all {
                count!(all, "{n} book", "{n} books")
            } else {
                count!(all, "{on} of {n} book", "{on} of {n} books", on = on)
            };
            let width = dropdown_width(ui, &label, room);
            let button = widgets::dropdown(ui, &t, icons::LIBRARY, tr("Books to show"), &label, width);
            Popup::menu(&button).close_behavior(PopupCloseBehavior::CloseOnClickOutside).gap(4.0).show(
                |ui| {
                    ui.set_min_width(240.0);
                    ui.spacing_mut().item_spacing.y = 1.0;
                    for b in &switches {
                        let r = widgets::menu_color(ui, &t, b.color, &b.name, b.on);
                        if let Some(wish) = wish(ui, &r, b.on) {
                            wished = Some((b.id, wish));
                        }
                    }
                    widgets::menu_line(ui, &t);
                    if widgets::menu_item(ui, &t, icons::LIBRARY, tr("Show all books"), None).clicked() {
                        self.hidden.clear();
                    }
                },
            );
        }
        // Whoever clicks a book while all are there wants to see that one. The last one never
        // goes: then all come back.
        match wished {
            Some((id, Wish::Only)) => self.only_book(cx, id),
            Some((id, Wish::Switch(true))) => _ = self.hidden.remove(&id),
            Some((id, Wish::Switch(false))) if self.hidden.is_empty() => self.only_book(cx, id),
            Some((_, Wish::Switch(false))) if self.hidden.len() + 1 == switches.len() => self.hidden.clear(),
            Some((id, Wish::Switch(false))) => _ = self.hidden.insert(id),
            None => {}
        }
    }
    pub(super) fn only_book(&mut self, cx: &Cx, volume: NodeId) {
        self.hidden = cx.book.volumes().iter().copied().filter(|v| *v != volume).collect();
    }

    // --- signs on the canvas ---------------------------------------------------------------

    pub(super) fn all_books_off(&mut self, ui: &mut Ui, t: &Theme, all: Rect) {
        let middle = Rect::from_center_size(all.center(), vec2(all.width().min(360.0), 90.0));
        ui.scope_builder(UiBuilder::new().max_rect(middle), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(widgets::text(tr("All books are switched off."), 14.0, 450.0, t.muted));
                ui.add_space(4.0);
                if widgets::secondary(ui, t, icons::EYE, tr("Show all books")).clicked() {
                    self.hidden.clear();
                }
            });
        });
    }

    /// Small signs over the lower left of the canvas: what is selected, and what is hidden.
    /// A click on one takes it back.
    pub(super) fn signs(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Story, canvas: Rect) {
        let t = cx.theme;
        let place =
            Rect::from_min_max(canvas.left_bottom() + vec2(12.0, -38.0), canvas.max - vec2(20.0, 8.0));
        let row = UiBuilder::new().max_rect(place).layout(Layout::left_to_right(Align::Center));
        let mut ui = ui.new_child(row);
        ui.set_clip_rect(canvas);
        ui.spacing_mut().item_spacing.x = 6.0;
        if let Some((label, color)) = self.selected.and_then(|target| self.what(cx, story, target)) {
            let sign = |p: &Painter, at: Pos2| _ = p.circle_filled(at, 4.5, color.unwrap_or(t.accent));
            if pill(&mut ui, &t, sign, &label, None, tr("Let go##of what is selected")).clicked() {
                self.selected = None;
            }
        }
        let off = |p: &Painter, at: Pos2| {
            p.text(at, Align2::CENTER_CENTER, icons::EYE_OFF, FontId::proportional(13.0), t.muted);
        };
        if !self.hidden.is_empty() {
            let (n, label) =
                (self.hidden.len(), count!(self.hidden.len(), "{n} book hidden", "{n} books hidden"));
            if pill(&mut ui, &t, off, &label, Some(n), tr("Show all books")).clicked() {
                self.hidden.clear();
            }
        }
        let layers = self.rows.iter().skip(1).filter(|r| !Self::shows(cx.prefs, &*r.layer)).count();
        if layers > 0 {
            let label = count!(layers, "{n} layer hidden", "{n} layers hidden");
            if pill(&mut ui, &t, off, &label, Some(layers), tr("Show all layers")).clicked() {
                cx.prefs.loom.hidden.clear();
            }
        }
    }

    /// The name of something, how many scenes it has, and its colour.
    fn what(&mut self, cx: &Cx, story: &Story, target: Target) -> Option<(String, Option<Color32>)> {
        let t = &cx.theme;
        let scenes = |name: &str, n: usize| {
            let name = if name.trim().is_empty() { tr("Without a name") } else { name };
            fill("{name} · {scenes}", &[("name", &name), ("scenes", &count!(n, "{n} scene", "{n} scenes"))])
        };
        Some(match target {
            Target::Node(id) => {
                let color = t.tint(tree::color_of(cx.book, cx.book.volume_of(id)));
                let name = self.names().name(cx.book, id).unwrap_or_else(|| cx.book.name().to_owned());
                let label = match story.position(id) {
                    Some(_) => name,
                    None => scenes(&name, cx.book.scenes_in(id).len()),
                };
                (label, Some(color))
            }
            Target::Thread(id) | Target::Crossing(id, _) => {
                let thread = story.thread(id)?;
                (scenes(&thread.name, thread.scenes.len()), Some(t.tint(thread.color)))
            }
            Target::Note(id) => {
                let note = cx.book.notes.get(&id)?;
                let covered = story.covered(&note.span).map_or(0, |r| r.len());
                (scenes(&note.title, covered), Some(t.tint(note.color)))
            }
            Target::Link(id) => {
                let link = cx.book.links.iter().find(|l| l.id == id)?;
                let [from, to] = [link.from, link.to].map(|s| card::scene_name(cx.book, s));
                (fill("{from}  →  {to}", &[("from", &from), ("to", &to)]), None)
            }
        })
    }
}

/// Story or reading order: both side by side, or a menu when there is little room.
fn order(ui: &mut Ui, cx: &mut Cx, wide: bool) {
    let t = cx.theme;
    // From right to left, like the row they are in.
    let orders = [
        (Order::Reading, "", tr("As read##order of the scenes")),
        (Order::Story, "", tr("As it happens##order of the scenes")),
    ];
    if wide {
        widgets::segmented(ui, &t, &mut cx.nav.playhead.order, &orders);
        return;
    }
    let now = cx.nav.playhead.order;
    let label = orders.iter().find(|o| o.0 == now).map_or("", |o| o.2);
    let words = widgets::line(ui, widgets::text(label, 13.0, 500.0, t.text), f32::INFINITY).size().x;
    let most = if ui.available_width() > 400.0 { 180.0 } else { 126.0 };
    let width = (words + 36.0).min(most);
    let button = widgets::dropdown(ui, &t, "", tr("Order of the scenes"), label, width);
    widgets::menu(&button, 160.0, |ui| {
        for (order, _, label) in orders.into_iter().rev() {
            if widgets::menu_choice(ui, &t, "", label, order == now).clicked() {
                cx.nav.playhead.order = order;
            }
        }
    });
}

fn layer_switch(ui: &mut Ui, t: &Theme, icon: &str, name: &str, on: bool, named: bool) -> Response {
    let line = named.then(|| {
        let ink = if on { t.text } else { t.muted };
        widgets::line(ui, widgets::text(name, 12.5, if on { 600.0 } else { 500.0 }, ink), 140.0)
    });
    let width = line.as_ref().map_or(SWITCH, |l| l.size().x + 36.0);
    let (rect, r) = ui.allocate_exact_size(vec2(width, 26.0), Sense::click());
    let how = ui.ctx().animate_bool(r.id, on);
    ui.painter().rect_filled(rect, 7.0, t.raised.gamma_multiply(how));
    if r.has_focus() || (r.hovered() && !on) {
        let ring = Stroke::new(1.0, if r.has_focus() { t.accent } else { t.faint });
        ui.painter().rect_stroke(rect, 7.0, ring, StrokeKind::Inside);
    }
    let at = pos2(rect.left() + SWITCH / 2.0, rect.center().y);
    let ink = if on { t.accent } else { t.faint };
    ui.painter().text(at, Align2::CENTER_CENTER, icon, FontId::proportional(15.0), ink);
    if let Some(line) = line {
        widgets::paint_line(ui, rect.left() + 28.0, rect.center().y, line);
    }
    let label = tr!("Layer: {name}", name = name);
    r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, on, &label));
    r
}

fn switch_name(t: &Theme, b: &BookSwitch) -> RichText {
    widgets::text(&b.name, 12.5, 600.0, if b.on { t.text } else { t.muted })
}
/// The number in the colour of the book is its sign on the whole screen.
fn book_switch(ui: &mut Ui, t: &Theme, number: usize, b: &BookSwitch, most: f32) -> Response {
    let line = widgets::line(ui, switch_name(t, b), most);
    let (rect, r) = ui.allocate_exact_size(vec2(line.size().x + 38.0, 28.0), Sense::click());
    let fill = match (r.hovered(), b.on) {
        (true, _) => t.hover,
        (_, true) => t.raised,
        _ => Color32::TRANSPARENT,
    };
    let edge = if r.has_focus() { t.accent } else { t.line };
    ui.painter().rect(rect, 14.0, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    let at = pos2(rect.left() + 15.0, rect.center().y);
    let ink = if b.on {
        ui.painter().circle_filled(at, 9.0, b.color);
        t.raised
    } else {
        ui.painter().circle_stroke(at, 8.5, Stroke::new(1.0, t.faint));
        t.muted
    };
    card::numeral(ui.painter(), at, number, 11.0, ink);
    widgets::paint_line(ui, rect.left() + 28.0, rect.center().y, line);
    r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, b.on, &b.name));
    r
}

/// A sign with a cross. `action` names what a click on it does. With a `number`, that is all it
/// says in little room.
fn pill(
    ui: &mut Ui,
    t: &Theme,
    sign: impl FnOnce(&Painter, Pos2),
    label: &str,
    number: Option<usize>,
    action: &str,
) -> Response {
    let room = (ui.available_width() - 62.0).clamp(20.0, 260.0);
    let line = |s: &str| widgets::line(ui, widgets::text(s, 12.5, 550.0, t.text), room);
    let (mut line, short) = (line(label), number.map(|n| line(&widgets::number(n))));
    let mut hint = action.to_owned();
    if let Some(short) = short.filter(|_| line.elided) {
        line = short;
        hint = format!("{label}\n{action}");
    }
    let (rect, r) = ui.allocate_exact_size(vec2(line.size().x + 54.0, 28.0), Sense::click());
    let fill = if r.hovered() { t.hover } else { t.raised };
    ui.painter().add(t.shadow(10).as_shape(rect, 14.0));
    let edge = if r.has_focus() { t.accent } else { t.line };
    ui.painter().rect(rect, 14.0, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    sign(ui.painter(), pos2(rect.left() + 15.0, rect.center().y));
    widgets::paint_line(ui, rect.left() + 26.0, rect.center().y, line);
    let (at, ink) = (pos2(rect.right() - 15.0, rect.center().y), if r.hovered() { t.text } else { t.muted });
    ui.painter().text(at, Align2::CENTER_CENTER, icons::X, FontId::proportional(13.0), ink);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{action}: {label}")));
    r.on_hover_text(hint)
}
