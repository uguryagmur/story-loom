//! Formatting, what the editor shows, and the panels. Buttons that do not fit go into a menu.

use super::{BINDER, INSPECTOR, Scope};
use crate::{
    cx::Cx,
    editor::{Action, Editor, NOTE_KEY, SIGN, State, table_menu},
    filter_bar::submenu,
    i18n::{msg, tr},
    icons, images, mirror,
    theme::mix,
    widgets,
};
use eframe::egui::{self, *};
use loom_core::{Align, AssetId, Highlight, ParaKind, Screen, Style};

/// Width of a tool with the gap after it.
const TOOL: f32 = 32.0;

/// Buttons of the toolbar that act on the text.
#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Style(Style),
    Align,
    Highlight,
    Comment,
    Break,
    Image,
    Footnote,
    Table,
}

/// In the order on screen, with the rank by which they keep their place when it gets narrow.
const TOOLS: [(Tool, u8); 12] = [
    (Tool::Style(Style::BOLD), 0),
    (Tool::Style(Style::ITALIC), 1),
    (Tool::Style(Style::UNDERLINE), 4),
    (Tool::Style(Style::STRIKE), 10),
    (Tool::Style(Style::SMALL_CAPS), 11),
    (Tool::Align, 6),
    (Tool::Highlight, 3),
    (Tool::Comment, 2),
    (Tool::Footnote, 7),
    (Tool::Break, 5),
    (Tool::Image, 8),
    (Tool::Table, 9),
];

/// What the toolbar changes besides the text.
pub struct Switches {
    pub binder: bool,
    pub inspector: bool,
    pub split: bool,
    pub scope: Scope,
}

/// How much of the toolbar has room. The formatting tools go into a menu first, then the choice
/// of what is shown gets smaller, and the paragraph style last.
struct Room {
    scope: Shape,
    kinds: Shape,
    tools: usize,
}
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    /// All options side by side.
    Open,
    /// The chosen one, with the others in a menu.
    Named,
    Icon,
}
const DIVIDER: f32 = 9.0;

/// How wide the choices are. The names are longer in some languages.
#[derive(Clone, Copy)]
struct Widths {
    scope: f32,
    scope_named: f32,
    kinds: f32,
}
impl Widths {
    fn of(ui: &Ui) -> Self {
        let width = |label, size, weight| {
            widgets::line(ui, widgets::text(tr(label), size, weight, Color32::PLACEHOLDER), 180.0).size().x
        };
        let widest = |labels: &mut dyn Iterator<Item = &'static str>| {
            labels.map(|l| width(l, 13.0, 500.0)).fold(0.0, f32::max)
        };
        let padding = 2.0 * ui.spacing().button_padding.x;
        let open: f32 = SCOPES.iter().map(|s| width(s.1, 12.5, 600.0) + padding + 2.0).sum();
        Self {
            scope: (open + 10.0).max(236.0),
            scope_named: (widest(&mut SCOPES.iter().map(|s| s.1)) + 60.0).max(128.0),
            kinds: (widest(&mut KINDS.iter().map(|k| k.2)) + 38.0).max(116.0),
        }
    }
}

impl Room {
    fn new(width: f32, widths: Widths) -> Self {
        // Three switches, two lines and the space before the scope.
        let rest = width - 3.0 * TOOL - 2.0 * (DIVIDER + 2.0) - 8.0;
        let of = |scope, kinds| {
            let scope_width = match scope {
                Shape::Open => widths.scope,
                Shape::Named => widths.scope_named,
                Shape::Icon => TOOL,
            };
            let kinds_width = if kinds == Shape::Icon { TOOL } else { widths.kinds };
            let fit = ((rest - scope_width - kinds_width) / TOOL).max(0.0) as usize;
            // The menu needs a place itself.
            let tools = if fit >= TOOLS.len() { TOOLS.len() } else { fit.saturating_sub(1) };
            Self { scope, kinds, tools }
        };
        let steps =
            [(Shape::Open, Shape::Named, 3), (Shape::Named, Shape::Named, 2), (Shape::Icon, Shape::Named, 2)];
        let fits = |(scope, kinds, least)| Some(of(scope, kinds)).filter(|r| r.tools >= least);
        steps.into_iter().find_map(fits).unwrap_or_else(|| of(Shape::Icon, Shape::Icon))
    }
}

