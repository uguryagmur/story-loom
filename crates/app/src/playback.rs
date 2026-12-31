//! The bar that moves through the story, shared by timeline, relations and map.

use crate::{
    cx::{Cx, Playhead},
    i18n::tr,
    icons, widgets,
};
use eframe::egui::*;
use loom_core::{NodeId, SheetKind, lang, moment::Order};

/// Seconds a scene stays on while playing.
pub const PACE: f64 = 1.4;

/// The scenes in the chosen order and which one is now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moment {
    pub order: Vec<NodeId>,
    /// `None` shows the whole story at once.
    pub now: Option<usize>,
}
impl Moment {
    pub fn of(cx: &Cx) -> Self {
        let order = cx.nav.playhead.order.scenes(cx.book);
        let now = cx.nav.playhead.at.filter(|_| !order.is_empty()).map(|i| i.min(order.len() - 1));
        Self { order, now }
    }
    pub fn scene(&self) -> Option<NodeId> {
        self.order.get(self.now?).copied()
    }
}

/// Moves the playhead if it is playing. Returns the seconds until the next step.
fn advance(p: &mut Playhead, scenes: usize, time: f64) -> Option<f64> {
    if !p.playing {
        return None;
    }
    let at = p.at.unwrap_or(0);
    if p.since == 0.0 || p.since > time {
        (p.at, p.since) = (Some(at), time);
    } else if time - p.since >= PACE - 1e-6 {
        if at + 1 >= scenes {
            (p.playing, p.since) = (false, 0.0);
            return None;
        }
        (p.at, p.since) = (Some(at + 1), time);
    }
    Some(PACE - (time - p.since))
}

/// Shows the bar and returns the moment to show. Clicking a scene's name opens it.
/// `follow` adds the choice of one character whose journey is shown.
pub fn bar(ui: &mut Ui, cx: &mut Cx, follow: bool) -> Moment {
    let t = cx.theme;
    let count = cx.nav.playhead.order.scenes(cx.book).len();
    if let Some(wait) = advance(&mut cx.nav.playhead, count, ui.input(|i| i.time)) {
        ui.ctx().request_repaint_after_secs(wait as f32);
    }
    ui.horizontal(|ui| {
        ui.add_enabled_ui(count > 0, |ui| {
            let last = count.saturating_sub(1);
            let p = &mut cx.nav.playhead;
            if widgets::icon_button(ui, &t, icons::SKIP_BACK, tr("Previous scene"), false).clicked() {
                (p.at, p.playing) = (Some(p.at.unwrap_or(0).saturating_sub(1)), false);
            }
            let (icon, name) =
                if p.playing { (icons::PAUSE, tr("Pause")) } else { (icons::PLAY, tr("Play")) };
            if widgets::icon_button(ui, &t, icon, name, p.playing).clicked() {
                (p.playing, p.since) = (!p.playing, 0.0);
                if p.playing && p.at.is_none_or(|at| at >= last) {
                    p.at = Some(0);
                }
            }
            if widgets::icon_button(ui, &t, icons::SKIP_FORWARD, tr("Next scene"), false).clicked() {
                (p.at, p.playing) = (Some(p.at.map_or(0, |at| (at + 1).min(last))), false);
            }
            slider(ui, cx, count);
            if widgets::icon_button(ui, &t, icons::MAXIMIZE, tr("Whole story"), cx.nav.playhead.at.is_none())
                .clicked()
            {
                (cx.nav.playhead.at, cx.nav.playhead.playing) = (None, false);
            }
        });
        let moment = Moment::of(cx);
        let mut order = cx.nav.playhead.order;
        let orders = [(Order::Story, "", tr("Story order")), (Order::Reading, "", tr("Reading order"))];
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if follow {
                follow_menu(ui, cx);
            }
            if widgets::segmented(ui, &t, &mut order, &orders) {
                // Stay on the same scene.
                let at = moment.scene().and_then(|s| order.scenes(cx.book).iter().position(|o| *o == s));
                (cx.nav.playhead.order, cx.nav.playhead.at) = (order, at);
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let label = match moment.scene().and_then(|id| cx.book.get(id)) {
                    Some(n) if n.title.is_empty() => tr("Untitled scene").to_owned(),
                    Some(n) => n.title.clone(),
                    None => tr("The whole story").to_owned(),
                };
                let text = widgets::text(label, 13.5, 600.0, t.text);
                let r = ui.add(Label::new(text).truncate().sense(Sense::click()));
                if let Some(id) = moment.scene()
                    && r.on_hover_cursor(CursorIcon::PointingHand).clicked()
                {
                    cx.commands.push(crate::cx::Command::Write(id));
                }
            });
        });
    });
    Moment::of(cx)
}

