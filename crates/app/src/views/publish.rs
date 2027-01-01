//! Pages around the story, export, and what to look at before.

pub(crate) mod books;
mod checks;
mod details;
mod for_editor;
mod formats;
pub(crate) mod job;
mod pages;
mod preview;
mod specimen;

use crate::{
    cx::{Command, Cx},
    i18n::{self, count, tr},
    icons,
    theme::{self, Theme},
    widgets,
};
use checks::{Check, Place, Survey};
use details::Details;
use eframe::egui::*;
use for_editor::ForEditor;
pub use formats::Format;
use job::Job;
use loom_core::{Book, NodeId};
use loom_io::export::{PaperSize, PdfOptions, PdfTheme};
use pages::Pages;
use specimen::Viewer;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

/// Below this width the details are a tab and not a panel.
const NARROW: f32 = 860.0;

/// The widest the picker for the book becomes.
const PICKER: f32 = 280.0;

/// Asks where to save, with the proposed name and the folder to start in.
type AskWhere = dyn FnMut(Format, &str, Option<&Path>) -> Option<PathBuf>;

/// The questions to the operating system. Tests answer them themselves.
pub struct System {
    pub save: Box<AskWhere>,
    pub open_picture: Box<dyn FnMut() -> Option<PathBuf>>,
    pub show_in_folder: Box<dyn FnMut(&Path)>,
}

impl Default for System {
    fn default() -> Self {
        Self {
            save: Box::new(ask_where),
            open_picture: Box::new(ask_picture),
            show_in_folder: Box::new(|file| _ = crate::folder::show(file)),
        }
    }
}

fn ask_where(format: Format, name: &str, folder: Option<&Path>) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new()
        .set_title(format.name())
        .set_file_name(name)
        .add_filter(format.name(), &[format.extension()]);
    if let Some(folder) = folder {
        dialog = dialog.set_directory(folder);
    }
    dialog.save_file()
}

