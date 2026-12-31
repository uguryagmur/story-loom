//! What stands on the cover and in the catalogues: title, author, ISBN and the like.

use super::{System, checks::Place, job::Job};
use crate::{cx::Cx, i18n::tr, icons, images, theme::Theme, widgets};
use eframe::egui::*;
use loom_core::{Book, Language, NodeId};
use std::{io::Cursor, path::Path, sync::Arc};

/// What shops ask for.
const COVER: [u32; 2] = [1600, 2560];

/// A picture ready for the book, or why it cannot be used.
type Picture = Result<(String, Vec<u8>, &'static str), String>;

/// Width and height.
type Pixels = [u32; 2];

#[derive(Default)]
pub struct Details {
    /// The field to bring into view.
    pub show: Option<Place>,
    /// A picture on its way, with the book it was chosen for.
    loading: Option<(NodeId, Job<Picture>)>,
    /// Size of the current cover, with the picture it was read from.
    size: Option<(Arc<[u8]>, Option<Pixels>)>,
}

impl Details {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, system: &mut System) {
        let volume = cx.volume();
        let t = cx.theme;
        ui.spacing_mut().item_spacing.y = 5.0;
        let title =
            input(ui, cx, tr("Title"), tr("The name of the book"), |b, v| &mut b.volume_mut(v).info.title);
        input(ui, cx, tr("Subtitle"), tr("A novel"), |b, v| &mut b.volume_mut(v).info.subtitle);
        let author = input(ui, cx, tr("Author"), tr("As it stands on the cover"), |b, v| {
            &mut b.volume_mut(v).info.author
        });
        for (place, r) in [(Place::Title, title), (Place::Author, author)] {
            if self.show == Some(place) {
                self.show = None;
                r.request_focus();
                r.scroll_to_me(None);
            }
        }
        widgets::section(ui, &t, tr("Cover"));
        let r = ui.scope(|ui| self.cover(ui, cx, system)).response;
        if self.show == Some(Place::Cover) {
            self.show = None;
            r.scroll_to_me(Some(Align::Center));
        }
        widgets::section(ui, &t, tr("Language"));
        language(ui, cx);
        let hint = in_series(cx.book, volume).unwrap_or_else(|| tr("The Salt Road, book 2").into());
        input(ui, cx, tr("Series"), &hint, |b, v| &mut b.volume_mut(v).info.series);
        input(ui, cx, tr("Publisher"), tr("Empty if you publish it yourself"), |b, v| {
            &mut b.volume_mut(v).info.publisher
        });
        input(ui, cx, tr("ISBN"), "978-…", |b, v| &mut b.volume_mut(v).info.isbn);
        match isbn(&cx.book.volume(volume).info.isbn) {
            Some(true) => note(ui, &t, icons::CIRCLE_CHECK, t.good, tr("The number is complete.")),
            Some(false) => note(
                ui,
                &t,
                icons::CIRCLE_ALERT,
                t.accent,
                tr("The digits do not add up. Please compare them with the ISBN you were given."),
            ),
            None => {}
        }
        widgets::section(ui, &t, tr("Contact"));
        let mut contact = cx.book.volume(volume).info.contact.clone();
        let hint = tr("Address, telephone and e-mail, for page one of the manuscript");
        let r = widgets::area(ui, tr("Contact"), hint, &mut contact, 3);
        if r.changed() {
            cx.edit_run(tr("Contact"), None, |b| b.volume_mut(volume).info.contact = contact);
        }
        if r.lost_focus() {
            cx.history.end_run();
        }
    }

    fn cover(&mut self, ui: &mut Ui, cx: &mut Cx, system: &mut System) {
        let t = cx.theme;
        if let Some((of, job)) = &self.loading
            && let Some(result) = job.poll()
        {
            let of = *of;
            self.loading = None;
            match result.unwrap_or_else(|_| Err(tr("The picture could not be read.").into())) {
                Ok((name, bytes, mime)) => set_cover(cx, of, &name, bytes, mime),
                Err(why) => cx.say(why),
            }
        }
        let volume = cx.volume();
        let cover = cx.book.volume(volume).info.cover.filter(|id| cx.book.assets.contains_key(id));
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let (rect, r) = ui.allocate_exact_size(vec2(90.0, 136.0), Sense::click());
            r.widget_info(|| WidgetInfo::labeled(Role::Image, true, tr("Cover picture")));
            let texture = cover.and_then(|id| cx.images.get(ui.ctx(), cx.book, id, 512));
            match &texture {
                Some(texture) => {
                    let [w, h] = texture.resolution();
                    let scale = (rect.width() / w as f32).min(rect.height() / h as f32);
                    let place = Rect::from_center_size(rect.center(), vec2(w as f32, h as f32) * scale);
                    ui.painter().add(t.shadow(12).as_shape(place, 3));
                    Image::new(texture).corner_radius(3).paint_at(ui, place);
                }
                None => {
                    let line = Stroke::new(1.0, if r.hovered() { t.accent } else { t.faint });
                    ui.painter().rect_filled(rect, 6.0, if r.hovered() { t.hover } else { t.raised });
                    let corners = [
                        rect.left_top(),
                        rect.right_top(),
                        rect.right_bottom(),
                        rect.left_bottom(),
                        rect.left_top(),
                    ];
                    ui.painter().extend(Shape::dashed_line(&corners, line, 4.0, 4.0));
                    let font = FontId::proportional(22.0);
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icons::IMAGE_PLUS, font, t.faint);
                }
            }
            let mut choose = r.on_hover_cursor(CursorIcon::PointingHand).clicked();
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                if self.loading.as_ref().is_some_and(|l| l.0 == volume) {
                    ui.add(Spinner::new().size(20.0).color(t.accent));
                    return;
                }
                let label = if cover.is_some() { tr("Change cover…") } else { tr("Add cover…") };
                choose |= widgets::secondary(ui, &t, icons::IMAGE, label).clicked();
                if let Some(id) = cover {
                    if widgets::quiet(ui, &t, icons::TRASH_2, tr("Remove cover")).clicked() {
                        cx.edit("remove cover", |b| remove_cover(b, volume));
                        return;
                    }
                    let bytes = &cx.book.assets[&id].bytes;
                    if !self.size.as_ref().is_some_and(|(of, _)| Arc::ptr_eq(of, bytes)) {
                        self.size = Some((bytes.clone(), dimensions(bytes)));
                    }
                    let (fine, text) = judge(self.size.as_ref().and_then(|s| s.1));
                    let (icon, color) =
                        if fine { (icons::CIRCLE_CHECK, t.good) } else { (icons::CIRCLE_ALERT, t.accent) };
                    note(ui, &t, icon, color, &text);
                } else {
                    let [w, h] = COVER;
                    let text = format!(
                        "{} {w} × {h} {}",
                        tr("For e-books and online shops. PNG or JPEG, best with"),
                        tr("pixels.")
                    );
                    ui.label(widgets::text(text, 12.0, 400.0, t.muted));
                }
            });
            if choose && let Some(path) = (system.open_picture)() {
                self.loading = Some((volume, Job::start(ui.ctx(), move || read_picture(&path))));
            }
        });
    }
}

