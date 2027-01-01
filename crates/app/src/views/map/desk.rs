//! Drawing a map: the collection on the left, and what one can do with a drawing on the map.

use super::{
    MapView,
    camera::{on_screen, share},
    canvas::Look,
    change,
    drawings::{self, Art, Kind, Spot},
    overlay::{plate, shield},
};
use crate::{
    cx::Cx,
    i18n::tr,
    icons, mirror,
    theme::{Theme, ThemeKind, mix},
    widgets,
};
use eframe::egui::*;
use loom_core::{MapId, Piece, PieceId, StoryMap, find::Words};
use std::{rc::Rc, sync::Arc};

/// How small and how large a drawing can be, as a part of the width of the map.
const SIZES: std::ops::RangeInclusive<f32> = 0.01..=1.6;
/// Drawings beside each other in the collection.
const ACROSS: usize = 3;
/// How near to a handle the mouse takes hold of it.
const NEAR: f32 = 10.0;

/// A drawing on its way from the collection to the map.
#[derive(Clone, Debug, PartialEq)]
struct Held {
    drawing: String,
    /// Goes where she lets go, not where she clicks next.
    dragged: bool,
}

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
}

#[derive(Default)]
pub struct Desk {
    pub on: bool,
    query: String,
    held: Option<Held>,
    selected: Option<PieceId>,
    grab: Option<Grab>,
    painted: Option<Painted>,
}

/// All drawings as they were painted last, and what that depends on.
struct Painted {
    pieces: Vec<Piece>,
    picture: Rect,
    clip: Rect,
    night: Option<Color32>,
    pixels: f32,
    mesh: Arc<Mesh>,
}

/// What the buttons below a drawing and its menu do.
#[derive(Clone, Copy, PartialEq)]
enum Act {
    Smaller,
    Larger,
    Turn,
    Flip,
    Front,
    Back,
    Copy,
    Delete,
}

fn acts() -> [(Act, &'static str, &'static str); 8] {
    [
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
    /// Whether the mouse moves a drawing and not the map.
    pub fn holds(&self) -> bool {
        self.grab.is_some()
    }
    pub fn hint(&self, empty: bool) -> Option<&'static str> {
        match &self.held {
            Some(Held { dragged: false, .. }) => {
                Some(tr("Click the map to put it there, with Shift several times. Escape cancels."))
            }
            None if empty => Some(tr("Drag a drawing from the left onto the map.")),
            _ => None,
        }
    }
    /// The drawings as they are now, also while one is being moved.
    fn now<'a>(&'a self, piece: &'a Piece) -> &'a Piece {
        self.grab.as_ref().map(|g| &g.now).filter(|p| p.id == piece.id).unwrap_or(piece)
    }
}

impl MapView {
    pub(super) fn map_has_drawings(&self, cx: &Cx) -> bool {
        cx.book.maps.iter().any(|m| Some(m.id) == self.shown && !m.pieces.is_empty())
    }

    // --- the collection ----------------------------------------------------------------

