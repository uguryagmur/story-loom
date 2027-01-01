//! The copy of a book for an editor: its chapters, the text with her marked changes, and the way
//! back to the author. Nothing else of StoryLoom can be reached from here.

use crate::{
    app::{
        bars::{self, SaveState},
        keys::{REDO, UNDO, ZOOM_IN, ZOOM_OUT},
    },
    cx::{Command, Cx},
    dialogs::{buttons, file_line, question},
    editor::{
        Editor, Layout as Page, place,
        remarks::{order, scene_of},
    },
    i18n::{count, number, tr},
    icons,
    theme::{Theme, ThemeKind},
    tree, widgets,
};
use eframe::egui::{epaint::TextShape, *};
use loom_core::{NodeId, NodeKind, Part, Pos, TextRef, TrackedChange};
use std::path::{Path, PathBuf};

/// What the editor asks the app for.
pub enum Wish {
    /// Everything into the file now.
    Finish,
    WhyNotSaved,
    ShowFile(PathBuf),
}

/// The file of the copy, for the bar and the last dialog.
pub struct File<'a> {
    pub path: Option<&'a Path>,
    pub state: &'a SaveState,
    /// Everything is in it.
    pub safe: bool,
}

/// A line of the list: a chapter, a part, or scenes that stand in neither.
struct Entry {
    id: NodeId,
    name: String,
    depth: usize,
    part: bool,
    scenes: Vec<NodeId>,
    changes: usize,
}

#[derive(Default)]
pub struct EditorialView {
    /// Of which revision the lists are.
    made: Option<u64>,
    entries: Vec<Entry>,
    /// All changes of the book, as one reads them.
    changes: Vec<(TextRef, TrackedChange)>,
    /// The dialog that says what to do with the file.
    finished: bool,
}

/// Where a place is among all changes: the scene, then as one reads.
type Spot = (usize, (Pos, Option<Part>, Pos));

/// How far the name of the editor repeats across and down.
const NAMES: Vec2 = vec2(270.0, 150.0);

