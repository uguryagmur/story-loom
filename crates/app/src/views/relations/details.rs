//! The side panel about the selected people or the selected tie.

use super::{Act, Selection, edits, kinds, paint, people, presence, scene_picker, tidy};
use crate::{
    cx::Cx,
    i18n::{count, tr},
    icons,
    playback::{Moment, cut},
    views::publish::books::spine,
    widgets,
};
use eframe::egui::*;
use loom_core::{RelationId, RelationKind, SheetId, Span, moment};
use std::collections::BTreeSet;

pub fn ui(ui: &mut Ui, cx: &mut Cx, selected: &Selection, moment: &Moment, acts: &mut Vec<Act>) {
    ScrollArea::vertical().id_salt(selected).auto_shrink([false, false]).show(ui, |ui| {
        ui.push_id(selected, |ui| match selected {
            Selection::Relation(id) => relation(ui, cx, *id, moment, acts),
            Selection::People(who) if who.len() == 1 => {
                who.iter().for_each(|id| person(ui, cx, *id, moment, acts));
            }
            Selection::People(who) => several(ui, cx, who, acts),
        });
        ui.add_space(12.0);
    });
}

fn heading(ui: &mut Ui, cx: &Cx, title: &str, acts: &mut Vec<Act>) {
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::icon_button(ui, &cx.theme, icons::X, tr("Close"), false).clicked() {
                acts.push(Act::Select(Selection::default()));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(Label::new(widgets::title(title, 18.0, cx.theme.text)).truncate());
            });
        });
    });
}

fn relation(ui: &mut Ui, cx: &mut Cx, id: RelationId, moment: &Moment, acts: &mut Vec<Act>) {
    let t = cx.theme;
    let Some(r) = cx.book.chart.relations.iter().find(|r| r.id == id).cloned() else { return };
    heading(ui, cx, tr("Relation##between characters"), acts);
    ui.spacing_mut().item_spacing.y = 4.0;
    let mut end = |ui: &mut Ui, cx: &mut Cx, sheet: SheetId, about: &str| {
        let name = tr!("Select {name}##a character", name = paint::name_of(cx.book, sheet));
        if ui.push_id(sheet, |ui| people::row(ui, cx, sheet, about, &name, Sense::click())).inner.clicked() {
            acts.push(Act::Select(Selection::one(sheet)));
        }
    };
    let above = tidy::stands_above(cx.book.language, &r);
    let (first, second) = match r.kind {
        RelationKind::Command => (tr("Gives the orders"), tr("Takes the orders")),
        RelationKind::Family if above => (tr("Above when you tidy up"), tr("Below##in a family tree")),
        _ => ("", ""),
    };
    end(ui, cx, r.from, first);
    end(ui, cx, r.to, second);
    if widgets::quiet(ui, &t, icons::REPEAT, tr("Swap direction")).clicked() {
        acts.push(Act::Swap(id));
    }

    widgets::section(ui, &t, tr("Kind##of relation"));
    let mut kind = r.kind;
    if ui.scope(|ui| kinds::picker(ui, &t, &mut kind)).inner {
        cx.edit("kind of relation", |b| {
            if let Some(r) = edits::relation(b, id) {
                r.kind = kind;
            }
        });
    }
    widgets::section(ui, &t, tr("Label##word on the line of a relation"));
    let mut label = r.label.clone();
    let field = widgets::field(
        ui,
        tr("Label##word on the line of a relation"),
        tr("In a word: sisters, sworn to…"),
        &mut label,
    );
    if field.changed() {
        cx.edit_run("label of relation", None, |b| {
            if let Some(r) = edits::relation(b, id) {
                r.label = label;
            }
        });
    }
    if field.lost_focus() {
        cx.history.end_run();
    }
    if let Some(new) = span(ui, cx, &r.span, moment) {
        cx.edit("scenes of relation", |b| {
            if let Some(r) = edits::relation(b, id) {
                r.span = new;
            }
        });
    }
    ui.add_space(14.0);
    if widgets::menu_danger(ui, &t, icons::UNLINK, tr("Delete relation")).clicked() {
        acts.push(Act::DeleteRelation(id));
    }
}

