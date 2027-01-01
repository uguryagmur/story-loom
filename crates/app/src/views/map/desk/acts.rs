//! What one can do with the selected drawing: its frame, its buttons, its menu and its keys.

use super::{SIZES, corners, knob, spot};
use crate::{
    cx::Cx,
    i18n::tr,
    icons,
    scene_list::SceneList,
    theme::{Theme, ThemeKind},
    views::map::{
        MapView,
        ask::Asking,
        camera::{Share, on_screen, share},
        canvas::Look,
        change,
        drawings::{self, Art, Spot},
        overlay::{plate, shield},
        sea::is_wet,
    },
    widgets,
};
use eframe::egui::*;
use loom_core::{MapId, Piece, PieceId, StoryMap};
use std::rc::Rc;

const COPY: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::D);
/// How far an arrow key moves a drawing, in points on the screen, and how far with Shift.
const NUDGE: [f32; 2] = [2.0, 16.0];

#[derive(Clone, Copy, PartialEq)]
pub enum Act {
    Name,
    Place,
    From,
    Until,
    Always,
    Smaller,
    Larger,
    Turn,
    Flip,
    Front,
    Back,
    Copy,
    Delete,
}

/// The buttons below a drawing; the menu has them, too.
fn acts() -> [(Act, &'static str, &'static str); 9] {
    [
        (Act::Name, icons::TYPE, tr("Name…##give a drawing on a map a name")),
        (Act::Smaller, icons::MINIMIZE_2, tr("Smaller")),
        (Act::Larger, icons::MAXIMIZE_2, tr("Larger")),
        (Act::Turn, icons::ROTATE_CCW, tr("Turn##a drawing on a map")),
        (Act::Flip, icons::GIT_COMPARE_ARROWS, tr("Mirror##turn left and right round")),
        (Act::Front, icons::ARROW_UP, tr("Above all others")),
        (Act::Back, icons::ARROW_DOWN, tr("Below all others")),
        (Act::Copy, icons::COPY, tr("Duplicate")),
        (Act::Delete, icons::TRASH_2, tr("Delete")),
    ]
}
fn shortcut(act: Act) -> Option<KeyboardShortcut> {
    (act == Act::Copy).then_some(COPY)
}

pub fn menu(ui: &mut Ui, t: &Theme, piece: &Piece) -> Option<Act> {
    ui.set_min_width(250.0);
    ui.spacing_mut().item_spacing.y = 1.0;
    let mut out = None;
    let mut story = vec![
        (Act::Place, icons::MAP_PIN, tr("Make it a place of the story")),
        (Act::From, icons::EYE, tr("Appears with a scene…##a drawing on a map")),
        (Act::Until, icons::EYE_OFF, tr("Vanishes with a scene…##a drawing on a map")),
    ];
    if piece.from.is_some() || piece.until.is_some() {
        story.push((Act::Always, icons::CIRCLE, tr("Always there##a drawing on a map, in every scene")));
    }
    let (name, rest) = (acts()[0], &acts()[1..]);
    for (act, icon, label) in [name].into_iter().chain(story) {
        if widgets::menu_item(ui, t, icon, label, None).clicked() {
            out = Some(act);
        }
    }
    widgets::menu_line(ui, t);
    for (act, icon, label) in rest {
        let row = match act {
            Act::Delete => widgets::menu_danger(ui, t, icon, label),
            _ => widgets::menu_item(ui, t, icon, label, shortcut(*act)),
        };
        if row.clicked() {
            out = Some(*act);
        }
    }
    widgets::menu_line(ui, t);
    let hint = tr("Arrow keys move it, with Shift farther. Drag it with Alt held to copy it.");
    ui.scope(|ui| {
        ui.set_max_width(250.0);
        ui.label(widgets::text(hint, 11.5, 400.0, t.muted));
    });
    out
}

pub fn frame(ui: &Ui, spot: &Spot, art: &Art) {
    let (p, paper) = (ui.painter(), Theme::of(ThemeKind::Parchment));
    let corners = corners(spot, art);
    let line = Stroke::new(1.5, paper.accent);
    p.add(Shape::closed_line(corners.to_vec(), line));
    let top = corners[0] + (corners[1] - corners[0]) / 2.0;
    let knob = knob(spot, art);
    p.line_segment([top, knob], line);
    for at in corners.into_iter().chain([knob]) {
        p.circle(at, 5.5, paper.raised, line);
    }
}

