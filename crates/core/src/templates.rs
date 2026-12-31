//! Ready-made story structures and character sheets, in the language of the book.

use crate::{Beat, Field, Language, SheetKind, Structure};

/// Three acts, Hero's Journey, fifteen beats, seven points and others.
pub fn structures(lang: Language) -> Vec<Structure> {
    let pick = |t: &Both| in_language(lang, t);
    let beat = |(at, name, hint): &(f32, Both, Both)| Beat { name: pick(name), hint: pick(hint), at: *at };
    STRUCTURES
        .iter()
        .map(|(name, beats)| Structure { name: pick(name), beats: beats.iter().map(beat).collect() })
        .collect()
}
/// Empty fields for a new sheet: for a character "Age", "Goal", "Fear", "Voice", …
pub fn fields(lang: Language, kind: SheetKind) -> Vec<Field> {
    let names = match kind {
        SheetKind::Character => CHARACTER,
        SheetKind::Place => PLACE,
        SheetKind::Note => NOTE,
    };
    names.iter().map(|n| Field { name: in_language(lang, n), value: String::new() }).collect()
}

/// English and Turkish. The English avoids words that are spelled differently in the US and the UK.
type Both = (&'static str, &'static str);

fn in_language(lang: Language, text: &Both) -> String {
    if lang == Language::Turkish { text.1.into() } else { text.0.into() }
}

const CHARACTER: &[Both] = &[
    ("Age", "Yaş"),
    ("Occupation", "Meslek"),
    ("Appearance", "Dış görünüş"),
    ("Goal", "Amaç"),
    ("Motivation", "Motivasyon"),
    ("Fear", "Korku"),
    ("Secret", "Sır"),
    ("Voice", "Konuşma tarzı"),
    ("Change over the story", "Hikâye boyunca değişimi"),
];
const PLACE: &[Both] = &[
    ("Where it is", "Nerede"),
    ("Appearance", "Görünüm"),
    ("Sounds and smells", "Sesler ve kokular"),
    ("Mood", "Atmosfer"),
    ("Past", "Geçmişi"),
    ("People here", "Buradaki insanlar"),
    ("Role in the story", "Hikâyedeki yeri"),
];
const NOTE: &[Both] = &[("Topic", "Konu"), ("Source", "Kaynak"), ("Use in the story", "Hikâyede kullanımı")];

type Beats = &'static [(f32, Both, Both)];

const STRUCTURES: &[(Both, Beats)] = &[
    (("Three acts", "Üç perde"), THREE_ACTS),
    (("Hero’s Journey", "Kahramanın yolculuğu"), HERO),
    (("Fifteen beats", "On beş adım"), FIFTEEN),
    (("Seven points", "Yedi nokta"), SEVEN),
    (("Mystery and crime", "Polisiye ve gizem"), MYSTERY),
    (("Romance", "Aşk romanı"), ROMANCE),
    (("Kishōtenketsu (four parts)", "Kishōtenketsu (dört bölüm)"), KISHOTENKETSU),
];

const THREE_ACTS: Beats = &[
    (
        0.0,
        ("Opening", "Açılış"),
        (
            "We see the main character’s everyday life and what is missing from it.",
            "Ana karakterin gündelik hayatını ve bu hayatta neyin eksik olduğunu görürüz.",
        ),
    ),
    (
        0.12,
        ("Inciting incident", "Tetikleyici olay"),
        (
            "Something upsets that life and cannot be ignored.",
            "Bu hayatın dengesini bozan, görmezden gelinemeyecek bir şey olur.",
        ),
    ),
    (
        0.25,
        ("First turning point", "Birinci dönüm noktası"),
        (
            "The character makes a choice, and there is no way back.",
            "Karakter bir seçim yapar ve artık geri dönüş yoktur.",
        ),
    ),
    (
        0.37,
        ("Rising trouble", "Artan baskı"),
        (
            "Every attempt costs more, and the other side shows its strength.",
            "Her girişimin bedeli ağırlaşır, karşı taraf gücünü gösterir.",
        ),
    ),
    (
        0.5,
        ("Midpoint", "Orta nokta"),
        (
            "A discovery or a reversal puts everything so far in a new light.",
            "Bir keşif ya da beklenmedik bir gelişme, o ana kadar olan her şeye başka bir gözle baktırır.",
        ),
    ),
    (
        0.75,
        ("Second turning point", "İkinci dönüm noktası"),
        (
            "The worst setback leaves only one hard way forward.",
            "En ağır darbeden sonra geriye tek ve zorlu bir yol kalır.",
        ),
    ),
    (
        0.88,
        ("Climax", "Doruk noktası"),
        (
            "The character faces the main conflict, and it is decided for good.",
            "Karakter asıl çatışmayla yüzleşir ve düğüm burada çözülür.",
        ),
    ),
    (
        0.97,
        ("Resolution", "Sonuç"),
        (
            "We see the new life and what the struggle has changed.",
            "Yeni hayatı ve verilen mücadelenin neleri değiştirdiğini görürüz.",
        ),
    ),
];

