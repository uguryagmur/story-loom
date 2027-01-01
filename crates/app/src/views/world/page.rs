//! The page of one sheet: picture and name, facts, notes, and its part in the story.

use super::{
    Act, Item, fields::Fields, inline, list, one_line, outdent, picture, picture::Pictures, story, threads,
    typed,
};
use crate::{
    cx::Cx,
    editor::{Editor, Layout as Flow},
    i18n::tr,
    icons, widgets,
    widgets::{Choice, Pick},
};
use eframe::egui::*;
use loom_core::{LabelId, Named, Rgb, SheetId, SheetKind, TextRef};
use story::Story;

/// From this width on the story stands beside the facts instead of below them.
pub const WIDE: f32 = 780.0;
pub const GAP: f32 = 16.0;

/// The width of the smaller column on a wide page.
pub fn side(width: f32) -> f32 {
    (width * 0.34).clamp(280.0, 340.0)
}

#[derive(Default)]
pub struct Page {
    fields: Fields,
    notes: Editor,
    /// Puts the cursor into the name: something was just added.
    pub write_name: bool,
    write_tagline: bool,
    /// The story of an item at a revision of the book.
    story: Option<(u64, Item, Story)>,
    /// Shows all scenes of someone who is in many.
    all_scenes: bool,
}

impl Page {
    pub(super) fn ui(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        item: Item,
        pictures: &mut Pictures,
    ) -> Option<Act> {
        if self.story.as_ref().is_none_or(|s| s.1 != item) {
            self.all_scenes = false;
        }
        if self.story.as_ref().is_none_or(|s| (s.0, s.1) != (*cx.revision, item)) {
            self.story = Some((*cx.revision, item, Story::of(cx.book, cx.counts, item)));
        }
        let story = self.story.take()?;
        let out = ScrollArea::vertical().id_salt(item).auto_shrink([false, false]).show(ui, |ui| {
            let room = ui.available_width();
            let margin = if room > 640.0 { 32.0 } else { 18.0 };
            let width = (room - 2.0 * margin).min(1040.0);
            let left = ui.max_rect().left() + (room - width) / 2.0;
            let area = Rect::from_min_size(pos2(left, ui.cursor().top() + 24.0), vec2(width, f32::INFINITY));
            // Every page has its own fields, with their own cursor.
            let builder = UiBuilder::new().id_salt(item).max_rect(area).layout(Layout::top_down(Align::Min));
            ui.scope_builder(builder, |ui| {
                ui.set_width(width);
                let act = match item {
                    Item::Sheet(id) => self.sheet(ui, cx, id, &story.2, pictures),
                    _ => {
                        let write = std::mem::take(&mut self.write_name);
                        threads::page(ui, cx, item, &story.2, pictures, &mut self.all_scenes, write)
                    }
                };
                ui.add_space(40.0);
                act
            })
            .inner
        });
        self.story = Some(story);
        out.inner
    }

