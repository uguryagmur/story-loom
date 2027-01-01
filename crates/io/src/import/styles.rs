//! Formatting of a Word document: properties of runs and paragraphs, styles and lists.

mod names;

use super::{notice::Problem, parts::Xml, words};
use loom_core::{Format, Highlight, ParaKind, Screen, Style as Look};
use quick_xml::{
    XmlVersion,
    events::{BytesStart, Event},
};
use std::collections::HashMap;

pub fn attr(e: &BytesStart, name: &str) -> Option<String> {
    let found = e.attributes().with_checks(false).flatten().find(|a| a.key.local_name().as_ref() == name)?;
    Some(
        found
            .normalized_value(XmlVersion::Implicit1_0)
            .map_or_else(|_| found.value.to_string(), |v| v.into_owned()),
    )
}
fn number<T: std::str::FromStr>(e: &BytesStart) -> Option<T> {
    attr(e, "val")?.parse().ok()
}
/// A switch such as `<w:b/>` is on unless its value says otherwise.
fn on(e: &BytesStart) -> bool {
    !attr(e, "val").is_some_and(|v| matches!(v.as_str(), "0" | "false" | "off" | "none"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Center,
    Right,
    Both,
}

/// What a run, a paragraph or a style says about formatting. `None` means nothing.
#[derive(Clone, Debug, Default)]
pub struct Props {
    bold: Option<bool>,
    italic: Option<bool>,
    strike: Option<bool>,
    small_caps: Option<bool>,
    underline: Option<bool>,
    highlight: Option<Option<Highlight>>,
    pub side: Option<Side>,
    /// 0 to 8 for headings, 9 for text.
    pub outline: Option<u8>,
    pub list: Option<i64>,
    pub list_level: Option<usize>,
    pub new_page: Option<bool>,
}

impl Props {
    pub fn read(&mut self, name: &str, e: &BytesStart) {
        match name {
            "b" => self.bold = Some(on(e)),
            "i" => self.italic = Some(on(e)),
            "strike" | "dstrike" => self.strike = Some(on(e)),
            "smallCaps" => self.small_caps = Some(on(e)),
            "u" => self.underline = Some(on(e)),
            "highlight" => self.highlight = Some(attr(e, "val").and_then(|c| named_colour(&c))),
            // Google Docs writes highlighting as shading.
            "shd" if self.highlight.is_none() => {
                self.highlight = attr(e, "fill").map(|c| colour(&c));
            }
            "jc" => {
                self.side = match attr(e, "val").as_deref() {
                    Some("center") => Some(Side::Center),
                    Some("right" | "end") => Some(Side::Right),
                    Some("both" | "distribute") => Some(Side::Both),
                    _ => Some(Side::Left),
                }
            }
            "outlineLvl" => self.outline = number(e),
            "numId" => self.list = number(e),
            "ilvl" => self.list_level = number(e),
            "pageBreakBefore" => self.new_page = Some(on(e)),
            _ => {}
        }
    }

    /// These properties where they say something, otherwise those of `base`.
    fn over(&self, base: &Props) -> Props {
        Props {
            bold: self.bold.or(base.bold),
            italic: self.italic.or(base.italic),
            strike: self.strike.or(base.strike),
            small_caps: self.small_caps.or(base.small_caps),
            underline: self.underline.or(base.underline),
            highlight: self.highlight.or(base.highlight),
            side: self.side.or(base.side),
            outline: self.outline.or(base.outline),
            list: self.list.or(base.list),
            list_level: self.list_level.or(base.list_level),
            new_page: self.new_page.or(base.new_page),
        }
    }

    /// The format of a run with these properties and the given character and paragraph style.
    /// Bold in both styles cancels out, as in Word.
    pub fn format(&self, character: &Props, para: &Props) -> Format {
        let toggle = |own: Option<bool>, c: Option<bool>, p: Option<bool>| {
            own.unwrap_or(c.unwrap_or(false) != p.unwrap_or(false))
        };
        let style = Look::default()
            .with(Look::BOLD, toggle(self.bold, character.bold, para.bold))
            .with(Look::ITALIC, toggle(self.italic, character.italic, para.italic))
            .with(Look::STRIKE, toggle(self.strike, character.strike, para.strike))
            .with(Look::SMALL_CAPS, toggle(self.small_caps, character.small_caps, para.small_caps))
            .with(
                Look::UNDERLINE,
                self.underline.or(character.underline).or(para.underline).unwrap_or(false),
            );
        let highlight = self.highlight.or(character.highlight).or(para.highlight).flatten();
        Format { style, highlight, comment: None, change: None }
    }
}

fn named_colour(name: &str) -> Option<Highlight> {
    Some(match name {
        "yellow" | "darkYellow" => Highlight::Yellow,
        "green" | "darkGreen" => Highlight::Green,
        "magenta" | "red" | "darkMagenta" | "darkRed" => Highlight::Pink,
        "none" | "white" => return None,
        // Blue and cyan; grey and black have no better match.
        _ => Highlight::Blue,
    })
}

/// The nearest highlight for `RRGGBB`. Greys are paper colours, not highlights.
fn colour(hex: &str) -> Option<Highlight> {
    let rgb = u32::from_str_radix(hex, 16).ok().filter(|_| hex.len() == 6)?;
    let [r, g, b] = [rgb >> 16, rgb >> 8 & 255, rgb & 255].map(|c| c as i32);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let spread = max - min;
    if spread < 30 {
        return None;
    }
    let hue = if max == r {
        (60 * (g - b) / spread + 360) % 360
    } else if max == g {
        120 + 60 * (b - r) / spread
    } else {
        240 + 60 * (r - g) / spread
    };
    Some(match hue {
        20..75 => Highlight::Yellow,
        75..165 => Highlight::Green,
        165..265 => Highlight::Blue,
        _ => Highlight::Pink,
    })
}

/// What a paragraph or character style is for, judged by its name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Purpose {
    #[default]
    Plain,
    Heading(u8),
    Title,
    /// Lines of a table of contents that Word made.
    Contents,
    Caption,
    Quote,
    Hyperlink,
    /// A paragraph of a screenplay.
    Screen(Screen),
}

/// Names are English in most files; the ids are translated ("Balk1" for "Başlık 1").
fn purpose(name: &str) -> Purpose {
    let name = names::letters(name);
    let level = |prefixes: &[&str]| {
        let rest = prefixes.iter().find_map(|p| name.strip_prefix(p))?;
        rest.parse().ok().filter(|n| (1..=9).contains(n))
    };
    if let Some(n) = level(&["heading", "baslik", "balk"]) {
        return Purpose::Heading(n);
    }
    if level(&["toc", "contents", "icindekiler"]).is_some() {
        return Purpose::Contents;
    }
    match name.as_str() {
        "title" | "konubasligi" | "konubal" => Purpose::Title,
        "chapter" | "chaptertitle" | "chapterheading" | "chaptername" | "bolum" | "bolumbasligi"
        | "bolumadi" => Purpose::Heading(1),
        "tocheading" | "contentsheading" | "icindekilerbasligi" | "tbal" => Purpose::Contents,
        "caption" | "resimyazisi" => Purpose::Caption,
        "hyperlink" | "internetlink" | "kpr" => Purpose::Hyperlink,
        n if n.contains("quot") || n.contains("alinti") || n == "blocktext" => Purpose::Quote,
        n => names::purpose(n).unwrap_or_default(),
    }
}

#[derive(Clone, Debug, Default)]
pub struct Style {
    pub props: Props,
    pub purpose: Purpose,
}

#[derive(Default)]
struct RawStyle {
    base: Option<String>,
    style: Style,
}

#[derive(Default)]
pub struct Styles {
    by_id: HashMap<String, Style>,
    default_para: String,
}

impl Styles {
    pub fn parse(xml: &str) -> Result<Self, Problem> {
        let mut raw: HashMap<String, RawStyle> = HashMap::new();
        let mut defaults = Props::default();
        let mut default_para = String::new();
        let mut id: Option<String> = None;
        let mut in_defaults = false;
        // Table styles hold variants for single rows and cells.
        let mut variant = false;
        each_element(xml, |name, e, open| match (name, open) {
            ("docDefaults", _) => in_defaults = open,
            ("tblStylePr", _) => variant = open,
            ("style", false) => id = None,
            ("style", true) => {
                let new = attr(e, "styleId").unwrap_or_default();
                let is_default = attr(e, "default").is_some_and(|v| v == "1" || v == "true");
                if is_default && attr(e, "type").as_deref() == Some("paragraph") {
                    default_para.clone_from(&new);
                }
                let style = Style { purpose: purpose(&new), ..Style::default() };
                raw.insert(new.clone(), RawStyle { base: None, style });
                id = Some(new);
            }
            (_, true) if in_defaults => defaults.read(name, e),
            (_, true) if !variant => {
                let Some(s) = id.as_ref().and_then(|id| raw.get_mut(id)) else { return };
                match name {
                    "basedOn" => s.base = attr(e, "val"),
                    "name" => {
                        let by_name = purpose(&attr(e, "val").unwrap_or_default());
                        if by_name != Purpose::Plain {
                            s.style.purpose = by_name;
                        }
                    }
                    _ => s.style.props.read(name, e),
                }
            }
            _ => {}
        })?;
        let resolve = |id: &String| {
            let mut out = Style::default();
            let mut next = raw.get(id);
            let own = next.map(|s| s.style.purpose);
            // The limit ends circles of styles based on each other.
            for _ in 0..30 {
                let Some(s) = next else { break };
                out.props = out.props.over(&s.style.props);
                if out.purpose == Purpose::Plain {
                    out.purpose = s.style.purpose;
                }
                next = s.base.as_ref().and_then(|b| raw.get(b));
            }
            // Subtitle and author lines are often based on the title, but are none.
            if out.purpose == Purpose::Title && own != Some(Purpose::Title) {
                out.purpose = Purpose::Plain;
            }
            out
        };
        let mut by_id: HashMap<String, Style> = raw.keys().map(|id| (id.clone(), resolve(id))).collect();
        let normal = by_id.entry(default_para.clone()).or_default();
        normal.props = normal.props.over(&defaults);
        if let Some(side) = defaults.side {
            by_id.values_mut().for_each(|s| s.props.side = s.props.side.or(Some(side)));
        }
        Ok(Self { by_id, default_para })
    }

    /// The style with this id. Files without a style list still use the well-known ids.
    pub fn get(&self, id: Option<&str>) -> Style {
        let id = id.unwrap_or(&self.default_para);
        let by_name = || Style { purpose: purpose(id), ..Style::default() };
        self.by_id.get(id).cloned().unwrap_or_else(by_name)
    }
}

/// How the items of a list look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListLevel {
    pub kind: ParaKind,
    /// The number text is "Chapter 1" or "1. Bölüm".
    pub chapter: bool,
}

