//! The fonts: those the app brings along, and for Chinese, Japanese and Korean, whose fonts are
//! too large for that, those of the computer. They are looked for by name in the usual folders and
//! mapped into memory, and only when a book or a word needs them.

use crate::theme::{serif, serif_italic};
use eframe::egui::{
    Context, FontFamily, Id,
    epaint::text::{
        FallbackRequest, FontData, FontDefinitions, FontInsert, FontProvider, FontTweak, VariationCoords,
    },
};
use loom_core::{Language, Script, lang};
use skrifa::{FontRef, MetadataProvider, raw::FileRef, string::StringId};
use std::{
    cell::Cell,
    collections::HashMap,
    fs::File,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex, OnceLock, PoisonError},
};

/// A font for one script that is not among those of the app.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemFont {
    pub script: Script,
    pub serif: bool,
    /// The whole file, which may hold several fonts.
    pub bytes: &'static [u8],
    /// Which font of the file.
    pub index: u32,
}

/// The scripts whose fonts come from the computer.
const FOREIGN: [Script; 3] = [Script::Japanese, Script::Chinese, Script::Hangul];

const BUNDLED: [(&str, &[u8]); 9] = [
    ("inter", include_bytes!("../../../assets/fonts/Inter.ttf")),
    ("literata", include_bytes!("../../../assets/fonts/Literata.ttf")),
    ("literata-italic", include_bytes!("../../../assets/fonts/Literata-Italic.ttf")),
    ("emoji", include_bytes!("../../../assets/fonts/NotoEmoji.ttf")),
    ("arabic", include_bytes!("../../../assets/fonts/NotoSansArabic.ttf")),
    ("arabic-serif", include_bytes!("../../../assets/fonts/NotoNaskhArabic.ttf")),
    ("devanagari", include_bytes!("../../../assets/fonts/NotoSansDevanagari.ttf")),
    ("devanagari-serif", include_bytes!("../../../assets/fonts/NotoSerifDevanagari.ttf")),
    ("cjk-names", NAMES),
];
/// The few characters in the names of languages, so that a list of them loads no other font.
const NAMES: &[u8] = include_bytes!("../../../assets/fonts/NotoSansCJK-names.otf");

/// The family for Arabic letters and all that stands between them: spaces and brackets come from
/// the same font, so that a whole sentence is shaped at once.
pub fn arabic(serif: bool) -> FontFamily {
    FontFamily::Name(if serif { "arabic-first-serif" } else { "arabic-first" }.into())
}
/// The family for Chinese, Japanese and Korean. Many of their fonts have the bold letters in a
/// font of its own, so a weight in the format is not enough.
pub fn wide(serif: bool, bold: bool) -> FontFamily {
    FontFamily::Name(WIDE[usize::from(serif) * 2 + usize::from(bold)].into())
}
const WIDE: [&str; 4] = ["wide", "wide-bold", "wide-serif", "wide-serif-bold"];

/// Chinese, Japanese and Korean characters, with their punctuation and wide forms.
pub fn is_wide(c: char) -> bool {
    matches!(c,
        '\u{1100}'..='\u{11FF}' | '\u{2E80}'..='\u{A4CF}' | '\u{A960}'..='\u{A97F}' | '\u{AC00}'..='\u{D7FF}'
        | '\u{F900}'..='\u{FAFF}' | '\u{FE30}'..='\u{FE4F}' | '\u{FF00}'..='\u{FFEF}'
        | '\u{1B000}'..='\u{1B16F}' | '\u{20000}'..='\u{3FFFF}')
}
/// Korean letters, which stand in words with spaces between them.
pub fn is_hangul(c: char) -> bool {
    matches!(c, '\u{1100}'..='\u{11FF}' | '\u{3130}'..='\u{318F}' | '\u{A960}'..='\u{A97F}'
        | '\u{AC00}'..='\u{D7FF}' | '\u{FFA0}'..='\u{FFDC}')
}