/// The buttons in a row, and above them `when` the drawing is there.
pub fn buttons(
    ui: &mut Ui,
    cx: &Cx,
    look: &Look,
    spot: &Spot,
    art: &Rc<Art>,
    when: Option<String>,
) -> Option<Act> {
    let t = cx.theme;
    let bounds = spot.bounds(art);
    let text = if when.is_some() { 22.0 } else { 0.0 };
    let wide = acts().len() as f32 * 30.0 + 8.0;
    let when = when.map(|when| widgets::line(ui, widgets::text(when, 12.0, 500.0, t.muted), 420.0));
    let wide = when.as_ref().map_or(wide, |line| wide.max(line.size().x + 24.0));
    let size = vec2(wide, 38.0 + text);
    let room = look.view.shrink(8.0);
    // Below the drawing, or above it where there is no room, but always in sight.
    let below = bounds.bottom() + 14.0;
    let y = if below + size.y < room.bottom() { below } else { bounds.top() - 44.0 - size.y };
    let x = (bounds.center().x - size.x / 2.0).min(room.right() - size.x).max(room.left());
    let rect = Rect::from_min_size(pos2(x, y.clamp(room.top(), room.bottom() - size.y)), size);
    shield(ui, "piece-shield", rect);
    plate(ui, &t, rect);
    if let Some(line) = when {
        let words = line.job.text.clone();
        let at = Rect::from_min_size(rect.min, vec2(size.x, text + 4.0));
        let r = ui.interact(at, Id::unique("piece-when"), Sense::hover());
        r.widget_info(|| WidgetInfo::labeled(Role::Label, true, &words));
        widgets::paint_line(ui, rect.left() + 12.0, at.center().y + 1.0, line);
    }
    let row = rect.with_min_y(rect.top() + text).shrink(4.0);
    let mut out = None;
    ui.scope_builder(UiBuilder::new().id_salt("piece").max_rect(row), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (act, icon, name) in acts() {
                if widgets::tool(ui, &t, icon, name, shortcut(act), false).clicked() {
                    out = Some(act);
                }
            }
        });
    });
    out
}

/// Whether the keys belong to a field, a dialog or a menu.
pub(super) fn elsewhere(ui: &Ui) -> bool {
    ui.memory(|m| m.focused().is_some() || m.top_modal_layer().is_some()) || Popup::is_any_open(ui.ctx())
}

impl MapView {
    /// The keys for the selected drawing. They come before those that move through the story.
    pub(in crate::views::map) fn desk_keys(&mut self, ui: &Ui, cx: &mut Cx) {
        if !self.desk.on || self.desk.holds() || self.asking.is_some() || elsewhere(ui) {
            return;
        }
        let Some(picture) = self.desk.painted.as_ref().map(|p| p.picture) else { return };
        let map = cx.book.maps.iter().find(|m| Some(m.id) == self.shown);
        let Some((map, mut piece)) = map.and_then(|m| {
            let piece = m.pieces.iter().find(|p| Some(p.id) == self.desk.selected)?;
            Some((m.id, piece.clone()))
        }) else {
            return;
        };
        if ui.input_mut(|i| i.consume_shortcut(&COPY)) {
            return self.act(cx, map, piece, Act::Copy, picture);
        }
        let by = ui.input_mut(|i| {
            let mut by = Vec2::ZERO;
            // Without Shift comes last: it would take those with Shift, too.
            for (modifiers, far) in [(Modifiers::SHIFT, NUDGE[1]), (Modifiers::NONE, NUDGE[0])] {
                for (key, way) in [
                    (Key::ArrowLeft, Vec2::LEFT),
                    (Key::ArrowRight, Vec2::RIGHT),
                    (Key::ArrowUp, Vec2::UP),
                    (Key::ArrowDown, Vec2::DOWN),
                ] {
                    by += way * far * i.count_and_consume_key(modifiers, key) as f32;
                }
            }
            by
        });
        if by != Vec2::ZERO {
            if self.desk.nudged.replace(piece.id) != Some(piece.id) {
                cx.history.end_run();
            }
            piece.pos = share(picture, on_screen(picture, piece.pos) + by);
            change::nudge_piece(cx, map, piece);
        }
    }

