//! Everything on this screen that changes the book.

use super::{camera::Share, drawings};
use crate::{
    cx::Cx,
    i18n::{msg, tr},
    images,
};
use loom_core::{
    AssetId, Book, MapId, Piece, PieceId, Pin, PinTarget, Sheet, SheetId, SheetKind, StoryMap, Water, lang,
};
use std::sync::Arc;

fn map_mut(book: &mut Book, id: MapId) -> Option<&mut StoryMap> {
    book.maps.iter_mut().find(|m| m.id == id)
}

/// Checks a picture and says so if it cannot be used.
fn checked(cx: &mut Cx, bytes: Vec<u8>) -> Option<(Vec<u8>, &'static str)> {
    let ok = images::prepare(bytes);
    if ok.is_none() {
        cx.say(tr("Only PNG and JPEG pictures can be added, and this file is neither or damaged."));
    }
    ok
}
/// Adds a map with this picture and shows it.
pub fn add_map(cx: &mut Cx, name: &str, bytes: Vec<u8>, water: Water) {
    let Some((bytes, mime)) = checked(cx, bytes) else { return };
    cx.nav.map = Some(cx.edit("add map", |b| {
        let image = b.add_asset(name, mime, bytes.into());
        let id = b.new_id();
        b.maps.push(StoryMap { water, ..StoryMap::new(id, name, image) });
        id
    }));
}
/// Gives a map another picture; its pins stay.
pub fn replace_picture(cx: &mut Cx, map: MapId, name: &str, bytes: Vec<u8>) {
    let Some((bytes, mime)) = checked(cx, bytes) else { return };
    cx.edit("replace picture", |b| {
        let new = b.add_asset(name, mime, bytes.into());
        if let Some(m) = map_mut(b, map) {
            m.water = Water::None;
            let old = std::mem::replace(&mut m.image, new);
            drop_picture(b, old);
        }
    });
}
/// Pictures are big; those of maps are used nowhere else.
fn drop_picture(book: &mut Book, image: AssetId) {
    if book.maps.iter().all(|m| m.image != image) {
        book.assets.remove(&image);
    }
}
pub fn set_water(cx: &mut Cx, map: MapId, water: Water) {
    cx.edit("change the sea", |b| {
        if let Some(m) = map_mut(b, map) {
            m.water = water;
        }
    });
}
pub fn rename_map(cx: &mut Cx, map: MapId, name: &str) {
    cx.edit("rename map", |b| {
        if let Some(m) = map_mut(b, map) {
            m.name = name.into();
        }
    });
}
pub fn delete_map(cx: &mut Cx, map: MapId) {
    cx.edit("delete map", |b| {
        if let Some(i) = b.maps.iter().position(|m| m.id == map) {
            let gone = b.maps.remove(i);
            drop_picture(b, gone.image);
        }
    });
}

fn put(book: &mut Book, map: MapId, target: PinTarget, pos: Share) {
    let id = book.new_id();
    let Some(m) = map_mut(book, map) else { return };
    match m.pins.iter_mut().find(|p| p.target == target) {
        Some(p) => p.pos = pos,
        None => m.pins.push(Pin { id, target, pos }),
    }
}
/// Pins something or moves its pin.
pub fn pin(cx: &mut Cx, map: MapId, target: PinTarget, pos: Share) {
    let known = cx.book.maps.iter().any(|m| m.id == map && m.pins.iter().any(|p| p.target == target));
    cx.edit(if known { msg!("move pin") } else { msg!("add pin") }, |b| put(b, map, target, pos));
}
pub fn unpin(cx: &mut Cx, map: MapId, target: PinTarget) {
    cx.edit("remove pin", |b| {
        if let Some(m) = map_mut(b, map) {
            m.pins.retain(|p| p.target != target);
        }
    });
}
pub fn new_place(cx: &mut Cx, map: MapId, name: &str, pos: Share) {
    cx.edit("add place", |b| {
        let id = b.add_sheet(SheetKind::Place, name);
        put(b, map, PinTarget::Place(id), pos);
    });
}
pub fn rename_place(cx: &mut Cx, id: SheetId, name: &str) {
    cx.edit("rename place", |b| {
        if let Some(s) = b.sheet_mut(id) {
            s.name = name.into();
        }
    });
}