pub fn ui(ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, has_text: bool, on: &mut Switches) {
    let t = cx.theme;
    let state = editor.state(cx);
    ui.spacing_mut().item_spacing.x = TOOL - 30.0;
    let row = vec2(ui.available_width(), 36.0);
    let widths = Widths::of(ui);
    let room = Room::new(row.x, widths);
    ui.allocate_ui_with_layout(row, egui::Layout::left_to_right(egui::Align::Center), |ui| {
        if widgets::tool(
            ui,
            &t,
            icons::PANEL_LEFT,
            tr("Binder##the list of chapters and scenes at the side"),
            Some(BINDER),
            on.binder,
        )
        .clicked()
        {
            on.binder = !on.binder;
        }
        divider(ui, &t);
        ui.add_enabled_ui(has_text, |ui| {
            kinds(ui, cx, editor, &state, room.kinds, widths.kinds);
            divider(ui, &t);
            for (tool, _) in TOOLS.iter().filter(|(_, rank)| (*rank as usize) < room.tools) {
                button(ui, cx, editor, &state, *tool);
            }
            if room.tools < TOOLS.len() {
                let more = widgets::icon_button(ui, &t, icons::ELLIPSIS, tr("More formatting"), false);
                widgets::menu(&more, 210.0, |ui| {
                    for (tool, _) in TOOLS.iter().filter(|(_, rank)| *rank as usize >= room.tools) {
                        items(ui, cx, editor, &state, *tool);
                    }
                });
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let r = widgets::tool(
                ui,
                &t,
                icons::PANEL_RIGHT,
                tr("Inspector##the panel with the details of a scene"),
                Some(INSPECTOR),
                on.inspector,
            );
            if r.clicked() {
                on.inspector = !on.inspector;
            }
            if widgets::icon_button(ui, &t, icons::COLUMNS_2, tr("Show something beside it"), on.split)
                .clicked()
            {
                on.split = !on.split;
            }
            ui.add_space(8.0);
            scope(ui, &t, room.scope, widths, &mut on.scope);
        });
    });
}

fn divider(ui: &mut Ui, t: &crate::theme::Theme) {
    let (rect, _) = ui.allocate_exact_size(vec2(DIVIDER, 30.0), Sense::hover());
    ui.painter().vline(rect.center().x, rect.shrink2(vec2(0.0, 7.0)).y_range(), Stroke::new(1.0, t.line));
}

const SCOPES: [(Scope, &str); 3] = [
    (Scope::Scene, msg!("Scene##show only this scene in the editor")),
    (Scope::Chapter, msg!("Chapter##show all scenes of the chapter in the editor")),
    (Scope::Book, msg!("Whole book##all scenes one after the other")),
];

fn scope(ui: &mut Ui, t: &crate::theme::Theme, shape: Shape, widths: Widths, scope: &mut Scope) {
    let all = SCOPES.map(|(scope, name)| (scope, "", tr(name)));
    if shape == Shape::Open {
        // `right_to_left` would turn the options round.
        let size = vec2(widths.scope - 4.0, 36.0);
        ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            widgets::segmented(ui, t, scope, &all);
        });
        return;
    }
    let label = all.iter().find(|o| o.0 == *scope).map_or("", |o| o.2);
    let r = if shape == Shape::Icon {
        widgets::icon_button(
            ui,
            t,
            icons::EYE,
            &tr!("Show: {choice}##a scene, its chapter or the whole book", choice = label),
            false,
        )
    } else {
        widgets::dropdown(
            ui,
            t,
            icons::EYE,
            tr("Show##which text is in the editor"),
            label,
            widths.scope_named - 4.0,
        )
    };
    widgets::menu(&r, 160.0, |ui| {
        for (option, _, label) in all {
            let icon = if option == *scope { icons::CHECK } else { "" };
            if widgets::menu_choice(ui, t, icon, label, option == *scope).clicked() {
                *scope = option;
            }
        }
    });
}

