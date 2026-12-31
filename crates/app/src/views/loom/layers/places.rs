//! What happens where: a lane for every place, and the way of the story from one to the next.

mod lanes;
mod paint;

use crate::{
    cx::{Command, Cx},
    i18n::{msg, tr},
    icons, tree,
    views::loom::{
        brief::{Ink, Mark},
        layer::{About, Detail, Layer, Pull, Stage, Target},
        line::Line,
    },
    widgets,
};
use eframe::egui::*;
use lanes::{Lane, Step};
use loom_core::{
    NodeId, SheetId,
    story::{Story, ThreadId},
};
pub(super) use paint::line;
use std::ops::Range;

const LANE: f32 = 26.0;

/// A scene on its way to another place.
#[derive(Clone, Copy)]
struct Drag {
    scene: usize,
    row: usize,
    to: Option<usize>,
}

#[derive(Default)]
pub struct Places {
    lanes: Vec<Lane>,
    /// The lanes that are shown, and the way of the story through them.
    rows: Vec<usize>,
    steps: Vec<Step>,
    all: bool,
    selected: Option<SheetId>,
    picked: Option<Target>,
    drag: Option<Drag>,
}

fn place_of(target: Option<Target>) -> Option<SheetId> {
    match target {
        Some(Target::Thread(ThreadId::Place(id)) | Target::Crossing(ThreadId::Place(id), _)) => Some(id),
        _ => None,
    }
}
fn cell(stage: &Stage, scenes: &Range<usize>, row: usize) -> Rect {
    let top = stage.body.top() + row as f32 * LANE;
    Rect::from_x_y_ranges(stage.axis.cells(scenes), top..=top + LANE)
}

impl Places {
    fn arrange(&mut self) {
        self.rows = lanes::rows(&self.lanes, self.all, self.selected);
        self.steps = lanes::steps(&self.lanes, &self.rows);
    }
    fn lane(&self, row: usize) -> &Lane {
        &self.lanes[self.rows[row]]
    }
    fn row_of(&self, place: SheetId) -> Option<usize> {
        self.rows.iter().position(|i| self.lanes[*i].id == place)
    }
    /// The scene and the lane under a point.
    fn at(&self, stage: &Stage, at: Pos2) -> Option<(usize, usize)> {
        Some((stage.axis.at(at.x)?, stage.row_at(LANE, self.rows.len(), at.y)?))
    }

    fn name(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage, row: usize) {
        let t = &stage.t;
        let lane = &self.lanes[self.rows[row]];
        let thread = ThreadId::Place(lane.id);
        let target = Some(Target::Thread(thread));
        let rect = Rect::from_min_size(
            pos2(stage.head.left() + 6.0, stage.head.top() + row as f32 * LANE),
            vec2(stage.head.width() - 12.0, LANE),
        );
        let r = ui.interact(rect, ui.scope_id().with(lane.id), Sense::click());
        let on = stage.selected == target;
        if on || r.hovered() || place_of(stage.hovered) == Some(lane.id) {
            ui.painter().rect_filled(rect.shrink(1.0), 7.0, if on { t.selection } else { t.hover });
        }
        let y = rect.center().y;
        let dot = pos2(rect.left() + 13.0, y);
        let color = stage.of_thread(t.tint(lane.color), thread);
        if lane.scenes > 0 {
            ui.painter().circle_filled(dot, 4.5, color);
        } else {
            ui.painter().circle_stroke(dot, 4.0, Stroke::new(1.5, color));
        }
        let count =
            widgets::text(widgets::number(lane.scenes), 11.5, 450.0, stage.of_thread(t.muted, thread));
        let count = widgets::line(ui, count, 60.0);
        let end = rect.right() - 8.0 - count.size().x;
        let shown = if lane.name.trim().is_empty() { tr("Without a name") } else { &lane.name };
        let ink = stage.of_thread(t.text, thread);
        let name = widgets::text(shown, 12.5, if on { 600.0 } else { 500.0 }, ink);
        widgets::paint_line(ui, rect.left() + 24.0, y, widgets::line(ui, name, end - rect.left() - 32.0));
        widgets::paint_line(ui, end, y, count);
        r.widget_info(|| WidgetInfo::selected(Role::Button, true, on, shown));
        if r.clicked() {
            self.picked = target;
        }
        Popup::context_menu(&r).show(|ui| {
            ui.set_min_width(180.0);
            if widgets::menu_item(ui, t, icons::NOTEBOOK_PEN, tr("Open the sheet"), None).clicked() {
                cx.commands.push(Command::OpenSheet(lane.id));
            }
        });
        r.on_hover_cursor(CursorIcon::PointingHand);
    }
}

fn put(cx: &mut Cx, label: &'static str, scene: NodeId, place: Option<SheetId>) {
    cx.edit(label, |b| b.node_mut(scene).place = place);
}

