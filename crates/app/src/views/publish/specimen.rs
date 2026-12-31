//! Small drawings of how a chapter opens in the themes of the print book.

use super::checks::Opening;
use crate::{
    i18n::tr,
    theme::{Theme, serif, serif_italic},
    widgets,
};
use eframe::egui::{
    epaint::text::{FontData, FontInsert, FontPriority, InsertFontFamily, TextWrapping, VariationCoords},
    text::{LayoutJob, TextFormat},
    *,
};
use loom_core::{Language, lang};
use loom_io::export::PdfTheme;
use std::sync::Arc;

pub fn theme_name(theme: PdfTheme) -> &'static str {
    match theme {
        PdfTheme::Classic => tr("Classic"),
        PdfTheme::Modern => tr("Modern"),
        PdfTheme::Romantic => tr("Romantic"),
    }
}

/// The typeface of the printed book; Literata until it is loaded.
fn garamond(ui: &Ui, italic: bool) -> FontFamily {
    let family = |name: &str| FontFamily::Name(name.into());
    let name = if italic { "garamond-italic" } else { "garamond" };
    if ui.fonts(|f| f.definitions().families.contains_key(&family(name))) {
        return family(name);
    }
    for (name, bytes) in [
        ("garamond", &include_bytes!("../../../../../assets/fonts/EBGaramond.ttf")[..]),
        ("garamond-italic", include_bytes!("../../../../../assets/fonts/EBGaramond-Italic.ttf")),
    ] {
        let families = vec![InsertFontFamily { family: family(name), priority: FontPriority::Highest }];
        ui.ctx().add_font(FontInsert::new(name, FontData::from_static(bytes), families));
    }
    if italic { serif_italic() } else { serif() }
}

/// A line or paragraph of the drawing.
struct Type {
    family: FontFamily,
    size: f32,
    weight: f32,
    track: f32,
}
impl Type {
    fn set(&self, ui: &Ui, s: &str, color: Color32, width: f32, rows: usize, justify: bool) -> Arc<Galley> {
        let format = TextFormat {
            font_id: FontId::new(self.size, self.family.clone()),
            color,
            extra_letter_spacing: self.track,
            line_height: Some((self.size * 1.32).round()),
            coords: VariationCoords::new([(b"wght", self.weight)]),
            ..TextFormat::default()
        };
        let mut job = LayoutJob::single_section(s.into(), format);
        job.wrap = TextWrapping { max_width: width, max_rows: rows, ..TextWrapping::default() };
        job.justify = justify;
        ui.fonts_mut(|f| f.layout_job(job))
    }
}

/// The choice of a theme: the top of a page and its name.
pub fn card(
    ui: &mut Ui,
    t: &Theme,
    theme: PdfTheme,
    o: &Opening,
    language: Language,
    on: bool,
    width: f32,
) -> Response {
    const HEIGHT: f32 = 148.0;
    let (all, r) = ui.allocate_exact_size(vec2(width, HEIGHT + 28.0), Sense::click());
    let page = all.with_max_y(all.top() + HEIGHT);
    let edge = match (on, r.hovered() || r.has_focus()) {
        (true, _) => Stroke::new(2.0, t.accent),
        (_, true) => Stroke::new(1.0, t.faint),
        _ => Stroke::new(1.0, t.line),
    };
    ui.painter().rect(page, 8.0, t.page, edge, StrokeKind::Inside);
    if ui.is_rect_visible(page) {
        let old = ui.clip_rect();
        ui.set_clip_rect(old.intersect(page.shrink(3.0)));
        draw(ui, t, theme, o, language, page);
        ui.set_clip_rect(old);
    }
    let color = if on { t.text } else { t.muted };
    let name = theme_name(theme);
    let label = widgets::line(ui, widgets::text(name, 13.0, if on { 600.0 } else { 500.0 }, color), width);
    widgets::paint_line(ui, all.center().x - label.size().x / 2.0, all.bottom() - 11.0, label);
    r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, name));
    r
}

