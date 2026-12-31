//! Notes on the story, and links from a cause to its effect.

use super::{long, section, title, way_row};
use crate::{
    cx::Cx,
    i18n::{msg, tr},
    icons,
    playback::cut,
    theme::Theme,
    tree,
    views::loom::{LoomView, card},
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, LinkId, NodeId, StoryNoteId, lang, story::Story};

const ROW: f32 = 30.0;

impl LoomView {
    pub(super) fn note(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Story, id: StoryNoteId) {
        let t = cx.theme;
        let Some(note) = cx.book.notes.get(&id).cloned() else { return };
        title(ui, cx, msg!("note##undo"), tr("Untitled note"), |b| {
            b.notes.get_mut(&id).map(|n| &mut n.title)
        });
        let words = (msg!("note##undo"), tr("Text of the note"), tr("What should not be forgotten"));
        long(ui, cx, words, 4, |b| b.notes.get_mut(&id).map(|n| &mut n.text));
        ui.add_space(2.0);
        let mut important = note.important;
        if widgets::switch(ui, &t, tr("Important"), &mut important).changed() {
            cx.edit("important note", |b| {
                if let Some(n) = b.notes.get_mut(&id) {
                    n.important = important;
                }
            });
        }
        for (heading, name, open, start) in [
            (
                tr("From##first scene of a note"),
                tr("First scene of the note"),
                tr("The start of the story"),
                true,
            ),
            (
                tr("Until##last scene of a note"),
                tr("Last scene of the note"),
                tr("The end of the story"),
                false,
            ),
        ] {
            section(ui, &t, heading);
            let now = if start { note.span.from } else { note.span.until };
            if let Some(end) = pick_scene(ui, cx, story, name, open, now) {
                cx.edit("stretch of the note", |b| {
                    if let Some(n) = b.notes.get_mut(&id) {
                        *(if start { &mut n.span.from } else { &mut n.span.until }) = end;
                    }
                });
            }
        }
        if let Some(text) = cut(story.ends(), &note.span) {
            ui.add(Label::new(widgets::text(text, 12.5, 500.0, t.muted)).wrap());
        } else if story.covered(&note.span).is_none() {
            let line = tr("It ends before it starts, or its book is switched off.");
            ui.label(widgets::text(line, 12.5, 500.0, t.danger));
        }
        section(ui, &t, tr("Colour"));
        let mut color = note.color;
        if widgets::colors(ui, &t, &mut color) {
            cx.edit("colour##undo", |b| {
                if let Some(n) = b.notes.get_mut(&id) {
                    n.color = color;
                }
            });
        }
        ui.add_space(6.0);
        if widgets::menu_danger(ui, &t, icons::TRASH_2, tr("Delete note")).clicked() {
            cx.edit("delete note", |b| b.notes.remove(&id));
            cx.say(tr("Note deleted. Undo brings it back."));
        }
    }

    pub(super) fn link(&mut self, ui: &mut Ui, cx: &mut Cx, id: LinkId) {
        let t = cx.theme;
        let Some(link) = cx.book.links.iter().find(|l| l.id == id).cloned() else { return };
        let ends = [tr("Cause##and effect"), tr("Effect##of a cause")];
        let indent = card::column(ui, &ends, 11.5);
        for (label, scene) in ends.into_iter().zip([link.from, link.to]) {
            let sign = widgets::text(label, 11.5, 500.0, t.muted);
            let name = card::scene_name(cx.book, scene);
            let place = self.names().up(cx.book, scene).unwrap_or_default();
            if way_row(ui, &t, sign, indent, &name, &place).clicked() {
                self.follow_to(cx, scene);
            }
        }
        let order = cx.book.story_order();
        let at = |id| order.iter().position(|s| *s == id);
        if at(link.to) < at(link.from) {
            let line = format!("{}  {}", icons::TRIANGLE_ALERT, tr("The effect happens before its cause."));
            ui.label(widgets::text(line, 12.5, 600.0, t.danger));
        }
        section(ui, &t, tr("Why it leads there"));
        let words = (msg!("link note"), tr("Note##on a link"), tr("Why does it lead there?"));
        long(ui, cx, words, 2, |b| b.links.iter_mut().find(|l| l.id == id).map(|l| &mut l.note));
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        if widgets::menu_item(ui, &t, icons::REPEAT, tr("Turn around"), None).clicked() {
            cx.edit("turn link", |b| {
                if let Some(l) = b.links.iter_mut().find(|l| l.id == id) {
                    std::mem::swap(&mut l.from, &mut l.to);
                }
            });
        }
        if widgets::menu_danger(ui, &t, icons::UNLINK, tr("Delete link")).clicked() {
            cx.edit("delete link", |b| b.links.retain(|l| l.id != id));
            cx.say(tr("Link deleted. Undo brings it back."));
        }
    }
}

