//! Who is where, and who meets whom: the weave, in which everybody is a thread and those who
//! meet come together, or one row for everybody.

mod columns;
mod drawing;
mod heads;
mod heights;
mod order;
mod refine;
mod ribbon;
mod rows;
mod weave;

use crate::{
    cx::Cx,
    i18n::{msg, tr},
    icons, tree,
    views::loom::{
        brief::Mark,
        layer::{About, Layer, Stage, Target},
        line::Line,
    },
    widgets,
};
use eframe::egui::*;
use loom_core::{
    SheetId,
    story::{Story, Thread, ThreadId},
};
use std::{cell::RefCell, cmp::Reverse, ops::Range, rc::Rc};
use weave::Weave;

/// So many characters are shown at first.
const FEW: usize = 14;
/// How far from a thread the mouse still finds it.
const REACH: f32 = 7.0;

#[derive(Default)]
pub struct Characters {
    story: Rc<Story>,
    /// Who tells every scene.
    tellers: Vec<Option<ThreadId>>,
    rows: bool,
    all: bool,
    /// Selected, but not one of the most present: shown as well.
    guest: Option<ThreadId>,
    /// Positions in the characters of the story, in the order of their first scene.
    shown: Vec<usize>,
    weave: Weave,
    /// The names inside the weave as they were drawn last.
    labels: RefCell<Vec<(Rect, usize)>>,
    /// The name in the head that was clicked, and the one the mouse is on.
    picked: Option<Target>,
    pointed: Option<Target>,
}

impl Characters {
    fn person(&self, who: usize) -> &Thread {
        &self.story.characters[self.shown[who]]
    }
    /// The first scene somebody is in.
    fn first(&self, who: usize) -> Range<usize> {
        let first = self.person(who).scenes.first().map_or(0, |s| *s as usize);
        first..first + 1
    }
    /// How many there are to choose from. A weave needs scenes, a row can wait for them.
    fn total(&self) -> usize {
        self.story.characters.iter().filter(|c| self.rows || !c.scenes.is_empty()).count()
    }
    fn lifted(&self, stage: &Stage, who: usize) -> bool {
        let target = Some(Target::Thread(self.person(who).id));
        [stage.hovered, stage.selected, self.pointed].contains(&target)
    }

    /// Chooses who is shown and weaves them.
    fn arrange(&mut self) {
        let people = &self.story.characters;
        let mut shown: Vec<usize> =
            (0..people.len()).filter(|i| self.rows || !people[*i].scenes.is_empty()).collect();
        if !self.all {
            shown.sort_by_key(|i| Reverse(people[*i].scenes.len()));
            let guest = shown.iter().skip(FEW).copied().find(|i| Some(people[*i].id) == self.guest);
            shown.truncate(FEW);
            shown.extend(guest);
        }
        shown.sort_by_key(|i| people[*i].scenes.first().map_or(u32::MAX, |s| *s));
        let threads: Vec<_> = shown.iter().map(|i| &people[*i].scenes[..]).collect();
        let threads = if self.rows { vec![] } else { threads };
        self.weave.follow(&self.story, &threads);
        self.shown = shown;
    }

    fn change(cx: &mut Cx, who: SheetId, scene: loom_core::NodeId, on: bool) {
        cx.edit(if on { msg!("add character") } else { msg!("take out character") }, |b| {
            let n = b.node_mut(scene);
            if on {
                n.characters.insert(who);
            } else {
                n.characters.remove(&who);
                // Who leaves a scene no longer tells it.
                n.pov = n.pov.filter(|p| *p != who);
            }
        });
    }
}

/// How bright somebody is in some scenes. A selected thread is bright on its whole way.
fn light(stage: &Stage, id: ThreadId, scenes: Range<usize>) -> f32 {
    if stage.selected == Some(Target::Thread(id)) {
        return 1.0;
    }
    let scenes = scenes.map(|i| stage.focus.scene(i)).fold(0.0, f32::max);
    scenes.min(stage.focus.thread(id))
}

impl Layer for Characters {
    fn about(&self) -> About {
        About {
            id: "characters",
            icon: icons::USERS,
            name: tr("Characters##people in the story"),
            hint: tr("Who is where, and who meets whom"),
        }
    }

    fn prepare(&mut self, line: &Line, cx: &Cx) {
        self.story = line.story.clone();
        self.tellers = line.nodes.iter().map(|n| n.pov.map(ThreadId::Character)).collect();
        (self.rows, self.all) = (cx.prefs.loom.rows, cx.prefs.loom.all.contains(self.about().id));
        self.arrange();
    }

    fn brief(&self, story: &Story, _: &Cx) -> Vec<Mark> {
        Mark::crowd(story.scenes.len(), story.characters.iter().map(|t| &t.scenes[..]))
    }

    fn height(&self) -> f32 {
        if self.rows { self.shown.len() as f32 * rows::ROW } else { self.weave.height() }
    }

