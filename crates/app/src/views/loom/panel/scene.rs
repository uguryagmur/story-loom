//! One scene: what happens, where, who is there, and what it is linked to.

use super::{long, section, title, way_row};
use crate::{
    cx::Cx,
    filter_bar::{DROPDOWN_ICON, dropdown_width, pick},
    i18n::{msg, tr},
    icons,
    theme::Theme,
    tree,
    views::loom::{LoomView, card, layer::Target},
    views::write::volume::length,
    widgets::{self, Choice, Pick},
};
use eframe::egui::*;
use loom_core::{
    Named, NodeId, Rgb, SheetKind, Status,
    story::{Story, ThreadId},
};

/// What a scene is made of, each with its own row of chips.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Teller,
    People,
    Place,
    Plots,
}

impl LoomView {
    pub(super) fn scene(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Story, id: NodeId) {
        let t = cx.theme;
        if cx.book.get(id).is_none() {
            return;
        }
        self.path(ui, cx, id);
        title(ui, cx, msg!("title##undo"), tr("Untitled scene"), |b| Some(b.title_mut(id)));
        let hint = tr("What happens, in a sentence or two");
        long(ui, cx, (msg!("synopsis##undo"), tr("Synopsis"), hint), 2, |b| {
            Some(&mut b.node_mut(id).synopsis)
        });
        ui.add_space(2.0);
        // A long status puts the words below it, rather than making the panel wider.
        ui.horizontal_wrapped(|ui| {
            status(ui, cx, id);
            let words = cx.counts.words(cx.book, id);
            let words = length(cx.book.language, words);
            ui.add(Label::new(widgets::text(words, 12.5, 500.0, t.muted)).extend());
        });
        for (part, heading) in [
            (Part::Teller, tr("Told by##a character")),
            (Part::People, tr("Also there##characters")),
            (Part::Place, tr("Place##in the story")),
            (Part::Plots, tr("Plotlines")),
        ] {
            section(ui, &t, heading);
            self.threads_of_scene(ui, cx, id, part, heading);
        }
        self.notes_here(ui, cx, story, id);
        self.links_here(ui, cx, id);
    }

