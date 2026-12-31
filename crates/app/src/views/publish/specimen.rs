//! The choice of a design for the printed book, and looking through its first pages.

use super::{
    Format,
    preview::{Page, Sheets},
};
use crate::{
    cx::Cx,
    i18n::tr,
    icons, mirror,
    theme::{Theme, mix, serif, serif_italic},
    widgets,
};
use eframe::egui::{epaint::text::FontData, *};
use loom_core::NodeId;
use loom_io::{
    Edition,
    export::{PdfOptions, PdfTheme},
};

pub fn theme_name(theme: PdfTheme) -> &'static str {
    match theme {
        PdfTheme::Classic => tr("Classic##design of a printed book"),
        PdfTheme::Modern => tr("Modern##design of a printed book"),
        PdfTheme::Romantic => tr("Romantic##design of a printed book"),
    }
}

/// The typeface of the printed book; Literata until it is loaded.
pub fn garamond(ui: &Ui, italic: bool) -> FontFamily {
    let family = |name: &str| FontFamily::Name(name.into());
    let name = if italic { "garamond-italic" } else { "garamond" };
    if ui.fonts(|f| f.definitions().families.contains_key(&family(name))) {
        return family(name);
    }
    let mut fonts = ui.fonts(|f| f.definitions().clone());
    // It has no Arabic or Indian letters; those come from the other fonts for books.
    let others = fonts.families.get(&serif()).cloned().unwrap_or_default();
    for (name, bytes) in [
        ("garamond", &include_bytes!("../../../../../assets/fonts/EBGaramond.ttf")[..]),
        ("garamond-italic", include_bytes!("../../../../../assets/fonts/EBGaramond-Italic.ttf")),
    ] {
        fonts.font_data.insert(name.into(), FontData::from_static(bytes).into());
        fonts.families.insert(family(name), [vec![name.to_owned()], others.clone()].concat());
    }
    ui.ctx().set_fonts(fonts);
    if italic { serif_italic() } else { serif() }
}

/// One line of the choice: the name of the design, set like the titles of its chapters.
pub fn choice(ui: &mut Ui, t: &Theme, theme: PdfTheme, on: bool) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let edge = match (on, r.hovered() || r.has_focus()) {
        (true, _) => Stroke::new(2.0, t.accent),
        (_, true) => Stroke::new(1.0, t.faint),
        _ => Stroke::new(1.0, t.line),
    };
    ui.painter().rect(rect, 8.0, t.page, edge, StrokeKind::Inside);
    let name = theme_name(theme);
    let (family, size, weight) = match theme {
        PdfTheme::Classic => (garamond(ui, false), 21.0, 400.0),
        PdfTheme::Modern => (serif(), 17.0, 700.0),
        PdfTheme::Romantic => (garamond(ui, true), 22.0, 400.0),
    };
    let title = RichText::new(name).font(FontId::new(size, family)).color(t.ink).variation(b"wght", weight);
    let y = rect.center().y;
    widgets::paint_line(ui, rect.left() + 14.0, y, widgets::line(ui, title, rect.width() - 50.0));
    if on {
        let sign = widgets::line(ui, widgets::text(icons::CHECK, 15.0, 400.0, t.accent), 20.0);
        widgets::paint_line(ui, rect.right() - 28.0, y, sign);
    }
    r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, name));
    r
}

/// Between pages that do not belong to an opened book.
const GAP: f32 = 14.0;

