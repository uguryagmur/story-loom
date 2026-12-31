//! The words that divide a book in the languages other than English and Turkish.
//!
//! In a list, `,` parts the numbers from one on and `|` words of the same meaning. `~` stands for
//! any of the `endings`. Spelled as in the language; accents and case do not matter when reading,
//! except for words with `=`, which would be something else without them.

pub struct Words {
    pub chapter: &'static str,
    pub part: &'static str,
    pub scene: &'static str,
    /// A chapter known by its name, also with a title behind it.
    pub named: &'static str,
    /// The same, but only if there is nothing else in the line.
    pub alone: &'static str,
    /// One to nineteen, and the tens from twenty on.
    pub numbers: [&'static str; 2],
    pub ordinals: [&'static str; 2],
    pub endings: &'static str,
    /// What stands between twenty and one.
    pub joints: &'static [&'static str],
    /// Between one and twenty, where the small number comes first.
    pub turned: Option<&'static str>,
}

/// Counted after a number, so that "Chapter One Day" and "Part 2 Years Later" stay whole: after
/// one, and after the others. Turkish counts with the same word.
pub const MEASURES: [&str; 2] = [
    "day night morning evening hour minute second week month year hundred thousand million more last \
     man woman step way tag nacht stunde woche monat jahr jour nuit heure semaine mois an cent mille dia \
     noche noite hora semana mes ano cien cento mil giorno notte ora settimana mese anno dag uur maand \
     jaar natt time timme uke vecka måned månad år zi noapte oră săptămână lună an den noc hodina rok \
     dzień godzina tydzień miesiąc päivä yö tunti viikko kuukausi vuosi день ночь час неделя месяц год \
     ніч година тиждень рік ημέρα μέρα νύχτα ώρα χρόνος gün gece saat dakika hafta ay yıl yüz bin milyon \
     kişi kadın adam kez kere adım",
    "days nights hours minutes seconds weeks months years hundred thousand million more men women people \
     steps ways of tage nächte stunden wochen monate jahre jours nuits heures semaines mois ans días dias \
     noches noites horas semanas meses años anos giorni notti ore settimane mesi anni dagen nachten uur \
     weken maanden jaar dagar nätter timmar veckor månader år dager netter timer uker måneder zile nopți \
     săptămâni luni ani dny dní noci hodiny hodin roky let dni godziny godzin lata lat tygodnie miesiące \
     päivää yötä tuntia viikkoa kuukautta vuotta дня дней ночи ночей часа часов недели недель месяца \
     месяцев года лет дні днів ночей години годин тижні тижнів роки років ημέρες μέρες νύχτες ώρες \
     χρόνια hari malam jam minggu bulan tahun ngày đêm giờ tuần tháng năm أيام ليال ساعات أسابيع أشهر \
     سنوات दिन रात घंटे हफ्ते महीने साल gün gece saat dakika hafta ay yıl yüz bin milyon kişi kadın adam \
     kez kere adım",
];

#[rustfmt::skip]
pub const LANGUAGES: [Words; 20] = [
    // German
    Words {
        chapter: "Kapitel Kap.", part: "Teil Buch", scene: "Szene",
        named: "Prolog|Epilog|Zwischenspiel|Interludium",
        alone: "Vorwort|Nachwort|Einleitung|Danksagung|Danksagungen|Anmerkung des Autors|Anmerkung der Autorin|Letztes Kapitel",
        numbers: ["eins|ein, zwei, drei, vier, fünf, sechs, sieben, acht, neun, zehn, elf, zwölf, dreizehn, vierzehn, fünfzehn, sechzehn, siebzehn, achtzehn, neunzehn",
            "zwanzig, dreißig, vierzig, fünfzig, sechzig, siebzig, achtzig, neunzig"],
        ordinals: ["erst~, zweit~, dritt~, viert~, fünft~, sechst~, siebt~|siebent~, acht~, neunt~, zehnt~, elft~, zwölft~, dreizehnt~, vierzehnt~, fünfzehnt~, sechzehnt~, siebzehnt~, achtzehnt~, neunzehnt~",
            "zwanzigst~, dreißigst~, vierzigst~, fünfzigst~"],
        endings: "es er e en", joints: &[], turned: Some("und"),
    },
    // French
    Words {
        chapter: "Chapitre", part: "Partie Livre Tome", scene: "=Scène",
        named: "Prologue|Épilogue|Interlude|Intermède",
        alone: "Préface|Avant-propos|Postface|Introduction|Remerciements|Note de l'auteur|Note de l'autrice|Dernier chapitre",
        numbers: ["un|une, deux, trois, quatre, cinq, six, sept, huit, neuf, dix, onze, douze, treize, quatorze, quinze, seize, dix-sept, dix-huit, dix-neuf",
            "vingt, trente, quarante, cinquante, soixante"],
        ordinals: ["premier|première|unième, deuxième|second|seconde, troisième, quatrième, cinquième, sixième, septième, huitième, neuvième, dixième, onzième, douzième, treizième, quatorzième, quinzième, seizième, dix-septième, dix-huitième, dix-neuvième",
            "vingtième, trentième, quarantième, cinquantième"],
        endings: "", joints: &[" ", " et "], turned: None,
    },
    // Spanish
    Words {
        chapter: "Capítulo Cap.", part: "Parte Libro Tomo", scene: "Escena",
        named: "Prólogo|Epílogo|Interludio",
        alone: "Prefacio|Introducción|Posfacio|Agradecimientos|Nota del autor|Nota de la autora|Último capítulo",
        numbers: ["uno|un|una, dos, tres, cuatro, cinco, seis, siete, ocho, nueve, diez, once, doce, trece, catorce, quince, dieciséis, diecisiete, dieciocho, diecinueve",
            "veinte|veinti, treinta, cuarenta, cincuenta, sesenta, setenta, ochenta, noventa"],
        ordinals: ["primer|primer~, segund~, tercer|tercer~, cuart~, quint~, sext~, séptim~, octav~, noven~, décim~, undécim~|decimoprimer~, duodécim~|decimosegund~, decimotercer|decimotercer~, decimocuart~, decimoquint~, decimosext~, decimoséptim~, decimoctav~, decimonoven~",
            "vigésim~, trigésim~, cuadragésim~, quincuagésim~"],
        endings: "o a", joints: &["", " y ", " "], turned: None,
    },
    // Portuguese
    Words {
        chapter: "Capítulo Cap.", part: "Parte Livro Tomo", scene: "Cena",
        named: "Prólogo|Epílogo|Interlúdio",
        alone: "Prefácio|Introdução|Posfácio|Agradecimentos|Nota do autor|Nota da autora|Último capítulo",
        numbers: ["um|uma, dois|duas, três, quatro, cinco, seis, sete, oito, nove, dez, onze, doze, treze, catorze|quatorze, quinze, dezesseis|dezasseis, dezessete|dezassete, dezoito, dezenove|dezanove",
            "vinte, trinta, quarenta, cinquenta, sessenta, setenta, oitenta, noventa"],
        ordinals: ["primeir~, segund~, terceir~, quart~, quint~, sext~, sétim~, oitav~, non~, décim~, décim~ primeir~, décim~ segund~, décim~ terceir~, décim~ quart~, décim~ quint~, décim~ sext~, décim~ sétim~, décim~ oitav~, décim~ non~",
            "vigésim~, trigésim~, quadragésim~, quinquagésim~"],
        endings: "o a", joints: &[" e ", " "], turned: None,
    },
    // Italian
    Words {
        chapter: "Capitolo Cap.", part: "Parte Libro Tomo", scene: "Scena",
        named: "Prologo|Epilogo|Interludio",
        alone: "Prefazione|Introduzione|Postfazione|Ringraziamenti|Nota dell'autore|Nota dell'autrice|Ultimo capitolo",
        numbers: ["uno|un, due, tre, quattro, cinque, sei, sette, otto, nove, dieci, undici, dodici, tredici, quattordici, quindici, sedici, diciassette, diciotto, diciannove",
            "venti|vent, trenta|trent, quaranta|quarant, cinquanta|cinquant"],
        ordinals: ["prim~, second~, terz~, quart~, quint~, sest~, settim~, ottav~, non~, decim~, undicesim~, dodicesim~, tredicesim~, quattordicesim~, quindicesim~, sedicesim~, diciassettesim~, diciottesim~, diciannovesim~",
            "ventesim~, trentesim~, quarantesim~, cinquantesim~"],
        endings: "o a", joints: &[""], turned: None,
    },
    // Romanian
    Words {
        chapter: "Capitolul Capitol Cap.", part: "Partea Parte Cartea Volumul", scene: "Scena",
        named: "Prolog|Epilog|Interludiu",
        alone: "Prefață|Cuvânt înainte|Introducere|Postfață|Mulțumiri|Nota autorului|Nota autoarei|Ultimul capitol",
        numbers: ["unu|un|una, doi|două, trei, patru, cinci, șase, șapte, opt, nouă, zece, unsprezece, doisprezece|douăsprezece, treisprezece, paisprezece, cincisprezece, șaisprezece, șaptesprezece, optsprezece, nouăsprezece",
            "douăzeci, treizeci, patruzeci, cincizeci"],
        ordinals: ["întâi|întâia|primul|prima, al doilea|a doua, al treilea|a treia, al patrulea|a patra, al cincilea|a cincea, al șaselea|a șasea, al șaptelea|a șaptea, al optulea|a opta, al nouălea|a noua, al zecelea|a zecea, al unsprezecelea, al doisprezecelea, al treisprezecelea, al paisprezecelea, al cincisprezecelea, al șaisprezecelea, al șaptesprezecelea, al optsprezecelea, al nouăsprezecelea",
            "al douăzecilea, al treizecilea, al patruzecilea, al cincizecilea"],
        endings: "", joints: &[" și "], turned: None,
    },
    // Dutch
    Words {
        chapter: "Hoofdstuk Hfst.", part: "Deel Boek", scene: "=Scène",
        named: "Proloog|Epiloog|Intermezzo|Tussenspel",
        alone: "Voorwoord|Nawoord|Inleiding|Dankwoord|Noot van de auteur|Laatste hoofdstuk",
        numbers: ["een|één, twee, drie, vier, vijf, zes, zeven, acht, negen, tien, elf, twaalf, dertien, veertien, vijftien, zestien, zeventien, achttien, negentien",
            "twintig, dertig, veertig, vijftig, zestig, zeventig, tachtig, negentig"],
        ordinals: ["eerste, tweede, derde, vierde, vijfde, zesde, zevende, achtste, negende, tiende, elfde, twaalfde, dertiende, veertiende, vijftiende, zestiende, zeventiende, achttiende, negentiende",
            "twintigste, dertigste, veertigste, vijftigste"],
        endings: "", joints: &[], turned: Some("en"),
    },
    // Swedish
    Words {
        chapter: "Kapitel Kapitlet Kap.", part: "Del Delen Bok Boken", scene: "Scen",
        named: "Prolog|Epilog|Mellanspel",
        alone: "Förord|Efterord|Inledning|Tack|Författarens tack|Författarens anmärkning|Sista kapitlet",
        numbers: ["ett|en, två, tre, fyra, fem, sex, sju, åtta, nio, tio, elva, tolv, tretton, fjorton, femton, sexton, sjutton, arton, nitton",
            "tjugo, trettio, fyrtio, femtio, sextio, sjuttio, åttio, nittio"],
        ordinals: ["första, andra, tredje, fjärde, femte, sjätte, sjunde, åttonde, nionde, tionde, elfte, tolfte, trettonde, fjortonde, femtonde, sextonde, sjuttonde, artonde, nittonde",
            "tjugonde, trettionde, fyrtionde, femtionde"],
        endings: "", joints: &[""], turned: None,
    },
    // Norwegian
    Words {
        chapter: "Kapittel Kapitlet Kap.", part: "Del Delen Bok Boken", scene: "Scenen",
        named: "Prolog|Epilog|Mellomspill",
        alone: "Forord|Etterord|Innledning|Takk|Forfatterens takk|Forfatterens merknad|Siste kapittel",
        numbers: ["en|ett|én, to, tre, fire, fem, seks, sju|syv, åtte, ni, ti, elleve, tolv, tretten, fjorten, femten, seksten, sytten, atten, nitten",
            "tjue|tyve, tretti, førti, femti, seksti, sytti, åtti, nitti"],
        ordinals: ["første, andre|annet, tredje, fjerde, femte, sjette, sjuende|syvende, åttende, niende, tiende, ellevte, tolvte, trettende, fjortende, femtende, sekstende, syttende, attende, nittende",
            "tjuende|tyvende, trettiende, førtiende, femtiende"],
        endings: "", joints: &[""], turned: None,
    },
    // Finnish
    Words {
        chapter: "Luku", part: "Osa Kirja", scene: "Kohtaus",
        named: "Prologi|Epilogi|Välinäytös",
        alone: "Esipuhe|Jälkisanat|Johdanto|Kiitokset|Kirjailijan huomautus|Viimeinen luku",
        numbers: ["yksi, kaksi, kolme, neljä, viisi, kuusi, seitsemän, kahdeksan, yhdeksän, kymmenen, yksitoista, kaksitoista, kolmetoista, neljätoista, viisitoista, kuusitoista, seitsemäntoista, kahdeksantoista, yhdeksäntoista",
            "kaksikymmentä, kolmekymmentä, neljäkymmentä, viisikymmentä"],
        ordinals: ["ensimmäinen, toinen, kolmas, neljäs, viides, kuudes, seitsemäs, kahdeksas, yhdeksäs, kymmenes, yhdestoista, kahdestoista, kolmastoista, neljästoista, viidestoista, kuudestoista, seitsemästoista, kahdeksastoista, yhdeksästoista",
            "kahdeskymmenes, kolmaskymmenes, neljäskymmenes, viideskymmenes"],
        endings: "", joints: &[""], turned: None,
    },
    // Polish
    Words {
        chapter: "Rozdział Rozdz.", part: "Część Księga", scene: "Scena",
        named: "Prolog|Epilog|Interludium|Intermezzo",
        alone: "Przedmowa|Wstęp|Posłowie|Podziękowania|Od autora|Od autorki|Ostatni rozdział",
        numbers: ["jeden|jedna, dwa|dwie, trzy, cztery, pięć, sześć, siedem, osiem, dziewięć, dziesięć, jedenaście, dwanaście, trzynaście, czternaście, piętnaście, szesnaście, siedemnaście, osiemnaście, dziewiętnaście",
            "dwadzieścia, trzydzieści, czterdzieści, pięćdziesiąt"],
        ordinals: ["pierwsz~, drug~, trzec~|trzeci, czwart~, piąt~, szóst~, siódm~, ósm~, dziewiąt~, dziesiąt~, jedenast~, dwunast~, trzynast~, czternast~, piętnast~, szesnast~, siedemnast~, osiemnast~, dziewiętnast~",
            "dwudziest~, trzydziest~, czterdziest~, pięćdziesiąt~"],
        endings: "y a i ia", joints: &[" "], turned: None,
    },
    // Czech
    Words {
        chapter: "Kapitola Kap.", part: "=Část =Díl Kniha", scene: "Scéna",
        named: "Prolog|Epilog|Mezihra",
        alone: "Předmluva|Úvod|Doslov|Poděkování|Poznámka autora|Poznámka autorky|Poslední kapitola",
        numbers: ["jedna|jeden|jedno, dva|dvě, tři, čtyři, pět, šest, sedm, osm, devět, deset, jedenáct, dvanáct, třináct, čtrnáct, patnáct, šestnáct, sedmnáct, osmnáct, devatenáct",
            "dvacet, třicet, čtyřicet, padesát"],
        ordinals: ["prvn~, druh~, třet~, čtvrt~, pát~, šest~, sedm~, osm~, devát~, desát~, jedenáct~, dvanáct~, třináct~, čtrnáct~, patnáct~, šestnáct~, sedmnáct~, osmnáct~, devatenáct~",
            "dvacát~, třicát~, čtyřicát~, padesát~"],
        endings: "á ý é í", joints: &[" "], turned: None,
    },
    // Indonesian
    Words {
        chapter: "Bab", part: "Bagian Buku Jilid", scene: "Adegan",
        named: "Prolog|Epilog|Interlud",
        alone: "Kata pengantar|Pendahuluan|Penutup|Ucapan terima kasih|Catatan penulis|Bab terakhir",
        numbers: ["satu, dua, tiga, empat, lima, enam, tujuh, delapan, sembilan, sepuluh, sebelas, dua belas, tiga belas, empat belas, lima belas, enam belas, tujuh belas, delapan belas, sembilan belas",
            "dua puluh, tiga puluh, empat puluh, lima puluh"],
        ordinals: ["pertama|kesatu, kedua, ketiga, keempat, kelima, keenam, ketujuh, kedelapan, kesembilan, kesepuluh, kesebelas, kedua belas, ketiga belas, keempat belas, kelima belas, keenam belas, ketujuh belas, kedelapan belas, kesembilan belas",
            "kedua puluh, ketiga puluh, keempat puluh, kelima puluh"],
        endings: "", joints: &[" "], turned: None,
    },
    // Vietnamese
    Words {
        chapter: "=Chương", part: "=Phần =Quyển =Tập", scene: "=Cảnh",
        named: "",
        alone: "Mở đầu|Lời mở đầu|Lời nói đầu|Lời tựa|Phần mở đầu|Phần kết|Lời kết|Ngoại truyện|Lời cảm ơn|Lời tác giả|Chương cuối",
        numbers: ["một|mốt, hai, ba, bốn|tư, năm|lăm, sáu, bảy|bẩy, tám, chín, mười, mười một, mười hai, mười ba, mười bốn, mười lăm, mười sáu, mười bảy, mười tám, mười chín",
            "hai mươi, ba mươi, bốn mươi, năm mươi"],
        ordinals: ["thứ nhất|nhất, thứ hai|nhì, thứ ba, thứ tư, thứ năm, thứ sáu, thứ bảy, thứ tám, thứ chín, thứ mười, thứ mười một, thứ mười hai, thứ mười ba, thứ mười bốn, thứ mười lăm, thứ mười sáu, thứ mười bảy, thứ mười tám, thứ mười chín",
            "thứ hai mươi, thứ ba mươi, thứ bốn mươi, thứ năm mươi"],
        endings: "", joints: &[" "], turned: None,
    },
    // Greek
    Words {
        chapter: "Κεφάλαιο Κεφ.", part: "Μέρος Βιβλίο Τόμος", scene: "Σκηνή",
        named: "Πρόλογος|Επίλογος|Ιντερλούδιο|Ιντερμέδιο",
        alone: "Εισαγωγή|Ευχαριστίες|Επίμετρο|Σημείωμα του συγγραφέα|Σημείωμα της συγγραφέως|Τελευταίο κεφάλαιο",
        numbers: ["ένα|ένας, δύο|δυο, τρία, τέσσερα, πέντε, έξι, επτά|εφτά, οκτώ|οχτώ, εννέα|εννιά, δέκα, έντεκα|ένδεκα, δώδεκα, δεκατρία, δεκατέσσερα, δεκαπέντε, δεκαέξι|δεκάξι, δεκαεπτά|δεκαεφτά, δεκαοκτώ|δεκαοχτώ, δεκαεννέα|δεκαεννιά",
            "είκοσι, τριάντα, σαράντα, πενήντα"],
        ordinals: ["πρώτ~, δεύτερ~, τρίτ~, τέταρτ~, πέμπτ~, έκτ~, έβδομ~, όγδο~, ένατ~, δέκατ~, ενδέκατ~, δωδέκατ~, δέκατ~ τρίτ~, δέκατ~ τέταρτ~, δέκατ~ πέμπτ~, δέκατ~ έκτ~, δέκατ~ έβδομ~, δέκατ~ όγδο~, δέκατ~ ένατ~",
            "εικοστ~, τριακοστ~, τεσσαρακοστ~, πεντηκοστ~"],
        endings: "ο ος η", joints: &[" "], turned: None,
    },
    // Russian
    Words {
        chapter: "Глава Гл.", part: "Часть Книга Том", scene: "Сцена",
        named: "Пролог|Эпилог|Интерлюдия|Интермедия",
        alone: "Предисловие|Введение|Вступление|Послесловие|Благодарности|От автора|Последняя глава",
        numbers: ["один|одна, два|две, три, четыре, пять, шесть, семь, восемь, девять, десять, одиннадцать, двенадцать, тринадцать, четырнадцать, пятнадцать, шестнадцать, семнадцать, восемнадцать, девятнадцать",
            "двадцать, тридцать, сорок, пятьдесят"],
        ordinals: ["перв~, втор~, трет~, четверт~, пят~, шест~, седьм~, восьм~, девят~, десят~, одиннадцат~, двенадцат~, тринадцат~, четырнадцат~, пятнадцат~, шестнадцат~, семнадцат~, восемнадцат~, девятнадцат~",
            "двадцат~, тридцат~, сороков~, пятидесят~"],
        endings: "ая ый ое ой ий ья ье", joints: &[" "], turned: None,
    },
    // Ukrainian
    Words {
        chapter: "Розділ Глава", part: "Частина Книга Том", scene: "Сцена",
        named: "Пролог|Епілог|Інтерлюдія|Інтермедія",
        alone: "Передмова|Вступ|Післямова|Подяки|Подяка|Від автора|Від авторки|Останній розділ",
        numbers: ["один|одна, два|дві, три, чотири, п'ять|пять, шість, сім, вісім, дев'ять|девять, десять, одинадцять, дванадцять, тринадцять, чотирнадцять, п'ятнадцять|пятнадцять, шістнадцять, сімнадцять, вісімнадцять, дев'ятнадцять|девятнадцять",
            "двадцять, тридцять, сорок, п'ятдесят|пятдесят"],
        ordinals: ["перш~, друг~, трет~, четверт~, п'ят~|пят~, шост~, сьом~, восьм~, дев'ят~|девят~, десят~, одинадцят~, дванадцят~, тринадцят~, чотирнадцят~, п'ятнадцят~|пятнадцят~, шістнадцят~, сімнадцят~, вісімнадцят~, дев'ятнадцят~|девятнадцят~",
            "двадцят~, тридцят~, сороков~, п'ятдесят~|пятдесят~"],
        endings: "ий а е ій я є", joints: &[" "], turned: None,
    },
    // Arabic
    Words {
        chapter: "الفصل فصل الباب", part: "الجزء جزء القسم الكتاب المجلد", scene: "المشهد مشهد",
        named: "",
        alone: "مقدمة|المقدمة|تمهيد|استهلال|تقديم|خاتمة|الخاتمة|شكر وتقدير|كلمة شكر|كلمة المؤلف|كلمة المؤلفة|الفصل الأخير",
        numbers: ["واحد|واحدة, اثنان|اثنين, ثلاثة|ثلاث, أربعة|أربع, خمسة|خمس, ستة|ست, سبعة|سبع, ثمانية|ثمان|ثماني, تسعة|تسع, عشرة|عشر, أحد عشر, اثنا عشر, ثلاثة عشر, أربعة عشر, خمسة عشر, ستة عشر, سبعة عشر, ثمانية عشر, تسعة عشر",
            "عشرون|عشرين, ثلاثون|ثلاثين, أربعون|أربعين, خمسون|خمسين"],
        ordinals: ["الأول|الأولى|الحادي|الحادية, الثاني|الثانية, الثالث|الثالثة, الرابع|الرابعة, الخامس|الخامسة, السادس|السادسة, السابع|السابعة, الثامن|الثامنة, التاسع|التاسعة, العاشر|العاشرة, الحادي عشر, الثاني عشر, الثالث عشر, الرابع عشر, الخامس عشر, السادس عشر, السابع عشر, الثامن عشر, التاسع عشر",
            "العشرون|العشرين, الثلاثون|الثلاثين, الأربعون|الأربعين, الخمسون|الخمسين"],
        endings: "", joints: &[], turned: Some(" و"),
    },
    // Hindi
    Words {
        chapter: "अध्याय परिच्छेद", part: "भाग खंड खण्ड", scene: "दृश्य",
        named: "प्रस्तावना|उपसंहार|प्रोलॉग|एपिलॉग",
        alone: "भूमिका|आमुख|प्राक्कथन|आभार|लेखक की ओर से|लेखिका की ओर से|अंतिम अध्याय",
        numbers: ["एक, दो, तीन, चार, पाँच|पांच, छह|छः|छ, सात, आठ, नौ, दस, ग्यारह, बारह, तेरह, चौदह, पंद्रह|पन्द्रह, सोलह, सत्रह, अठारह, उन्नीस",
            "बीस, तीस, चालीस, पचास"],
        ordinals: ["पहला|पहली|प्रथम, दूसरा|दूसरी|द्वितीय, तीसरा|तीसरी|तृतीय, चौथा|चौथी|चतुर्थ, पाँचव~|पंचम, छठा|छठी|छठवाँ|षष्ठ, सातव~|सप्तम, आठव~|अष्टम, नौव~|नवम, दसव~|दशम, ग्यारहव~, बारहव~, तेरहव~, चौदहव~, पंद्रहव~|पन्द्रहव~, सोलहव~, सत्रहव~, अठारहव~, उन्नीसव~",
            "बीसव~, तीसव~, चालीसव~, पचासव~"],
        endings: "ाँ ां ीं ा", joints: &[], turned: None,
    },
    // Korean
    Words {
        chapter: "챕터 장", part: "파트", scene: "장면 씬",
        named: "프롤로그|에필로그|막간",
        alone: "서문|머리말|들어가며|후기|맺음말|나가며|작가의 말|감사의 말|외전|번외|마지막 장",
        numbers: ["하나|일, 둘|이, 셋|삼, 넷|사, 다섯|오, 여섯|육, 일곱|칠, 여덟|팔, 아홉|구, 열|십, 열하나|십일, 열둘|십이, 열셋|십삼, 열넷|십사, 열다섯|십오, 열여섯|십육, 열일곱|십칠, 열여덟|십팔, 열아홉|십구",
            "스물|이십, 서른|삼십, 마흔|사십, 쉰|오십"],
        ordinals: ["첫|첫째|첫 번째, 둘째|두 번째, 셋째|세 번째, 넷째|네 번째, 다섯째|다섯 번째, 여섯째|여섯 번째, 일곱째|일곱 번째, 여덟째|여덟 번째, 아홉째|아홉 번째, 열째|열 번째",
            ""],
        endings: "", joints: &[""], turned: None,
    },
];