    /// The book and chapter around the scene; a click goes there.
    fn path(&mut self, ui: &mut Ui, cx: &mut Cx, id: NodeId) {
        let (t, names) = (cx.theme, self.names());
        let color = t.tint(tree::color_of(cx.book, cx.book.volume_of(id)));
        let mut path: Vec<NodeId> =
            std::iter::successors(cx.book.parent(id), |up| cx.book.parent(*up)).collect();
        path.reverse();
        ui.scope(|ui| {
            // Set before the row is made, which takes its height from it.
            ui.spacing_mut().interact_size.y = 16.0;
            ui.spacing_mut().item_spacing = vec2(5.0, 1.0);
            ui.horizontal_wrapped(|ui| {
                for (nth, up) in path.into_iter().enumerate() {
                    let Some(name) = names.name(cx.book, up) else { continue };
                    let line = widgets::line(ui, widgets::text(&name, 12.0, 600.0, color), 230.0);
                    // The arrow belongs to the name after it, so that no line ends with one.
                    let indent = if nth > 0 { 16.0 } else { 0.0 };
                    let size = line.size() + vec2(indent, 0.0);
                    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
                    if nth > 0 {
                        let (at, font) =
                            (pos2(rect.left() + 6.0, rect.center().y), FontId::proportional(11.0));
                        ui.painter().text(at, Align2::CENTER_CENTER, icons::CHEVRON_RIGHT, font, t.faint);
                    }
                    let words = rect.with_min_x(rect.left() + indent);
                    widgets::paint_line(ui, words.left(), rect.center().y, line);
                    if r.hovered() || r.has_focus() {
                        ui.painter().hline(words.x_range(), rect.bottom(), Stroke::new(1.0, color));
                    }
                    let label = tr!("Go to: {name}", name = name);
                    r.widget_info(|| WidgetInfo::labeled(Role::Link, true, label.clone()));
                    if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        self.follow_to(cx, up);
                    }
                }
            });
        });
    }

    fn threads_of_scene(&mut self, ui: &mut Ui, cx: &mut Cx, id: NodeId, part: Part, heading: &str) {
        let (t, options) = (cx.theme, options(cx, part));
        let n = cx.book.node(id);
        let chosen: Vec<ThreadId> = match part {
            Part::Teller => n.pov.into_iter().map(ThreadId::Character).collect(),
            Part::People => {
                let others = n.characters.iter().filter(|p| n.pov != Some(**p));
                others.copied().map(ThreadId::Character).collect()
            }
            Part::Place => n.place.into_iter().map(ThreadId::Place).collect(),
            Part::Plots => n.plotlines.iter().copied().map(ThreadId::Plotline).collect(),
        };
        let mut pick = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            for o in options.iter().filter(|o| chosen.contains(&o.key)) {
                let icon = if part == Part::Teller { icons::FEATHER } else { "" };
                match chip(ui, &t, icon, &card::named(&o.name), t.tint(o.color), t.wash(o.color)) {
                    Some(Chip::Show) => self.select(cx, Some(Target::Thread(o.key))),
                    Some(Chip::Remove) => pick = Some(Pick::Remove(o.key)),
                    None => {}
                }
            }
            let one = matches!(part, Part::Teller | Part::Place);
            let (icon, name) = if one && !chosen.is_empty() {
                (icons::PENCIL, tr!("Change: {name}", name = heading))
            } else {
                (icons::PLUS, tr!("Add: {name}", name = heading))
            };
            let button = small_button(ui, &t, icon, &name);
            let popup = Popup::menu(&button).close_behavior(PopupCloseBehavior::CloseOnClickOutside).gap(4.0);
            popup.show(|ui| {
                let options = if part == Part::People {
                    let teller = cx.book.node(id).pov.map(ThreadId::Character);
                    options.iter().filter(|o| Some(o.key) != teller).cloned().collect()
                } else {
                    options.clone()
                };
                pick = pick::list(ui, &t, heading, cx.book.language, &options, &chosen, true);
                if one && pick.is_some() {
                    ui.close();
                }
            });
        });
        if let Some(pick) = pick {
            change(cx, id, part, pick);
        }
    }

    fn notes_here(&mut self, ui: &mut Ui, cx: &mut Cx, story: &Story, id: NodeId) {
        let t = cx.theme;
        let Some(at) = story.position(id) else { return };
        // The narrowest first: it says the most about this scene.
        let mut notes: Vec<_> = cx
            .book
            .notes
            .iter()
            .filter_map(|(id, n)| {
                let range = story.covered(&n.span).filter(|r| r.contains(&at))?;
                Some((range.len(), *id, n.clone()))
            })
            .collect();
        notes.sort_by_key(|n| n.0);
        section(ui, &t, tr("Notes"));
        ui.spacing_mut().item_spacing.y = 1.0;
        for (_, id, n) in notes {
            let icon = if n.important { icons::STAR } else { icons::STICKY_NOTE };
            let title = if n.title.trim().is_empty() { tr("Untitled note") } else { &n.title };
            let sign = widgets::text(icon, 13.0, 500.0, t.tint(n.color));
            if way_row(ui, &t, sign, 24.0, title, &n.text.replace('\n', " ")).clicked() {
                self.select(cx, Some(Target::Note(id)));
            }
        }
        if widgets::quiet(ui, &t, icons::PLUS, tr("New note here")).clicked() {
            self.new_note(cx, at..at + 1);
        }
        ui.spacing_mut().item_spacing.y = 5.0;
    }

    fn links_here(&mut self, ui: &mut Ui, cx: &mut Cx, id: NodeId) {
        let t = cx.theme;
        for (heading, icon, causes) in [
            (tr("Caused by##scenes"), icons::ARROW_LEFT, true),
            (tr("Leads to##scenes"), icons::ARROW_RIGHT, false),
        ] {
            let links = cx.book.links.iter().filter(|l| if causes { l.to == id } else { l.from == id });
            let links: Vec<_> = links.map(|l| (if causes { l.from } else { l.to }, l.note.clone())).collect();
            if links.is_empty() {
                continue;
            }
            section(ui, &t, heading);
            ui.spacing_mut().item_spacing.y = 1.0;
            for (other, note) in links {
                let sign = widgets::text(icon, 13.0, 500.0, t.accent);
                if way_row(ui, &t, sign, 24.0, &card::scene_name(cx.book, other), &note).clicked() {
                    self.follow_to(cx, other);
                }
            }
            ui.spacing_mut().item_spacing.y = 5.0;
        }
    }
}

fn status(ui: &mut Ui, cx: &mut Cx, id: NodeId) {
    let (t, now) = (cx.theme, cx.book.node(id).status);
    let label = format!("     {}", widgets::status_name(now));
    let width = (dropdown_width(ui, &label, 240.0) - DROPDOWN_ICON).max(132.0);
    let r = widgets::dropdown(ui, &t, "", tr("Status of the scene"), &label, width);
    ui.painter().rect_stroke(r.rect, 8.0, Stroke::new(1.0, t.line), StrokeKind::Inside);
    widgets::status_dot(ui.painter(), &t, pos2(r.rect.left() + 15.0, r.rect.center().y), now);
    widgets::menu(&r, 160.0, |ui| {
        for s in Status::ALL {
            let color = widgets::status_color(&t, s);
            if widgets::menu_color(ui, &t, color, widgets::status_name(s), s == now).clicked() && s != now {
                cx.edit("status##undo", |b| b.node_mut(id).status = s);
            }
        }
    });
}

