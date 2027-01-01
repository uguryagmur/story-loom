//! What comes from the collection: a drawing that gets its place, or a way that is drawn by hand.

use super::spot;
use crate::{
    cx::Cx,
    views::map::{
        MapView,
        camera::{Share, on_screen, share},
        canvas::Look,
        change,
        drawings::{self, Spot, ways},
    },
};
use eframe::egui::*;
use loom_core::{Piece, PieceId, StoryMap};

/// Nearer than this a point is the same one, and a pull is a click.
const SAME: f32 = 6.0;

/// A drawing on its way from the collection to the map.
#[derive(Clone, Debug)]
pub struct Held {
    pub drawing: String,
    /// Goes where she lets go, not where she clicks next.
    pub dragged: bool,
    /// The points of a way so far.
    way: Vec<Share>,
    /// Where the pressed mouse has been since.
    stroke: Vec<Share>,
}
impl Held {
    pub fn new(drawing: String, dragged: bool) -> Self {
        Self { drawing, dragged, way: vec![], stroke: vec![] }
    }
    /// Whether the map is the paper on which a line is drawn now.
    pub fn is_pen(&self) -> bool {
        !self.dragged && drawings::find(&self.drawing).is_some_and(|(kind, _)| kind.is_way())
    }
}

/// The keys are for the drawing from now on, and no longer for the search.
pub(super) fn to_the_map(ui: &Ui) {
    ui.memory_mut(|m| m.focused().into_iter().for_each(|id| m.surrender_focus(id)));
}

impl MapView {
    /// Follows the mouse with what is in the hand, until it has its place.
    pub(super) fn put_down(&mut self, ui: &Ui, cx: &mut Cx, map: &StoryMap, look: &Look, r: &Response) {
        let Some(held) = self.desk.held.clone() else { return };
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            // One step back: the line first, then the pen.
            self.desk.held = (!held.way.is_empty() || !held.stroke.is_empty())
                .then(|| Held::new(held.drawing, held.dragged));
            return ui.ctx().request_repaint();
        }
        let Some((kind, n)) = drawings::find(&held.drawing) else { return };
        if held.is_pen() {
            return self.draw_way(ui, cx, map, look, r, n);
        }
        let Some(art) = drawings::art(&held.drawing) else { return };
        let (mouse, down, shift) =
            ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down(), i.modifiers.shift));
        let piece = |p: Pos2| {
            let way = if kind.is_way() { ways::wave(n) } else { vec![] };
            let size = drawings::first_width(kind, &art);
            Piece { way, ..Piece::new(PieceId(0), &held.drawing, share(look.picture, p), size) }
        };
        let here = mouse.filter(|p| look.picture.intersect(look.view).contains(*p));
        let put = if held.dragged { !down } else { r.clicked() };
        if put {
            self.desk.held = self.desk.held.take().filter(|_| !held.dragged && shift);
            if let Some(p) = here {
                self.put(ui, cx, map, piece(p));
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

    fn put(&mut self, ui: &Ui, cx: &mut Cx, map: &StoryMap, piece: Piece) {
        to_the_map(ui);
        self.desk.used(&piece.drawing);
        let writes = drawings::find(&piece.drawing).is_some_and(|(kind, _)| kind.writing);
        let id = change::add_piece(cx, map.id, piece.clone());
        if writes && self.desk.held.is_none() {
            // A banner is there for what stands on it.
            self.ask_name(&Piece { id, ..piece });
        }
        // With more to put down, a frame and its buttons would be in the way.
        self.desk.selected = self.desk.held.is_none().then_some(id);
    }

    /// Press, pull and let go draws a way; so does click after click with a double-click or Enter
    /// at the end.
    fn draw_way(&mut self, ui: &Ui, cx: &mut Cx, map: &StoryMap, look: &Look, r: &Response, n: usize) {
        let Some(held) = &mut self.desk.held else { return };
        let screen = |s: &Share| on_screen(look.picture, *s);
        let (mouse, pressed, released, twice, shift) = ui.input(|i| {
            let p = &i.pointer;
            let twice = p.button_double_clicked(PointerButton::Primary);
            (p.latest_pos(), p.primary_pressed(), p.primary_released(), twice, i.modifiers.shift)
        });
        let over = r.contains_pointer();
        if over {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        }
        let mut done = false;
        if let Some(mouse) = mouse {
            let starts = pressed && over && look.picture.contains(mouse);
            let goes_on = held.stroke.last().is_some_and(|last| screen(last).distance(mouse) >= 2.0);
            if starts || goes_on {
                held.stroke.push(share(look.picture, mouse));
            }
        }
        if released && !held.stroke.is_empty() {
            let stroke: Vec<Pos2> = std::mem::take(&mut held.stroke).iter().map(screen).collect();
            let pulled = stroke.iter().any(|p| p.distance(stroke[0]) > SAME);
            done = (pulled && held.way.is_empty()) || twice;
            let new = if pulled { ways::simplified(&stroke) } else { vec![stroke[0]] };
            for p in new {
                if held.way.last().is_none_or(|last| pulled || screen(last).distance(p) > SAME) {
                    held.way.push(share(look.picture, p));
                }
            }
        }
        let free = ui.memory(|m| m.focused().is_none());
        done |= free && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));

        let high = look.picture.height() / look.picture.width();
        let piece = |spots: &[Share]| {
            let (pos, size, way) = ways::laid(spots, high);
            Piece { way, ..Piece::new(PieceId(0), &held.drawing, pos, size) }
        };
        if done && held.way.len() > 1 {
            let piece = piece(&held.way);
            self.desk.held = shift.then(|| Held::new(piece.drawing.clone(), false));
            self.put(ui, cx, map, piece);
            return ui.ctx().request_repaint();
        }
        let stroke: Vec<Pos2> = held.stroke.iter().map(screen).collect();
        let mut spots = held.way.clone();
        spots.extend(ways::simplified(&stroke).into_iter().map(|p| share(look.picture, p)));
        spots.extend(mouse.filter(|_| over && !spots.is_empty()).map(|p| share(look.picture, p)));
        if !spots.is_empty() {
            let piece = piece(&spots);
            let painter = ui.painter().with_clip_rect(look.picture.intersect(ui.clip_rect()));
            let art = ways::art(n, &piece.way, piece.size);
            drawings::paint_once(&painter, &art, &spot(look.picture, &piece));
        }
    }
}
