//! The author's own map with scenes pinned to it, and the story moving across it.

mod ask;
mod camera;
mod canvas;
mod change;
pub mod chart;
mod desk;
pub mod drawings;
mod empty;
mod layout;
mod legend;
mod overlay;
mod parchment;
mod path;
mod pins;
mod sea;
mod side;
mod spots;
mod stage;
mod walk;

use crate::{
    cx::Cx,
    i18n::{tr, tr_in, within},
    icons, playback, widgets,
};
use ask::Asking;
use camera::Camera;
use eframe::egui::*;
use layout::Drawn;
use loom_core::{Book, MapId, NodeId, PinTarget, SheetId, Water, lang};
use stage::Stage;
use std::{
    collections::{BTreeSet, HashMap},
    rc::Rc,
    sync::Arc,
};

/// Below this width the panel on the left starts closed.
const NARROW: f32 = 880.0;

/// A file the author chose: its name, and what is in it or why it cannot be read.
pub type Picked = (String, Result<Vec<u8>, String>);

fn choose_file() -> Option<Picked> {
    let dialog = rfd::FileDialog::new().add_filter(tr("Pictures"), &["png", "jpg", "jpeg"]);
    let path = dialog.set_title(tr("Choose a picture for the map")).pick_file()?;
    Some((lang::stem(&path), std::fs::read(&path).map_err(|e| e.to_string())))
}

/// What the mouse is carrying to the map.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hand {
    /// Goes where the author clicks next.
    Click(PinTarget),
    /// Goes where she lets go. `grab` leads from the mouse to the middle of the pin.
    Drag { target: PinTarget, grab: Vec2, pinned: bool },
}

pub struct MapView {
    /// Asks for a picture; tests answer themselves.
    pub choose: fn() -> Option<Picked>,
    camera: Camera,
    /// Where one was on the maps of all projects shown before.
    kept: HashMap<(String, MapId), Camera>,
    /// Where the camera is softly moving to.
    goal: Option<Camera>,
    /// Longest side of the picture as a texture.
    detail: u32,
    stage: Stage,
    /// The picture that shows what a map could look like, once it was needed.
    example: Option<TextureHandle>,
    /// What was drawn last; it stays until something on it changes.
    layout: Option<Rc<Drawn>>,
    /// The map for which the stage was worked out.
    staged: Option<MapId>,
    shown: Option<MapId>,
    hand: Option<Hand>,
    asking: Option<Asking>,
    /// Whether the field of the question already has the cursor.
    started: bool,
    /// The journeys the author switched on, once she did.
    paths: Option<BTreeSet<Option<SheetId>>>,
    /// The panel on the left, open or closed by the author; before that the width decides.
    side: Option<bool>,
    query: String,
    /// The stop the camera looked for last.
    looked: Option<camera::Share>,
    /// Drawing on the map.
    desk: desk::Desk,
    /// The open book, to start afresh with another one.
    book: String,
}

impl Default for MapView {
    fn default() -> Self {
        Self {
            choose: choose_file,
            camera: Camera::default(),
            kept: HashMap::new(),
            goal: None,
            detail: 0,
            stage: Stage::default(),
            example: None,
            layout: None,
            staged: None,
            shown: None,
            hand: None,
            asking: None,
            started: false,
            paths: None,
            side: None,
            query: String::new(),
            looked: None,
            desk: Default::default(),
            book: String::new(),
        }
    }
}

fn scene_name(book: &Book, id: NodeId) -> &str {
    let title = book.get(id).map_or("", |n| &n.title);
    if title.is_empty() { tr("Untitled scene") } else { title }
}
fn sheet_name(book: &Book, id: SheetId) -> &str {
    let name = book.sheets.get(&id).map_or("", |s| &s.name);
    if name.is_empty() { tr("Without a name") } else { name }
}
fn target_name(book: &Book, target: PinTarget) -> &str {
    match target {
        PinTarget::Scene(id) => scene_name(book, id),
        PinTarget::Place(id) => sheet_name(book, id),
    }
}

