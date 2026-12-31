//! Every script on the page: where its letters, lines and marks are, and pictures of it.

use super::*;
use crate::{editor::line::Laid, fonts, prefs::EditorPrefs};
use unicode_segmentation::UnicodeSegmentation;

const CJK: &[u8] = include_bytes!("../../../../../assets/test-fonts/cjk.otf");

/// A page of a book in each script.
fn page(language: Language) -> Vec<Para> {
    use ParaKind::*;
    let p = |kind, s: &str| marked(kind, s);
    match language {
        Language::Arabic => vec![
            p(Heading(1), "طريق الملح"),
            p(
                Body,
                "كان المفتاح أثقل مما يبدو، ولم يكن يناسب شيئًا. جرّبته إيلا في الباب الأمامي وباب القبو وباب الموقد الحديدي الصغير. ثم جلست على أدنى درجات المنارة وضحكت، لأن هذا كان *بالضبط* ما كان والدها سيتركه لها: إجابة ملفوفة بعناية، من دون السؤال.",
            ),
            p(Body, "«لم يكن بخير في النهاية»، قالت سونا من النافذة."),
            p(
                Body,
                "«لم يكن بخير قط. كان **دقيقًا**». قلّبت المفتاح مرةً ومرتين (في عام 1987) فوجدت =الحروف الصغيرة= على ساقه: Kızılada, iii. كانت #الكلمة الوحيدة# التي _وضع تحتها خطًا_ في خرائط ~الحروف~ كلها، والرقم 25 أيضًا.",
            ),
            p(SceneBreak, ""),
            p(Quote, "من رسم هذا لم ينظر إلى البحر، بل أصغى إليه وكتب ما قاله له."),
            p(Heading(2), "ما كان في الصندوق"),
            p(Numbered, "خريطة لميناء Kızılada طُويت مرات كثيرة حتى كادت الجزيرة تختفي في الثنية بين مربعين"),
            p(Numbered, "أحد عشر عود ثقاب"),
            p(Bullet, "ولا شيء غير ذلك"),
            p(Body, "Suna لم تقل شيئًا."),
            noted(p(Body, "كان ذلك في آب")),
        ],
        Language::Hindi => vec![
            p(Heading(1), "नमक की राह"),
            p(
                Body,
                "चाबी जितनी दिखती थी उससे भारी थी, और वह किसी ताले में नहीं लगी। एला ने उसे सामने के दरवाज़े, तहख़ाने के दरवाज़े और चूल्हे के छोटे लोहे के दरवाज़े में लगाकर देखा। फिर वह प्रकाशस्तंभ की सबसे निचली सीढ़ी पर बैठ गई और हँसी, क्योंकि यह *बिल्कुल* वैसा ही था जैसा उसके पिता छोड़ जाते।",
            ),
            p(Body, "“वे अंत में ठीक नहीं थे,” सुना ने खिड़की से कहा।"),
            p(
                Body,
                "“वे कभी ठीक नहीं थे। वे **सटीक** थे।” उसे =छोटे अक्षर= मिले: Kızılada, iii. यह #एकमात्र शब्द# था जिसे उन्होंने _रेखांकित_ किया था, ~१२३~ 1987 में।",
            ),
            p(Quote, "जिसने यह बनाया उसने समुद्र को नहीं देखा। उसने उसे सुना।"),
            p(Numbered, "ग्यारह माचिस की तीलियाँ"),
            p(Bullet, "और कुछ नहीं"),
        ],
        Language::Japanese => vec![
            p(Heading(1), "灯台"),
            p(
                Body,
                "　彼女は小さな島の灯台に行った。海は青く、空は高い。「この鍵は、どこの扉の？」と、父の声が聞こえた。",
            ),
            p(
                Body,
                "あの本は机の上にあった。ページをめくると、**赤い**ペンで『海の道』と書いてある。「コーヒー、飲む？」とエラは言った。彼女は*笑わない*で、窓の外を見ていた。",
            ),
            p(
                Body,
                "「…」Elaは二十五の=短い言葉=を見た。#だれも#いない_部屋_の中で、~猫~が一匹、泣いている――1987年の春、金曜日。",
            ),
            p(Quote, "海を見ない人が、海の音を聞いた。"),
            p(Numbered, "小さな本"),
            p(Bullet, "そして月"),
        ],
        Language::Chinese => vec![
            p(Heading(1), "灯塔"),
            p(
                Body,
                "钥匙低，她什么都没说。她去了那个小岛的灯塔，听海风，看船影。“这钥匙是谁的？”他的声音从窗口出来，“你看，今天的海是绿的！”",
            ),
            p(
                Body,
                "桌上有一本书，**红色**的书！她去出门的时候，风和雨都来了……“心里想什么，手就写什么，”*父*说，“这里的文字，读三次——五次。”",
            ),
            p(
                Body,
                "Ela看见=三个字=，在1987年的春天，#夜晚#和_白天_里，~大~海都没有听见我的名字：名、字、友、人；高、低、里、外；前、后、左、右。",
            ),
            p(Quote, "看海的人，听海的声音。"),
            p(Numbered, "一本书"),
            p(Bullet, "没有门"),
        ],
        Language::Korean => vec![
            p(Heading(1), "등대"),
            p(
                Body,
                "그녀는 작은 섬의 등대에 갔다. 바다는 푸르고, 하늘은 노래하고 있었다. “이 문은 누구의 문이지?” 아버지의 목소리가 저 창문에서 나왔다. 그리고 다시 바람과 비가 왔다.",
            ),
            p(
                Body,
                "책은 그의 **작은** 방에 있었다. “커피 마시지?” Ela는 *다시* 말하지 않고 1987년의 =바다를= 생각했다. #아무도# 없는 _집에_ 고양이가 ~하나~ 있었다.",
            ),
            p(Quote, "바다를 보지 않은 사람이 바다의 노래를 들었다."),
            p(Numbered, "작은 책"),
            p(Bullet, "그리고 달"),
        ],
        Language::Russian => vec![
            p(Heading(1), "Соляной путь"),
            p(
                Body,
                "Ключ был тяжелее, чем казался, и ни к чему не подходил. Эла попробовала его в парадной двери, в двери погреба и в маленькой железной дверце печи. Потом она села на нижнюю ступеньку маяка и засмеялась, потому что *именно* это и оставил бы ей отец.",
            ),
            p(Body, "— Под конец он был нездоров, — сказала Суна от окна."),
            p(
                Body,
                "— Он всегда был **точен**. — Она нашла =крошечные буквы=: ^Кызылада, iii^. Это было #единственное слово#, которое он _подчеркнул_ в ~письмах~ картах.",
            ),
            p(Quote, "Кто это рисовал, тот не смотрел на море. Он его слушал."),
            p(Numbered, "одиннадцать спичек"),
            p(Bullet, "и больше ничего"),
        ],
        Language::Greek => vec![
            p(Heading(1), "Ο δρόμος του αλατιού"),
            p(
                Body,
                "Το κλειδί ήταν βαρύτερο απ’ ό,τι φαινόταν και δεν ταίριαζε πουθενά. Η Έλα το δοκίμασε στην μπροστινή πόρτα, στην πόρτα του κελαριού και στη μικρή σιδερένια πόρτα της σόμπας. Ύστερα κάθισε στο χαμηλότερο σκαλί του φάρου και γέλασε, γιατί αυτό *ακριβώς* θα της άφηνε ο πατέρας της.",
            ),
            p(Body, "«Στο τέλος δεν ήταν καλά», είπε η Σούνα από το παράθυρο."),
            p(
                Body,
                "«Ήταν **ακριβής**». Βρήκε τα =μικρά γράμματα=: ^Κιζίλαντα, iii^. Ήταν #η μόνη λέξη# που είχε _υπογραμμίσει_ στους ~χάρτες~ του.",
            ),
            p(Quote, "Όποιος το ζωγράφισε δεν κοίταξε τη θάλασσα. Την άκουσε."),
            p(Numbered, "έντεκα σπίρτα"),
            p(Bullet, "και τίποτε άλλο"),
        ],
        _ => vec![
            p(Heading(1), "Con đường muối"),
            p(
                Body,
                "Chiếc chìa khóa nặng hơn vẻ ngoài của nó, và nó không vừa với ổ nào. Ela thử nó ở cửa trước, cửa hầm và cánh cửa sắt nhỏ của lò sưởi. Rồi cô ngồi xuống bậc thấp nhất của ngọn hải đăng và cười, vì đó *chính là* thứ cha cô sẽ để lại: một câu trả lời được gói cẩn thận, không có câu hỏi.",
            ),
            p(Body, "“Cuối cùng ông ấy không được khỏe,” Suna nói từ cửa sổ."),
            p(
                Body,
                "“Ông ấy **chính xác**.” Cô thấy =những chữ nhỏ=: ^Kızılada, iii^. Đó là #từ duy nhất# ông từng _gạch dưới_ trong những ~lá thư~ tấm bản đồ.",
            ),
            p(Quote, "Người vẽ bức này không nhìn biển. Người ấy lắng nghe nó."),
            p(Numbered, "mười một que diêm"),
            p(Bullet, "và không còn gì khác"),
        ],
    }
}