#[derive(Default)]
pub struct Lists(HashMap<i64, Vec<ListLevel>>);

impl Lists {
    pub fn parse(xml: &str) -> Result<Self, Problem> {
        let mut shapes: HashMap<String, Vec<ListLevel>> = HashMap::new();
        let mut lists = HashMap::new();
        let (mut shape, mut list) = (String::new(), None);
        each_element(xml, |name, e, open| {
            if !open {
                return;
            }
            match name {
                "abstractNum" => shape = attr(e, "abstractNumId").unwrap_or_default(),
                "num" => {
                    shape = String::new();
                    list = attr(e, "numId").and_then(|n| n.parse().ok());
                }
                "abstractNumId" => {
                    let levels = attr(e, "val").and_then(|s| shapes.get(&s)).cloned().unwrap_or_default();
                    lists.extend(list.map(|l| (l, levels)));
                }
                "lvl" if !shape.is_empty() => {
                    let levels = shapes.entry(shape.clone()).or_default();
                    // Every list gets a copy, so there must be no more than Word has.
                    levels.truncate(8);
                    levels.push(ListLevel::default());
                }
                "numFmt" | "lvlText" => {
                    let Some(level) = shapes.get_mut(&shape).and_then(|s| s.last_mut()) else { return };
                    let value = attr(e, "val").unwrap_or_default();
                    if name == "lvlText" {
                        level.chapter = words::counts_chapters(&value);
                    } else {
                        level.kind = match value.as_str() {
                            "bullet" => ParaKind::Bullet,
                            "none" => ParaKind::Body,
                            _ => ParaKind::Numbered,
                        };
                    }
                }
                _ => {}
            }
        })?;
        Ok(Self(lists))
    }