fn slider(ui: &mut Ui, cx: &mut Cx, count: usize) {
    let t = cx.theme;
    let width = (ui.available_width() * 0.35).clamp(80.0, 380.0);
    let (rect, r) = ui.allocate_exact_size(vec2(width, 28.0), Sense::click_and_drag());
    let last = count.saturating_sub(1);
    let track = Rect::from_center_size(rect.center(), vec2(width - 16.0, 4.0));
    let x = |i: usize| track.left() + track.width() * i as f32 / last.max(1) as f32;
    let p = &mut cx.nav.playhead;
    if let Some(pos) = r.interact_pointer_pos().filter(|_| count > 0) {
        let part = ((pos.x - track.left()) / track.width()).clamp(0.0, 1.0);
        (p.at, p.playing) = (Some((part * last as f32).round() as usize), false);
    }
    if r.has_focus() {
        let step = ui.input(|i| i.num_presses(Key::ArrowRight) as i64 - i.num_presses(Key::ArrowLeft) as i64);
        if step != 0 {
            p.at = Some((p.at.unwrap_or(0) as i64 + step).clamp(0, last as i64) as usize);
        }
        let keys = EventFilter { horizontal_arrows: true, ..Default::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(r.id, keys));
    }
    let painter = ui.painter();
    painter.rect_filled(track, 2.0, t.line);
    if count > 1 && track.width() / last as f32 > 5.0 {
        for i in 0..count {
            painter.circle_filled(pos2(x(i), track.center().y), 2.0, t.faint);
        }
    }
    if let Some(at) = p.at {
        let now = pos2(x(at.min(last)), track.center().y);
        painter.rect_filled(Rect::from_min_max(track.min, pos2(now.x, track.bottom())), 2.0, t.accent);
        let ring = if r.has_focus() || r.hovered() { 8.0 } else { 7.0 };
        painter.circle(now, ring, t.accent, Stroke::new(2.0, t.raised));
    }
    r.widget_info(|| {
        WidgetInfo::slider(count > 0, p.at.map_or(0.0, |a| a as f64 + 1.0), tr("Moment of the story"))
    });
}

fn follow_menu(ui: &mut Ui, cx: &mut Cx) {
    let t = cx.theme;
    let mut people: Vec<_> = cx
        .book
        .sheets
        .iter()
        .filter(|(_, s)| s.kind == SheetKind::Character)
        .map(|(id, s)| (*id, s.name.clone()))
        .collect();
    people.sort_by(|a, b| lang::compare(cx.book.language, &a.1, &b.1));
    let now = cx.nav.playhead.follow.and_then(|f| people.iter().find(|p| p.0 == f)).map(|p| p.1.clone());
    let button = widgets::dropdown(
        ui,
        &t,
        icons::ROUTE,
        tr("Follow a character"),
        now.as_deref().unwrap_or(tr("Everyone")),
        150.0,
    );
    widgets::menu(&button, 200.0, |ui| {
        if widgets::menu_choice(ui, &t, "", tr("Everyone"), now.is_none()).clicked() {
            cx.nav.playhead.follow = None;
        }
        for (id, name) in &people {
            if widgets::menu_choice(ui, &t, "", name, cx.nav.playhead.follow == Some(*id)).clicked() {
                cx.nav.playhead.follow = Some(*id);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playing_goes_scene_by_scene_and_stops_at_the_end() {
        let mut p = Playhead { playing: true, ..Default::default() };
        assert!(advance(&mut p, 3, 10.0).is_some());
        assert_eq!(p.at, Some(0));
        advance(&mut p, 3, 10.0 + PACE / 2.0);
        assert_eq!(p.at, Some(0));
        advance(&mut p, 3, 10.0 + PACE);
        advance(&mut p, 3, 10.0 + PACE * 2.0);
        assert_eq!((p.at, p.playing), (Some(2), true));
        assert_eq!(advance(&mut p, 3, 10.0 + PACE * 3.0), None);
        assert_eq!((p.at, p.playing), (Some(2), false));
    }
}
