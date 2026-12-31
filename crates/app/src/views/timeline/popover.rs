//! The small windows beside a lane, a link or a beat, and the menu of the canvas.

use super::{
    About, TimelineView,
    canvas::{self, Hit},
    edit::{self, Beside},
    plan::{Key, Plan, scene_name},
};
use crate::{
    app::sentences,
    cx::{Command, Cx},
    i18n::{count, msg, number, tr},
    icons, widgets,
};
use eframe::egui::{self, *};
use loom_core::{LinkId, PlotlineId, SheetKind};

impl TimelineView {
    pub(super) fn popovers(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some((about, anchor)) = self.popover {
            let mut open = true;
            let id = ui.make_persistent_id(("about", about));
            Popup::new(id, ui.ctx().clone(), anchor, ui.layer_id())
                .open_bool(&mut open)
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .gap(6.0)
                .show(|ui| {
                    ui.set_width(298.0);
                    ui.spacing_mut().item_spacing.y = 6.0;
                    let stay = match about {
                        About::Lane(key) => self.lane(ui, cx, key),
                        About::Link(id) => self.link_note(ui, cx, id),
                        About::Beat(i) => beat(ui, cx, i),
                    };
                    if !stay {
                        ui.close();
                    }
                });
            if !open && self.popover.is_some_and(|p| p.0 == about) {
                self.popover = None;
                cx.history.end_run();
            }
        }
        self.ask(ui.ctx(), cx);
    }

    /// Returns whether the window stays open.
    fn lane(&mut self, ui: &mut Ui, cx: &mut Cx, key: Key) -> bool {
        let t = cx.theme;
        let (mut name, mut color, kind) = match key {
            Key::Sheet(s) => match cx.book.sheets.get(&s) {
                Some(s) => (s.name.clone(), s.color, Some(s.kind)),
                None => return false,
            },
            Key::Plotline(p) => match cx.book.plotlines.get(&p) {
                Some(p) => (p.name.clone(), p.color, None),
                None => return false,
            },
            Key::Without => return false,
        };
        let r = widgets::field(ui, tr("Name"), tr("Name"), &mut name);
        if std::mem::take(&mut self.write_name) {
            r.request_focus();
        }
        let done = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let renamed = r.changed();
        let recoloured = widgets::colors(ui, &t, &mut color);
        if renamed || recoloured {
            cx.edit_run(if renamed { msg!("rename") } else { msg!("colour##undo") }, None, |b| match key {
                Key::Sheet(s) => {
                    if let Some(s) = b.sheet_mut(s) {
                        (s.name, s.color) = (name, color);
                    }
                }
                Key::Plotline(p) => {
                    if let Some(p) = b.plotlines.get_mut(&p) {
                        (p.name, p.color) = (name, color);
                    }
                }
                Key::Without => {}
            });
        }
        widgets::menu_line(ui, &t);
        ui.spacing_mut().item_spacing.y = 1.0;
        match key {
            Key::Sheet(s) => {
                if kind == Some(SheetKind::Character) {
                    let on = cx.nav.playhead.follow == Some(s);
                    let label = if on {
                        tr("Stop following##a character")
                    } else {
                        tr("Follow through the story##a character")
                    };
                    if widgets::menu_item(ui, &t, icons::ROUTE, label, None).clicked() {
                        cx.nav.playhead.follow = (!on).then_some(s);
                        return false;
                    }
                }
                let place = kind == Some(SheetKind::Place);
                let page = if place { tr("Open place page") } else { tr("Open character page") };
                if widgets::menu_item(ui, &t, icons::EXTERNAL_LINK, page, None).clicked() {
                    cx.commands.push(Command::OpenSheet(s));
                    return false;
                }
            }
            Key::Plotline(p) => {
                let used = edit::used(cx.book, key) > 0;
                let label = if used { tr("Delete plotline…") } else { tr("Delete plotline") };
                if widgets::menu_danger(ui, &t, icons::TRASH_2, label).clicked() {
                    if used {
                        self.asking = Some(p);
                    } else {
                        cx.edit("delete plotline", |b| b.remove_plotline(p));
                    }
                    return false;
                }
            }
            Key::Without => {}
        }
        !done
    }