/// Gives the window its fonts. Of Japanese, Chinese and Korean the first in the list decides how
/// the characters look that they share. Others are loaded when a character of them is shown. Costs
/// nothing if the fonts are there already, so it can be called in every frame.
pub fn install(ctx: &Context, languages: &[Language]) {
    let mut first: Vec<Script> = vec![];
    for script in languages.iter().map(|l| l.script()).filter(|s| FOREIGN.contains(s)) {
        if !first.contains(&script) {
            first.push(script);
        }
    }
    let (id, finder) = (Id::unique("fonts"), Finder { first, fixed: FIXED.get() });
    if ctx.data(|d| d.get_temp::<Finder>(id)).as_ref() == Some(&finder) {
        return;
    }
    ctx.set_fonts(finder.definitions());
    ctx.set_font_providers(vec![Arc::new(finder.clone())]);
    ctx.data_mut(|d| d.insert_temp(id, finder));
}

/// The fonts of this computer for a script, one without and one with serifs if there are both.
/// Empty for scripts whose fonts the app brings along.
pub fn system(script: Script) -> Vec<SystemFont> {
    let regular = |f: &&Face| !f.bold;
    faces(script, FIXED.get()).iter().filter(regular).map(|f| f.font).collect()
}
/// The fonts of this computer that a printed book may need: any book can have a word in them.
pub fn for_print() -> Vec<loom_io::FontFile> {
    let file = |f: SystemFont| loom_io::FontFile {
        script: f.script,
        serif: f.serif,
        bytes: f.bytes,
        index: f.index,
    };
    FOREIGN.into_iter().flat_map(system).map(file).collect()
}
/// Whether a book in this script cannot be shown because the computer has no font for it.
pub fn missing(script: Script) -> bool {
    FOREIGN.contains(&script) && faces(script, FIXED.get()).is_empty()
}

thread_local!(static FIXED: Cell<Option<&'static [u8]>> = const { Cell::new(None) });

/// Makes this the only Chinese, Japanese and Korean font on this thread, for tests and
/// screenshots: every computer has others. Without any bytes there is none at all.
pub fn fix(font: &'static [u8]) {
    FIXED.set(Some(font));
}

/// Finds a font for a character that the fonts of the app do not have.
#[derive(Clone, PartialEq)]
struct Finder {
    /// The scripts of the book and the menus.
    first: Vec<Script>,
    fixed: Option<&'static [u8]>,
}

impl Finder {
    fn definitions(&self) -> FontDefinitions {
        let mut d = FontDefinitions::empty();
        for (name, bytes) in BUNDLED {
            d.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
        }
        // Icons sit a little low on the text line without this.
        let icons = FontData::from_static(include_bytes!("../../../assets/fonts/Lucide.ttf"))
            .tweak(FontTweak { y_offset_factor: 0.07, ..Default::default() });
        d.font_data.insert("icons".into(), Arc::new(icons));

        let mut wide_ones = |serif: bool, bold: bool| -> Vec<String> {
            let faces = self.first.iter().filter_map(|s| self.faces(*s, serif, bold).next());
            let named = faces.map(|f| (f.name(), Arc::new(f.data())));
            named.map(|(name, data)| (d.font_data.insert(name.clone(), data), name).1).collect()
        };
        let mut families = vec![];
        for (family, own, serif) in [
            (FontFamily::Proportional, "inter", false),
            (FontFamily::Monospace, "inter", false),
            (self::serif(), "literata", true),
            (serif_italic(), "literata-italic", true),
            (arabic(false), "inter", false),
            (arabic(true), "literata", true),
            (wide(false, false), "inter", false),
            (wide(false, true), "inter", false),
            (wide(true, false), "literata", true),
            (wide(true, true), "literata", true),
        ] {
            let letters = if serif { ["arabic-serif", "devanagari-serif"] } else { ["arabic", "devanagari"] };
            let mut chain = [own, "icons", "emoji", letters[0], letters[1]].map(String::from).to_vec();
            let wides = wide_ones(serif, family == wide(serif, true));
            if family == arabic(serif) {
                chain.swap(0, 3);
            } else if WIDE.iter().any(|w| family == FontFamily::Name((*w).into())) {
                chain.splice(0..0, wides);
            } else {
                chain.extend(wides);
            }
            // In a text the characters of a word should not come from two fonts: see `font_for`.
            if matches!(family, FontFamily::Proportional | FontFamily::Monospace) {
                chain.push("cjk-names".into());
            }
            families.push((family, chain));
        }
        d.families.extend(families);
        d
    }

    /// The fonts for a script, the most fitting one first.
    fn faces(&self, script: Script, serif: bool, bold: bool) -> impl Iterator<Item = &'static Face> {
        let mut faces: Vec<_> = faces(script, self.fixed).iter().collect();
        // Fonts with every weight have no bold one beside them.
        faces.sort_by_key(|f| (f.font.serif != serif, f.bold != bold));
        faces.into_iter()
    }

    /// The scripts a character may belong to, the most likely one first.
    fn scripts(&self, c: char) -> Vec<Script> {
        let own = match c {
            _ if is_hangul(c) => Some(Script::Hangul),
            '\u{3040}'..='\u{30FF}' => Some(Script::Japanese),
            _ => None,
        };
        let mut all: Vec<Script> = own.into_iter().chain(self.first.iter().copied()).chain(FOREIGN).collect();
        let mut seen = vec![];
        all.retain(|s| !seen.contains(s) && (seen.push(*s), true).1);
        all
    }
}