fn ask_picture() -> Option<PathBuf> {
    let dialog = rfd::FileDialog::new().add_filter(tr("Images"), &["png", "jpg", "jpeg"]);
    dialog.set_title(tr("Choose a cover")).pick_file()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Side {
    #[default]
    Details,
    Pages,
}

/// A file that was written.
struct Saved {
    path: PathBuf,
    pages: Option<usize>,
}

enum Export {
    Working(Job<Result<Saved, String>>),
    Done(Saved),
    Failed(String),
}

#[derive(Default)]
pub struct PublishView {
    pub system: System,
    format: Format,
    pdf: PdfOptions,
    pub for_editor: ForEditor,
    export: Option<Export>,
    /// The export has just ended: brings its result into view.
    ended: bool,
    /// Where the last file went.
    folder: Option<PathBuf>,
    side: Side,
    /// In a narrow window: the details are shown and not the export.
    on_side: bool,
    details: Details,
    pages: Pages,
    viewer: Viewer,
    survey: Option<((u64, NodeId), Survey)>,
    /// The open project, to start afresh with another one.
    book: String,
    /// The book of the series that is shown.
    volume: Option<NodeId>,
}

impl PublishView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.book != cx.book.uid {
            *self = Self {
                system: std::mem::take(&mut self.system),
                for_editor: self.for_editor.afresh(),
                book: cx.book.uid.clone(),
                ..Self::default()
            };
        }
        if let Some(Export::Working(job)) = &self.export
            && let Some(result) = job.poll()
        {
            self.ended = true;
            self.export = Some(match result {
                Ok(Ok(saved)) => Export::Done(saved),
                Ok(Err(why)) => Export::Failed(why),
                Err(_) => {
                    Export::Failed(tr("Something went wrong inside the program. Your book is safe.").into())
                }
            });
        }
        let key = (*cx.revision, cx.volume());
        if self.volume.replace(key.1) != Some(key.1) && !matches!(self.export, Some(Export::Working(_))) {
            self.export = None;
        }
        if self.survey.as_ref().is_none_or(|s| s.0 != key) {
            self.survey = Some((key, Survey::of(cx.book, key.1)));
        }

        let t = cx.theme;
        let narrow = ui.available_width() < NARROW;
        if !narrow {
            widgets::side(&t, Panel::right("publish-details"), 372.0).show(ui, |ui| {
                let tabs = [(Side::Details, tr("Book details")), (Side::Pages, tr("Pages around the story"))];
                widgets::tabs(ui, &t, &mut self.side, &tabs);
                self.side(ui, cx);
            });
        } else {
            let bar =
                Frame::new().fill(t.panel).inner_margin(Margin { left: 20, right: 20, top: 4, bottom: 0 });
            Panel::top("publish-tabs").resizable(false).show_separator_line(false).frame(bar).show(
                ui,
                |ui| {
                    let mut tab = self.on_side.then_some(self.side);
                    let tabs = [
                        (None, tr("Export##noun: a tab")),
                        (Some(Side::Details), tr("Book details")),
                        (Some(Side::Pages), tr("Pages around the story")),
                    ];
                    ui.horizontal(|ui| {
                        let row = ui.available_width();
                        let shown = ui.scope(|ui| widgets::tabs(ui, &t, &mut tab, &tabs));
                        if shown.inner {
                            self.on_side = tab.is_some();
                            self.side = tab.unwrap_or(self.side);
                        }
                        let room = row - shown.response.rect.width() - 16.0;
                        right(ui, |ui| books::picker(ui, cx, room.min(PICKER)));
                    });
                },
            );
            if self.on_side {
                let frame = Frame::new().inner_margin(Margin::symmetric(20, 8));
                CentralPanel::no_frame().frame(frame).show(ui, |ui| self.side(ui, cx));
                return;
            }
        }
        CentralPanel::no_frame().frame(Frame::new().fill(t.bg)).show(ui, |ui| self.main(ui, cx, narrow));
    }

    fn side(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let area = ScrollArea::vertical().id_salt(("side", self.side as u8)).auto_shrink([false, false]);
        area.show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(560.0));
            match self.side {
                Side::Details => self.details.ui(ui, cx, &mut self.system),
                Side::Pages => self.pages.ui(ui, cx),
            }
            ui.add_space(24.0);
        });
    }

    fn main(&mut self, ui: &mut Ui, cx: &mut Cx, narrow: bool) {
        let t = cx.theme;
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let all = ui.available_width();
            let width = (all - 48.0).min(820.0);
            let edge = (all - width) / 2.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(edge);
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(widgets::title(tr("Publish##verb: a screen"), 26.0, t.text));
                            let body = tr("Choose what you need. The layout is done for you.");
                            ui.label(widgets::text(body, 14.0, 400.0, t.muted));
                        });
                        if !narrow {
                            let room = ui.available_width().min(PICKER);
                            right(ui, |ui| books::picker(ui, cx, room));
                        }
                    });
                    self.cards(ui, &t);
                    self.options(ui, cx);
                    self.checklist(ui, cx);
                    ui.add_space(24.0);
                });
            });
        });
    }

    fn cards(&mut self, ui: &mut Ui, t: &Theme) {
        let gap = 12.0;
        let columns = if ui.available_width() > 600.0 { 3 } else { 2 };
        let width = (ui.available_width() - gap * (columns - 1) as f32) / columns as f32;
        let height = Format::ALL.iter().map(|f| card_height(ui, t, *f, width)).fold(0.0, f32::max);
        // The one for an editor is not a finished book: it has a row of its own.
        for row in Format::ALL.chunks(columns).chain([&[Format::Editor][..]]) {
            ui.horizontal(|ui| {
                for format in row {
                    let size = match format {
                        Format::Editor => {
                            let all = ui.available_width();
                            vec2(all, card_height(ui, t, *format, all))
                        }
                        _ => vec2(width, height),
                    };
                    if card(ui, t, *format, self.format == *format, size).clicked() && self.format != *format
                    {
                        self.format = *format;
                        self.for_editor.forget();
                        if !matches!(self.export, Some(Export::Working(_))) {
                            self.export = None;
                        }
                    }
                }
            });
        }
    }

    /// The chosen format: what there is to decide on the left, its pages on the right.
    fn options(&mut self, ui: &mut Ui, cx: &mut Cx) {
        const LEFT: f32 = 272.0;
        let t = cx.theme;
        widgets::card(&t).inner_margin(20).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(12.0, 8.0);
            let has_story = self.survey.as_ref().is_some_and(|s| !s.1.opening.text.is_empty());
            let pages = has_story && self.format != Format::Editor && Viewer::shows(self.format);
            if pages && ui.available_width() > 600.0 {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(LEFT);
                        self.choices(ui, cx);
                    });
                    ui.add_space(12.0);
                    ui.vertical(|ui| self.viewer.ui(ui, cx, self.format, &self.pdf));
                });
            } else {
                self.choices(ui, cx);
                if pages {
                    ui.add_space(8.0);
                    self.viewer.ui(ui, cx, self.format, &self.pdf);
                }
            }
            self.result(ui, &t);
        });
    }

    fn choices(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        ui.label(widgets::title(self.format.name(), 18.0, t.text));
        ui.label(widgets::text(self.format.details(), 13.0, 400.0, t.muted));
        if self.format == Format::Pdf {
            ui.add_space(4.0);
            self.pdf_options(ui, cx);
        }
        let editor = self.format == Format::Editor;
        if editor {
            self.for_editor.ui(ui, &t);
        }
        ui.add_space(6.0);
        let working = matches!(self.export, Some(Export::Working(_)));
        let has_story = self.survey.as_ref().is_some_and(|s| s.1.has_story);
        let missing = self.for_editor.missing().filter(|_| editor);
        let r = ui.add_enabled_ui(!working && has_story && missing.is_none(), |ui| {
            widgets::primary(ui, &t, icons::DOWNLOAD, self.format.action())
        });
        if r.inner.clicked() {
            self.start(ui.ctx(), cx);
        }
        if working {
            ui.horizontal(|ui| {
                ui.add(Spinner::new().size(18.0).color(t.accent));
                ui.label(widgets::text(tr("Making your book…"), 13.0, 450.0, t.muted));
            });
        } else if !has_story {
            ui.label(widgets::text(tr("There is no text to export yet."), 13.0, 400.0, t.muted));
        } else if let Some(missing) = missing {
            ui.label(widgets::text(missing, 13.0, 400.0, t.muted));
        }
        if editor {
            ui.add_space(4.0);
            widgets::section(ui, &t, tr("When the copy comes back"));
            if widgets::secondary(ui, &t, icons::FILE_DOWN, tr("Bring in the changes…")).clicked() {
                cx.commands.push(Command::BringIn(None));
            }
        }
    }

    fn pdf_options(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 5.0;
            ui.set_max_width(ui.available_width().min(340.0));
            for theme in [PdfTheme::Classic, PdfTheme::Modern, PdfTheme::Romantic] {
                if specimen::choice(ui, &t, theme, self.pdf.theme == theme).clicked() {
                    self.pdf.theme = theme;
                }
            }
        });
        widgets::section(ui, &t, tr("Page size"));
        let r = widgets::dropdown(ui, &t, "", tr("Page size"), self.pdf.paper.name, 190.0);
        ui.painter().rect_stroke(r.rect, 8.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
        widgets::menu(&r, 190.0, |ui| {
            for paper in PaperSize::ALL {
                if widgets::menu_choice(ui, &t, "", paper.name, paper == self.pdf.paper).clicked() {
                    self.pdf.paper = paper;
                }
            }
        });
        let half = usize::from(self.pdf.font_size.fract() != 0.0);
        let size = i18n::decimal(self.pdf.font_size.into(), half);
        widgets::section(ui, &t, &tr!("Text size · {size} pt", size = size));
        let sizes = [
            (10.0, "", tr("Small##size")),
            (11.0, "", tr("Normal##size")),
            (12.5, "", tr("Large##size")),
            (16.0, "", tr("Large print")),
        ];
        widgets::choice(ui, &t, tr("Text size"), &mut self.pdf.font_size, &sizes);
    }

    fn start(&mut self, ctx: &Context, cx: &mut Cx) {
        let volume = cx.volume();
        let book_folder = || Some(cx.prefs.recent.first()?.path.parent()?.to_owned());
        let folder = self.folder.clone().or_else(book_folder).filter(|f| f.is_dir());
        let format = self.format;
        let Some(path) = (self.system.save)(format, &format.file_name(cx.book, volume), folder.as_deref())
        else {
            return;
        };
        let path = format.path(path);
        self.folder = path.parent().map(Path::to_owned);
        if format == Format::Editor {
            self.export = Some(Export::Working(Job::start(ctx, self.for_editor.work(cx, volume, path))));
            return;
        }
        let (book, pdf): (Book, PdfOptions) = (cx.book.clone(), self.pdf);
        self.export = Some(Export::Working(Job::start(ctx, move || {
            let bytes = format.make(&book, volume, &pdf).map_err(|e| formats::problem(&e))?;
            formats::write(&path, &bytes).map_err(|e| formats::reason(&e))?;
            let pages = if format == Format::Pdf { formats::pages(&bytes) } else { None };
            Ok(Saved { path, pages })
        })));
    }

    fn result(&mut self, ui: &mut Ui, t: &Theme) {
        let (icon, color, head, body) = match &self.export {
            Some(Export::Done(saved)) => {
                let name = saved.path.file_name().unwrap_or_default().to_string_lossy();
                let head = match saved.pages {
                    Some(n) => format!("{name} · {}", count!(n, "{n} page", "{n} pages")),
                    None => name.into_owned(),
                };
                let folder = saved.path.parent().unwrap_or(&saved.path).to_string_lossy();
                (icons::CIRCLE_CHECK, t.good, head, tr!("Saved in {folder}", folder = folder))
            }
            Some(Export::Failed(why)) => {
                (icons::CIRCLE_ALERT, t.danger, tr("The file was not saved").into(), why.clone())
            }
            _ => return,
        };
        ui.add_space(4.0);
        let frame = Frame::new().fill(t.hover).corner_radius(10).inner_margin(Margin::symmetric(14, 12));
        let shown = frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_width(ui.available_width());
                ui.label(widgets::text(icon, 20.0, 400.0, color));
                let saved = matches!(self.export, Some(Export::Done(_)));
                let room = ui.available_width() - if saved { 160.0 } else { 0.0 };
                ui.vertical(|ui| {
                    ui.set_width(room);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(Label::new(widgets::text(head, 13.5, 600.0, t.text)).truncate());
                    let body = Label::new(widgets::text(body, 12.5, 400.0, t.muted));
                    ui.add(if saved { body.truncate() } else { body.wrap() });
                });
                if let Some(Export::Done(saved)) = &self.export
                    && widgets::secondary(ui, t, icons::FOLDER_OPEN, tr("Show in folder")).clicked()
                {
                    (self.system.show_in_folder)(&saved.path);
                }
            });
        });
        if std::mem::take(&mut self.ended) {
            shown.response.scroll_to_me(None);
        }
    }

    // --- before you publish ----------------------------------------------------------------

    fn checklist(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        let Some(((_, volume), survey)) = &self.survey else { return };
        let checks = survey.checks(cx.book, *volume, self.format);
        let mut go = None;
        widgets::card(&t).inner_margin(Margin::symmetric(20, 16)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(widgets::title(tr("Before you publish"), 18.0, t.text));
            ui.add_space(4.0);
            if checks.is_empty() {
                details::note(ui, &t, icons::CIRCLE_CHECK, t.good, tr("Everything is ready."));
            }
            for check in &checks {
                let r = line(ui, &t, check);
                if let [(place, _)] = check.places[..] {
                    if r.clicked() {
                        go = Some(place);
                    }
                    continue;
                }
                widgets::menu(&r, 300.0, |ui| {
                    ui.set_max_width(300.0);
                    ScrollArea::vertical().max_height(260.0).show_rows(
                        ui,
                        30.0,
                        check.places.len(),
                        |ui, rows| {
                            for (place, name) in &check.places[rows] {
                                if widgets::menu_item(ui, &t, icons::FILE_TEXT, name, None).clicked() {
                                    go = Some(*place);
                                }
                            }
                        },
                    );
                });
            }
        });
        if let Some(place) = go {
            self.go(cx, place);
        }
    }

    fn go(&mut self, cx: &mut Cx, place: Place) {
        match place {
            Place::Changes => return cx.commands.push(Command::Changes),
            Place::Node(id) => return cx.commands.push(Command::Write(id)),
            Place::Page(at) => (self.side, self.pages.show) = (Side::Pages, Some(at)),
            Place::Title | Place::Author | Place::Cover => {
                (self.side, self.details.show) = (Side::Details, Some(place));
            }
        }
        self.on_side = true;
    }
}