    fn ask(&mut self, ctx: &Context, cx: &mut Cx) {
        let Some(id) = self.asking else { return };
        let Some(name) = cx.book.plotlines.get(&id).map(|p| p.name.clone()) else {
            self.asking = None;
            return;
        };
        let used = edit::used(cx.book, Key::Plotline(id));
        let scenes =
            count!(used, "{n} scene belongs to “{name}”.", "{n} scenes belong to “{name}”.", name = name);
        let body = sentences(&scenes, tr("The scenes stay, only the plotline goes. You can undo this."));
        if let Some(yes) = widgets::confirm(
            ctx,
            &cx.theme,
            "delete-plotline",
            tr("Delete this plotline?"),
            &body,
            tr("Delete##verb"),
        ) {
            self.asking = None;
            if yes {
                delete_plotline(cx, id);
            }
        }
    }

    fn link_note(&mut self, ui: &mut Ui, cx: &mut Cx, id: LinkId) -> bool {
        let t = cx.theme;
        let Some(link) = cx.book.links.iter().find(|l| l.id == id).cloned() else { return false };
        let (Some(from), Some(to)) = (cx.book.get(link.from), cx.book.get(link.to)) else { return false };
        let (from, to) = (scene_name(from).to_owned(), scene_name(to).to_owned());
        let ends = [(tr("Cause##of another scene"), &from), (tr("Effect##of another scene"), &to)];
        let label = |s: &str| widgets::text(s, 11.5, 500.0, t.muted);
        let width = |s: &str| widgets::line(ui, label(s), 120.0).size().x.ceil();
        let width = ends.iter().map(|e| width(e.0)).fold(44.0, f32::max);
        for (what, name) in ends {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.add_sized([width, 16.0], Label::new(label(what)).truncate().halign(Align::Min));
                ui.add(Label::new(widgets::text(name, 13.0, 600.0, t.text)).truncate());
            });
        }
        let story = cx.book.story_order();
        let at = |id| story.iter().position(|s| *s == id);
        if at(link.to) < at(link.from) {
            let text = format!("{}  {}", icons::TRIANGLE_ALERT, tr("The effect happens before its cause."));
            ui.label(widgets::text(text, 12.5, 600.0, t.danger));
            let help = tr(
                "In story order this scene comes before the one that leads to it. Move one of them, or turn the link around.",
            );
            ui.label(widgets::text(help, 12.0, 400.0, t.muted));
        }
        let mut note = link.note.clone();
        let r = widgets::field(ui, tr("Note##on a link"), tr("Why does it lead there?"), &mut note);
        if r.changed() {
            cx.edit_run("link note", None, |b| {
                if let Some(l) = b.links.iter_mut().find(|l| l.id == id) {
                    l.note = note;
                }
            });
        }
        let done = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        widgets::menu_line(ui, &t);
        ui.spacing_mut().item_spacing.y = 1.0;
        if widgets::menu_item(ui, &t, icons::REPEAT, tr("Turn around##the link"), None).clicked() {
            cx.edit("turn link", |b| edit::turn_link(b, id));
        }
        if widgets::menu_danger(ui, &t, icons::UNLINK, tr("Delete link")).clicked() {
            cx.edit("delete link", |b| b.links.retain(|l| l.id != id));
            return false;
        }
        !done
    }

    // --- the menu of the canvas ------------------------------------------------------------

    pub(super) fn context_menu(&mut self, cx: &mut Cx, canvas: &Response, plan: &Plan, over: Hit) {
        if canvas.secondary_clicked() {
            self.popover = None;
            self.menu = over;
            if let (Hit::Link(id), Some(at)) = (over, canvas.interact_pointer_pos()) {
                self.popover = Some((About::Link(id), Rect::from_pos(at).expand(6.0)));
            } else if let Some(c) = over.column() {
                cx.nav.node = Some(plan.columns[c].id);
                self.seen.0 = cx.nav.node;
            }
        }
        if matches!(self.menu, Hit::Link(_)) {
            return;
        }
        Popup::context_menu(canvas).show(|ui| {
            ui.set_min_width(220.0);
            ui.spacing_mut().item_spacing.y = 1.0;
            match self.menu.column().filter(|c| *c < plan.columns.len()) {
                Some(c) => self.scene_menu(ui, cx, plan, c),
                None => {
                    let t = cx.theme;
                    if widgets::menu_item(ui, &t, icons::PLUS, tr("New scene"), None).clicked() {
                        self.new_scene(cx);
                    }
                    if widgets::menu_item(ui, &t, icons::MAXIMIZE, tr("Show everything"), None).clicked() {
                        self.fit();
                    }
                }
            }
        });
    }

    fn scene_menu(&mut self, ui: &mut Ui, cx: &mut Cx, plan: &Plan, c: usize) {
        let (t, id) = (cx.theme, plan.columns[c].id);
        let mut item = |icon, label: &str| widgets::menu_item(ui, &t, icon, label, None).clicked();
        if item(icons::PEN_LINE, tr("Open in the editor")) {
            cx.commands.push(Command::Write(id));
        }
        let (lane, own) = match self.menu {
            Hit::Cell(_, l) => (Some(l), false),
            _ => (plan.columns[c].lanes.first().copied(), true),
        };
        let lane = lane.filter(|l| plan.lanes[*l].key != Key::Without);
        if let Some(l) = lane {
            let name = &plan.lanes[l].name;
            let (icon, label) = if own || plan.holds(c, l) {
                (icons::X, tr!("Take out of {name}##a scene, out of a lane", name = name))
            } else {
                (icons::PLUS, tr!("Add to {name}##a scene, to a lane", name = name))
            };
            if item(icon, &label) {
                canvas::toggle(cx, plan, c, l);
            }
        }
        if item(icons::LINK, tr("Link to another scene…")) {
            self.linking = Some(id);
        }
        let key = lane.map_or(Key::Without, |l| plan.lanes[l].key);
        for (label, after) in [(tr("New scene before"), false), (tr("New scene after"), true)] {
            if item(icons::PLUS, label) {
                self.add_scene(cx, Some(Beside { scene: id, after }), key);
            }
        }
        for (icon, label, on) in
            [(icons::ARROW_LEFT, tr("Move earlier"), false), (icons::ARROW_RIGHT, tr("Move later"), true)]
        {
            if item(icon, label) {
                self.shift(cx, plan, c, on);
            }
        }
        widgets::menu_line(ui, &t);
        if widgets::menu_danger(ui, &t, icons::TRASH_2, tr("Move to trash")).clicked() {
            cx.edit("move to trash", |b| b.trash_node(id));
            cx.say(tr("Moved to the trash. Undo brings it back."));
        }
    }

    /// Moves a scene past its neighbour.
    pub(super) fn shift(&mut self, cx: &mut Cx, plan: &Plan, c: usize, later: bool) {
        let to = if later { Some(c + 1) } else { c.checked_sub(1) };
        let Some(to) = to.and_then(|to| plan.columns.get(to)) else { return };
        let (id, to) = (plan.columns[c].id, Beside { scene: to.id, after: later });
        if let Some(place) = edit::destination(cx.book, cx.nav.playhead.order, id, to) {
            cx.edit("move scene", |b| edit::put(b, id, place));
        }
    }
}