fn noted(mut para: Para) -> Para {
    para.push_note(Arc::new("Note.".into()), Format::default());
    para.push(".", Format::default());
    para
}

const PAGES: [Language; 8] = [
    Language::Arabic,
    Language::Hindi,
    Language::Japanese,
    Language::Chinese,
    Language::Korean,
    Language::Russian,
    Language::Greek,
    Language::Vietnamese,
];

fn book_page(language: Language, theme: ThemeKind) -> Desk {
    let mut d = desk(vec![("", page(language).into())]);
    d.session.book.language = language;
    d.session.speller = loom_spell::Speller::new(language);
    d.session.book.comments.insert(CommentId(900), loom_core::Comment::default());
    d.prefs.theme = theme;
    d.prefs.editor.justify = true;
    d
}

/// `cargo test -p storyloom --lib pictures_of_scripts -- --ignored` writes
/// target/shots/editor-ar-light.png and so on, with the Chinese, Japanese and Korean fonts of this
/// computer. ONLY=ar,hi writes only those.
#[test]
#[ignore = "writes pictures instead of checking anything"]
fn pictures_of_scripts() {
    let only = std::env::var("ONLY").unwrap_or_default();
    std::thread::scope(|s| {
        for language in PAGES.into_iter().filter(|l| only.is_empty() || only.contains(l.code())) {
            s.spawn(move || {
                for (theme, name) in [
                    (ThemeKind::Light, "light"),
                    (ThemeKind::Dark, "dark"),
                    (ThemeKind::Parchment, "parchment"),
                ] {
                    let mut d = book_page(language, theme);
                    d.prefs.editor.serif = theme != ThemeKind::Dark;
                    let (first, second) = (page(language)[2].text.len(), page(language)[1].text.len());
                    let near = |byte: usize, para: usize| {
                        let text = &page(language)[para].text;
                        Pos::new(para, (byte..).find(|b| text.is_char_boundary(*b)).unwrap())
                    };
                    show(&format!("{}-{name}", language.code()), d, vec2(860.0, 820.0), 0.0, |h| {
                        let text = h.state().texts[0];
                        let e = &mut h.state_mut().editor;
                        e.select(text, near(second * 3 / 4, 1)..near(first / 2, 2));
                        e.reveal = None;
                    });
                }
            });
        }
    });
}

