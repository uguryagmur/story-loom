use super::super::{bare, escape, flush, printed, runs, title_of};
use super::{Epub, cover_file, image_file};
use crate::{Section, SectionKind};
use loom_core::{Align, NOTE, Para, ParaKind, Screen, Style, Table, Text};
use std::{fmt::Write, sync::Arc};

/// The footnotes of a chapter so far.
type Notes = Vec<Arc<Text>>;

impl Epub<'_> {
    pub fn page(&self, title: &str, role: &str, body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" lang="{0}" xml:lang="{0}"{2}>
<head><meta charset="utf-8"/><title>{1}</title><link rel="stylesheet" type="text/css" href="style.css"/></head>
<body epub:type="{role}">
{body}</body>
</html>
"#,
            self.code,
            escape(title),
            if self.edition.language.rtl() { " dir=\"rtl\"" } else { "" }
        )
    }

    pub fn cover_page(&self) -> String {
        let Some((_, image)) = &self.cover else { return String::new() };
        let alt = format!("{}: {}", self.words.cover, title_of(&self.edition));
        let body = format!(
            "<section class=\"cover\" epub:type=\"cover\"><img src=\"{}\" alt=\"{}\"/></section>\n",
            cover_file(image),
            escape(&alt)
        );
        self.page(self.words.cover, "frontmatter", &body)
    }

    pub fn section(&self, s: &Section) -> String {
        use SectionKind::*;
        let (matter, attributes) = match s.kind {
            Title => ("frontmatter", r#"class="title-page" epub:type="titlepage""#),
            Copyright => ("frontmatter", r#"class="copyright" epub:type="copyright-page""#),
            Dedication => {
                ("frontmatter", r#"class="dedication" epub:type="dedication" role="doc-dedication""#)
            }
            Epigraph => ("frontmatter", r#"class="epigraph" epub:type="epigraph" role="doc-epigraph""#),
            Contents => ("frontmatter", ""),
            Part => ("bodymatter", r#"class="part" epub:type="part" role="doc-part""#),
            Chapter if s.heading().is_empty() => ("bodymatter", r#"class="no-heading" epub:type="chapter""#),
            Chapter => ("bodymatter", r#"epub:type="chapter" role="doc-chapter""#),
            Acknowledgements => ("backmatter", r#"epub:type="acknowledgments" role="doc-acknowledgments""#),
            AboutAuthor => ("backmatter", r#"class="about-author""#),
        };
        // A role needs a name; the heading gives it.
        let label = if s.heading().is_empty() { "" } else { " aria-labelledby=\"heading\"" };
        let mut body = format!("<section {attributes}{label}>\n");
        if s.kind == Title {
            self.title_page(&mut body);
        }
        let title = escape(&s.title);
        _ = match (s.number.is_empty(), s.title.is_empty()) {
            (true, true) => Ok(()),
            (true, false) => writeln!(body, "<h1 id=\"heading\">{title}</h1>"),
            (false, true) => writeln!(body, "<h1 id=\"heading\">{}</h1>", s.number),
            (false, false) => {
                writeln!(body, "<h1 id=\"heading\"><span class=\"number\">{}</span> {title}</h1>", s.number)
            }
        };
        let mut notes = vec![];
        self.paras(&mut body, &s.paras, &mut notes);
        self.footnotes(&mut body, &notes);
        body.push_str("</section>\n");
        let heading = s.heading();
        self.page(if heading.is_empty() { title_of(&self.edition) } else { &heading }, matter, &body)
    }

    fn title_page(&self, out: &mut String) {
        let info = &self.edition.info;
        _ = writeln!(out, "<h1 epub:type=\"title\">{}</h1>", escape(title_of(&self.edition)));
        let lines = [
            ("subtitle", &info.subtitle),
            ("series", &info.series),
            ("author", &info.author),
            ("publisher", &info.publisher),
        ];
        for (class, line) in lines {
            if !line.trim().is_empty() {
                _ = writeln!(out, "<p class=\"{class}\">{}</p>", escape(line.trim()));
            }
        }
    }

    /// The footnotes after the chapter. A reader that knows them hides them and opens each one where it
    /// belongs.
    fn footnotes(&self, out: &mut String, notes: &Notes) {
        if notes.is_empty() {
            return;
        }
        let name = self.words.notes;
        _ = writeln!(out, "<section class=\"notes\" epub:type=\"footnotes\" aria-label=\"{name}\">");
        for (i, note) in notes.iter().enumerate() {
            let n = i + 1;
            let mut inner = String::new();
            self.paras(&mut inner, note.paras(), &mut vec![]);
            let back = format!(
                "<a class=\"back\" role=\"doc-backlink\" href=\"#ref-{n}\" title=\"{}\">{n}</a> ",
                self.words.back
            );
            match inner.find('>') {
                Some(end) if inner.starts_with("<p") => inner.insert_str(end + 1, &back),
                _ => inner.insert_str(0, &format!("<p>{}</p>\n", back.trim_end())),
            }
            _ = writeln!(
                out,
                "<aside id=\"note-{n}\" epub:type=\"footnote\" role=\"doc-footnote\">\n{inner}</aside>"
            );
        }
        out.push_str("</section>\n");
    }

    fn table(&self, out: &mut String, table: &Table, caption: &str) {
        // Many columns need smaller letters on a phone.
        let class = if table.columns() > 3 { "table wide" } else { "table" };
        _ = writeln!(out, "<figure class=\"{class}\">\n<table>");
        if !table.widths.is_empty() {
            out.push_str("<colgroup>");
            for share in table.shares() {
                _ = write!(out, "<col style=\"width: {:.1}%\"/>", share * 100.0);
            }
            out.push_str("</colgroup>\n");
        }
        let row = |out: &mut String, cells: &[Text], open: &str, close: &str| {
            out.push_str("<tr>");
            for cell in cells {
                _ = write!(out, "<{open}>{}</{close}>", self.cell(cell));
            }
            out.push_str("</tr>\n");
        };
        let (head, body) = table.rows.split_at(usize::from(table.header));
        if let [head] = head {
            out.push_str("<thead>\n");
            row(out, head, "th scope=\"col\"", "th");
            out.push_str("</thead>\n");
        }
        if !body.is_empty() {
            out.push_str("<tbody>\n");
            body.iter().for_each(|cells| row(out, cells, "td", "td"));
            out.push_str("</tbody>\n");
        }
        out.push_str("</table>");
        if !caption.is_empty() {
            _ = write!(out, "\n<figcaption>{caption}</figcaption>");
        }
        out.push_str("\n</figure>\n");
    }

    fn cell(&self, cell: &Text) -> String {
        match cell.paras() {
            [p] if p.kind == ParaKind::Body && p.align == Align::Auto => inline(p, &mut vec![]),
            paras => {
                let mut out = String::from("\n");
                self.paras(&mut out, paras, &mut vec![]);
                out
            }
        }
    }

    fn paras(&self, out: &mut String, paras: &[Arc<Para>], notes: &mut Notes) {
        let mut open = "";
        let mut first = true; // after a heading or a break
        let language = self.edition.language;
        for p in paras {
            let group = match p.kind {
                ParaKind::Quote => "blockquote",
                ParaKind::Bullet => "ul",
                ParaKind::Numbered => "ol",
                _ => "",
            };
            if group != open {
                if !open.is_empty() {
                    _ = writeln!(out, "</{open}>");
                }
                if !group.is_empty() {
                    _ = writeln!(out, "<{group}>");
                }
                open = group;
            }
            let align = match p.align {
                Align::Auto => "",
                Align::Left => "left",
                Align::Center => "center",
                Align::Right => "right",
            };
            let class = |class: &str| match class {
                "" => String::new(),
                _ => format!(" class=\"{class}\""),
            };
            let text = inline(&printed(language, p), notes);
            _ = match p.kind {
                ParaKind::SceneBreak => writeln!(out, "<p class=\"break\" role=\"separator\">* * *</p>"),
                ParaKind::Heading(l) => {
                    let level = l.clamp(1, 3) + 1;
                    writeln!(out, "<h{level}{}>{text}</h{level}>", class(align))
                }
                ParaKind::Image(id) => {
                    let caption = &*bare(p);
                    let image = self.images.get(&id).map(|image| {
                        let alt = escape(if caption.is_empty() { self.words.image } else { caption });
                        format!("<img src=\"{}\" alt=\"{alt}\"/>", image_file(id, image))
                    });
                    match (image, caption.is_empty()) {
                        (None, true) => Ok(()),
                        (None, false) => writeln!(out, "<p class=\"center\">{text}</p>"),
                        (Some(image), true) => writeln!(out, "<figure>{image}</figure>"),
                        (Some(image), false) => {
                            writeln!(out, "<figure>{image}<figcaption>{text}</figcaption></figure>")
                        }
                    }
                }
                ParaKind::Bullet | ParaKind::Numbered => writeln!(out, "<li{}>{text}</li>", class(align)),
                ParaKind::Body if p.text.trim().is_empty() => writeln!(out, "<p>\u{a0}</p>"),
                ParaKind::Table => {
                    if let Some(table) = &p.table {
                        self.table(out, table, text.trim());
                    }
                    Ok(())
                }
                ParaKind::Screen(line) => {
                    let name = match line {
                        Screen::Scene => "scene-heading",
                        Screen::Action => "action",
                        Screen::Character => "character",
                        Screen::Parenthetical => "parenthetical",
                        Screen::Dialogue => "dialogue",
                        Screen::Transition => "transition",
                    };
                    writeln!(out, "<p{}>{text}</p>", class(format!("{name} {align}").trim_end()))
                }
                ParaKind::Body if flush(language, p, first) => {
                    writeln!(out, "<p{}>{text}</p>", class(format!("first {align}").trim_end()))
                }
                ParaKind::Body | ParaKind::Quote => writeln!(out, "<p{}>{text}</p>", class(align)),
            };
            first = matches!(p.kind, ParaKind::SceneBreak | ParaKind::Heading(_))
                || (p.kind == ParaKind::Body && p.text.trim().is_empty());
        }
        if !open.is_empty() {
            _ = writeln!(out, "</{open}>");
        }
    }
}

/// The text of a paragraph. Its footnotes join the others.
fn inline(p: &Para, notes: &mut Notes) -> String {
    let mut out = String::with_capacity(p.text.len() + 16);
    let mut own = p.notes.iter();
    for (format, text) in runs(p, false) {
        let tags = [
            (Style::BOLD, "strong", ""),
            (Style::ITALIC, "em", ""),
            (Style::UNDERLINE, "u", ""),
            (Style::STRIKE, "s", ""),
            (Style::SMALL_CAPS, "span", " class=\"small-caps\""),
        ];
        let used = tags.iter().filter(|(style, ..)| format.style.has(*style));
        used.clone().for_each(|(_, tag, class)| _ = write!(out, "<{tag}{class}>"));
        for (i, part) in text.split(NOTE).enumerate() {
            if i > 0
                && let Some(note) = own.next()
            {
                notes.push(note.clone());
                let n = notes.len();
                _ = write!(
                    out,
                    "<a class=\"ref\" epub:type=\"noteref\" role=\"doc-noteref\" id=\"ref-{n}\" \
                     href=\"#note-{n}\">{n}</a>"
                );
            }
            out.push_str(&escape(part).replace(['\n', '\u{2028}'], "<br/>"));
        }
        used.rev().for_each(|(_, tag, _)| _ = write!(out, "</{tag}>"));
    }
    out
}
