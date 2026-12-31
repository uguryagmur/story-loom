//! What the author does on the chart: clicking, dragging, drawing ties, menus.

use super::{
    Act, Look, Selection,
    canvas::{Canvas, Drag},
    edits, geometry,
    paint::{self, Line, Person},
    people::Waiting,
};
use crate::{cx::Cx, i18n::tr, icons, widgets};
use eframe::egui::*;
use loom_core::{RelationId, SheetId};
use std::collections::BTreeSet;

impl Canvas {
    /// Returns the line under the pointer.
    pub(super) fn touch_lines(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        back: &Response,
        lines: &[Line],
        look: &Look,
        acts: &mut Vec<Act>,
    ) -> Option<RelationId> {
        let mut hovered = None;
        for l in lines.iter().filter(|l| l.shown && l.chip.is_positive()) {
            let Some(relation) = cx.book.chart.relations.iter().find(|r| r.id == l.id) else { continue };
            let name = paint::describe(cx.book, relation);
            let r = ui.interact(l.chip, back.id.with(("relation", l.id)), Sense::click());
            r.widget_info(|| WidgetInfo::selected(Role::Button, true, l.selected, &name));
            if r.clicked() {
                acts.push(Act::Select(Selection::Relation(l.id)));
            }
            if r.hovered() || r.has_focus() {
                hovered = Some(l.id);
            }
            r.context_menu(|ui| relation_menu(ui, cx, l.id, acts));
            if look.selected != &Selection::Relation(l.id) {
                r.on_hover_text(name);
            }
        }
        if hovered.is_none()
            && let Some(p) = back.hover_pos().filter(|_| self.drag.is_none())
        {
            let near = lines.iter().filter(|l| l.shown).map(|l| (geometry::distance(&l.points, p), l.id));
            hovered = near.filter(|n| n.0 < 7.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|n| n.1);
        }
        hovered
    }

    /// Returns the person under the pointer.
    pub(super) fn touch_people(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        people: &[Person],
        look: &Look,
        acts: &mut Vec<Act>,
    ) -> Option<SheetId> {
        let mut hovered = None;
        let id = ui.scope_id();
        for p in people.iter().filter(|p| p.shown) {
            let r = ui.interact(p.portrait_rect(), id.with(("person", p.id)), Sense::click_and_drag());
            let name = paint::name_of(cx.book, p.id).to_owned();
            r.widget_info(|| WidgetInfo::selected(Role::Figure, true, p.selected, &name));
            if r.hovered() {
                hovered = Some(p.id);
                ui.set_cursor_icon(CursorIcon::PointingHand);
            }
            if r.has_focus() {
                ui.painter().circle_stroke(p.at, p.radius + 8.0, Stroke::new(1.5, cx.theme.accent));
            }
            if let Some(Drag::Tie { from, held: false }) = self.drag {
                if r.clicked() && from != p.id {
                    acts.push(Act::Draft(from, p.id));
                    self.drag = None;
                }
                continue;
            }
            if r.double_clicked() {
                acts.push(Act::Open(p.id));
            } else if r.clicked() {
                let more = ui.input(|i| i.modifiers.shift || i.modifiers.command);
                acts.push(if more { Act::Toggle(p.id) } else { Act::Select(Selection::one(p.id)) });
            }
            if r.drag_started_by(PointerButton::Primary) {
                self.grab(ui, p, look.selected, acts);
            }
            if r.dragged() {
                self.drag_people(ui);
            }
            if r.drag_stopped() {
                self.drop_people(cx);
                ui.ctx().request_repaint();
            }
            r.context_menu(|ui| person_menu(ui, cx, p.id, look.selected, acts));
        }
        hovered
    }

