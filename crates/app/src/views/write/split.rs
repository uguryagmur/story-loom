//! The second pane beside the editor: another scene, a sheet or an image to look at while
//! writing.

use crate::tree::{self, Row};
use crate::{
    cx::{Command, Cx},
    editor::{Editor, Layout},
    i18n::tr,
    icons, widgets,
};
use eframe::egui::{Layout as Flow, *};
use loom_core::{AssetId, NodeId, NodeKind, SheetId, SheetKind, TextRef, find::Words};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shown {
    Scene(NodeId),
    Sheet(SheetId),
    Image(AssetId),
}

pub struct Split {
    pub editor: Editor,
    pub ratio: f32,
    shown: Option<Shown>,
    query: String,
    /// The search was just opened and takes the keyboard.
    fresh: bool,
    /// The toolbar works on this pane because the author clicked into it last.
    pub active: bool,
}

impl Default for Split {
    fn default() -> Self {
        Self {
            editor: Editor::default(),
            ratio: 0.56,
            shown: None,
            query: String::new(),
            fresh: true,
            active: false,
        }
    }
}

impl Split {
    /// The text in this pane, if it shows one.
    pub fn text(&self) -> Option<TextRef> {
        match self.shown? {
            Shown::Scene(id) => Some(TextRef::Scene(id)),
            Shown::Sheet(id) => Some(TextRef::Sheet(id)),
            Shown::Image(_) => None,
        }
    }

    /// Returns whether the pane stays open.
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row]) -> bool {
        // What was shown may have been deleted meanwhile.
        self.shown = self.shown.filter(|s| match s {
            Shown::Scene(id) => rows.iter().any(|r| r.id == *id),
            Shown::Sheet(id) => cx.book.sheets.contains_key(id),
            Shown::Image(id) => cx.book.assets.contains_key(id),
        });
        let t = cx.theme;
        let mut open = true;
        let bar = Frame::new().inner_margin(Margin { left: 14, right: 6, top: 6, bottom: 6 });
        bar.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let width = ui.available_width() - 70.0;
                let (icon, name) = match self.shown {
                    Some(s) => describe(cx, rows, s),
                    None => (icons::COLUMNS_2, tr("Beside the text").into()),
                };
                let label = widgets::text(format!("{icon}  {name}"), 13.0, 600.0, t.text);
                let g = widgets::line(ui, label, width);
                let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
                widgets::paint_line(ui, rect.left(), rect.center().y, g);
                if self.shown.is_some()
                    && widgets::icon_button(ui, &t, icons::REPLACE, tr("Show something else"), false)
                        .clicked()
                {
                    (self.shown, self.active, self.fresh) = (None, false, true);
                }
                ui.with_layout(Flow::right_to_left(Align::Center), |ui| {
                    open = !widgets::icon_button(ui, &t, icons::X, tr("Close this side"), false).clicked();
                });
            });
        });
        match self.shown {
            None => self.pick(ui, cx, rows),
            Some(Shown::Scene(id)) => self.editor.show(ui, cx, &[TextRef::Scene(id)], Layout::Page),
            Some(Shown::Sheet(id)) => self.sheet(ui, cx, id),
            Some(Shown::Image(id)) => image(ui, cx, id),
        }
        open
    }

    fn pick(&mut self, ui: &mut Ui, cx: &mut Cx, rows: &[Row]) {
        let t = cx.theme;
        Frame::new().inner_margin(Margin::symmetric(14, 0)).show(ui, |ui| {
            let short = tr("Find##opens the search");
            let search = widgets::search(ui, &t, tr("Find something to show"), short, &mut self.query);
            let search = search.on_hover_text(tr("Find a scene, character, place, note or image"));
            if std::mem::take(&mut self.fresh) {
                search.request_focus();
            }
            let wanted = Words::new(&self.query, cx.book.language);
            let scenes = rows.iter().filter(|r| r.kind == NodeKind::Scene).map(|r| Shown::Scene(r.id));
            let sheets = cx.book.sheets.keys().map(|id| Shown::Sheet(*id));
            let images = cx.book.assets.keys().map(|id| Shown::Image(*id));
            // Sheets and images first: they are few, scenes are many.
            let all: Vec<_> = sheets
                .chain(images)
                .chain(scenes)
                .map(|s| (s, describe(cx, rows, s)))
                .filter(|(_, (_, name))| wanted.are_in(name))
                .collect();
            if all.is_empty() {
                ui.label(widgets::text(tr("Nothing found."), 13.0, 400.0, t.muted));
            }
            ui.spacing_mut().item_spacing.y = 0.0;
            ScrollArea::vertical().id_salt("pick").auto_shrink([false, false]).show_rows(
                ui,
                30.0,
                all.len(),
                |ui, range| {
                    for (s, (icon, name)) in &all[range] {
                        if widgets::menu_item(ui, &t, icon, name, None).clicked() {
                            self.shown = Some(*s);
                            self.query.clear();
                        }
                    }
                },
            );
        });
    }

    fn sheet(&mut self, ui: &mut Ui, cx: &mut Cx, id: SheetId) {
        let t = cx.theme;
        let Some(sheet) = cx.book.sheets.get(&id).cloned() else { return };
        let frame = Frame::new().inner_margin(Margin::symmetric(14, 0));
        ScrollArea::vertical().id_salt(("sheet", id)).auto_shrink([false, false]).show(ui, |ui| {
            frame.show(ui, |ui| {
                ui.push_id(id, |ui| {
                    ui.spacing_mut().item_spacing.y = 5.0;
                    if let Some(tex) = sheet.image.and_then(|a| cx.images.get(ui.ctx(), cx.book, a, 512)) {
                        let max = vec2(ui.available_width(), 200.0);
                        ui.add(Image::new(&tex).max_size(max).corner_radius(10));
                    }
                    ui.label(widgets::title(&sheet.name, 21.0, t.text));
                    cx.field(ui, "short description", tr("In one line"), |b| {
                        Some(&mut b.sheet_mut(id)?.tagline)
                    });
                    for (i, f) in sheet.fields.iter().enumerate() {
                        widgets::section(ui, &t, &f.name);
                        ui.push_id(i, |ui| {
                            cx.field(ui, "sheet field", "", |b| {
                                Some(&mut b.sheet_mut(id)?.fields.get_mut(i)?.value)
                            });
                        });
                    }
                    widgets::section(ui, &t, tr("Notes##about a character or place"));
                    self.editor.show(ui, cx, &[TextRef::Sheet(id)], Layout::Notes);
                    ui.add_space(8.0);
                    if widgets::quiet(ui, &t, icons::EXTERNAL_LINK, tr("Open in World")).clicked() {
                        cx.commands.push(Command::OpenSheet(id));
                    }
                    ui.add_space(16.0);
                });
            });
        });
    }
}

