//! Small questions on the chart: what kind of tie, what name.

use super::{kinds, paint};
use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::*;
use loom_core::{RelationKind, SheetId};

/// A tie the author has just drawn. It enters the book when she is done with it.
pub struct Draft {
    pub from: SheetId,
    pub to: SheetId,
    pub kind: RelationKind,
    pub label: String,
    pub asked: bool,
}
/// A character who gets a name first.
#[derive(Default)]
pub struct Newcomer {
    /// Where on the chart; `None` for any free place.
    pub at: Option<Pos2>,
    pub name: String,
    pub asked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Answer {
    Open,
    Done,
    Cancel,
}

/// Where a small window does not cover `people`: right of them, else left, else below.
pub fn beside(canvas: Rect, people: Rect) -> Pos2 {
    const SIZE: Vec2 = vec2(280.0, 270.0);
    let y = people.center().y - SIZE.y / 2.0;
    if people.right() + SIZE.x < canvas.right() {
        pos2(people.right() + 8.0, y)
    } else if people.left() - SIZE.x > canvas.left() {
        pos2(people.left() - SIZE.x, y)
    } else {
        pos2(people.center().x - SIZE.x / 2.0, people.bottom())
    }
}

/// A small window at `at`. Returns the answer of its content and whether the author
/// clicked somewhere else.
fn popover(
    ui: &Ui,
    cx: &Cx,
    canvas: Rect,
    at: Pos2,
    name: &str,
    add: impl FnOnce(&mut Ui) -> Answer,
) -> (Answer, bool) {
    let frame = Frame::popup(ui.style()).inner_margin(14).corner_radius(14).shadow(cx.theme.shadow(24));
    let area = Area::new(Id::unique(name))
        .order(Order::Foreground)
        .fixed_pos(at)
        .constrain_to(canvas.shrink(8.0))
        .show(ui.ctx(), |ui| {
            frame.show(ui, |ui| {
                ui.set_width(240.0);
                add(ui)
            })
        });
    (area.inner.inner, area.response.clicked_elsewhere())
}

fn buttons(ui: &mut Ui, cx: &Cx, icon: &str, action: &str, ready: bool) -> Answer {
    ui.add_space(4.0);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let t = cx.theme;
        let done = ui.add_enabled_ui(ready, |ui| widgets::primary(ui, &t, icon, action)).inner.clicked();
        if done {
            Answer::Done
        } else if widgets::quiet(ui, &t, "", tr("Cancel")).clicked() {
            Answer::Cancel
        } else {
            Answer::Open
        }
    })
    .inner
}

/// Asks for the kind and the label of a new tie. A click beside it keeps the tie.
pub fn draft(ui: &Ui, cx: &mut Cx, canvas: Rect, at: Pos2, d: &mut Draft) -> Answer {
    let t = cx.theme;
    let and = if d.kind == RelationKind::Command { tr("leads") } else { tr("and") };
    let who = format!("{} {and} {}", paint::name_of(cx.book, d.from), paint::name_of(cx.book, d.to));
    let first = !std::mem::replace(&mut d.asked, true);
    let (answer, outside) = popover(ui, cx, canvas, at, "new-relation", |ui| {
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, &t, icons::REPEAT, tr("Swap direction"), false).clicked() {
                    std::mem::swap(&mut d.from, &mut d.to);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(Label::new(widgets::text(who, 13.0, 600.0, t.text)).truncate());
                });
            });
        });
        ui.spacing_mut().item_spacing.y = 6.0;
        kinds::picker(ui, &t, &mut d.kind);
        let r = widgets::field(ui, tr("Label"), tr("In a word: sisters, sworn to…"), &mut d.label);
        if first {
            r.request_focus();
        }
        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let answer = buttons(ui, cx, icons::CHECK, tr("Add relation"), true);
        if enter { Answer::Done } else { answer }
    });
    if outside && !first && answer == Answer::Open { Answer::Done } else { answer }
}

/// Asks for the name of a new character.
pub fn newcomer(ui: &Ui, cx: &mut Cx, canvas: Rect, at: Pos2, n: &mut Newcomer) -> Answer {
    let t = cx.theme;
    let first = !std::mem::replace(&mut n.asked, true);
    let (answer, outside) = popover(ui, cx, canvas, at, "new-character", |ui| {
        ui.label(widgets::text(tr("New character"), 13.0, 600.0, t.text));
        ui.spacing_mut().item_spacing.y = 6.0;
        let r = widgets::field(ui, tr("Name"), tr("Name"), &mut n.name);
        if first {
            r.request_focus();
        }
        let ready = !n.name.trim().is_empty();
        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let answer = buttons(ui, cx, icons::USER_PLUS, tr("Add"), ready);
        if enter && ready { Answer::Done } else { answer }
    });
    match answer {
        Answer::Open if outside && !first => {
            if n.name.trim().is_empty() {
                Answer::Cancel
            } else {
                Answer::Done
            }
        }
        answer => answer,
    }
}