impl Layer for Places {
    fn about(&self) -> About {
        About {
            id: "places",
            icon: icons::MAP_PIN,
            name: tr("Places##in the story"),
            hint: tr("What happens where"),
        }
    }
    fn prepare(&mut self, line: &Line, cx: &Cx) {
        self.lanes = lanes::lanes(&line.story);
        self.all = cx.prefs.loom.all.contains(self.about().id);
        self.drag = None;
        self.arrange();
    }
    /// Where the scenes are, in the colours of the places.
    fn brief(&self, story: &Story, _: &Cx) -> Vec<Mark> {
        let mut out = vec![Mark::NONE; story.scenes.len()];
        for place in &story.places {
            let mark = Mark { ink: Ink::Of(place.color), high: 0.7 };
            place.scenes.iter().for_each(|s| out[*s as usize] = mark);
        }
        out
    }
    fn height(&self) -> f32 {
        self.rows.len() as f32 * LANE
    }
    fn empty(&self) -> &'static str {
        tr("Add a place in World, and see here what happens where.")
    }

    fn head(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage) {
        let selected = place_of(stage.selected);
        if self.selected != selected {
            self.selected = selected;
            self.arrange();
            ui.ctx().request_repaint();
        }
        for row in stage.rows(LANE, self.rows.len()) {
            self.name(ui, cx, stage, row);
        }
    }
    fn picked(&mut self) -> Option<Target> {
        self.picked.take()
    }
    fn tools(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.lanes.len() <= lanes::FEW {
            return;
        }
        let label = if self.all {
            tr("Show fewer").to_owned()
        } else {
            tr!("Show all {n}", n = widgets::number(self.lanes.len()))
        };
        let icon = if self.all { icons::CHEVRON_UP } else { icons::CHEVRON_DOWN };
        let r = widgets::quiet(ui, &cx.theme, icon, &label);
        if r.on_hover_text(tr("Places with the most scenes are shown first")).clicked() {
            self.all = !self.all;
            cx.prefs.loom.set_all(self.about().id, self.all);
            self.arrange();
            ui.ctx().request_repaint();
        }
    }

    fn paint(&self, p: &Painter, cx: &Cx, stage: &Stage) {
        self.lights(p, stage);
        self.thread(p, stage);
        for row in stage.rows(LANE, self.rows.len()) {
            self.blocks(p, cx, stage, row);
        }
        self.free(p, cx, stage);
        self.moving(p, cx, stage);
    }

    fn hit(&self, cx: &Cx, stage: &Stage, at: Pos2) -> Option<Target> {
        let (scene, row) = self.at(stage, at)?;
        let (id, thread) = (stage.story.scenes[scene].id, ThreadId::Place(self.lane(row).id));
        match cx.book.get(id)?.place {
            Some(place) if place == self.lane(row).id => match stage.detail {
                Detail::Titles => Some(Target::Node(id)),
                _ => Some(Target::Thread(thread)),
            },
            None if stage.detail > Detail::Far => Some(Target::Crossing(thread, id)),
            _ => None,
        }
    }

    fn place(&self, stage: &Stage, target: Target) -> Option<Rect> {
        match target {
            Target::Thread(ThreadId::Place(place)) => {
                let row = self.row_of(place)?;
                let all = 0..stage.story.scenes.len();
                Some(cell(stage, self.lane(row).runs.first().unwrap_or(&all), row))
            }
            Target::Crossing(ThreadId::Place(place), scene) => {
                let at = stage.story.position(scene)?;
                Some(cell(stage, &(at..at + 1), self.row_of(place)?))
            }
            _ => None,
        }
    }

    fn click(&mut self, cx: &mut Cx, _: &Stage, target: Target) -> bool {
        let Target::Crossing(ThreadId::Place(place), scene) = target else { return false };
        put(cx, msg!("place of a scene"), scene, Some(place));
        true
    }

    fn menu(&mut self, ui: &mut Ui, cx: &mut Cx, stage: &Stage, target: Option<Target>, at: Pos2) {
        let Some((scene, row)) = self.at(stage, at).filter(|_| stage.detail > Detail::Far) else { return };
        let (t, id, lane) = (cx.theme, stage.story.scenes[scene].id, self.lane(row));
        let scene = tree::name(cx.book, id, None);
        let now = cx.book.get(id).and_then(|n| n.place);
        let mut item = |icon, label: &str| widgets::menu_item(ui, &t, icon, label, None).clicked();
        if now == Some(lane.id) {
            if matches!(target, Some(Target::Node(_)))
                && item(icons::MAP_PIN, tr("Open the sheet of the place"))
            {
                cx.commands.push(Command::OpenSheet(lane.id));
            }
            if item(icons::X, &tr!("Take away “{scene}”##from this place", scene = scene)) {
                put(cx, msg!("take scene from place"), id, None);
            }
        } else if item(icons::MAP_PIN, &tr!("Move here: “{scene}”##to this place", scene = scene)) {
            put(cx, msg!("move scene to place"), id, Some(lane.id));
        }
    }

    fn grab(&mut self, cx: &Cx, stage: &Stage, at: Pos2) -> bool {
        let here = self.at(stage, at).filter(|_| stage.detail > Detail::Far);
        self.drag = here.and_then(|(scene, row)| {
            let place = cx.book.get(stage.story.scenes[scene].id)?.place;
            (place == Some(self.lane(row).id)).then_some(Drag { scene, row, to: None })
        });
        self.drag.is_some()
    }
    fn pull(&mut self, cx: &mut Cx, stage: &Stage, to: Pos2, pull: Pull) {
        let Some(mut drag) = self.drag.take() else { return };
        let row = stage.row_at(LANE, self.rows.len(), to.y).filter(|_| stage.clip.y_range().contains(to.y));
        drag.to = row.filter(|r| *r != drag.row);
        match (pull, drag.to) {
            (Pull::Going, _) => self.drag = Some(drag),
            (Pull::Dropped, Some(row)) => {
                let (scene, place) = (stage.story.scenes[drag.scene].id, self.lane(row).id);
                put(cx, msg!("move scene to place"), scene, Some(place));
            }
            _ => {}
        }
    }
}
