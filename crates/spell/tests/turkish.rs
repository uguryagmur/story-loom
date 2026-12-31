use loom_core::Language::Turkish;
use loom_spell::Speller;

const RIGHT: &str = "
ev evler evlerimizden evdeyim evdekiler evindeki evlerindeymişsiniz evceğiz evcil evsiz evsizlik
kitap kitabı kitapta kitaptan kitapçı kitapçığındaki kitaplarımızdaki kitabımdı kitapsa kitaptır
ağaç ağacın ağaçlar ağaçlıklı renk rengi çocuk çocuğu çocuğun çocukluğumuzda
saat saati saatler saatlerce hal halleri kalp kalbi kalbimde burun burnu ağız ağzı şehir şehri
su suyu suyun ne neyi neyin neden niye hangi hangisi bu bunun şu şunlar o onun onlarınki
gel gelmek geliyorum geliyorsunuz geldim gelmedi gelmeyecek gelemeyecekmişsiniz gelince gelirken gelmeden
geldiğinde gelseydi gelseymiş gelirdik gelmişti gelmezdim gelmem gelmeyiz gelebilirsin geliver geldiyse geldimse
git gidiyor gidecek gittim gitmişler gidebilseydik et ediyor eder yap yapmalıydı yapılmalıymış
başla başlıyor başlayacak başlamadan söyle söylüyor söyleyeceğim söylemiyordu anla anlıyoruz oku okuyor
ye yiyor yiyecek de diyor diyecek demiş görüşürüz bekliyorduk uyandırılamayacak
zaptetti zaptediyordu affetti affeder hissediyorum kaybettim
mı mi mu mü mısın misiniz miydi mıydık musun müyüm midir da de ki ya
ah oh of eyvah haydi hadi yahu vallahi valla hımm hmm şşt ay tüh yuh be ulan ayol
evet hayır tamam peki belki işte yani hani aman aferin inşallah maşallah maalesef günaydın hoşça
nerde burda şurda orda içerde dışarda dahaki naber napıyorsun n'olur n'apıyorsun
hükümet hükümetin hükûmet kâğıt kağıt rüzgâr rüzgar hikâye hikaye lazım lâzım mahkûm dükkân
büyükanne büyükannemin internet internetten önyargılı köpekbalığı köpekbalıklarını yıldönümümüz demiryoluna
annemler anneciğim babacığım ablacığım kedicik gözlükçülüğün muhasebecilerimizdenmiş
İstanbul İstanbul'da İstanbul’da İSTANBUL'UN Ankara'ya İzmir'den Türkiye'nin Türkçe Türkçede Almancada
Türk Türkler Türklüğe Bostonlu Londralı Paris'te Mary'nin Shakespeare'in George'un Alice'in Kemal'i Kemal'e
Ayşe'nin Ahmet'e Zeynep'in Zeynep'te Elif'le Ela Ela'nın Ela'ymış Mehmet'ti Ali'yle Atatürk'ün Kur'an Kur'an'ın
IŞIK ışık Işık ISPARTA İNTERNET İYİ iyi KİTAP KIRMIZI XVIII TBMM TBMM'nin ABD'de AB'ye
şoför yalnız yanlış herkes herkesin orijinal sürpriz kılavuz eğlence değil değildi kibrit dinozor
Hayııır neee Çoook";

const WRONG: &str = "
herkez herkezin yalnış yalnışlık yanlız yanlızca birşey birşeyler hiçbirşey herşey herşeyi şöför orjinal süpriz
klavuz eylence deyil deyilim kirbit dinazor egsoz entellektüel insiyatif muhattap müsade malesef tabiki
antreman stajer laboratuar kollej mütevazi ünvan meyva poaça
varmı yokmu geldimi değilmi istermisin biliyormusun
kitab kitapı kitaplr ağaçı renki çocuku evda evlar okulta okullerde arabade arabayle
gitiyor gidmek edmek geliyr gelyorum geliyorm gelmiyecek yapmıyacak başlıyacak bekliyecek söyliyeceğim
yapamıyacağım gidebilseydk uyandrılamayacak görüşrüz
dogru guzel degil cocuk cok icin nasil simdi kardes arkadas kagıt tesekkür ögretmen öyretmen yanliş
onbeş yirmibeş ikibin kimbilir farketti terketti biraraya internetde
İstnabul Ankara'de Ankara'ta İzmir'dan Türkiye'nın Ayşe'nun Parisde hayatl suçsuzl çemb kazançl bilekl
asdfgh qwerty şşşk";

#[test]
fn right_words() {
    let speller = Speller::new(Turkish);
    let words: Vec<&str> = RIGHT.split_whitespace().collect();
    assert!(words.len() >= 150);
    let wrong: Vec<_> = words.into_iter().filter(|w| !speller.check(w)).collect();
    assert_eq!(wrong, [""; 0]);
}

#[test]
fn wrong_words() {
    let speller = Speller::new(Turkish);
    let words: Vec<&str> = WRONG.split_whitespace().collect();
    assert!(words.len() >= 80);
    let right: Vec<_> = words.into_iter().filter(|w| speller.check(w)).collect();
    assert_eq!(right, [""; 0]);
}

fn found<'a>(text: &'a str, known: &[&str]) -> Vec<&'a str> {
    let known = |word: &str| known.contains(&word.to_lowercase().as_str());
    Speller::new(Turkish).misspelled(text, &known).into_iter().map(|r| &text[r]).collect()
}