/// A button with a scene that opens a list of all scenes on the loom. `open` names the end
/// without a scene. Returns the new choice.
fn pick_scene(
    ui: &mut Ui,
    cx: &Cx,
    story: &Story,
    name: &str,
    open: &str,
    now: Option<NodeId>,
) -> Option<Option<NodeId>> {
    let t = cx.theme;
    let label = now.map_or(open.to_owned(), |id| card::scene_name(cx.book, id));
    let button = widgets::dropdown(ui, &t, "", name, &label, ui.available_width());
    ui.painter().rect_stroke(button.rect, 8.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
    let popup = Popup::from_toggle_button_response(&button)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .gap(4.0)
        .width(300.0);
    let id = popup.get_id();
    let picked = popup.show(|ui| {
        ui.set_width(300.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        let kept = ui.data(|d| d.get_temp::<String>(id));
        let just_opened = kept.is_none();
        let mut query = kept.unwrap_or_default();
        let hint = tr("Find a scene or chapter");
        let input = widgets::search(ui, &t, tr("Find a scene"), hint, &mut query);
        if just_opened {
            input.request_focus();
        }
        let found = matching(cx.book, story, &query);
        let mut picked = None;
        if query.trim().is_empty()
            && widgets::menu_choice(ui, &t, icons::CIRCLE, open, now.is_none()).clicked()
        {
            picked = Some(None);
        }
        let mut list = ScrollArea::vertical().max_height(250.0);
        if just_opened && let Some(at) = found.iter().position(|f| Some(f.0) == now) {
            list = list.vertical_scroll_offset((at as f32 - 3.0).max(0.0) * (ROW + 1.0));
        }
        list.show_rows(ui, ROW, found.len(), |ui, rows| {
            for (scene, place) in &found[rows] {
                if scene_row(ui, &t, &card::scene_name(cx.book, *scene), place, Some(*scene) == now).clicked()
                {
                    picked = Some(Some(*scene));
                }
            }
        });
        if found.is_empty() {
            ui.label(widgets::text(tr("No scene matches."), 12.5, 400.0, t.muted));
        }
        ui.data_mut(|d| d.insert_temp(id, query));
        if picked.is_some() {
            ui.close();
        }
        picked
    });
    match picked {
        Some(shown) => shown.inner.filter(|new| *new != now),
        None => {
            ui.data_mut(|d| d.remove::<String>(id));
            None
        }
    }
}

/// The scenes whose title or place has these words, with their places.
fn matching(book: &Book, story: &Story, query: &str) -> Vec<(NodeId, String)> {
    let mut places = tree::places(book);
    let wanted = lang::lower(book.language, query.trim());
    let has = |s: &str| lang::lower(book.language, s).contains(&wanted);
    let all = story.scenes.iter().map(|s| (s.id, places.remove(&s.id).unwrap_or_default()));
    all.filter(|(id, place)| wanted.is_empty() || has(&card::scene_name(book, *id)) || has(place)).collect()
}

fn scene_row(ui: &mut Ui, t: &Theme, name: &str, place: &str, on: bool) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    if on || r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 7.0, if on { t.selection } else { t.hover });
    }
    let (y, room) = (rect.center().y, rect.width() - 30.0);
    let place = widgets::line(ui, widgets::text(place, 11.5, 400.0, t.muted), room * 0.4);
    let name_line = widgets::text(name, 13.0, if on { 600.0 } else { 450.0 }, t.text);
    let name_line = widgets::line(ui, name_line, room - place.size().x - 10.0);
    widgets::paint_line(ui, rect.left() + 10.0, y, name_line);
    widgets::paint_line(ui, rect.right() - 14.0 - place.size().x, y, place);
    r.widget_info(|| WidgetInfo::selected(Role::MenuItem, true, on, name));
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::App, cx::View, prefs::Prefs, sample, session::Session, views::loom::layer::Target};
    use egui_kittest::{Harness, kittest::Queryable};
    use loom_core::{Counts, moment::Order};

    #[test]
    fn a_link_is_explained_turned_and_deleted() {
        let mut session = Session::new(sample::series(), None, None);
        session.nav.view = View::Loom;
        let link = session.book.links[0].clone();
        let mut session = Some(session);
        let mut h = Harness::builder().with_size(vec2(1280.0, 800.0)).build_ui_state(
            move |ui, app: &mut Option<App>| {
                app.get_or_insert_with(|| App::new(ui.ctx(), Prefs::default(), session.take())).ui(ui);
            },
            None,
        );
        h.run_steps(5);
        let find = |h: &mut Harness<Option<App>>| {
            let book = &h.state().as_ref().unwrap().session.as_ref().unwrap().book;
            book.links.iter().find(|l| l.id == link.id).cloned()
        };
        h.state_mut().as_mut().unwrap().views.loom.selected = Some(Target::Link(link.id));
        h.run_steps(20);
        h.get_by_label("Note").focus();
        h.run_steps(2);
        h.get_by_label("Note").type_text("Çünkü ");
        h.run_steps(3);
        assert!(find(&mut h).unwrap().note.contains("Çünkü "));
        h.get_by_label("Turn around").click();
        h.run_steps(5);
        let turned = find(&mut h).unwrap();
        assert_eq!((turned.from, turned.to), (link.to, link.from));
        h.get_by_label("Delete link").click();
        h.run_steps(20);
        assert!(find(&mut h).is_none() && h.query_by_label("Delete link").is_none());
        h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
        h.run_steps(5);
        assert_eq!(find(&mut h), Some(turned));
    }

    #[test]
    fn scenes_are_found_by_title_and_chapter() {
        let b = sample::series();
        let story = Story::new(&b, Order::Reading, &mut Counts::default(), |_| true);
        assert_eq!(matching(&b, &story, "").len(), 55);
        let by_title = matching(&b, &story, "çağan ");
        assert_eq!(by_title.len(), 1);
        assert_eq!(b.node(by_title[0].0).title, "Çağan makes a call");
        assert_eq!(matching(&b, &story, "low tide").len(), 3);
        assert!(matching(&b, &story, "nowhere").is_empty());
    }
}