impl EditorialView {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor, file: &File) -> Option<Wish> {
        self.read(cx);
        // Undo may lead to another chapter.
        if let Some(scene) = place::wanted(ui.ctx()).and_then(|(at, _)| scene_of(at)) {
            cx.nav.node = Some(scene);
        }
        editor.zoom_by_hand(ui, cx);
        let mut wish = self.bar(ui, cx, file);
        self.tools(ui, cx, editor);
        self.chapters(ui, cx, editor);
        self.page(ui, cx, editor);
        if self.finished {
            wish = self.dialog(ui.ctx(), cx, file).or(wish);
        }
        wish
    }

    fn read(&mut self, cx: &Cx) {
        if self.made == Some(*cx.revision) {
            return;
        }
        self.made = Some(*cx.revision);
        self.changes = cx.book.tracked_changes();
        self.entries.clear();
        let rows = tree::rows(cx.book);
        let mut path: Vec<usize> = vec![];
        for row in &rows {
            path.truncate(row.depth);
            if row.kind != NodeKind::Scene {
                path.push(self.entries.len());
                let name = tree::name(cx.book, row.id, row.number);
                let part = row.kind != NodeKind::Chapter;
                let (id, depth) = (row.id, row.depth);
                self.entries.push(Entry { id, name, depth, part, scenes: vec![], changes: 0 });
                continue;
            }
            let of = |at: &TextRef| scene_of(*at) == Some(row.id);
            let changes = self.changes.iter().filter(|c| of(&c.0)).count();
            let entry = match path.last() {
                Some(i) => &mut self.entries[*i],
                None => {
                    let name = tr("Without a chapter").to_owned();
                    if self.entries.last().is_none_or(|e| e.scenes.first() != Some(&e.id)) {
                        let (id, depth) = (row.id, 0);
                        self.entries.push(Entry { id, name, depth, part: false, scenes: vec![], changes: 0 });
                    }
                    self.entries.last_mut().expect("it was just put there if there was none")
                }
            };
            entry.scenes.push(row.id);
            entry.changes += changes;
        }
    }

    /// The chapter on the page: the one with the selected scene, or else the first with words.
    fn open(&self, cx: &Cx) -> Option<&Entry> {
        let node = cx.nav.node;
        let chosen = self
            .entries
            .iter()
            .find(|e| !e.scenes.is_empty() && node.is_some_and(|n| e.id == n || e.scenes.contains(&n)));
        chosen.or_else(|| self.entries.iter().find(|e| !e.scenes.is_empty()))
    }

    // --- the bars --------------------------------------------------------------------------

    fn bar(&mut self, ui: &mut Ui, cx: &mut Cx, file: &File) -> Option<Wish> {
        let t = cx.theme;
        let mut wish = None;
        let frame = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(16, 9));
        Panel::top("editorial-top").frame(frame).show_separator_line(false).show(ui, |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::primary(ui, &t, icons::CHECK, tr("Finish and send back")).clicked() {
                    self.finished = true;
                    wish = Some(Wish::Finish);
                }
                ui.add_space(8.0);
                if bars::save_state(ui, cx, file.state) {
                    wish = Some(Wish::WhyNotSaved);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    if widgets::icon_button(ui, &t, icons::LIBRARY, tr("All books"), false).clicked() {
                        cx.commands.push(Command::CloseBook);
                    }
                    let volume = cx.book.first();
                    let title = tree::name(cx.book, volume, None);
                    let author = cx.book.volume(volume).info.author.trim().to_owned();
                    let room = ui.available_width() - 12.0;
                    let share = if author.is_empty() { room } else { room * 0.62 };
                    let title_line = widgets::line(ui, widgets::title(&title, 17.0, t.text), share);
                    let (rect, r) = ui.allocate_exact_size(vec2(room, 34.0), Sense::hover());
                    let y = rect.center().y;
                    let x = widgets::paint_line(ui, rect.left() + 4.0, y, title_line) + 12.0;
                    let by = widgets::text(&author, 13.0, 450.0, t.muted);
                    let by = widgets::line(ui, by, rect.right() - x);
                    widgets::paint_line(ui, x, y + 1.0, by);
                    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, &title));
                    r.on_hover_text(if author.is_empty() { title } else { format!("{title}\n{author}") });
                });
            });
        });
        wish
    }

    /// Below the title: whose copy it is, the changes, and how the page looks.
    fn tools(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        let t = cx.theme;
        let frame =
            Frame::new().fill(t.panel).inner_margin(Margin { left: 16, right: 16, top: 0, bottom: 7 });
        Panel::top("editorial-tools").frame(frame).show(ui, |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let kinds = [
                    (ThemeKind::Light, icons::SUN),
                    (ThemeKind::Parchment, icons::SCROLL),
                    (ThemeKind::Dark, icons::MOON),
                ];
                let now = kinds.iter().position(|k| k.0 == t.kind).unwrap_or(0);
                if widgets::icon_button(ui, &t, kinds[now].1, tr("Change theme"), false).clicked() {
                    cx.prefs.theme = kinds[(now + 1) % 3].0;
                }
                let steps = [
                    (icons::ZOOM_IN, tr("Larger text"), ZOOM_IN, true),
                    (icons::ZOOM_OUT, tr("Smaller text"), ZOOM_OUT, false),
                ];
                for (icon, name, key, larger) in steps {
                    let prefs = &mut cx.prefs.editor;
                    ui.add_enabled_ui(prefs.can_step(larger), |ui| {
                        if widgets::tool(ui, &t, icon, name, Some(key), false).clicked() {
                            prefs.step_zoom(larger);
                        }
                    });
                }
                divider(ui, &t);
                self.change_tools(ui, cx, editor);
                divider(ui, &t);
                for (icon, name, key, label, command) in [
                    (icons::REDO_2, tr("Redo"), REDO, cx.history.redo_label(), Command::Redo),
                    (icons::UNDO_2, tr("Undo"), UNDO, cx.history.undo_label(), Command::Undo),
                ] {
                    ui.add_enabled_ui(label.is_some(), |ui| {
                        if widgets::tool(ui, &t, icon, name, Some(key), false).clicked() {
                            cx.commands.push(command);
                        }
                    });
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let words = match editor_name(cx) {
                        "" => tr("Editing copy").to_owned(),
                        name => tr!("Editing copy for {editor}", editor = name),
                    };
                    let words = widgets::text(format!("{}  {words}", icons::PEN_LINE), 12.5, 500.0, t.muted);
                    ui.add(Label::new(words).selectable(false).truncate());
                });
            });
        });
    }

    fn change_tools(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        let t = cx.theme;
        let here = editor.place();
        let mine = here.and_then(|(at, pos)| {
            self.changes.iter().find(|(text, c)| *text == at && c.range.start <= pos && pos <= c.range.end)
        });
        ui.add_enabled_ui(mine.is_some(), |ui| {
            let name = tr("Undo this change");
            // In a narrow window the words make room for the name of the copy.
            let label = if ui.ctx().content_rect().width() < 1000.0 { "" } else { name };
            let r = widgets::quiet_named(ui, &t, icons::X, label, name, None);
            if let Some((at, change)) = mine.filter(|_| r.clicked()) {
                editor.take_back(cx, *at, &change.range);
            }
        });
        let count = self.changes.len();
        ui.add_enabled_ui(count > 0, |ui| {
            if widgets::icon_button(ui, &t, icons::CHEVRON_DOWN, tr("Next change"), false).clicked() {
                self.go(cx, editor, true);
            }
            if widgets::icon_button(ui, &t, icons::CHEVRON_UP, tr("Previous change"), false).clicked() {
                self.go(cx, editor, false);
            }
        });
        let words = count!(count, "{n} change", "{n} changes");
        let color = if count > 0 { t.danger } else { t.muted };
        ui.add(Label::new(widgets::text(words, 12.5, 600.0, color)).selectable(false));
    }

    /// Goes to the next change or the one before, and round at the ends of the book.
    fn go(&self, cx: &mut Cx, editor: &mut Editor, forward: bool) {
        let scenes = cx.book.scenes();
        let spot = |at: TextRef, pos: Pos| -> Option<Spot> {
            let scene = scene_of(at)?;
            let text = &cx.book.get(scene)?.text;
            Some((scenes.iter().position(|s| *s == scene)?, order(text, at, pos)))
        };
        let here = editor.place().and_then(|(at, pos)| spot(at, pos));
        let mut ends: Vec<(Spot, TextRef, Pos)> = self
            .changes
            .iter()
            .filter_map(|(at, c)| Some((spot(*at, c.range.end)?, *at, c.range.end)))
            .collect();
        ends.sort_by_key(|e| e.0);
        let to = match here {
            Some(here) if forward => ends.iter().find(|e| e.0 > here),
            Some(here) => ends.iter().rev().find(|e| e.0 < here),
            None => None,
        };
        let Some((_, at, pos)) = to.or(if forward { ends.first() } else { ends.last() }) else { return };
        cx.nav.node = scene_of(*at);
        editor.finish(cx);
        editor.select(*at, *pos..*pos);
    }

    // --- chapters and page -----------------------------------------------------------------

    fn chapters(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        let t = cx.theme;
        let open = self.open(cx).map(|e| e.id);
        let width = if ui.ctx().content_rect().width() < 1000.0 { 190.0 } else { 240.0 };
        widgets::side(&t, Panel::left("editorial-chapters"), width).show(ui, |ui| {
            widgets::section(ui, &t, tr("Chapters"));
            ui.add_space(4.0);
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let mut chosen = None;
                for (i, entry) in self.entries.iter().enumerate() {
                    if line(ui, &t, entry, open == Some(entry.id)) {
                        // A part without words of its own begins with its first chapter.
                        chosen = self.entries[i..].iter().find_map(|e| e.scenes.first()).copied();
                    }
                }
                if let Some(scene) = chosen {
                    editor.finish(cx);
                    cx.nav.node = Some(scene);
                    editor.select(TextRef::Scene(scene), Pos::default()..Pos::default());
                }
            });
        });
    }

    fn page(&mut self, ui: &mut Ui, cx: &mut Cx, editor: &mut Editor) {
        let t = cx.theme;
        let texts: Vec<_> =
            self.open(cx).map(|e| e.scenes.iter().copied().map(TextRef::Scene).collect()).unwrap_or_default();
        CentralPanel::no_frame().frame(Frame::new().fill(t.bg)).show(ui, |ui| {
            if texts.is_empty() {
                let body = tr("The author has sent a copy without any text. Ask for another one.");
                widgets::empty(ui, &t, icons::BOOK_OPEN, tr("There is nothing to read here"), body, None);
                return;
            }
            let area = ui.max_rect();
            editor.show(ui, cx, &texts, Page::Page);
            watermark(ui, &t, area, editor_name(cx));
            if !ui.input(|i| i.focused) {
                plate(ui.ctx(), &t, area);
            }
        });
    }

    // --- sending it back -------------------------------------------------------------------

    fn dialog(&mut self, ctx: &Context, cx: &Cx, file: &File) -> Option<Wish> {
        let t = cx.theme;
        let mut wish = None;
        let mut stays = true;
        let author = cx.book.volume(cx.book.first()).info.author.trim();
        let shown = question(ctx, "editorial-finished", 460.0, |ui| {
            let (head, body) = match (file.safe, file.state) {
                (true, _) if author.is_empty() => {
                    (tr("Your changes are saved"), tr("Send this file to the author:").to_owned())
                }
                (true, _) => {
                    (tr("Your changes are saved"), tr!("Send this file to {author}:", author = author))
                }
                (false, SaveState::NotSaved { why }) => {
                    (tr("Your changes are not saved yet"), tr!("Not saved: {why}", why = why))
                }
                (false, _) => (tr("Saving…"), tr("This takes a moment.").to_owned()),
            };
            ui.label(widgets::title(head, 20.0, t.text));
            ui.label(widgets::text(body, 13.5, 400.0, t.muted));
            if let Some(path) = file.path.filter(|_| file.safe) {
                widgets::card(&t).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    file_line(ui, icons::LOCK, path, |s| widgets::text(s, 13.0, 550.0, t.text));
                });
                let n = self.changes.len();
                let words = match n {
                    0 => tr("There are no changes in it yet.").to_owned(),
                    _ => count!(n, "{n} change is marked in it.", "{n} changes are marked in it."),
                };
                ui.label(widgets::text(words, 13.5, 500.0, t.text));
                let how = tr(
                    "It opens only with the password, so you can send it by e-mail. The author knows the password; do not write it into the same message.",
                );
                ui.label(widgets::text(how, 13.0, 400.0, t.muted));
            }
            buttons(ui, |ui| {
                let path = file.path.filter(|_| file.safe);
                ui.add_enabled_ui(path.is_some(), |ui| {
                    if widgets::primary(ui, &t, icons::FOLDER_OPEN, tr("Show in folder")).clicked() {
                        wish = path.map(|p| Wish::ShowFile(p.to_owned()));
                    }
                });
                if widgets::secondary(ui, &t, "", tr("Keep working")).clicked() {
                    stays = false;
                }
            });
        });
        self.finished = stays && shown.is_some();
        wish
    }
}

