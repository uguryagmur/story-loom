//! What the tables of an Excel workbook mean, shown over the tables themselves.

use super::{Added, footer, main_button};
use crate::{
    cx::Cx,
    i18n::{count, language, tr, within},
    icons,
    theme::Theme,
    views::publish::{
        books,
        job::{Crashed, Job},
    },
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, Language, NodeId, NodeKind, SheetKind};
use loom_io::import::{Column, Mapping, Sheet, Target, Workbook, apply, guess_mapping};
use std::{collections::BTreeSet, sync::Arc};

const ROW: f32 = 28.0;
/// Height of the meaning and the name above a column.
const HEAD: f32 = 62.0;

/// What a sheet can hold, and a name from which [`guess_mapping`] understands it.
const TARGETS: [(Target, &str); 4] = [
    (Target::Sheets(SheetKind::Character), "characters"),
    (Target::Sheets(SheetKind::Place), "places"),
    (Target::Sheets(SheetKind::Note), "notes"),
    (Target::Scenes, "scenes"),
];

pub struct Tables {
    book: Arc<Workbook>,
    mappings: Vec<Mapping>,
    /// For each sheet whether the lines above its column names are among the rows after all.
    kept: Vec<bool>,
    /// Width of every column, for each sheet.
    widths: Vec<Vec<f32>>,
    /// The open tab.
    at: usize,
    /// Grows with every change of a mapping.
    version: u64,
    trial: Option<Trial>,
    trying: Option<(Key, Job<Trial>)>,
    /// The state of things with which a trial crashed.
    crashed: Option<Key>,
}

/// Version of the mappings, revision of the project, and the book that gets the scenes.
type Key = (u64, u64, NodeId);

/// The book as it will be. Made on a thread of its own after every change, so that the
/// summary is exact and importing takes no time.
struct Trial {
    key: Key,
    book: Book,
    added: Added,
}

