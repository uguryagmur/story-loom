//! Pictures of sheets. They are decoded beside the screen, so that a list of photos scrolls
//! smoothly, and until then the coloured initial stands in.

use crate::{cx::Cx, i18n::tr, icons, images, theme::Theme, theme::serif, widgets};
use eframe::egui::*;
use loom_core::{Language, Sheet, SheetId, SheetKind, lang};
use std::{collections::HashMap, sync::Arc, thread::JoinHandle};

/// Frames a large picture stays in memory after it was last shown. Small ones stay.
const KEEP: u64 = 600;
const SMALL: u32 = 128;

/// The address of the bytes, not the id: ids are given again after an undo.
type Key = (usize, u32);

enum State {
    Loading,
    Ready(TextureHandle),
    Broken,
}
struct Picture {
    /// Holding the bytes keeps their address from being used for others.
    bytes: Arc<[u8]>,
    state: State,
    used: u64,
}

#[derive(Default)]
pub struct Pictures {
    all: HashMap<Key, Picture>,
    /// What is asked for last comes first: it is on screen.
    waiting: Vec<Key>,
    working: Vec<(Key, JoinHandle<Option<ColorImage>>)>,
}

impl Pictures {
    /// Takes in what is ready and starts on what is waiting. Once per frame.
    pub fn collect(&mut self, ctx: &Context) {
        let now = ctx.cumulative_frame_nr();
        let (ready, working) = std::mem::take(&mut self.working).into_iter().partition(|w| w.1.is_finished());
        self.working = working;
        for (key, thread) in ready {
            let Some(p) = self.all.get_mut(&key) else { continue };
            p.state = match thread.join().ok().flatten() {
                Some(image) => State::Ready(ctx.load_texture("sheet", image, TextureOptions::LINEAR)),
                None => State::Broken,
            };
        }
        self.all.retain(|key, p| key.1 <= SMALL || now - p.used < KEEP);
        while self.working.len() < 2
            && let Some(key) = self.waiting.pop()
        {
            if let Some(p) = self.all.get(&key) {
                let bytes = p.bytes.clone();
                self.working.push((key, std::thread::spawn(move || decode(&bytes, key.1))));
            }
        }
        if !self.working.is_empty() {
            ctx.request_repaint_after_secs(0.02);
        }
    }

    fn get(&mut self, ctx: &Context, bytes: &Arc<[u8]>, side: f32) -> &State {
        let side = (side as u32).next_power_of_two().clamp(SMALL, 2048);
        let key = (bytes.as_ptr() as usize, side);
        let picture = self.all.entry(key).or_insert_with(|| {
            self.waiting.push(key);
            ctx.request_repaint();
            Picture { bytes: bytes.clone(), state: State::Loading, used: 0 }
        });
        picture.used = ctx.cumulative_frame_nr();
        &picture.state
    }

    /// The picture of a sheet, filling `rect`, or its initial on its colour.
    /// Returns whether there is a picture that cannot be shown.
    pub fn paint(&mut self, ui: &Ui, cx: &Cx, sheet: &Sheet, rect: Rect, radius: f32) -> bool {
        if !ui.is_rect_visible(rect) {
            return false;
        }
        let (ctx, t) = (ui.ctx(), &cx.theme);
        let bytes = sheet.image.and_then(|id| cx.book.assets.get(&id)).map(|a| a.bytes.clone());
        let Some(bytes) = bytes else {
            initial(ui, t, cx.book.language, sheet, rect, radius);
            return sheet.image.is_some();
        };
        // Cropping needs some more pixels than the longer side of the frame.
        let side = if rect.width() < 60.0 { 0.0 } else { rect.size().max_elem() * 1.4 };
        let state = self.get(ctx, &bytes, side * ctx.pixels_per_point());
        let texture = if let State::Ready(t) = state { Some(t.clone()) } else { None };
        let broken = matches!(state, State::Broken);
        let id = Id::unique(("sheet-picture", bytes.as_ptr() as usize, rect.width() as u32));
        let how = ctx.animate_bool_with_time(id, texture.is_some(), 0.18);
        if how < 1.0 {
            initial(ui, t, cx.book.language, sheet, rect, radius);
        }
        if let Some(texture) = texture {
            let shape = epaint::RectShape::filled(rect, radius, Color32::WHITE.gamma_multiply(how));
            ui.painter().add(shape.with_texture(texture.id(), cover(texture.resolution_vec2(), rect.size())));
        }
        broken
    }
}

fn decode(bytes: &[u8], side: u32) -> Option<ColorImage> {
    let img = image::load_from_memory(bytes).ok()?;
    let img = if img.width().max(img.height()) > side { img.thumbnail(side, side) } else { img }.into_rgba8();
    Some(ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img))
}

/// The part of an image that fills a frame of another shape. Of tall images rather the upper
/// part: that is where faces are.
fn cover(image: Vec2, frame: Vec2) -> Rect {
    let scale = (frame.x / image.x).max(frame.y / image.y);
    let part = frame / (image * scale);
    Rect::from_min_size(pos2((1.0 - part.x) * 0.5, (1.0 - part.y) * 0.25), part)
}

fn initial(ui: &Ui, t: &Theme, language: Language, sheet: &Sheet, rect: Rect, radius: f32) {
    ui.painter().rect_filled(rect, radius, t.wash(sheet.color));
    let color = t.tint(sheet.color);
    // On a page "Add picture…" stands below it.
    let free = if rect.height() > 60.0 { rect.with_max_y(rect.bottom() - 28.0) } else { rect };
    let (size, middle) = (free.height().min(free.width()), free.center());
    match sheet.name.trim().chars().next() {
        Some(c) => {
            let c = lang::upper(language, &c.to_string());
            let font = FontId::new(size * 0.46, serif());
            ui.painter().text(middle, Align2::CENTER_CENTER, c, font, color);
        }
        None => {
            let font = FontId::proportional(size * 0.36);
            ui.painter().text(middle, Align2::CENTER_CENTER, icon(sheet.kind), font, color);
        }
    }
}

