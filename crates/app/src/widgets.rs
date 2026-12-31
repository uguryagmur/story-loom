//! The widget kit. Views use these instead of styling widgets themselves, so that the whole
//! app looks and behaves the same.

use crate::{
    i18n::tr,
    icons,
    theme::{self, Theme, serif},
};
use eframe::egui::*;
use loom_core::{Language, Rgb, Status, lang};
use std::sync::Arc;

/// Text with a weight: 400 normal, 500 medium, 600 semibold.
pub fn text(s: impl Into<String>, size: f32, weight: f32, color: Color32) -> RichText {
    RichText::new(s).size(size).color(color).variation(b"wght", weight)
}
/// A title in the book's typeface.
pub fn title(s: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(s).font(FontId::new(size, serif())).color(color).variation(b"wght", 500.0)
}
/// A small heading above a group of fields.
pub fn section(ui: &mut Ui, t: &Theme, label: &str) {
    ui.add_space(6.0);
    ui.label(text(label, 11.5, 600.0, t.muted));
}

/// The one main action of a screen or dialog.
pub fn primary(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    let b = Button::new(text(join(icon, label), 13.5, 600.0, t.on_fill)).fill(t.fill).stroke(Stroke::NONE);
    named(ui.add(b.min_size(vec2(0.0, 34.0))), label)
}
/// Any other action.
pub fn secondary(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    let b = Button::new(text(join(icon, label), 13.5, 500.0, t.text)).fill(t.raised);
    named(ui.add(b.min_size(vec2(0.0, 34.0))), label)
}
/// An action without a frame, for toolbars and links.
pub fn quiet(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    let b = Button::new(text(join(icon, label), 13.0, 500.0, t.muted)).frame_when_inactive(false);
    named(ui.add(b), label)
}
/// A [`quiet`] button with a short label and a full name for tooltip, screen readers and tests.
pub fn quiet_named(
    ui: &mut Ui,
    t: &Theme,
    icon: &str,
    label: &str,
    name: &str,
    shortcut: Option<KeyboardShortcut>,
) -> Response {
    let b = Button::new(text(join(icon, label), 13.0, 500.0, t.muted)).frame_when_inactive(false);
    let r = named(ui.add(b), name);
    hint(r, name, shortcut)
}
pub fn danger(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    let b = Button::new(text(join(icon, label), 13.5, 600.0, t.raised)).fill(t.danger).stroke(Stroke::NONE);
    named(ui.add(b.min_size(vec2(0.0, 34.0))), label)
}
/// A square icon button. `hint` is the tooltip and the name for screen readers.
pub fn icon_button(ui: &mut Ui, t: &Theme, icon: &str, hint: &str, on: bool) -> Response {
    tool(ui, t, icon, hint, None, on)
}
/// An [`icon_button`] whose tooltip also names its shortcut in the style of the system.
pub fn tool(
    ui: &mut Ui,
    t: &Theme,
    icon: &str,
    name: &str,
    shortcut: Option<KeyboardShortcut>,
    on: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    let enabled = ui.is_enabled();
    if on || (resp.hovered() && enabled) {
        ui.painter().rect_filled(rect, 8.0, if on { t.selection } else { t.hover });
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
    let color = if !enabled {
        t.faint.gamma_multiply(0.5)
    } else if on {
        t.accent
    } else {
        t.muted
    };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, FontId::proportional(16.5), color);
    hint(named(resp, name), name, shortcut)
}
/// A tooltip with the name of an action and its shortcut in the style of the system.
fn hint(r: Response, name: &str, shortcut: Option<KeyboardShortcut>) -> Response {
    let hint = match shortcut {
        Some(s) => format!("{name}  {}", r.ctx.format_shortcut(&s)),
        None => name.into(),
    };
    r.on_disabled_hover_text(&hint).on_hover_text(hint)
}

fn join(icon: &str, label: &str) -> String {
    if icon.is_empty() { label.into() } else { format!("{icon}  {label}") }
}
/// Gives screen readers and tests the plain name instead of the icon character.
fn named(r: Response, label: &str) -> Response {
    let (enabled, name) = (r.enabled(), label.to_owned());
    r.widget_info(move || WidgetInfo::labeled(Role::Button, enabled, &name));
    r
}