const HERO: Beats = &[
    (
        0.0,
        ("Ordinary world", "Sıradan dünya"),
        (
            "The hero is at home in a familiar life that has become too small.",
            "Kahraman, artık ona dar gelen tanıdık bir hayatın içindedir.",
        ),
    ),
    (
        0.08,
        ("Call to adventure", "Maceraya çağrı"),
        (
            "News, a stranger or a loss asks the hero to leave.",
            "Bir haber, bir yabancı ya da bir kayıp, kahramanı yola çağırır.",
        ),
    ),
    (
        0.13,
        ("Refusal of the call", "Çağrının reddi"),
        (
            "Fear or duty holds the hero back for a while.",
            "Korku ya da sorumluluklar kahramanı bir süre yerinde tutar.",
        ),
    ),
    (
        0.18,
        ("Meeting the mentor", "Akıl hocasıyla karşılaşma"),
        (
            "Someone with experience gives advice, a gift or a push.",
            "Görmüş geçirmiş biri öğüt verir, bir armağan sunar ya da onu yüreklendirir.",
        ),
    ),
    (
        0.25,
        ("Crossing the threshold", "Eşiğin aşılması"),
        (
            "The hero steps into a world with different rules.",
            "Kahraman, kuralları bambaşka olan bir dünyaya adım atar.",
        ),
    ),
    (
        0.36,
        ("Tests, allies and enemies", "Sınavlar, dostlar ve düşmanlar"),
        (
            "Trials show who can be trusted and what the hero still has to learn.",
            "Sınavlar, kime güvenilebileceğini ve kahramanın daha neler öğrenmesi gerektiğini gösterir.",
        ),
    ),
    (
        0.45,
        ("Approach", "Büyük sınava doğru"),
        (
            "The hero prepares for the place or person feared most.",
            "Kahraman, en çok korktuğu yere ya da kişiye doğru yol alırken hazırlanır.",
        ),
    ),
    (
        0.5,
        ("Ordeal", "Büyük sınav"),
        (
            "The hero comes close to death, or loses what mattered most, and is changed by it.",
            "Kahraman ölümle burun buruna gelir ya da en değer verdiği şeyi yitirir; artık eskisi gibi değildir.",
        ),
    ),
    (
        0.6,
        ("Reward", "Ödül"),
        (
            "The hero wins an object, a truth or a new strength.",
            "Kahraman bir nesne, bir gerçek ya da yeni bir güç kazanır.",
        ),
    ),
    (
        0.75,
        ("The road back", "Dönüş yolu"),
        (
            "Going home turns out to be dangerous, for the past follows.",
            "Eve dönmek sanıldığı kadar kolay değildir; geride kalanlar peşini bırakmaz.",
        ),
    ),
    (
        0.88,
        ("Resurrection", "Yeniden doğuş"),
        (
            "In a last test the hero lets the old self go.",
            "Kahraman son bir sınavda eski benliğini geride bırakır.",
        ),
    ),
    (
        0.97,
        ("Return with the gift", "Armağanla dönüş"),
        (
            "The hero comes home with something that helps others too.",
            "Kahraman, başkalarına da iyi gelecek bir şeyle evine döner.",
        ),
    ),
];

