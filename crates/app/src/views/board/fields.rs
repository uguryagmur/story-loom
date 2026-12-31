//! What can be changed about a book, part, chapter or scene without opening it.

use super::desk::Desk;
use crate::{
    cx::Cx,
    filter_bar::pick,
    i18n::{msg, tr},
    icons,
    views::write::volume::goal_name,
    widgets::{self, Choice, Pick},
};
use eframe::egui::*;
use loom_core::{Book, LabelId, Named, Node, NodeId, PlotlineId, Rgb, SheetId, SheetKind, Status};
use std::collections::{BTreeMap, BTreeSet};

/// A text of one line or a few.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Title,
    Synopsis,
    When,
    Goal,
}

/// Things of the book that a scene can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Set {
    Pov,
    Characters,
    Place,
    Plotlines,
    Labels,
}

impl Set {
    pub fn name(self) -> &'static str {
        match self {
            Set::Pov => tr("Point of view"),
            Set::Characters => tr("Characters##people in the story"),
            Set::Place => tr("Place##in the story"),
            Set::Plotlines => tr("Plotlines"),
            Set::Labels => tr("Labels##coloured marks for scenes"),
        }
    }
    /// Whether a scene can have more than one.
    fn many(self) -> bool {
        !matches!(self, Set::Pov | Set::Place)
    }

    fn keys(self, n: &Node) -> Vec<u64> {
        match self {
            Set::Pov => n.pov.iter().map(|k| k.0).collect(),
            Set::Characters => n.characters.iter().map(|k| k.0).collect(),
            Set::Place => n.place.iter().map(|k| k.0).collect(),
            Set::Plotlines => n.plotlines.iter().map(|k| k.0).collect(),
            Set::Labels => n.labels.iter().map(|k| k.0).collect(),
        }
    }
    /// Names and colours of what the scene has; what no longer exists is left out.
    pub fn of<'a>(self, book: &'a Book, n: &Node) -> Vec<(&'a str, Rgb)> {
        let named = |n: &'a Named| (n.name.as_str(), n.color);
        let sheet = |k: &SheetId| book.sheets.get(k).map(|s| (s.name.as_str(), s.color));
        match self {
            Set::Pov => n.pov.iter().filter_map(sheet).collect(),
            Set::Characters => n.characters.iter().filter_map(sheet).collect(),
            Set::Place => n.place.iter().filter_map(sheet).collect(),
            Set::Plotlines => n.plotlines.iter().filter_map(|k| book.plotlines.get(k).map(named)).collect(),
            Set::Labels => n.labels.iter().filter_map(|k| book.labels.get(k).map(named)).collect(),
        }
    }

    fn options(self, book: &Book) -> Vec<Choice<u64>> {
        let named = |(key, n): (u64, &Named)| Choice { key, name: n.name.clone(), color: n.color };
        match self {
            Set::Plotlines => book.plotlines.iter().map(|(k, n)| named((k.0, n))).collect(),
            Set::Labels => book.labels.iter().map(|(k, n)| named((k.0, n))).collect(),
            _ => {
                let of_kind = book.sheets.iter().filter(|(_, s)| s.kind == self.sheet());
                of_kind.map(|(k, s)| Choice { key: k.0, name: s.name.clone(), color: s.color }).collect()
            }
        }
    }
    fn sheet(self) -> SheetKind {
        if self == Set::Place { SheetKind::Place } else { SheetKind::Character }
    }

    fn create(self, book: &mut Book, name: &str) -> u64 {
        fn add<K: Ord + Copy + From<u64>>(all: &mut BTreeMap<K, Named>, key: u64, name: &str) -> u64 {
            all.insert(key.into(), Named { name: name.into(), color: Rgb::nth(all.len()) });
            key
        }
        match self {
            Set::Plotlines => {
                let key: PlotlineId = book.new_id();
                add(&mut book.plotlines, key.0, name)
            }
            Set::Labels => {
                let key: LabelId = book.new_id();
                add(&mut book.labels, key.0, name)
            }
            _ => book.add_sheet(self.sheet(), name).0,
        }
    }

    fn change(self, book: &mut Book, id: NodeId, pick: &Pick<u64>) {
        fn toggle<K: Ord>(set: &mut BTreeSet<K>, key: K, on: bool) {
            if on {
                set.insert(key);
            } else {
                set.remove(&key);
            }
        }
        let (key, on) = match pick {
            Pick::Add(k) => (*k, true),
            Pick::Remove(k) => (*k, false),
            Pick::Create(name) => (self.create(book, name), true),
        };
        let n = book.node_mut(id);
        match self {
            Set::Pov => {
                n.pov = on.then_some(SheetId(key));
                // Whoever tells the scene is in it.
                if on {
                    n.characters.insert(SheetId(key));
                }
            }
            Set::Characters => toggle(&mut n.characters, SheetId(key), on),
            Set::Place => n.place = on.then_some(SheetId(key)),
            Set::Plotlines => toggle(&mut n.plotlines, PlotlineId(key), on),
            Set::Labels => toggle(&mut n.labels, LabelId(key), on),
        }
    }
    fn undo_label(self) -> &'static str {
        match self {
            Set::Pov => msg!("point of view##undo"),
            Set::Characters => msg!("characters##undo"),
            Set::Place => msg!("place##undo"),
            Set::Plotlines => msg!("plotlines##undo"),
            Set::Labels => msg!("labels##undo"),
        }
    }
}

