//! Drawing a map: the collection on the left, and what one can do with a drawing on the map.

mod acts;
mod collection;
mod hand;
mod names;
mod time;

use super::{
    MapView,
    camera::{on_screen, share},
    canvas::Look,
    change,
    drawings::{self, Art, Kind, Spot},
    layout::Ink,
};
use crate::{cx::Cx, i18n::tr, mirror};
use acts::Act;
use eframe::egui::*;
use hand::Held;
use loom_core::{Piece, PieceId, StoryMap};
use std::sync::Arc;
pub use time::Span;

/// How small and how large a drawing can be, as a part of the width of the map.
const SIZES: std::ops::RangeInclusive<f32> = 0.01..=1.6;
/// How near to a handle the mouse takes hold of it.
const NEAR: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    Move,
    Size,
    Turn,
}

/// A drawing that is being changed. The book gets it when she lets go.
#[derive(Clone, Debug)]
struct Grab {
    how: How,
    from: Pos2,
    start: Piece,
    now: Piece,
    /// With Alt held the drawing stays where it is, and a copy moves.
    copy: bool,
}

#[derive(Default)]
pub struct Desk {
    pub on: bool,
    query: String,
    held: Option<Held>,
    selected: Option<PieceId>,
    grab: Option<Grab>,
    painted: Option<Painted>,
    /// The drawing that the arrow keys moved last.
    nudged: Option<PieceId>,
    place: collection::Place,
}

/// All drawings as they were painted last, and what that depends on.
struct Painted {
    pieces: Vec<Piece>,
    /// How strongly each shows, and whether its name does.
    seen: Vec<(f32, bool)>,
    picture: Rect,
    clip: Rect,
    night: Option<Color32>,
    pixels: f32,
    /// Changes when the picture with all letters does.
    atlas: f32,
    mesh: Arc<Mesh>,
    names: Vec<Shape>,
}

/// "Mountains 3"
fn spoken(kind: &Kind, n: usize) -> String {
    format!("{} {}", tr(kind.title), n + 1)
}

/// Where a drawing is on the screen. In a mirrored window the picture will be turned round once more.
fn spot(picture: Rect, piece: &Piece) -> Spot {
    let on = mirror::on();
    Spot {
        at: on_screen(picture, piece.pos),
        width: (piece.size * picture.width()).max(1.0),
        turn: if on { -piece.turn } else { piece.turn },
        flip: piece.flip != on,
    }
}
/// The frame around a drawing. It has room for the handles, however small or flat the drawing is.
fn corners(spot: &Spot, art: &Art) -> [Pos2; 4] {
    let least = 15.0 / spot.width;
    let (x, y) = (least.max(0.5), least.max(art.high / 2.0));
    [pos2(-x, -y), pos2(x, -y), pos2(x, y), pos2(-x, y)].map(|p| spot.to_screen(p))
}
fn knob(spot: &Spot, art: &Art) -> Pos2 {
    let corners = corners(spot, art);
    let up = corners[0] + (corners[1] - corners[0]) / 2.0;
    up + (up - spot.at).normalized() * 24.0
}

impl Desk {
    pub fn let_go(&mut self) {
        (self.held, self.selected, self.grab) = (None, None, None);
    }
    /// Whether the mouse moves or draws something, and not the map.
    pub fn holds(&self) -> bool {
        self.grab.is_some() || self.held.as_ref().is_some_and(Held::is_pen)
    }
    pub fn hint(&self, empty: bool, sea: bool) -> Option<&'static str> {
        match &self.held {
            Some(held) if held.is_pen() => Some(tr(
                "Press and pull to draw a line, or click point after point and double-click at the end. Escape cancels.",
            )),
            Some(Held { dragged: false, .. }) => {
                Some(tr("Click the map to put it there, with Shift several times. Escape cancels."))
            }
            None if empty && !sea => Some(tr("Drag a drawing from the left onto the map.")),
            None if empty => Some(tr(
                "Drag a continent or an island from the left onto the map. The sea around it comes by itself.",
            )),
            _ => None,
        }
    }
    /// The drawings as they are now, also while one is being moved.
    fn now<'a>(&'a self, piece: &'a Piece) -> &'a Piece {
        self.grab.as_ref().filter(|g| !g.copy).map(|g| &g.now).filter(|p| p.id == piece.id).unwrap_or(piece)
    }
}

impl MapView {
    pub(super) fn map_has_drawings(&self, cx: &Cx) -> bool {
        cx.book.maps.iter().any(|m| Some(m.id) == self.shown && !m.pieces.is_empty())
    }

    /// The highest drawing at a point.
    fn piece_at(&self, map: &StoryMap, picture: Rect, p: Pos2) -> Option<PieceId> {
        let hit = |piece: &&Piece| {
            let spot = spot(picture, piece);
            drawings::hit(piece, spot.to_art(p), 5.0 / spot.width)
        };
        map.pieces.iter().rev().find(hit).map(|p| p.id)
    }

