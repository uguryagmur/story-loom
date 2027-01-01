//! Settings of the app and of the open book.

use super::question;
use crate::{
    app::names,
    cx::{Command, Cx},
    guard::Guard,
    i18n::{self, msg, tr},
    icons,
    prefs::{EditorPrefs, Prefs},
    theme::{Theme, ThemeKind, serif},
    tree,
    views::{home::logo, write::volume},
    widgets,
};
use eframe::egui::{text::LayoutJob, *};
use loom_core::{NodeId, NodeKind, Rgb, lang};
use loom_spell::Place;
use std::path::Path;

/// What the dialog shows about the app and the file of the book.
#[derive(Default)]
pub struct Shell<'a> {
    pub path: Option<&'a Path>,
    pub locked: bool,
    pub backups: Option<&'a Path>,
    pub backup_problem: Option<&'a str>,
    pub guard: Option<Guard>,
}

/// Where the dialog is opened: on the first screen or in a book.
pub enum On<'a, 'b> {
    Home { prefs: &'a mut Prefs, commands: &'a mut Vec<Command> },
    Book(&'a mut Cx<'b>),
}
impl On<'_, '_> {
    fn prefs(&mut self) -> &mut Prefs {
        match self {
            On::Home { prefs, .. } => prefs,
            On::Book(cx) => cx.prefs,
        }
    }
    fn command(&mut self, command: Command) {
        match self {
            On::Home { commands, .. } => commands.push(command),
            On::Book(cx) => cx.commands.push(command),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Appearance,
    Writing,
    Book,
    Safety,
    About,
}

#[derive(Default)]
pub struct Settings {
    page: Page,
    /// The licence that is shown on the last page.
    licence: Option<usize>,
    /// The list of pages has had the keyboard.
    opened: bool,
}

const DICTIONARIES: &str = msg!("Dictionaries");
/// Names of works stay as they are in every language.
fn licence(name: &'static str) -> &'static str {
    if name == DICTIONARIES { tr(DICTIONARIES) } else { name }
}
const LICENCES: [(&str, &str); 11] = [
    ("StoryLoom", include_str!("../../../../LICENSE")),
    (
        DICTIONARIES,
        concat!(
            include_str!("../../../spell/data/LICENSES.md"),
            "\n",
            include_str!("../../../../assets/dictionaries/LICENSES.md"),
        ),
    ),
    ("Literata", include_str!("../../../../assets/fonts/OFL-Literata.txt")),
    ("Inter", include_str!("../../../../assets/fonts/OFL-Inter.txt")),
    ("EB Garamond", include_str!("../../../../assets/fonts/OFL-EBGaramond.txt")),
    ("Noto Emoji", include_str!("../../../../assets/fonts/OFL-NotoEmoji.txt")),
    ("Noto Arabic", include_str!("../../../../assets/fonts/OFL-NotoArabic.txt")),
    ("Noto Devanagari", include_str!("../../../../assets/fonts/OFL-NotoDevanagari.txt")),
    ("Noto CJK", include_str!("../../../../assets/fonts/OFL-NotoCJK.txt")),
    ("Lucide icons", include_str!("../../../../assets/fonts/LICENSE-Lucide.txt")),
    ("TeX hyphenation", HYPHENATION),
];
const HYPHENATION: &str = include_str!("../../../../assets/LICENSE-Hyphenation.txt");

/// Whether spelling is checked in the language of the book.
fn spelling(cx: &Cx) -> &'static str {
    match loom_spell::place(cx.book.language) {
        Place::Nowhere => {
            tr("Spelling is not checked in this language: there is no good free dictionary for it.")
        }
        _ if cx.speller.is_broken() => {
            tr("Spelling is not checked: the dictionary is missing or damaged. Install StoryLoom again.")
        }
        _ if !cx.prefs.editor.spelling => tr("Spelling is not checked: that is switched off under Writing."),
        _ => tr("Spelling is checked in this language."),
    }
}

impl Settings {
    pub fn ui(&mut self, ctx: &Context, on: &mut On, shell: &Shell) -> bool {
        let t = Theme::of(on.prefs().theme);
        let mut stays = true;
        let shown = question(ctx, "settings", widgets::WIDE_DIALOG, |ui| {
            ui.horizontal(|ui| {
                ui.label(widgets::title(tr("Settings"), 22.0, t.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    stays = !widgets::icon_button(ui, &t, icons::X, tr("Close"), false).clicked();
                });
            });
            ui.add_space(8.0);
            let height = (ctx.content_rect().height() - 180.0).clamp(240.0, 470.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                ui.vertical(|ui| {
                    ui.set_width(self.wide(ui));
                    ui.spacing_mut().item_spacing.y = 2.0;
                    self.pages(
                        ui,
                        &t,
                        match on {
                            On::Home { .. } => None,
                            On::Book(cx) => Some(tree::series(cx.book).is_some()),
                        },
                    );
                });
                ui.vertical(|ui| {
                    ui.set_height(height);
                    let id = (self.page as u8, self.licence);
                    ScrollArea::vertical().id_salt(id).auto_shrink(false).show(ui, |ui| {
                        // Room for the scroll bar.
                        ui.set_width(ui.available_width() - 12.0);
                        ui.spacing_mut().item_spacing.y = 6.0;
                        match (self.page, on) {
                            (Page::Appearance, on) => appearance(ui, &t, on.prefs()),
                            (Page::Writing, on) => writing(ui, &t, &mut on.prefs().editor),
                            (Page::Book, On::Book(cx)) => book(ui, cx, shell),
                            (Page::Safety, on) => safety(ui, &t, on, shell),
                            (Page::About, _) => self.about(ui, &t, shell),
                            (Page::Book, On::Home { .. }) => self.page = Page::default(),
                        }
                    });
                });
            });
        });
        stays && shown.is_some()
    }

    /// `series` is none without a book, otherwise whether it is a series.
    /// The list is as wide as its longest name.
    fn wide(&self, ui: &Ui) -> f32 {
        let names =
            [tr("Appearance"), tr("Writing"), tr("This book"), tr("This series"), tr("Safety"), tr("About")];
        let wide = |s| widgets::line(ui, widgets::text(s, 13.5, 600.0, Color32::PLACEHOLDER), 220.0).size().x;
        names.into_iter().map(|s| wide(s) + 60.0).fold(150.0, f32::max)
    }

    fn pages(&mut self, ui: &mut Ui, t: &Theme, series: Option<bool>) {
        let project = if series == Some(true) { tr("This series") } else { tr("This book") };
        let pages = [
            (Page::Appearance, icons::PALETTE, tr("Appearance")),
            (Page::Writing, icons::TYPE, tr("Writing")),
            (Page::Book, icons::BOOK_OPEN, project),
            (Page::Safety, icons::SHIELD, tr("Safety")),
            (Page::About, icons::INFO, tr("About")),
        ];
        let pages = pages.into_iter().filter(|p| p.0 != Page::Book || series.is_some());
        let rows: Vec<_> = pages
            .map(|(page, icon, name)| (page, widgets::menu_choice(ui, t, icon, name, self.page == page)))
            .collect();
        let mut go = rows.iter().position(|(_, r)| r.clicked());
        if let Some(at) = rows.iter().position(|(_, r)| r.has_focus()) {
            // The arrows go through the pages; Tab leads into the open one.
            let arrows = EventFilter { vertical_arrows: true, ..EventFilter::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(rows[at].1.id, arrows));
            let (up, down) = ui.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown)));
            if up != down {
                go = Some(if down { (at + 1).min(rows.len() - 1) } else { at.saturating_sub(1) });
            }
        }
        if let Some((page, r)) = go.map(|i| &rows[i]) {
            (self.page, self.licence) = (*page, None);
            r.request_focus();
        } else if !std::mem::replace(&mut self.opened, true)
            && let Some((_, r)) = rows.iter().find(|(page, _)| *page == self.page)
        {
            r.request_focus();
        }
    }

    fn about(&mut self, ui: &mut Ui, t: &Theme, shell: &Shell) {
        if let Some((name, text)) = self.licence.and_then(|i| LICENCES.get(i)) {
            if widgets::quiet(ui, t, icons::ARROW_LEFT, tr("Back")).clicked() {
                self.licence = None;
            }
            ui.label(widgets::title(licence(name), 18.0, t.text));
            ui.label(widgets::text(*text, 12.0, 400.0, t.muted));
            return;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            logo(ui, 56.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(widgets::title("StoryLoom", 24.0, t.text));
                let version = tr!("Version {number}", number = env!("CARGO_PKG_VERSION"));
                ui.label(widgets::text(version, 12.5, 450.0, t.muted));
            });
        });
        ui.add_space(10.0);
        widgets::card(t).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let head = tr("StoryLoom never connects to the internet.");
            ui.label(widgets::text(head, 14.0, 600.0, t.text));
            let body = tr(
                "Your books stay on this computer. There is no account, no cloud, no update check, and nobody reads along.",
            );
            ui.label(widgets::text(body, 13.0, 400.0, t.muted));
            let (icon, state, color) = match shell.guard {
                Some(Guard::Enforced) => (
                    icons::CIRCLE_CHECK,
                    tr("This computer enforces it: StoryLoom is not allowed to open a connection."),
                    t.good,
                ),
                _ => (
                    icons::INFO,
                    tr("This system has no switch to enforce it. StoryLoom simply contains nothing that could connect."),
                    t.muted,
                ),
            };
            ui.label(widgets::text(format!("{icon}  {state}"), 13.0, 500.0, color));
        });
        widgets::section(ui, t, tr("Licences"));
        let mit = tr("StoryLoom is free software under the MIT licence. It is built with these works:");
        ui.label(widgets::text(mit, 13.0, 400.0, t.muted));
        ui.horizontal_wrapped(|ui| {
            for (i, (name, _)) in LICENCES.iter().enumerate() {
                if widgets::secondary(ui, t, "", licence(name)).clicked() {
                    self.licence = Some(i);
                }
            }
        });
    }
}