/// A choice between a few options in one row. Returns whether it changed.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    t: &Theme,
    value: &mut T,
    options: &[(T, &str, &str)],
) -> bool {
    let mut changed = false;
    Frame::new().fill(t.hover).corner_radius(9).inner_margin(3).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (option, icon, label) in options {
                let on = value == option;
                let color = if on { t.text } else { t.muted };
                let b = Button::new(text(join(icon, label), 12.5, if on { 600.0 } else { 500.0 }, color))
                    .fill(if on { t.raised } else { Color32::TRANSPARENT })
                    .stroke(Stroke::NONE)
                    .corner_radius(7)
                    .min_size(vec2(0.0, 26.0));
                let r = ui.add(b);
                r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, *label));
                if r.clicked() && !on {
                    *value = *option;
                    changed = true;
                }
            }
        });
    });
    changed
}

/// A small coloured tag. With `removable`, a click on it asks for removal.
pub fn chip(ui: &mut Ui, t: &Theme, label: &str, color: loom_core::Rgb, removable: bool) -> Response {
    let s = if removable { format!("{label}  {}", icons::X) } else { label.to_owned() };
    let b = Button::new(text(s, 12.0, 500.0, t.tint(color)))
        .fill(t.wash(color))
        .stroke(Stroke::NONE)
        .corner_radius(10)
        .wrap_mode(TextWrapMode::Extend)
        .sense(if removable { Sense::click() } else { Sense::hover() })
        .min_size(vec2(0.0, 22.0));
    // Not in a scope of its own: that would keep a row of chips from wrapping.
    let padding = std::mem::replace(&mut ui.spacing_mut().button_padding, vec2(9.0, 2.0));
    let r = ui.add(b);
    ui.spacing_mut().button_padding = padding;
    named(r, label)
}

/// A raised box.
pub fn card(t: &Theme) -> Frame {
    Frame::new().fill(t.raised).stroke(Stroke::new(1.0, t.line)).corner_radius(12).inner_margin(16)
}

/// One-line input over the whole width. `name` is for screen readers and tests.
pub fn field(ui: &mut Ui, name: &str, hint: &str, value: &mut String) -> Response {
    let edit = TextEdit::singleline(value)
        .hint_text(hint)
        .desired_width(f32::INFINITY)
        .margin(Margin::symmetric(10, 7));
    let r = ui.add(edit);
    r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, name));
    r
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
            ui.set_max_width(ui.available_width().min(420.0));
            ui.label(text(body, 14.0, 400.0, t.muted));
        });
        if let Some((icon, label)) = action {
            ui.add_space(8.0);
            clicked = primary(ui, t, icon, label).clicked();
        }
    });
    clicked
}

/// A dialog in the middle of the window. Returns `None` once it should close
/// (Escape or a click outside).
pub fn dialog<R>(ctx: &Context, id: &str, width: f32, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    let r = Modal::new(Id::unique(id)).frame(Frame::window(&ctx.global_style())).show(ctx, |ui| {
        ui.set_width(width.min(ui.ctx().content_rect().width() - 60.0));
        add(ui)
    });
    (!r.should_close()).then_some(r.inner)
}

/// A thin bar that fills up to a goal.
pub fn progress(ui: &mut Ui, t: &Theme, part: f32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    ui.painter().rect_filled(rect, 3.0, t.line);
    let done = Rect::from_min_size(rect.min, vec2(width * part.clamp(0.0, 1.0), 6.0));
    ui.painter().rect_filled(done, 3.0, if part >= 1.0 { t.good } else { t.accent });
}

// --- lines of text and lists ---------------------------------------------------------------

/// One line of text ready to paint, cut off with "…" at `width`.
pub fn line(ui: &Ui, text: RichText, width: f32) -> Arc<Galley> {
    WidgetText::from(text).into_galley(ui, Some(TextWrapMode::Truncate), width.max(0.0), TextStyle::Body)
}
/// Paints a [`line`] from `x` on, centred on `y`. Returns where it ends.
pub fn paint_line(ui: &Ui, x: f32, y: f32, galley: Arc<Galley>) -> f32 {
    let size = galley.size();
    ui.painter().galley(pos2(x, y - size.y / 2.0), galley, Color32::PLACEHOLDER);
    x + size.x
}

enum Sign<'a> {
    Icon(&'a str),
    Dot(Color32),
}