    pub(super) fn act(&mut self, cx: &mut Cx, map: MapId, mut p: Piece, act: Act, picture: Rect) {
        let label = match act {
            Act::Name => return self.ask_name(&p),
            Act::Place => {
                let Some(art) = drawings::of(&p) else { return };
                let bounds = spot(picture, &p).bounds(&art);
                let at = share(picture, bounds.center_bottom() - vec2(0.0, bounds.height() * 0.12));
                if !p.name.trim().is_empty() {
                    return change::place_of_piece(cx, map, p.id, &p.name, at);
                }
                self.asking = Some(Asking::PieceName { id: p.id, name: String::new(), place: Some(at) });
                return;
            }
            Act::From | Act::Until => {
                let list = SceneList::new(cx);
                self.asking = Some(Asking::PieceScene { id: p.id, until: act == Act::Until, list });
                return;
            }
            Act::Always => {
                (p.from, p.until) = (None, None);
                change::TIME
            }
            Act::Delete => {
                self.desk.selected = None;
                return change::remove_piece(cx, map, p.id);
            }
            Act::Front | Act::Back => return change::restack(cx, map, p.id, act == Act::Front),
            Act::Copy => {
                p.pos = p.pos.map(|v| (v + 0.03).min(1.0));
                self.desk.selected = Some(change::add_piece(cx, map, p));
                return;
            }
            Act::Smaller | Act::Larger => {
                let by = if act == Act::Larger { 1.15 } else { 1.0 / 1.15 };
                p.size = (p.size * by).clamp(*SIZES.start(), *SIZES.end());
                crate::i18n::msg!("resize drawing")
            }
            Act::Turn => {
                p.turn = (p.turn - 15.0).rem_euclid(360.0);
                crate::i18n::msg!("turn drawing")
            }
            Act::Flip => {
                p.flip = !p.flip;
                crate::i18n::msg!("mirror drawing")
            }
        };
        change::change_piece(cx, map, label, p);
    }
    /// The menu where no drawing is.
    pub(super) fn empty_menu(&mut self, t: &Theme, look: &Look, r: &Response) {
        // Where it was opened, not where the mouse is now.
        let id = Id::unique("desk-menu-at");
        if let Some(p) = r.interact_pointer_pos().filter(|_| r.secondary_clicked()) {
            r.ctx.data_mut(|d| d.insert_temp(id, p));
        }
        Popup::context_menu(r).show(|ui| {
            ui.set_min_width(220.0);
            let label = tr("Write a name here…##on a map: of a sea, a region");
            if widgets::menu_item(ui, t, icons::TYPE, label, None).clicked()
                && let Some(p) = ui.data(|d| d.get_temp::<Pos2>(id))
            {
                self.ask_writing(look, p);
            }
        });
    }
    pub(super) fn ask_writing(&mut self, look: &Look, p: Pos2) {
        if look.picture.contains(p) {
            self.asking = Some(Asking::Writing { at: share(look.picture, p), name: String::new() });
        }
    }
    pub(in crate::views::map) fn write_on_the_map(
        &mut self,
        cx: &mut Cx,
        map: &StoryMap,
        at: Share,
        name: &str,
    ) {
        // With waves on the water, otherwise with a flourish.
        let drawing = if is_wet(map) { "label-1" } else { "label-4" };
        let Some(((kind, _), art)) = drawings::find(drawing).zip(drawings::art(drawing)) else { return };
        let piece = Piece::new(PieceId(0), drawing, at, drawings::first_width(kind, &art));
        self.desk.selected = Some(change::add_piece(cx, map.id, Piece { name: name.into(), ..piece }));
    }
    pub(super) fn ask_name(&mut self, p: &Piece) {
        self.asking = Some(Asking::PieceName { id: p.id, name: p.name.clone(), place: None });
    }
}