fn delete_plotline(cx: &mut Cx, id: PlotlineId) {
    cx.edit("delete plotline", |b| b.remove_plotline(id));
}

fn beat(ui: &mut Ui, cx: &mut Cx, i: usize) -> bool {
    let t = cx.theme;
    let Some(beat) = cx.book.structure.as_ref().and_then(|s| s.beats.get(i)).cloned() else { return false };
    let (mut name, mut hint) = (beat.name.clone(), beat.hint.clone());
    let place =
        tr!("{n} % into the book##where a beat stands", n = number((beat.at * 100.0).round() as usize));
    ui.label(widgets::text(place, 11.5, 500.0, t.muted));
    let r = widgets::field(
        ui,
        tr("Name of the beat##turning point of a plot"),
        tr("Name of the beat##turning point of a plot"),
        &mut name,
    );
    let done = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let hinted = widgets::area(ui, tr("What happens here"), tr("What happens here"), &mut hint, 2).changed();
    if r.changed() || hinted {
        cx.edit_run("beat##undo", None, |b| {
            if let Some(b) = b.structure.as_mut().and_then(|s| s.beats.get_mut(i)) {
                (b.name, b.hint) = (name, hint);
            }
        });
    }
    widgets::menu_line(ui, &t);
    if widgets::menu_danger(ui, &t, icons::TRASH_2, tr("Remove beat")).clicked() {
        cx.edit("remove beat", |b| edit::remove_beat(b, i));
        return false;
    }
    !done
}
