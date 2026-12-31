//! The pages before and after the story, in the order of the finished book.

use super::checks::PAGES;
use crate::{
    clock,
    cx::Cx,
    editor::{Editor, Layout},
    i18n::tr,
    icons,
    theme::Theme,
    widgets,
};
use eframe::egui::*;
use loom_core::{Book, Info, Language, NodeId, NodeKind, Pos, Text, TextRef};

#[derive(Default)]
pub struct Pages {
    editor: Editor,
    pub open: Option<TextRef>,
    /// The page to bring into view.
    pub show: Option<TextRef>,
}

impl Pages {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let t = cx.theme;
        let volume = cx.volume();
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.add_space(4.0);
        ui.label(widgets::text(
            tr("In the order of the finished book. Empty pages are left out."),
            12.0,
            400.0,
            t.muted,
        ));
        ui.add_space(4.0);
        let (mut title, mut contents) = {
            let matter = &cx.book.volume(volume).matter;
            (matter.title_page, matter.contents)
        };
        if row_switch(ui, &t, tr("Title page"), &mut title) {
            cx.edit("title page", |b| b.volume_mut(volume).matter.title_page = title);
        }
        for (page, name) in &PAGES[..3] {
            self.page(ui, cx, page(volume), tr(name));
        }
        if row_switch(ui, &t, tr("Contents"), &mut contents) {
            cx.edit("contents", |b| b.volume_mut(volume).matter.contents = contents);
        }
        story(ui, cx.book, volume, &t);
        for (page, name) in &PAGES[3..] {
            self.page(ui, cx, page(volume), tr(name));
        }
    }

    fn page(&mut self, ui: &mut Ui, cx: &mut Cx, at: TextRef, name: &str) {
        let t = cx.theme;
        let open = self.open == Some(at);
        let text = cx.text(at);
        let r = header(ui, &t, name, &text, open);
        if self.show == Some(at) {
            (self.show, self.open) = (None, Some(at));
            r.scroll_to_me(Some(Align::TOP));
            self.editor.select(at, text.end()..text.end());
        } else if r.clicked() {
            self.open = (!open).then_some(at);
            if !open {
                self.editor.select(at, text.end()..text.end());
            }
        }
        if self.open != Some(at) {
            return;
        }
        Frame::new().inner_margin(Margin { left: 10, right: 10, top: 2, bottom: 12 }).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.label(widgets::text(purpose(at), 12.0, 400.0, t.muted));
            let box_ = widgets::card(&t).corner_radius(8).inner_margin(Margin::symmetric(12, 10));
            box_.show(ui, |ui| {
                ui.push_id(at, |ui| self.editor.show(ui, cx, &[at], Layout::Notes));
            });
            let blank = cx.book.text(at).is_none_or(|t| t.plain().trim().is_empty());
            if let TextRef::Copyright(volume) = at
                && blank
                && widgets::secondary(ui, &t, icons::WAND_SPARKLES, tr("Write the usual text")).clicked()
            {
                let text = copyright(&cx.book.volume(volume).info, cx.book.language, &clock::today()[..4]);
                cx.edit("copyright text", |b| b.volume_mut(volume).matter.copyright = text);
                self.editor.select(at, Pos::default()..Pos::default());
            }
        });
    }
}

fn purpose(at: TextRef) -> &'static str {
    match at {
        TextRef::Copyright(_) => tr("Who holds the rights, and the ISBN. Behind the title page."),
        TextRef::Dedication(_) => tr("“For …”, on a page of its own."),
        TextRef::Epigraph(_) => tr("A quotation that sets the tone."),
        TextRef::Acknowledgements(_) => tr("Thanks to everybody who helped."),
        _ => tr("A few lines about you, on the last page."),
    }
}

/// The line of a page: its name and how it starts.
fn header(ui: &mut Ui, t: &Theme, name: &str, text: &Text, open: bool) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 8.0, t.hover);
    }
    let y = rect.center().y;
    let arrow = if open { icons::CHEVRON_DOWN } else { icons::CHEVRON_RIGHT };
    ui.painter().text(
        pos2(rect.left() + 14.0, y),
        Align2::CENTER_CENTER,
        arrow,
        FontId::proportional(13.0),
        t.faint,
    );
    let end = widgets::paint_line(
        ui,
        rect.left() + 28.0,
        y,
        widgets::line(ui, widgets::text(name, 13.5, 500.0, t.text), rect.width() - 40.0),
    );
    let start = text.paras().iter().map(|p| p.text.trim()).find(|s| !s.is_empty());
    if !open {
        let (words, color) = start.map_or((tr("Empty"), t.faint), |s| (s, t.muted));
        let room = rect.right() - 12.0 - end - 16.0;
        let line = widgets::line(ui, widgets::text(words, 12.5, 400.0, color), room);
        widgets::paint_line(ui, rect.right() - 12.0 - line.size().x, y, line);
    }
    r.widget_info(|| WidgetInfo::selected(Role::Button, true, open, name));
    r
}