/// The inside of a menu to choose what the scene has.
pub fn pick(ui: &mut Ui, cx: &mut Cx, id: NodeId, set: Set) {
    let t = cx.theme;
    let chosen = set.keys(cx.book.node(id));
    let options = set.options(cx.book);
    let picked = pick::list(ui, &t, set.name(), cx.book.language, &options, &chosen, true);
    if let Some(p) = picked {
        cx.edit(set.undo_label(), |b| set.change(b, id, &p));
        if !set.many() {
            ui.close();
        }
    }
    if let [only] = chosen[..]
        && !set.many()
    {
        widgets::menu_line(ui, &t);
        if widgets::menu_item(ui, &t, icons::X, tr("Leave empty"), None).clicked() {
            cx.edit(set.undo_label(), |b| set.change(b, id, &Pick::Remove(only)));
            ui.close();
        }
    }
}

/// The inside of a menu to choose the status.
pub fn status(ui: &mut Ui, cx: &mut Cx, id: NodeId) {
    let t = cx.theme;
    ui.set_min_width(150.0);
    let now = cx.book.node(id).status;
    for s in Status::ALL {
        let name = widgets::status_name(s);
        if widgets::menu_color(ui, &t, widgets::status_color(&t, s), name, s == now).clicked() {
            if s != now {
                cx.edit("status##undo", |b| b.node_mut(id).status = s);
            }
            ui.close();
        }
    }
}

/// The input for one text of the node that is being edited.
pub fn input(ui: &mut Ui, cx: &mut Cx, desk: &mut Desk, id: NodeId, field: Field, look: Look) -> Response {
    let t = cx.theme;
    let n = cx.book.node(id);
    if field == Field::Goal {
        let mut goal = n.word_goal;
        let (name, undo) = goal_name(cx.book.language);
        let r = widgets::number_field(ui, name, tr("No goal"), &mut goal);
        if r.changed() {
            cx.edit_run(undo, None, |b| b.node_mut(id).word_goal = goal);
        }
        desk.take_focus(&r, field);
        return r;
    }
    let (text, name, undo) = match field {
        Field::Title => (cx.book.title_of(id), tr("Title##of a book, chapter or scene"), msg!("rename")),
        Field::Synopsis => (n.synopsis.as_str(), tr("Synopsis"), msg!("synopsis##undo")),
        _ => (n.when.as_str(), tr("Date in the story"), msg!("date##undo")),
    };
    let mut value = text.to_owned();
    let r = match (field, &look) {
        (Field::Title, Look::Card(size, hint)) => widgets::title_input(ui, &t, name, hint, &mut value, *size),
        (Field::Synopsis, _) => {
            let hint = tr("What happens, in a sentence or two");
            let r = widgets::input(ui, &mut value, Some(FontId::proportional(13.0)), true, |edit| {
                let edit = edit
                    .hint_text(widgets::text(hint, 13.0, 400.0, t.faint))
                    .desired_width(f32::INFINITY)
                    .desired_rows(3);
                match look {
                    Look::Card(..) => edit.frame(Frame::NONE).margin(Margin::ZERO),
                    Look::Cell => edit.margin(Margin::symmetric(10, 7)),
                }
            });
            r.widget_info(|| WidgetInfo::labeled(Role::MultilineTextInput, true, name));
            r
        }
        (Field::When, _) => {
            widgets::field(ui, name, tr("Day 2, winter…##example of a date in the story"), &mut value)
        }
        _ => widgets::field(ui, name, name, &mut value),
    };
    if r.changed() {
        cx.edit_run(undo, None, |b| match field {
            Field::Title => *b.title_mut(id) = value,
            Field::Synopsis => b.node_mut(id).synopsis = value,
            _ => b.node_mut(id).when = value,
        });
    }
    desk.take_focus(&r, field);
    r
}

/// How an input looks.
pub enum Look {
    /// Part of a card or heading: size of the title and what stands for it while it is empty.
    Card(f32, String),
    /// Over a cell of the outline.
    Cell,
}