impl Tables {
    pub fn new(mut book: Workbook) -> Self {
        for sheet in &mut book.sheets {
            for i in &sheet.nameless {
                // It may become the name of a field in the book.
                let name = || tr!("Column {letter}##of a table", letter = sheet.header[*i]);
                sheet.header[*i] = within(language(), name);
            }
            if let Some(i) = sheet.comments {
                sheet.header[i] = tr("Comments").into();
            }
        }
        let width = |s: &Sheet, c: usize| {
            let cells = s.rows.iter().take(50).filter_map(|r| r.get(c)).chain(s.header.get(c));
            let longest = cells.map(|v| v.lines().next().map_or(0, |l| l.chars().count())).max();
            (longest.unwrap_or(0) as f32 * 7.0 + 24.0).clamp(156.0, 260.0)
        };
        let widths = book.sheets.iter().map(|s| (0..s.header.len()).map(|c| width(s, c)).collect()).collect();
        let at = book.sheets.iter().position(|s| !s.rows.is_empty()).unwrap_or(0);
        Self {
            mappings: book.sheets.iter().map(guess_mapping).collect(),
            kept: vec![false; book.sheets.len()],
            widths,
            at,
            book: Arc::new(book),
            version: 0,
            trial: None,
            trying: None,
            crashed: None,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.book.sheets.iter().all(|s| s.rows.is_empty())
    }

    // --- trying it out ---------------------------------------------------------------------

    /// Finds out what the import would add, whenever something has changed.
    pub fn count(&mut self, ctx: &Context, cx: &mut Cx) {
        if let Some((key, job)) = &self.trying
            && let Some(result) = job.poll()
        {
            match result {
                Ok(trial) => self.trial = Some(trial),
                Err(Crashed) => self.crashed = Some(*key),
            }
            self.trying = None;
        }
        let key = self.key(cx);
        let known = self.trial.as_ref().is_some_and(|t| t.key == key) || self.crashed == Some(key);
        if !known && self.trying.is_none() {
            let (tables, mappings) = (self.book.clone(), self.mappings.clone());
            let book = cx.book.clone();
            self.trying = Some((key, Job::start(ctx, move || try_out(key, book, &tables, &mappings))));
        }
    }
    fn key(&self, cx: &mut Cx) -> Key {
        (self.version, *cx.revision, cx.volume())
    }
    fn result(&self, cx: &mut Cx) -> Option<&Trial> {
        let key = self.key(cx);
        self.trial.as_ref().filter(|t| t.key == key)
    }

    /// Puts the tried book in the place of the open one, in one step for undo.
    pub fn apply(&mut self, cx: &mut Cx) -> Option<Added> {
        self.result(cx)?;
        let trial = self.trial.take()?;
        cx.edit("import", |b| *b = trial.book);
        Some(trial.added)
    }

    // --- choosing --------------------------------------------------------------------------

    fn set_target(&mut self, target: Target) {
        let sheet = &self.book.sheets[self.at];
        let mapping = &mut self.mappings[self.at];
        if mapping.target == target {
            return;
        }
        // The guess goes by the name of the sheet, so it gets one that says what she chose.
        if let Some((_, name)) = TARGETS.iter().find(|t| t.0 == target) {
            let rows = sheet.rows.iter().take(200).cloned().collect();
            let (header, nameless) = (sheet.header.clone(), sheet.nameless.clone());
            let named = Sheet { name: (*name).into(), header, rows, nameless, comments: sheet.comments };
            mapping.columns = guess_mapping(&named).columns;
        }
        mapping.target = target;
        self.version += 1;
    }
    fn set_column(&mut self, column: usize, meaning: Column) {
        self.mappings[self.at].columns[column] = meaning;
        self.version += 1;
    }

    /// Puts the lines above the column names into the rows, or takes them out again.
    fn keep_or_leave_titles(&mut self) {
        let book = Arc::make_mut(&mut self.book);
        let (sheet, titles, kept) =
            (&mut book.sheets[self.at], &book.left_out[self.at], &mut self.kept[self.at]);
        if *kept {
            sheet.rows.drain(..titles.len());
        } else {
            let row = |title: &String| {
                let rest = sheet.header.iter().skip(1).map(|_| String::new());
                [title.clone()].into_iter().chain(rest).collect()
            };
            let rows: Vec<Vec<String>> = titles.iter().map(row).collect();
            sheet.rows.splice(0..0, rows);
        }
        *kept = !*kept;
        self.version += 1;
    }

    /// Returns whether she wants to import, or to go back.
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, height: f32) -> Option<bool> {
        let t = cx.theme;
        let bottom = ui.cursor().top() + height;
        if self.book.sheets.len() > 1 {
            ScrollArea::horizontal().id_salt("sheets").auto_shrink([false, true]).show(ui, |ui| {
                let names: Vec<_> = self.book.sheets.iter().map(|s| s.name.as_str()).enumerate().collect();
                widgets::tabs(ui, &t, &mut self.at, &names);
            });
        }
        let mut change_titles = false;
        let book = self.book.clone();
        let sheet = &book.sheets[self.at];
        if sheet.rows.is_empty() {
            ui.add_space(8.0);
            ui.label(widgets::text(tr("This sheet is empty and will be left out."), 13.5, 400.0, t.muted));
            ui.add_space((bottom - ui.cursor().top() - super::FOOTER - 40.0).max(0.0));
        } else {
            self.targets(ui, &t, sheet);
            change_titles = self.titles(ui, &t);
            let room = (bottom - ui.cursor().top() - super::FOOTER - 40.0).max(110.0);
            self.table(ui, &t, sheet, room);
        }
        drop(book);
        if change_titles {
            self.keep_or_leave_titles();
        }
        self.summary(ui, cx);
        let ready = self.result(cx).is_some_and(|t| t.added != Added::default());
        let mut out = None;
        footer(ui, |ui| {
            ui.add_enabled_ui(ready, |ui| {
                if main_button(ui, &t, icons::IMPORT, tr("Import##verb")).clicked() {
                    out = Some(true);
                }
            });
            if widgets::secondary(ui, &t, "", tr("Choose another file")).clicked() {
                out = Some(false);
            }
        });
        out
    }