const KINDS: [(ParaKind, &str, &str); 7] = [
    (ParaKind::Body, icons::PILCROW, msg!("Body text")),
    (ParaKind::Heading(1), icons::HEADING_1, msg!("Heading 1")),
    (ParaKind::Heading(2), icons::HEADING_2, msg!("Heading 2")),
    (ParaKind::Heading(3), icons::HEADING_3, msg!("Heading 3")),
    (ParaKind::Quote, icons::QUOTE, msg!("Quote##paragraph style")),
    (ParaKind::Bullet, icons::LIST, msg!("Bullet list")),
    (ParaKind::Numbered, icons::LIST_ORDERED, msg!("Numbered list")),
];

/// Apart from the others, so that they are in nobody's way who writes a novel.
const SCREENS: [(Screen, &str); 6] = [
    (Screen::Scene, msg!("Scene heading##paragraph style of a screenplay")),
    (Screen::Action, msg!("Action##paragraph style of a screenplay")),
    (Screen::Character, msg!("Name##of who speaks, paragraph style of a screenplay")),
    (Screen::Parenthetical, msg!("Parenthetical##how something is said, paragraph style of a screenplay")),
    (Screen::Dialogue, msg!("Dialogue##paragraph style of a screenplay")),
    (Screen::Transition, msg!("Transition##paragraph style of a screenplay")),
];

fn kinds(ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, state: &State, shape: Shape, width: f32) {
    let t = cx.theme;
    let all = KINDS.map(|(kind, icon, name)| (kind, icon, tr(name)));
    let now = all.iter().find(|k| k.0 == state.kind);
    let screen = SCREENS.iter().find(|s| ParaKind::Screen(s.0) == state.kind).map(|s| tr(s.1));
    let label = now.map(|k| k.2).or(screen).unwrap_or(tr("Style##of a paragraph"));
    let r = if shape == Shape::Icon {
        let hint = tr!("Paragraph style: {style}", style = label);
        widgets::icon_button(ui, &t, now.map_or(icons::PILCROW, |k| k.1), &hint, false)
    } else {
        widgets::dropdown(ui, &t, "", tr("Paragraph style"), label, width - 4.0)
    };
    widgets::menu(&r, 180.0, |ui| {
        for (kind, icon, label) in all {
            if widgets::menu_choice(ui, &t, icon, label, state.kind == kind).clicked() {
                editor.apply(cx, Action::Kind(kind));
            }
        }
        widgets::menu_line(ui, &t);
        Frame::new().inner_margin(Margin { left: 10, ..Margin::ZERO }).show(ui, |ui| {
            widgets::section(ui, &t, tr("Screenplay"));
        });
        for (screen, label) in SCREENS {
            let kind = ParaKind::Screen(screen);
            if widgets::menu_choice(ui, &t, "", tr(label), state.kind == kind).clicked() {
                editor.apply(cx, Action::Kind(kind));
            }
        }
    });
}