impl FontProvider for Finder {
    fn font_for(&self, request: &FallbackRequest<'_>) -> Option<FontInsert> {
        let c = request.cluster.chars().next().filter(|c| is_wide(*c))?;
        let is = |names: &[FontFamily]| names.contains(request.family);
        let bold = is(&[wide(false, true), wide(true, true)]);
        let with_serifs = is(&[serif(), serif_italic(), arabic(true), wide(true, false), wide(true, true)]);
        let mut faces = self.scripts(c).into_iter().flat_map(|s| self.faces(s, with_serifs, bold));
        let names = || FontInsert::new("cjk-names", FontData::from_static(NAMES), vec![]);
        match faces.find(|f| f.has(c)) {
            Some(f) => Some(FontInsert::new(&f.name(), f.data(), vec![])),
            None => face_at(NAMES, 0).filter(|f| f.charmap().map(c).is_some()).map(|_| names()),
        }
    }
}

// --- the fonts of the computer ---------------------------------------------------------

struct Face {
    font: SystemFont,
    bold: bool,
    /// Has every weight in itself.
    variable: bool,
}

impl Face {
    fn name(&self) -> String {
        let SystemFont { script, serif, bytes, index } = self.font;
        format!("{script:?} serif:{serif} bold:{} {:p} {index}", self.bold, bytes.as_ptr())
    }
    fn data(&self) -> FontData {
        let weight = if self.bold { 700.0 } else { 400.0 };
        let coords =
            if self.variable { VariationCoords::new([(b"wght", weight)]) } else { Default::default() };
        // Hinting would look at every one of up to 65,000 characters before the first is drawn.
        let tweak = FontTweak { hinting: Some(false), coords, ..Default::default() };
        FontData { index: self.font.index, ..FontData::from_static(self.font.bytes) }.tweak(tweak)
    }
    fn has(&self, c: char) -> bool {
        face_at(self.font.bytes, self.font.index).is_some_and(|f| draws(&f, c))
    }
}

fn face_at(bytes: &'static [u8], index: u32) -> Option<FontRef<'static>> {
    FontRef::from_index(bytes, index).ok()
}
/// Newer systems have fonts in formats that cannot be drawn here: a character alone is not enough.
fn draws(font: &FontRef, c: char) -> bool {
    font.charmap().map(c).is_some_and(|id| font.outline_glyphs().get(id).is_some())
}

/// Fonts to look for: how their files begin, in lower case, and the name of the family in them.
struct Known {
    script: Script,
    serif: bool,
    files: &'static [&'static str],
    family: &'static str,
}

