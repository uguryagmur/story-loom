//! Names of Word styles in all languages. Files made by Word have English names and translated
//! ids without the letters that are not in English ("berschrift1"); other programs translate both.

use super::Purpose;
use crate::import::words::fold;
use loom_core::Screen;
use std::{collections::HashMap, sync::LazyLock};

/// With a number behind them.
const HEADINGS: &str = "überschrift berschrift titre título ttulo titolo titlu kop rubrik overskrift otsikko nagłówek nagwek \
    nadpis judul đầuđề tiêuđề επικεφαλίδα заголовок глава 見出し 标题 標題 제목 العنوان عنوان शीर्षक";
const CONTENTS: &str = "verzeichnis tm tdc sommario sumário cuprins inhopg inhoudsopgave innehåll innhold inh indhold sisluet \
    sisällysluettelo spistreści obsah daftarisi mụclục περιεχόμενα оглавление зміст 目次 目录 目錄 목차 جدولالمحتويات विषयसूची";
const CONTENTS_TITLE: &str = "inhaltsverzeichnisüberschrift entêtedetabledesmatières títulodetdc titolosommario \
    kopvaninhoudsopgave innehållsförteckningsrubrik overskriftforinnholdsfortegnelse sisällysluettelonotsikko \
    nagłówekspisutreści nadpisobsahu titlucuprins заголовокоглавления заголовокзмісту 目次の見出し 目录标题 목차제목";
const TITLES: &str = "titel titre título ttulo titolo titlu tytuł tytu název nzev tittel judul tiêuđề τίτλος название назва 表題 \
    标题 標題 제목 العنوان शीर्षक buchtitel titredulivre";
const CHAPTERS: &str = "kapitel kapiteltitel kapitelüberschrift kapitelnamn kapittel kapitteltittel chapitre titrechapitre \
    titreduchapitre titredechapitre capítulo títulodecapítulo títulodelcapítulo títulodocapítulo capitolo titolocapitolo \
    titolodelcapitolo capitol titlucapitol titluldecapitol hoofdstuk hoofdstuktitel luku luvunotsikko rozdział \
    tytułrozdziału kapitola názevkapitoly bab judulbab chương κεφάλαιο τίτλοςκεφαλαίου названиеглавы заголовокглавы \
    розділ назварозділу 章 章题 章標題 章タイトル 장 장제목 الفصل अध्याय";
const CAPTIONS: &str = "beschriftung légende legenda lgende descripción descripcin didascalia bijschrift beskrivning bildetekst \
    kuvaotsikko kuvateksti titulek legendă keterangan chúthích λεζάντα названиеобъекта назваобєкта 図表番号 题注 標號 캡션 \
    تسميةتوضيحية अनुशीर्षक";
const QUOTES: &str = "zitat citat citation citazione cita citaat citação citao sitat lainaus cytat citát kutipan tríchdẫn \
    παράθεση цитата 引用 引用文 引文 인용 اقتباس उद्धरण blockzitat blockcitat bloccodicitazione";
const LINKS: &str = "lienhypertexte hipervínculo hipervnculo collegamentoipertestuale hyperlänk hyperkobling hiperłącze hipercze \
    hyperlinkki hypertextovýodkaz hypertextovodkaz гиперссылка гіперпосилання υπερσύνδεσμος ハイパーリンク 超链接 하이퍼링크 ارتباطتشعبي";

const SCENES: &str = "sceneheading sceneheader sceneheadings slug slugline sluglines scene sahnebaşlığı sahne szenenüberschrift \
    szenenkopf szene bildüberschrift intitulédescène entêtedescène titredescène scène encabezadodeescena \
    encabezadoescena escena cabeçalhodecena cabeçalhodacena cena intestazionescena intestazionediscena scena \
    titluscenă scenekop scènekop scenrubrik sceneoverskrift scenetittel kohtausotsikko kohtaus \
    nagłóweksceny nadpisscény scéna juduladegan adegan tiêuđềcảnh cảnh τίτλοςσκηνής σκηνή \
    заголовоксцены сцена местодействия времяиместо заголовоксцени місцедії 場景 场景 场景标题 場景標題 柱 シーン見出し \
    씬헤딩 장면제목 장면 عنوانالمشهد المشهد दृश्यशीर्षक दृश्य";