impl Sheets {
    /// Paints two pages with `gap` between them, in the middle of `rect`.
    pub fn paint(&self, ui: &Ui, t: &Theme, rect: Rect, number: usize) {
        let gap = if self.print { 0.0 } else { GAP };
        let all = Rect::from_center_size(rect.center(), vec2(2.0 * self.size.x + gap, self.size.y));
        for (n, page) in self.spread(number).into_iter().enumerate() {
            let Some(page) = page else { continue };
            // The sides of the paper, also in a mirrored window.
            let side = if self.rtl { 1 - n } else { n };
            let min = all.min + vec2(side as f32 * (self.size.x + gap), 0.0);
            let paper = Rect::from_min_size(min, self.size);
            let sheet = mirror::same(paper, all);
            ui.painter().add(t.shadow(12).as_shape(sheet, 2));
            ui.painter().rect(sheet, 2.0, t.page, Stroke::new(1.0, t.line), StrokeKind::Inside);
            if self.print {
                fold(ui, t, sheet, (side == 0) != mirror::on());
            }
            let left = match (side == 0, self.print, self.rtl) {
                (true, true, _) => self.outer,
                (_, false, true) => self.outer,
                _ => self.inner,
            };
            self.pages[page].paint(ui, t, sheet, paper.min + vec2(left, 0.0), all);
        }
    }
}

impl Page {
    /// `origin` is where the text begins on the paper, `sheet` where the screen has to paint it.
    fn paint(&self, ui: &Ui, t: &Theme, sheet: Rect, origin: Pos2, all: Rect) {
        for piece in &self.pieces {
            let at = origin + piece.at.to_vec2();
            let rows = &piece.text.rows[piece.rows.clone()];
            let (Some(first), Some(last)) = (rows.first(), rows.last()) else { continue };
            let whole = piece.rows.len() == piece.text.rows.len();
            // Between two rows, so that nothing of the ones on other pages is seen.
            let clip = sheet.with_min_y(at.y + first.pos.y).with_max_y(at.y + last.pos.y + last.row.size.y);
            let clip = if whole { sheet } else { clip };
            let p = ui.painter().with_clip_rect(clip.intersect(ui.clip_rect()));
            let place = mirror::same(piece.text.rect.translate(at.to_vec2()), all);
            p.galley(place.min - piece.text.rect.min.to_vec2(), piece.text.clone(), t.ink);
        }
        for (left, right, y) in &self.rules {
            let line = Stroke::new(0.8, mix(t.page, t.ink, 0.6));
            let rule = Rect::from_x_y_ranges(origin.x + left..=origin.x + right, 0.0..=0.0);
            ui.painter().hline(mirror::same(rule, all).x_range(), origin.y + y, line);
        }
    }
}

