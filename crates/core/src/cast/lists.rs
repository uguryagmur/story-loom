//! The words that tell who acts, where something is and what somebody is, in the two languages in
//! which new names are found.

use crate::Language;

pub struct Lists {
    /// Before a name: "Mrs", "Captain". In lower case, like all lists here.
    pub titles: &'static [&'static str],
    /// Behind a name: "Bey", "Hanım".
    pub titles_after: &'static [&'static str],
    /// Words that say something aloud, here and now.
    pub speech: &'static [&'static str],
    /// Words of doing without the usual ending.
    pub acts: &'static [&'static str],
    /// What the sea, the rain or a stone can do as well.
    pub nature: &'static [&'static str],
    /// Before the one who does something.
    pub joins: &'static [&'static str],
    /// Done from far away, or not at all.
    pub far: &'static [&'static str],
    /// From here on a paragraph may tell of other times.
    pub memory: &'static [&'static str],
    /// A sentence with one of these tells of what was usual, or of no certain time.
    pub usual: &'static [&'static str],
    /// How words for a phone begin: a voice in the scene may be far away.
    pub phone: &'static [&'static str],
    /// Names that are words as well.
    pub ordinary: &'static [&'static str],
    /// Titles that a husband, a wife and their children share with the same name.
    pub married: &'static [&'static str],
    /// Before a place where something is.
    pub inside: &'static [&'static str],
    /// A name with one of these at its end is a place.
    pub places: &'static [&'static str],
    /// Written with a capital, but nobody's name.
    pub never: &'static [&'static str],
    pub jobs: &'static [&'static str],
    pub family: &'static [&'static str],
    /// One to nineteen, then twenty, thirty …
    pub ones: &'static [&'static str],
    pub tens: &'static [&'static str],
}

/// `None` where capitals and endings are not understood well enough to find new names.
pub fn of(language: Language) -> Option<&'static Lists> {
    match language {
        Language::EnglishUs | Language::EnglishUk => Some(&ENGLISH),
        Language::Turkish => Some(&TURKISH),
        _ => None,
    }
}

