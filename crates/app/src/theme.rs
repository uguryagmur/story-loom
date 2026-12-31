//! Colours, fonts and the look of every standard widget.

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Rgba, Shadow, Stroke, Visuals, epaint, vec2,
};
use loom_core::{Highlight, Rgb};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// The colours of the logo. The navigation rail uses them in every theme.
pub const BRAND_GREEN: Color32 = Color32::from_rgb(0x0F, 0x2F, 0x24);
pub const BRAND_GOLD: Color32 = Color32::from_rgb(0xD9, 0xB4, 0x5F);
/// Quiet writing on the green.
pub const BRAND_SAGE: Color32 = Color32::from_rgb(0xB9, 0xC7, 0xBD);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeKind {
    #[default]
    Light,
    Dark,
    Parchment,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub kind: ThemeKind,
    /// Behind everything.
    pub bg: Color32,
    /// Side panels and bars.
    pub panel: Color32,
    /// Cards, inputs, menus.
    pub raised: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    /// Gold for icons, links and marks on the current theme.
    pub accent: Color32,
    /// Main buttons and their text.
    pub fill: Color32,
    pub on_fill: Color32,
    pub selection: Color32,
    /// The sheet of paper in the editor.
    pub page: Color32,
    pub ink: Color32,
    pub danger: Color32,
    pub good: Color32,
}

const fn c(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

impl Theme {
    pub const fn of(kind: ThemeKind) -> Self {
        match kind {
            ThemeKind::Light => Self {
                kind,
                bg: c(0xF3F1EA),
                panel: c(0xFAF9F5),
                raised: c(0xFFFFFF),
                hover: c(0xEFECE2),
                line: c(0xE1DCCF),
                text: c(0x1D2A24),
                muted: c(0x4F5B54),
                faint: c(0x616B65),
                accent: c(0x826216),
                fill: c(0x1B4D3B),
                on_fill: c(0xF5E6BE),
                selection: c(0xEADDB4),
                page: c(0xFFFEFB),
                ink: c(0x22302A),
                danger: c(0xA83F32),
                good: c(0x2B7655),
            },
            ThemeKind::Dark => Self {
                kind,
                bg: c(0x0D1612),
                panel: c(0x121D18),
                raised: c(0x1A2821),
                hover: c(0x21332A),
                line: c(0x283A31),
                text: c(0xE9E5D8),
                muted: c(0xAEB8B0),
                faint: c(0x909D94),
                accent: c(0xDDBB6B),
                fill: c(0xD4AF5A),
                on_fill: c(0x10231B),
                selection: c(0x4D4525),
                page: c(0x121C17),
                ink: c(0xDEDACD),
                danger: c(0xE5806F),
                good: c(0x6CC09A),
            },
            ThemeKind::Parchment => Self {
                kind,
                bg: c(0xE6DBC1),
                panel: c(0xEFE6CF),
                raised: c(0xF8F2E1),
                hover: c(0xE9DDBF),
                line: c(0xD3C5A2),
                text: c(0x382C1C),
                muted: c(0x5C4D34),
                faint: c(0x6E5E3E),
                accent: c(0x7A570E),
                fill: c(0x24503F),
                on_fill: c(0xF5E6BE),
                selection: c(0xDDC98F),
                page: c(0xF7F0DE),
                ink: c(0x3A2E1E),
                danger: c(0x9A3A2A),
                good: c(0x33694D),
            },
        }
    }

    pub fn dark(&self) -> bool {
        self.kind == ThemeKind::Dark
    }
    /// A label, plotline or character colour, adjusted to stay readable as text here: on every
    /// ground of the theme and on its own [`wash`](Self::wash).
    pub fn tint(&self, c: Rgb) -> Color32 {
        let [r, g, b] = c.0;
        let c = Color32::from_rgb(r, g, b);
        if self.dark() {
            lighten(mix(c, Color32::WHITE, 0.25), 0.36)
        } else {
            let most = if self.kind == ThemeKind::Parchment { 0.108 } else { 0.135 };
            darken(mix(c, Color32::BLACK, 0.18), most)
        }
    }
    /// The same colour as a soft background.
    pub fn wash(&self, c: Rgb) -> Color32 {
        mix(self.raised, self.tint(c), if self.dark() { 0.16 } else { 0.14 })
    }
    pub fn highlight(&self, h: Highlight) -> Color32 {
        let c = match h {
            Highlight::Yellow => c(0xF2C94C),
            Highlight::Green => c(0x7BC47F),
            Highlight::Blue => c(0x78B4E0),
            Highlight::Pink => c(0xE991B0),
        };
        mix(self.page, c, if self.dark() { 0.38 } else { 0.5 })
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let theme = if self.dark() { egui::Theme::Dark } else { egui::Theme::Light };
        ctx.set_theme(theme);
        ctx.style_mut_of(theme, |s| self.style(s));
    }

    fn style(&self, s: &mut egui::Style) {
        use egui::TextStyle::*;
        s.text_styles = [
            (Small, FontId::proportional(11.5)),
            (Body, FontId::proportional(13.5)),
            (Button, FontId::proportional(13.5)),
            (Heading, FontId::new(22.0, serif())),
            (Monospace, FontId::monospace(12.5)),
        ]
        .into();
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.interact_size = vec2(32.0, 30.0);
        s.spacing.menu_margin = egui::Margin::same(6);
        s.spacing.window_margin = egui::Margin::same(20);
        s.spacing.combo_width = 140.0;
        s.spacing.icon_width = 18.0;
        s.spacing.scroll = egui::style::ScrollStyle::floating();
        s.interaction.selectable_labels = false;
        s.interaction.tooltip_delay = 0.35;
        s.animation_time = 0.12;

        let v = &mut s.visuals;
        *v = if self.dark() { Visuals::dark() } else { Visuals::light() };
        let r = CornerRadius::same(8);
        v.override_text_color = Some(self.text);
        v.weak_text_color = Some(self.muted);
        v.panel_fill = self.panel;
        v.window_fill = self.raised;
        v.window_stroke = Stroke::new(1.0, self.line);
        v.window_corner_radius = CornerRadius::same(14);
        v.menu_corner_radius = CornerRadius::same(10);
        v.window_shadow = self.shadow(28);
        v.popup_shadow = self.shadow(16);
        v.extreme_bg_color = self.raised;
        v.text_edit_bg_color = Some(self.raised);
        v.faint_bg_color = self.hover;
        v.hyperlink_color = self.accent;
        v.warn_fg_color = self.accent;
        v.error_fg_color = self.danger;
        v.selection.bg_fill = self.selection;
        v.selection.stroke = Stroke::new(1.0, self.text);
        v.text_cursor.stroke = Stroke::new(1.6, self.accent);
        v.slider_trailing_fill = true;

        let w = &mut v.widgets;
        for (state, fill, stroke) in [
            (&mut w.noninteractive, self.panel, self.line),
            (&mut w.inactive, self.raised, self.line),
            (&mut w.hovered, self.hover, self.faint),
            (&mut w.active, self.selection, self.accent),
            (&mut w.open, self.hover, self.accent),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, stroke);
            state.fg_stroke = Stroke::new(1.0, self.text);
            state.corner_radius = r;
            state.expansion = 0.0;
        }
    }

    pub fn shadow(&self, blur: u8) -> Shadow {
        Shadow {
            offset: [0, (blur / 4) as i8],
            blur,
            spread: 0,
            color: Color32::from_black_alpha(if self.dark() { 110 } else { 34 }),
        }
    }
}

