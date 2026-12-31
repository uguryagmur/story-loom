use image::{ExtendedColorType, ImageEncoder, codecs::jpeg::JpegEncoder, codecs::png::PngEncoder};
use loom_core::*;
use std::{collections::BTreeMap, io::Read};

pub type Files = BTreeMap<String, Vec<u8>>;

pub fn files(zip: &[u8]) -> Files {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    let mut out = Files::new();
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).unwrap();
        let mut bytes = vec![];
        file.read_to_end(&mut bytes).unwrap();
        assert!(out.insert(file.name().unwrap().into_owned(), bytes).is_none(), "two parts with one name");
    }
    out
}

fn pixels(w: u32, h: u32) -> Vec<u8> {
    let shade = |x: u32, y: u32| [(x * 200 / w) as u8 + 30, (y * 160 / h) as u8 + 40, 120];
    (0..h).flat_map(|y| (0..w).flat_map(move |x| shade(x, y))).collect()
}
pub fn png(w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![];
    PngEncoder::new(&mut out).write_image(&pixels(w, h), w, h, ExtendedColorType::Rgb8).unwrap();
    out
}
fn jpeg(w: u32, h: u32) -> Vec<u8> {
    let mut out = vec![];
    JpegEncoder::new(&mut out).write_image(&pixels(w, h), w, h, ExtendedColorType::Rgb8).unwrap();
    out
}