const FIFTEEN: Beats = &[
    (
        0.0,
        ("First picture", "İlk kare"),
        (
            "One scene shows the mood of the story and the character before the change.",
            "Tek bir sahne, hikâyenin havasını ve karakterin değişmeden önceki hâlini gösterir.",
        ),
    ),
    (
        0.04,
        ("A hint of the theme", "Temanın ilk izi"),
        (
            "Someone says in passing what the character will have to learn.",
            "Biri laf arasında, karakterin ileride öğreneceği şeyi söyleyiverir.",
        ),
    ),
    (
        0.07,
        ("Life as it is", "Alışılmış hayat"),
        (
            "We meet the people, habits and faults that cannot stay as they are.",
            "Böyle süremeyecek ilişkileri, alışkanlıkları ve kusurları tanırız.",
        ),
    ),
    (0.1, ("The jolt", "Sarsıntı"), ("One event ends the old life.", "Tek bir olay eski hayatı bitirir.")),
    (
        0.15,
        ("Hesitation", "Tereddüt"),
        (
            "The character looks for a way around it and weighs what is at stake.",
            "Karakter bundan kaçmanın yolunu arar, neyi göze alabileceğini tartar.",
        ),
    ),
    (
        0.2,
        ("The decision", "Karar"),
        (
            "By free choice the character enters an unfamiliar situation.",
            "Karakter kendi isteğiyle hiç bilmediği bir duruma adım atar.",
        ),
    ),
    (
        0.23,
        ("A second thread", "İkinci hikâye"),
        (
            "A new relationship begins, and it carries the theme.",
            "Yeni bir ilişki başlar; hikâyenin teması asıl bu ilişkide işlenir.",
        ),
    ),
    (
        0.35,
        ("In the new world", "Yeni dünyada"),
        (
            "The story delivers the scenes that its idea made readers look forward to.",
            "Okurun bu fikri duyunca okumak istediği sahneler burada yer alır.",
        ),
    ),
    (
        0.5,
        ("The middle turn", "Ortadaki dönüş"),
        (
            "A great success or a great failure raises the stakes, and neither is what it seems.",
            "Büyük bir başarı ya da büyük bir yenilgi gerilimi artırır; ama ikisi de göründüğü gibi değildir.",
        ),
    ),
    (
        0.62,
        ("The net tightens", "Çember daralıyor"),
        (
            "Pressure from outside grows while doubts and quarrels grow within.",
            "Dışarıdan gelen baskı artarken içeride şüpheler ve kavgalar büyür.",
        ),
    ),
    (
        0.75,
        ("Rock bottom", "Dibe vuruş"),
        (
            "Something or someone is lost, and the goal seems out of reach.",
            "Bir şey ya da biri yitirilir, amaca ulaşmak artık imkânsız görünür.",
        ),
    ),
    (
        0.78,
        ("Facing the truth", "Kendiyle hesaplaşma"),
        (
            "In the quiet afterwards the character sees their own part in it.",
            "Ardından gelen sessizlikte karakter, olanlarda kendi payını görür.",
        ),
    ),
    (
        0.82,
        ("A new idea", "Yeni bir çıkış yolu"),
        (
            "What was learned from the second thread shows another way.",
            "İkinci hikâyede öğrenilenler başka bir yol gösterir.",
        ),
    ),
    (
        0.9,
        ("The last effort", "Son hamle"),
        (
            "The character acts on the lesson and settles the conflict.",
            "Karakter öğrendiklerini hayata geçirir ve çatışmayı sonuca bağlar.",
        ),
    ),
    (
        1.0,
        ("Last picture", "Son kare"),
        (
            "A scene that mirrors the first one shows how much has changed.",
            "İlk sahnenin aynası olan bir sahne, ne kadar çok şeyin değiştiğini gösterir.",
        ),
    ),
];

const SEVEN: Beats = &[
    (
        0.0,
        ("Hook", "Kanca"),
        (
            "The character starts out as the opposite of who they will be in the end.",
            "Karakter, sonunda olacağı kişinin tam tersi bir noktadan yola çıkar.",
        ),
    ),
    (
        0.2,
        ("First plot turn", "Birinci kırılma"),
        (
            "An event brings in the conflict and sets the story moving.",
            "Bir olay çatışmayı başlatır ve hikâyeyi harekete geçirir.",
        ),
    ),
    (
        0.37,
        ("First pinch", "Birinci baskı"),
        (
            "The opposing force strikes and makes the character act.",
            "Karşı güç saldırıya geçer ve karakteri harekete zorlar.",
        ),
    ),
    (
        0.5,
        ("Midpoint", "Orta nokta"),
        (
            "The character stops reacting and starts to take the lead.",
            "Karakter olaylara kapılıp gitmeyi bırakır, ipleri eline almaya başlar.",
        ),
    ),
    (
        0.62,
        ("Second pinch", "İkinci baskı"),
        (
            "A heavier blow takes away help, hope or certainty.",
            "Daha ağır bir darbe desteği, umudu ya da güveni alıp götürür.",
        ),
    ),
    (
        0.8,
        ("Second plot turn", "İkinci kırılma"),
        (
            "The character finds the last thing needed to win.",
            "Karakter, kazanmak için eksik olan son şeyi bulur.",
        ),
    ),
    (
        0.95,
        ("Resolution", "Çözüm"),
        (
            "The conflict ends, and the character has become someone else.",
            "Çatışma sona erer; karakter artık başka biridir.",
        ),
    ),
];

