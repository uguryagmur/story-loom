//! The selected scene on the right: what happens, who is there and what it is linked to.

use super::{
    About, TimelineView, edit,
    plan::{By, Key, Plan, scene_name},
};
use crate::{
    cx::{Command, Cx},
    i18n::{fill, msg, tr},
    icons,
    views::publish::books::shelf,
    widgets::{self, Choice, Pick},
};
use eframe::egui::*;
use loom_core::{Book, Link, NodeId, Rgb, SheetId, SheetKind, Status};
use std::collections::HashMap;

impl TimelineView {
    pub(super) fn panel(&mut self, ui: &mut Ui, cx: &mut Cx, plan: &Plan) {
        let t = cx.theme;
        let Some(id) = cx.nav.node.filter(|id| plan.column(*id).is_some()) else {
            widgets::empty(ui, &t, icons::CHART_GANTT, tr("No scene selected"), tr("Click a card."), None);
            return;
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if widgets::quiet(ui, &t, icons::PEN_LINE, tr("Open in the editor")).clicked() {
                cx.commands.push(Command::Write(id));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, &t, icons::X, tr("Close"), false).clicked() {
                    self.panel = false;
                }
            });
        });
        ScrollArea::vertical().id_salt(("scene", id)).auto_shrink([false, false]).show(ui, |ui| {
            // Every scene has its own fields, with their own cursor.
            ui.push_id(id, |ui| self.scene(ui, cx, id));
            ui.add_space(16.0);
        });
    }

    fn scene(&mut self, ui: &mut Ui, cx: &mut Cx, id: NodeId) {
        let t = cx.theme;
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.add_space(4.0);
        let mut title = cx.book.node(id).title.clone();
        let r = widgets::title_input(
            ui,
            &t,
            tr("Title##of a book, chapter or scene"),
            tr("Untitled scene"),
            &mut title,
            21.0,
        );
        if std::mem::take(&mut self.write_title) {
            r.request_focus();
        }
        if r.changed() {
            cx.edit_run("title##undo", None, |b| b.node_mut(id).title = title);
        }
        if r.lost_focus() {
            cx.history.end_run();
        }
        long(
            ui,
            cx,
            msg!("synopsis##undo"),
            tr("Synopsis"),
            tr("What happens, in a sentence or two"),
            3,
            |b| &mut b.node_mut(id).synopsis,
        );
        let heading = widgets::text(tr("Date in the story"), 12.0, 600.0, t.muted);
        let half = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
        // Below each other where the words are long.
        let columns = if widgets::line(ui, heading, f32::INFINITY).size().x <= half { 2 } else { 1 };
        ui.columns(columns, |ui| {
            ui.iter_mut().for_each(|ui| ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate));
            widgets::section(&mut ui[0], &t, tr("Status##of a scene"));
            status(&mut ui[0], cx, id);
            let last = &mut ui[columns - 1];
            widgets::section(last, &t, tr("Date in the story"));
            date(last, cx, id);
        });
        teller(ui, cx, id);
        for (by, name, undo) in [
            (By::Characters, tr("Characters##people in the story"), msg!("characters##undo")),
            (By::Plotlines, tr("Plotlines"), msg!("plotlines##undo")),
            (By::Places, tr("Place##in the story"), msg!("place##undo")),
        ] {
            lanes(ui, cx, id, by, name, undo);
        }
        for (name, hint, undo, before) in [
            (tr("Before the scene"), tr("How things stand when it starts"), msg!("before the scene"), true),
            (tr("After the scene"), tr("What has changed"), msg!("after the scene"), false),
        ] {
            widgets::section(ui, &t, name);
            long(ui, cx, undo, name, hint, 1, |b| {
                let n = b.node_mut(id);
                if before { &mut n.before } else { &mut n.after }
            });
        }
        self.links(ui, cx, id);
    }

    fn links(&mut self, ui: &mut Ui, cx: &mut Cx, id: NodeId) {
        let t = cx.theme;
        let story: HashMap<_, _> = cx.book.story_order().iter().enumerate().map(|(i, s)| (*s, i)).collect();
        let home = cx.book.is_series().then(|| cx.book.volume_of(id));
        for (heading, out) in
            [(tr("Caused by##heading above scenes"), false), (tr("Leads to##heading above scenes"), true)]
        {
            // Also those to scenes of books that are not shown.
            let ends = |l: &Link| if out { (l.from, l.to) } else { (l.to, l.from) };
            let links: Vec<_> = cx
                .book
                .links
                .iter()
                .filter(|l| ends(l).0 == id && story.contains_key(&ends(l).1))
                .map(|l| (l.id, ends(l).1, story[&l.to] < story[&l.from]))
                .collect();
            if links.is_empty() && !out {
                continue;
            }
            widgets::section(ui, &t, heading);
            for (link, other, wrong) in links {
                let mut name = scene_name(cx.book.node(other)).to_owned();
                let volume = home.map(|_| cx.book.volume_of(other)).filter(|v| Some(*v) != home);
                if let Some(book) = shelf(cx.book).into_iter().find(|b| Some(b.id) == volume) {
                    name = fill("{name} · {book}", &[("name", &name), ("book", &book.name)]);
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let edit = widgets::icon_button(ui, &t, icons::ELLIPSIS, tr("Edit link"), false);
                        if edit.clicked() {
                            self.popover = Some((About::Link(link), edit.rect));
                        }
                        let (icon, color) =
                            if wrong { (icons::TRIANGLE_ALERT, t.danger) } else { (icons::LINK_2, t.muted) };
                        let label = widgets::text(format!("{icon}  {name}"), 13.0, 500.0, color);
                        let button = Button::new(label).frame_when_inactive(false).truncate();
                        let r = ui.add_sized([ui.available_width(), 28.0], button.right_text(""));
                        r.widget_info(|| WidgetInfo::labeled(Role::Link, true, &name));
                        if r.on_hover_text(tr("Go to this scene")).clicked() {
                            cx.nav.node = Some(other);
                        }
                    });
                });
            }
            if out && widgets::quiet(ui, &t, icons::PLUS, tr("Link to another scene…")).clicked() {
                self.linking = Some(id);
            }
        }
    }
}