fn describe(cx: &Cx, rows: &[Row], s: Shown) -> (&'static str, String) {
    let (icon, name) = match s {
        Shown::Scene(id) => {
            let number = rows.iter().find(|r| r.id == id).and_then(|r| r.number);
            (icons::FILE_TEXT, cx.book.get(id).map(|_| tree::name(cx.book, id, number)).unwrap_or_default())
        }
        Shown::Sheet(id) => {
            let sheet = cx.book.sheets.get(&id).cloned().unwrap_or_default();
            let icon = match sheet.kind {
                SheetKind::Character => icons::USER,
                SheetKind::Place => icons::MAP_PIN,
                SheetKind::Note => icons::STICKY_NOTE,
            };
            (icon, sheet.name.clone())
        }
        Shown::Image(id) => {
            (icons::IMAGE, cx.book.assets.get(&id).map(|a| a.name.clone()).unwrap_or_default())
        }
    };
    (icon, if name.is_empty() { tr("Without a name").into() } else { name })
}

fn image(ui: &mut Ui, cx: &mut Cx, id: AssetId) {
    let room = ui.available_size() - vec2(28.0, 16.0);
    let side = (room.max_elem() * ui.ctx().pixels_per_point()) as u32;
    match cx.images.get(ui.ctx(), cx.book, id, side) {
        Some(tex) => {
            ui.vertical_centered(|ui| ui.add(Image::new(&tex).max_size(room).corner_radius(8)));
        }
        None => {
            let body = tr("The file is damaged or missing.");
            widgets::empty(ui, &cx.theme, icons::IMAGE, tr("This image cannot be shown"), body, None);
        }
    }
}