    pub fn get(&self, props: &Props, base: &Props) -> ListLevel {
        let list = props.list.or(base.list).and_then(|l| self.0.get(&l));
        let level = props.list_level.or(base.list_level).unwrap_or(0);
        list.and_then(|l| l.get(level).or(l.first())).copied().unwrap_or_default()
    }
}

/// Calls `f(local name, element, true)` at the start and `f(.., false)` at the end of every element.
fn each_element(xml: &str, mut f: impl FnMut(&str, &BytesStart, bool)) -> Result<(), Problem> {
    let mut xml = Xml::new(xml);
    let nothing = BytesStart::new("end");
    while let Some(event) = xml.event()? {
        match event {
            Event::Start(e) => f(e.local_name().as_ref(), &e, true),
            Event::End(e) => f(e.local_name().as_ref(), &nothing, false),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_names_in_both_languages() {
        for (name, p) in [
            ("heading 1", Purpose::Heading(1)),
            ("berschrift2", Purpose::Heading(2)),
            ("Überschrift 1", Purpose::Heading(1)),
            ("Titre 1", Purpose::Heading(1)),
            ("Titre", Purpose::Title),
            ("Заголовок 3", Purpose::Heading(3)),
            ("見出し 1", Purpose::Heading(1)),
            ("标题 2", Purpose::Heading(2)),
            ("제목 1", Purpose::Heading(1)),
            ("عنوان 1", Purpose::Heading(1)),
            ("शीर्षक 1", Purpose::Heading(1)),
            ("Κεφάλαιο", Purpose::Heading(1)),
            ("TDC 1", Purpose::Contents),
            ("Beschriftung", Purpose::Caption),
            ("Citação", Purpose::Quote),
            ("Scene Heading", Purpose::Screen(Screen::Scene)),
            ("SP Action", Purpose::Screen(Screen::Action)),
            ("Personnage", Purpose::Screen(Screen::Character)),
            ("Parantez", Purpose::Screen(Screen::Parenthetical)),
            ("セリフ", Purpose::Screen(Screen::Dialogue)),
            ("Geçiş", Purpose::Screen(Screen::Transition)),
            ("Başlık 2", Purpose::Heading(2)),
            ("Balk1", Purpose::Heading(1)),
            ("Başlık 1 Char", Purpose::Plain),
            ("Title", Purpose::Title),
            ("Konu Başlığı", Purpose::Title),
            ("Subtitle", Purpose::Plain),
            ("toc 1", Purpose::Contents),
            ("Intense Quote", Purpose::Quote),
            ("Alıntı", Purpose::Quote),
        ] {
            assert_eq!(purpose(name), p, "{name}");
        }
    }

    #[test]
    fn highlight_colours() {
        for (hex, h) in [
            ("FFFF00", Some(Highlight::Yellow)),
            ("ffd966", Some(Highlight::Yellow)),
            ("00ff00", Some(Highlight::Green)),
            ("9fc5e8", Some(Highlight::Blue)),
            ("FF00FF", Some(Highlight::Pink)),
            ("ea9999", Some(Highlight::Pink)),
            ("FFFFFF", None),
            ("f3f3f3", None),
            ("auto", None),
        ] {
            assert_eq!(colour(hex), h, "{hex}");
        }
    }

    #[test]
    fn lists_have_nine_levels() {
        let level = |f: &str| format!("<w:lvl><w:numFmt w:val='{f}'/></w:lvl>");
        let levels = level("bullet") + &level("decimal").repeat(1000);
        let xml = format!(
            "<w:numbering><w:abstractNum w:abstractNumId='0'>{levels}</w:abstractNum>\
             <w:num w:numId='5'><w:abstractNumId w:val='0'/></w:num></w:numbering>"
        );
        let lists = Lists::parse(&xml).unwrap();
        assert_eq!((lists.0[&5].len(), lists.0[&5][0].kind), (9, ParaKind::Bullet));
    }

    #[test]
    fn styles_inherit_and_circles_end() {
        let xml = r#"<w:styles>
            <w:docDefaults><w:rPrDefault><w:rPr><w:i/></w:rPr></w:rPrDefault></w:docDefaults>
            <w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style>
            <w:style w:styleId="A"><w:basedOn w:val="B"/><w:rPr><w:b w:val="0"/></w:rPr></w:style>
            <w:style w:styleId="Title"/><w:style w:styleId="Subtitle"><w:basedOn w:val="Title"/></w:style>
            <w:style w:styleId="B"><w:name w:val="heading 2"/><w:basedOn w:val="A"/><w:rPr><w:b/><w:u w:val="single"/></w:rPr></w:style>
        </w:styles>"#;
        let s = Styles::parse(xml).unwrap();
        let a = s.get(Some("A"));
        assert_eq!(
            (a.purpose, a.props.bold, a.props.underline),
            (Purpose::Heading(2), Some(false), Some(true))
        );
        assert_eq!(s.get(None).props.italic, Some(true));
        assert_eq!(s.get(Some("Subtitle")).purpose, Purpose::Plain);
        assert_eq!(s.get(Some("Heading3")).purpose, Purpose::Heading(3));
    }
}