    fn targets(&mut self, ui: &mut Ui, t: &Theme, sheet: &Sheet) {
        let mut target = self.mappings[self.at].target;
        ui.horizontal(|ui| {
            ui.set_min_height(32.0);
            let rows = count!(sheet.rows.len(), "{n} row. What is it?", "{n} rows. What are they?");
            ui.label(widgets::text(rows, 13.0, 450.0, t.muted));
            let options = [
                (Target::Sheets(SheetKind::Character), icons::USER, tr("Characters##people in the story")),
                (Target::Sheets(SheetKind::Place), icons::MAP_PIN, tr("Places##in the story")),
                (Target::Sheets(SheetKind::Note), icons::STICKY_NOTE, tr("Notes")),
                (Target::Scenes, icons::FILE_TEXT, tr("Scenes")),
                (Target::Skip, icons::X, tr("Leave out##verb")),
            ];
            if widgets::choice(ui, t, tr("What the rows are"), &mut target, &options) {
                self.set_target(target);
            }
        });
    }

    /// Says what stood above the column names. Returns whether she wants the other way round.
    fn titles(&self, ui: &mut Ui, t: &Theme) -> bool {
        let titles = &self.book.left_out[self.at];
        if titles.is_empty() || self.mappings[self.at].target == Target::Skip {
            return false;
        }
        let lines = titles.join(" · ").replace('\n', " ");
        let (line, other) = if self.kept[self.at] {
            (tr!("Kept as rows: {lines}", lines = lines), tr("Leave them out"))
        } else {
            (tr!("Left out above the column names: {lines}", lines = lines), tr("Keep them as rows"))
        };
        let mut change = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 7.0;
            ui.label(widgets::text(icons::INFO, 13.0, 400.0, t.accent));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                change = widgets::quiet(ui, t, "", other).clicked();
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let label = Label::new(widgets::text(line, 12.5, 400.0, t.muted)).truncate();
                    ui.add(label).on_hover_text(titles.join("\n"));
                });
            });
        });
        change
    }

    /// The table as she knows it, with the meaning of every column above it.
    fn table(&mut self, ui: &mut Ui, t: &Theme, sheet: &Sheet, height: f32) {
        let mapping = &self.mappings[self.at];
        let widths = &self.widths[self.at];
        let mut chosen = None;
        let frame = Frame::new().fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(10);
        let across = ScrollArea::horizontal().id_salt(("table", self.at)).auto_shrink([false, true]);
        let show = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            // A small table fills the width.
            let stretch = (ui.available_width() / widths.iter().sum::<f32>()).max(1.0);
            let total = widths.iter().sum::<f32>() * stretch;
            let (head, _) = ui.allocate_exact_size(vec2(total, HEAD), Sense::hover());
            let mut x = head.left();
            let mut columns = vec![];
            for (c, width) in widths.iter().enumerate() {
                let cell = Rect::from_min_size(pos2(x, head.top()), vec2(width * stretch, HEAD));
                x = cell.right();
                if cell.intersects(ui.clip_rect()) {
                    columns.push((c, cell.x_range()));
                    if let Some(column) = heading(ui, t, mapping, c, &sheet.header[c], cell) {
                        chosen = Some((c, column));
                    }
                }
            }
            ui.painter().hline(head.x_range(), head.bottom(), Stroke::new(1.0, t.line));

            let room = height - HEAD - 12.0;
            let down = ScrollArea::vertical().id_salt("rows").max_height(room).min_scrolled_height(room);
            down.auto_shrink([false, false]).show_rows(ui, ROW, sheet.rows.len(), |ui, rows| {
                for row in &sheet.rows[rows] {
                    let (line, _) = ui.allocate_exact_size(vec2(total, ROW), Sense::hover());
                    ui.painter().hline(line.x_range(), line.bottom(), Stroke::new(0.5, t.line));
                    for (c, place) in &columns {
                        let color = if is_skipped(mapping, *c) { t.faint } else { t.text };
                        let start: String = row.get(*c).map_or("", |v| v).chars().take(80).collect();
                        let text = widgets::text(start.replace('\n', " "), 12.5, 400.0, color);
                        let text = widgets::line(ui, text, place.span() - 24.0);
                        widgets::paint_line(ui, place.min + 13.0, line.center().y, text);
                    }
                }
            });
        };
        frame.show(ui, |ui| across.show(ui, show));
        if let Some((column, meaning)) = chosen {
            self.set_column(column, meaning);
        }
    }

    fn summary(&self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        ui.horizontal(|ui| {
            ui.set_min_height(26.0);
            if self.crashed == Some(self.key(cx)) {
                let words = tr("These tables cannot be added like this. Please leave one of them out.");
                ui.label(widgets::text(icons::CIRCLE_ALERT, 15.0, 400.0, t.danger));
                ui.label(widgets::text(words, 13.5, 500.0, t.text));
                return;
            }
            let Some(trial) = self.result(cx) else {
                ui.add(Spinner::new().size(15.0).color(t.accent));
                ui.label(widgets::text(tr("Counting…"), 13.5, 450.0, t.muted));
                return;
            };
            let (words, scenes) = (sentence(cx.book.language, &trial.added), trial.added.scenes);
            let icon = if trial.added == Added::default() { icons::INFO } else { icons::SPARKLES };
            ui.label(widgets::text(icon, 15.0, 400.0, t.accent));
            // Characters and places belong to the whole series, scenes to one book.
            let picks = scenes > 0 && cx.book.is_series();
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if picks {
                    books::picker(ui, cx, 210.0);
                    ui.label(widgets::text(tr("Scenes go into"), 13.0, 450.0, t.muted));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(Label::new(widgets::text(words, 13.5, 600.0, t.text)).truncate());
                });
            });
        });
    }
}