fn appearance(ui: &mut Ui, t: &Theme, prefs: &mut Prefs) {
    widgets::section(ui, t, tr("Theme"));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        let width = ((ui.available_width() - 28.0) / 3.0).min(160.0);
        for (kind, name) in [
            (ThemeKind::Light, tr("Light##theme")),
            (ThemeKind::Parchment, tr("Parchment##theme")),
            (ThemeKind::Dark, tr("Dark##theme")),
        ] {
            if theme_tile(ui, t, kind, name, width, prefs.theme == kind).clicked() {
                prefs.theme = kind;
            }
        }
    });
    ui.add_space(10.0);
    widgets::section(ui, t, tr("Language of the menus"));
    let mut language = prefs.interface.unwrap_or_default();
    if widgets::language_menu(ui, t, &mut language) {
        prefs.interface = Some(language);
        i18n::set(language);
    }
    let note = tr("A book can be in another language. That is set in the book.");
    ui.label(widgets::text(note, 12.0, 400.0, t.muted));
    ui.add_space(10.0);
    widgets::section(ui, t, tr("Interface size"));
    let sizes = [
        (90, "", tr("Small##size")),
        (100, "", tr("Normal##size")),
        (115, "", tr("Large##size")),
        (130, "", tr("Very large##size")),
    ];
    let mut size = (prefs.scale * 100.0).round() as u32;
    if widgets::choice(ui, t, tr("Interface size"), &mut size, &sizes) {
        prefs.scale = size as f32 / 100.0;
    }
    let note = tr("The size of the text on the page is set under Writing.");
    ui.label(widgets::text(note, 12.0, 400.0, t.muted));
}

