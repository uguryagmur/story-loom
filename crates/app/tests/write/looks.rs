//! The writing screen in the languages of the menus: that everything has room, and pictures.
//!
//! `MENUS=de,ar SHOTS=find,note cargo test -p storyloom --test write looks -- --ignored` writes
//! target/shots/looks/<name>-<code>.png; without MENUS and SHOTS it takes all of them.

use super::*;
use eframe::egui::Shape;
use loom_core::*;
use std::{path::Path, sync::Arc};
use storyloom::{clock, fonts, i18n, i18n::tr};

/// A title and two paragraphs in the languages that ask most of the letters and the lines.
fn words(l: Language) -> [&'static str; 3] {
    match l.code() {
        "de" => [
            "Die Leuchtturmwärterin",
            "Der Schlüssel war schwerer, als er aussah, und er passte nirgends.",
            "„Es ging ihm am Ende nicht gut“, sagte Suna vom Fenster her. „Und niemand hat es gemerkt.“",
        ],
        "fi" => [
            "Majakanvartijan tytär",
            "Avain oli painavampi kuin miltä se näytti, eikä se sopinut mihinkään.",
            "”Hän ei voinut lopussa hyvin”, sanoi Suna ikkunan luota. ”Eikä kukaan huomannut sitä.”",
        ],
        "ru" => [
            "Дочь смотрителя маяка",
            "Ключ был тяжелее, чем казался, и ни к чему не подходил.",
            "— Под конец ему было нехорошо, — сказала Суна от окна. — И никто этого не заметил.",
        ],
        "tr" => [
            "Işığın söndüğü gece",
            "Anahtar göründüğünden ağırdı ve hiçbir kapıya uymuyordu.",
            "“Son günlerinde iyi değildi,” dedi Suna pencerenin önünden. “Kimse de fark etmedi.”",
        ],
        "ar" => [
            "ابنة حارس المنارة",
            "كان المفتاح أثقل مما يبدو، ولم يكن يناسب أي باب.",
            "قالت سونا من عند النافذة: «لم يكن بخير في النهاية، ولم يلاحظ أحد ذلك».",
        ],
        "hi" => [
            "प्रकाशस्तंभ की बेटी",
            "चाबी जितनी दिखती थी उससे भारी थी, और वह किसी ताले में नहीं लगी।",
            "“अंत में उनकी तबीयत ठीक नहीं थी,” सुना ने खिड़की के पास से कहा। “और किसी ने ध्यान नहीं दिया।”",
        ],
        "ja" => ["灯台の夜", "海は青く、空は高い。", "「この本は、どこの？」と、父の声が聞こえた。"],
        "ko" => ["등대의 밤", "그녀는 등대의 열쇠, 바다의 열쇠.", "바다는 하나도 없었다."],
        "zh" => ["灯塔", "他说：“灯塔，钥匙。”", "“她看海，他看书。”"],
        "vi" => [
            "Con gái người gác hải đăng",
            "Chiếc chìa khóa nặng hơn vẻ ngoài của nó, và chẳng vừa ổ khóa nào.",
            "“Những ngày cuối ông không được khỏe,” Suna nói từ phía cửa sổ. “Và chẳng ai để ý.”",
        ],
        _ => [
            "The night the light went out",
            "The key was heavier than it looked, and it fitted nothing.",
            "“He was not well at the end,” said Suna from the window. “And nobody noticed.”",
        ],
    }
}