    fn empty(&self) -> &'static str {
        tr("Characters appear here once they are in a scene.")
    }

    fn head(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage) {
        let before = self.pointed.take();
        if self.weave.go_on() {
            ui.ctx().request_repaint();
        }
        if self.rows {
            self.head_of_rows(ui, cx, stage);
        } else {
            self.head_of_weave(ui, cx, stage);
        }
        if let Some(Target::Thread(id @ ThreadId::Character(_))) = stage.selected
            && self.guest != Some(id)
            && !self.shown.iter().any(|i| self.story.characters[*i].id == id)
        {
            self.guest = Some(id);
            self.arrange();
            ui.ctx().request_repaint();
        }
        if before != self.pointed {
            ui.ctx().request_repaint();
        }
    }

    fn picked(&mut self) -> Option<Target> {
        self.picked.take()
    }

    fn tools(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        if self.story.characters.is_empty() {
            return;
        }
        ui.spacing_mut().item_spacing.x = 6.0;
        let forms = [
            (true, "", tr("Rows##one for each character")),
            (false, "", tr("Weave##threads of the characters")),
        ];
        let mut changed = widgets::segmented(ui, &t, &mut self.rows, &forms);
        let total = self.total();
        if total > FEW {
            let label = if self.all {
                tr("Show fewer people").to_owned()
            } else {
                tr!("Show all {n}", n = widgets::number(total))
            };
            if widgets::quiet(ui, &t, icons::USERS, &label).clicked() {
                self.all = !self.all;
                changed = true;
            }
        }
        if changed {
            cx.prefs.loom.rows = self.rows;
            cx.prefs.loom.set_all(self.about().id, self.all);
            self.arrange();
            ui.ctx().request_repaint();
        }
    }

    fn paint(&self, p: &Painter, _: &Cx, stage: &Stage) {
        if self.rows {
            self.paint_rows(p, stage);
        } else {
            self.paint_weave(p, stage);
        }
    }

    fn hit(&self, _: &Cx, stage: &Stage, at: Pos2) -> Option<Target> {
        if self.rows {
            return self.hit_in_rows(stage, at);
        }
        let on_name = self.labels.borrow().iter().find(|(r, _)| r.contains(at)).map(|l| l.1);
        let who = on_name.or_else(|| {
            let lines = self.weave.at(stage)?;
            let near = (0..self.shown.len()).filter(|w| lines.ends(*w).expand(2.0).contains(at.x));
            let far = near.map(|w| {
                // A steep thread is near if it passes the height of the mouse close by.
                let y = [-3.0, 0.0, 3.0].map(|x| lines.along(w, at.x + x).y);
                let (high, low) = (y[0].min(y[1]).min(y[2]), y[0].max(y[1]).max(y[2]));
                (w, (high - at.y).max(at.y - low).max(0.0))
            });
            far.filter(|f| f.1 < REACH).min_by(|a, b| a.1.total_cmp(&b.1)).map(|f| f.0)
        })?;
        Some(Target::Thread(self.person(who).id))
    }

    fn place(&self, stage: &Stage, target: Target) -> Option<Rect> {
        if self.rows {
            return self.place_in_rows(stage, target);
        }
        let Target::Thread(id) = target else { return None };
        let who = (0..self.shown.len()).find(|w| self.person(*w).id == id)?;
        let lines = self.weave.at(stage)?;
        let there = |c: &usize| lines.level.columns.part[lines.level.columns.cell(*c, who)] > 0.0;
        let on_screen = |x: &f32| stage.clip.x_range().contains(*x);
        let x = lines.shown().filter(there).map(|c| lines.middle(c)).find(on_screen)?;
        Some(Rect::from_center_size(pos2(x, lines.along(who, x).y), Vec2::splat(8.0)))
    }

    fn click(&mut self, cx: &mut Cx, _: &Stage, target: Target) -> bool {
        let Target::Crossing(ThreadId::Character(who), scene) = target else { return false };
        Self::change(cx, who, scene, true);
        true
    }

    fn menu(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage, target: Option<Target>, at: Pos2) {
        let (id, on) = match target {
            Some(Target::Thread(id)) => (id, false),
            Some(Target::Crossing(id, _)) => (id, true),
            _ => return,
        };
        let (Some(scene), Some(person)) = (stage.axis.at(at.x), stage.story.thread(id)) else { return };
        let ThreadId::Character(who) = id else { return };
        let there = person.scenes.binary_search(&(scene as u32)).is_ok();
        if stage.axis.scale < 6.0 || there == on {
            return;
        }
        let scene = stage.story.scenes[scene].id;
        let name = tree::name(cx.book, scene, None);
        let clicked = if on {
            let label = tr!("Add to “{name}”", name = name);
            widgets::menu_item(ui, &cx.theme, icons::PLUS, &label, None).clicked()
        } else {
            let label = tr!("Take out of “{name}”", name = name);
            widgets::menu_danger(ui, &cx.theme, icons::X, &label).clicked()
        };
        if clicked {
            Self::change(cx, who, scene, on);
        }
        widgets::menu_line(ui, &cx.theme);
    }
}

#[cfg(test)]
mod tests;