/// A small window in the colours of the theme it stands for.
fn theme_tile(ui: &mut Ui, t: &Theme, kind: ThemeKind, name: &str, width: f32, on: bool) -> Response {
    let look = Theme::of(kind);
    let (rect, r) = ui.allocate_exact_size(vec2(width, 118.0), Sense::click());
    let window = rect.with_max_y(rect.bottom() - 26.0);
    let p = ui.painter();
    p.rect_filled(window, 10.0, look.bg);
    let page = Rect::from_center_size(window.center(), vec2(width * 0.62, 64.0));
    p.rect_filled(page, 3.0, look.page);
    p.rect_stroke(page, 3.0, Stroke::new(1.0, look.line), StrokeKind::Inside);
    p.text(page.left_top() + vec2(9.0, 7.0), Align2::LEFT_TOP, "Aa", FontId::new(17.0, serif()), look.ink);
    for (i, part) in [0.8, 0.86, 0.5].into_iter().enumerate() {
        let from = page.left_top() + vec2(9.0, 35.0 + i as f32 * 8.0);
        p.hline(from.x..=from.x + (page.width() - 18.0) * part, from.y, Stroke::new(2.0, look.line));
    }
    p.circle_filled(page.right_top() + vec2(-13.0, 16.0), 4.0, look.accent);
    let ring = if on {
        Stroke::new(2.0, t.accent)
    } else {
        Stroke::new(1.0, if r.hovered() || r.has_focus() { t.faint } else { t.line })
    };
    p.rect_stroke(window, 10.0, ring, StrokeKind::Inside);
    let (weight, color) = if on { (600.0, t.text) } else { (500.0, t.muted) };
    let label = widgets::line(ui, widgets::text(name, 13.0, weight, color), width);
    widgets::paint_line(ui, rect.center().x - label.size().x / 2.0, rect.bottom() - 10.0, label);
    r.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, name));
    r
}