/// "24 characters, 61 scenes for the plot"
fn sentence(language: Language, added: &Added) -> String {
    let mut parts: Vec<String> = added.list(language, true).into_iter().map(|(_, line)| line).collect();
    if added.completed > 0 {
        parts.push(count!(added.completed, "{n} known entry completed", "{n} known entries completed"));
    }
    if parts.is_empty() {
        tr("Nothing will be added, or it is in your book already.").into()
    } else {
        widgets::list(parts)
    }
}

fn is_skipped(mapping: &Mapping, column: usize) -> bool {
    mapping.target == Target::Skip || mapping.columns[column] == Column::Skip
}

/// The top of a column: a menu with its meaning, and its name in the table. Returns a new
/// meaning.
fn heading(ui: &mut Ui, t: &Theme, mapping: &Mapping, c: usize, name: &str, cell: Rect) -> Option<Column> {
    let skipped = is_skipped(mapping, c);
    if !skipped {
        let top = CornerRadius { sw: 0, se: 0, ..CornerRadius::same(9) };
        ui.painter().rect_filled(cell.shrink(2.0), top, t.selection.gamma_multiply(0.55));
    }
    let color = if skipped { t.faint } else { t.text };
    let line = widgets::line(ui, widgets::text(name, 12.5, 600.0, color), cell.width() - 24.0);
    widgets::paint_line(ui, cell.left() + 13.0, cell.bottom() - 15.0, line);
    if mapping.target == Target::Skip {
        return None;
    }

    let place = Rect::from_min_size(cell.min + vec2(4.0, 3.0), vec2(cell.width() - 8.0, 30.0));
    let ui = &mut ui.new_child(UiBuilder::new().id_salt(c).max_rect(place));
    let now = &mapping.columns[c];
    let (icon, label) = describe(mapping.target, now);
    let button = tr!("Meaning: {column}", column = name);
    let r = widgets::dropdown(ui, t, icon, &button, &label, place.width());
    let mut chosen = None;
    widgets::menu(&r, 230.0, |ui| {
        for column in choices(mapping.target, name) {
            let (icon, label) = describe(mapping.target, &column);
            if widgets::menu_choice(ui, t, icon, &label, column == *now).clicked() && column != *now {
                chosen = Some(column);
            }
        }
    });
    chosen
}

