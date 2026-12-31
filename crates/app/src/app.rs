//! The window: navigation rail, top bar and the current view.

use crate::{
    cx::{Command, Cx, View},
    dialogs::Dialogs,
    i18n::tr,
    icons,
    prefs::Prefs,
    session::Session,
    theme::{self, BRAND_GOLD, BRAND_GREEN, Theme, ThemeKind},
    views::{Views, home},
    widgets,
};
use eframe::egui::*;

pub struct App {
    pub prefs: Prefs,
    pub session: Option<Session>,
    views: Views,
    dialogs: Dialogs,
    commands: Vec<Command>,
    toast: Option<(String, f64)>,
    applied: Option<ThemeKind>,
}

impl App {
    pub fn new(ctx: &Context, prefs: Prefs, session: Option<Session>) -> Self {
        theme::install_fonts(ctx);
        Self {
            prefs,
            session,
            views: Views::default(),
            dialogs: Dialogs::default(),
            commands: vec![],
            toast: None,
            applied: None,
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let t = Theme::of(self.prefs.theme);
        if self.applied != Some(t.kind) {
            t.apply(ui.ctx());
            self.applied = Some(t.kind);
        }
        let Some(session) = &mut self.session else {
            CentralPanel::no_frame().frame(Frame::new().fill(t.bg)).show(ui, |ui| {
                home::ui(ui, &t, &mut self.prefs, &mut self.commands);
            });
            return self.run_commands(ui.ctx());
        };
        let mut cx = Cx {
            book: &mut session.book,
            history: &mut session.history,
            revision: &mut session.revision,
            counts: &mut session.counts,
            images: &mut session.images,
            speller: &session.speller,
            prefs: &mut self.prefs,
            theme: t,
            nav: &mut session.nav,
            commands: &mut self.commands,
        };
        if !cx.nav.focus {
            rail(ui, &mut cx);
            top_bar(ui, &mut cx, session.saved);
        }
        self.dialogs.panel(ui, &mut cx, &mut self.views.write.editor);
        CentralPanel::no_frame().frame(Frame::new().fill(t.bg)).show(ui, |ui| self.views.ui(ui, &mut cx));
        self.dialogs.ui(ui.ctx(), &mut cx);
        self.run_commands(ui.ctx());
        self.show_toast(ui.ctx(), &t);
    }

    fn run_commands(&mut self, ctx: &Context) {
        for command in std::mem::take(&mut self.commands) {
            if self.session.is_some() && self.dialogs.run(&command) {
                continue;
            }
            match (command, &mut self.session) {
                (Command::Say(s), _) => self.toast = Some((s, ctx.input(|i| i.time))),
                (Command::CloseBook, _) => self.session = None,
                (Command::Undo, Some(s)) => {
                    if let Some(place) = s.history.undo(&mut s.book, self.views.write.editor.place()) {
                        self.views.write.editor.restore(place);
                        s.revision += 1;
                    }
                }
                (Command::Redo, Some(s)) => {
                    if let Some(place) = s.history.redo(&mut s.book, self.views.write.editor.place()) {
                        self.views.write.editor.restore(place);
                        s.revision += 1;
                    }
                }
                (Command::Write(id), Some(s)) => (s.nav.node, s.nav.view) = (Some(id), View::Write),
                (Command::OpenSheet(id), Some(s)) => (s.nav.sheet, s.nav.view) = (Some(id), View::World),
                _ => {}
            }
            ctx.request_repaint();
        }
    }

    fn show_toast(&mut self, ctx: &Context, t: &Theme) {
        let now = ctx.input(|i| i.time);
        let Some((message, since)) = &self.toast else { return };
        if now - since > 4.0 {
            self.toast = None;
            return;
        }
        Area::new(Id::unique("toast"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -28.0))
            .order(Order::Foreground)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(t.text)
                    .corner_radius(10)
                    .inner_margin(Margin::symmetric(16, 10))
                    .shadow(t.shadow(16))
                    .show(ui, |ui| {
                        ui.label(widgets::text(message, 13.5, 500.0, t.raised));
                    });
            });
        ctx.request_repaint_after_secs(0.5);
    }
}