fn list_row(
    ui: &mut Ui,
    t: &Theme,
    sign: Sign,
    label: &str,
    color: Color32,
    shortcut: Option<KeyboardShortcut>,
    on: bool,
) -> Response {
    let color = if ui.is_enabled() { color } else { t.faint };
    let label_line = WidgetText::from(text(label, 13.0, if on { 600.0 } else { 450.0 }, color));
    let label_line = label_line.into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextStyle::Body);
    let keys = shortcut.map(|s| line(ui, text(ui.ctx().format_shortcut(&s), 11.5, 450.0, t.faint), 200.0));
    let wanted = 34.0 + label_line.size().x + keys.as_ref().map_or(0.0, |k| k.size().x + 24.0) + 12.0;
    let width = if ui.is_sizing_pass() { wanted } else { ui.available_width() };
    let (rect, r) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    if on || r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 7.0, if on { t.selection } else { t.hover });
    }
    let (x, y) = (rect.left(), rect.center().y);
    match sign {
        Sign::Icon(icon) => {
            let c = if color == t.text { t.muted } else { color };
            ui.painter().text(pos2(x + 17.0, y), Align2::CENTER_CENTER, icon, FontId::proportional(15.0), c);
        }
        Sign::Dot(c) => _ = ui.painter().circle_filled(pos2(x + 17.0, y), 4.5, c),
    }
    let room = rect.right() - x - 42.0 - keys.as_ref().map_or(0.0, |k| k.size().x + 12.0);
    let label_line = if label_line.size().x > room {
        line(ui, text(label, 13.0, if on { 600.0 } else { 450.0 }, color), room)
    } else {
        label_line
    };
    paint_line(ui, x + 32.0, y, label_line);
    if let Some(k) = keys {
        paint_line(ui, rect.right() - 10.0 - k.size().x, y, k);
    }
    r.widget_info(|| WidgetInfo::selected(Role::MenuItem, ui.is_enabled(), on, label));
    r
}

/// A line of a menu with an icon and, if there is one, its shortcut.
pub fn menu_item(
    ui: &mut Ui,
    t: &Theme,
    icon: &str,
    label: &str,
    shortcut: Option<KeyboardShortcut>,
) -> Response {
    list_row(ui, t, Sign::Icon(icon), label, t.text, shortcut, false)
}
/// A line of a menu that is one of several choices; `on` marks the current one.
pub fn menu_choice(ui: &mut Ui, t: &Theme, icon: &str, label: &str, on: bool) -> Response {
    list_row(ui, t, Sign::Icon(icon), label, t.text, None, on)
}
/// A line of a menu that removes something.
pub fn menu_danger(ui: &mut Ui, t: &Theme, icon: &str, label: &str) -> Response {
    list_row(ui, t, Sign::Icon(icon), label, t.danger, None, false)
}
/// A line of a menu or list with a colour instead of an icon.
pub fn menu_color(ui: &mut Ui, t: &Theme, color: Color32, label: &str, on: bool) -> Response {
    list_row(ui, t, Sign::Dot(color), label, t.text, None, on)
}
/// A thin line between groups of a menu.
pub fn menu_line(ui: &mut Ui, t: &Theme) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width().min(80.0), 9.0), Sense::hover());
    ui.painter().hline(ui.max_rect().x_range().shrink(8.0), rect.center().y, Stroke::new(1.0, t.line));
}
/// Opens a menu below a button when it is clicked; a click on an item closes it.
pub fn menu(button: &Response, width: f32, add: impl FnOnce(&mut Ui)) {
    Popup::menu(button).gap(4.0).show(|ui| {
        ui.set_min_width(width);
        ui.spacing_mut().item_spacing.y = 1.0;
        add(ui);
    });
}
/// A quiet button that shows the current choice and opens a [`menu`].
pub fn dropdown(ui: &mut Ui, t: &Theme, icon: &str, name: &str, label: &str, width: f32) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&r));
    if ui.is_enabled() && (r.hovered() || open) {
        ui.painter().rect_filled(rect, 8.0, t.hover);
    }
    if r.has_focus() {
        ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
    let color = if ui.is_enabled() { t.text } else { t.faint };
    let mut x = rect.left() + 9.0;
    if !icon.is_empty() {
        x = paint_line(ui, x, rect.center().y, line(ui, text(icon, 15.0, 400.0, t.muted), 20.0)) + 7.0;
    }
    paint_line(ui, x, rect.center().y, line(ui, text(label, 13.0, 500.0, color), rect.right() - 24.0 - x));
    let arrow = pos2(rect.right() - 13.0, rect.center().y);
    ui.painter().text(arrow, Align2::CENTER_CENTER, icons::CHEVRON_DOWN, FontId::proportional(12.0), t.faint);
    named(r, name).on_hover_text(name)
}