    /// Takes hold of what is under the mouse, before the map would move with it.
    pub(super) fn desk_press(&mut self, ui: &Ui, cx: &mut Cx, map: &StoryMap, picture: Rect, r: &Response) {
        if !self.desk.on {
            return;
        }
        // It may have gone with an undo.
        self.desk.selected = self.desk.selected.filter(|id| map.pieces.iter().any(|p| p.id == *id));
        let (press, mouse, alt) =
            ui.input(|i| (i.pointer.press_origin(), i.pointer.latest_pos(), i.modifiers.alt));
        if let Some(at) =
            press.filter(|_| r.drag_started_by(PointerButton::Primary) && self.desk.held.is_none())
        {
            let chosen = self.desk.selected.and_then(|id| map.pieces.iter().find(|p| p.id == id));
            let handle = chosen.and_then(|piece| Some((piece, self.handle(piece, picture, at)?)));
            let grabbed = handle.or_else(|| {
                let id = self.piece_at(map, picture, at)?;
                map.pieces.iter().find(|p| p.id == id).map(|p| (p, How::Move))
            });
            if let Some((piece, how)) = grabbed {
                hand::to_the_map(ui);
                self.desk.selected = Some(piece.id);
                self.desk.grab =
                    Some(Grab { how, from: at, start: piece.clone(), now: piece.clone(), copy: false });
            }
        }
        let Some(grab) = &mut self.desk.grab else { return };
        if let Some(mouse) = mouse {
            pull(grab, picture, mouse);
        }
        grab.copy = alt && grab.how == How::Move;
        ui.ctx().set_cursor_icon(if grab.copy {
            CursorIcon::Copy
        } else if grab.how == How::Size {
            CursorIcon::ResizeNwSe
        } else {
            CursorIcon::Grabbing
        });
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.desk.grab = None;
        } else if !ui.input(|i| i.pointer.primary_down()) {
            let label = match grab.how {
                How::Move => crate::i18n::msg!("move drawing"),
                How::Size => crate::i18n::msg!("resize drawing"),
                How::Turn => crate::i18n::msg!("turn drawing"),
            };
            let (start, now, copy) = (grab.start.clone(), grab.now.clone(), grab.copy);
            self.desk.grab = None;
            if start != now && copy {
                self.desk.used(&now.drawing);
                self.desk.selected = Some(change::add_piece(cx, map.id, now));
            } else if start != now {
                change::change_piece(cx, map.id, label, now);
            }
            ui.ctx().request_repaint();
        }
    }

    fn handle(&self, piece: &Piece, picture: Rect, p: Pos2) -> Option<How> {
        let art = drawings::of(piece)?;
        let spot = spot(picture, piece);
        if knob(&spot, &art).distance(p) < NEAR {
            return Some(How::Turn);
        }
        corners(&spot, &art).iter().any(|c| c.distance(p) < NEAR).then_some(How::Size)
    }

    /// The drawings themselves with their names, below the pins.
    pub(super) fn drawings(&mut self, ui: &Ui, cx: &Cx, map: &StoryMap, look: &Look) {
        // What was let go in this frame is in the book already.
        let map = cx.book.maps.iter().find(|m| m.id == map.id).unwrap_or(map);
        let painter = ui.painter().with_clip_rect(look.picture.intersect(ui.clip_rect()));
        let night = cx.theme.dark().then_some(cx.theme.bg);
        let old = self.desk.painted.take();
        let copy = self.desk.grab.as_ref().filter(|g| g.copy).map(|g| &g.now);
        let own = || map.pieces.iter().map(|p| self.desk.now(p));
        let pieces = || own().chain(copy);
        let seen: Vec<(f32, bool)> =
            pieces().map(|p| (self.presence(p, look), self.writes_name(p, look))).collect();
        for (piece, (strength, _)) in own().zip(&seen) {
            // Without a name it is only part of the picture, except for her who draws.
            if !self.desk.on && (piece.name.is_empty() || *strength == 0.0) {
                continue;
            }
            let Some((kind, n)) = drawings::find(&piece.drawing) else { continue };
            let Some(art) = drawings::of(piece) else { continue };
            let place = spot(look.picture, piece).bounds(&art).intersect(look.view);
            let r = ui.interact(place, Id::unique(("map-piece", piece.id)), Sense::hover());
            let on = self.desk.selected == Some(piece.id);
            r.widget_info(|| {
                let spoken = spoken(kind, n);
                let spoken = if piece.name.is_empty() { spoken } else { format!("{spoken}: {}", piece.name) };
                WidgetInfo::selected(Role::Image, true, on, spoken)
            });
        }
        let (picture, clip, pixels) = (look.picture, painter.clip_rect(), ui.ctx().pixels_per_point());
        let atlas = ui.ctx().fonts(|f| f.font_atlas_fill_ratio());
        let same = |old: &Painted| {
            (old.picture, old.clip, old.night, old.pixels) == (picture, clip, night, pixels)
                && (old.names.is_empty() || old.atlas == atlas)
                && old.seen == seen
                && old.pieces.iter().eq(pieces())
        };
        let painted = match old {
            Some(old) if same(&old) => old,
            old => {
                // Into the memory of the last one: getting new takes longer than the work itself.
                let mut all = old.and_then(|old| Arc::into_inner(old.mesh)).unwrap_or_default();
                all.clear();
                let mut names = Ink::default();
                for (piece, (strength, named)) in pieces().zip(&seen).filter(|(_, s)| s.0 > 0.0) {
                    let Some(art) = drawings::of(piece) else { continue };
                    drawings::add(&mut all, &painter, &art, &spot(picture, piece), night, *strength);
                    if *named {
                        names::write(&mut names, ui, look, piece, *strength);
                    }
                }
                let (mesh, names) = (Arc::new(all), names.letters);
                Painted {
                    pieces: pieces().cloned().collect(),
                    seen,
                    picture,
                    clip,
                    night,
                    pixels,
                    atlas,
                    mesh,
                    names,
                }
            }
        };
        painter.add(painted.mesh.clone());
        painter.extend(painted.names.iter().cloned());
        self.desk.painted = Some(painted);
    }

    /// The frame around the selected drawing, its buttons, and what comes from the collection.
    pub(super) fn desk_tools(&mut self, ui: &mut Ui, cx: &mut Cx, map: &StoryMap, look: &Look, r: &Response) {
        // A click that puts something down is for nothing else.
        let busy = self.desk.held.is_some();
        self.put_down(ui, cx, map, look, r);
        if let Some(p) = r.interact_pointer_pos().filter(|_| !busy) {
            if r.clicked() || r.secondary_clicked() {
                self.desk.selected = self.piece_at(map, look.picture, p);
            }
            if r.double_clicked() {
                match map.pieces.iter().find(|p| Some(p.id) == self.desk.selected) {
                    Some(piece) => self.ask_name(piece),
                    None => self.ask_writing(look, p),
                }
                ui.ctx().request_repaint();
            }
        }
        let chosen = self
            .desk
            .selected
            .and_then(|id| cx.book.maps.iter().flat_map(|m| &m.pieces).find(|p| p.id == id));
        let Some(piece) = chosen.map(|p| self.desk.now(p).clone()) else {
            return self.empty_menu(&cx.theme, look, r);
        };
        let mut act = None;
        if self.asking.is_none() && !acts::elsewhere(ui) {
            let (delete, escape) = ui.input_mut(|i| {
                let mut key = |k| i.consume_key(Modifiers::NONE, k);
                (key(Key::Delete) | key(Key::Backspace), key(Key::Escape))
            });
            if escape {
                self.desk.selected = None;
                return;
            }
            act = delete.then_some(Act::Delete);
        }
        if let Some(chosen) = Popup::context_menu(r).show(|ui| acts::menu(ui, &cx.theme, &piece)) {
            act = chosen.inner.or(act);
        }
        let Some(art) = drawings::of(&piece) else { return };
        let spot = spot(look.picture, &piece);
        acts::frame(ui, &spot, &art);
        if self.desk.grab.is_none() {
            let when = self.when(cx, &piece);
            act = acts::buttons(ui, cx, look, &spot, &art, when).or(act);
        }
        if let Some(act) = act {
            self.act(cx, map.id, piece, act, look.picture);
            ui.ctx().request_repaint();
        }
    }
}

fn pull(grab: &mut Grab, picture: Rect, mouse: Pos2) {
    let at = on_screen(picture, grab.start.pos);
    let (from, to) = (grab.from - at, mouse - at);
    grab.now = grab.start.clone();
    // A hand that trembles moves nothing.
    if (mouse - grab.from).length() < 2.0 {
        return;
    }
    match grab.how {
        How::Move => grab.now.pos = share(picture, mouse - from),
        How::Size => {
            let by = to.length() / from.length().max(1.0);
            grab.now.size = (grab.start.size * by).clamp(*SIZES.start(), *SIZES.end());
        }
        How::Turn => {
            let by = (to.angle() - from.angle()).to_degrees() * if mirror::on() { -1.0 } else { 1.0 };
            let turn = (grab.start.turn + by).rem_euclid(360.0);
            // Upright and lying are easy to find.
            let quarter = (turn / 90.0).round() * 90.0;
            grab.now.turn = if (turn - quarter).abs() < 4.0 { quarter.rem_euclid(360.0) } else { turn };
        }
    }
}