/// The paper bends into the spine.
fn fold(ui: &Ui, t: &Theme, sheet: Rect, left: bool) {
    let wide = sheet.width() * 0.09;
    let (dark, clear) = (Color32::from_black_alpha(if t.dark() { 70 } else { 26 }), Color32::TRANSPARENT);
    let (from, to, a, b) = if left {
        (sheet.right() - wide, sheet.right(), clear, dark)
    } else {
        (sheet.left(), sheet.left() + wide, dark, clear)
    };
    let mut mesh = Mesh::default();
    for (x, color) in [(from, a), (to, b)] {
        mesh.colored_vertex(pos2(x, sheet.top() + 1.0), color);
        mesh.colored_vertex(pos2(x, sheet.bottom() - 1.0), color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    ui.painter().add(mesh);
}

/// What pages were made of: revision, book, format, design and width.
type Source = (u64, NodeId, Format, PdfOptions, f32);

/// Leafs through the first pages of the book.
#[derive(Default)]
pub struct Viewer {
    made: Option<(Source, Option<Sheets>)>,
    /// The same pages in the large window.
    large: Option<(Source, Option<Sheets>)>,
    enlarged: bool,
    /// The two pages that are shown; where the story begins until she turns a page.
    open: Option<usize>,
    format: Format,
}

impl Viewer {
    /// Whether there are pages to show. Text files have none.
    pub fn shows(format: Format) -> bool {
        !matches!(format, Format::Markdown | Format::Text)
    }

    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, format: Format, pdf: &PdfOptions) {
        if std::mem::replace(&mut self.format, format) != format {
            self.open = None;
        }
        let width = ((ui.available_width() - GAP) / 2.0).floor().min(300.0);
        let high = most_height(format, pdf, width);
        let r = spread(ui, cx, &mut self.made, &mut self.open, format, pdf, vec2(width, high));
        if r.on_hover_cursor(CursorIcon::ZoomIn).on_hover_text(tr("Show larger")).clicked() {
            self.enlarged = true;
        }
        if self.enlarged {
            let window = ui.ctx().content_rect().size() - vec2(120.0, 160.0);
            let aspect = most_height(format, pdf, 1.0);
            let width = (window.y / aspect).min((window.x - GAP) / 2.0).min(620.0).floor();
            let size = vec2(width, width * aspect);
            let shown = widgets::dialog(ui.ctx(), "publish-pages", 2.0 * width + GAP, |ui| {
                spread(ui, cx, &mut self.large, &mut self.open, format, pdf, size).clicked()
            });
            if shown != Some(false) {
                (self.enlarged, self.large) = (false, None);
            }
        }
    }
}

/// How high a page is that is so wide.
fn most_height(format: Format, pdf: &PdfOptions, width: f32) -> f32 {
    let aspect = match format {
        Format::Pdf => pdf.paper.height / pdf.paper.width,
        _ => 1.42,
    };
    width * aspect
}

/// Two pages, and below them the way to the next ones.
fn spread(
    ui: &mut Ui,
    cx: &mut Cx,
    made: &mut Option<(Source, Option<Sheets>)>,
    open: &mut Option<usize>,
    format: Format,
    pdf: &PdfOptions,
    page: Vec2,
) -> Response {
    let t = cx.theme;
    let source = (*cx.revision, cx.volume(), format, *pdf, page.x);
    // The typeface arrives one frame after it is first asked for.
    let loaded = garamond(ui, false) != serif();
    if made.as_ref().is_none_or(|m| m.0 != source) {
        let edition = Edition::of(cx.book, source.1);
        let sheets = Sheets::new(ui, &t, &edition, format, pdf, page.x);
        *made = loaded.then_some((source, sheets));
    }
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), page.y), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, tr("The first pages of your book")));
    if r.has_focus() {
        ui.painter().rect_stroke(rect.expand(3.0), 4.0, Stroke::new(1.5, t.accent), StrokeKind::Outside);
    }
    let Some(sheets) = made.as_ref().and_then(|m| m.1.as_ref()) else {
        ui.ctx().request_repaint();
        return r;
    };
    let last = sheets.spreads().saturating_sub(1);
    let mut now = open.unwrap_or(sheets.spread_of(sheets.story)).min(last);
    sheets.paint(ui, &t, rect, now);
    ui.add_space(2.0);
    let row = vec2(ui.available_width(), 32.0);
    ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
        let pages: Vec<_> = sheets.spread(now).into_iter().flatten().map(|p| p + 1).collect();
        let label = match pages[..] {
            [from, to] => tr!("Pages {from}–{to}", from = from, to = to),
            _ => tr!("Page {n}", n = pages.first().copied().unwrap_or(1)),
        };
        let label = widgets::line(ui, widgets::text(label, 12.0, 450.0, t.muted), 160.0);
        ui.add_space((row.x - label.size().x) / 2.0 - 48.0);
        let back = ui.add_enabled_ui(now > 0, |ui| {
            widgets::icon_button(ui, &t, icons::CHEVRON_LEFT, tr("Earlier pages"), false)
        });
        let (place, _) = ui.allocate_exact_size(vec2(label.size().x, 32.0), Sense::hover());
        widgets::paint_line(ui, place.left(), place.center().y, label);
        let on = ui.add_enabled_ui(now < last, |ui| {
            widgets::icon_button(ui, &t, icons::CHEVRON_RIGHT, tr("Later pages"), false)
        });
        if back.inner.clicked() || on.inner.clicked() {
            now = if on.inner.clicked() { now + 1 } else { now - 1 };
            *open = Some(now);
        }
    });
    r
}
