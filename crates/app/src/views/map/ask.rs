//! The small questions of this screen: names, and whether to delete a map.

use super::{
    MapView,
    camera::{Share, on_screen},
    change, sheet_name,
};
use crate::{
    cx::Cx,
    i18n::{msg, tr},
    icons,
    scene_list::SceneList,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{Piece, PieceId, PinTarget, SheetId, SheetKind, StoryMap, find::Words, lang};

/// Places offered while a name is typed.
const OFFERED: usize = 6;

pub enum Asking {
    MapName(String),
    DeleteMap,
    NewPlace {
        at: Share,
        name: String,
    },
    PlaceName {
        id: SheetId,
        at: Share,
        name: String,
    },
    /// The name of a drawing. With `place` it becomes a place of the story there.
    PieceName {
        id: PieceId,
        name: String,
        place: Option<Share>,
    },
    /// A name written straight on the map, for a sea or a region.
    Writing {
        at: Share,
        name: String,
    },
    /// The scene with which a drawing appears, or `until` which it is there.
    PieceScene {
        id: PieceId,
        until: bool,
        list: SceneList,
    },
}

/// A field that is ready to type in, with everything selected, when it appears.
fn input(ui: &mut Ui, name: &str, value: &mut String, started: &mut bool) {
    let r = widgets::field(ui, name, name, value);
    if !std::mem::replace(started, true) {
        r.request_focus();
        let ends = [0, value.chars().count()].map(text::CCursor::new);
        let mut state = TextEdit::load_state(ui.ctx(), r.id).unwrap_or_default();
        state.cursor.set_char_range(Some(text::CCursorRange::two(ends[0], ends[1])));
        state.store(ui.ctx(), r.id);
    }
}

/// Asks for a name: what it is for, the field and the button. `None` if she closed it, otherwise the
/// answer once there is one.
fn name_dialog(
    ui: &Ui,
    t: &Theme,
    [head, field, action]: [&str; 3],
    name: &mut String,
    started: &mut bool,
) -> Option<Option<bool>> {
    widgets::dialog(ui.ctx(), "map-name", 380.0, |ui| {
        ui.label(widgets::title(head, 20.0, t.text));
        input(ui, field, name, started);
        ui.add_space(8.0);
        let enter = ui.input(|i| i.key_pressed(Key::Enter));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let yes = widgets::primary(ui, t, "", action).clicked() || enter;
            let no = widgets::secondary(ui, t, "", tr("Cancel")).clicked();
            (yes || no).then_some(yes)
        })
        .inner
    })
}

impl MapView {
    /// Questions in the middle of the window.
    pub(super) fn ask(&mut self, ui: &Ui, cx: &mut Cx, map: &StoryMap) {
        let t = cx.theme;
        if self.asking.is_none() {
            self.started = false;
        }
        let started = &mut self.started;
        match self.asking.take() {
            Some(Asking::MapName(mut name)) => {
                let words = [tr("Rename map"), tr("Name of the map"), tr("Rename")];
                match name_dialog(ui, &t, words, &mut name, started) {
                    Some(None) => self.asking = Some(Asking::MapName(name)),
                    Some(Some(true)) if name.trim() != map.name => {
                        change::rename_map(cx, map.id, name.trim());
                    }
                    _ => {}
                }
            }
            Some(Asking::PieceName { id, mut name, place }) => {
                let head = if place.is_some() {
                    tr("Make it a place of the story")
                } else {
                    tr("Name of the drawing")
                };
                let words = [head, tr("Name##of a drawing on a map, field"), tr("Done")];
                let done = name_dialog(ui, &t, words, &mut name, started);
                // It may have been put down in this frame.
                let now = cx.book.maps.iter().find(|m| m.id == map.id);
                let piece = now.and_then(|m| m.pieces.iter().find(|p| p.id == id)).cloned();
                let new = name.trim();
                match (done, place, piece) {
                    (_, _, None) | (Some(Some(false)) | None, ..) => {}
                    // A place cannot be without a name.
                    (Some(Some(true)), Some(at), _) if !new.is_empty() => {
                        change::place_of_piece(cx, map.id, id, new, at);
                    }
                    (Some(Some(true)), None, Some(piece)) => {
                        if new != piece.name {
                            let piece = Piece { name: new.into(), ..piece };
                            change::change_piece(cx, map.id, msg!("name drawing"), piece);
                        }
                    }
                    _ => self.asking = Some(Asking::PieceName { id, name, place }),
                }
            }
            Some(Asking::Writing { at, mut name }) => {
                let words = [tr("Write a name on the map"), tr("Name of a sea or a region"), tr("Done")];
                match name_dialog(ui, &t, words, &mut name, started) {
                    Some(Some(true)) if !name.trim().is_empty() => {
                        self.write_on_the_map(cx, map, at, name.trim());
                    }
                    Some(Some(false)) | None => {}
                    _ => self.asking = Some(Asking::Writing { at, name }),
                }
            }
            Some(Asking::PieceScene { id, until, mut list }) => {
                let Some(piece) = map.pieces.iter().find(|p| p.id == id) else { return };
                let now = if until { piece.until } else { piece.from };
                let done = widgets::dialog(ui.ctx(), "piece-scene", 420.0, |ui| {
                    let (head, open) = if until {
                        (
                            tr("With which scene does it vanish?##a drawing on a map"),
                            tr("It stays##a drawing on a map"),
                        )
                    } else {
                        (
                            tr("With which scene does it appear?##a drawing on a map"),
                            tr("It is there from the start##a drawing on a map"),
                        )
                    };
                    ui.label(widgets::title(head, 20.0, t.text));
                    ui.add_space(4.0);
                    list.ui(ui, cx, open, now)
                });
                match done {
                    Some(None) => self.asking = Some(Asking::PieceScene { id, until, list }),
                    Some(Some(scene)) if scene != now => {
                        let mut piece = piece.clone();
                        *(if until { &mut piece.until } else { &mut piece.from }) = scene;
                        change::change_piece(cx, map.id, change::TIME, piece);
                    }
                    _ => {}
                }
            }
            Some(Asking::DeleteMap) => {
                let body = tr("Its picture and pins go with it. Your scenes and places stay as they are.");
                let head = tr("Delete this map?");
                match widgets::confirm(ui.ctx(), &t, "delete-map", head, body, tr("Delete map")) {
                    None => self.asking = Some(Asking::DeleteMap),
                    Some(true) => change::delete_map(cx, map.id),
                    Some(false) => {}
                }
            }
            other => self.asking = other,
        }
    }