fn person(ui: &mut Ui, cx: &mut Cx, id: SheetId, moment: &Moment, acts: &mut Vec<Act>) {
    let t = cx.theme;
    let Some(sheet) = cx.book.sheets.get(&id).cloned() else { return };
    let Some(own) = cx.book.chart.nodes.iter().find(|n| n.sheet == id).map(|n| n.span) else { return };
    heading(ui, cx, paint::name(&sheet), acts);
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(60.0, 60.0), Sense::hover());
        paint::portrait(ui.painter(), cx, id, rect.center(), 28.0);
        if !sheet.tagline.is_empty() {
            ui.add(Label::new(widgets::text(&sheet.tagline, 13.0, 400.0, t.muted)).wrap());
        }
    });
    ui.spacing_mut().item_spacing.y = 4.0;
    let open = ui.scope(|ui| {
        ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);
        widgets::secondary(ui, &t, icons::USER, tr("Open character page"))
    });
    if open.inner.clicked() {
        acts.push(Act::Open(id));
    }

    widgets::section(ui, &t, tr("Relations##between characters"));
    let ties: Vec<_> =
        cx.book.chart.relations.iter().filter(|r| r.from == id || r.to == id).cloned().collect();
    for r in ties {
        let other = if r.from == id { r.to } else { r.from };
        let about = match (r.kind, r.from == id) {
            _ if !r.label.trim().is_empty() => r.label.trim(),
            (RelationKind::Command, true) => tr("Takes the orders"),
            (RelationKind::Command, false) => tr("Gives the orders"),
            (kind, _) => kinds::name(kind),
        };
        let name = tr!("Relation: {what}", what = paint::describe(cx.book, &r));
        let row = ui.push_id(r.id, |ui| people::row(ui, cx, other, about, &name, Sense::click())).inner;
        let at = row.rect.right_center() - vec2(16.0, 0.0);
        let (icon, color) = (kinds::icon(r.kind), kinds::color(&t, r.kind));
        ui.painter().text(at, Align2::CENTER_CENTER, icon, FontId::proportional(14.0), color);
        if row.clicked() {
            acts.push(Act::Select(Selection::Relation(r.id)));
        }
    }
    if widgets::quiet(ui, &t, icons::PLUS, tr("New relation")).clicked() {
        acts.push(Act::Tie(id));
    }
    if let Some(new) = span(ui, cx, &own, moment) {
        cx.edit("scenes on the chart", |b| {
            if let Some(n) = edits::node(b, id) {
                n.span = new;
            }
        });
    }
    remove(ui, cx, &BTreeSet::from([id]), acts);
}

fn several(ui: &mut Ui, cx: &mut Cx, who: &BTreeSet<SheetId>, acts: &mut Vec<Act>) {
    heading(ui, cx, &count!(who.len(), "{n} character", "{n} characters"), acts);
    let hint = tr("Drag one of them to move them all.");
    ui.label(widgets::text(hint, 12.5, 400.0, cx.theme.muted));
    ui.spacing_mut().item_spacing.y = 4.0;
    for id in who {
        let name = tr!("Select {name}##a character", name = paint::name_of(cx.book, *id));
        if ui.push_id(id, |ui| people::row(ui, cx, *id, "", &name, Sense::click())).inner.clicked() {
            acts.push(Act::Select(Selection::one(*id)));
        }
    }
    remove(ui, cx, who, acts);
}

fn remove(ui: &mut Ui, cx: &Cx, who: &BTreeSet<SheetId>, acts: &mut Vec<Act>) {
    let t = cx.theme;
    ui.add_space(14.0);
    if widgets::menu_item(ui, &t, icons::EYE_OFF, tr("Remove from the chart"), None).clicked() {
        acts.push(Act::Remove(who.clone()));
    }
    let note = tr("Characters and their relations stay in the book.");
    ui.label(widgets::text(note, 11.5, 400.0, t.muted));
}

/// The scenes in which something holds. Returns the changed span.
fn span(ui: &mut Ui, cx: &Cx, span: &Span, moment: &Moment) -> Option<Span> {
    let t = cx.theme;
    let mut new = *span;
    widgets::section(ui, &t, tr("From scene"));
    let from = tr("From the start");
    if let Some(v) = scene_picker::show(ui, &t, cx.book, moment, tr("From scene"), from, span.from) {
        new.from = v;
    }
    widgets::section(ui, &t, tr("Until scene"));
    let until = tr("To the end");
    if let Some(v) = scene_picker::show(ui, &t, cx.book, moment, tr("Until scene"), until, span.until) {
        new.until = v;
    }
    if cx.book.is_series() {
        books(ui, cx, &new, moment);
    }
    let trouble = presence::trouble(&new, moment).map(|trouble| match (trouble, cx.nav.playhead.order) {
        (presence::Trouble::SceneGone, _) => cut(&moment.line.ends, &new).unwrap_or_default(),
        (_, moment::Order::Story) => tr("In story order this ends before it starts, so it never shows."),
        (_, moment::Order::Reading) => tr("In reading order this ends before it starts, so it never shows."),
    });
    if let Some(text) = trouble {
        ui.add_space(2.0);
        let text = format!("{}  {text}", icons::TRIANGLE_ALERT);
        ui.add(Label::new(widgets::text(text, 12.0, 450.0, t.danger)).wrap());
    }
    (new != *span).then_some(new)
}

/// In which books of the series it holds: these in their colours, the others pale.
fn books(ui: &mut Ui, cx: &Cx, span: &Span, moment: &Moment) {
    let t = cx.theme;
    widgets::section(ui, &t, tr("In these books"));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
        for (book, on) in presence::books(cx.book, span, moment) {
            let (rect, r) = ui.allocate_exact_size(vec2(17.0, 24.0), Sense::hover());
            let mut painter = ui.painter().clone();
            painter.set_opacity(if on { 1.0 } else { 0.45 });
            spine(ui, &painter, &t, rect.left(), rect.center().y, &book);
            let holds = if on { book.name } else { tr!("Not in {book}", book = book.name) };
            r.widget_info(|| WidgetInfo::labeled(Role::Image, true, &holds));
            r.on_hover_text(holds);
        }
    });
}