/// Icon, name and shortcut. The editor itself handles the keys.
fn looks(tool: Tool) -> (&'static str, &'static str, Option<KeyboardShortcut>) {
    let command = |key| Some(KeyboardShortcut::new(Modifiers::COMMAND, key));
    match tool {
        Tool::Style(Style::BOLD) => (icons::BOLD, tr("Bold"), command(Key::B)),
        Tool::Style(Style::ITALIC) => (icons::ITALIC, tr("Italic"), command(Key::I)),
        Tool::Style(Style::UNDERLINE) => (icons::UNDERLINE, tr("Underline"), command(Key::U)),
        Tool::Style(Style::STRIKE) => (icons::STRIKETHROUGH, tr("Strikethrough"), None),
        Tool::Style(_) => (icons::CASE_SENSITIVE, tr("Small caps"), None),
        Tool::Align => (icons::ALIGN_JUSTIFY, tr("Alignment"), None),
        Tool::Highlight => (icons::HIGHLIGHTER, tr("Highlight##mark words with a colour"), None),
        Tool::Comment => {
            (icons::MESSAGE_SQUARE_PLUS, tr("Comment##button that adds one to the selected words"), None)
        }
        Tool::Break => (icons::SEPARATOR_HORIZONTAL, tr("Scene break"), None),
        Tool::Image => (icons::IMAGE_PLUS, tr("Image…"), None),
        Tool::Footnote => (SIGN, tr("Footnote##button that adds one"), Some(NOTE_KEY)),
        Tool::Table => (icons::TABLE_2, tr("Table##button that adds one"), None),
    }
}

const ALIGNS: [(Align, &str, &str); 4] = [
    (Align::Auto, icons::ALIGN_JUSTIFY, msg!("Automatic##alignment of a paragraph, as set for the book")),
    (Align::Left, icons::TEXT_ALIGN_START, msg!("Left##alignment of a paragraph")),
    (Align::Center, icons::TEXT_ALIGN_CENTER, msg!("Centred##alignment of a paragraph")),
    (Align::Right, icons::TEXT_ALIGN_END, msg!("Right##alignment of a paragraph")),
];
/// Left stays left in a mirrored window, which turns these icons round.
fn align_icon(align: Align, mirrored: bool) -> &'static str {
    let seen = match align {
        Align::Left if mirrored => Align::Right,
        Align::Right if mirrored => Align::Left,
        other => other,
    };
    ALIGNS.iter().find(|a| a.0 == seen).map_or(icons::ALIGN_JUSTIFY, |a| a.1)
}
const HIGHLIGHTS: [(Highlight, &str); 4] = [
    (Highlight::Yellow, msg!("Yellow##colour of the text marker")),
    (Highlight::Green, msg!("Green##colour of the text marker")),
    (Highlight::Blue, msg!("Blue##colour of the text marker")),
    (Highlight::Pink, msg!("Pink##colour of the text marker")),
];

fn button(ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, state: &State, tool: Tool) {
    let t = cx.theme;
    let (mut icon, name, shortcut) = looks(tool);
    let on = match tool {
        Tool::Style(s) => state.style.has(s),
        Tool::Align => {
            icon = align_icon(state.align, mirror::on());
            state.align != Align::Auto
        }
        Tool::Highlight => state.highlight.is_some(),
        _ => false,
    };
    let on = on || (tool == Tool::Table && editor.in_table(cx).is_some());
    let r = ui
        .add_enabled_ui(enabled(cx, editor, state, tool), |ui| {
            widgets::tool(ui, &t, icon, name, shortcut, on)
        })
        .inner;
    match tool {
        Tool::Align => widgets::menu(&r, 160.0, |ui| aligns(ui, cx, editor, state)),
        Tool::Highlight => widgets::menu(&r, 150.0, |ui| highlights(ui, cx, editor, state)),
        Tool::Table if editor.in_table(cx).is_some() => widgets::menu(&r, 250.0, |ui| table(ui, cx, editor)),
        Tool::Table => widgets::menu(&r, SQUARE * COLUMNS as f32, |ui| table(ui, cx, editor)),
        _ if r.clicked() => apply(cx, editor, tool),
        _ => {}
    }
}