#[rustfmt::skip]
static ENGLISH: Lists = Lists {
    titles: &["mr", "mrs", "ms", "miss", "dr", "sir", "lady", "lord", "captain", "professor", "father",
        "sister", "brother", "uncle", "aunt", "king", "queen", "prince", "princess", "inspector",
        "detective", "sergeant", "colonel", "major", "general", "lieutenant", "madame", "doctor"],
    titles_after: &[],
    speech: &["said", "says", "asked", "asks", "replied", "whispered", "shouted", "answered", "muttered",
        "cried", "added", "murmured", "called", "yelled", "laughed", "sighed", "snapped"],
    acts: &["said", "says", "asks", "stood", "sat", "ran", "went", "came", "took", "gave", "held", "put",
        "looked", "shook", "felt", "saw", "heard", "turned", "got", "let", "led", "threw", "drew", "knelt",
        "rose", "fell", "bent", "leapt", "swung", "spoke", "stands", "sits", "runs", "walks", "takes",
        "gives", "holds", "looks", "turns", "nods", "smiles", "shakes", "opens", "closes", "grinned",
        "bit", "caught", "swam", "ate", "drank", "woke", "slept", "wept", "lay", "stepped", "pulled",
        "pushed", "opened", "closed", "walked", "nodded", "smiled", "shrugged", "frowned", "blushed",
        "leaned", "leant", "lifted", "poured", "folded", "picked", "climbed", "crouched", "glanced",
        "stared", "pointed", "reached", "grabbed", "knocked", "jumped", "hurried", "wiped", "lit", "sipped",
        "swallowed", "coughed", "winced", "hesitated", "paused", "waved", "bowed", "listened", "unlocked",
        "locked", "dropped", "tossed", "slammed", "clapped", "scratched", "rubbed", "tapped", "kissed",
        "hugged", "squeezed", "wrapped", "stirred", "chewed", "stumbled", "tiptoed", "yawned", "shivered"],
    nature: &[],
    joins: &["and", "but", "then", "as", "when", "while"],
    far: &["called", "phoned", "telephoned", "texted", "emailed", "died", "wanted", "loved", "hated",
        "needed", "used", "lived", "worked", "believed", "named", "seemed", "disappeared", "vanished",
        "married", "owned", "moved", "belonged", "existed", "retired", "emigrated", "liked", "refused",
        "deserved", "trusted", "feared", "preferred", "failed", "mattered", "managed", "remained"],
    memory: &["remembered", "recalled", "ago", "childhood", "dreamt", "dreamed", "dream", "imagined",
        "imagine", "pictured", "diary", "letter", "letters"],
    usual: &["used", "always", "never", "ever", "would", "every", "sometimes", "often", "usually", "had",
        "if", "wished", "last", "yesterday", "tomorrow", "until", "since"],
    phone: &["phone", "telephone", "voicemail", "radio", "screen", "video", "television"],
    ordinary: &["hope", "will", "rose", "grace", "mark", "faith", "joy", "dawn", "may", "june", "april",
        "august", "summer", "autumn", "daisy", "lily", "ivy", "iris", "violet", "ruby", "pearl", "amber",
        "jade", "olive", "heather", "hazel", "holly", "sky", "star", "hunter", "mason", "grant", "frank",
        "jack", "bill", "bob", "pat", "rob", "sue", "chase", "gene", "art", "ray", "cliff", "glen", "dale",
        "miles", "reed", "stone", "wood", "woods", "hill", "brook", "brooks", "banks", "fields", "forest",
        "young", "black", "white", "brown", "green", "gray", "grey", "king", "knight", "bishop", "price",
        "love", "day", "winter", "snow", "frost", "storm", "rain", "robin", "jay", "wren", "melody",
        "harmony", "charity", "patience", "prudence", "constance", "felicity", "honor", "honour", "angel",
        "christian", "destiny", "liberty", "victor", "max", "drew", "dean", "rich", "penny", "sandy"],
    married: &["mr", "mrs", "ms", "miss", "lord", "lady", "madame"],
    inside: &["in", "inside"],
    places: &["street", "road", "avenue", "square", "bridge", "island", "harbour", "harbor", "castle",
        "village", "bay", "hotel", "station", "river", "lake", "mountain", "forest", "valley", "park",
        "beach", "church", "palace", "tower", "city", "town", "hill", "farm", "inn", "lane"],
    never: &["i", "he", "she", "it", "they", "we", "you", "his", "her", "my", "their", "our", "your", "its",
        "this", "that", "these", "those", "there", "then", "yes", "no", "oh", "ah", "well", "what", "who",
        "why", "when", "where", "how", "and", "but", "so", "not", "nobody", "somebody", "someone", "everyone",
        "everybody", "nothing", "something", "everything", "the", "latin", "european", "english", "scottish",
        "irish", "welsh", "dutch", "arabic", "chinese", "japanese", "indian", "god", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday",
        "january", "february", "march", "april", "may", "june", "july", "august", "september", "october",
        "november", "december", "christmas", "easter", "british", "american", "french",
        "german", "turkish", "greek", "russian", "italian", "spanish", "ok", "tv", "mum", "mom", "dad",
        "mother", "father", "grandma", "grandpa", "bible", "internet", "chapter", "part", "earth", "sun",
        "moon", "heaven", "hell", "lord", "jesus", "christ", "sir", "madam"],
    jobs: &["teacher", "doctor", "nurse", "lawyer", "fisherman", "sailor", "soldier", "writer", "painter",
        "baker", "butcher", "farmer", "blacksmith", "carpenter", "priest", "engineer", "journalist",
        "student", "detective", "waiter", "waitress", "cook", "tailor", "merchant", "librarian", "musician",
        "singer", "actor", "actress", "judge", "pharmacist", "photographer", "gardener", "shepherd",
        "lighthouse keeper", "innkeeper", "midwife", "architect", "professor", "pilot", "mechanic"],
    family: &["mother", "father", "sister", "brother", "daughter", "son", "wife", "husband", "aunt",
        "uncle", "cousin", "grandmother", "grandfather", "niece", "nephew"],
    ones: &["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
        "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"],
    tens: &["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"],
};