/// What usually stands on the cover of a book of a series.
fn in_series(book: &Book, volume: NodeId) -> Option<String> {
    let at = book.volumes().iter().position(|v| *v == volume)?;
    let name = book.title.trim();
    (book.is_series() && !name.is_empty()).then(|| format!("{name}, {} {}", tr("book"), at + 1))
}

/// A heading and a one-line field below it.
fn input(
    ui: &mut Ui,
    cx: &mut Cx,
    name: &'static str,
    hint: &str,
    get: impl Fn(&mut Book, NodeId) -> &mut String,
) -> Response {
    widgets::section(ui, &cx.theme, name);
    let volume = cx.volume();
    cx.field(ui, name, hint, |b| Some(get(b, volume))).expect("the book always has these texts")
}

/// A small remark with a sign before it.
pub fn note(ui: &mut Ui, t: &Theme, icon: &str, color: Color32, text: &str) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(widgets::text(icon, 13.0, 400.0, color));
        ui.add(Label::new(widgets::text(text, 12.0, 400.0, t.muted)).wrap());
    });
}

fn language(ui: &mut Ui, cx: &mut Cx) {
    let t = cx.theme;
    let name = |l| match l {
        Language::Turkish => "Türkçe",
        Language::EnglishUs => "English (US)",
        Language::EnglishUk => "English (UK)",
    };
    let now = cx.book.language;
    let r = widgets::dropdown(ui, &t, "", tr("Language"), name(now), ui.available_width());
    ui.painter().rect_stroke(r.rect, 8.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
    widgets::menu(&r, r.rect.width().min(220.0), |ui| {
        for l in [Language::Turkish, Language::EnglishUs, Language::EnglishUk] {
            if widgets::menu_choice(ui, &t, "", name(l), l == now).clicked() && l != now {
                cx.edit("language", |b| b.language = l);
            }
        }
    });
}

fn read_picture(path: &Path) -> Picture {
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let bytes = std::fs::read(path).map_err(|e| format!("{} {e}", tr("The picture could not be read:")))?;
    let (bytes, mime) = images::prepare(bytes).ok_or_else(|| {
        String::from(tr("Only PNG and JPEG pictures can be used, and this file is neither or damaged."))
    })?;
    Ok((name, bytes, mime))
}

fn set_cover(cx: &mut Cx, volume: NodeId, name: &str, bytes: Vec<u8>, mime: &str) {
    if !cx.book.is_live(volume) {
        return; // deleted while the picture was read
    }
    cx.edit("cover", |b| {
        remove_cover(b, volume);
        b.volume_mut(volume).info.cover = Some(b.add_asset(name, mime, bytes.into()));
    });
}

/// The picture is used nowhere else, so it leaves the file too.
fn remove_cover(book: &mut Book, volume: NodeId) {
    if let Some(id) = book.volume_mut(volume).info.cover.take() {
        book.assets.remove(&id);
    }
}

fn dimensions(bytes: &[u8]) -> Option<[u32; 2]> {
    let reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    reader.into_dimensions().ok().map(|(w, h)| [w, h])
}

/// Whether a cover of this size is fine for an e-book, and what to say about it.
fn judge(size: Option<[u32; 2]>) -> (bool, String) {
    let Some([w, h]) = size else { return (false, tr("This picture is damaged.").into()) };
    let best = format!("{} × {} {}", COVER[0], COVER[1], tr("pixels"));
    let now = format!("{w} × {h} {}.", tr("pixels"));
    if w >= h {
        return (false, format!("{now} {} {best}.", tr("E-book covers stand upright, best with")));
    }
    if h < 1000 || w < 625 {
        return (false, format!("{now} {} {best}.", tr("Shops will show it blurred; better are")));
    }
    (true, format!("{now} {}", tr("Good for an e-book.")))
}

/// Whether the check digit is right. `None` if there is no number.
fn isbn(s: &str) -> Option<bool> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let s = s.strip_prefix("ISBN").unwrap_or(s).trim_start_matches([':', ' ']);
    let mut digits = vec![];
    for c in s.chars() {
        match c {
            '-' | '–' | '‑' | ' ' => {}
            'X' | 'x' if digits.len() == 9 => digits.push(10),
            _ => match c.to_digit(10) {
                Some(d) => digits.push(d),
                None => return Some(false),
            },
        }
    }
    let sum = |weight: fn(u32) -> u32| (0..).zip(&digits).map(|(i, d)| weight(i) * d).sum::<u32>();
    Some(match digits.len() {
        13 => digits.starts_with(&[9, 7]) && sum(|i| 1 + i % 2 * 2) % 10 == 0,
        10 => sum(|i| 10 - i) % 11 == 0,
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isbn_numbers() {
        for good in ["978-0-306-40615-7", "9780306406157", "ISBN 978 0 306 40615 7", "0-8044-2957-X"] {
            assert_eq!(isbn(good), Some(true), "{good}");
        }
        for bad in ["978-0-306-40615-8", "978", "1234567890123", "0-8044-2957-1", "kitap", "X804429570"] {
            assert_eq!(isbn(bad), Some(false), "{bad}");
        }
        assert_eq!(isbn("  "), None);
    }

    #[test]
    fn covers_are_upright_and_large() {
        assert!(judge(Some([1600, 2560])).0);
        assert!(!judge(Some([2560, 1600])).0 && !judge(Some([400, 640])).0 && !judge(None).0);
        assert!(judge(Some([400, 640])).1.starts_with("400 × 640 pixels."));
    }
}