fn options(cx: &Cx, part: Part) -> Vec<Choice<ThreadId>> {
    if part == Part::Plots {
        let choice = |(id, p): (&_, &Named)| Choice {
            key: ThreadId::Plotline(*id),
            name: p.name.clone(),
            color: p.color,
        };
        return cx.book.plotlines.iter().map(choice).collect();
    }
    let kind = if part == Part::Place { SheetKind::Place } else { SheetKind::Character };
    let sheets = cx.book.sheets.iter().filter(|(_, s)| s.kind == kind);
    sheets
        .map(|(id, s)| {
            let key = if part == Part::Place { ThreadId::Place(*id) } else { ThreadId::Character(*id) };
            Choice { key, name: s.name.clone(), color: s.color }
        })
        .collect()
}

fn change(cx: &mut Cx, scene: NodeId, part: Part, pick: Pick<ThreadId>) {
    let label = match part {
        Part::Teller => msg!("point of view"),
        Part::People => msg!("characters##undo"),
        Part::Place => msg!("place##undo"),
        Part::Plots => msg!("plotlines##undo"),
    };
    cx.edit(label, |b| {
        let (id, on) = match pick {
            Pick::Add(id) => (id, true),
            Pick::Remove(id) => (id, false),
            Pick::Create(name) => {
                let id = match part {
                    Part::Teller | Part::People => {
                        ThreadId::Character(b.add_sheet(SheetKind::Character, &name))
                    }
                    Part::Place => ThreadId::Place(b.add_sheet(SheetKind::Place, &name)),
                    Part::Plots => {
                        let (id, color) = (b.new_id(), Rgb::nth(b.plotlines.len()));
                        b.plotlines.insert(id, Named { name, color });
                        ThreadId::Plotline(id)
                    }
                };
                (id, true)
            }
        };
        let n = b.node_mut(scene);
        match id {
            ThreadId::Character(who) if part == Part::Teller => {
                n.pov = on.then_some(who);
                // Whoever tells the scene is in it.
                n.characters.insert(who);
            }
            ThreadId::Character(who) if on => _ = n.characters.insert(who),
            ThreadId::Character(who) => _ = n.characters.remove(&who),
            ThreadId::Place(place) => n.place = on.then_some(place),
            ThreadId::Plotline(line) if on => _ = n.plotlines.insert(line),
            ThreadId::Plotline(line) => _ = n.plotlines.remove(&line),
        }
    });
}

enum Chip {
    Show,
    Remove,
}
/// A coloured tag: a click on the name shows the thread on the loom, the cross takes it off.
fn chip(ui: &mut Ui, t: &Theme, icon: &str, name: &str, ink: Color32, wash: Color32) -> Option<Chip> {
    let room = ui.max_rect().width() - 50.0;
    let line = widgets::line(ui, widgets::text(name, 12.0, 550.0, ink), room.min(190.0));
    let left = if icon.is_empty() { 10.0 } else { 25.0 };
    let (rect, r) = ui.allocate_exact_size(vec2(left + line.size().x + 24.0, 24.0), Sense::click());
    let cross = rect.with_min_x(rect.right() - 21.0);
    let x = ui.interact(cross, r.id.with("remove"), Sense::click());
    ui.painter().rect_filled(rect, 12.0, wash);
    if r.hovered() || r.has_focus() {
        ui.painter().rect_stroke(rect, 12.0, Stroke::new(1.0, ink), StrokeKind::Inside);
    }
    let y = rect.center().y;
    if !icon.is_empty() {
        let at = pos2(rect.left() + 15.0, y);
        ui.painter().text(at, Align2::CENTER_CENTER, icon, FontId::proportional(12.0), ink);
    }
    widgets::paint_line(ui, rect.left() + left, y, line);
    let cross_ink = if x.hovered() || x.has_focus() { t.text } else { ink.gamma_multiply(0.6) };
    let at = cross.center() - vec2(1.0, 0.0);
    ui.painter().text(at, Align2::CENTER_CENTER, icons::X, FontId::proportional(10.5), cross_ink);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, tr!("Show: {name}", name = name)));
    x.widget_info(|| WidgetInfo::labeled(Role::Button, true, tr!("Take off: {name}##a scene", name = name)));
    let gone = x.on_hover_text(tr("Take off this scene")).clicked();
    let shown = r.on_hover_text(tr("Show on the loom")).clicked();
    if gone { Some(Chip::Remove) } else { shown.then_some(Chip::Show) }
}

fn small_button(ui: &mut Ui, t: &Theme, icon: &str, name: &str) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    let (fill, edge) = if r.hovered() { (t.hover, t.faint) } else { (Color32::TRANSPARENT, t.line) };
    let edge = if r.has_focus() { t.accent } else { edge };
    ui.painter().rect(rect, 12.0, fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, icon, FontId::proportional(12.0), t.muted);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    r.on_hover_text(name)
}