    /// Questions beside the spot of the map they are about.
    pub(super) fn popover(&mut self, ui: &Ui, cx: &mut Cx, map: &StoryMap, picture: Rect) {
        let at = match &self.asking {
            Some(Asking::NewPlace { at, .. } | Asking::PlaceName { at, .. }) => *at,
            _ => return,
        };
        let Some(mut asking) = self.asking.take() else { return };
        let started = &mut self.started;
        let mut open = true;
        let tip = on_screen(picture, at) + vec2(0.0, 14.0);
        let popup = Popup::new(Id::unique("map-ask"), ui.ctx().clone(), tip, ui.layer_id())
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .open_bool(&mut open)
            .width(250.0);
        let done = popup.show(|ui| {
            ui.set_width(250.0);
            ui.spacing_mut().item_spacing.y = 4.0;
            match &mut asking {
                Asking::NewPlace { name, .. } => new_place(ui, cx, map, name, at, started),
                Asking::PlaceName { id, name, .. } => {
                    input(ui, tr("Name of the place"), name, started);
                    let enter = ui.input(|i| i.key_pressed(Key::Enter));
                    if enter && !name.trim().is_empty() && name.trim() != sheet_name(cx.book, *id) {
                        change::rename_place(cx, *id, name.trim());
                    }
                    enter
                }
                _ => true,
            }
        });
        if open && !done.is_some_and(|d| d.inner) {
            self.asking = Some(asking);
        }
    }
}

/// Asks for the name of a new place or offers those there are. Returns whether it is done.
fn new_place(
    ui: &mut Ui,
    cx: &mut Cx,
    map: &StoryMap,
    name: &mut String,
    at: Share,
    started: &mut bool,
) -> bool {
    let t = cx.theme;
    input(ui, tr("Name of the place"), name, started);
    let language = cx.book.language;
    let wanted = lang::lower(language, name.trim());
    let words = Words::new(name, language);
    let pinned = |id: SheetId| map.pins.iter().any(|p| p.target == PinTarget::Place(id));
    let places = cx.book.sheets.iter().filter(|(_, s)| s.kind == SheetKind::Place);
    let mut found: Vec<(SheetId, String, bool)> = places
        .map(|(id, s)| (*id, lang::lower(language, &s.name) == wanted))
        .filter(|(id, same)| *same || !pinned(*id))
        .map(|(id, same)| (id, sheet_name(cx.book, id).to_owned(), same))
        .filter(|(_, n, _)| words.are_in(n))
        .collect();
    found.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| lang::compare(language, &a.1, &b.1)));
    let same = found.first().filter(|f| f.2 && !wanted.is_empty()).map(|f| f.0);
    let enter = ui.input(|i| i.key_pressed(Key::Enter));

    ui.spacing_mut().item_spacing.y = 1.0;
    let mut chosen = same.filter(|_| enter);
    let mut create = enter && same.is_none();
    if !wanted.is_empty() && same.is_none() {
        let label = tr!("Create “{name}”", name = name.trim());
        create |= widgets::menu_item(ui, &t, icons::PLUS, &label, None).clicked();
    }
    for (id, name, _) in found.iter().take(OFFERED) {
        let label = if pinned(*id) { tr!("Move here: “{name}”", name = name) } else { name.clone() };
        if widgets::menu_item(ui, &t, icons::MAP_PIN, &label, None).clicked() {
            chosen = Some(*id);
        }
    }
    if let Some(id) = chosen {
        change::pin(cx, map.id, PinTarget::Place(id), at);
        return true;
    }
    if create && !wanted.is_empty() {
        change::new_place(cx, map.id, name.trim(), at);
        return true;
    }
    false
}