    fn sheet(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        id: SheetId,
        story: &Story,
        pictures: &mut Pictures,
    ) -> Option<Act> {
        let kind = cx.book.sheets.get(&id)?.kind;
        let mut act = self.header(ui, cx, id, kind, pictures);
        ui.add_space(20.0);
        let width = ui.available_width();
        if width < WIDE || kind == SheetKind::Note {
            self.facts(ui, cx, id, kind);
            if kind != SheetKind::Note {
                act = self.in_story(ui, cx, id, kind, story, pictures).or(act);
            }
            return act;
        }
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            let side = side(width);
            ui.vertical(|ui| {
                ui.set_width(width - side - GAP);
                self.facts(ui, cx, id, kind);
            });
            ui.vertical(|ui| {
                ui.set_width(side);
                act = self.in_story(ui, cx, id, kind, story, pictures).or(act);
            });
        });
        act
    }

    fn header(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        id: SheetId,
        kind: SheetKind,
        pictures: &mut Pictures,
    ) -> Option<Act> {
        let t = cx.theme;
        let mut act = None;
        let room = ui.available_width();
        let size = match kind {
            SheetKind::Character if room > 560.0 => vec2(176.0, 220.0),
            SheetKind::Character => vec2(120.0, 150.0),
            SheetKind::Place if room > 560.0 => vec2(280.0, 190.0),
            _ => vec2(150.0, 110.0),
        };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = if room > 560.0 { 28.0 } else { 16.0 };
            picture::large(ui, cx, pictures, id, size);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
                ui.horizontal(|ui| {
                    let what = match kind {
                        SheetKind::Character => tr("Character##person in the story"),
                        SheetKind::Place => tr("Place##in the story"),
                        SheetKind::Note => tr("Note##on the story"),
                    };
                    ui.label(widgets::text(what, 12.5, 500.0, t.muted));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let r = widgets::icon_button(ui, &t, icons::ELLIPSIS, tr("More##menu"), false);
                        widgets::menu(&r, 170.0, |ui| act = list::more(ui, &t, Item::Sheet(id)));
                    });
                });
                self.names(ui, cx, id, if room > 560.0 { 34.0 } else { 25.0 });
                ui.add_space(8.0);
                looks(ui, cx, id);
            });
        });
        act
    }

    fn names(&mut self, ui: &mut Ui, cx: &mut Cx, id: SheetId, size: f32) {
        let t = cx.theme;
        let Some(sheet) = cx.book.sheets.get(&id).cloned() else { return };
        // Read first: the Enter that ends the name must not end the next line, too.
        let write_tagline = std::mem::take(&mut self.write_tagline);
        let mut name = sheet.name.clone();
        let r = widgets::title_input(ui, &t, tr("Name"), tr("Name"), &mut name, size);
        if std::mem::take(&mut self.write_name) {
            r.request_focus();
            r.scroll_to_me(None);
        }
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            self.write_tagline = true;
            ui.ctx().request_repaint();
        }
        typed(cx, &r, "name##undo", |b| {
            if let Some(s) = b.sheet_mut(id) {
                s.name = name;
            }
        });

        let hint = match sheet.kind {
            SheetKind::Character => tr("Who they are, in one line"),
            SheetKind::Place => tr("What it is, in one line"),
            SheetKind::Note => tr("What it is about, in one line"),
        };
        let mut tagline = sheet.tagline.clone();
        let line = ui.make_persistent_id("tagline");
        if write_tagline {
            ui.memory_mut(|m| m.request_focus(line));
        }
        // The text itself, not its frame, lines up with the name.
        let down = Layout::top_down(Align::Min);
        let r = outdent(ui, 8.0, down, |ui| {
            inline(ui, &t, tr("In one line"), &mut tagline, 15.0, |edit| {
                edit.id(line).hint_text(hint).text_color(t.muted).return_key(None).desired_rows(1)
            })
        });
        one_line(&mut tagline);
        if r.has_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            r.surrender_focus();
            self.fields.focus_first();
            ui.ctx().request_repaint();
        }
        typed(cx, &r, "short description", |b| {
            if let Some(s) = b.sheet_mut(id) {
                s.tagline = tagline;
            }
        });
        if sheet.kind != SheetKind::Note {
            other_names(ui, cx, id, &sheet.aliases);
        }
    }

    /// The facts and the notes; on the page of a note its text comes first.
    fn facts(&mut self, ui: &mut Ui, cx: &mut Cx, id: SheetId, kind: SheetKind) {
        let t = cx.theme;
        for notes in [kind == SheetKind::Note, kind != SheetKind::Note] {
            widgets::card(&t).inner_margin(20).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if notes {
                    ui.label(widgets::title(tr("Notes##about a character or place"), 17.0, t.text));
                    self.notes.show(ui, cx, &[TextRef::Sheet(id)], Flow::Notes);
                } else {
                    self.fields.ui(ui, cx, id);
                }
            });
            ui.add_space(GAP - 8.0);
        }
    }

    fn in_story(
        &mut self,
        ui: &mut Ui,
        cx: &mut Cx,
        id: SheetId,
        kind: SheetKind,
        story: &Story,
        pictures: &mut Pictures,
    ) -> Option<Act> {
        let t = cx.theme;
        let mut act = None;
        let color = t.tint(Item::Sheet(id).color(cx.book));
        let hint = if kind == SheetKind::Place {
            tr("Nothing happens here yet. Choose this place beside a scene, and the scene appears here.")
        } else {
            tr("In no scene yet. Add this character beside a scene, and the scene appears here.")
        };
        let card = |ui: &mut Ui, add: &mut dyn FnMut(&mut Ui)| {
            widgets::card(&t).inner_margin(20).show(ui, |ui| {
                ui.set_width(ui.available_width());
                add(ui);
            });
        };
        card(ui, &mut |ui| story::scenes(ui, cx, story, color, hint, &mut self.all_scenes));
        if story.has_company() {
            ui.add_space(GAP - 8.0);
            let head = if kind == SheetKind::Place { tr("Who is here") } else { tr("Most often with") };
            card(ui, &mut |ui| act = story::company(ui, cx, story, pictures, head).or(act));
        }
        if kind == SheetKind::Character {
            ui.add_space(GAP - 8.0);
            card(ui, &mut |ui| act = story::relations(ui, cx, story, pictures).or(act));
        }
        act
    }
}

