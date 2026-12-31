//! The list to choose the first or last scene of a note from.

use crate::{cx::Cx, i18n::tr, icons, tree, widgets};
use eframe::egui::*;
use loom_core::{Book, NodeId, lang};
use std::collections::HashMap;

const LINE: f32 = 30.0;

pub struct SceneList {
    /// All scenes in the order that is shown.
    order: Vec<NodeId>,
    chapters: HashMap<NodeId, String>,
    query: String,
    found: Vec<NodeId>,
    fresh: bool,
}

impl SceneList {
    pub fn new(cx: &Cx) -> Self {
        let order = cx.nav.playhead.order.scenes(cx.book);
        let chapters = tree::places(cx.book);
        Self { found: order.clone(), order, chapters, query: String::new(), fresh: true }
    }

    fn search(&mut self, book: &Book) {
        let wanted = lang::lower(book.language, self.query.trim());
        let has = |s: &str| lang::lower(book.language, s).contains(&wanted);
        let chapters = &self.chapters;
        let fits = |id: &&NodeId| {
            has(&tree::name(book, **id, None)) || chapters.get(id).is_some_and(|chapter| has(chapter))
        };
        self.found = self.order.iter().filter(fits).copied().collect();
    }

    /// Returns the choice; `open` is what "no scene" is called.
    pub fn ui(&mut self, ui: &mut Ui, cx: &Cx, open: &str, now: Option<NodeId>) -> Option<Option<NodeId>> {
        let t = cx.theme;
        let r = widgets::search(ui, &t, tr("Find a scene"), tr("Find a scene or chapter"), &mut self.query);
        if self.fresh {
            r.request_focus();
        }
        if r.changed() {
            self.search(cx.book);
        }
        let enter = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
        if enter && !self.query.trim().is_empty() {
            return self.found.first().map(|id| Some(*id));
        }
        ui.spacing_mut().item_spacing.y = 1.0;
        let mut picked = None;
        if widgets::menu_choice(ui, &t, icons::CIRCLE, open, now.is_none()).clicked() {
            picked = Some(None);
        }
        if self.found.is_empty() {
            ui.label(widgets::text(tr("No scene matches."), 12.5, 400.0, t.muted));
        }
        let mut area = ScrollArea::vertical().max_height(230.0).auto_shrink([false, true]);
        if std::mem::take(&mut self.fresh)
            && let Some(at) = self.found.iter().position(|s| Some(*s) == now)
        {
            area = area.vertical_scroll_offset((at as f32 - 3.0).max(0.0) * (LINE + 1.0));
        }
        area.show_rows(ui, LINE, self.found.len(), |ui, rows| {
            for id in &self.found[rows] {
                let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), LINE), Sense::click());
                let on = Some(*id) == now;
                if on || r.hovered() || r.has_focus() {
                    ui.painter().rect_filled(rect, 7.0, if on { t.selection } else { t.hover });
                }
                let room = rect.width() - 24.0;
                let chapter = self.chapters.get(id).map_or("", String::as_str);
                let chapter = widgets::line(ui, widgets::text(chapter, 11.5, 400.0, t.muted), room * 0.5);
                let name = tree::name(cx.book, *id, None);
                let end = rect.right() - 12.0 - chapter.size().x;
                let title = widgets::text(&name, 13.0, if on { 600.0 } else { 450.0 }, t.text);
                let title = widgets::line(ui, title, end - rect.left() - 20.0);
                widgets::paint_line(ui, rect.left() + 10.0, rect.center().y, title);
                widgets::paint_line(ui, end, rect.center().y, chapter);
                r.widget_info(|| WidgetInfo::selected(Role::MenuItem, true, on, &name));
                if r.clicked() {
                    picked = Some(Some(*id));
                }
            }
        });
        picked
    }
}