// --- inputs --------------------------------------------------------------------------------

/// An input for longer text that grows with its content. `rows` is the least height.
pub fn area(ui: &mut Ui, name: &str, hint: &str, value: &mut String, rows: usize) -> Response {
    let edit = TextEdit::multiline(value)
        .hint_text(hint)
        .desired_width(f32::INFINITY)
        .desired_rows(rows)
        .margin(Margin::symmetric(10, 7));
    let r = ui.add(edit);
    r.widget_info(|| WidgetInfo::labeled(Role::MultilineTextInput, true, name));
    r
}
/// A large title in the book's typeface that is edited in place. Long titles wrap;
/// Enter ends the input like in a one-line field.
pub fn title_input(
    ui: &mut Ui,
    t: &Theme,
    name: &str,
    hint: &str,
    value: &mut String,
    size: f32,
) -> Response {
    let edit = TextEdit::multiline(value)
        .hint_text(title(hint, size, t.faint))
        .font(FontId::new(size, serif()))
        .text_color(t.text)
        .desired_width(f32::INFINITY)
        .desired_rows(1)
        .return_key(None)
        .frame(Frame::NONE)
        .margin(Margin::ZERO);
    let r = ui.add(edit);
    if r.changed() && value.contains(['\n', '\r']) {
        *value = value.split(['\n', '\r']).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    }
    if r.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
        r.surrender_focus();
    }
    r.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, name));
    r
}
/// A field with a magnifying glass and a button to clear it.
pub fn search(ui: &mut Ui, t: &Theme, name: &str, hint: &str, value: &mut String) -> Response {
    let clear = !value.is_empty();
    let edit = TextEdit::singleline(value)
        .hint_text(text(hint, 13.0, 400.0, t.faint))
        .desired_width(f32::INFINITY)
        .margin(Margin { left: 30, right: if clear { 28 } else { 10 }, top: 6, bottom: 6 });
    let mut r = ui.add(edit);
    let at = pos2(r.rect.left() + 16.0, r.rect.center().y);
    ui.painter().text(at, Align2::CENTER_CENTER, icons::SEARCH, FontId::proportional(13.5), t.faint);
    if clear {
        let at = Rect::from_center_size(pos2(r.rect.right() - 15.0, r.rect.center().y), vec2(22.0, 22.0));
        let x = ui.interact(at, r.id.with("clear"), Sense::click()).on_hover_cursor(CursorIcon::Default);
        let color = if x.hovered() { t.text } else { t.faint };
        ui.painter().text(at.center(), Align2::CENTER_CENTER, icons::X, FontId::proportional(13.0), color);
        if named(x, tr("Clear search")).clicked() {
            value.clear();
            r.mark_changed();
        }
    }
    r.widget_info(|| WidgetInfo::labeled(Role::SearchInput, true, name));
    r
}
/// An input for a number that may be missing, for goals.
pub fn number_field(ui: &mut Ui, name: &str, hint: &str, value: &mut Option<u32>) -> Response {
    let mut s = value.map(|n| n.to_string()).unwrap_or_default();
    let r = field(ui, name, hint, &mut s);
    if r.changed() {
        let digits: String = s.chars().filter(char::is_ascii_digit).take(8).collect();
        *value = digits.parse().ok().filter(|n| *n > 0);
    }
    r
}
/// A line with a label on the left and an on/off switch on the right.
pub fn switch(ui: &mut Ui, t: &Theme, label: &str, on: &mut bool) -> Response {
    let (rect, mut r) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    paint_line(
        ui,
        rect.left(),
        rect.center().y,
        line(ui, text(label, 13.0, 450.0, t.text), rect.width() - 44.0),
    );
    let bar = Rect::from_center_size(pos2(rect.right() - 17.0, rect.center().y), vec2(32.0, 18.0));
    let how = ui.ctx().animate_bool(r.id, *on);
    ui.painter().rect_filled(bar, 9.0, theme::mix(t.faint, t.good, how));
    let knob = pos2(lerp(bar.left() + 9.0..=bar.right() - 9.0, how), bar.center().y);
    ui.painter().circle_filled(knob, 6.5, t.page);
    if r.has_focus() {
        ui.painter().rect_stroke(bar.expand(2.0), 11.0, Stroke::new(1.5, t.accent), StrokeKind::Outside);
    }
    let state = *on;
    r.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, state, label));
    r
}
/// The colours for labels, plotlines and characters to choose from. Returns whether it changed.
pub fn colors(ui: &mut Ui, t: &Theme, value: &mut Rgb) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for (i, c) in Rgb::PALETTE.into_iter().enumerate() {
            let (rect, r) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
            let on = *value == c;
            ui.painter().circle_filled(rect.center(), 9.0, t.tint(c));
            if on || r.hovered() || r.has_focus() {
                let ring = Stroke::new(1.5, if on { t.text } else { t.faint });
                ui.painter().circle_stroke(rect.center(), 12.0, ring);
            }
            let name = format!("{} {}", tr("Colour"), i + 1);
            r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, &name));
            if r.clicked() && !on {
                (*value, changed) = (c, true);
            }
        }
    });
    changed
}