fn rail(ui: &mut Ui, cx: &mut Cx) {
    let frame = Frame::new().fill(BRAND_GREEN).inner_margin(Margin::symmetric(8, 12));
    Panel::left("rail").exact_size(76.0).resizable(false).show_separator_line(false).frame(frame).show(
        ui,
        |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for (view, icon, label) in [
                (View::Write, icons::PEN_LINE, tr("Write")),
                (View::Board, icons::LAYOUT_GRID, tr("Board")),
                (View::Timeline, icons::CHART_GANTT, tr("Timeline")),
                (View::World, icons::USERS, tr("World")),
                (View::Relations, icons::WAYPOINTS, tr("Relations")),
                (View::Map, icons::MAP, tr("Map")),
                (View::Progress, icons::TARGET, tr("Progress")),
                (View::Publish, icons::BOOK_UP, tr("Publish")),
            ] {
                if rail_button(ui, icon, label, cx.nav.view == view).clicked() {
                    cx.nav.view = view;
                }
            }
            ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                if rail_button(ui, icons::SETTINGS, tr("Settings"), false).clicked() {
                    cx.commands.push(Command::Settings);
                }
                if rail_button(ui, icons::SEARCH, tr("Find"), false).clicked() {
                    cx.commands.push(Command::Find);
                }
            });
        },
    );
}

fn rail_button(ui: &mut Ui, icon: &str, label: &'static str, on: bool) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(60.0, 52.0), Sense::click());
    let color = if on { BRAND_GOLD } else { Color32::from_rgb(0xB9, 0xC7, 0xBD) };
    if on || r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 10.0, Color32::from_white_alpha(if on { 26 } else { 12 }));
    }
    ui.painter().text(
        rect.center() - vec2(0.0, 8.0),
        Align2::CENTER_CENTER,
        icon,
        FontId::proportional(20.0),
        color,
    );
    ui.painter().text(
        rect.center() + vec2(0.0, 15.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.0),
        color,
    );
    r.widget_info(|| WidgetInfo::selected(Role::Tab, true, on, label));
    r
}

fn top_bar(ui: &mut Ui, cx: &mut Cx, saved: u64) {
    let t = cx.theme;
    let frame = Frame::new().fill(t.panel).inner_margin(Margin::symmetric(16, 7));
    Panel::top("top").frame(frame).show(ui, |ui| {
        ui.horizontal(|ui| {
            if widgets::icon_button(ui, &t, icons::LIBRARY, tr("All books"), false).clicked() {
                cx.commands.push(Command::CloseBook);
            }
            let name = if cx.book.info.title.is_empty() { tr("Untitled book") } else { &cx.book.info.title };
            ui.label(widgets::title(name, 17.0, t.text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let kinds = [
                    (ThemeKind::Light, icons::SUN, tr("Light")),
                    (ThemeKind::Parchment, icons::SCROLL, tr("Parchment")),
                    (ThemeKind::Dark, icons::MOON, tr("Dark")),
                ];
                let now = kinds.iter().position(|k| k.0 == t.kind).unwrap_or(0);
                if widgets::icon_button(ui, &t, kinds[now].1, tr("Change theme"), false).clicked() {
                    cx.prefs.theme = kinds[(now + 1) % 3].0;
                }
                if widgets::icon_button(ui, &t, icons::MAXIMIZE_2, tr("Focus mode"), false).clicked() {
                    (cx.nav.focus, cx.nav.view) = (true, View::Write);
                }
                ui.add_enabled_ui(cx.history.redo_label().is_some(), |ui| {
                    if widgets::icon_button(ui, &t, icons::REDO_2, tr("Redo"), false).clicked() {
                        cx.commands.push(Command::Redo);
                    }
                });
                ui.add_enabled_ui(cx.history.undo_label().is_some(), |ui| {
                    if widgets::icon_button(ui, &t, icons::UNDO_2, tr("Undo"), false).clicked() {
                        cx.commands.push(Command::Undo);
                    }
                });
                ui.add_space(6.0);
                let (icon, state) = if *cx.revision == saved {
                    (icons::CHECK, tr("Saved"))
                } else {
                    (icons::SAVE, tr("Saving…"))
                };
                ui.label(widgets::text(format!("{icon} {state}"), 12.0, 500.0, t.faint));
            });
        });
    });
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        App::ui(self, ui);
    }
}
