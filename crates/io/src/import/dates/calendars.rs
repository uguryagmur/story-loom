//! Months and days in all languages, spelled as in the middle of a sentence.

use super::super::words::fold;
use loom_core::Language;
use std::sync::OnceLock;

pub struct Calendar {
    pub language: Language,
    /// January to December.
    pub months: &'static str,
    /// The same behind the number of a day, where that is another form.
    pub after_day: &'static str,
    /// Sunday to Saturday.
    pub days: &'static str,
    /// Words for day, week and year; `|` parts words of the same meaning.
    pub units: [&'static str; 3],
}

impl Calendar {
    pub fn of(language: Language) -> &'static Calendar {
        CALENDARS.iter().find(|c| c.language == language).unwrap_or(&CALENDARS[0])
    }
    /// `month` counts from 0.
    pub fn month(&self, month: usize, after_day: bool) -> &'static str {
        let list = if after_day && !self.after_day.is_empty() { self.after_day } else { self.months };
        list.split(' ').nth(month).unwrap_or("")
    }
    /// 0 is Sunday.
    pub fn day(&self, day: usize) -> &'static str {
        self.days.split(", ").nth(day).unwrap_or("")
    }
}

/// Names of months in the other languages, folded, with their numbers from 0.
fn months() -> &'static [(String, u32)] {
    static ALL: OnceLock<Vec<(String, u32)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let lists = CALENDARS[1..].iter().flat_map(|c| [c.months, c.after_day]);
        lists
            .filter(|l| !l.is_empty())
            .flat_map(|l| l.split(' ').zip(0..))
            .map(|(m, n)| (fold(m), n))
            .collect()
    })
}
/// The month with exactly this name.
pub fn month(word: &str) -> Option<u32> {
    months().iter().find(|m| m.0 == word).map(|m| m.1)
}
/// The month that begins like this: "févr", "сент".
pub fn shortened_month(word: &str) -> Option<u32> {
    let long = word.chars().count() > 2 && !word.starts_with(|c: char| c.is_ascii_digit());
    let mut found = months().iter().filter(|m| long && m.0.starts_with(word)).map(|m| m.1);
    let first = found.next()?;
    // "cer" can be June or July in Czech.
    found.all(|m| m == first).then_some(first)
}

/// How many days a unit has, or 0 for a year.
pub fn unit(word: &str) -> Option<u32> {
    static ALL: OnceLock<Vec<(String, u32)>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let units = CALENDARS.iter().flat_map(|c| c.units.into_iter().zip([1, 7, 0]));
        units.flat_map(|(list, n)| list.split('|').map(move |w| (fold(w), n))).collect()
    });
    all.iter().find(|u| u.0 == word).map(|u| u.1)
}