/// A longer text of the scene. `undo` names the change in the undo menu.
fn long(
    ui: &mut Ui,
    cx: &mut Cx,
    undo: &'static str,
    name: &str,
    hint: &str,
    rows: usize,
    get: impl Fn(&mut Book) -> &mut String,
) {
    let mut value = get(cx.book).clone();
    let r = widgets::area(ui, name, hint, &mut value, rows);
    if r.changed() {
        cx.edit_run(undo, None, |b| *get(b) = value);
    }
    if r.lost_focus() {
        cx.history.end_run();
    }
}

fn date(ui: &mut Ui, cx: &mut Cx, id: NodeId) {
    let mut when = cx.book.node(id).when.clone();
    let hint = tr("Day 2, winter…##example of a date in the story");
    let r = widgets::field(ui, tr("Date in the story"), hint, &mut when);
    if r.changed() {
        cx.edit_run("date##undo", None, |b| b.node_mut(id).when = when);
    }
    if r.lost_focus() {
        cx.history.end_run();
    }
}

fn status(ui: &mut Ui, cx: &mut Cx, id: NodeId) {
    let (t, now, width) = (cx.theme, cx.book.node(id).status, ui.available_width());
    let r = widgets::dropdown(ui, &t, "", tr("Status##of a scene"), widgets::status_name(now), width);
    ui.painter().rect_stroke(r.rect, 8.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
    widgets::menu(&r, width.max(150.0), |ui| {
        for s in Status::ALL {
            let color = widgets::status_color(&t, s);
            if widgets::menu_color(ui, &t, color, widgets::status_name(s), s == now).clicked() {
                cx.edit("status##undo", |b| b.node_mut(id).status = s);
            }
        }
    });
}

fn sheets(book: &Book, kind: SheetKind) -> impl Iterator<Item = (SheetId, &str, Rgb)> {
    book.sheets.iter().filter(move |(_, s)| s.kind == kind).map(|(id, s)| (*id, s.name.as_str(), s.color))
}

fn teller(ui: &mut Ui, cx: &mut Cx, id: NodeId) {
    let (t, name) = (cx.theme, tr("Point of view"));
    widgets::section(ui, &t, name);
    let options: Vec<_> = sheets(cx.book, SheetKind::Character)
        .map(|(key, name, color)| Choice { key, name: name.into(), color })
        .collect();
    let chosen: Vec<_> = cx.book.node(id).pov.into_iter().collect();
    let language = cx.book.language;
    let Some(pick) = widgets::chips(ui, &t, name, language, false, &chosen, &options) else { return };
    cx.edit("point of view##undo", |b| {
        let who = match pick {
            Pick::Add(s) => Some(s),
            Pick::Remove(_) => None,
            Pick::Create(name) => Some(b.add_sheet(SheetKind::Character, &name)),
        };
        let n = b.node_mut(id);
        n.pov = who;
        // Whoever tells the scene is in it.
        n.characters.extend(who);
    });
}

fn lanes(ui: &mut Ui, cx: &mut Cx, id: NodeId, by: By, name: &str, undo: &'static str) {
    let t = cx.theme;
    widgets::section(ui, &t, name);
    let of = |kind| -> Vec<Choice<Key>> {
        let choice = |(key, name, color): (SheetId, &str, Rgb)| Choice {
            key: Key::Sheet(key),
            name: name.into(),
            color,
        };
        sheets(cx.book, kind).map(choice).collect()
    };
    let n = cx.book.node(id);
    let (options, chosen): (Vec<_>, Vec<_>) = match by {
        By::Characters => (of(SheetKind::Character), n.characters.iter().copied().map(Key::Sheet).collect()),
        By::Places => (of(SheetKind::Place), n.place.into_iter().map(Key::Sheet).collect()),
        By::Plotlines => {
            let choice = |(key, p): (&_, &loom_core::Named)| Choice {
                key: Key::Plotline(*key),
                name: p.name.clone(),
                color: p.color,
            };
            let all = cx.book.plotlines.iter().map(choice).collect();
            (all, n.plotlines.iter().copied().map(Key::Plotline).collect())
        }
    };
    let (language, many) = (cx.book.language, by != By::Places);
    let Some(pick) = widgets::chips(ui, &t, name, language, many, &chosen, &options) else { return };
    cx.edit(undo, |b| {
        let (key, on) = match pick {
            Pick::Add(k) => (k, true),
            Pick::Remove(k) => (k, false),
            Pick::Create(name) => (edit::add_lane(b, by, &name), true),
        };
        edit::set_lane(b, id, key, on);
    });
}
