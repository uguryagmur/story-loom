use super::super::{escape, runs, title_of};
use super::{Epub, cover_file, image_file};
use crate::{Section, SectionKind};
use loom_core::{Align, Para, ParaKind, Style};
use std::fmt::Write;

impl Epub<'_> {
    pub fn page(&self, title: &str, role: &str, body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" lang="{0}" xml:lang="{0}">
<head><meta charset="utf-8"/><title>{1}</title><link rel="stylesheet" type="text/css" href="style.css"/></head>
<body epub:type="{role}">
{body}</body>
</html>
"#,
            self.lang.code,
            escape(title)
        )
    }

    pub fn cover_page(&self) -> String {
        let Some((_, image)) = &self.cover else { return String::new() };
        let alt = format!("{}: {}", self.lang.cover, title_of(&self.edition));
        let body = format!(
            "<section class=\"cover\" epub:type=\"cover\"><img src=\"{}\" alt=\"{}\"/></section>\n",
            cover_file(image),
            escape(&alt)
        );
        self.page(self.lang.cover, "frontmatter", &body)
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
        self.paras(&mut body, &s.paras);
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

    fn paras(&self, out: &mut String, paras: &[impl AsRef<Para>]) {
        let mut open = "";
        let mut first = true; // after a heading or a break
        for p in paras.iter().map(AsRef::as_ref) {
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
            let text = inline(p);
            _ = match p.kind {
                ParaKind::SceneBreak => writeln!(out, "<p class=\"break\" role=\"separator\">* * *</p>"),
                ParaKind::Heading(l) => {
                    let level = l.clamp(1, 3) + 1;
                    writeln!(out, "<h{level}{}>{text}</h{level}>", class(align))
                }
                ParaKind::Image(id) => {
                    let caption = p.text.trim();
                    let image = self.images.get(&id).map(|image| {
                        let alt = escape(if caption.is_empty() { self.lang.image } else { caption });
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
                ParaKind::Body if first => {
                    writeln!(out, "<p{}>{text}</p>", class(format!("first {align}").trim_end()))
                }
                ParaKind::Body | ParaKind::Quote | ParaKind::Table | ParaKind::Screen(_) => {
                    writeln!(out, "<p{}>{text}</p>", class(align))
                }
            };
            first = matches!(p.kind, ParaKind::SceneBreak | ParaKind::Heading(_))
                || (p.kind == ParaKind::Body && p.text.trim().is_empty());
        }
        if !open.is_empty() {
            _ = writeln!(out, "</{open}>");
        }
    }
}

fn inline(p: &Para) -> String {
    let mut out = String::with_capacity(p.text.len() + 16);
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
        out.push_str(&escape(text).replace(['\n', '\u{2028}'], "<br/>"));
        used.rev().for_each(|(_, tag, _)| _ = write!(out, "</{tag}>"));
    }
    out
}
