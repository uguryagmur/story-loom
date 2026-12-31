//! Plotlines and labels: the list on the left, and the page of one of them.

use super::{
    Act, Item, list,
    page::{GAP, WIDE, side},
    picture::Pictures,
    scene_count, story, typed,
};
use crate::{cx::Cx, i18n::tr, icons, theme::Theme, widgets};
use eframe::egui::*;
use std::collections::HashMap;

const ROW: f32 = 34.0;

pub fn list(
    ui: &mut Ui,
    cx: &Cx,
    shown: &[Item],
    scenes: &HashMap<Item, usize>,
    selected: Option<Item>,
) -> Option<Act> {
    let t = cx.theme;
    let mut act = None;
    ScrollArea::vertical().id_salt("threads").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (head, new, hint, add, plot) in [
            (
                tr("Plotlines"),
                tr("New plotline"),
                tr("The strands of your story, such as a mystery or a romance."),
                Act::NewPlotline,
                true,
            ),
            (
                tr("Labels##coloured marks for scenes"),
                tr("New label"),
                tr("Marks for scenes and pages, such as “Clue” or “Check this”."),
                Act::NewLabel,
                false,
            ),
        ] {
            ui.horizontal(|ui| {
                ui.set_min_height(36.0);
                ui.add_space(4.0);
                ui.label(widgets::text(head, 12.0, 600.0, t.muted));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::quiet_named(ui, &t, icons::PLUS, tr("New##button that adds one"), new, None)
                        .clicked()
                    {
                        act = Some(add);
                    }
                });
            });
            let of_kind = |i: &&Item| matches!(i, Item::Plotline(_)) == plot;
            let mut any = false;
            for item in shown.iter().filter(of_kind) {
                any = true;
                let n = scenes.get(item).copied().unwrap_or(0);
                act = row(ui, cx, &t, *item, n, selected == Some(*item)).or(act);
            }
            if !any {
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    ui.add(Label::new(widgets::text(hint, 12.5, 400.0, t.muted)).wrap());
                });
            }
            ui.add_space(14.0);
        }
    });
    act
}

fn row(ui: &mut Ui, cx: &Cx, t: &Theme, item: Item, scenes: usize, selected: bool) -> Option<Act> {
    let name = item.name(cx.book);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let r = ui.interact(rect, Id::unique(("world-row", item)), Sense::CLICK);
    r.widget_info(|| WidgetInfo::selected(Role::ListItem, true, selected, name));
    if selected || r.hovered() || r.context_menu_opened() {
        let color = if selected { t.selection } else { t.hover };
        ui.painter().rect_filled(rect.shrink2(vec2(0.0, 1.0)), 8.0, color);
    }
    let y = rect.center().y;
    ui.painter().circle_filled(pos2(rect.left() + 16.0, y), 5.0, t.tint(item.color(cx.book)));
    let n = widgets::text(widgets::number(scenes), 12.0, 450.0, t.muted);
    let n = widgets::line(ui, n, 60.0);
    let right = rect.right() - 10.0 - n.size().x;
    widgets::paint_line(ui, right, y, n);
    let left = rect.left() + 32.0;
    let line = widgets::text(name, 13.0, if selected { 600.0 } else { 500.0 }, t.text);
    let line = widgets::line(ui, line, right - left - 8.0);
    widgets::paint_line(ui, left, y, line);
    let act = list::menu(&r, t, item);
    let (clicked, twice) = (r.clicked(), r.double_clicked());
    r.on_hover_text(tr!("{label}: {value}", label = name, value = scene_count(scenes)));
    act.or(twice.then_some(Act::Rename(item))).or(clicked.then_some(Act::Select(item)))
}

/// Name, colour and scenes of a plotline or label.
pub fn page(
    ui: &mut Ui,
    cx: &mut Cx,
    item: Item,
    story: &story::Story,
    pictures: &mut Pictures,
    all: &mut bool,
    write_name: bool,
) -> Option<Act> {
    let t = cx.theme;
    let mut act = None;
    let plot = matches!(item, Item::Plotline(_));
    let mut named = item.named_mut(cx.book).cloned()?;
    ui.horizontal(|ui| {
        ui.label(widgets::text(
            if plot { tr("Plotline") } else { tr("Label##coloured mark for scenes") },
            12.5,
            500.0,
            t.muted,
        ));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let r = widgets::icon_button(ui, &t, icons::ELLIPSIS, tr("More##menu"), false);
            widgets::menu(&r, 170.0, |ui| act = list::more(ui, &t, item));
        });
    });
    let r = widgets::title_input(ui, &t, tr("Name"), tr("Name"), &mut named.name, 32.0);
    if write_name {
        r.request_focus();
    }
    typed(cx, &r, "name##undo", |b| {
        if let Some(n) = item.named_mut(b) {
            n.name = named.name;
        }
    });
    ui.add_space(4.0);
    if widgets::colors(ui, &t, &mut named.color) {
        cx.edit("colour##undo", |b| {
            if let Some(n) = item.named_mut(b) {
                n.color = named.color;
            }
        });
    }
    ui.add_space(12.0);
    let hint = if plot {
        tr(
            "No scene belongs to it yet. Choose it under Plotlines beside a scene, and the scene appears here.",
        )
    } else {
        tr("No scene has it yet. Choose it under Labels beside a scene, and the scene appears here.")
    };
    let color = t.tint(named.color);
    let width = ui.available_width();
    if width < WIDE {
        card(ui, &t, |ui| story::scenes(ui, cx, story, color, hint, all));
        return who(ui, cx, story, pictures).or(act);
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        ui.vertical(|ui| {
            ui.set_width(width - side(width) - GAP);
            card(ui, &t, |ui| story::scenes(ui, cx, story, color, hint, all));
        });
        ui.vertical(|ui| {
            ui.set_width(side(width));
            act = who(ui, cx, story, pictures).or(act);
        });
    });
    act
}

fn card(ui: &mut Ui, t: &Theme, add: impl FnOnce(&mut Ui)) {
    widgets::card(t).inner_margin(20).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
    ui.add_space(GAP - 8.0);
}

/// Who is in the scenes, and the pages with the label.
fn who(ui: &mut Ui, cx: &Cx, story: &story::Story, pictures: &mut Pictures) -> Option<Act> {
    let t = cx.theme;
    let mut act = None;
    if story.has_company() {
        card(ui, &t, |ui| act = story::company(ui, cx, story, pictures, tr("Who is in it")));
    }
    if !story.sheets.is_empty() {
        card(ui, &t, |ui| {
            ui.label(widgets::title(tr("Pages with this label"), 17.0, t.text));
            for id in &story.sheets {
                let Some(s) = cx.book.sheets.get(id) else { continue };
                let icon = super::picture::icon(s.kind);
                if widgets::menu_item(ui, &t, icon, Item::Sheet(*id).name(cx.book), None).clicked() {
                    act = Some(Act::Select(Item::Sheet(*id)));
                }
            }
        });
    }
    act
}
