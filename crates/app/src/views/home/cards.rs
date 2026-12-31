//! The author's books as covers: the last one large, the others in rows.

use super::threads;
use crate::{
    app::{Action, days_ago, names},
    clock,
    i18n::{count, tr},
    icons,
    prefs::{Recent, file_name},
    theme::{BRAND_GOLD, BRAND_GREEN, Theme, mix, serif},
    views::write::volume::counted,
    widgets,
};
use eframe::egui::{text::LayoutJob, *};
use loom_core::Rgb;
use std::{collections::BTreeSet, path::PathBuf};

const GAP: f32 = 28.0;

pub fn list(
    ui: &mut Ui,
    t: &Theme,
    books: &[Recent],
    missing: &BTreeSet<PathBuf>,
    action: &mut Option<Action>,
) {
    let Some((last, others)) = books.split_first() else { return };
    hero(ui, t, last, missing.contains(&last.path), action);
    if others.is_empty() {
        return;
    }
    ui.add_space(32.0);
    ui.label(widgets::title(tr("Your other books"), 20.0, t.text));
    ui.add_space(14.0);
    let room = ui.available_width();
    let columns = ((room + GAP) / (150.0 + GAP)).floor().max(2.0);
    let width = ((room + GAP) / columns - GAP).min(176.0);
    for row in others.chunks(columns as usize) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for book in row {
                card(ui, t, book, width, missing.contains(&book.path), action);
            }
        });
        ui.add_space(22.0);
    }
}

/// The last book, with the one button that matters most.
fn hero(ui: &mut Ui, t: &Theme, book: &Recent, gone: bool, action: &mut Option<Action>) {
    widgets::card(t).corner_radius(16).inner_margin(24).shadow(t.shadow(20)).show(ui, |ui| {
        ui.set_width(ui.available_width().min(760.0));
        let inner = ui.max_rect();
        let mut buttons = 0.0;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 28.0;
            let (rect, cover_click) = ui.allocate_exact_size(vec2(138.0, 206.0), Sense::click());
            stack(ui, t, rect, book, gone);
            let cover_click = cover_click.on_hover_cursor(CursorIcon::PointingHand);
            menu(&cover_click, t, book, action, true);
            ui.vertical(|ui| {
                ui.set_height(206.0);
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.add_space(4.0);
                ui.label(widgets::text(tr("You were here last"), 12.5, 600.0, t.accent));
                let title = widgets::title(book.name(), 28.0, t.text);
                clamped(ui, title, 2);
                if !book.author.is_empty() {
                    ui.add(Label::new(widgets::text(&book.author, 14.5, 400.0, t.muted)).truncate());
                }
                ui.add_space(2.0);
                facts(ui, t, book, gone);
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.horizontal(|ui| {
                        let r = widgets::primary(ui, t, icons::PEN_LINE, tr("Continue writing"));
                        if r.clicked() || cover_click.clicked() {
                            *action = Some(Action::Open(book.path.clone()));
                        }
                        let name = tr!(
                            "More: {name}##button with what else can be done with a book",
                            name = book.name()
                        );
                        let more = widgets::icon_button(ui, t, icons::ELLIPSIS, &name, false);
                        menu(&more, t, book, action, false);
                        buttons = more.rect.right();
                    });
                });
            });
        });
        // Beside the buttons, where the text never comes.
        let place =
            Rect::from_min_size(pos2(inner.right() - 190.0, inner.top() + 206.0 - 36.0), vec2(182.0, 22.0));
        if place.left() > buttons + 16.0 && !gone {
            let colors: Vec<_> = threads_of(book).map(|c| mix(t.raised, t.tint(c), 0.6)).collect();
            threads::braid(ui.painter(), place, &colors, 1.6, t.raised);
        }
    });
}

fn card(ui: &mut Ui, t: &Theme, book: &Recent, width: f32, gone: bool, action: &mut Option<Action>) {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 3.0;
        let (rect, r) = ui.allocate_exact_size(vec2(width, width * 1.48), Sense::click());
        let how = ui.ctx().animate_bool(r.id, r.hovered() || r.has_focus());
        stack(ui, t, rect.translate(vec2(0.0, -4.0 * how)), book, gone);
        if r.has_focus() {
            let ring = rect.translate(vec2(0.0, -4.0)).expand(3.0);
            ui.painter().rect_stroke(ring, 7.0, Stroke::new(1.5, t.accent), StrokeKind::Outside);
        }
        r.widget_info(|| {
            WidgetInfo::labeled(Role::Button, true, tr!("Open {name}##a book", name = book.name()))
        });
        let r = r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(names::spoken(&book.path));
        menu(&r, t, book, action, true);
        if r.clicked() {
            *action = Some(Action::Open(book.path.clone()));
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                let name =
                    tr!("More: {name}##button with what else can be done with a book", name = book.name());
                let more = widgets::icon_button(ui, t, icons::ELLIPSIS, &name, false);
                menu(&more, t, book, action, false);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    facts(ui, t, book, gone);
                });
            });
        });
    });
}