#[rustfmt::skip]
static TURKISH: Lists = Lists {
    titles: &["doktor", "dr", "yüzbaşı", "binbaşı", "komiser", "profesör", "kaptan", "kral", "kraliçe",
        "prens", "prenses", "sayın", "hacı", "albay", "teğmen"],
    titles_after: &["bey", "hanım", "efendi", "abi", "ağabey", "abla", "amca", "teyze", "dayı", "hala",
        "usta", "hoca", "kaptan", "paşa", "ağa", "dede", "nine", "reis", "yenge", "enişte"],
    speech: &["dedi", "sordu", "fısıldadı", "bağırdı", "mırıldandı", "ekledi", "diyor", "soruyor",
        "yanıtladı", "cevapladı", "seslendi", "güldü", "haykırdı", "atıldı"],
    acts: &["aç", "ağla", "al", "anlat", "at", "atıl", "atla", "bağır", "bağla", "bak", "başla", "bekle",
        "bırak", "bin", "bul", "buruştur", "çağır", "çal", "çek", "çevir", "çık", "çıkar", "çiz", "çök",
        "çömel", "çöz", "dayan", "de", "dik", "dikil", "dinle", "dokun", "dolaş", "doldur", "doğrul", "dön",
        "dur", "durakla", "düş", "düzelt", "eğil", "ekle", "et", "fırla", "fırlat", "fısılda", "geç", "gel",
        "getir", "gir", "git", "giy", "göm", "göster", "götür", "gül", "gülümse", "haykır", "hıçkır",
        "homurdan", "ısır", "iç", "ilerle", "in", "incele", "indir", "irkil", "it", "izle", "kal", "kaldır",
        "kalk", "kapa", "kapat", "karıştır", "katla", "kavra", "kes", "kıpırda", "kırp", "kıvrıl",
        "kokla", "konuş", "kopar", "koş", "koy", "kucakla", "mırıldan", "oku", "okşa", "onar", "otur",
        "oyna", "öde", "öksür", "öp", "sakla", "salla", "sar", "sarıl", "say", "seslen", "sık", "sıçra",
        "sil", "silk", "sırıt", "sok", "sor", "söyle", "sus", "sür", "sürükle", "süpür", "tak", "taşı",
        "temizle", "tırman", "titre", "topla", "tut", "tükür", "uyan", "uzan", "uzat", "üfle", "ver",
        "vur", "yak", "yakala", "yaklaş", "yanaş", "yanıtla", "yap", "yaslan", "yatır", "yerleş", "yırt",
        "yudumla", "yut", "yutkun", "yürü", "zıpla"],
    nature: &["aç", "al", "at", "bağır", "başla", "bekle", "bırak", "çal", "çek", "çık", "çök", "dayan",
        "de", "doldur", "dön", "dur", "düş", "et", "geç", "gel", "getir", "gir", "git", "göster", "götür",
        "gülümse", "ilerle", "in", "it", "kal", "kapat", "kapa", "kes", "kopar", "okşa", "sakla", "salla",
        "sar", "sus", "sür", "sürükle", "taşı", "temizle", "tırman", "titre", "tut", "uyan", "uzan", "ver",
        "vur", "yak", "yakala", "yaklaş", "yap", "yut", "yürü", "kıpırda"],
    joins: &["ve", "ama", "sonra", "sonunda"],
    far: &["aradı", "yazdı", "öldü", "yoktu", "değildi", "vardı", "kayboldu", "isterdi", "severdi",
        "yaşıyordu", "yaşadı", "çalışıyordu", "idi", "gibiydi", "istiyordu", "seviyordu"],
    memory: &["düşündü", "düşünüyordu", "özledi", "hatırladı", "anımsadı", "hatırlıyordu", "eskiden", "çocukken", "çocukluğunda", "zamanlar",
        "yıllar", "rüyasında", "rüyada", "hayal", "günlüğünde", "mektupta", "mektubunda", "gençliğinde"],
    usual: &["hep", "asla", "hiç", "bazen", "genellikle", "keşke", "eğer", "dün", "yarın", "geçen", "olsa",
        "önceki", "yazları", "kışları"],
    phone: &["telefon", "ahize", "televizyon", "ekran", "radyo", "telsiz"],
    ordinary: &["deniz", "umut", "yağmur", "güneş", "kaya", "barış", "ay", "toprak", "rüzgar", "rüzgâr",
        "bahar", "yaz", "kar", "çiçek", "gül", "lale", "yasemin", "menekşe", "nergis", "zambak", "papatya",
        "defne", "çınar", "ardıç", "fidan", "filiz", "yaprak", "dal", "orman", "pınar", "irmak", "ırmak",
        "nehir", "dere", "derya", "damla", "bulut", "yıldız", "şimşek", "tan", "şafak", "seher", "duman",
        "ateş", "alev", "volkan", "dağ", "tepe", "taş", "demir", "çelik", "altın", "inci", "mercan",
        "elmas", "yakut", "sevgi", "sevda", "aşk", "neşe", "sevinç", "mutlu", "özgür", "savaş", "zafer",
        "devrim", "ümit", "hayal", "arzu", "dilek", "emel", "ceylan", "aslan", "arslan", "kaplan", "kurt",
        "şahin", "doğan", "kartal", "martı", "melek", "ışık", "ada", "ece", "can", "cesur", "onur", "gurur",
        "sinem", "çağlar", "ezgi", "melodi", "poyraz", "meltem", "ekin", "başak", "kılıç", "öz", "öztürk",
        "yavuz", "sakin", "güven", "eylül", "nisan", "ekim"],
    married: &[],
    inside: &[],
    places: &["sokağı", "sokak", "caddesi", "meydanı", "köprüsü", "adası", "limanı", "kalesi", "köyü",
        "koyu", "oteli", "istasyonu", "nehri", "gölü", "dağı", "ormanı", "vadisi", "parkı", "plajı",
        "camii", "camisi", "kilisesi", "sarayı", "kulesi", "şehri", "mahallesi", "tepesi", "çiftliği",
        "hanı", "iskelesi", "burnu", "denizi"],
    never: &["o", "ben", "sen", "biz", "siz", "onlar", "bu", "şu", "bunu", "onu", "evet", "hayır", "peki",
        "tamam", "neden", "niye", "kim", "kimse", "herkes", "hepsi", "biri", "ama", "sonra", "belki",
        "arapça", "rusça", "arap", "yunan", "kürt", "ermeni", "yahudi", "müslüman", "hristiyan", "avrupalı",
        "allah", "tanrı", "pazartesi", "salı", "çarşamba", "perşembe", "cuma", "cumartesi", "pazar",
        "ocak", "şubat", "mart", "nisan", "mayıs", "haziran", "temmuz", "ağustos", "eylül", "ekim", "kasım",
        "aralık", "türkçe", "ingilizce", "fransızca", "almanca", "rumca", "türk", "ingiliz", "fransız",
        "alman", "rum", "rus", "amerikalı", "ramazan", "bayram", "kuran", "bey", "hanım", "efendi", "anne",
        "baba", "abla", "abi", "bölüm", "kısım", "dünya", "ay", "tv", "hanımefendi", "beyefendi"],
    jobs: &["öğretmen", "doktor", "hemşire", "avukat", "balıkçı", "denizci", "asker", "yazar", "ressam",
        "fırıncı", "kasap", "çiftçi", "demirci", "marangoz", "imam", "mühendis", "gazeteci", "öğrenci",
        "dedektif", "garson", "aşçı", "terzi", "tüccar", "kütüphaneci", "müzisyen", "şarkıcı", "oyuncu",
        "yargıç", "hâkim", "eczacı", "fotoğrafçı", "bahçıvan", "çoban", "ebe", "mimar", "profesör", "pilot",
        "tamirci", "polis", "savcı", "bakkal", "berber"],
    family: &["annesi", "babası", "ablası", "ağabeyi", "abisi", "kardeşi", "kızı", "oğlu", "karısı",
        "kocası", "eşi", "teyzesi", "halası", "amcası", "dayısı", "kuzeni", "anneannesi", "babaannesi",
        "dedesi", "yeğeni"],
    ones: &["bir", "iki", "üç", "dört", "beş", "altı", "yedi", "sekiz", "dokuz"],
    tens: &["on", "yirmi", "otuz", "kırk", "elli", "altmış", "yetmiş", "seksen", "doksan"],
};