fn writing(ui: &mut Ui, t: &Theme, e: &mut EditorPrefs) {
    preview(ui, t, e);
    ui.add_space(4.0);
    row(ui, t, tr("Font"), |ui| {
        widgets::segmented(
            ui,
            t,
            &mut e.serif,
            &[(true, "", tr("Serif##font")), (false, "", tr("Sans##font without serifs"))],
        );
    });
    slider(ui, t, tr("Text size"), &mut e.size, 13.0..=28.0, 1.0, whole);
    slider(ui, t, tr("Line height"), &mut e.line_height, 1.2..=2.2, 0.05, |v| i18n::decimal(v.into(), 2));
    slider(ui, t, tr("Width of the page"), &mut e.width, 440.0..=960.0, 20.0, whole);
    row(ui, t, tr("Paragraphs"), |ui| {
        let ways = [(true, "", tr("First line indented")), (false, "", tr("Space between##paragraphs"))];
        widgets::choice(ui, t, tr("Paragraphs"), &mut e.indent, &ways);
    });
    ui.add_space(4.0);
    widgets::switch(ui, t, tr("Even right edge, like in a printed book"), &mut e.justify);
    widgets::switch(ui, t, tr("Typewriter mode: the line you write stays in the middle"), &mut e.typewriter);
    widgets::switch(ui, t, tr("Check spelling"), &mut e.spelling);
    let fill = tr("Fill in who is in a scene, and where it is, when the text makes it certain");
    widgets::switch(ui, t, fill, &mut e.fill_in);
}

fn whole(value: f32) -> String {
    widgets::number(value.round() as usize)
}

fn row(ui: &mut Ui, t: &Theme, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(32.0);
        ui.label(widgets::text(label, 13.0, 450.0, t.text));
        ui.with_layout(Layout::right_to_left(Align::Center), add);
    });
}

fn slider(
    ui: &mut Ui,
    t: &Theme,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f64,
    show: impl Fn(f32) -> String,
) {
    row(ui, t, label, |ui| {
        ui.allocate_ui_with_layout(vec2(40.0, 24.0), Layout::right_to_left(Align::Center), |ui| {
            ui.set_width(40.0);
            ui.label(widgets::text(show(*value), 13.0, 500.0, t.muted));
        });
        ui.spacing_mut().slider_width = 220.0;
        let r = ui.add(Slider::new(value, range).step_by(step).show_value(false));
        let now = f64::from(*value);
        r.widget_info(|| WidgetInfo::slider(true, now, label));
    });
}

/// Two paragraphs as they will look on the page.
fn preview(ui: &mut Ui, t: &Theme, e: &EditorPrefs) {
    let frame = Frame::new().fill(t.page).stroke(Stroke::new(1.0, t.line)).corner_radius(10);
    frame.inner_margin(Margin::symmetric(24, 16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = if e.indent { 0.0 } else { e.size * 0.7 };
        let family = if e.serif { serif() } else { FontFamily::Proportional };
        for (i, text) in [
            tr("The key was heavier than it looked, and it fitted nothing."),
            tr("Ela sat down on the lowest step of the lighthouse and laughed."),
        ]
        .into_iter()
        .enumerate()
        {
            let format = TextFormat {
                font_id: FontId::new(e.size, family.clone()),
                color: t.ink,
                line_height: Some(e.size * e.line_height),
                ..Default::default()
            };
            let mut job = LayoutJob { justify: e.justify, ..Default::default() };
            job.append(text, if e.indent && i > 0 { e.size * 1.5 } else { 0.0 }, format);
            ui.label(job);
        }
    });
}