/// Words, last opened, and what is out of the ordinary.
fn facts(ui: &mut Ui, t: &Theme, book: &Recent, gone: bool) {
    let quiet = |ui: &mut Ui, s: String, color| {
        ui.add(Label::new(widgets::text(s, 12.5, 450.0, color)).truncate());
    };
    if gone {
        let label = format!("{}  {}", icons::TRIANGLE_ALERT, tr("The file is missing"));
        ui.add(Label::new(widgets::text(label, 12.5, 450.0, t.danger)).wrap());
        return;
    }
    if book.locked {
        quiet(ui, format!("{}  {}", icons::LOCK, tr("With a password")), t.muted);
    } else {
        let books = book.colors.len();
        if books > 0 {
            quiet(ui, count!(books, "{n} book", "{n} books"), t.muted);
        }
        // Of a copy of a book with a password nothing is known.
        if book.words > 0 || !book.title.is_empty() {
            quiet(ui, counted(book.words, book.characters), t.muted);
        }
    }
    quiet(ui, when(&book.opened), t.muted);
    if book.rescued {
        let label = format!("{}  {}", icons::HISTORY, tr("Newer changes in earlier versions"));
        // Important enough for a second line.
        ui.add(Label::new(widgets::text(label, 12.5, 450.0, t.accent)).wrap());
    }
}

/// "Opened yesterday"
fn when(opened: &str) -> String {
    match (days_ago(opened), opened.get(11..16)) {
        (Some(0), Some(time)) => tr!("Opened today at {time}", time = time),
        (Some(1), _) => tr("Opened yesterday").into(),
        _ if opened.is_empty() => tr("Not opened yet").into(),
        _ => tr!("Opened {date}##when a book was last open", date = clock::spoken(opened)),
    }
}

/// `context` opens it with the right mouse button, otherwise a click does.
fn menu(r: &Response, t: &Theme, book: &Recent, action: &mut Option<Action>, context: bool) {
    let mut add = |ui: &mut Ui| {
        ui.set_min_width(210.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        let path = || book.path.clone();
        if widgets::menu_item(ui, t, icons::BOOK_OPEN, tr("Open##verb"), None).clicked() {
            *action = Some(Action::Open(path()));
        }
        if widgets::menu_item(ui, t, icons::FOLDER_OPEN, tr("Show in folder"), None).clicked() {
            *action = Some(Action::Show(path()));
        }
        if widgets::menu_item(ui, t, icons::HISTORY, tr("Earlier versions…"), None).clicked() {
            *action = Some(Action::Versions(path()));
        }
        widgets::menu_line(ui, t);
        if widgets::menu_item(ui, t, icons::X, tr("Remove from the list"), None).clicked() {
            *action = Some(Action::Forget(path()));
        }
    };
    if context {
        Popup::context_menu(r).show(&mut add);
    } else {
        widgets::menu(r, 210.0, &mut add);
    }
}

/// The colours of its books, at least three, so that there is something to weave.
fn threads_of(book: &Recent) -> impl Iterator<Item = Rgb> {
    let first = Rgb::PALETTE.iter().position(|c| *c == own_color(book)).unwrap_or(0);
    let more = (1..).map(move |i| Rgb::nth((first + 3 * i) % Rgb::PALETTE.len()));
    let own: Vec<Rgb> = if book.colors.is_empty() { vec![own_color(book)] } else { book.colors.clone() };
    let count = own.len().clamp(3, 5);
    own.into_iter().chain(more).take(count)
}

/// The colour of the first book, or one that always stays the same.
fn own_color(book: &Recent) -> Rgb {
    book.colors.first().copied().unwrap_or_else(|| {
        let key = if book.uid.is_empty() { book.path.to_string_lossy() } else { (&book.uid).into() };
        let nth = key.bytes().fold(7usize, |h, b| h.wrapping_mul(31).wrapping_add(b.into()));
        Rgb::nth(nth % 10)
    })
}

/// Text of at most some lines, cut off with "…".
fn clamped(ui: &mut Ui, text: RichText, rows: usize) {
    let job = WidgetText::from(text).into_layout_job(ui.style(), FontSelection::Default, Align::Min);
    let mut job = LayoutJob::clone(&job);
    job.wrap.max_rows = rows;
    job.wrap.max_width = ui.available_width();
    let galley = ui.painter().layout_job(job);
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, Color32::PLACEHOLDER);
}