/// Something at the right end of a row.
fn right(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.with_layout(Layout::right_to_left(Align::Center), add);
}

/// A card narrower than this has only the name of its format.
const FULL_CARD: f32 = 226.0;
/// From the top of a card to its name, below the icon.
const CARD_HEAD: f32 = 39.0;

/// The name and the purpose of a format, as they stand on a card of this width.
fn card_texts(ui: &Ui, t: &Theme, format: Format, width: f32) -> [Arc<Galley>; 2] {
    let small = width < FULL_CARD;
    let set = |s: &str, size, weight, color| {
        let s = WidgetText::from(widgets::text(s, size, weight, color));
        let room = width - if small { 58.0 } else { 28.0 };
        s.into_galley(ui, Some(TextWrapMode::Wrap), room, TextStyle::Body)
    };
    let name = set(format.name(), if small { 13.0 } else { 13.5 }, 600.0, t.text);
    [name, set(format.purpose(), 12.0, 400.0, t.muted)]
}
/// High enough for all lines, however long the words of a language are.
fn card_height(ui: &Ui, t: &Theme, format: Format, width: f32) -> f32 {
    let [name, purpose] = card_texts(ui, t, format, width).map(|g| g.size().y);
    if width < FULL_CARD {
        (name + 24.0).max(62.0)
    } else {
        (CARD_HEAD + name + 2.0 + purpose + 12.0).max(100.0)
    }
}
/// One of the things the book can become.
fn card(ui: &mut Ui, t: &Theme, format: Format, on: bool, size: Vec2) -> Response {
    let small = size.x < FULL_CARD;
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    let how = ui.ctx().animate_bool(r.id, r.hovered() || r.has_focus());
    let edge =
        if on { Stroke::new(1.8, t.accent) } else { Stroke::new(1.0, theme::mix(t.line, t.faint, how)) };
    let fill =
        if on { theme::mix(t.raised, t.selection, 0.35) } else { theme::mix(t.raised, t.hover, how * 0.6) };
    ui.painter().rect(rect, 12.0, fill, edge, StrokeKind::Inside);
    let inner = rect.shrink2(vec2(14.0, 12.0));
    let color = if on { t.accent } else { t.muted };
    let icon = |at, align| {
        ui.painter().text(at, align, format.icon(), FontId::proportional(20.0), color);
    };
    let [name, purpose] = card_texts(ui, t, format, size.x);
    if small {
        icon(inner.left_center(), Align2::LEFT_CENTER);
        ui.painter().galley(pos2(inner.left() + 30.0, inner.center().y - name.size().y / 2.0), name, t.text);
    } else {
        icon(inner.left_top(), Align2::LEFT_TOP);
        if on {
            let font = FontId::proportional(15.0);
            ui.painter().text(inner.right_top(), Align2::RIGHT_TOP, icons::CIRCLE_CHECK, font, t.accent);
        }
        let top = rect.top() + CARD_HEAD;
        let below = top + name.size().y + 2.0;
        ui.painter().galley(pos2(inner.left(), top), name, t.text);
        ui.painter().galley(pos2(inner.left(), below), purpose, t.muted);
    }
    r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, format.name()));
    r.on_hover_text(format.purpose()).on_hover_cursor(CursorIcon::PointingHand)
}

/// A line of the checklist. The arrow says that it leads somewhere.
fn line(ui: &mut Ui, t: &Theme, check: &Check) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect.expand2(vec2(8.0, 0.0)), 8.0, t.hover);
    }
    let y = rect.center().y;
    let (icon, color) = if check.serious { (icons::CIRCLE_ALERT, t.accent) } else { (icons::INFO, t.faint) };
    ui.painter().text(
        pos2(rect.left() + 8.0, y),
        Align2::CENTER_CENTER,
        icon,
        FontId::proportional(15.0),
        color,
    );
    let text = widgets::text(&*check.text, 13.5, 450.0, t.text);
    widgets::paint_line(ui, rect.left() + 26.0, y, widgets::line(ui, text, rect.width() - 50.0));
    let arrow = if check.places.len() > 1 { icons::CHEVRON_DOWN } else { icons::CHEVRON_RIGHT };
    ui.painter().text(
        pos2(rect.right() - 8.0, y),
        Align2::CENTER_CENTER,
        arrow,
        FontId::proportional(13.0),
        t.faint,
    );
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &check.text));
    r.on_hover_cursor(CursorIcon::PointingHand)
}