fn book(ui: &mut Ui, cx: &mut Cx, shell: &Shell) {
    let t = cx.theme;
    let series = tree::series(cx.book).is_some();
    if series {
        widgets::section(ui, &t, tr("Name of the series"));
        cx.field(ui, "series title", tr("Untitled series"), |b| Some(&mut b.title));
    }
    let volumes = cx.book.volumes().to_vec();
    if let [volume] = volumes[..] {
        widgets::section(ui, &t, tr("Title"));
        cx.field(ui, "book title", tr("Untitled book"), |b| Some(&mut b.volume_mut(volume).info.title));
        widgets::section(ui, &t, tr("Author"));
        cx.field(ui, "author", tr("Your name"), |b| Some(&mut b.volume_mut(volume).info.author));
    } else {
        books(ui, cx, &volumes);
    }

    widgets::section(ui, &t, tr("Language"));
    let mut language = cx.book.language;
    if widgets::language_menu(ui, &t, &mut language) {
        cx.edit("language", |b| b.language = language);
    }
    let note = tr("Used for spelling, quotation marks, sorting and hyphens.");
    for note in [note, spelling(cx)] {
        ui.label(widgets::text(note, 12.0, 400.0, t.muted));
    }

    widgets::section(ui, &t, tr("Password"));
    ui.horizontal(|ui| {
        let (icon, state, action) = if shell.locked {
            let state = if series {
                tr("This series opens only with its password.")
            } else {
                tr("This book opens only with its password.")
            };
            (icons::LOCK, state, tr("Change or remove…"))
        } else {
            let state = if series {
                tr("Everyone at this computer can open this series.")
            } else {
                tr("Everyone at this computer can open this book.")
            };
            (icons::LOCK_OPEN, state, tr("Set a password…"))
        };
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::secondary(ui, &t, "", action).clicked() {
                cx.commands.push(Command::Password);
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.label(widgets::text(icon, 13.0, 450.0, t.text));
                ui.add(Label::new(widgets::text(state, 13.0, 450.0, t.text)).wrap());
            });
        });
    });

    widgets::section(ui, &t, tr("Words you added to the dictionary"));
    if cx.book.dictionary.is_empty() {
        let hint = tr("None yet. Right-click a marked word in the text to add it.");
        ui.label(widgets::text(hint, 13.0, 400.0, t.muted));
        return;
    }
    let mut words: Vec<String> = cx.book.dictionary.iter().cloned().collect();
    words.sort_by(|a, b| lang::compare(cx.book.language, a, b));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        for word in words {
            let r = widgets::chip(ui, &t, &word, Rgb::PALETTE[9], true);
            if r.on_hover_text(tr("Click to remove")).clicked() {
                cx.edit("remove from dictionary", |b| b.dictionary.remove(&word));
            }
        }
    });
}

/// Title and author of every book of a series.
fn books(ui: &mut Ui, cx: &mut Cx, volumes: &[NodeId]) {
    let t = cx.theme;
    const SIGN: f32 = 34.0;
    const GAP: f32 = 8.0;
    let half = (ui.available_width() - SIGN - GAP) / 2.0;
    ui.add_space(6.0);
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::hover());
    for (name, x) in [(tr("Books"), SIGN), (tr("Author"), SIGN + half + GAP)] {
        let name = widgets::line(ui, widgets::text(name, 12.0, 600.0, t.muted), half);
        widgets::paint_line(ui, head.left() + x, head.center().y, name);
    }
    for (n, id) in volumes.iter().enumerate() {
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        let number = widgets::line(ui, widgets::text((n + 1).to_string(), 12.5, 550.0, t.muted), 16.0);
        widgets::paint_line(ui, row.left(), row.center().y, number);
        let back = Rect::from_center_size(row.left_center() + vec2(21.0, 0.0), vec2(8.0, 24.0));
        volume::spine(ui.painter(), &t, back, t.tint(tree::color_of(cx.book, *id)));

        let title = Rect::from_min_size(row.min + vec2(SIGN, 0.0), vec2(half, row.height()));
        ui.scope_builder(UiBuilder::new().id_salt(("title", id)).max_rect(title), |ui| {
            let hint = tree::stand_in(NodeKind::Volume, Some(n + 1));
            cx.field(ui, "book title", &hint, |b| Some(&mut b.volume_mut(*id).info.title));
        });
        let author = title.translate(vec2(half + GAP, 0.0));
        ui.scope_builder(UiBuilder::new().id_salt(("author", id)).max_rect(author), |ui| {
            cx.field(ui, "author", tr("Your name"), |b| Some(&mut b.volume_mut(*id).info.author));
        });
    }
    ui.add_space(4.0);
}