const ACTIONS: &str = "action actions shot aksiyon eylem sahnetanımı handlung aktion acción accin ação ao azione acțiune actie handeling \
    händelse handling toiminta akcja opisakcji didaskalia akce aksi hànhđộng δράση действие описаниедействия дія опис \
    动作 動作 ト書き 지문 الحدث الحركة क्रिया";
const SPEAKERS: &str = "character charactername characters characternames karakter karakteradı konuşan figur rolle sprecher personnage \
    nomdupersonnage personaje nombredepersonaje personagem nomedopersonagem personaggio nomepersonaggio personaj personage \
    karaktär rollenavn hahmo henkilö postać imiępostaci postava tokoh namatokoh nhânvật tênnhânvật χαρακτήρας персонаж \
    имяперсонажа имягероя герой імяперсонажа 人物 人物名 角色 登場人物 登場人物名 등장인물 인물 الشخصية اسمالشخصية पात्र";
const ASIDES: &str = "parenthetical parentheticals parenthesis wryly paranteziçi parantez klammer klammern parenthese sprechanweisung \
    parenthèse didascalie acotación acotacin paréntesis parêntese parênteses rubrica parentetica parentesi parantezăactor \
    tussenhaakjes parentes parentetisk sulkeet nawias wnawiasie závorka poznámkavzávorce dalamkurung tronngoặc παρένθεση \
    вскобках ремаркавскобках уточнение удужках 括号 括號 括弧 カッコ書き 괄호 بينقوسين कोष्ठक";
const SPEECHES: &str = "dialogue dialog dialogues dialoguetext diyalog dialogo diálogo dilogo dialoog replikk replik vuoropuhelu kwestia \
    replica hộithoại lờithoại dialogtext διάλογος диалог реплика діалог репліка 对白 對白 台词 台詞 セリフ 대사 الحوار حوار संवाद";
const TRANSITIONS: &str = "transition transitions geçiş kesme übergang transición transicin transição transio transizione tranziție \
    overgang övergång siirtymä przejście přechod transisi chuyểncảnh μετάβαση переход перехід 转场 轉場 トランジション \
    場面転換 전환 الانتقال انتقال संक्रमण";

static NAMES: LazyLock<HashMap<String, Purpose>> = LazyLock::new(|| {
    use Screen::*;
    let screen = [
        (SCENES, Scene),
        (ACTIONS, Action),
        (SPEAKERS, Character),
        (ASIDES, Parenthetical),
        (SPEECHES, Dialogue),
        (TRANSITIONS, Transition),
    ];
    let mut all: Vec<(&str, Purpose)> = screen.map(|(names, kind)| (names, Purpose::Screen(kind))).to_vec();
    all.extend([
        (LINKS, Purpose::Hyperlink),
        (QUOTES, Purpose::Quote),
        (CAPTIONS, Purpose::Caption),
        (CONTENTS_TITLE, Purpose::Contents),
        (CHAPTERS, Purpose::Heading(1)),
        (TITLES, Purpose::Title),
    ]);
    // The last meaning of a name counts.
    all.into_iter().flat_map(|(names, p)| names.split_whitespace().map(move |n| (letters(n), p))).collect()
});
static NUMBERED: LazyLock<[Vec<String>; 2]> =
    LazyLock::new(|| [HEADINGS, CONTENTS].map(|names| names.split_whitespace().map(letters).collect()));

/// A name without case, accents, spaces and signs.
pub fn letters(name: &str) -> String {
    fold(name).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// What a style is for whose name went through [`letters`].
pub fn purpose(name: &str) -> Option<Purpose> {
    let words = name.trim_end_matches(|c: char| c.is_ascii_digit());
    if let Ok(n @ 1..=9) = name[words.len()..].parse::<u8>() {
        let [headings, contents] = &*NUMBERED;
        if headings.iter().any(|h| h == words) {
            return Some(Purpose::Heading(n));
        }
        if contents.iter().any(|h| h == words) {
            return Some(Purpose::Contents);
        }
    }
    let bare = ["screenplay", "script", "fountain", "sp"].iter().find_map(|p| name.strip_prefix(p));
    NAMES.get(name).or_else(|| NAMES.get(bare?).filter(|p| matches!(p, Purpose::Screen(_)))).copied()
}