/// `t` = 0 gives `a`, 1 gives `b`.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// How bright a colour is to the eye, 0 to 1.
fn luminance(c: Rgba) -> f32 {
    0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
}
/// The same hue, at most as bright as `most`.
fn darken(c: Color32, most: f32) -> Color32 {
    let light = Rgba::from(c);
    let now = luminance(light);
    if now <= most {
        return c;
    }
    let part = most / now;
    Rgba::from_rgb(light.r() * part, light.g() * part, light.b() * part).into()
}
/// Closer to white, until it is at least as bright as `least`.
fn lighten(c: Color32, least: f32) -> Color32 {
    let light = Rgba::from(c);
    let now = luminance(light);
    if now >= least {
        return c;
    }
    let part = (least - now) / (1.0 - now);
    let up = |v: f32| v + (1.0 - v) * part;
    Rgba::from_rgb(up(light.r()), up(light.g()), up(light.b())).into()
}

/// Literata: titles and manuscript text.
pub fn serif() -> FontFamily {
    FontFamily::Name("serif".into())
}
pub fn serif_italic() -> FontFamily {
    FontFamily::Name("serif-italic".into())
}

pub fn install_fonts(ctx: &egui::Context) {
    use epaint::text::{FontData, FontDefinitions};
    let mut d = FontDefinitions::empty();
    for (name, bytes) in [
        ("inter", &include_bytes!("../../../assets/fonts/Inter.ttf")[..]),
        ("literata", include_bytes!("../../../assets/fonts/Literata.ttf")),
        ("literata-italic", include_bytes!("../../../assets/fonts/Literata-Italic.ttf")),
        ("emoji", include_bytes!("../../../assets/fonts/NotoEmoji.ttf")),
        ("arabic", include_bytes!("../../../assets/fonts/NotoSansArabic.ttf")),
        ("arabic-serif", include_bytes!("../../../assets/fonts/NotoNaskhArabic.ttf")),
        ("devanagari", include_bytes!("../../../assets/fonts/NotoSansDevanagari.ttf")),
        ("devanagari-serif", include_bytes!("../../../assets/fonts/NotoSerifDevanagari.ttf")),
        ("cjk-names", include_bytes!("../../../assets/fonts/NotoSansCJK-names.otf")),
    ] {
        d.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }
    // Icons sit a little low on the text line without this.
    let icons = FontData::from_static(include_bytes!("../../../assets/fonts/Lucide.ttf"))
        .tweak(epaint::text::FontTweak { y_offset_factor: 0.07, ..Default::default() });
    d.font_data.insert("icons".into(), Arc::new(icons));
    for (family, fonts) in [
        (FontFamily::Proportional, ["inter", "icons", "emoji", "arabic", "devanagari", "cjk-names"]),
        (FontFamily::Monospace, ["inter", "icons", "emoji", "arabic", "devanagari", "cjk-names"]),
        (serif(), ["literata", "icons", "emoji", "arabic-serif", "devanagari-serif", "cjk-names"]),
        (
            serif_italic(),
            ["literata-italic", "icons", "emoji", "arabic-serif", "devanagari-serif", "cjk-names"],
        ),
    ] {
        d.families.insert(family, fonts.map(String::from).to_vec());
    }
    ctx.set_fonts(d);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What WCAG asks for: small text, and large text or icons.
    const TEXT: f32 = 4.5;
    const SIGN: f32 = 3.0;

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (luminance(a.into()), luminance(b.into()));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    fn themes() -> [Theme; 3] {
        [ThemeKind::Light, ThemeKind::Dark, ThemeKind::Parchment].map(Theme::of)
    }
    fn grounds(t: &Theme) -> [(&'static str, Color32); 5] {
        [("bg", t.bg), ("panel", t.panel), ("raised", t.raised), ("hover", t.hover), ("page", t.page)]
    }

    #[track_caller]
    fn check(t: &Theme, what: &str, front: Color32, back: Color32, least: f32) {
        let now = contrast(front, back);
        assert!(now >= least, "{:?}: {what} has {now:.2} and needs {least}", t.kind);
    }

    #[test]
    fn contrast_is_measured_like_wcag() {
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(c(0x767676), Color32::WHITE) - 4.54).abs() < 0.01);
    }

    #[test]
    fn every_text_is_readable_on_every_ground() {
        for t in themes() {
            let inks = [
                ("text", t.text),
                ("ink", t.ink),
                ("muted", t.muted),
                ("faint", t.faint),
                ("accent", t.accent),
                ("danger", t.danger),
                ("good", t.good),
            ];
            for (name, ink) in inks {
                for (ground, back) in grounds(&t) {
                    check(&t, &format!("{name} on {ground}"), ink, back, TEXT);
                }
                check(&t, &format!("{name} on the selection"), ink, t.selection, SIGN);
            }
            check(&t, "text on the selection", t.text, t.selection, TEXT);
            check(&t, "muted on the selection", t.muted, t.selection, TEXT);
            check(&t, "a main button", t.on_fill, t.fill, TEXT);
            check(&t, "a dangerous button", t.raised, t.danger, TEXT);
            for h in [Highlight::Yellow, Highlight::Green, Highlight::Blue, Highlight::Pink] {
                check(&t, &format!("{h:?}"), t.ink, t.highlight(h), TEXT);
            }
        }
    }

    #[test]
    fn colours_of_the_author_are_readable_everywhere() {
        // Her own colours may be anything.
        let odd = [[255, 238, 0], [0, 255, 102], [16, 16, 16], [0, 0, 255], [255, 255, 255], [0, 0, 0]];
        for t in themes() {
            for color in Rgb::PALETTE.into_iter().chain(odd.map(Rgb)) {
                let (tint, wash) = (t.tint(color), t.wash(color));
                for (ground, back) in grounds(&t) {
                    check(&t, &format!("{color:?} on {ground}"), tint, back, TEXT);
                }
                check(&t, &format!("{color:?} on its wash"), tint, wash, TEXT);
                check(&t, &format!("text on the wash of {color:?}"), t.text, wash, TEXT);
                check(&t, &format!("muted on the wash of {color:?}"), t.muted, wash, TEXT);
            }
        }
    }

    #[test]
    fn the_green_side_is_readable() {
        let t = Theme::of(ThemeKind::Light);
        check(&t, "gold on green", BRAND_GOLD, BRAND_GREEN, TEXT);
        check(&t, "sage on green", BRAND_SAGE, BRAND_GREEN, TEXT);
    }
}