fn draw(ui: &Ui, t: &Theme, theme: PdfTheme, o: &Opening, language: Language, page: Rect) {
    let modern = theme == PdfTheme::Modern;
    let romantic = theme == PdfTheme::Romantic;
    let sample = sample(language);
    let text = if o.text.is_empty() { sample.text.as_str() } else { &o.text };
    let (number, title) = match (o.number.as_str(), o.title.as_str()) {
        ("", "") if o.text.is_empty() => (sample.number.as_str(), sample.title.as_str()),
        (number, "") => ("", number),
        both => both,
    };
    let inner = page.shrink2(vec2(20.0, 0.0));
    let width = inner.width();
    // Paints a line below `y` and returns where the next one starts.
    let heading = |y: f32, s: &str, (size, weight, track): (f32, f32, f32), gap: f32| {
        if s.is_empty() {
            return y;
        }
        let family = if modern { serif() } else { garamond(ui, romantic) };
        let g = Type { family, size, weight, track }.set(ui, s, t.ink, width, 1, false);
        let x = if modern { inner.left() } else { inner.center().x - g.size().x / 2.0 };
        let height = g.size().y;
        ui.painter().galley(pos2(x, y), g, t.ink);
        y + height + gap
    };
    let top = page.top() + 16.0;
    let mut y = match theme {
        PdfTheme::Classic => heading(top, &lang::upper(language, number), (8.5, 400.0, 1.4), 3.0),
        PdfTheme::Modern => heading(top, &lang::upper(language, number), (7.5, 400.0, 1.1), 4.0),
        PdfTheme::Romantic => heading(top, number, (12.5, 400.0, 0.0), 0.0),
    };
    if modern {
        ui.painter().hline(inner.x_range(), y, Stroke::new(0.7, t.ink.gamma_multiply(0.6)));
        y += 5.0;
    }
    let kind = match theme {
        PdfTheme::Classic => (20.0, 400.0, 0.0),
        PdfTheme::Modern => (16.0, 700.0, 0.0),
        PdfTheme::Romantic => (23.0, 400.0, 0.0),
    };
    y = heading(y, title, kind, 10.0);

    let family = if modern { serif() } else { garamond(ui, false) };
    let body =
        Type { family: family.clone(), size: if modern { 9.0 } else { 10.5 }, weight: 400.0, track: 0.0 };
    let line = |s: &str, width: f32, rows| body.set(ui, s, t.ink, width, rows, true);
    let mut rest = text.replace('\n', " ");
    let first = rest.chars().next().filter(|c| romantic && c.is_alphabetic());
    if let Some(first) = first {
        let cap = Type { family, size: 31.0, weight: 400.0, track: 0.0 };
        let cap = cap.set(ui, &first.to_string(), t.ink, 60.0, 1, false);
        let indent = cap.size().x + 3.0;
        rest.drain(..first.len_utf8());
        let beside = line(&rest, width - indent, usize::MAX);
        let used: usize = beside.rows.iter().take(2).map(|r| r.char_count_including_newline().0).sum();
        let at = rest.char_indices().nth(used).map_or(rest.len(), |c| c.0);
        let two = line(rest[..at].trim_end(), width - indent, 2);
        ui.painter().galley(pos2(inner.left(), y - 7.0), cap, t.ink);
        let height = two.size().y;
        ui.painter().galley(pos2(inner.left() + indent, y), two, t.ink);
        y += height;
        rest.drain(..at);
    }
    ui.painter().galley(pos2(inner.left(), y), line(&rest, width, 12), t.ink);

    // The page goes on below.
    let fade = page.with_min_y(page.bottom() - 30.0);
    let mut mesh = Mesh::default();
    for (at, color) in [
        (fade.left_top(), Color32::TRANSPARENT),
        (fade.right_top(), Color32::TRANSPARENT),
        (fade.right_bottom(), t.page),
        (fade.left_bottom(), t.page),
    ] {
        mesh.colored_vertex(at, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(mesh);
}

/// For a book that has no text yet.
fn sample(language: Language) -> Opening {
    let (number, title, text) = match language {
        Language::Turkish => (
            "Bölüm 1",
            "Mektup",
            "Mektup, kimsenin beklemediği bir sabah geldi. Zarfın üzerinde ne bir ad ne de bir adres vardı; yalnızca eski bir pul ve denizin kokusu. Elif onu pencerenin önüne koydu ve bütün gün ona dokunmadı.",
        ),
        _ => (
            "Chapter 1",
            "The Letter",
            "The letter came on a morning when nobody expected one. There was no name on the envelope and no address, only an old stamp and the smell of the sea. Ela put it on the window sill and did not touch it all day.",
        ),
    };
    Opening { number: number.into(), title: title.into(), text: text.into() }
}