/// The same tool inside the menu of what did not fit.
fn items(ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, state: &State, tool: Tool) {
    let t = cx.theme;
    let (icon, name, shortcut) = looks(tool);
    match tool {
        Tool::Align | Tool::Highlight | Tool::Table => {
            ui.add_enabled_ui(enabled(cx, editor, state, tool), |ui| {
                submenu(ui, &t, icon, name, |ui| match tool {
                    Tool::Align => aligns(ui, cx, editor, state),
                    Tool::Highlight => highlights(ui, cx, editor, state),
                    _ => table(ui, cx, editor),
                });
            });
        }
        Tool::Style(s) if state.style.has(s) => {
            if widgets::menu_choice(ui, &t, icon, name, true).clicked() {
                apply(cx, editor, tool);
            }
        }
        _ => {
            let enabled = enabled(cx, editor, state, tool);
            let r = ui.add_enabled_ui(enabled, |ui| widgets::menu_item(ui, &t, icon, name, shortcut));
            if r.inner.clicked() {
                apply(cx, editor, tool);
            }
        }
    }
}

fn enabled(cx: &Cx, editor: &Editor, state: &State, tool: Tool) -> bool {
    match tool {
        Tool::Comment => state.has_selection,
        // A caption has no footnotes.
        Tool::Footnote => {
            let caption = matches!(state.kind, ParaKind::Image(_) | ParaKind::Table | ParaKind::SceneBreak);
            editor.can(Action::Footnote) && !caption
        }
        Tool::Table => editor.in_table(cx).is_some() || editor.can(Action::Table(1, 1)),
        Tool::Break => editor.can(Action::SceneBreak),
        Tool::Image => editor.can(Action::Image(AssetId(0))),
        _ => true,
    }
}

const COLUMNS: usize = 8;
const ROWS: usize = 6;
const SQUARE: f32 = 23.0;

/// Squares to choose the size of a new table, or what can be done with the one she is in.
fn table(ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
    let t = cx.theme;
    if let Some((table, cell)) = editor.in_table(cx) {
        if let Some(change) = table_menu(ui, cx, &table, cell, cx.book.language.rtl()) {
            editor.apply(cx, Action::InTable(change));
            ui.close();
        }
        return;
    }
    let size = vec2(SQUARE * COLUMNS as f32, SQUARE * ROWS as f32);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let square = |row: usize, column: usize| {
        let at = rect.min + vec2(column as f32, row as f32) * SQUARE;
        Rect::from_min_size(at, Vec2::splat(SQUARE))
    };
    let mut over = None;
    for (row, column) in (0..ROWS).flat_map(|r| (0..COLUMNS).map(move |c| (r, c))) {
        let r = ui.interact(square(row, column), ui.scope_id().with(("square", row, column)), Sense::click());
        let name = tr!("Table: {columns} × {rows}##columns and rows", columns = column + 1, rows = row + 1);
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
        if r.hovered() || r.has_focus() {
            over = Some((row, column));
        }
        if r.clicked() {
            editor.apply(cx, Action::Table(row + 1, column + 1));
            ui.close();
        }
    }
    for (row, column) in (0..ROWS).flat_map(|r| (0..COLUMNS).map(move |c| (r, c))) {
        let on = over.is_some_and(|(r, c)| row <= r && column <= c);
        let (fill, line) = if on { (t.selection, t.accent) } else { (Color32::TRANSPARENT, t.line) };
        let place = square(row, column).shrink(2.0);
        ui.painter().rect(place, 3.0, fill, Stroke::new(1.0, line), StrokeKind::Inside);
    }
    let label = match over {
        Some((r, c)) => {
            tr!("{columns} × {rows}##size of a table, columns and rows", columns = c + 1, rows = r + 1)
        }
        None => tr("Columns × rows").into(),
    };
    ui.vertical_centered(|ui| ui.label(widgets::text(label, 12.0, 500.0, t.muted)));
}

fn aligns(ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, state: &State) {
    for (align, _, name) in ALIGNS {
        if widgets::menu_choice(
            ui,
            &cx.theme,
            align_icon(align, mirror::on()),
            tr(name),
            state.align == align,
        )
        .clicked()
        {
            editor.apply(cx, Action::Align(align));
            ui.close();
        }
    }
}