    fn grab(&mut self, ui: &Ui, p: &Person, selected: &Selection, acts: &mut Vec<Act>) {
        let who = match selected {
            Selection::People(all) if all.contains(&p.id) => all.clone(),
            _ => BTreeSet::from([p.id]),
        };
        if !p.selected {
            // Moving somebody does not open the side panel, but forgets another selection.
            acts.push(Act::Select(Selection::default()));
        }
        let Some(from) = ui.input(|i| i.pointer.press_origin()) else { return };
        let start = self.shown.iter().filter(|(s, _)| who.contains(s)).map(|(s, p)| (*s, *p)).collect();
        let from = self.camera().to_chart(self.rect, from);
        self.drag = Some(Drag::People { grabbed: p.id, from, start, by: Vec2::ZERO, guides: [None; 2] });
    }
    fn drag_people(&mut self, ui: &Ui) {
        let (camera, rect) = (self.camera(), self.rect);
        let Some(Drag::People { grabbed, from, start, by, guides }) = &mut self.drag else { return };
        let Some(pointer) = ui.input(|i| i.pointer.interact_pos()) else { return };
        let Some(origin) = start.get(grabbed) else { return };
        let wanted = *origin + (camera.to_chart(rect, pointer) - *from);
        let others = self.shown.iter().filter(|(s, _)| !start.contains_key(s)).map(|(_, p)| *p);
        let (at, found) = geometry::align(wanted, others, 6.0 / camera.zoom);
        (*by, *guides) = (at - *origin, found);
        ui.set_cursor_icon(CursorIcon::Grabbing);
    }
    fn drop_people(&mut self, cx: &mut Cx) {
        let Some(Drag::People { start, by, .. }) = self.drag.take() else { return };
        if by != Vec2::ZERO {
            cx.edit("move on the chart", |b| {
                for (id, p) in start {
                    if let Some(n) = edits::node(b, id) {
                        n.pos = (p + by).round().into();
                    }
                }
            });
        }
    }

    /// The small button at a portrait from which a new tie is drawn.
    pub(super) fn touch_handle(
        &mut self,
        ui: &Ui,
        cx: &Cx,
        people: &[Person],
        look: &Look,
        acts: &mut Vec<Act>,
    ) -> Option<Response> {
        let ids = ui.scope_id();
        let handle = |p: &Person| ids.with(("handle", p.id));
        // A quick hand has left the portrait before the drag begins, and the button must not go.
        let held = |p: &&Person| {
            ui.ctx()
                .read_response(handle(p))
                .is_some_and(|r| r.is_pointer_button_down_on() || r.drag_stopped())
        };
        let owner = match self.drag {
            Some(Drag::Tie { from, held: true }) => people.iter().find(|p| p.id == from),
            _ if self.drag.is_some() || look.draft.is_some() => None,
            _ if let Some(p) = people.iter().find(held) => Some(p),
            _ => {
                let over = ui.rect_contains_pointer(self.rect);
                let pointer = ui.input(|i| i.pointer.hover_pos()).filter(|_| over);
                let near = |p: &&Person| {
                    pointer.is_some_and(|q| q.distance(p.at) < handle_distance(p.radius) + 12.0)
                };
                let chosen = |p: &&Person| *look.selected == Selection::one(p.id);
                people.iter().filter(|p| p.shown).find(near).or_else(|| people.iter().find(chosen))
            }
        };
        let p = owner.filter(|p| p.shown)?;
        let at = p.at + Vec2::angled(-std::f32::consts::FRAC_PI_4) * handle_distance(p.radius);
        let r = ui.interact(Rect::from_center_size(at, vec2(22.0, 22.0)), handle(p), Sense::click_and_drag());
        let name = tr!("New relation from {name}", name = paint::name_of(cx.book, p.id));
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
        if r.clicked() {
            self.start_tie(p.id);
        }
        if r.drag_started_by(PointerButton::Primary) {
            self.drag = Some(Drag::Tie { from: p.id, held: true });
        }
        if r.drag_stopped() {
            if let Some(to) = self.tie_target(people, r.interact_pointer_pos()) {
                acts.push(Act::Draft(p.id, to));
            }
            self.drag = None;
        }
        Some(
            r.on_hover_cursor(CursorIcon::Crosshair)
                .on_hover_text(tr("Drag to another character to tie them")),
        )
    }
    /// Who the new tie would go to.
    pub(super) fn tie_target(&self, people: &[Person], pointer: Option<Pos2>) -> Option<SheetId> {
        let Some(Drag::Tie { from, .. }) = self.drag else { return None };
        let pointer = pointer?;
        let near = |p: &&Person| p.shown && p.id != from && p.at.distance(pointer) < p.radius + 12.0;
        people.iter().find(near).map(|p| p.id)
    }