#[rustfmt::skip]
const CALENDARS: [Calendar; 24] = [
    Calendar { language: Language::EnglishUs, after_day: "",
        months: "January February March April May June July August September October November December",
        days: "Sunday, Monday, Tuesday, Wednesday, Thursday, Friday, Saturday", units: ["day", "week", "year"] },
    Calendar { language: Language::Turkish, after_day: "",
        months: "Ocak Şubat Mart Nisan Mayıs Haziran Temmuz Ağustos Eylül Ekim Kasım Aralık",
        days: "Pazar, Pazartesi, Salı, Çarşamba, Perşembe, Cuma, Cumartesi", units: ["gün", "hafta", "yıl"] },
    Calendar { language: Language::German, after_day: "",
        months: "Januar Februar März April Mai Juni Juli August September Oktober November Dezember",
        days: "Sonntag, Montag, Dienstag, Mittwoch, Donnerstag, Freitag, Samstag", units: ["Tag", "Woche", "Jahr"] },
    Calendar { language: Language::French, after_day: "",
        months: "janvier février mars avril mai juin juillet août septembre octobre novembre décembre",
        days: "dimanche, lundi, mardi, mercredi, jeudi, vendredi, samedi", units: ["jour", "semaine", "année|an"] },
    Calendar { language: Language::Spanish, after_day: "",
        months: "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre",
        days: "domingo, lunes, martes, miércoles, jueves, viernes, sábado", units: ["día", "semana", "año"] },
    Calendar { language: Language::Portuguese, after_day: "",
        months: "janeiro fevereiro março abril maio junho julho agosto setembro outubro novembro dezembro",
        days: "domingo, segunda-feira, terça-feira, quarta-feira, quinta-feira, sexta-feira, sábado", units: ["dia", "semana", "ano"] },
    Calendar { language: Language::Italian, after_day: "",
        months: "gennaio febbraio marzo aprile maggio giugno luglio agosto settembre ottobre novembre dicembre",
        days: "domenica, lunedì, martedì, mercoledì, giovedì, venerdì, sabato", units: ["giorno", "settimana", "anno"] },
    Calendar { language: Language::Romanian, after_day: "",
        months: "ianuarie februarie martie aprilie mai iunie iulie august septembrie octombrie noiembrie decembrie",
        days: "duminică, luni, marți, miercuri, joi, vineri, sâmbătă", units: ["ziua|zi", "săptămâna|săptămână", "anul|an"] },
    Calendar { language: Language::Dutch, after_day: "",
        months: "januari februari maart april mei juni juli augustus september oktober november december",
        days: "zondag, maandag, dinsdag, woensdag, donderdag, vrijdag, zaterdag", units: ["dag", "week", "jaar"] },
    Calendar { language: Language::Swedish, after_day: "",
        months: "januari februari mars april maj juni juli augusti september oktober november december",
        days: "söndag, måndag, tisdag, onsdag, torsdag, fredag, lördag", units: ["dag", "vecka", "år"] },
    Calendar { language: Language::Norwegian, after_day: "",
        months: "januar februar mars april mai juni juli august september oktober november desember",
        days: "søndag, mandag, tirsdag, onsdag, torsdag, fredag, lørdag", units: ["dag", "uke", "år"] },
    Calendar { language: Language::Finnish,
        months: "tammikuu helmikuu maaliskuu huhtikuu toukokuu kesäkuu heinäkuu elokuu syyskuu lokakuu marraskuu joulukuu",
        after_day: "tammikuuta helmikuuta maaliskuuta huhtikuuta toukokuuta kesäkuuta heinäkuuta elokuuta syyskuuta lokakuuta marraskuuta joulukuuta",
        days: "sunnuntai, maanantai, tiistai, keskiviikko, torstai, perjantai, lauantai", units: ["päivä", "viikko", "vuosi"] },
    Calendar { language: Language::Polish,
        months: "styczeń luty marzec kwiecień maj czerwiec lipiec sierpień wrzesień październik listopad grudzień",
        after_day: "stycznia lutego marca kwietnia maja czerwca lipca sierpnia września października listopada grudnia",
        days: "niedziela, poniedziałek, wtorek, środa, czwartek, piątek, sobota", units: ["dzień", "tydzień", "rok"] },
    Calendar { language: Language::Czech,
        months: "leden únor březen duben květen červen červenec srpen září říjen listopad prosinec",
        after_day: "ledna února března dubna května června července srpna září října listopadu prosince",
        days: "neděle, pondělí, úterý, středa, čtvrtek, pátek, sobota", units: ["den", "týden", "rok"] },
    Calendar { language: Language::Indonesian, after_day: "",
        months: "Januari Februari Maret April Mei Juni Juli Agustus September Oktober November Desember",
        days: "Minggu, Senin, Selasa, Rabu, Kamis, Jumat, Sabtu", units: ["hari", "minggu", "tahun"] },
    Calendar { language: Language::Vietnamese, after_day: "",
        months: "tháng\u{a0}1 tháng\u{a0}2 tháng\u{a0}3 tháng\u{a0}4 tháng\u{a0}5 tháng\u{a0}6 tháng\u{a0}7 tháng\u{a0}8 tháng\u{a0}9 tháng\u{a0}10 tháng\u{a0}11 tháng\u{a0}12",
        days: "Chủ Nhật, Thứ Hai, Thứ Ba, Thứ Tư, Thứ Năm, Thứ Sáu, Thứ Bảy", units: ["ngày", "tuần", "năm"] },
    Calendar { language: Language::Greek,
        months: "Ιανουάριος Φεβρουάριος Μάρτιος Απρίλιος Μάιος Ιούνιος Ιούλιος Αύγουστος Σεπτέμβριος Οκτώβριος Νοέμβριος Δεκέμβριος",
        after_day: "Ιανουαρίου Φεβρουαρίου Μαρτίου Απριλίου Μαΐου Ιουνίου Ιουλίου Αυγούστου Σεπτεμβρίου Οκτωβρίου Νοεμβρίου Δεκεμβρίου",
        days: "Κυριακή, Δευτέρα, Τρίτη, Τετάρτη, Πέμπτη, Παρασκευή, Σάββατο", units: ["ημέρα|μέρα", "εβδομάδα", "έτος|χρόνος"] },
    Calendar { language: Language::Russian,
        months: "январь февраль март апрель май июнь июль август сентябрь октябрь ноябрь декабрь",
        after_day: "января февраля марта апреля мая июня июля августа сентября октября ноября декабря",
        days: "воскресенье, понедельник, вторник, среда, четверг, пятница, суббота", units: ["день", "неделя", "год"] },
    Calendar { language: Language::Ukrainian,
        months: "січень лютий березень квітень травень червень липень серпень вересень жовтень листопад грудень",
        after_day: "січня лютого березня квітня травня червня липня серпня вересня жовтня листопада грудня",
        days: "неділя, понеділок, вівторок, середа, четвер, п’ятниця, субота", units: ["день", "тиждень", "рік"] },
    Calendar { language: Language::Arabic, after_day: "",
        months: "يناير فبراير مارس أبريل مايو يونيو يوليو أغسطس سبتمبر أكتوبر نوفمبر ديسمبر",
        days: "الأحد, الاثنين, الثلاثاء, الأربعاء, الخميس, الجمعة, السبت", units: ["اليوم|يوم", "الأسبوع|أسبوع", "السنة|سنة|العام|عام"] },
    Calendar { language: Language::Hindi, after_day: "",
        months: "जनवरी फ़रवरी मार्च अप्रैल मई जून जुलाई अगस्त सितंबर अक्टूबर नवंबर दिसंबर",
        days: "रविवार, सोमवार, मंगलवार, बुधवार, गुरुवार, शुक्रवार, शनिवार", units: ["दिन", "सप्ताह|हफ़्ता", "साल|वर्ष"] },
    Calendar { language: Language::Korean, after_day: "",
        months: "1월 2월 3월 4월 5월 6월 7월 8월 9월 10월 11월 12월",
        days: "일요일, 월요일, 화요일, 수요일, 목요일, 금요일, 토요일", units: ["일", "주", "년"] },
    Calendar { language: Language::Japanese, after_day: "",
        months: "1月 2月 3月 4月 5月 6月 7月 8月 9月 10月 11月 12月",
        days: "日曜日, 月曜日, 火曜日, 水曜日, 木曜日, 金曜日, 土曜日", units: ["日", "週", "年"] },
    Calendar { language: Language::Chinese, after_day: "",
        months: "一月 二月 三月 四月 五月 六月 七月 八月 九月 十月 十一月 十二月",
        days: "星期日, 星期一, 星期二, 星期三, 星期四, 星期五, 星期六", units: ["天", "周", "年"] },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_calendar_misses_a_month_or_a_day() {
        for c in &CALENDARS {
            let forms = [c.months, c.after_day].map(|l| l.split(' ').count());
            assert!(forms == [12, 1] || forms == [12, 12], "{:?}", c.language);
            assert_eq!(c.days.split(", ").count(), 7, "{:?}", c.language);
        }
        assert_eq!(CALENDARS.len() + 1, Language::ALL.len());
        assert_eq!((month("cerven"), month("cervenec"), shortened_month("cerv")), (Some(5), Some(6), None));
    }
}