/// The best first. Every system has other ones, so one list is enough for all.
#[rustfmt::skip]
const KNOWN: &[Known] = {
    use Script::{Chinese, Hangul, Japanese};
    const fn k(script: Script, serif: bool, files: &'static [&'static str], family: &'static str) -> Known {
        Known { script, serif, files, family }
    }
    const NOTO: &str = "notosanscjk-";
    const NOTO_SERIF: &str = "notoserifcjk-";
    const HAN: &str = "sourcehansans.";
    const HAN_SERIF: &str = "sourcehanserif.";
    &[
        k(Japanese, false, &["ヒラギノ角ゴシック w"], "Hiragino Sans"),
        k(Japanese, false, &["yugothm.", "yugothb."], "Yu Gothic"),
        k(Japanese, false, &[NOTO, "notosanscjkjp-"], "Noto Sans CJK JP"),
        k(Japanese, false, &["notosansjp"], "Noto Sans JP"),
        k(Japanese, false, &[HAN, "sourcehansansjp-", "sourcehansans-"], "Source Han Sans"),
        k(Japanese, false, &["meiryo"], "Meiryo"),
        k(Japanese, false, &["msgothic."], "MS PGothic"),
        k(Japanese, false, &["ipagp.", "ipaexg."], "IPA"),
        k(Japanese, false, &["droidsansfallback"], "Droid Sans Fallback"),
        k(Japanese, true, &["ヒラギノ明朝 pron"], "Hiragino Mincho ProN"),
        k(Japanese, true, &["yumin"], "Yu Mincho"),
        k(Japanese, true, &[NOTO_SERIF, "notoserifcjkjp-"], "Noto Serif CJK JP"),
        k(Japanese, true, &["notoserifjp"], "Noto Serif JP"),
        k(Japanese, true, &[HAN_SERIF, "sourcehanserifjp-", "sourcehanserif-"], "Source Han Serif"),
        k(Japanese, true, &["msmincho."], "MS PMincho"),
        k(Japanese, true, &["ipamp.", "ipaexm."], "IPA"),
        k(Chinese, false, &["pingfang."], "PingFang SC"),
        k(Chinese, false, &["hiragino sans gb."], "Hiragino Sans GB"),
        k(Chinese, false, &["stheiti "], "Heiti SC"),
        k(Chinese, false, &["msyh"], "Microsoft YaHei"),
        k(Chinese, false, &[NOTO, "notosanscjksc-"], "Noto Sans CJK SC"),
        k(Chinese, false, &["notosanssc"], "Noto Sans SC"),
        k(Chinese, false, &[HAN, "sourcehansanssc-"], "Source Han Sans SC"),
        k(Chinese, false, &["sourcehansanscn-"], "Source Han Sans CN"),
        k(Chinese, false, &["simhei."], "SimHei"),
        k(Chinese, false, &["wqy-microhei."], "WenQuanYi Micro Hei"),
        k(Chinese, false, &["wqy-zenhei."], "WenQuanYi Zen Hei"),
        k(Chinese, false, &["droidsansfallback"], "Droid Sans Fallback"),
        k(Chinese, true, &["songti."], "Songti SC"),
        k(Chinese, true, &["simsun."], "SimSun"),
        k(Chinese, true, &[NOTO_SERIF, "notoserifcjksc-"], "Noto Serif CJK SC"),
        k(Chinese, true, &["notoserifsc"], "Noto Serif SC"),
        k(Chinese, true, &[HAN_SERIF, "sourcehanserifsc-"], "Source Han Serif SC"),
        k(Chinese, true, &["sourcehanserifcn-"], "Source Han Serif CN"),
        k(Hangul, false, &["applesdgothicneo."], "Apple SD Gothic Neo"),
        k(Hangul, false, &["malgun"], "Malgun Gothic"),
        k(Hangul, false, &[NOTO, "notosanscjkkr-"], "Noto Sans CJK KR"),
        k(Hangul, false, &["notosanskr"], "Noto Sans KR"),
        k(Hangul, false, &[HAN, "sourcehansanskr-", "sourcehansansk-"], "Source Han Sans K"),
        k(Hangul, false, &["nanumgothic"], "NanumGothic"),
        k(Hangul, false, &["droidsansfallback"], "Droid Sans Fallback"),
        k(Hangul, true, &["applemyungjo."], "AppleMyungjo"),
        k(Hangul, true, &["batang."], "Batang"),
        k(Hangul, true, &[NOTO_SERIF, "notoserifcjkkr-"], "Noto Serif CJK KR"),
        k(Hangul, true, &["notoserifkr"], "Noto Serif KR"),
        k(Hangul, true, &[HAN_SERIF, "sourcehanserifkr-", "sourcehanserifk-"], "Source Han Serif K"),
        k(Hangul, true, &["nanummyeongjo"], "NanumMyeongjo"),
    ]
};