/// Sets paragraphs in a column of 400 points with the fonts of the app.
fn set(language: Language, prefs: EditorPrefs, f: impl Fn(&dyn Fn(&Para) -> Laid, &Ui)) {
    fonts::fix(CJK);
    let ui = move |ui: &mut Ui, frames: &mut u32| {
        *frames += 1;
        if *frames == 1 {
            fonts::install(ui.ctx(), &[language]);
            return ui.ctx().request_repaint();
        }
        let look = Look::new(Layout::Page, &prefs, Theme::of(ThemeKind::Light), language, 400.0, 1.0);
        f(&|para| layout::lay(ui.ctx(), &look, &Arc::new(para.clone()), true, 1, None, None), ui);
    };
    Harness::builder().allow_missing_glyphs().build_ui_state(ui, 0).run_steps(3);
}
fn ragged() -> EditorPrefs {
    EditorPrefs { justify: false, ..EditorPrefs::default() }
}
fn justified() -> EditorPrefs {
    EditorPrefs { justify: true, ..EditorPrefs::default() }
}
fn body(s: &str) -> Para {
    Para::of(ParaKind::Body, s)
}
/// The words of each line as they are in the text.
fn lines(laid: &Laid) -> Vec<&str> {
    let starts: Vec<usize> = laid.lines.iter().map(|l| l.start()).chain([laid.para.text.len()]).collect();
    starts.windows(2).map(|w| laid.para.text[w[0]..w[1]].trim_end()).collect()
}