/// A single book, or the books of a series behind each other, each in its colour.
fn stack(ui: &Ui, t: &Theme, rect: Rect, book: &Recent, gone: bool) {
    let behind = book.colors.len().clamp(1, 3) - 1;
    let step = vec2(rect.width() * 0.065, rect.width() * 0.05);
    let front = Rect::from_min_max(
        rect.min + vec2(0.0, step.y * behind as f32),
        rect.max - vec2(step.x * behind as f32, 0.0),
    );
    for i in (1..=behind).rev() {
        let back = front.translate(vec2(step.x, -step.y) * i as f32);
        binding(ui.painter(), t, back, cloth(t, book.colors[i], gone));
    }
    cover(ui, t, front, book, cloth(t, own_color(book), gone), gone);
}

fn cloth(t: &Theme, color: Rgb, gone: bool) -> Color32 {
    let [r, g, b] = color.0;
    let cloth = mix(mix(Color32::from_rgb(r, g, b), BRAND_GREEN, 0.42), Color32::BLACK, 0.18);
    if gone { mix(cloth, t.bg, 0.65) } else { cloth }
}

/// The cloth with the hinge beside the spine. Returns where the hinge is.
fn binding(p: &Painter, t: &Theme, rect: Rect, cloth: Color32) -> f32 {
    let round = CornerRadius { nw: 3, sw: 3, ne: 6, se: 6 };
    p.add(t.shadow(14).as_shape(rect, round));
    p.rect_filled(rect, round, cloth);
    let hinge = rect.left() + rect.width() * 0.075;
    let spine = CornerRadius { nw: 3, sw: 3, ne: 0, se: 0 };
    p.rect_filled(rect.with_max_x(hinge), spine, mix(cloth, Color32::BLACK, 0.16));
    p.vline(hinge + 1.0, rect.y_range(), Stroke::new(1.0, mix(cloth, Color32::WHITE, 0.12)));
    hinge
}

/// A cloth-bound book. The colour belongs to the book and is the same every time.
fn cover(ui: &Ui, t: &Theme, rect: Rect, book: &Recent, cloth: Color32, gone: bool) {
    let gold = mix(BRAND_GOLD, Color32::WHITE, 0.35);
    let gold = if gone { mix(t.text, cloth, 0.2) } else { gold };
    let p = ui.painter();
    let hinge = binding(p, t, rect, cloth);
    let inner = Rect::from_min_max(pos2(hinge + 9.0, rect.top() + 11.0), rect.max - vec2(11.0, 11.0));
    p.rect_stroke(inner, 2.0, Stroke::new(1.0, mix(cloth, gold, 0.55)), StrokeKind::Inside);

    let width = inner.width() - 18.0;
    let name = if book.locked { file_name(&book.path) } else { book.name() };
    // Long words get a smaller size instead of a break.
    let longest = name.split_whitespace().map(|w| w.chars().count()).max().unwrap_or(1).max(6) as f32;
    let size = (rect.width() * 0.128).min(width / longest / 0.56).max(9.0);
    let text = |s: &str, size: f32, rows: usize, color| {
        let format = TextFormat { font_id: FontId::new(size, serif()), color, ..Default::default() };
        let mut job = LayoutJob { halign: Align::Center, ..Default::default() };
        job.append(s, 0.0, format);
        (job.wrap.max_width, job.wrap.max_rows) = (width, rows);
        p.layout_job(job)
    };
    let title = text(&name, size, 5, gold);
    let x = inner.center().x;
    let top = inner.top() + inner.height() * 0.2;
    let height = title.size().y;
    p.galley(pos2(x, top), title, gold);
    let colors: Vec<_> = threads_of(book)
        .map(|c| {
            let [r, g, b] = c.0;
            mix(mix(Color32::from_rgb(r, g, b), gold, 0.45), cloth, if gone { 0.6 } else { 0.0 })
        })
        .collect();
    let weave = vec2(inner.width() * 0.62, inner.height() * 0.075);
    let middle = (top + height + 12.0 + weave.y / 2.0).max(inner.top() + inner.height() * 0.6);
    if middle + weave.y < inner.bottom() - 34.0 {
        let place = Rect::from_center_size(pos2(x, middle), weave);
        threads::braid(p, place, &colors, rect.width() / 105.0, cloth);
    }
    if book.locked {
        let at = pos2(x, inner.bottom() - 22.0);
        p.text(at, Align2::CENTER_CENTER, icons::LOCK, FontId::proportional(rect.width() * 0.12), gold);
    } else if !book.author.is_empty() {
        let author = text(&book.author, (rect.width() * 0.078).max(9.5), 2, mix(cloth, gold, 0.85));
        let at = pos2(x, inner.bottom() - 12.0 - author.size().y);
        p.galley(at, author, gold);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_time_is_told_in_words() {
        clock::fix("2027-03-01T09:30");
        let times = ["2027-03-01T08:05", "2027-02-28T23:59", "2027-02-27T10:00", ""].map(when);
        let expect =
            ["Opened today at 08:05", "Opened yesterday", "Opened 27 February 2027", "Not opened yet"];
        assert_eq!(times, expect);
    }
}
