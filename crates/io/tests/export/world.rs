//! A book with footnotes, tables, a screenplay and remarks of an editor in any language.

use super::sample::png;
use loom_core::*;
use std::sync::Arc;

/// A title, a name and the first article of the Universal Declaration of Human Rights.
#[rustfmt::skip]
pub fn native(l: Language) -> [&'static str; 3] {
    match l {
        Language::EnglishUs | Language::EnglishUk => ["The Sea", "Ada Marlowe", "All human beings are born free and equal in dignity and rights. They are endowed with reason and conscience and should act towards one another in a spirit of brotherhood."],
        Language::Turkish => ["Deniz", "Işıl Yılmaz", "Bütün insanlar hür, haysiyet ve haklar bakımından eşit doğarlar. Akıl ve vicdana sahiptirler ve birbirlerine karşı kardeşlik zihniyeti ile hareket etmelidirler."],
        Language::Arabic => ["البحر", "ليلى حداد", "يولد جميع الناس أحرارًا متساوين في الكرامة والحقوق. وقد وهبوا عقلًا وضميرًا وعليهم أن يعامل بعضهم بعضًا بروح الإخاء."],
        Language::Chinese => ["大海", "林海", "人人生而自由，在尊严和权利上一律平等。他们赋有理性和良心，并应以兄弟关系的精神相对待。"],
        Language::Czech => ["Moře", "Jana Dvořáková", "Všichni lidé rodí se svobodní a sobě rovní co do důstojnosti a práv. Jsou nadáni rozumem a svědomím a mají spolu jednat v duchu bratrství."],
        Language::Dutch => ["De zee", "Sanne de Vries", "Alle mensen worden vrij en gelijk in waardigheid en rechten geboren. Zij zijn begiftigd met verstand en geweten, en behoren zich jegens elkander in een geest van broederschap te gedragen."],
        Language::Finnish => ["Meri", "Aino Mäkelä", "Kaikki ihmiset syntyvät vapaina ja tasavertaisina arvoltaan ja oikeuksiltaan. Heille on annettu järki ja omatunto, ja heidän on toimittava toisiaan kohtaan veljeyden hengessä."],
        Language::French => ["La mer", "Hélène Garçon", "Tous les êtres humains naissent libres et égaux en dignité et en droits. Ils sont doués de raison et de conscience et doivent agir les uns envers les autres dans un esprit de fraternité."],
        Language::German => ["Das Meer", "Käthe Groß", "Alle Menschen sind frei und gleich an Würde und Rechten geboren. Sie sind mit Vernunft und Gewissen begabt und sollen einander im Geiste der Brüderlichkeit begegnen."],
        Language::Greek => ["Η θάλασσα", "Ελένη Παππά", "Όλοι οι άνθρωποι γεννιούνται ελεύθεροι και ίσοι στην αξιοπρέπεια και τα δικαιώματα. Είναι προικισμένοι με λογική και συνείδηση, και οφείλουν να συμπεριφέρονται μεταξύ τους με πνεύμα αδελφοσύνης."],
        Language::Hindi => ["समुद्र", "मीरा शर्मा", "सभी मनुष्यों को गौरव और अधिकारों के मामले में जन्मजात स्वतन्त्रता और समानता प्राप्त है। उन्हें बुद्धि और अन्तरात्मा की देन प्राप्त है और परस्पर उन्हें भाईचारे के भाव से बर्ताव करना चाहिए।"],
        Language::Indonesian => ["Laut", "Dewi Lestari", "Semua orang dilahirkan merdeka dan mempunyai martabat dan hak-hak yang sama. Mereka dikaruniai akal dan hati nurani dan hendaknya bergaul satu sama lain dalam semangat persaudaraan."],
        Language::Italian => ["Il mare", "Lucia Città", "Tutti gli esseri umani nascono liberi ed eguali in dignità e diritti. Essi sono dotati di ragione e di coscienza e devono agire gli uni verso gli altri in spirito di fratellanza."],
        Language::Japanese => ["海", "森 花子", "すべての人間は、生まれながらにして自由であり、かつ、尊厳と権利とについて平等である。人間は、理性と良心とを授けられており、互いに同胞の精神をもって行動しなければならない。"],
        Language::Korean => ["바다", "김하늘", "모든 인간은 태어날 때부터 자유로우며 그 존엄과 권리에 있어 동등하다. 인간은 천부적으로 이성과 양심을 부여받았으며 서로 형제애의 정신으로 행동하여야 한다."],
        Language::Norwegian => ["Havet", "Åse Bjørnstad", "Alle mennesker er født frie og med samme menneskeverd og menneskerettigheter. De er utstyrt med fornuft og samvittighet og bør handle mot hverandre i brorskapets ånd."],
        Language::Polish => ["Morze", "Łucja Żak", "Wszyscy ludzie rodzą się wolni i równi pod względem swej godności i swych praw. Są oni obdarzeni rozumem i sumieniem i powinni postępować wobec innych w duchu braterstwa."],
        Language::Portuguese => ["O mar", "Conceição Araújo", "Todos os seres humanos nascem livres e iguais em dignidade e em direitos. Dotados de razão e de consciência, devem agir uns para com os outros em espírito de fraternidade."],
        Language::Romanian => ["Marea", "Ștefania Țurcanu", "Toate ființele umane se nasc libere și egale în demnitate și în drepturi. Ele sunt înzestrate cu rațiune și conștiință și trebuie să se comporte unele față de altele în spiritul fraternității."],
        Language::Russian => ["Море", "Анна Королёва", "Все люди рождаются свободными и равными в своём достоинстве и правах. Они наделены разумом и совестью и должны поступать в отношении друг друга в духе братства."],
        Language::Spanish => ["El mar", "Begoña Núñez", "Todos los seres humanos nacen libres e iguales en dignidad y derechos y, dotados como están de razón y conciencia, deben comportarse fraternalmente los unos con los otros."],
        Language::Swedish => ["Havet", "Åsa Öberg", "Alla människor är födda fria och lika i värde och rättigheter. De har utrustats med förnuft och samvete och bör handla gentemot varandra i en anda av gemenskap."],
        Language::Ukrainian => ["Море", "Оксана Ґудзь", "Всі люди народжуються вільними і рівними у своїй гідності та правах. Вони наділені розумом і совістю і повинні діяти у відношенні один до одного в дусі братерства."],
        Language::Vietnamese => ["Biển", "Nguyễn Thị Hoa", "Tất cả mọi người sinh ra đều được tự do và bình đẳng về nhân phẩm và quyền lợi. Mọi con người đều được tạo hoá ban cho lý trí và lương tâm và cần phải đối xử với nhau trong tình anh em."],
    }
}