fn editor_name<'a>(cx: &'a Cx) -> &'a str {
    cx.book.editorial.as_ref().map_or("", |e| e.editor.trim())
}

fn divider(ui: &mut Ui, t: &Theme) {
    let (rect, _) = ui.allocate_exact_size(vec2(13.0, 30.0), Sense::hover());
    ui.painter().vline(rect.center().x, rect.shrink2(vec2(0.0, 6.0)).y_range(), Stroke::new(1.0, t.line));
}

/// A chapter in the list. Returns whether it was chosen.
fn line(ui: &mut Ui, t: &Theme, entry: &Entry, on: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    if on || r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 8.0, if on { t.selection } else { t.hover });
    }
    let y = rect.center().y;
    let mut right = rect.right() - 10.0;
    if entry.changes > 0 {
        let n = widgets::line(ui, widgets::text(number(entry.changes), 11.5, 600.0, t.danger), 60.0);
        right -= n.size().x;
        widgets::paint_line(ui, right, y, n);
        right -= 8.0;
    }
    let left = rect.left() + 10.0 + 12.0 * entry.depth.min(4) as f32;
    let (weight, color) = match (on, entry.part) {
        (true, _) => (600.0, t.text),
        (_, true) => (600.0, t.muted),
        _ => (450.0, t.text),
    };
    let name = widgets::line(ui, widgets::text(&entry.name, 13.0, weight, color), right - left);
    let cut = name.elided;
    widgets::paint_line(ui, left, y, name);
    let label = match entry.changes {
        0 => entry.name.clone(),
        n => widgets::list(vec![entry.name.clone(), count!(n, "{n} change", "{n} changes")]),
    };
    r.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &label));
    let r = if cut { r.on_hover_text(&entry.name) } else { r };
    r.clicked()
}