pub fn icon(kind: SheetKind) -> &'static str {
    match kind {
        SheetKind::Character => icons::USER,
        SheetKind::Place => icons::MAP_PIN,
        SheetKind::Note => icons::STICKY_NOTE,
    }
}

/// The large picture of a page: click to add or change it, or drop a file anywhere.
/// Words of one or more lines, each in the middle: they are painted from the middle on.
pub fn centred(ui: &Ui, text: RichText, width: f32) -> Arc<Galley> {
    let mut job = WidgetText::from(text)
        .into_layout_job(ui.style(), FontSelection::Default, Align::Center)
        .as_ref()
        .clone();
    job.halign = Align::Center;
    job.wrap = epaint::text::TextWrapping::wrap_at_width(width);
    ui.fonts_mut(|f| f.layout_job(job))
}

pub fn large(ui: &mut Ui, cx: &mut Cx, pictures: &mut Pictures, id: SheetId, size: Vec2) {
    let t = cx.theme;
    let Some(sheet) = cx.book.sheets.get(&id).cloned() else { return };
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    let broken = pictures.paint(ui, cx, &sheet, rect, 14.0);
    let has = sheet.image.is_some();
    let dropping = ui.input(|i| !i.raw.hovered_files.is_empty());
    let name = if has { tr("Change picture") } else { tr("Add picture…") };
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));

    let stroke =
        if dropping || r.has_focus() { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, t.line) };
    ui.painter().rect_stroke(rect, 14.0, stroke, StrokeKind::Inside);
    let words = match () {
        () if dropping => Some((icons::DOWNLOAD, tr("Drop it here"))),
        () if broken => Some((icons::TRIANGLE_ALERT, tr("Damaged picture"))),
        () if !has => Some((icons::IMAGE_PLUS, tr("Add picture…"))),
        () if r.hovered() || r.has_focus() => Some((icons::IMAGE, tr("Change##the picture"))),
        () => None,
    };
    if let Some((icon, words)) = words {
        let strong = dropping || r.hovered() || r.has_focus() || has;
        let color = if strong { t.text } else { t.muted };
        let line = widgets::text(format!("{icon}  {words}"), 12.0, 500.0, color);
        let line = centred(ui, line, rect.width() - 28.0);
        let size = line.size() + vec2(20.0, 10.0);
        let pill = Rect::from_center_size(rect.center_bottom() - vec2(0.0, 11.0 + size.y / 2.0), size);
        if strong {
            ui.painter().rect_filled(pill, 13.0, t.raised);
        }
        ui.painter().galley(pill.center_top() + vec2(0.0, 5.0), line, color);
    }

    let r = r.on_hover_cursor(CursorIcon::PointingHand);
    if has {
        widgets::menu(&r, 180.0, |ui| {
            if widgets::menu_item(ui, &t, icons::IMAGE, tr("Choose another…"), None).clicked() {
                choose(cx, id);
            }
            if widgets::menu_danger(ui, &t, icons::TRASH_2, tr("Remove picture")).clicked() {
                cx.edit("remove picture", |b| {
                    if let Some(s) = b.sheet_mut(id) {
                        s.image = None;
                    }
                });
            }
        });
    } else if r.on_hover_text(tr("Choose a picture, or drop one anywhere on this page")).clicked() {
        choose(cx, id);
    }
    if let Some(file) = ui.input(|i| i.raw.dropped_files.first().cloned()) {
        let name = file.path().file_name().unwrap_or_default().to_string_lossy().into_owned();
        match file.bytes() {
            Ok(bytes) => set(cx, id, &name, bytes),
            Err(e) => cx.say(tr!("The picture could not be read: {error}", error = e)),
        }
    }
}

fn choose(cx: &mut Cx, id: SheetId) {
    let dialog = rfd::FileDialog::new().add_filter(tr("Pictures"), &["png", "jpg", "jpeg"]);
    let Some(path) = dialog.set_title(tr("Choose a picture")).pick_file() else { return };
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    match std::fs::read(&path) {
        Ok(bytes) => set(cx, id, &name, bytes),
        Err(e) => cx.say(tr!("The picture could not be read: {error}", error = e)),
    }
}

/// Puts the bytes of a file on the page. Files that are no pictures are refused.
fn set(cx: &mut Cx, id: SheetId, name: &str, bytes: Vec<u8>) {
    let Some((bytes, mime)) = images::prepare(bytes) else {
        return cx.say(tr("Only PNG and JPEG pictures can be added, and this file is neither or damaged."));
    };
    cx.edit("picture##undo", |b| {
        let asset = b.add_asset(name, mime, bytes.into());
        if let Some(s) = b.sheet_mut(id) {
            s.image = Some(asset);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_fills_its_frame_without_being_stretched() {
        let frame = vec2(168.0, 212.0);
        for image in [vec2(3000.0, 1000.0), vec2(100.0, 900.0), frame] {
            let uv = cover(image, frame);
            let shown = uv.size() * image;
            assert!((shown.x / shown.y - frame.x / frame.y).abs() < 1e-3);
            assert!(uv.min.x >= 0.0 && uv.min.y >= 0.0 && uv.max.x <= 1.001 && uv.max.y <= 1.001);
        }
    }

    #[test]
    fn broken_bytes_give_no_picture() {
        assert!(decode(b"\x89PNG\r\n\x1a\n", 128).is_none());
    }
}
