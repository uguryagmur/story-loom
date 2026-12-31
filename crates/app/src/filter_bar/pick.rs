//! A list inside an open menu to tick things in.

use crate::{
    i18n::tr,
    icons,
    theme::Theme,
    widgets::{self, Choice, Pick},
};
use eframe::egui::*;
use loom_core::{Language, find::Words, lang};

/// Longer lists get a search field.
const LONG: usize = 8;

/// Shows `options` with the chosen ones marked; a click adds or removes one. With `create`,
/// a name that does not exist yet can be made into a new one.
pub fn list<K: Clone + PartialEq>(
    ui: &mut Ui,
    t: &Theme,
    name: &str,
    language: Language,
    options: &[Choice<K>],
    chosen: &[K],
    create: bool,
) -> Option<Pick<K>> {
    ui.set_width(224.0);
    ui.spacing_mut().item_spacing.y = 1.0;
    let mut query = String::new();
    let mut enter = false;
    // What was typed, and the last pass it was on screen: it starts empty every time.
    let id = ui.make_persistent_id((name, "query"));
    let now = ui.ctx().cumulative_pass_nr();
    if create || options.len() > LONG {
        let kept = ui.data(|d| d.get_temp::<(String, u64)>(id)).filter(|(_, last)| last + 1 >= now);
        let just_opened = kept.is_none();
        query = kept.unwrap_or_default().0;
        let hint = if create { tr("Type to find or create") } else { tr("Type to find") };
        let r = widgets::search(ui, t, &tr!("Find: {name}", name = name), hint, &mut query);
        enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if just_opened || enter {
            r.request_focus();
        }
        ui.add_space(4.0);
    }

    let wanted = lang::lower(language, query.trim());
    let is_new = || options.iter().all(|o| lang::lower(language, &o.name) != wanted);
    let new = create && !wanted.is_empty() && is_new();
    let words = Words::new(&query, language);
    let mut found: Vec<&Choice<K>> = options.iter().filter(|o| words.are_in(&o.name)).collect();
    found.sort_by(|a, b| lang::compare(language, &a.name, &b.name));

    let mut pick = None;
    // The least height lets the list grow again after typing has made it short.
    ScrollArea::vertical().max_height(260.0).min_scrolled_height(260.0).show(ui, |ui| {
        for (i, o) in found.iter().enumerate() {
            let on = chosen.contains(&o.key);
            let label = if o.name.is_empty() { tr("Without a name") } else { &o.name };
            let first = enter && !wanted.is_empty() && i == 0;
            if widgets::menu_color(ui, t, t.tint(o.color), label, on).clicked() || first {
                let key = o.key.clone();
                pick = Some(if on { Pick::Remove(key) } else { Pick::Add(key) });
            }
        }
        if new {
            let label = tr!("Create “{name}”", name = query.trim());
            let clicked = widgets::menu_item(ui, t, icons::PLUS, &label, None).clicked();
            if clicked || (enter && found.is_empty()) {
                pick = Some(Pick::Create(query.trim().into()));
            }
        }
        if found.is_empty() && !new {
            let text =
                if create { tr("Type a name to create the first one.") } else { tr("Nothing here yet.") };
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.add_space(8.0);
                ui.label(widgets::text(text, 12.5, 400.0, t.muted));
            });
            ui.add_space(6.0);
        }
    });
    if pick.is_some() {
        query.clear();
    }
    ui.data_mut(|d| d.insert_temp(id, (query, now)));
    pick
}