// --- drawings ------------------------------------------------------------------------------

/// Puts a drawing on the map, above everything that belongs below it: an island on the sea, a
/// mountain on the island.
pub fn add_piece(cx: &mut Cx, map: MapId, mut piece: Piece) -> PieceId {
    cx.edit("add drawing", |b| {
        let id = b.new_id();
        piece.id = id;
        let level = |p: &Piece| drawings::find(&p.drawing).map_or(0, |(kind, _)| kind.level);
        if let Some(m) = map_mut(b, map) {
            let at = m.pieces.iter().rposition(|p| level(p) <= level(&piece)).map_or(0, |i| i + 1);
            m.pieces.insert(at, piece);
        }
        id
    })
}
/// Whether it is like this already: then there is nothing to undo.
fn is_same(cx: &Cx, piece: &Piece) -> bool {
    cx.book.maps.iter().flat_map(|m| &m.pieces).any(|p| p == piece)
}
pub fn change_piece(cx: &mut Cx, map: MapId, label: &'static str, piece: Piece) {
    if is_same(cx, &piece) {
        return;
    }
    cx.edit(label, |b| {
        if let Some(p) = map_mut(b, map).and_then(|m| m.pieces.iter_mut().find(|p| p.id == piece.id)) {
            *p = piece;
        }
    });
}
/// The name of the step of undo for a change of its scenes.
pub const TIME: &str = msg!("change when a drawing is there");

/// One of many small moves, which are undone together.
pub fn nudge_piece(cx: &mut Cx, map: MapId, piece: Piece) {
    if is_same(cx, &piece) {
        return;
    }
    cx.edit_run(msg!("move drawing"), None, |b| {
        if let Some(p) = map_mut(b, map).and_then(|m| m.pieces.iter_mut().find(|p| p.id == piece.id)) {
            *p = piece;
        }
    });
}
/// Gives a drawing this name and pins the place that has it, which is made if there is none.
pub fn place_of_piece(cx: &mut Cx, map: MapId, id: PieceId, name: &str, pos: Share) {
    cx.edit("add place", |b| {
        if let Some(p) = map_mut(b, map).and_then(|m| m.pieces.iter_mut().find(|p| p.id == id)) {
            p.name = name.into();
        }
        let plain = |name: &str| lang::lower(b.language, name.trim());
        let wanted = plain(name);
        let same = |(_, s): &(&SheetId, &Arc<Sheet>)| s.kind == SheetKind::Place && plain(&s.name) == wanted;
        let place = b.sheets.iter().find(same).map(|(id, _)| *id);
        let place = place.unwrap_or_else(|| b.add_sheet(SheetKind::Place, name));
        put(b, map, PinTarget::Place(place), pos);
    });
}
pub fn remove_piece(cx: &mut Cx, map: MapId, id: PieceId) {
    cx.edit("delete drawing", |b| {
        if let Some(m) = map_mut(b, map) {
            m.pieces.retain(|p| p.id != id);
        }
    });
}
/// Above or below all others.
pub fn restack(cx: &mut Cx, map: MapId, id: PieceId, front: bool) {
    let pieces = cx.book.maps.iter().find(|m| m.id == map).map(|m| &m.pieces);
    let end = pieces.and_then(|all| if front { all.last() } else { all.first() });
    if end.is_some_and(|p| p.id == id) {
        return;
    }
    cx.edit("arrange drawings", |b| {
        let Some(m) = map_mut(b, map) else { return };
        let Some(i) = m.pieces.iter().position(|p| p.id == id) else { return };
        let piece = m.pieces.remove(i);
        m.pieces.insert(if front { m.pieces.len() } else { 0 }, piece);
    });
}