/// The commas of Chinese, Japanese and Arabic keyboards, too.
const COMMAS: [char; 4] = [',', '，', '、', '،'];

/// What else the text calls them, so that scenes with these names are found, too.
fn other_names(ui: &mut Ui, cx: &mut Cx, id: SheetId, aliases: &[String]) {
    let t = cx.theme;
    // Kept as she types them, with the spaces; whoever reads the names leaves those out.
    let mut names = aliases.join(",");
    let r = outdent(ui, 8.0, Layout::top_down(Align::Min), |ui| {
        inline(ui, &t, tr("Other names"), &mut names, 12.5, |edit| {
            let hint = tr("Other names in the text, with commas between them");
            edit.hint_text(hint).text_color(t.muted).return_key(None).desired_rows(1)
        })
    });
    one_line(&mut names);
    typed(cx, &r, "other names", |b| {
        if let Some(s) = b.sheet_mut(id) {
            s.aliases = if names.trim().is_empty() {
                vec![]
            } else {
                names.split(COMMAS).map(str::to_owned).collect()
            };
        }
    });
}

/// Colour and labels.
fn looks(ui: &mut Ui, cx: &mut Cx, id: SheetId) {
    let t = cx.theme;
    let Some(sheet) = cx.book.sheets.get(&id).cloned() else { return };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let (rect, r) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
        ui.painter().circle_filled(rect.center(), 8.0, t.tint(sheet.color));
        let ring = if r.hovered() || r.has_focus() { t.muted } else { t.line };
        ui.painter().circle_stroke(rect.center(), 11.5, Stroke::new(1.5, ring));
        r.widget_info(|| WidgetInfo::labeled(Role::Button, true, tr("Colour")));
        let r = r.on_hover_text(tr("Colour in lists, on the chart and on the timeline"));
        widgets::menu(&r, 156.0, |ui| {
            ui.set_max_width(156.0);
            let mut color = sheet.color;
            if widgets::colors(ui, &t, &mut color) {
                cx.edit("colour##undo", |b| {
                    if let Some(s) = b.sheet_mut(id) {
                        s.color = color;
                    }
                });
                ui.close();
            }
        });

        ui.label(widgets::text(tr("Labels##coloured marks for scenes"), 12.5, 500.0, t.muted));
        let options: Vec<Choice<LabelId>> = cx.book.labels.iter().map(choice).collect();
        let chosen: Vec<LabelId> = sheet.labels.iter().copied().collect();
        let pick = widgets::chips(
            ui,
            &t,
            tr("Labels##coloured marks for scenes"),
            cx.book.language,
            true,
            &chosen,
            &options,
        );
        let Some(pick) = pick else { return };
        cx.edit("labels##undo", |b| {
            let (label, on) = match pick {
                Pick::Add(l) => (l, true),
                Pick::Remove(l) => (l, false),
                Pick::Create(name) => {
                    let (new, color) = (b.new_id(), Rgb::nth(b.labels.len()));
                    b.labels.insert(new, Named { name, color });
                    (new, true)
                }
            };
            let Some(s) = b.sheet_mut(id) else { return };
            if on {
                s.labels.insert(label);
            } else {
                s.labels.remove(&label);
            }
        });
    });
}

fn choice((key, n): (&LabelId, &Named)) -> Choice<LabelId> {
    Choice { key: *key, name: n.name.clone(), color: n.color }
}