#[test]
fn a_paragraph() {
    let text = "— Birşey sorucam, dedi Ayşe; “Yarın geliyormusun?” 🙂 Herkez bekliyor…";
    assert_eq!(found(text, &[]), ["Birşey", "sorucam", "geliyormusun", "Herkez"]);
}

#[test]
fn not_words() {
    let text = "3'te 1923'te 15.30 2B x a) www.sıte.com https://asdf.gh/qwrt ad.soyadd@mektup.com \
        #etikett @kullanıcıı Москва 東京 👩‍👩‍👧 -- ' ’ … \u{ad}";
    assert_eq!(found(text, &[]), [""; 0]);
    assert_eq!(found("", &[]), [""; 0]);
}

#[test]
fn hyphens() {
    assert_eq!(found("Ha-hayır, gi-git! baka-baka Türk-Yunan", &[]), [""; 0]);
    assert_eq!(found("güzel-çirkinn", &[]), ["çirkinn"]);
}

#[test]
fn known_names() {
    let known = ["dadaruh", "zorvan", "ejderkitap"];
    for text in [
        "Dadaruh Dadaruh'un DADARUH'A dadaruh’tan",
        "Dadaruhlar Dadaruhsuz Dadaruhçuğum Zorvana",
        "Zorvan'daki Zorvan'dı Zorvan'ınkiler",
        "ejderkitabı ejderkitapları",
    ] {
        assert_eq!(found(text, &known), [""; 0]);
    }
    assert_eq!(found("Dadaruh'xyz Zorvanqq", &known), ["Dadaruh'xyz", "Zorvanqq"]);
}

#[test]
fn an_unknown_name_is_reported_without_its_ending() {
    assert_eq!(found("Dadaruh'un atı", &[]), ["Dadaruh"]);
}

#[test]
fn letters_of_a_mac() {
    // The accents apart from their letters.
    assert_eq!(found("gu\u{308}zel c\u{327}ocuk ag\u{306}ac\u{327} I\u{307}stanbul", &[]), [""; 0]);
    assert_eq!(found("ge\u{ad}li\u{ad}yo\u{ad}rum", &[]), [""; 0]);
}

#[test]
fn suggestions() {
    let speller = Speller::new(Turkish);
    for (wrong, right) in [
        ("birşey", "bir şey"),
        ("Birşey", "Bir şey"),
        ("herkez", "herkes"),
        ("guzel", "güzel"),
        ("degil", "değil"),
        ("DEGİL", "DEĞİL"),
        ("cocuk", "çocuk"),
        ("yanliş", "yanlış"),
        ("yalnış", "yanlış"),
        ("yanlız", "yalnız"),
        ("klavuz", "kılavuz"),
        ("orjinal", "orijinal"),
        ("süpriz", "sürpriz"),
        ("müsade", "müsaade"),
        ("geliyorm", "geliyorum"),
        ("kitapı", "kitabı"),
        ("evda", "evde"),
        ("internetde", "internette"),
        ("varmı", "var mı"),
        ("farketti", "fark etti"),
        ("söyliyeceğim", "söyleyeceğim"),
        ("İstnabul", "İstanbul"),
        ("istnabul", "istanbul"),
        ("Ankarada", "Ankara'da"),
        ("Ankara'de", "Ankara'da"),
        ("Ankara’de", "Ankara’da"),
        ("İSTANBUL'TA", "İSTANBUL'DA"),
        ("büyükannenmin", "büyükannemin"),
    ] {
        let list = speller.suggest(wrong, 5);
        assert_eq!(list.first().map(String::as_str), Some(right), "{wrong}: {list:?}");
    }
}

#[test]
fn suggestions_are_right_words() {
    let speller = Speller::new(Turkish);
    for wrong in WRONG.split_whitespace() {
        let list = speller.suggest(wrong, 5);
        assert!(list.len() <= 5);
        for s in list {
            assert!(s.split(' ').all(|w| speller.check(w)), "{wrong}: {s}");
        }
    }
    assert_eq!(speller.suggest("herkez", 0), [""; 0]);
    assert_eq!(speller.suggest("", 5), [""; 0]);
    assert_eq!(speller.suggest("'", 5), [""; 0]);
    assert_eq!(speller.suggest("'''", 5), [""; 0]);
    assert_eq!(speller.suggest(&"çok".repeat(5000), 5), [""; 0]);
}

/// Any text must give valid ranges and never a panic.
#[test]
fn strange_text() {
    let pieces = [
        "a", "İ", "ı", "ğ", "'", "’", "-", "\u{301}", "\u{327}", "\u{ad}", "\u{200d}", "👩", "ß", "ŉ", "ﬁ",
        "É", "9", "#", "^", "@", ".", "/", " ", "\n", "k", "yor", "東", "и", "\0", "x",
    ];
    let mut state = 7u32;
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 16) as usize
    };
    for lang in [Turkish, loom_core::Language::EnglishUs] {
        let speller = Speller::new(lang);
        for _ in 0..1500 {
            let text: String = (0..next() % 12).map(|_| pieces[next() % pieces.len()]).collect();
            for known in [true, false] {
                for range in speller.misspelled(&text, &|_| known) {
                    assert!(!text[range].is_empty());
                }
            }
            speller.suggest(&text, 3);
        }
        let long = "ab'c-".repeat(20_000);
        speller.misspelled(&long, &|_| false);
        speller.check(&"a".repeat(100_000));
    }
}