fn row_switch(ui: &mut Ui, t: &Theme, name: &str, on: &mut bool) -> bool {
    let frame = Frame::new().inner_margin(Margin { left: 28, right: 12, top: 4, bottom: 4 });
    frame.show(ui, |ui| widgets::switch(ui, t, name, on).changed()).inner
}

/// The story between its pages, as a quiet landmark.
fn story(ui: &mut Ui, book: &Book, volume: NodeId, t: &Theme) {
    let chapters =
        book.walk_in(volume).iter().filter(|(_, id)| book.node(*id).kind == NodeKind::Chapter).count();
    let count = format!("{chapters} {}", if chapters == 1 { tr("chapter") } else { tr("chapters") });
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
    let band = rect.shrink2(vec2(0.0, 4.0));
    ui.painter().rect_filled(band, 8.0, t.selection.gamma_multiply(0.6));
    let y = rect.center().y;
    let font = FontId::proportional(14.0);
    ui.painter().text(pos2(rect.left() + 14.0, y), Align2::CENTER_CENTER, icons::BOOK_OPEN, font, t.accent);
    let name = widgets::line(ui, widgets::title(tr("Your story"), 15.0, t.text), 200.0);
    widgets::paint_line(ui, rect.left() + 28.0, y, name);
    let count = widgets::line(ui, widgets::text(count, 12.5, 400.0, t.muted), 160.0);
    widgets::paint_line(ui, rect.right() - 12.0 - count.size().x, y, count);
}

/// The usual words of a copyright page.
fn copyright(info: &Info, language: Language, year: &str) -> Text {
    let turkish = language == Language::Turkish;
    let author = match info.author.trim() {
        "" if turkish => "Yazarın adı",
        "" => "Name of the author",
        name => name,
    };
    let mut parts = vec![format!("© {year} {author}")];
    parts.extend(if turkish {
        [
            "Tüm hakları saklıdır. Bu kitabın hiçbir bölümü, tanıtım amacıyla yapılacak kısa alıntılar dışında, hak sahibinin yazılı izni olmadan çoğaltılamaz, yayımlanamaz ve dağıtılamaz.".into(),
            "Bu kitap bir kurgu eseridir. Kişiler, yerler ve olaylar yazarın hayal gücünün ürünüdür; gerçek kişi ve olaylarla benzerlikler rastlantıdır.".into(),
        ]
    } else {
        [
            String::from("All rights reserved. No part of this book may be reproduced, published or distributed without written permission from the copyright holder, except for brief quotations in reviews."),
            "This is a work of fiction. Names, characters, places and events are products of the author’s imagination. Any resemblance to real people or events is a coincidence.".into(),
        ]
    });
    if !info.publisher.trim().is_empty() {
        parts.push(info.publisher.trim().into());
    }
    let isbn = info.isbn.trim();
    if !isbn.is_empty() {
        let prefix = if isbn.starts_with("ISBN") { "" } else { "ISBN " };
        parts.push(format!("{prefix}{isbn}"));
    }
    parts.join("\n\n").as_str().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copyright_in_the_language_of_the_book() {
        let info = Info {
            author: "Işıl Şen".into(),
            publisher: "Deniz".into(),
            isbn: "978-1".into(),
            ..Info::default()
        };
        let text = copyright(&info, Language::Turkish, "2027").plain();
        assert!(text.starts_with("© 2027 Işıl Şen\n\nTüm hakları saklıdır."));
        assert!(text.ends_with("\n\nDeniz\n\nISBN 978-1"));
        let text = copyright(&Info::default(), Language::EnglishUk, "2027").plain();
        assert!(text.starts_with("© 2027 Name of the author\n\nAll rights reserved."));
        assert!(text.ends_with("coincidence."));
    }
}