/// Something that can be picked in [`chips`].
#[derive(Clone, Debug, PartialEq)]
pub struct Choice<K> {
    pub key: K,
    pub name: String,
    pub color: Rgb,
}
/// What the author did in [`chips`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick<K> {
    Add(K),
    Remove(K),
    /// Make a new one with this name and add it.
    Create(String),
}

/// The chosen things as chips and a button that opens a list to add more: typing filters it,
/// arrows and Enter pick, and a name that does not exist yet can be created. Without `many`,
/// a pick replaces the chosen one. `name` is the heading, for screen readers and tests.
pub fn chips<K: Clone + PartialEq>(
    ui: &mut Ui,
    t: &Theme,
    name: &str,
    language: Language,
    many: bool,
    chosen: &[K],
    options: &[Choice<K>],
) -> Option<Pick<K>> {
    let mut pick = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        for o in options.iter().filter(|o| chosen.contains(&o.key)) {
            if chip(ui, t, &shorten(&o.name, 30), o.color, true)
                .on_hover_text(tr("Click to remove"))
                .clicked()
            {
                pick = Some(Pick::Remove(o.key.clone()));
            }
        }
        let label = if many || chosen.is_empty() { tr("Add") } else { tr("Change") };
        let b = Button::new(text(join(icons::PLUS, label), 12.0, 500.0, t.muted))
            .fill(Color32::TRANSPARENT)
            .corner_radius(11)
            .wrap_mode(TextWrapMode::Extend)
            .min_size(vec2(0.0, 22.0));
        ui.spacing_mut().button_padding = vec2(8.0, 2.0);
        let r = ui.add(b);
        let r = named(r, &format!("{label}: {name}"));
        let popup = Popup::from_toggle_button_response(&r)
            .id(ui.make_persistent_id((name, "list"))) // the button moves when chips are added
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .gap(4.0)
            .width(240.0);
        let id = popup.get_id();
        let opened = popup.show(|ui| {
            ui.set_width(240.0);
            pick_list(ui, t, id, name, language, chosen, options)
        });
        match opened.map(|o| o.inner) {
            Some(Some(p)) => {
                if !many {
                    Popup::close_id(ui.ctx(), id);
                }
                pick = Some(p);
            }
            Some(None) => {}
            None => ui.data_mut(|d| d.remove::<(String, usize)>(id)),
        }
    });
    pick
}