#[test]
fn every_letter_of_every_script_has_its_place() {
    for language in PAGES {
        for prefs in [ragged(), justified()] {
            set(language, prefs, |lay, _| {
                for para in page(language).iter().filter(|p| !p.is_block()) {
                    let laid = lay(para);
                    let graphemes: Vec<usize> = para.text.grapheme_indices(true).map(|g| g.0).collect();
                    let stops = laid.lines.iter().flat_map(|l| &l.stops[..l.stops.len() - 1]);
                    assert_eq!(stops.clone().map(|s| s.0).collect::<Vec<_>>(), graphemes, "{}", para.text);
                    for (n, line) in laid.lines.iter().enumerate() {
                        assert!(line.stops.iter().all(|s| (-0.01..400.01).contains(&s.1)), "{}", para.text);
                        // Side by side, without holes.
                        for pair in line.cells.windows(2) {
                            assert!((pair[0].right - pair[1].left).abs() < 0.01);
                        }
                        // The cursor does not go behind the space at the end of a line.
                        let ends = line.stops[line.stops.len() - 1].0;
                        let seen = line.cells.iter().filter(|c| c.right - c.left > 0.5 && c.bytes.end < ends);
                        // A click on the left half of a letter goes to its left side.
                        for c in seen.filter(|c| c.left >= 0.0 && c.right <= 400.0) {
                            let (byte, before) = laid.hit(n, c.left + (c.right - c.left) * 0.2);
                            let (at, x) = laid.caret(byte, before);
                            assert!(
                                (x - c.left).abs() < 0.1,
                                "{x} {}..{} {:?} {byte} {before} in {}",
                                c.left,
                                c.right,
                                c.bytes,
                                para.text
                            );
                            assert_eq!(at, n);
                        }
                    }
                }
            });
        }
    }
}

#[test]
fn care_changes_nothing_for_latin_letters() {
    // A footnote makes a paragraph take the longer way.
    let words = "Kızılada’nın “eski” feneri—AVA To: ﬁkir, Tuz Yolu. Every eleventh wave was the big one.";
    let mut noted = body(words);
    noted.push_note(Arc::new("Ağustos.".into()), Format::default());
    for prefs in [ragged(), justified()] {
        set(Language::Turkish, prefs, |lay, _| {
            let (simple, noted) = (lay(&body(words)), lay(&noted));
            assert!(simple.lines[0].cells.is_empty() && !noted.lines[0].cells.is_empty());
            for (a, b) in simple.lines[0].stops.iter().zip(&noted.lines[0].stops) {
                assert!(a.0 == b.0 && (a.1 - b.1).abs() < 1.1, "{a:?} {b:?}");
            }
            assert_eq!(lines(&simple)[0], lines(&noted)[0]);
            // Its sign is seen and can be selected.
            let end = noted.para.text.len();
            let (_, a, b) = noted.spans(words.len()..end).next().unwrap();
            assert!(b - a > 3.0 && b - a < 12.0, "{a} {b}");
        });
    }
}