/// A book with every kind of page, paragraph and format.
pub fn rich_book(language: Language) -> Book {
    let tr = language == Language::Turkish;
    let say = |turkish: &'static str, english: &'static str| if tr { turkish } else { english };
    let mut b = Book::new(say("Gece Treni", "The Night Train"), say("Işıl Yılmaz", "Ada Marlowe"), language);
    b.uid = "6f1c2a34-0b1d-4e5f-8a9b-0c1d2e3f4a5b".into();
    let cover = b.add_asset("cover.jpg", "image/jpeg", jpeg(400, 600).into());
    let photo = b.add_asset("station.png", "image/png", png(900, 500).into());
    let (early, done): (CommentId, CommentId) = (b.new_id(), b.new_id());
    let comment = |text: &str, resolved| Comment {
        text: text.into(),
        created: "2027-01-31T18:20".into(),
        resolved,
        ..Comment::default()
    };
    b.comments.insert(early, comment(say("Çok mu erken?", "Too early?"), false));
    b.comments.insert(
        done,
        comment(say("Tarihi kontrol et.\nİkinci satır.", "Check the date.\nSecond line."), true),
    );
    let v = b.first();
    let volume = b.volume_mut(v);
    volume.info = Info {
        subtitle: say("Bir yolculuk romanı", "A novel of one journey").into(),
        series: say("Gece Üçlemesi, Kitap 2", "The Night Trilogy, Book 2").into(),
        publisher: say("Deniz Yayınları", "Harbour Press").into(),
        isbn: "978-0-306-40615-7".into(),
        contact: say(
            "Işıl Yılmaz\nGül Sokak 12\n34000 İstanbul\nisil@ornek.com",
            "Ada Marlowe\n12 Harbour Lane\nPortland, ME 04101\nada@example.com",
        )
        .into(),
        cover: Some(cover),
        ..volume.info.clone()
    };
    volume.matter.copyright = say(
        "© 2027 Işıl Yılmaz\n\nTüm hakları saklıdır.\nISBN 978-0-306-40615-7",
        "© 2027 Ada Marlowe\n\nAll rights reserved.\nISBN 978-0-306-40615-7",
    )
    .into();
    volume.matter.dedication = say("Anneme", "For my mother").into();
    volume.matter.epigraph =
        say("Her yol eve çıkar.\n— Eski bir söz", "Every road leads home.\n— An old saying").into();
    volume.matter.acknowledgements = say("Teşekkürler, herkese.", "Thank you, everyone.").into();
    volume.matter.about_author =
        say("Işıl Yılmaz İstanbul'da yaşıyor.", "Ada Marlowe lives in Portland.").into();

    let long = say(
        "Tren istasyona girdiğinde saat üçü geçiyordu. Işıl pencereye yaslandı, buğulu camın ardında peronun sarı \
         ışıklarını seyretti. Kimse inmedi, kimse binmedi; yalnızca rüzgâr, eski gazeteleri rayların üzerinde \
         sürükleyip durdu. Mektubu cebinden çıkarıp bir kez daha okudu.",
        "It was past three when the train pulled into the station. Ada leaned against the window and watched the \
         yellow lights of the platform through the misted glass. Nobody got off and nobody got on; only the wind \
         dragged old newspapers along the rails. She took the letter from her pocket and read it once more.",
    );
    let first = b.children(b.first())[0];
    let part = b.add_node(b.first(), 0, NodeKind::Part, say("Kış", "Winter")).unwrap();
    b.move_node(first, part, 0).unwrap();
    b.node_mut(first).title = say("Mektup", "The Letter").into();

    let mut styles = Para::default();
    let base = Format::default();
    for (text, style) in [
        (say("Kalın", "Bold"), Style::BOLD),
        (say("eğik", "italic"), Style::ITALIC),
        (say("altı çizili", "underlined"), Style::UNDERLINE),
        (say("üstü çizili", "struck out"), Style::STRIKE),
        (say("küçük büyük harf", "small capitals"), Style::SMALL_CAPS),
        (say("hepsi", "everything"), Style(31)),
    ] {
        styles.push(text, Format { style, ..base });
        styles.push(", ", base);
    }
    for highlight in [Highlight::Yellow, Highlight::Green, Highlight::Blue, Highlight::Pink] {
        styles.push(say("renk ", "colour "), Format { highlight: Some(highlight), ..base });
    }
    styles.push("👩‍🚀 & <3.", base);
    let mut text: Text = vec![
        Para::plain(long),
        Para::plain(long),
        styles,
        Para::of(ParaKind::SceneBreak, ""),
        Para::plain(long),
        Para::of(
            ParaKind::Quote,
            say("Beni bekleme. Sabah olmadan gelirim.", "Do not wait up. I will come before morning."),
        ),
        Para::of(ParaKind::Quote, say("— R.", "— R.")),
        Para::plain(long),
    ]
    .into();
    text.format(Pos::new(0, 0)..Pos::new(0, 4), |f| f.comment = Some(early));
    text.format(Pos::new(4, 20)..Pos::new(5, 10), |f| f.comment = Some(done));
    let scene = b.scenes()[0];
    b.node_mut(scene).text = text;

    let scene = b.add_node(first, 1, NodeKind::Scene, "").unwrap();
    b.node_mut(scene).text = vec![
        Para::of(ParaKind::Heading(1), say("Yolcu listesi", "The passengers")),
        Para::plain(long),
        Para::of(ParaKind::Bullet, say("Işıl", "Ada")),
        Para::of(ParaKind::Bullet, say("Kondüktör", "The conductor")),
        Para::of(ParaKind::Numbered, say("Bir bilet", "One ticket")),
        Para::of(ParaKind::Numbered, say("Bir valiz", "One suitcase")),
        Para::of(ParaKind::Image(photo), say("Eski istasyon, 1943", "The old station, 1943")),
        Para { align: Align::Center, ..Para::plain(say("ÇIKIŞ", "WAY OUT")) },
        Para { align: Align::Right, ..Para::plain(say("İstanbul, 3 Mayıs", "Portland, 3 May")) },
        Para::of(ParaKind::Heading(2), say("Gece", "Night")),
        Para::plain(long),
    ]
    .into();
    let second = b.add_node(part, 1, NodeKind::Chapter, "").unwrap();
    let scene = b.add_node(second, 0, NodeKind::Scene, "").unwrap();
    b.node_mut(scene).text = long.into();
    b.check();
    b
}