/// A book in this language with a footnote, a table, a goal, and what an editor left.
fn novel(l: Language) -> Book {
    let [title, one, two] = words(l);
    let mut b = sample::book();
    (b.language, b.goals.daily_words) = (l, Some(1500));
    let first = b.first();
    *b.title_mut(first) = title.into();
    let scenes = b.scenes();
    let id = scenes[0];
    let mut noted = Para::plain(one);
    noted.push_note(Arc::new(two.into()), Format::default());
    noted.push(&format!(" {two} {two}"), Format::default());
    let table = Table {
        rows: vec![vec![title.into(), "1987".into()], vec![one.into(), "12".into()]],
        header: true,
        widths: vec![],
    };
    let n = b.node_mut(id);
    n.title = title.into();
    (n.synopsis, n.before, n.word_goal) = (two.into(), one.into(), Some(2000));
    let play = |kind, s: &str| Para::of(ParaKind::Screen(kind), s);
    n.text = vec![
        noted,
        Para::plain(format!("{two} {one} {two}")),
        Para::table(table, title),
        play(Screen::Character, "Suna"),
        play(Screen::Dialogue, one),
        Para::plain(two),
    ]
    .into();
    for (para, range, text, from) in [
        (4, 0..one.len(), "", Some(Edit::Replaced(title.into()))),
        (1, 0..two.len(), two, Some(Edit::Inserted)),
        (5, 0..two.len(), one, None),
    ] {
        let id = b.new_id();
        let from = Some(Remark { author: "Deniz Aksoy".into(), change: from });
        let created = "2027-01-31T18:20".into();
        b.comments.insert(id, Comment { text: text.into(), created, from, ..Comment::default() });
        let text = b.text_mut(TextRef::Scene(scenes[0])).unwrap();
        text.format(Pos::new(para, range.start)..Pos::new(para, range.end), |f| f.comment = Some(id));
    }
    b
}

fn window(book: Book, l: Language, size: Vec2, theme: ThemeKind, picture: bool) -> Ui {
    clock::fix("2027-02-01T10:00");
    fonts::fix(include_bytes!("../../../../assets/test-fonts/cjk.otf"));
    i18n::set(l);
    let prefs = Prefs { theme, interface: Some(l), ..Prefs::default() };
    let mut first = Some((Session::new(book, None, None), prefs));
    let mut b = Harness::builder().with_size(size).with_pixels_per_point(1.5).with_step_dt(1.0 / 60.0);
    if picture {
        b = b.wgpu();
    }
    let mut h = b.build_ui_state(
        move |ui, app: &mut Option<App>| {
            if let Some((session, prefs)) = first.take() {
                *app = Some(App::new(ui.ctx(), prefs, Some(session)));
            }
            app.as_mut().unwrap().ui(ui);
        },
        None,
    );
    h.run_steps(8);
    h
}
/// Clicks the first thing with this name.
fn tap(h: &mut Ui, label: &str) {
    let found = h.query_all_by_label(label).next().map(|n| n.rect().center());
    let Some(at) = found else { return eprintln!("nothing is called {label}") };
    mouse(h, at, true);
    mouse(h, at, false);
    h.run_steps(14);
}
fn right_click(h: &mut Ui, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    for pressed in [true, false] {
        let (button, modifiers) = (PointerButton::Secondary, Modifiers::NONE);
        h.event(Event::PointerButton { pos, button, pressed, modifiers });
    }
    h.run_steps(12);
}
fn place(h: &mut Ui, at: TextRef, range: std::ops::Range<Pos>) {
    h.state_mut().as_mut().unwrap().views.write.editor.select(at, range);
    h.run_steps(10);
}
fn first_row(h: &Ui, nth: usize) -> Pos2 {
    h.query_all_by_role(Role::TreeItem).nth(nth).unwrap().rect().center()
}
fn versions(h: &mut Ui) {
    let at = first_row(h, 1);
    right_click(h, at);
    tap(h, tr("Take snapshot…"));
}