#[test]
fn arabic_goes_from_right_to_left() {
    set(Language::Arabic, ragged(), |lay, _| {
        let text = "قالت Ela 25 مرة (نعم).";
        let laid = lay(&body(text));
        let x = |s: &str| {
            let at = text.find(s).unwrap();
            let (_, a, b) = laid.spans(at..at + s.len()).next().unwrap();
            (a, b)
        };
        assert!(laid.rtl);
        assert!((x("قالت").1 - 400.0).abs() < 0.01);
        // The name and the number stand as in English.
        assert!(x("قالت").0 > x("25").1 && x("Ela").1 < x("25").0, "{:?} {:?}", x("Ela"), x("25"));
        assert!(x("مرة").1 < x("Ela").0 && x("(").0 > x("نعم").1 - 0.01 && x(")").1 < x("نعم").0 + 0.01);
        assert!(x(".").1 <= x(")").0 + 0.01);
        assert!(laid.caret(0, false).1 > 399.9);
        assert_eq!(laid.caret(text.len(), false).1, x(".").0);
        // The same in a book in English, except for a paragraph without any letters.
        assert!(lay(&body("1987")).rtl && !lay(&body("Ela نعم")).rtl);
        let (rest, first) = (lay(&body("Ela نعم لا")), "Ela ".len());
        let spans: Vec<_> = rest.spans(0..first + "نعم".len()).map(|s| (s.1, s.2)).collect();
        assert_eq!(spans.len(), 2, "a selection over both directions is in two pieces: {spans:?}");
    });
}

#[test]
fn arrows_visit_every_place_once() {
    set(Language::Arabic, ragged(), |lay, _| {
        for text in ["قالت Ela 25 مرة (نعم).", "Ela قالت 25 نعم end", "كتبَ شيئًا لا أكثر", "Kızılada"]
        {
            let mut para = body(text);
            para.push_note(Arc::new("x".into()), Format::default());
            let laid = lay(&para);
            for left in [true, false] {
                // From the far side of the line to the other one.
                let mut spot = laid.hit(0, if left { 1000.0 } else { -1000.0 });
                let mut x = laid.caret(spot.0, spot.1).1;
                let mut seen = vec![spot.0];
                while let Some(next) = laid.step(spot, left) {
                    let to = laid.caret(next.0, next.1).1;
                    assert!(if left { to < x - 0.5 } else { to > x + 0.5 }, "{text}: {spot:?} {next:?}");
                    (spot, x) = (next, to);
                    seen.push(spot.0);
                }
                seen.sort_unstable();
                seen.dedup();
                let places = para.text.graphemes(true).count();
                assert!(seen.len() + 2 >= places, "{text}: {} of {places}", seen.len());
            }
        }
    });
}

#[test]
fn lines_break_in_reading_order() {
    set(Language::Arabic, justified(), |lay, _| {
        let laid = lay(&page(Language::Arabic)[1]);
        assert!(laid.lines.len() > 3 && lines(&laid)[0].starts_with("كان المفتاح"));
        for (n, line) in laid.lines.iter().enumerate() {
            let (left, right) = laid
                .words(line.start()..laid.para.text.len())
                .filter(|(l, ..)| l.y == line.y)
                .fold((f32::MAX, f32::MIN), |(l, r), (_, a, b)| (l.min(a), r.max(b)));
            assert!((right - 400.0).abs() < 0.1, "line {n} begins at the right: {right}");
            assert!((left < 0.1) == (n + 1 < laid.lines.len()), "line {n} is as wide as the others: {left}");
        }
    });
    set(Language::Japanese, justified(), |lay, _| {
        let laid = lay(&body("「海」は、大きい。「空」は、青い。".repeat(6).as_str()));
        for line in &lines(&laid)[1..] {
            assert!(!line.starts_with(['、', '。', '」']), "{line}");
        }
        for line in &lines(&laid) {
            assert!(!line.ends_with('「'), "{line}");
        }
        let ends = laid.lines.iter().map(|l| l.stops[l.stops.len() - 1].1);
        assert!(ends.take(laid.lines.len() - 1).all(|x| (x - 400.0).abs() < 0.6));
    });
    set(Language::Korean, ragged(), |lay, _| {
        let text = page(Language::Korean)[1].text.clone();
        let laid = lay(&body(&text));
        assert_eq!(lines(&laid).join(" "), text);
    });
}