const MYSTERY: Beats = &[
    (
        0.02,
        ("The crime", "Suç"),
        (
            "A crime or a riddle breaks the peace and raises the main question.",
            "Bir suç ya da bir sır huzuru bozar ve asıl soruyu ortaya atar.",
        ),
    ),
    (
        0.1,
        ("Taking the case", "Soruşturma başlıyor"),
        (
            "The investigator gets involved and has a personal reason to go on.",
            "Olayı araştıran kişi işin içine girer; peşini bırakmamak için kendince bir nedeni vardır.",
        ),
    ),
    (
        0.18,
        ("First clues", "İlk ipuçları"),
        (
            "Traces and statements do not quite fit together.",
            "İzler ve ifadeler birbirini tam olarak tutmaz.",
        ),
    ),
    (
        0.27,
        ("Circle of suspects", "Şüpheliler"),
        (
            "Several people had a motive, and each of them hides something.",
            "Birkaç kişinin de suç işlemek için nedeni vardır ve her biri bir şey saklar.",
        ),
    ),
    (
        0.38,
        ("False trail", "Yanlış iz"),
        (
            "A convincing explanation leads in the wrong direction.",
            "Akla yatkın bir açıklama soruşturmayı yanlış yöne sürükler.",
        ),
    ),
    (
        0.5,
        ("The case turns", "Olayın rengi değişiyor"),
        (
            "A second crime or a new fact overturns the theory.",
            "İkinci bir suç ya da yeni bir bilgi, kurulan bütün teoriyi çökertir.",
        ),
    ),
    (
        0.63,
        ("Danger comes close", "Tehlike yaklaşıyor"),
        (
            "The culprit feels hunted and turns against the investigator.",
            "Suçlu köşeye sıkıştığını hisseder ve soruşturanı hedef alır.",
        ),
    ),
    (
        0.75,
        ("Dead end", "Çıkmaz"),
        (
            "The evidence is gone or the case is taken away, and the culprit seems to win.",
            "Deliller yok olur ya da dosya elinden alınır; suçlu kazanmış gibidir.",
        ),
    ),
    (
        0.82,
        ("The missing piece", "Eksik parça"),
        (
            "A detail that readers have seen before suddenly makes sense.",
            "Okurun daha önce gördüğü bir ayrıntı birden anlam kazanır.",
        ),
    ),
    (
        0.9,
        ("The truth comes out", "Gerçek ortaya çıkıyor"),
        (
            "The culprit is confronted, and we learn how and why it was done.",
            "Suçluyla yüzleşilir; suçun nasıl ve neden işlendiğini öğreniriz.",
        ),
    ),
    (
        0.97,
        ("Aftermath", "Geride kalanlar"),
        (
            "Order returns, but not everyone gets back what they lost.",
            "Düzen yeniden kurulur, ama herkes kaybettiğini geri alamaz.",
        ),
    ),
];