/// The name of the editor across the page, so that a photograph tells whose copy it shows.
fn watermark(ui: &Ui, t: &Theme, area: Rect, editor: &str) {
    let name = if editor.is_empty() { tr("Editing copy") } else { editor };
    let color = t.ink.gamma_multiply(if t.dark() { 0.055 } else { 0.06 });
    let galley = widgets::line(ui, widgets::title(name, 17.0, color), 240.0);
    let painter = ui.painter().with_clip_rect(area);
    let (columns, rows) = ((area.width() / NAMES.x) as i32 + 1, (area.height() / NAMES.y) as i32 + 1);
    for row in 0..=rows {
        for column in -1..=columns {
            let aside = if row % 2 == 0 { 0.0 } else { NAMES.x * 0.5 };
            let at = area.min + vec2(column as f32 * NAMES.x + aside, row as f32 * NAMES.y + 70.0);
            painter.add(TextShape::new(at, galley.clone(), color).with_angle(-0.35));
        }
    }
}

/// Covers the words while she works in another window.
fn plate(ctx: &Context, t: &Theme, area: Rect) {
    // Above an open footnote, and below dialogs.
    let layer = LayerId::new(Order::Middle, Id::unique("editorial-plate"));
    ctx.move_to_top(layer);
    let painter = Painter::new(ctx.clone(), layer, area);
    painter.rect_filled(area, 0.0, t.bg);
    let middle = area.center();
    painter.circle_filled(middle - vec2(0.0, 34.0), 30.0, t.hover);
    let icon = FontId::proportional(24.0);
    painter.text(middle - vec2(0.0, 34.0), Align2::CENTER_CENTER, icons::EYE_OFF, icon, t.accent);
    let words = tr("The text is covered while you work in another window");
    let job = widgets::text(words, 13.5, 500.0, t.muted);
    let words = WidgetText::from(job).into_galley_impl(
        ctx,
        &ctx.global_style(),
        text::TextWrapping::wrap_at_width((area.width() - 40.0).min(420.0)),
        FontSelection::Default,
        Align::Center,
    );
    painter.galley(middle + vec2(0.0, 14.0) - vec2(words.rect.center().x, 0.0), words, t.muted);
}