#[test]
fn arabic_letters_join_across_a_change_of_style() {
    set(Language::Arabic, ragged(), |lay, _| {
        let width = |para: &Para| lay(para).spans(0..para.text.len()).map(|s| s.2 - s.1).sum::<f32>();
        let mut torn = body("ببب");
        torn.marks = marked(ParaKind::Body, "ب~ب~ب").marks;
        let alone = width(&body("ب")) * 3.0;
        assert!((width(&torn) - width(&body("ببب"))).abs() < 0.5, "they are joined");
        assert!(width(&torn) < alone * 0.8, "{} {alone}", width(&torn));
    });
}

#[test]
fn hindi_moves_by_syllables() {
    set(Language::Hindi, ragged(), |lay, _| {
        let laid = lay(&body("चूल्हे के क्षण"));
        let bytes: Vec<usize> = laid.lines[0].stops.iter().map(|s| s.0).collect();
        assert_eq!(bytes[..3], [0, "चू".len(), "चूल्हे".len()]);
        assert!(laid.lines[0].stops.windows(2).all(|w| w[1].1 > w[0].1));
    });
}

/// A long paragraph is shaped in runs, and only the changed one again: that must not be seen.
#[test]
fn a_change_in_a_long_paragraph_moves_nothing_else() {
    let hindi = "चाबी जितनी दिखती थी उससे भारी थी, और वह किसी ताले में नहीं लगी। क्योंकि यह वैसा ही था। ";
    let arabic = "كان المفتاح أثقل مما يبدو، ولم يكن يناسب «شيئًا». جرّبته Ela في الباب عام 1987 ثم ضحكت. ";
    fonts::fix(CJK);
    let ui = move |ui: &mut Ui, frames: &mut u32| {
        *frames += 1;
        if *frames == 1 {
            fonts::install(ui.ctx(), &[Language::Hindi, Language::Arabic]);
            return ui.ctx().request_repaint();
        }
        for (language, text, word) in
            [(Language::Hindi, hindi, "क्षण "), (Language::Arabic, arabic, "المنارة ")]
        {
            let look =
                Look::new(Layout::Page, &justified(), Theme::of(ThemeKind::Light), language, 400.0, 1.0);
            let lay = |para: &Para, before: &[_]| {
                layout::lay_again(ui.ctx(), &look, &Arc::new(para.clone()), (true, 1), None, None, before)
            };
            let text = text.repeat(12);
            let old = lay(&body(&text), &[]);
            let middle = text[..text.len() / 2].rfind(' ').unwrap() + 1;
            let new = body(&format!("{}{word}{}", &text[..middle], &text[middle..]));
            let (again, fresh) = (lay(&new, &old.runs), lay(&new, &[]));
            let kept = again.runs.iter().filter(|r| old.runs.iter().any(|o| Arc::ptr_eq(o, r))).count();
            assert!(kept > 5 && kept + 3 > old.runs.len(), "{kept} of {}", old.runs.len());
            assert!(!fresh.runs.iter().any(|r| old.runs.iter().any(|o| Arc::ptr_eq(o, r))));
            assert_eq!(lines(&again), lines(&fresh));
            let stops = |l: &Laid| l.lines.iter().flat_map(|l| l.stops.clone()).collect::<Vec<_>>();
            assert_eq!(stops(&again), stops(&fresh));
            let mesh = |l: &Laid| l.galley.as_ref().unwrap().rows[0].visuals.mesh.clone();
            assert!(mesh(&again) == mesh(&fresh));

            // Every letter stands inside of its line.
            let (mesh, bottom) = (mesh(&again), again.height + 1.0);
            assert!(mesh.vertices.iter().all(|v| (-6.0..406.0).contains(&v.pos.x) && v.pos.y < bottom));
            assert!(mesh.indices.iter().all(|i| (*i as usize) < mesh.vertices.len()));
        }
    };
    Harness::builder().allow_missing_glyphs().build_ui_state(ui, 0).run_steps(3);
}