fn safety(ui: &mut Ui, t: &Theme, on: &mut On, shell: &Shell) {
    let mut place = |ui: &mut Ui, head: &str, path: &Path, body: &str| {
        widgets::section(ui, t, head);
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let name = tr!("Show in folder: {what}", what = head);
                let r = widgets::quiet_named(ui, t, icons::FOLDER_OPEN, tr("Show##verb"), &name, None);
                if r.clicked()
                    && let Err(e) = names::show_in_folder(path)
                {
                    on.command(Command::Say(tr!("The folder could not be opened: {reason}", reason = e)));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    super::file_line(ui, "", path, |s| widgets::text(s, 13.0, 500.0, t.text));
                });
            });
        });
        ui.label(widgets::text(body, 12.5, 400.0, t.muted));
    };
    if let Some(path) = shell.path {
        let body = tr("StoryLoom saves by itself: after every pause, and when you leave the window.");
        place(ui, tr("This book"), path, body);
    }
    if let Some(path) = shell.backups {
        let body = tr(
            "Copies are kept from every ten minutes of the last day, every day of two weeks, every week of half a year and every month.",
        );
        place(ui, tr("Backups"), path, body);
    }
    if let Some(problem) = shell.backup_problem {
        let problem = tr!("The last backup could not be made: {reason}", reason = problem);
        ui.label(widgets::text(problem, 12.5, 500.0, t.danger));
    }
    if shell.path.is_some() {
        ui.add_space(8.0);
        if widgets::secondary(ui, t, icons::HISTORY, tr("Earlier versions…")).clicked() {
            on.command(Command::Versions);
        }
    }
    ui.add_space(10.0);
    let tip = tr(
        "A backup on the same computer does not help when the computer is lost. Copy your book to a memory stick now and then.",
    );
    ui.label(widgets::text(format!("{}  {tip}", icons::HARD_DRIVE), 12.5, 450.0, t.muted));
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable};

    #[test]
    fn arrows_go_through_the_pages() {
        let t = Theme::of(crate::theme::ThemeKind::Light);
        let mut ready = false;
        let show = move |ui: &mut Ui, s: &mut Settings| {
            if std::mem::replace(&mut ready, true) {
                s.pages(ui, &t, None);
            } else {
                crate::theme::install_fonts(ui.ctx());
            }
        };
        let mut h = Harness::new_ui_state(show, Settings::default());
        h.run_steps(3);
        let press = |h: &mut Harness<Settings>, key| {
            h.key_press(key);
            h.run_steps(3);
            h.state().page as u8
        };
        assert!(h.get_by_label("Appearance").is_focused());
        assert_eq!(press(&mut h, Key::ArrowUp), Page::Appearance as u8);
        assert_eq!(press(&mut h, Key::ArrowDown), Page::Writing as u8);
        assert_eq!(press(&mut h, Key::ArrowDown), Page::Safety as u8, "there is no book");
        assert!(h.get_by_label("Safety").is_focused());
    }

    #[test]
    fn every_hyphenation_has_its_licence() {
        let manifest = include_str!("../../../io/Cargo.toml");
        let features = manifest.split("hypher = {").nth(1).unwrap().split_once("features = [").unwrap().1;
        let features = features.split(']').next().unwrap().split(',').map(|f| f.trim().trim_matches('"'));
        let mut on: Vec<_> = features.filter(|f| !["", "alloc"].contains(f)).collect();
        on.sort_unstable();
        // "Czech", an empty line, and where the patterns are from.
        let has =
            HYPHENATION.split("\n\nFile: ").map(|part| part.lines().last().unwrap().to_ascii_lowercase());
        let mut has: Vec<_> = has.collect();
        has.pop();
        assert!(on.len() > 1);
        assert_eq!(on, has, "a language of hypher, and its notice in assets/LICENSE-Hyphenation.txt");
    }
}