fn pick_list<K: Clone + PartialEq>(
    ui: &mut Ui,
    t: &Theme,
    id: Id,
    name: &str,
    language: Language,
    chosen: &[K],
    options: &[Choice<K>],
) -> Option<Pick<K>> {
    let kept = ui.data(|d| d.get_temp::<(String, usize)>(id));
    let just_opened = kept.is_none();
    let (mut query, mut at) = kept.unwrap_or_default();
    let (up, down, enter) = ui.input_mut(|i| {
        let mut key = |k| i.consume_key(Modifiers::NONE, k);
        (key(Key::ArrowUp), key(Key::ArrowDown), key(Key::Enter))
    });
    let hint = tr("Type to find or create");
    let input = search(ui, t, &format!("{}: {name}", tr("Find")), hint, &mut query);
    if just_opened {
        input.request_focus();
    }
    if input.changed() {
        at = 0;
    }

    let wanted = lang::lower(language, query.trim());
    let mut found: Vec<(&Choice<K>, String)> =
        options.iter().map(|o| (o, lang::lower(language, &o.name))).collect();
    let create = !wanted.is_empty() && found.iter().all(|(_, n)| *n != wanted);
    found.retain(|(o, n)| !chosen.contains(&o.key) && n.contains(&wanted));
    found.sort_by(|a, b| lang::compare(language, &a.0.name, &b.0.name));
    let count = found.len() + usize::from(create);
    at = (at + usize::from(down)).saturating_sub(usize::from(up)).min(count.saturating_sub(1));

    let mut picked = None;
    ScrollArea::vertical().max_height(230.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for (i, (o, _)) in found.iter().enumerate() {
            let label = if o.name.is_empty() { tr("Without a name") } else { &o.name };
            let r = list_row(ui, t, Sign::Dot(t.tint(o.color)), label, t.text, None, i == at);
            if (up || down) && i == at {
                r.scroll_to_me(None);
            }
            if r.clicked() || (enter && i == at) {
                picked = Some(Pick::Add(o.key.clone()));
            }
        }
        if create {
            let label = format!("{} “{}”", tr("Create"), query.trim());
            let on = at == found.len();
            let r = list_row(ui, t, Sign::Icon(icons::PLUS), &label, t.accent, None, on);
            if r.clicked() || (enter && on) {
                picked = Some(Pick::Create(query.trim().into()));
            }
        }
        if count == 0 {
            ui.add_space(4.0);
            ui.label(text(tr("Type a name to create the first one."), 12.5, 400.0, t.muted));
        }
    });
    if picked.is_some() {
        (query, at) = Default::default();
        input.request_focus();
    }
    ui.data_mut(|d| d.insert_temp(id, (query, at)));
    picked
}

fn shorten(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.into();
    }
    let cut: String = s.chars().take(max - 1).collect();
    format!("{}…", cut.trim_end())
}

// --- parts of a screen ---------------------------------------------------------------------

/// Tabs with a line under the current one. Returns whether it changed.
pub fn tabs<T: PartialEq + Copy>(ui: &mut Ui, t: &Theme, value: &mut T, options: &[(T, &str)]) -> bool {
    let mut changed = false;
    let r = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 18.0;
        for (option, label) in options {
            let on = value == option;
            let l = line(ui, text(*label, 13.0, if on { 600.0 } else { 500.0 }, Color32::PLACEHOLDER), 200.0);
            let (rect, r) = ui.allocate_exact_size(vec2(l.size().x, 34.0), Sense::click());
            let color = if on || r.hovered() { t.text } else { t.muted };
            ui.painter().galley(pos2(rect.left(), rect.center().y - l.size().y / 2.0), l, color);
            if on || r.has_focus() {
                let y = rect.bottom() - 1.0;
                ui.painter().hline(rect.x_range(), y, Stroke::new(2.0, if on { t.accent } else { t.faint }));
            }
            r.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, *label));
            if r.clicked() && !on {
                (*value, changed) = (*option, true);
            }
        }
    });
    let edge = r.response.rect;
    ui.painter().hline(ui.max_rect().x_range(), edge.bottom(), Stroke::new(1.0, t.line));
    changed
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

/// The name of a status as the author reads it.
pub fn status_name(s: Status) -> &'static str {
    match s {
        Status::Idea => tr("Idea"),
        Status::Outlined => tr("Outlined"),
        Status::Draft => tr("Draft"),
        Status::Revised => tr("Revised"),
        Status::Done => tr("Done"),
    }
}
/// The colour of a status.
pub fn status_color(t: &Theme, s: Status) -> Color32 {
    match s {
        Status::Idea => t.faint,
        Status::Outlined => t.tint(Rgb::nth(3)),
        Status::Draft => t.tint(Rgb::nth(0)),
        Status::Revised => t.tint(Rgb::nth(4)),
        Status::Done => t.good,
    }
}
/// A small dot for a status: a ring until there is text, then filled.
pub fn status_dot(painter: &Painter, t: &Theme, at: Pos2, s: Status) {
    let color = status_color(t, s);
    if matches!(s, Status::Idea | Status::Outlined) {
        painter.circle_stroke(at, 3.4, Stroke::new(1.4, color));
    } else {
        painter.circle_filled(at, 4.0, color);
    }
}

/// 12345 as "12,345".
pub fn number(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}