fn highlights(ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, state: &State) {
    let t = cx.theme;
    for (color, name) in HIGHLIGHTS {
        let on = state.highlight == Some(color);
        // The marker colour itself is too soft for a small dot.
        let dot = mix(t.highlight(color), t.text, 0.25);
        if widgets::menu_color(ui, &t, dot, tr(name), on).clicked() {
            editor.apply(cx, Action::Highlight(Some(color)));
            ui.close();
        }
    }
    if widgets::menu_item(ui, &t, icons::X, tr("None##no colour of the text marker"), None).clicked() {
        editor.apply(cx, Action::Highlight(None));
        ui.close();
    }
}

fn apply(cx: &mut Cx, editor: &mut Editor, tool: Tool) {
    match tool {
        Tool::Style(s) => editor.apply(cx, Action::Toggle(s)),
        Tool::Comment => editor.apply(cx, Action::Comment),
        Tool::Break => editor.apply(cx, Action::SceneBreak),
        Tool::Image => {
            let dialog = rfd::FileDialog::new().add_filter(tr("Images"), &["png", "jpg", "jpeg"]);
            if let Some(path) = dialog.set_title(tr("Choose an image")).pick_file() {
                let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                match std::fs::read(&path) {
                    Ok(bytes) => add_image(cx, editor, &name, bytes),
                    Err(e) => cx.say(tr!("The image could not be read: {error}", error = e)),
                }
            }
        }
        Tool::Footnote => editor.apply(cx, Action::Footnote),
        Tool::Align | Tool::Highlight | Tool::Table => {}
    }
}

fn add_image(cx: &mut Cx, editor: &mut Editor, name: &str, bytes: Vec<u8>) {
    let Some((bytes, mime)) = images::prepare(bytes) else {
        return cx.say(tr("Only PNG and JPEG images can be added, and this file is neither or damaged."));
    };
    let id = cx.edit("add image", |b| b.add_asset(name, mime, bytes.into()));
    editor.apply(cx, Action::Image(id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cx::Command, prefs::Prefs, sample, session::Session, theme::Theme};

    fn add(session: &mut Session, name: &str, bytes: Vec<u8>) -> Vec<Command> {
        let mut commands = vec![];
        let mut cx = Cx {
            book: &mut session.book,
            history: &mut session.history,
            revision: &mut session.revision,
            counts: &mut session.counts,
            images: &mut session.images,
            speller: &session.speller,
            prefs: &mut Prefs::default(),
            theme: Theme::of(Default::default()),
            nav: &mut session.nav,
            commands: &mut commands,
        };
        add_image(&mut cx, &mut Editor::default(), name, bytes);
        commands
    }

    #[test]
    fn left_is_left_in_a_mirrored_window() {
        let icons = |mirrored| [Align::Left, Align::Right].map(|a| align_icon(a, mirrored));
        assert_eq!(icons(false), [icons::TEXT_ALIGN_START, icons::TEXT_ALIGN_END]);
        assert_eq!(icons(true), [icons::TEXT_ALIGN_END, icons::TEXT_ALIGN_START]);
    }

    #[test]
    fn only_working_images_get_into_the_book() {
        let mut s = Session::new(sample::book(), None, None);
        let before = s.book.assets.len();
        for broken in [vec![], b"not an image".to_vec(), b"\x89PNG\r\n\x1a\n".to_vec()] {
            assert!(matches!(add(&mut s, "x.png", broken)[..], [Command::Say(_)]));
        }
        assert!(s.book.assets.len() == before && !s.unsaved());
        let mut png = std::io::Cursor::new(vec![]);
        image::RgbaImage::new(2, 2).write_to(&mut png, image::ImageFormat::Png).unwrap();
        assert!(add(&mut s, "ışık.png", png.into_inner()).is_empty());
        let asset = s.book.assets.values().last().unwrap();
        assert_eq!((asset.name.as_str(), asset.mime.as_str()), ("ışık.png", "image/png"));
    }
}