/// Everything a column with this name can mean.
fn choices(target: Target, name: &str) -> Vec<Column> {
    use Column::*;
    let mut all = vec![Name, Summary, Notes];
    if target == Target::Scenes {
        all.extend([Chapter, When, Place, Characters, Pov, Plotlines, Keywords, Plotline(name.into())]);
    }
    all.extend([Field(name.into()), Skip]);
    all
}

fn describe(target: Target, column: &Column) -> (&'static str, String) {
    let scenes = target == Target::Scenes;
    let (icon, label) = match column {
        Column::Skip => (icons::X, tr("Leave out##verb")),
        Column::Name if scenes => (icons::TYPE, tr("Scene title")),
        Column::Name => (icons::TYPE, tr("Name##column of a table")),
        Column::Summary if scenes => (icons::ALIGN_JUSTIFY, tr("What happens")),
        Column::Summary => (icons::ALIGN_JUSTIFY, tr("In one line##short description")),
        Column::Notes => (icons::STICKY_NOTE, tr("Notes")),
        Column::Chapter => (icons::BOOKMARK, tr("Chapter")),
        Column::When => (icons::CALENDAR, tr("Date in the story")),
        Column::Place => (icons::MAP_PIN, tr("Place##in the story")),
        Column::Characters => (icons::USERS, tr("Characters##people in the story")),
        Column::Pov => (icons::EYE, tr("Point of view")),
        Column::Plotlines => (icons::WAYPOINTS, tr("Plotlines")),
        Column::Keywords => (icons::TAG, tr("Keywords")),
        Column::Field(name) => {
            let label = match scenes {
                true => tr!("Note “{name}”", name = name),
                false => tr!("Detail “{name}”##field of a sheet", name = name),
            };
            return (icons::LIST, label);
        }
        Column::Plotline(name) => return (icons::ROUTE, tr!("Scenes of “{plotline}”", plotline = name)),
    };
    (icon, label.into())
}

/// Adds all sheets to a copy of the book and looks at what is new.
fn try_out(key: Key, before: Book, tables: &Workbook, mappings: &[Mapping]) -> Trial {
    let mut book = before.clone();
    let all = || tables.sheets.iter().zip(mappings);
    // Characters first, so that the scenes find them.
    for (sheet, mapping) in all().filter(|(_, m)| m.target != Target::Scenes) {
        apply(&mut book, key.2, sheet, mapping);
    }
    for (sheet, mapping) in all().filter(|(_, m)| m.target == Target::Scenes) {
        apply(&mut book, key.2, sheet, mapping);
    }
    let added = compare(&before, &book);
    Trial { key, book, added }
}

fn compare(before: &Book, after: &Book) -> Added {
    let mut out = Added::default();
    for (id, sheet) in &after.sheets {
        match before.sheets.get(id) {
            Some(old) => out.completed += usize::from(old != sheet),
            None => {
                out.first_sheet = out.first_sheet.or(Some(*id));
                match sheet.kind {
                    SheetKind::Character => out.characters += 1,
                    SheetKind::Place => out.places += 1,
                    SheetKind::Note => out.notes += 1,
                }
            }
        }
    }
    let known: BTreeSet<NodeId> = before.walk().into_iter().map(|(_, id)| id).collect();
    for (_, id) in after.walk() {
        let node = after.node(id);
        match (known.contains(&id), node.kind) {
            (true, NodeKind::Scene) => out.completed += usize::from(before.node(id) != node),
            (true, _) | (false, NodeKind::Volume) => {}
            (false, NodeKind::Scene) => {
                out.scenes += 1;
                out.first_node = out.first_node.or(Some(id));
            }
            (false, NodeKind::Chapter) => out.chapters += 1,
            (false, NodeKind::Part) => out.parts += 1,
        }
    }
    out.plotlines = after.plotlines.keys().filter(|id| !before.plotlines.contains_key(id)).count();
    out
}