fn styled(text: &str, style: Style) -> Para {
    let mut p = Para::default();
    p.push(text, Format { style, ..Format::default() });
    p
}
fn note(paras: Vec<Para>) -> Arc<Text> {
    Arc::new(paras.into())
}
pub fn row(cells: &[&str]) -> Vec<Text> {
    cells.iter().map(|c| Text::from(*c)).collect()
}

/// Chapter one has footnotes and tables, chapter two a screenplay and a footnote.
pub fn book(l: Language) -> Book {
    let [title, author, article] = native(l);
    let short = article.split_inclusive(['.', '。', '।', ',', '，']).next().unwrap();
    let mut b = Book::new(title, author, l);
    b.uid = "6f1c2a34-0b1d-4e5f-8a9b-0c1d2e3f4a5b".into();
    let cover = b.add_asset("cover.png", "image/png", png(400, 600).into());
    let photo = b.add_asset("sea.png", "image/png", png(900, 500).into());
    let editor = |change, text: &str| Comment {
        text: text.into(),
        created: "2027-01-31T18:20".into(),
        from: Some(Remark { author: "Max Editor".into(), change }),
        ..Comment::default()
    };
    let ids: [CommentId; 4] = std::array::from_fn(|_| b.new_id());
    b.comments.insert(ids[0], editor(Some(Edit::Inserted), ""));
    b.comments.insert(ids[1], editor(Some(Edit::Deleted(title.into())), short));
    b.comments.insert(ids[2], editor(None, short));
    b.comments.insert(ids[3], Comment { text: short.into(), ..Comment::default() });
    let on = |id| Format { comment: Some(id), ..Format::default() };

    let v = b.first();
    let volume = b.volume_mut(v);
    volume.info.cover = Some(cover);
    volume.info.subtitle = short.into();
    volume.matter.dedication = title.into();
    volume.matter.about_author = article.into();
    let first = b.children(v)[0];
    let part = b.add_node(v, 0, NodeKind::Part, title).unwrap();
    b.move_node(first, part, 0).unwrap();
    b.node_mut(first).title = title.into();

    let quotes = l.quotes();
    let mut p = Para::plain(article);
    p.push(" ", Format::default());
    p.push(title, on(ids[0]));
    let mut inner = Para::plain(format!("{title}: "));
    inner.push(short, on(ids[2]));
    p.push_note(note(vec![inner, Para::plain(article)]), on(ids[0]));
    p.push(" ", Format::default());
    p.push(short, on(ids[1]));
    p.push_note(note(vec![Para::of(ParaKind::Bullet, title), Para::plain(short)]), on(ids[1]));
    p.push(" The Sea, 1943. ", Format { style: Style::ITALIC, ..Format::default() });
    let mut caption = Para::of(ParaKind::Image(photo), title);
    caption.push_note(note(vec![styled(short, Style::ITALIC)]), Format::default());

    let mut table = Table { header: true, widths: vec![1, 3], ..Table::new(4, 2) };
    table.rows = vec![row(&[title, author]), row(&["1943", short]), row(&["1", article]), row(&["", "| 2"])];
    table.rows[1][1] = vec![
        Para::plain(short),
        Para::of(ParaKind::Bullet, title),
        Para { align: Align::Right, ..styled(title, Style::BOLD) },
    ]
    .into();
    table.rows[2][0].format(Pos::new(0, 0)..Pos::new(0, 1), |f| f.comment = Some(ids[3]));
    let mut wide = Table::new(2, 5);
    wide.rows = vec![row(&[title, "1", "2", "3", "4"]), row(&["a", "b", "c", "d", title])];
    let scene = b.scenes()[0];
    b.node_mut(scene).text = vec![
        p,
        Para::plain(format!("{}{short}{}", quotes.open, quotes.close)),
        Para::table(table, title),
        Para::plain(article),
        Para::table(wide.clone(), ""),
        Para::table(wide, ""),
        caption,
        Para::of(ParaKind::SceneBreak, ""),
        styled(short, Style::ITALIC),
        Para::of(ParaKind::Quote, short),
        Para::of(ParaKind::Bullet, title),
        Para::of(ParaKind::Numbered, title),
    ]
    .into();

    let second = b.add_node(part, 1, NodeKind::Chapter, "").unwrap();
    let scene = b.add_node(second, 0, NodeKind::Scene, "").unwrap();
    let screen = |line, text: &str| Para::of(ParaKind::Screen(line), text);
    let mut action = screen(Screen::Action, article);
    action.push_note(note(vec![Para::plain(short)]), Format::default());
    let slug = format!("INT. {title}");
    b.node_mut(scene).text = vec![
        screen(Screen::Scene, &slug),
        action,
        screen(Screen::Character, author),
        screen(Screen::Parenthetical, &format!("({title})")),
        screen(Screen::Dialogue, article),
        screen(Screen::Transition, "Cut to:"),
        screen(Screen::Scene, &slug),
        Para::table(Table { rows: vec![row(&[title])], ..Table::default() }, ""),
    ]
    .into();
    // A page that begins with a table and has no heading.
    let last = b.add_node(v, 1, NodeKind::Scene, "").unwrap();
    let table = Table { rows: vec![row(&[title, short])], ..Table::default() };
    b.node_mut(last).text = vec![Para::table(table, title)].into();
    b.check();
    b
}