/// The fonts of a script: regular and bold, without and with serifs, as far as there are any.
fn faces(script: Script, fixed: Option<&'static [u8]>) -> &'static [Face] {
    static FOUND: [OnceLock<Vec<Face>>; 3] = [const { OnceLock::new() }; 3];
    static ONLY: Mutex<Vec<(usize, &'static [Face])>> = Mutex::new(vec![]);
    let Some(i) = FOREIGN.iter().position(|s| *s == script) else { return &[] };
    let Some(bytes) = fixed else {
        return FOUND[i].get_or_init(|| find(script, &FILES));
    };
    let mut only = ONLY.lock().unwrap_or_else(PoisonError::into_inner);
    let key = bytes.as_ptr() as usize * 4 + i;
    if let Some((_, faces)) = only.iter().find(|o| o.0 == key) {
        return faces;
    }
    let font = SystemFont { script, serif: false, bytes, index: 0 };
    let face = face_at(bytes, 0).map(|f| Face { font, bold: false, variable: !f.axes().is_empty() });
    let faces: &'static [Face] = face.into_iter().collect::<Vec<_>>().leak();
    only.push((key, faces));
    faces
}

/// The files of the computer that may be meant in [`KNOWN`], by their names.
static FILES: LazyLock<Vec<(String, PathBuf)>> = LazyLock::new(|| {
    let mut files = vec![];
    folders().iter().for_each(|f| list(f, 4, &mut files));
    files
});

fn folders() -> Vec<PathBuf> {
    let var = |name| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let home = |folder: &str| var("HOME").map(|h| h.join(folder));
    let own: Vec<Option<PathBuf>> = if cfg!(target_os = "macos") {
        let assets = "/System/Library/AssetsV2/com_apple_MobileAsset_Font";
        let all = ["/System/Library/Fonts".into(), "/Library/Fonts".into()].into_iter();
        // Newer systems keep PingFang among the fonts they load later.
        let later = (6..10).map(|n| format!("{assets}{n}"));
        all.chain(later).map(|f| Some(f.into())).chain([home("Library/Fonts")]).collect()
    } else if cfg!(windows) {
        let system = var("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        let hers = var("LOCALAPPDATA").map(|d| d.join(r"Microsoft\Windows\Fonts"));
        vec![Some(system.join("Fonts")), hers]
    } else {
        let hers = var("XDG_DATA_HOME").map(|d| d.join("fonts")).or_else(|| home(".local/share/fonts"));
        let all = ["/usr/share/fonts", "/usr/local/share/fonts", "/run/host/fonts"].into_iter();
        [hers, home(".fonts")].into_iter().chain(all.map(|f| Some(f.into()))).collect()
    };
    own.into_iter().flatten().collect()
}

/// Adds the files of a folder and those in it, looking at nothing but their names.
fn list(folder: &Path, depth: u8, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        // macOS writes ギ in the name of a file as two characters.
        let name = lang::lower(Language::EnglishUs, &lang::composed(&name.to_string_lossy()));
        if [".ttf", ".ttc", ".otf", ".otc"].iter().any(|e| name.ends_with(e)) {
            if KNOWN.iter().flat_map(|k| k.files).any(|f| name.starts_with(f)) {
                out.push((name, entry.path()));
            }
        } else if depth > 0 && entry.path().is_dir() {
            list(&entry.path(), depth - 1, out);
        }
    }
}

fn find(script: Script, files: &[(String, PathBuf)]) -> Vec<Face> {
    let known = |serif| KNOWN.iter().filter(move |k| k.script == script && k.serif == serif);
    let best = |serif| {
        known(serif).find_map(|k| {
            let own = files.iter().filter(|(name, _)| k.files.iter().any(|f| name.starts_with(f)));
            Some(pick(k, own.filter_map(|(_, path)| map(path)))).filter(|f| !f.is_empty())
        })
    };
    [false, true].into_iter().filter_map(best).flatten().collect()
}

/// The regular and the bold font of a family in some files.
fn pick(known: &Known, files: impl Iterator<Item = &'static [u8]>) -> Vec<Face> {
    let probe = match known.script {
        Script::Japanese => 'の',
        Script::Hangul => '한',
        _ => '们',
    };
    // How well the name fits, the weight, whether it can change, file and place in it.
    type Found = (u8, f32, bool, &'static [u8], u32);
    let mut fonts: Vec<Found> = vec![];
    for bytes in files {
        let Ok(file) = FileRef::new(bytes) else { continue };
        for (index, font) in (0..).zip(file.fonts()) {
            let Ok(font) = font else { continue };
            let name = |id| font.localized_strings(id).english_or_first().map(|s| s.to_string());
            let names = [name(StringId::TYPOGRAPHIC_FAMILY_NAME), name(StringId::FAMILY_NAME)];
            let fits = |f: &dyn Fn(&str) -> bool| names.iter().flatten().any(|n| f(n));
            let rank = match () {
                () if fits(&|n| n == known.family) => 0,
                () if fits(&|n| n.starts_with(known.family)) => 1,
                () => 2,
            };
            if draws(&font, probe) {
                let any = font.axes().iter().any(|a| a.tag() == skrifa::Tag::new(b"wght"));
                fonts.push((rank, font.attributes().weight.value(), any, bytes, index));
            }
        }
    }
    let Some(rank) = fonts.iter().map(|f| f.0).min() else { return vec![] };
    fonts.retain(|f| f.0 == rank);
    let nearest = |to: f32| fonts.iter().min_by(|a, b| (a.1 - to).abs().total_cmp(&(b.1 - to).abs()));
    let face = |(_, _, variable, bytes, index): &Found, bold| Face {
        font: SystemFont { script: known.script, serif: known.serif, bytes, index: *index },
        bold,
        variable: *variable,
    };
    let (Some(regular), Some(heavy)) = (nearest(400.0), nearest(700.0)) else { return vec![] };
    let mut out = vec![face(regular, false)];
    if !regular.2 && heavy.1 > regular.1 + 90.0 {
        out.push(face(heavy, true));
    }
    out
}

/// A file as memory that the system fills when it is looked at, and only where. Kept until the end.
#[allow(unsafe_code)] // A file that another program shortens could take the memory away.
fn map(path: &Path) -> Option<&'static [u8]> {
    type Maps = HashMap<PathBuf, Option<&'static [u8]>>;
    static MAPPED: LazyLock<Mutex<Maps>> = LazyLock::new(Default::default);
    let mut mapped = MAPPED.lock().unwrap_or_else(PoisonError::into_inner);
    *mapped.entry(path.into()).or_insert_with(|| {
        let file = File::open(path).ok()?;
        // SAFETY: the fonts of a system are replaced as whole files, never changed in place.
        let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
        Some(&**Box::leak(Box::new(map)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CJK: &[u8] = include_bytes!("../../../assets/test-fonts/cjk.otf");

    #[test]
    fn a_font_of_the_computer() {
        for script in FOREIGN {
            fix(CJK);
            let fonts = system(script);
            assert_eq!(fonts.len(), 1);
            assert!(fonts[0].script == script && !fonts[0].serif && fonts[0].bytes.as_ptr() == CJK.as_ptr());
            assert!(!missing(script));
            fix(&[]);
            assert!(missing(script) && system(script).is_empty());
        }
        for own in [Script::Latin, Script::Arabic, Script::Devanagari] {
            assert!(!missing(own) && system(own).is_empty());
        }
    }

    #[test]
    fn a_character_without_a_font_is_a_box() {
        fix(&[]);
        let ctx = Context::default();
        for _ in 0..2 {
            let mut out = ctx.run_ui(Default::default(), |ui| {
                install(ui.ctx(), &[Language::Japanese]);
                let r = ui.label("灯𒀀한");
                assert!(r.rect.width() > 20.0, "{:?}", r.rect);
            });
            out.textures_delta.clear();
        }
    }

    /// Font files as they are found: some are something else than their name says.
    #[test]
    fn picking_a_family() {
        let known = |script, family| Known { script, serif: false, files: &[], family };
        let family = FontRef::new(CJK).unwrap().localized_strings(StringId::FAMILY_NAME);
        let family: &'static str = family.english_or_first().unwrap().to_string().leak();
        for (script, family) in
            [(Script::Japanese, family), (Script::Hangul, "Another"), (Script::Chinese, family)]
        {
            let files = [&b"no font"[..], &[], &CJK[..200], CJK, BUNDLED[0].1].into_iter();
            let faces = pick(&known(script, family), files);
            assert_eq!(faces.len(), 1, "{script:?}");
            assert_eq!(faces[0].font.bytes.as_ptr(), CJK.as_ptr());
        }
        assert!(pick(&known(Script::Japanese, "Inter"), [BUNDLED[0].1].into_iter()).is_empty());
    }

    #[test]
    fn looking_for_files() {
        let dir = std::env::temp_dir().join(format!("storyloom-fonts-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("cjk")).unwrap();
        // macOS writes ギ as two characters.
        let names = [
            "cjk/NotoSansCJK-Regular.ttc",
            "ヒラキ\u{3099}ノ角コ\u{3099}シック W3.ttc",
            "Arial.ttf",
            "notes.txt",
        ];
        names.iter().for_each(|n| std::fs::write(dir.join(n), CJK).unwrap());
        let mut found = vec![];
        list(&dir, 4, &mut found);
        list(&dir.join("missing"), 4, &mut found);
        let japanese = find(Script::Japanese, &found);
        std::fs::remove_dir_all(&dir).unwrap();
        let mut names: Vec<_> = found.iter().map(|f| f.0.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["notosanscjk-regular.ttc", "ヒラギノ角ゴシック w3.ttc"]);
        assert_eq!(japanese.len(), 1);
        assert_eq!(japanese[0].font.bytes, CJK);
    }

    #[test]
    fn a_latin_book_needs_no_other_font() {
        fix(CJK);
        let families = |first: &[Script]| {
            let d = Finder { first: first.to_vec(), fixed: FIXED.get() }.definitions();
            for (family, fonts) in &d.families {
                assert!(fonts.iter().all(|f| d.font_data.contains_key(f)), "{family:?}");
            }
            d.font_data.len()
        };
        assert_eq!(families(&[]), BUNDLED.len() + 1);
        assert_eq!(families(&[Script::Japanese]), BUNDLED.len() + 2);
    }
}