const ROMANCE: Beats = &[
    (
        0.0,
        ("Two lives", "İki ayrı hayat"),
        (
            "We see what each of the two longs for and will not admit.",
            "İkisinin de neyin özlemini çektiğini ve bunu kendine nasıl itiraf edemediğini görürüz.",
        ),
    ),
    (
        0.1,
        ("First meeting", "İlk karşılaşma"),
        (
            "They meet, and something about it stays with both of them.",
            "Karşılaşırlar ve bu karşılaşma ikisinin de aklından çıkmaz.",
        ),
    ),
    (
        0.17,
        ("Reasons against it", "Engeller"),
        (
            "Pride, duty or an old wound speaks against this love.",
            "Gurur, sorumluluklar ya da eski bir yara bu aşkın önünde durur.",
        ),
    ),
    (
        0.25,
        ("Thrown together", "Yolları birleşiyor"),
        (
            "Circumstances give them no choice but to spend time together.",
            "Koşullar onları birlikte vakit geçirmek zorunda bırakır.",
        ),
    ),
    (
        0.37,
        ("Growing closer", "Yakınlaşma"),
        (
            "They let each other see sides that nobody else knows.",
            "Birbirlerine kimsenin bilmediği yanlarını göstermeye başlarlar.",
        ),
    ),
    (
        0.5,
        ("No longer just friends", "Duygular açığa çıkıyor"),
        (
            "A kiss, a night or a confession changes everything between them.",
            "Bir öpücük, bir gece ya da bir itiraf aralarındaki her şeyi değiştirir.",
        ),
    ),
    (
        0.63,
        ("Old fears", "Eski korkular"),
        (
            "The closer they get, the louder the old doubts become.",
            "Yakınlaştıkça eski kuşkular daha çok ses çıkarır.",
        ),
    ),
    (
        0.75,
        ("The break", "Ayrılık"),
        (
            "A lie, a choice or a misunderstanding drives them apart.",
            "Bir yalan, bir seçim ya da bir yanlış anlama onları ayırır.",
        ),
    ),
    (
        0.83,
        ("Apart", "Birbirinden uzakta"),
        (
            "Alone, each of them understands what has to change.",
            "Yalnız kaldıklarında ikisi de neyin değişmesi gerektiğini anlar.",
        ),
    ),
    (
        0.91,
        ("Taking the risk", "Her şeyi göze almak"),
        (
            "One of them gives up the old protection and says what is true.",
            "Biri kendini korumayı bırakır ve içindekileri olduğu gibi söyler.",
        ),
    ),
    (
        0.98,
        ("Together", "Kavuşma"),
        (
            "They choose each other, and we get a glimpse of their life to come.",
            "Birbirlerini seçerler; onları bekleyen hayattan küçük bir an görürüz.",
        ),
    ),
];

const KISHOTENKETSU: Beats = &[
    (
        0.0,
        ("Introduction (ki)", "Giriş (ki)"),
        (
            "We get to know the people, the place and the mood, without any conflict yet.",
            "Kişileri, mekânı ve havayı tanırız; henüz bir çatışma yoktur.",
        ),
    ),
    (
        0.25,
        ("Development (shō)", "Gelişme (shō)"),
        (
            "We look closer, and what we know becomes richer, but nothing breaks.",
            "Daha yakından bakarız; bildiklerimiz derinleşir ama hiçbir şey altüst olmaz.",
        ),
    ),
    (
        0.5,
        ("Turn (ten)", "Dönüş (ten)"),
        (
            "Something unexpected appears that seems to have nothing to do with the rest.",
            "Öncekilerle ilgisi yokmuş gibi duran, beklenmedik bir şey çıkar karşımıza.",
        ),
    ),
    (
        0.75,
        ("Coming together (ketsu)", "Birleşme (ketsu)"),
        (
            "The turn and the beginning meet, and together they gain a new meaning.",
            "Dönüş ile başlangıç buluşur ve birlikte yeni bir anlam kazanır.",
        ),
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use Language::{EnglishUk, EnglishUs, Turkish};

    #[test]
    fn structures_are_complete_and_in_order() {
        for lang in [Turkish, EnglishUs, EnglishUk] {
            let all = structures(lang);
            assert_eq!(all.iter().map(|s| s.beats.len()).collect::<Vec<_>>(), [8, 12, 15, 7, 11, 11, 4]);
            for s in &all {
                assert!(s.beats.iter().all(|b| (0.0..=1.0).contains(&b.at)));
                assert!(s.beats.windows(2).all(|w| w[0].at < w[1].at), "{}", s.name);
                for b in &s.beats {
                    assert!(!b.name.is_empty() && !b.name.ends_with('.'));
                    assert!(b.hint.ends_with('.') && b.hint.matches('.').count() == 1, "{}", b.hint);
                }
            }
        }
    }

    #[test]
    fn both_languages_are_there() {
        assert_eq!(structures(Turkish)[1].name, "Kahramanın yolculuğu");
        assert_eq!(structures(EnglishUs)[1].name, "Hero’s Journey");
        for kind in [SheetKind::Character, SheetKind::Place, SheetKind::Note] {
            let (tr, en) = (fields(Turkish, kind), fields(EnglishUs, kind));
            assert_eq!(tr.len(), en.len());
            assert!(tr.iter().zip(&en).all(|(t, e)| t.name != e.name && t.value.is_empty()));
        }
        assert_eq!(fields(Turkish, SheetKind::Character).len(), 9);
    }
}