    pub(super) fn collection(&mut self, ui: &mut Ui, cx: &Cx) {
        let t = cx.theme;
        ui.add_space(2.0);
        ui.label(widgets::title(tr("Drawings"), 16.0, t.text));
        let hint = tr("Drag one onto the map, or click it and then the map.");
        ui.label(widgets::text(hint, 12.5, 400.0, t.muted));
        widgets::search(ui, &t, tr("Search drawings"), tr("Search##verb"), &mut self.desk.query);
        let wanted = Words::new(&self.desk.query, crate::i18n::language());
        let kinds: Vec<_> = drawings::ALL.iter().filter(|k| wanted.are_in(tr(k.title))).collect();
        if kinds.is_empty() {
            ui.add_space(12.0);
            let text = widgets::text(tr("Nothing here has that name."), 13.0, 400.0, t.muted);
            ui.vertical_centered(|ui| ui.label(text));
        }
        ScrollArea::vertical().id_salt("drawings").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            let side = (ui.available_width() - 6.0 * (ACROSS as f32 - 1.0)) / ACROSS as f32;
            for kind in kinds {
                ui.add_space(4.0);
                ui.label(widgets::text(tr(kind.title), 11.5, 600.0, t.muted));
                for row in (0..kind.count).step_by(ACROSS) {
                    ui.horizontal(|ui| {
                        for n in row..(row + ACROSS).min(kind.count) {
                            self.sample(ui, &t, kind, n, side);
                        }
                    });
                }
            }
        });
    }

    fn sample(&mut self, ui: &mut Ui, t: &Theme, kind: &Kind, n: usize, side: f32) {
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(side), Sense::CLICK | Sense::DRAG);
        let name = drawings::name(kind, n);
        let on = self.desk.held.as_ref().is_some_and(|h| h.drawing == name);
        r.widget_info(|| WidgetInfo::selected(Role::Button, true, on, spoken(kind, n)));
        if !ui.is_rect_visible(rect) {
            return;
        }
        let paper = Theme::of(ThemeKind::Parchment);
        let night = t.dark().then_some(t.bg);
        let page = night.map_or(paper.page, |bg| mix(paper.page, bg, 0.16));
        ui.painter().rect_filled(rect, 8, page);
        if let Some(art) = drawings::art(&name) {
            let room = side - 10.0;
            let spot =
                Spot { at: rect.center(), width: room.min(room / art.high), turn: 0.0, flip: mirror::on() };
            drawings::paint(&ui.painter().with_clip_rect(rect.intersect(ui.clip_rect())), &art, &spot, night);
        }
        let line = if on || r.has_focus() {
            Stroke::new(2.0, t.accent)
        } else if r.hovered() {
            Stroke::new(1.5, t.muted)
        } else {
            Stroke::new(1.0, t.line)
        };
        ui.painter().rect_stroke(rect, 8, line, StrokeKind::Inside);
        if r.clicked() {
            self.desk.held = (!on).then(|| Held { drawing: name.clone(), dragged: false });
        }
        if r.drag_started_by(PointerButton::Primary) {
            self.desk.held = Some(Held { drawing: name, dragged: true });
        }
        r.on_hover_cursor(CursorIcon::Grab);
    }

    // --- on the map --------------------------------------------------------------------

    /// The highest drawing at a point.
    fn piece_at(&self, map: &StoryMap, picture: Rect, p: Pos2) -> Option<PieceId> {
        let hit = |piece: &&Piece| {
            let Some(art) = drawings::art(&piece.drawing) else { return false };
            let spot = spot(picture, piece);
            art.hit(spot.to_art(p), 5.0 / spot.width)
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
        let (press, mouse) = ui.input(|i| (i.pointer.press_origin(), i.pointer.latest_pos()));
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
                self.desk.selected = Some(piece.id);
                self.desk.grab = Some(Grab { how, from: at, start: piece.clone(), now: piece.clone() });
            }
        }
        let Some(grab) = &mut self.desk.grab else { return };
        if let Some(mouse) = mouse {
            pull(grab, picture, mouse);
        }
        ui.ctx().set_cursor_icon(if grab.how == How::Size {
            CursorIcon::ResizeNwSe
        } else {
            CursorIcon::Grabbing
        });
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            self.desk.grab = None;
        } else if !ui.input(|i| i.pointer.primary_down()) {
            let label = match grab.how {
                How::Move => crate::i18n::msg!("move drawing"),
                How::Size => crate::i18n::msg!("resize drawing"),
                How::Turn => crate::i18n::msg!("turn drawing"),
            };
            let (start, now) = (grab.start.clone(), grab.now.clone());
            self.desk.grab = None;
            if start != now {
                change::change_piece(cx, map.id, label, now);
            }
            ui.ctx().request_repaint();
        }
    }

    fn handle(&self, piece: &Piece, picture: Rect, p: Pos2) -> Option<How> {
        let art = drawings::art(&piece.drawing)?;
        let spot = spot(picture, piece);
        if knob(&spot, &art).distance(p) < NEAR {
            return Some(How::Turn);
        }
        corners(&spot, &art).iter().any(|c| c.distance(p) < NEAR).then_some(How::Size)
    }

    /// The drawings themselves, below the pins.
    pub(super) fn drawings(&mut self, ui: &Ui, cx: &Cx, map: &StoryMap, look: &Look) {
        // What was let go in this frame is in the book already.
        let map = cx.book.maps.iter().find(|m| m.id == map.id).unwrap_or(map);
        let painter = ui.painter().with_clip_rect(look.picture.intersect(ui.clip_rect()));
        let night = cx.theme.dark().then_some(cx.theme.bg);
        let old = self.desk.painted.take();
        let pieces = || map.pieces.iter().map(|p| self.desk.now(p));
        for piece in pieces().filter(|_| self.desk.on) {
            let Some((kind, n)) = drawings::find(&piece.drawing) else { continue };
            let Some(art) = drawings::art(&piece.drawing) else { continue };
            let place = spot(look.picture, piece).bounds(&art).intersect(look.view);
            let r = ui.interact(place, Id::unique(("map-piece", piece.id)), Sense::hover());
            let on = self.desk.selected == Some(piece.id);
            r.widget_info(|| WidgetInfo::selected(Role::Image, true, on, spoken(kind, n)));
        }
        let (picture, clip, pixels) = (look.picture, painter.clip_rect(), ui.ctx().pixels_per_point());
        let same = |old: &Painted| {
            (old.picture, old.clip, old.night, old.pixels) == (picture, clip, night, pixels)
                && old.pieces.iter().eq(pieces())
        };
        let mesh = match old {
            Some(old) if same(&old) => old.mesh,
            old => {
                // Into the memory of the last one: getting new takes longer than the work itself.
                let mut all = old.and_then(|old| Arc::into_inner(old.mesh)).unwrap_or_default();
                all.clear();
                for piece in pieces() {
                    let Some(art) = drawings::art(&piece.drawing) else { continue };
                    drawings::add(&mut all, &painter, &art, &spot(picture, piece), night);
                }
                Arc::new(all)
            }
        };
        painter.add(mesh.clone());
        let pieces = pieces().cloned().collect();
        self.desk.painted = Some(Painted { pieces, picture, clip, night, pixels, mesh });
    }

    /// The frame around the selected drawing, its buttons, and what comes from the collection.
    pub(super) fn desk_tools(&mut self, ui: &mut Ui, cx: &mut Cx, map: &StoryMap, look: &Look, r: &Response) {
        self.put_down(ui, cx, map, look, r);
        let clicked = r.interact_pointer_pos().filter(|_| r.clicked() || r.secondary_clicked());
        if let Some(p) = clicked.filter(|_| self.desk.held.is_none()) {
            self.desk.selected = self.piece_at(map, look.picture, p);
        }
        let chosen = self
            .desk
            .selected
            .and_then(|id| cx.book.maps.iter().flat_map(|m| &m.pieces).find(|p| p.id == id));
        let Some(piece) = chosen.map(|p| self.desk.now(p).clone()) else { return };
        let mut act = None;
        if ui.memory(|m| m.focused().is_none()) {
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
        Popup::context_menu(r).show(|ui| {
            ui.set_min_width(190.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            for (what, icon, name) in acts() {
                let row = match what {
                    Act::Delete => widgets::menu_danger(ui, &cx.theme, icon, name),
                    _ => widgets::menu_item(ui, &cx.theme, icon, name, None),
                };
                if row.clicked() {
                    act = Some(what);
                }
            }
        });
        let Some(art) = drawings::art(&piece.drawing) else { return };
        let spot = spot(look.picture, &piece);
        frame(ui, &spot, &art);
        if !self.desk.holds() {
            act = buttons(ui, cx, look, &spot, &art).or(act);
        }
        if let Some(act) = act {
            self.act(cx, map.id, piece, act);
            ui.ctx().request_repaint();
        }
    }

    fn act(&mut self, cx: &mut Cx, map: MapId, mut p: Piece, act: Act) {
        let label = match act {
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

    /// Follows the mouse with a drawing from the collection, until it has its place.
    fn put_down(&mut self, ui: &Ui, cx: &mut Cx, map: &StoryMap, look: &Look, r: &Response) {
        let Some(held) = self.desk.held.clone() else { return };
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.desk.held = None;
            return;
        }
        let Some((kind, _)) = drawings::find(&held.drawing) else { return };
        let Some(art) = drawings::art(&held.drawing) else { return };
        let (mouse, down, shift) =
            ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down(), i.modifiers.shift));
        let piece = |p: Pos2| Piece {
            id: PieceId(0),
            drawing: held.drawing.clone(),
            pos: share(look.picture, p),
            size: drawings::first_width(kind, &art),
            turn: 0.0,
            flip: false,
        };
        let here = mouse.filter(|p| look.picture.intersect(look.view).contains(*p));
        let put = if held.dragged { !down } else { r.clicked() };
        if put {
            if let Some(p) = here {
                self.desk.selected = Some(change::add_piece(cx, map.id, piece(p)));
            }
            if held.dragged || !shift {
                self.desk.held = None;
            }
            ui.ctx().request_repaint();
        } else if let Some(p) = mouse.filter(|_| held.dragged || r.contains_pointer()) {
            // Above the panel, too, on its way from there.
            let layer = LayerId::new(Order::Tooltip, Id::unique("drawing in hand"));
            let mut above = Spot { at: p, ..spot(look.picture, &piece(p)) };
            above.width = above.width.min(look.view.width());
            drawings::paint(&ui.ctx().layer_painter(layer), &art, &above, None);
            ui.ctx().set_cursor_icon(if here.is_some() { CursorIcon::Grabbing } else { CursorIcon::NoDrop });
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

fn frame(ui: &Ui, spot: &Spot, art: &Art) {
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

fn buttons(ui: &mut Ui, cx: &Cx, look: &Look, spot: &Spot, art: &Rc<Art>) -> Option<Act> {
    let t = cx.theme;
    let bounds = spot.bounds(art);
    let size = vec2(acts().len() as f32 * 30.0 + 8.0, 38.0);
    let room = look.view.shrink(8.0);
    // Below the drawing, or above it where there is no room, but always in sight.
    let below = bounds.bottom() + 14.0;
    let y = if below + size.y < room.bottom() { below } else { bounds.top() - 44.0 - size.y };
    let x = (bounds.center().x - size.x / 2.0).min(room.right() - size.x).max(room.left());
    let rect = Rect::from_min_size(pos2(x, y.clamp(room.top(), room.bottom() - size.y)), size);
    shield(ui, "piece-shield", rect);
    plate(ui, &t, rect);
    let mut out = None;
    ui.scope_builder(UiBuilder::new().id_salt("piece").max_rect(rect.shrink(4.0)), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (act, icon, name) in acts() {
                if widgets::icon_button(ui, &t, icon, name, false).clicked() {
                    out = Some(act);
                }
            }
        });
    });
    out
}