    pub(super) fn touch_back(
        &mut self,
        ui: &Ui,
        cx: &mut Cx,
        back: &Response,
        line: Option<RelationId>,
        acts: &mut Vec<Act>,
    ) {
        let pointer = back.interact_pointer_pos();
        if back.double_clicked() && line.is_none() {
            acts.push(Act::Name(pointer.map(|p| self.camera().to_chart(self.rect, p))));
        } else if back.clicked() && !self.cancel() {
            acts.push(Act::Select(line.map_or(Selection::default(), Selection::Relation)));
        }
        let space = ui.input(|i| i.key_down(Key::Space));
        if back.drag_started_by(PointerButton::Primary) && !space && self.drag.is_none() {
            self.drag = ui.input(|i| i.pointer.press_origin()).map(|from| Drag::Frame { from });
        }
        if back.drag_stopped()
            && let Some(Drag::Frame { from }) = self.drag
        {
            let frame = Rect::from_two_pos(from, pointer.unwrap_or(from));
            self.drag = None;
            acts.push(Act::Frame(frame, ui.input(|i| i.modifiers.shift)));
        }
        if back.secondary_clicked() {
            self.menu_on = line;
        }
        let at = pointer.map(|p| self.camera().to_chart(self.rect, p));
        back.context_menu(|ui| match self.menu_on {
            Some(id) => relation_menu(ui, cx, id, acts),
            None => {
                let t = cx.theme;
                ui.spacing_mut().item_spacing.y = 1.0;
                if widgets::menu_item(ui, &t, icons::USER_PLUS, tr("New character here…"), None).clicked() {
                    // The menu opened where the character should stand.
                    acts.push(Act::Name(at.or(Some(self.camera().to_chart(self.rect, ui.min_rect().min)))));
                }
                widgets::menu_line(ui, &t);
                if widgets::menu_item(ui, &t, icons::WAND_SPARKLES, tr("Tidy up"), None).clicked() {
                    acts.push(Act::Tidy);
                }
                if widgets::menu_item(ui, &t, icons::MAXIMIZE, tr("Show everybody"), None).clicked() {
                    acts.push(Act::Fit);
                }
            }
        });
    }
    /// The people inside a frame on the screen.
    pub fn framed(&self, frame: Rect) -> BTreeSet<SheetId> {
        let inside = |p: &Pos2| frame.contains(self.camera().to_screen(self.rect, *p));
        self.shown.iter().filter(|(_, p)| inside(p)).map(|(s, _)| *s).collect()
    }

    pub(super) fn drop_waiting(&self, ui: &Ui, back: &Response, acts: &mut Vec<Act>) {
        if let Some(who) = back.dnd_release_payload::<Waiting>()
            && let Some(p) = ui.input(|i| i.pointer.latest_pos())
        {
            acts.push(Act::Add(who.0, Some(self.camera().to_chart(self.rect, p))));
        }
    }

    pub(super) fn hint(&self, cx: &Cx) -> Option<String> {
        let Some(Drag::Tie { from, held: false }) = self.drag else { return None };
        let name = paint::name_of(cx.book, from);
        Some(tr!("Click the character {name} is tied to. Escape cancels.", name = name))
    }
}

/// Outside the portrait, and never so near that it is hit instead of the person.
fn handle_distance(radius: f32) -> f32 {
    (radius + 5.0).max(27.0)
}

fn relation_menu(ui: &mut Ui, cx: &Cx, id: RelationId, acts: &mut Vec<Act>) {
    let t = cx.theme;
    ui.spacing_mut().item_spacing.y = 1.0;
    if widgets::menu_item(ui, &t, icons::PENCIL, tr("Edit##verb"), None).clicked() {
        acts.push(Act::Select(Selection::Relation(id)));
    }
    if widgets::menu_item(ui, &t, icons::REPEAT, tr("Swap direction"), None).clicked() {
        acts.push(Act::Swap(id));
    }
    widgets::menu_line(ui, &t);
    if widgets::menu_danger(ui, &t, icons::UNLINK, tr("Delete relation")).clicked() {
        acts.push(Act::DeleteRelation(id));
    }
}

fn person_menu(ui: &mut Ui, cx: &Cx, id: SheetId, selected: &Selection, acts: &mut Vec<Act>) {
    let t = cx.theme;
    ui.spacing_mut().item_spacing.y = 1.0;
    if widgets::menu_item(ui, &t, icons::WAYPOINTS, tr("New relation…"), None).clicked() {
        acts.push(Act::Tie(id));
    }
    if widgets::menu_item(ui, &t, icons::USER, tr("Open character page"), None).clicked() {
        acts.push(Act::Open(id));
    }
    let on = cx.nav.playhead.follow == Some(id);
    let label =
        if on { tr("Stop following##a character") } else { tr("Follow through the story##a character") };
    if widgets::menu_item(ui, &t, icons::ROUTE, label, None).clicked() {
        acts.push(Act::Follow((!on).then_some(id)));
    }
    widgets::menu_line(ui, &t);
    if widgets::menu_item(ui, &t, icons::EYE_OFF, tr("Remove from the chart"), None).clicked() {
        let who = match selected {
            Selection::People(all) if all.contains(&id) => all.clone(),
            _ => BTreeSet::from([id]),
        };
        acts.push(Act::Remove(who));
    }
}
