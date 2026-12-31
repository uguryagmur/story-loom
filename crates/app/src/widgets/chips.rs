//! Coloured tags, and choosing characters, places, plotlines and labels with them.

use super::{
    buttons::{join, named},
    menus::{Sign, list_row},
    search, text,
};
use crate::{i18n::tr, icons, theme::Theme};
use eframe::egui::*;
use loom_core::{Language, Rgb, find::Words, lang};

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
        let (label, said) = if many || chosen.is_empty() {
            (tr("Add##verb"), tr!("Add: {name}", name = name))
        } else {
            (tr("Change##verb"), tr!("Change: {name}", name = name))
        };
        let b = Button::new(text(join(icons::PLUS, label), 12.0, 500.0, t.muted))
            .fill(Color32::TRANSPARENT)
            .corner_radius(11)
            .wrap_mode(TextWrapMode::Extend)
            .min_size(vec2(0.0, 22.0));
        ui.spacing_mut().button_padding = vec2(8.0, 2.0);
        let r = ui.add(b);
        let r = named(r, &said);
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
    let input = search(ui, t, &tr!("Find: {name}", name = name), hint, &mut query);
    if just_opened {
        input.request_focus();
    }
    if input.changed() {
        at = 0;
    }

    let wanted = lang::lower(language, query.trim());
    let create = !wanted.is_empty() && options.iter().all(|o| lang::lower(language, &o.name) != wanted);
    let words = Words::new(&query, language);
    let fits = |o: &&Choice<K>| !chosen.contains(&o.key) && words.are_in(&o.name);
    let mut found: Vec<&Choice<K>> = options.iter().filter(fits).collect();
    found.sort_by(|a, b| lang::compare(language, &a.name, &b.name));
    let count = found.len() + usize::from(create);
    at = (at + usize::from(down)).saturating_sub(usize::from(up)).min(count.saturating_sub(1));

    let mut picked = None;
    ScrollArea::vertical().max_height(230.0).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for (i, o) in found.iter().enumerate() {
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
            let label = tr!("Create “{name}”", name = query.trim());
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
