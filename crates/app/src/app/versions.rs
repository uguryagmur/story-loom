//! The earlier versions of a book, and changes that got into no other file.

use super::{
    jobs::Source,
    names,
    prompts::{Answer, words},
};
use crate::{
    clock,
    dialogs::{buttons, question},
    i18n::{decimal, number, tr},
    icons,
    prefs::file_name,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::store::{Backup, Backups};
use std::path::Path;

/// Changes that could not be saved in the file at `path` and are not in it yet. `rescued`: they
/// come from the last time, whatever the disk did with the file after that.
pub fn kept(backups: &Backups, uid: &str, path: &Path, rescued: bool) -> Option<Backup> {
    let version = backups.list(uid).into_iter().find(|b| b.unsaved)?;
    let time = |p: &Path| p.metadata().and_then(|m| m.modified()).ok();
    (rescued || time(&version.path) >= time(path)).then_some(version)
}

/// Opens a version as a copy next to the book.
fn open(book: &Path, version: &Backup) -> Answer {
    let name = names::earlier(&file_name(book), &names::stamp(&version.created));
    let folder = book.parent().unwrap_or(Path::new(".")).to_owned();
    Answer::Open(Source { path: version.path.clone(), copy: Some((folder, name)) }, None)
}

/// `copy`: it is that of an editor, who has no list of earlier versions to find them in.
pub fn offer(ui: &mut Ui, t: &Theme, book: &Path, version: &Backup, copy: bool) -> Answer {
    let mut answer = Answer::Stay;
    let when = date_and_time(&version.created);
    let body = if copy {
        tr!(
            "StoryLoom has kept them apart: {when}. They open as a copy next to the book, so that you can compare the two. If you do not open them now, StoryLoom asks again the next time.",
            when = when
        )
    } else {
        tr!(
            "StoryLoom has kept them apart: {when}. They open as a copy next to the book, so that you can compare the two. If you do not open them now, you find them under Settings, Safety, Earlier versions.",
            when = when
        )
    };
    words(ui, t, tr("Some changes could not be saved in this file"), &body);
    buttons(ui, |ui| {
        if widgets::primary(ui, t, icons::HISTORY, tr("Open the kept changes")).clicked() {
            answer = open(book, version);
        }
        if widgets::secondary(ui, t, "", tr("Not now")).clicked() {
            answer = Answer::Close;
        }
    });
    answer
}

pub fn list(ctx: &Context, t: &Theme, path: &Path, list: &[Backup]) -> Answer {
    let mut answer = Answer::Stay;
    let shown = question(ctx, "versions", 520.0, |ui| {
        ui.horizontal(|ui| {
            ui.label(widgets::title(tr("Earlier versions"), 20.0, t.text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::icon_button(ui, t, icons::X, tr("Close"), false).clicked() {
                    answer = Answer::Close;
                }
            });
        });
        let body = tr("A version opens as a copy next to the book. The book itself is not changed.");
        ui.label(widgets::text(body, 13.5, 400.0, t.muted));
        ui.add_space(6.0);
        if list.is_empty() {
            ui.add_space(12.0);
            let none = tr(
                "There are none on this computer yet. StoryLoom keeps the first one when a book is opened.",
            );
            ui.label(widgets::text(none, 13.5, 400.0, t.text));
            ui.add_space(12.0);
            return;
        }
        let height = (ctx.content_rect().height() - 260.0).clamp(120.0, 380.0);
        ScrollArea::vertical().max_height(height).show_rows(ui, 44.0, list.len(), |ui, rows| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut day = rows.start.checked_sub(1).map(|i| &list[i].created[..10]);
            for version in &list[rows] {
                let date = &version.created[..10];
                let first = day.replace(date) != Some(date);
                if version_line(ui, t, version, first) {
                    answer = open(path, version);
                }
            }
        });
    });
    if shown.is_none() { Answer::Close } else { answer }
}

/// Date, time and size of a version. The date stands only at the first one of a day.
fn version_line(ui: &mut Ui, t: &Theme, version: &Backup, first: bool) -> bool {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width() - 12.0, 44.0), Sense::hover());
    let y = rect.center().y;
    if first {
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, t.line));
        let date = widgets::line(ui, widgets::text(day_name(&version.created), 13.5, 600.0, t.text), 180.0);
        widgets::paint_line(ui, rect.left() + 4.0, y, date);
    }
    let button = rect.with_min_x(rect.right() - 90.0);
    let time = version.created.get(11..).unwrap_or_default();
    let mut y = y;
    if version.unsaved {
        let what = format!("{}  {}", icons::HISTORY, tr("Changes that could not be saved"));
        let what = widgets::line(
            ui,
            widgets::text(what, 12.0, 500.0, t.accent),
            button.left() - rect.left() - 194.0,
        );
        widgets::paint_line(ui, rect.left() + 190.0, y + 10.0, what);
        y -= 9.0;
    }
    widgets::paint_line(
        ui,
        rect.left() + 190.0,
        y,
        widgets::line(ui, widgets::text(time, 13.5, 450.0, t.text), 60.0),
    );
    let size = widgets::line(ui, widgets::text(size(version.bytes), 12.5, 400.0, t.muted), 80.0);
    widgets::paint_line(ui, rect.left() + 260.0, y, size);
    let builder =
        UiBuilder::new().max_rect(button).layout(Layout::right_to_left(Align::Center)).id_salt(&version.path);
    ui.scope_builder(builder, |ui| {
        let when = date_and_time(&version.created);
        let name = if version.unsaved {
            tr!("Open the changes that could not be saved: {when}", when = when)
        } else {
            tr!("Open the version: {when}", when = when)
        };
        widgets::quiet_named(ui, t, "", tr("Open##verb"), &name, None).clicked()
    })
    .inner
}

/// How many days ago it was, for a date or a time.
pub fn days_ago(when: &str) -> Option<i32> {
    let day = |s: &str| s.get(..10)?.parse::<jiff::civil::Date>().ok();
    Some(day(when)?.until(day(&clock::today())?).ok()?.get_days())
}
/// "Today", "Yesterday" or the date.
fn day_name(when: &str) -> String {
    match days_ago(when) {
        Some(0) => tr("Today").into(),
        Some(1) => tr("Yesterday").into(),
        _ => clock::spoken(when),
    }
}
/// "4 March 2027, 09:30"
pub fn date_and_time(when: &str) -> String {
    let date = clock::spoken(when);
    match when.get(11..16) {
        Some(time) => tr!("{date}, {time}", date = date, time = time),
        None => date,
    }
}

fn size(bytes: u64) -> String {
    if bytes < 1_000_000 {
        tr!("{n} KB", n = number(bytes.div_ceil(1000) as usize))
    } else {
        tr!("{n} MB", n = decimal(bytes as f64 / 1e6, 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_say_when_and_how_large() {
        clock::fix("2027-03-01T09:30");
        let days = ["2027-03-01T08:00", "2027-02-28", "2027-02-27T10:00"].map(day_name);
        assert_eq!(days, ["Today", "Yesterday", "27 February 2027"]);
        assert_eq!(date_and_time("2027-03-04T09:30"), "4 March 2027, 09:30");
        assert_eq!([date_and_time("2027-03-04"), date_and_time("")], ["4 March 2027", ""]);
        assert_eq!([1, 999_000, 12_340_000].map(size), ["1 KB", "999 KB", "12.3 MB"]);
    }
}
