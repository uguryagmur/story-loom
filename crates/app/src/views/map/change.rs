//! Everything on this screen that changes the book.

use super::camera::Share;
use crate::{
    cx::Cx,
    i18n::{msg, tr},
    images,
};
use loom_core::{AssetId, Book, MapId, Pin, PinTarget, SheetId, SheetKind, StoryMap};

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
pub fn add_map(cx: &mut Cx, name: &str, bytes: Vec<u8>) {
    let Some((bytes, mime)) = checked(cx, bytes) else { return };
    cx.nav.map = Some(cx.edit("add map", |b| {
        let image = b.add_asset(name, mime, bytes.into());
        let id = b.new_id();
        b.maps.push(StoryMap { id, name: name.into(), image, pins: vec![] });
        id
    }));
}
/// Gives a map another picture; its pins stay.
pub fn replace_picture(cx: &mut Cx, map: MapId, name: &str, bytes: Vec<u8>) {
    let Some((bytes, mime)) = checked(cx, bytes) else { return };
    cx.edit("replace picture", |b| {
        let new = b.add_asset(name, mime, bytes.into());
        if let Some(m) = map_mut(b, map) {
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