impl MapView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.book != cx.book.uid {
            self.leave_map();
            let (kept, book) = (std::mem::take(&mut self.kept), cx.book.uid.clone());
            *self = Self { choose: self.choose, side: self.side, book, kept, ..Self::default() };
        }
        self.dropped(ui, cx);
        self.desk_keys(ui, cx);
        let maps = &cx.book.maps;
        let Some(map) = maps.iter().find(|m| Some(m.id) == cx.nav.map).or(maps.first()).cloned() else {
            cx.nav.map = None;
            return self.empty(ui, cx);
        };
        cx.nav.map = Some(map.id);
        if self.shown != Some(map.id) {
            self.leave_map();
            self.shown = Some(map.id);
            let camera = self.kept.get(&(self.book.clone(), map.id)).copied().unwrap_or_default();
            (self.camera, self.goal, self.detail) = (camera, None, 0);
            (self.hand, self.asking, self.looked) = (None, None, None);
            self.desk.let_go();
        }

        let t = cx.theme;
        let mut side = self.side.unwrap_or(ui.available_width() >= NARROW);
        let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(8, 6));
        Panel::top("map-tools").resizable(false).frame(bar).show(ui, |ui| {
            if self.tools(ui, cx, &map, side) {
                side = !side;
                self.side = Some(side);
            }
        });
        let bar = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(14, 8));
        let moment = Panel::bottom("map-playback")
            .resizable(false)
            .frame(bar)
            .show(ui, |ui| playback::bar(ui, cx))
            .inner;
        // The map may have changed above; what is new shows in the next frame.
        if cx.nav.map != Some(map.id) || !cx.book.maps.contains(&map) {
            ui.ctx().request_repaint();
        }
        // The line is made anew after every change.
        if self.staged != Some(map.id) || !Arc::ptr_eq(&self.stage.line, &moment.line) {
            self.stage = Stage::new(cx.book, &map, &moment.line);
            (self.staged, self.layout) = (Some(map.id), None);
        }
        let width = legend::width(ui, &t).max(232.0);
        widgets::side(&t, Panel::left("map-side"), width).show_collapsible(ui, &mut side, |ui| {
            if self.desk.on {
                return self.collection(ui, cx);
            }
            self.legend(ui, cx);
            self.side_list(ui, cx);
        });
        CentralPanel::no_frame()
            .frame(Frame::new().fill(t.bg))
            .show(ui, |ui| self.canvas(ui, cx, &map, &moment));
        self.ask(ui, cx, &map);
    }

    /// Remembers what one saw of the map for the next time.
    fn leave_map(&mut self) {
        if let Some(map) = self.shown.take() {
            self.kept.insert((self.book.clone(), map), self.goal.unwrap_or(self.camera));
        }
    }

    /// An empty sheet, ready to draw on.
    fn draw_new(&mut self, cx: &mut Cx, sea: bool) {
        add_parchment(cx, if sea { Water::Everywhere } else { Water::AroundLand });
        (self.desk.on, self.side) = (true, Some(true));
    }

    // --- pictures --------------------------------------------------------------------------

    fn pick(&self, cx: &mut Cx) -> Option<(String, Vec<u8>)> {
        let (name, bytes) = (self.choose)()?;
        read(cx, name, bytes)
    }
    fn add_from_file(&self, cx: &mut Cx) {
        if let Some((name, bytes)) = self.pick(cx) {
            change::add_map(cx, &name, bytes, Water::None);
        }
    }
    /// Pictures dropped on the window become maps.
    fn dropped(&self, ui: &Ui, cx: &mut Cx) {
        for file in ui.input(|i| i.raw.dropped_files.clone()) {
            if let Some((name, bytes)) = read(cx, lang::stem(file.path()), file.bytes()) {
                change::add_map(cx, &name, bytes, Water::None);
            }
        }
    }

    // --- the bar at the top ----------------------------------------------------------------

    /// Returns whether the panel on the left is to be opened or closed.
    fn tools(&mut self, ui: &mut Ui, cx: &mut Cx, map: &loom_core::StoryMap, side: bool) -> bool {
        let t = cx.theme;
        let mut toggled = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let name = tr("Pins and journeys");
            toggled = widgets::icon_button(ui, &t, icons::PANEL_LEFT, name, side).clicked();
            let maps: Vec<_> = cx.book.maps.iter().map(|m| (m.id, m.name.clone())).collect();
            let named =
                |name: &str| if name.is_empty() { tr("Untitled map").into() } else { name.to_owned() };
            let r = widgets::dropdown(ui, &t, icons::MAP, tr("Maps"), &named(&map.name), 220.0);
            widgets::menu(&r, 240.0, |ui| {
                for (id, name) in &maps {
                    if widgets::menu_choice(ui, &t, icons::MAP, &named(name), *id == map.id).clicked() {
                        cx.nav.map = Some(*id);
                    }
                }
                widgets::menu_line(ui, &t);
                self.add_items(ui, cx);
            });
            let r = widgets::icon_button(ui, &t, icons::ELLIPSIS, tr("Change this map"), false);
            widgets::menu(&r, 220.0, |ui| {
                if widgets::menu_item(ui, &t, icons::PENCIL, tr("Rename map…"), None).clicked() {
                    self.asking = Some(Asking::MapName(map.name.clone()));
                }
                if widgets::menu_item(ui, &t, icons::IMAGE, tr("Replace the picture…"), None).clicked()
                    && let Some((name, bytes)) = self.pick(cx)
                {
                    change::replace_picture(cx, map.id, &name, bytes);
                }
                let wet = sea::is_wet(map);
                if widgets::menu_choice(ui, &t, icons::WAVES, tr("Water around the land"), wet).clicked() {
                    change::set_water(cx, map.id, if wet { Water::None } else { Water::Everywhere });
                }
                widgets::menu_line(ui, &t);
                if widgets::menu_danger(ui, &t, icons::TRASH_2, tr("Delete map…")).clicked() {
                    self.asking = Some(Asking::DeleteMap);
                }
            });
            ui.add_space(6.0);
            let ways =
                [(false, icons::MAP_PIN, tr("Pins##on a map")), (true, icons::PENCIL, tr("Draw##on a map"))];
            if widgets::segmented(ui, &t, &mut self.desk.on, &ways) {
                self.hand = None;
                self.desk.let_go();
                // The drawings are in the panel.
                self.side = if self.desk.on { Some(true) } else { self.side };
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let name = tr("Add a map");
                let words = widgets::line(ui, widgets::text(name, 13.0, 600.0, t.text), f32::INFINITY);
                let r = if words.size().x + 48.0 < ui.available_width() {
                    widgets::quiet(ui, &t, icons::PLUS, name)
                } else {
                    widgets::icon_button(ui, &t, icons::PLUS, name, false)
                };
                widgets::menu(&r, 240.0, |ui| self.add_items(ui, cx));
            });
        });
        toggled
    }
    fn add_items(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        if widgets::menu_item(ui, &t, icons::PENCIL, tr("Draw a map"), None).clicked() {
            self.draw_new(cx, false);
        }
        if widgets::menu_item(ui, &t, icons::WAVES, tr("Draw on an open sea"), None).clicked() {
            self.draw_new(cx, true);
        }
        if widgets::menu_item(ui, &t, icons::IMAGE_PLUS, tr("Add a picture…"), None).clicked() {
            self.add_from_file(cx);
        }
        if widgets::menu_item(ui, &t, icons::SCROLL, tr("Start with a blank parchment"), None).clicked() {
            add_parchment(cx, Water::AroundLand);
        }
    }
}

fn read(cx: &mut Cx, name: String, bytes: Result<Vec<u8>, String>) -> Option<(String, Vec<u8>)> {
    match bytes {
        Ok(bytes) => Some((name, bytes)),
        Err(e) => {
            cx.say(tr!("The picture could not be read: {error}", error = e));
            None
        }
    }
}

fn add_parchment(cx: &mut Cx, water: Water) {
    // It is written into the book.
    let language = cx.book.language;
    let mut name = tr_in(language, "My map").to_owned();
    let mut n = 1;
    while cx.book.maps.iter().any(|m| m.name == name) {
        n += 1;
        name = within(language, || tr!("My map {n}", n = n));
    }
    change::add_map(cx, &name, parchment::png(), water);
}