const WIDE: Vec2 = vec2(1280.0, 800.0);
const SMALL: Vec2 = vec2(820.0, 560.0);
/// For a language: what is open, in which window, and how one gets there.
type Shot = (&'static str, Vec2, fn(Language) -> Book, fn(&mut Ui));

const SHOTS: [Shot; 34] = [
    ("scene", WIDE, novel, |_| {}),
    ("zoom-70", WIDE, novel, |h| zoom::set(h, 0.7)),
    ("zoom-180", WIDE, novel, |h| zoom::set(h, 1.8)),
    ("zoom-small", SMALL, novel, |h| zoom::set(h, 1.8)),
    ("zoom-focus", SMALL, novel, |h| {
        tap(h, tr("Focus mode"));
        zoom::wheel(h, pos2(400.0, 300.0), 60.0);
    }),
    ("scene-small", SMALL, novel, |_| {}),
    ("all-groups", vec2(1280.0, 1240.0), novel, |h| {
        tap(h, tr("What changes"));
        tap(h, tr("Goal and export"));
    }),
    ("notes", WIDE, novel, |h| tap(h, tr("Notes##what she notes about a scene"))),
    ("comments", WIDE, novel, |h| tap(h, tr("Comments##on words of the text"))),
    ("comments-menu", WIDE, novel, |h| {
        tap(h, tr("Comments##on words of the text"));
        tap(h, tr("Keep all changes"));
    }),
    ("more", SMALL, novel, |h| tap(h, tr("More formatting"))),
    ("styles", SMALL, novel, |h| {
        let id = selected(h);
        place(h, TextRef::Scene(id), Pos::new(4, 0)..Pos::new(4, 0));
        let named = h.query_all_by_label(tr("Paragraph style")).next().is_some();
        if named {
            tap(h, tr("Paragraph style"));
        }
    }),
    ("note", WIDE, novel, |h| {
        let id = selected(h);
        let at = TextRef::Inner(id, Inner { para: 0, part: Part::Note(0) });
        place(h, at, Pos::new(0, 0)..Pos::new(0, 0));
    }),
    ("table", WIDE, novel, |h| {
        let id = selected(h);
        let at = TextRef::Inner(id, Inner { para: 2, part: Part::Cell(0, 0) });
        place(h, at, Pos::new(0, 0)..Pos::new(0, 0));
        tap(h, tr("Change the table"));
    }),
    ("text-menu", WIDE, novel, |h| {
        let id = selected(h);
        place(h, TextRef::Scene(id), Pos::new(1, 0)..Pos::new(1, 0));
        right_click(h, pos2(640.0, 400.0));
    }),
    ("text-menu-more", WIDE, novel, |h| {
        right_click(h, pos2(640.0, 400.0));
        tap(h, tr("Paragraph"));
    }),
    ("row-menu", WIDE, novel, |h| {
        tap(h, tr("Trash##the place for deleted scenes"));
        let at = first_row(h, 1);
        right_click(h, at);
    }),
    ("trash", SMALL, novel, |h| {
        let scenes = book(h).scenes();
        let s = h.state_mut().as_mut().unwrap().session.as_mut().unwrap();
        s.book.trash_node(scenes[1]);
        s.book.trash_node(scenes[3]);
        s.revision += 1;
        h.run_steps(4);
        tap(h, tr("Trash##the place for deleted scenes"));
        tap(h, tr("Empty trash…"));
    }),
    ("beside-list", WIDE, novel, |h| tap(h, tr("Show something beside it"))),
    ("beside", WIDE, novel, |h| {
        tap(h, tr("Show something beside it"));
        let at = h.query_all_by_role(Role::MenuItem).nth(1).unwrap().rect().center();
        mouse(h, at, true);
        mouse(h, at, false);
        h.run_steps(20);
    }),
    ("focus", SMALL, novel, |h| {
        tap(h, tr("Focus mode"));
        h.event(Event::PointerMoved(pos2(400.0, 4.0)));
        h.run_steps(30);
    }),
    ("find", WIDE, novel, |h| {
        press(h, Modifiers::COMMAND, Key::F);
        write(h, "1");
        h.run_steps(30);
    }),
    ("find-none", SMALL, series, |h| {
        press(h, Modifiers::COMMAND, Key::F);
        write(h, "zzz");
        h.run_steps(30);
    }),
    ("find-start", SMALL, series, |h| press(h, Modifiers::COMMAND, Key::F)),
    ("replace", SMALL, series, |h| {
        press(h, Modifiers::COMMAND, Key::F);
        write(h, "harbour");
        h.run_steps(30);
        tap(h, tr("Replace##verb"));
    }),
    ("replace-ask", SMALL, series, |h| {
        press(h, Modifiers::COMMAND, Key::F);
        write(h, "harbour");
        h.run_steps(30);
        tap(h, tr("Replace##verb"));
        tap(h, tr("All…##replace every match"));
    }),
    ("versions", WIDE, kept, versions),
    ("versions-small", SMALL, kept, versions),
    ("versions-none", SMALL, novel, versions),
    ("versions-delete", SMALL, kept, |h| {
        versions(h);
        tap(h, tr("Delete this version…"));
    }),
    ("unsaved", SMALL, series, |h| {
        let problem = store::StoreError::ChangedOutside;
        h.state_mut().as_mut().unwrap().session.as_mut().unwrap().problem = Some(problem);
        h.run_steps(4);
    }),
    ("title", WIDE, series, |h| {
        let at = h.get_by_label(tr("All books")).rect().center();
        let at = if h.ctx.content_rect().width() / 2.0 > at.x { at.x + 60.0 } else { at.x - 60.0 };
        mouse(h, pos2(at, 27.0), true);
        mouse(h, pos2(at, 27.0), false);
        h.run_steps(14);
    }),
    ("book", vec2(1280.0, 1000.0), series, |h| {
        let id = book(h).first();
        select(h, id);
        h.run_steps(10);
    }),
    ("empty", SMALL, empty, |_| {}),
];

fn empty(l: Language) -> Book {
    let mut b = Book::default();
    b.language = l;
    b
}
fn series(l: Language) -> Book {
    let mut b = sample::series();
    b.language = l;
    let first = b.first();
    (b.node_mut(first).word_goal, b.volume_mut(first).deadline) = (Some(90_000), Some("2027-09-01".into()));
    b
}
fn kept(l: Language) -> Book {
    let mut b = novel(l);
    let scenes = b.scenes();
    snapshots::take(&mut b, "", "2027-01-09T21:14", &scenes);
    let [title, one, two] = words(l);
    snapshots::take(&mut b, title, "2027-01-20T23:58", &scenes);
    b.node_mut(scenes[0]).text = vec![Para::plain(one), Para::plain(format!("{two} {title}"))].into();
    b.node_mut(scenes[1]).title = title.into();
    b.trash_node(scenes[2]);
    b
}

#[test]
#[ignore = "writes pictures instead of checking anything"]
fn looks() {
    let env = |name| std::env::var(name).unwrap_or_default();
    let (only, menus) = (env("SHOTS"), env("MENUS"));
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/shots/looks");
    std::fs::create_dir_all(&dir).unwrap();
    let theme = match env("THEME").as_str() {
        "dark" => ThemeKind::Dark,
        "parchment" => ThemeKind::Parchment,
        _ => ThemeKind::Light,
    };
    let all =
        Language::ALL.into_iter().filter(|l| menus.is_empty() || menus.split(',').any(|m| m == l.code()));
    let all: Vec<_> = all.collect();
    // A few languages at a time.
    for some in all.chunks(5) {
        std::thread::scope(|threads| {
            for l in some {
                let (only, dir) = (&only, &dir);
                threads.spawn(move || {
                    for (name, size, book, act) in SHOTS {
                        if !only.is_empty() && !only.split(',').any(|o| o == name) {
                            continue;
                        }
                        let mut h = window(book(*l), *l, size, theme, true);
                        act(&mut h);
                        h.run_steps(20);
                        h.render().unwrap().save(dir.join(format!("{name}-{}.png", l.code()))).unwrap();
                    }
                });
            }
        });
    }
}

/// Every text on the screen with its place, what can be seen of it, and whether it ends with "…".
fn texts(h: &Ui) -> Vec<(String, Rect, Rect, bool)> {
    fn collect(shape: &Shape, clip: Rect, out: &mut Vec<(String, Rect, Rect, bool)>) {
        match shape {
            Shape::Vec(all) => all.iter().for_each(|s| collect(s, clip, out)),
            Shape::Text(t) if !t.galley.job.text.trim().is_empty() => {
                let place = t.galley.rect.translate(t.pos.to_vec2());
                out.push((t.galley.job.text.clone(), place, clip, t.galley.elided));
            }
            _ => {}
        }
    }
    let mut out = vec![];
    h.output().shapes.iter().for_each(|s| collect(&s.shape, s.clip_rect, &mut out));
    out
}

/// The words of the author may be cut, those of the program may not. Nothing in the bars may touch.
#[test]
fn everything_has_room_in_every_language() {
    let named = |name: &str| SHOTS.into_iter().find(|s| s.0 == name).unwrap();
    let shots = ["all-groups", "scene-small", "comments", "more", "replace", "versions-small", "beside-list"];
    for some in Language::ALL.chunks(5) {
        std::thread::scope(|threads| {
            for l in some {
                threads.spawn(move || {
                    for (name, size, book, act) in shots.into_iter().chain(["unsaved"]).map(named) {
                        let mut h = window(book(*l), *l, size, ThemeKind::Light, false);
                        act(&mut h);
                        h.run_steps(12);
                        let what = format!("{name}, {l:?}");
                        let all = texts(&h);
                        // An example in an empty field ends with "…" anyway.
                        let free = [tr("Day 2, winter…"), "The Salt Road", "harbour", "Meryem opens"];
                        let own = |s: &str| words(*l).into_iter().chain(free).any(|w| s.contains(w));
                        for (text, place, clip, elided) in all.iter().filter(|t| !own(&t.0)) {
                            assert!(!elided, "{what}: {text:?} is cut");
                            let seen = place.intersect(*clip);
                            let whole = !seen.is_positive() || seen.width() > place.width() - 1.5;
                            assert!(whole, "{what}: {text:?} goes over its edge");
                        }
                        // Menus and dialogs lie on top of the bars.
                        if matches!(name, "more" | "versions-small") {
                            continue;
                        }
                        let bar = |r: &Rect| r.bottom() < 84.0 || r.top() > size.y - 28.0;
                        let bars: Vec<_> = all.iter().filter(|t| bar(&t.1)).collect();
                        for (i, a) in bars.iter().enumerate() {
                            for b in &bars[i + 1..] {
                                let both = a.1.intersect(a.2).intersect(b.1.intersect(b.2));
                                let apart = both.width() <= 1.0 || both.height() <= 1.0;
                                assert!(apart, "{what}: {:?} touches {:?}", a.0, b.0);
                            }
                        }
                    }
                });
            }
        });
    }
}

/// In a small window most tools are in a menu, which has to fit into it and to work.
#[test]
fn the_menu_of_more_tools_fits_and_works() {
    let mut h = window(sample::book(), Language::EnglishUs, SMALL, ThemeKind::Light, false);
    let id = selected(&h);
    let tables = |h: &Ui| {
        let text = &book(h).node(id).text;
        text.paras().iter().filter_map(|p| p.table.clone()).collect::<Vec<_>>()
    };
    place(&mut h, TextRef::Scene(id), Pos::new(0, 3)..Pos::new(0, 3));
    tap(&mut h, "More formatting");
    let items = || h.query_all_by_role(Role::MenuItem).map(|n| n.rect());
    assert!(items().count() > 5 && items().all(|r| r.bottom() < SMALL.y));
    click(&mut h, "Table");
    click(&mut h, "Table: 3 × 2");
    assert_eq!(tables(&h).iter().map(|t| (t.columns(), t.rows.len())).collect::<Vec<_>>(), [(3, 2)]);
    // The menu is gone after it.
    assert!(h.query_by_role_and_label(Role::MenuItem, "Strikethrough").is_none());

    // Its other menus, too.
    place(&mut h, TextRef::Scene(id), Pos::new(0, 0)..Pos::new(0, 3));
    tap(&mut h, "More formatting");
    click(&mut h, "Alignment");
    click(&mut h, "Centred");
    assert_eq!(book(&h).node(id).text.paras()[0].align, loom_core::Align::Center);
    assert!(h.query_by_role_and_label(Role::MenuItem, "Strikethrough").is_none());
}
