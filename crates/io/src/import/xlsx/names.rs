//! What authors write above the columns of their tables, in the languages other than English and
//! Turkish. `|` parts words of the same meaning; accents and case do not matter.

use super::super::words::{fold, tokens};
use super::{Column, Target, plain};
use loom_core::{Language, SheetKind};
use std::{collections::HashMap, sync::OnceLock};

struct Names {
    language: Language,
    name: &'static str,
    surname: &'static str,
    /// Also the names of worksheets with characters.
    characters: &'static str,
    scene: &'static str,
    chapter: &'static str,
    summary: &'static str,
    notes: &'static str,
    when: &'static str,
    place: &'static str,
    pov: &'static str,
    plotlines: &'static str,
    keywords: &'static str,
    /// Of a character: fields that keep their name.
    details: &'static str,
}

/// What one word above a column means.
#[derive(Clone, Debug, PartialEq)]
pub enum Meaning {
    Surname,
    Scene,
    Is(Column),
    Detail,
}

impl Meaning {
    pub fn column(&self) -> Option<Column> {
        match self {
            Self::Surname | Self::Scene => Some(Column::Name),
            Self::Is(c) => Some(c.clone()),
            Self::Detail => None,
        }
    }
}

type Words = HashMap<String, Meaning>;

fn dictionaries() -> &'static [(Language, Words)] {
    static ALL: OnceLock<Vec<(Language, Words)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let words = |n: &Names| {
            let mut out = Words::new();
            for (list, meaning) in [
                (n.name, Meaning::Is(Column::Name)),
                (n.surname, Meaning::Surname),
                (n.characters, Meaning::Is(Column::Characters)),
                (n.scene, Meaning::Scene),
                (n.chapter, Meaning::Is(Column::Chapter)),
                (n.summary, Meaning::Is(Column::Summary)),
                (n.notes, Meaning::Is(Column::Notes)),
                (n.when, Meaning::Is(Column::When)),
                (n.place, Meaning::Is(Column::Place)),
                (n.pov, Meaning::Is(Column::Pov)),
                (n.plotlines, Meaning::Is(Column::Plotlines)),
                (n.keywords, Meaning::Is(Column::Keywords)),
                (n.details, Meaning::Detail),
            ] {
                for word in list.split('|') {
                    out.entry(plain(word)).or_insert_with(|| meaning.clone());
                }
            }
            out
        };
        NAMES.iter().map(|n| (n.language, words(n))).collect()
    })
}

/// The language that knows the most of these words, how many, and what each of them means.
pub fn best<'a>(words: impl Iterator<Item = &'a str>) -> Option<(Language, usize, Vec<Option<Meaning>>)> {
    let words: Vec<String> = words.map(plain).collect();
    let mut best: Option<(Language, usize, Vec<Option<Meaning>>)> = None;
    for (language, known) in dictionaries() {
        let hits = words.iter().filter(|w| known.contains_key(*w)).count();
        if hits > best.as_ref().map_or(0, |b| b.1) {
            best = Some((*language, hits, words.iter().map(|w| known.get(w).cloned()).collect()));
        }
    }
    best
}

/// Whether a row names the columns: one word could as well be a person called "Dan".
pub fn names_columns<'a>(row: impl Iterator<Item = &'a str>) -> bool {
    best(row).is_some_and(|(_, hits, meanings)| {
        let sure = |m: &Meaning| {
            use Column::*;
            matches!(m, Meaning::Scene | Meaning::Is(Name | Characters | Chapter))
        };
        hits > 1 || meanings.iter().flatten().any(sure)
    })
}

/// The words that name a worksheet, folded, and what its rows are; the first that fits counts.
fn worksheets() -> &'static [(Target, Vec<String>)] {
    static ALL: OnceLock<Vec<(Target, Vec<String>)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let all = |list: fn(&Names) -> &'static str| NAMES.iter().flat_map(move |n| list(n).split('|'));
        let scenes = all(|n| n.scene).chain(all(|n| n.chapter)).chain(all(|n| n.plotlines));
        vec![
            (Target::Sheets(SheetKind::Character), all(|n| n.characters).map(fold).collect()),
            (Target::Scenes, scenes.map(fold).collect()),
            (Target::Sheets(SheetKind::Place), all(|n| n.place).map(fold).collect()),
            (Target::Sheets(SheetKind::Note), all(|n| n.notes).map(fold).collect()),
        ]
    })
}

/// What the name of a worksheet says about its rows.
pub fn target(name: &str) -> Option<Target> {
    let name = tokens(name).into_iter().map(|t| t.word).collect::<Vec<_>>().join(" ");
    let spaced = format!(" {name} ");
    let fits = |word: &String| {
        // Chinese, Japanese and Korean write "list of persons" as one word.
        let joined = word.chars().count() > 1 && word.chars().all(|c| c >= '\u{1100}');
        if joined { name.contains(word.as_str()) } else { spaced.contains(&format!(" {word} ")) }
    };
    worksheets().iter().find(|(_, words)| words.iter().any(fits)).map(|w| w.0)
}

#[rustfmt::skip]
const NAMES: [Names; 22] = [
    Names {
        language: Language::German,
        name: "Name|Namen|Vorname|Voller Name|Titel|Szenentitel|Ortsname",
        surname: "Nachname|Familienname",
        characters: "Figuren|Figur|Charaktere|Charakter|Personen|Person|Wer",
        scene: "Szene|Szenen",
        chapter: "Kapitel|Kapitelnummer|Kapitel Nr",
        summary: "Zusammenfassung|Beschreibung|Inhalt|Was passiert|Ereignis|Ereignisse|Kurzbeschreibung",
        notes: "Notiz|Notizen|Anmerkung|Anmerkungen|Bemerkung|Bemerkungen|Kommentar|Kommentare|Recherche",
        when: "Datum|Zeit|Wann|Tag|Jahr|Zeitpunkt|Uhrzeit",
        place: "Ort|Orte|Schauplatz|Schauplätze|Wo|Handlungsort|Handlungsorte",
        pov: "Perspektive|Erzähler|Erzählerin|Erzählperspektive|Blickwinkel",
        plotlines: "Handlung|Handlungsstrang|Handlungsstränge|Nebenhandlung|Erzählstrang",
        keywords: "Stichwort|Stichwörter|Stichworte|Schlagwort|Schlagwörter|Thema|Themen|Etikett|Etiketten",
        details: "Alter|Geburtstag|Geburtsdatum|Beruf|Rolle|Geschlecht|Augen|Augenfarbe|Haare|Haarfarbe|Größe|Gewicht|Spitzname|Persönlichkeit|Aussehen|Hintergrund|Vorgeschichte|Ziel|Ziele|Motivation|Ängste|Stärken|Schwächen|Beziehungen|Familie",
    },
    Names {
        language: Language::French,
        name: "Nom|Noms|Prénom|Nom complet|Titre|Titre de la scène|Nom du lieu|Nom du personnage",
        surname: "Nom de famille",
        characters: "Personnages|Personnage|Personnes|Qui",
        scene: "Scène|Scènes",
        chapter: "Chapitre|Chapitres|Numéro de chapitre",
        summary: "Résumé|Description|Synopsis|Ce qui se passe|Événement|Événements",
        notes: "Note|Notes|Remarque|Remarques|Commentaire|Commentaires|Recherches",
        when: "Date|Dates|Temps|Quand|Jour|Année|Heure|Moment",
        place: "Lieu|Lieux|Endroit|Décor|Où",
        pov: "Point de vue|Narrateur|Narratrice",
        plotlines: "Intrigue|Intrigues|Fil narratif|Intrigue secondaire|Arc narratif",
        keywords: "Mot clé|Mots clés|Étiquette|Étiquettes|Thème|Thèmes",
        details: "Âge|Anniversaire|Date de naissance|Métier|Profession|Rôle|Sexe|Genre|Yeux|Couleur des yeux|Cheveux|Couleur des cheveux|Taille|Poids|Surnom|Personnalité|Apparence|Passé|Histoire|But|Buts|Objectif|Objectifs|Motivation|Peurs|Forces|Faiblesses|Relations|Famille",
    },
    Names {
        language: Language::Spanish,
        name: "Nombre|Nombres|Nombre completo|Título|Título de la escena|Nombre del lugar|Nombre del personaje",
        surname: "Apellido|Apellidos",
        characters: "Personajes|Personaje|Personas|Quién|Quiénes",
        scene: "Escena|Escenas",
        chapter: "Capítulo|Capítulos|Número de capítulo",
        summary: "Resumen|Descripción|Sinopsis|Qué pasa|Qué ocurre|Evento|Eventos|Acontecimientos",
        notes: "Nota|Notas|Comentario|Comentarios|Observaciones|Investigación",
        when: "Fecha|Fechas|Tiempo|Cuándo|Día|Año|Hora",
        place: "Lugar|Lugares|Ubicación|Localización|Escenario|Escenarios|Dónde",
        pov: "Punto de vista|Narrador|Narradora",
        plotlines: "Trama|Tramas|Subtrama|Subtramas|Hilo argumental|Línea argumental",
        keywords: "Palabra clave|Palabras clave|Etiqueta|Etiquetas|Tema|Temas",
        details: "Edad|Cumpleaños|Fecha de nacimiento|Ocupación|Profesión|Trabajo|Papel|Rol|Sexo|Género|Ojos|Color de ojos|Pelo|Cabello|Color de pelo|Altura|Estatura|Peso|Apodo|Personalidad|Apariencia|Aspecto|Pasado|Historia|Objetivo|Objetivos|Meta|Metas|Motivación|Miedos|Fortalezas|Debilidades|Relaciones|Familia",
    },
    Names {
        language: Language::Portuguese,
        name: "Nome|Nomes|Nome completo|Título|Título da cena|Nome do lugar|Nome do personagem",
        surname: "Sobrenome|Apelido de família",
        characters: "Personagens|Personagem|Pessoas|Quem",
        scene: "Cena|Cenas",
        chapter: "Capítulo|Capítulos|Número do capítulo",
        summary: "Resumo|Descrição|Sinopse|O que acontece|Acontecimento|Acontecimentos|Evento|Eventos",
        notes: "Nota|Notas|Anotações|Comentário|Comentários|Observações|Pesquisa",
        when: "Data|Datas|Tempo|Quando|Dia|Ano|Hora",
        place: "Lugar|Lugares|Local|Locais|Localização|Cenário|Cenários|Onde",
        pov: "Ponto de vista|Narrador|Narradora",
        plotlines: "Trama|Tramas|Enredo|Subtrama|Linha narrativa",
        keywords: "Palavra chave|Palavras chave|Etiqueta|Etiquetas|Tema|Temas",
        details: "Idade|Aniversário|Data de nascimento|Ocupação|Profissão|Trabalho|Papel|Função|Sexo|Gênero|Olhos|Cor dos olhos|Cabelo|Cor do cabelo|Altura|Peso|Apelido|Personalidade|Aparência|Passado|História|Objetivo|Objetivos|Meta|Metas|Motivação|Medos|Forças|Pontos fortes|Fraquezas|Relações|Relacionamentos|Família",
    },
    Names {
        language: Language::Italian,
        name: "Nome|Nomi|Nome completo|Titolo|Titolo della scena|Nome del luogo|Nome del personaggio",
        surname: "Cognome",
        characters: "Personaggi|Personaggio|Persone|Chi",
        scene: "Scena|Scene",
        chapter: "Capitolo|Capitoli|Numero del capitolo",
        summary: "Riassunto|Descrizione|Sinossi|Cosa succede|Evento|Eventi",
        notes: "Nota|Note|Commento|Commenti|Osservazioni|Ricerca|Ricerche",
        when: "Data|Date|Tempo|Quando|Giorno|Anno|Ora",
        place: "Luogo|Luoghi|Posto|Ambientazione|Dove",
        pov: "Punto di vista|Narratore|Narratrice",
        plotlines: "Trama|Trame|Sottotrama|Sottotrame|Filo narrativo|Linea narrativa",
        keywords: "Parola chiave|Parole chiave|Etichetta|Etichette|Tema|Temi",
        details: "Età|Compleanno|Data di nascita|Occupazione|Professione|Lavoro|Mestiere|Ruolo|Sesso|Genere|Occhi|Colore degli occhi|Capelli|Colore dei capelli|Altezza|Peso|Soprannome|Personalità|Aspetto|Passato|Storia|Obiettivo|Obiettivi|Scopo|Motivazione|Paure|Punti di forza|Debolezze|Relazioni|Famiglia",
    },
    Names {
        language: Language::Romanian,
        name: "Nume|Prenume|Nume complet|Titlu|Titlul scenei|Numele locului|Numele personajului",
        surname: "Nume de familie",
        characters: "Personaje|Personajele|Personaj|Persoane|Cine",
        scene: "Scenă|Scena|Scene",
        chapter: "Capitol|Capitolul|Capitole|Numărul capitolului",
        summary: "Rezumat|Descriere|Sinopsis|Ce se întâmplă|Eveniment|Evenimente",
        notes: "Notă|Note|Notițe|Comentariu|Comentarii|Observații|Cercetare",
        when: "Dată|Data|Timp|Când|Zi|Ziua|An|Anul|Ora",
        place: "Loc|Locul|Locuri|Locație|Locații|Unde",
        pov: "Punct de vedere|Perspectivă|Narator|Naratoare",
        plotlines: "Intrigă|Intrigi|Fir narativ|Fire narative|Acțiune|Subiect",
        keywords: "Cuvânt cheie|Cuvinte cheie|Etichetă|Etichete|Temă|Teme",
        details: "Vârstă|Vârsta|Zi de naștere|Data nașterii|Ocupație|Profesie|Meserie|Rol|Sex|Gen|Ochi|Culoarea ochilor|Păr|Culoarea părului|Înălțime|Greutate|Poreclă|Personalitate|Aspect|Înfățișare|Trecut|Scop|Scopuri|Obiectiv|Obiective|Motivație|Temeri|Puncte forte|Slăbiciuni|Relații|Familie",
    },
    Names {
        language: Language::Dutch,
        name: "Naam|Namen|Voornaam|Volledige naam|Titel|Titel van de scène|Plaatsnaam",
        surname: "Achternaam|Familienaam",
        characters: "Personages|Personage|Personen|Wie",
        scene: "Scène|Scènes",
        chapter: "Hoofdstuk|Hoofdstukken|Hoofdstuknummer",
        summary: "Samenvatting|Beschrijving|Omschrijving|Wat gebeurt er|Gebeurtenis|Gebeurtenissen",
        notes: "Notitie|Notities|Aantekening|Aantekeningen|Opmerking|Opmerkingen|Onderzoek",
        when: "Datum|Tijd|Wanneer|Dag|Jaar|Tijdstip",
        place: "Plaats|Plaatsen|Locatie|Locaties|Plek|Waar",
        pov: "Perspectief|Verteller|Vertelperspectief|Gezichtspunt",
        plotlines: "Verhaallijn|Verhaallijnen|Plotlijn|Plotlijnen|Subplot",
        keywords: "Trefwoord|Trefwoorden|Label|Labels|Thema|Thema's",
        details: "Leeftijd|Verjaardag|Geboortedatum|Beroep|Rol|Geslacht|Ogen|Oogkleur|Haar|Haarkleur|Lengte|Gewicht|Bijnaam|Persoonlijkheid|Uiterlijk|Achtergrond|Doel|Doelen|Motivatie|Angsten|Sterke punten|Zwakke punten|Relaties|Familie",
    },
    Names {
        language: Language::Swedish,
        name: "Namn|Förnamn|Fullständigt namn|Titel|Scentitel|Platsnamn",
        surname: "Efternamn",
        characters: "Karaktärer|Karaktär|Personer|Person|Rollfigurer|Vem|Vilka",
        scene: "Scen|Scener",
        chapter: "Kapitel|Kapitelnummer",
        summary: "Sammanfattning|Beskrivning|Vad händer|Händelse|Händelser",
        notes: "Anteckning|Anteckningar|Kommentar|Kommentarer|Anmärkningar|Efterforskning",
        when: "Datum|Tid|När|Dag|År|Tidpunkt",
        place: "Plats|Platser|Ort|Miljö|Miljöer|Var",
        pov: "Perspektiv|Berättare|Berättarperspektiv",
        plotlines: "Handling|Handlingstråd|Intrig|Intriger|Sidohandling|Berättartråd",
        keywords: "Nyckelord|Etikett|Etiketter|Tema|Teman",
        details: "Ålder|Födelsedag|Födelsedatum|Yrke|Roll|Kön|Ögon|Ögonfärg|Hår|Hårfärg|Längd|Vikt|Smeknamn|Personlighet|Utseende|Bakgrund|Mål|Motivation|Rädslor|Styrkor|Svagheter|Relationer|Familj",
    },
    Names {
        language: Language::Norwegian,
        name: "Navn|Fornavn|Fullt navn|Tittel|Scenetittel|Stedsnavn",
        surname: "Etternavn",
        characters: "Karakterer|Karakter|Personer|Person|Hvem",
        scene: "Scene|Scener",
        chapter: "Kapittel|Kapitler|Kapittelnummer",
        summary: "Sammendrag|Beskrivelse|Hva skjer|Hendelse|Hendelser",
        notes: "Notat|Notater|Kommentar|Kommentarer|Merknader|Research",
        when: "Dato|Tid|Når|Dag|År|Tidspunkt",
        place: "Sted|Steder|Hvor|Plass",
        pov: "Synsvinkel|Forteller|Perspektiv|Fortellerperspektiv",
        plotlines: "Handling|Handlingstråd|Plottlinje|Plottlinjer|Sidehandling",
        keywords: "Stikkord|Nøkkelord|Etikett|Etiketter|Tema|Temaer",
        details: "Alder|Bursdag|Fødselsdag|Fødselsdato|Yrke|Rolle|Kjønn|Øyne|Øyenfarge|Hår|Hårfarge|Høyde|Vekt|Kallenavn|Personlighet|Utseende|Bakgrunn|Mål|Motivasjon|Frykt|Styrker|Svakheter|Relasjoner|Familie",
    },
    Names {
        language: Language::Finnish,
        name: "Nimi|Nimet|Etunimi|Koko nimi|Otsikko|Kohtauksen nimi|Paikan nimi",
        surname: "Sukunimi",
        characters: "Hahmot|Hahmo|Henkilöt|Henkilö|Kuka|Ketkä",
        scene: "Kohtaus|Kohtaukset",
        chapter: "Luku|Luvut|Luvun numero",
        summary: "Tiivistelmä|Yhteenveto|Kuvaus|Mitä tapahtuu|Tapahtuma|Tapahtumat",
        notes: "Muistiinpano|Muistiinpanot|Huomautus|Huomautukset|Huomiot|Kommentti|Kommentit|Taustatyö",
        when: "Päivämäärä|Päiväys|Aika|Milloin|Päivä|Vuosi|Ajankohta",
        place: "Paikka|Paikat|Tapahtumapaikka|Tapahtumapaikat|Missä",
        pov: "Näkökulma|Kertoja|Näkökulmahenkilö",
        plotlines: "Juoni|Juonet|Juonilinja|Juonilinjat|Sivujuoni",
        keywords: "Avainsana|Avainsanat|Tunniste|Tunnisteet|Teema|Teemat",
        details: "Ikä|Syntymäpäivä|Syntymäaika|Ammatti|Rooli|Sukupuoli|Silmät|Silmien väri|Hiukset|Hiusten väri|Pituus|Paino|Lempinimi|Persoonallisuus|Luonne|Ulkonäkö|Tausta|Tavoite|Tavoitteet|Päämäärä|Motivaatio|Pelot|Vahvuudet|Heikkoudet|Suhteet|Perhe",
    },
    Names {
        language: Language::Polish,
        name: "Imię|Imiona|Imię i nazwisko|Nazwa|Tytuł|Tytuł sceny|Nazwa miejsca",
        surname: "Nazwisko",
        characters: "Postacie|Postaci|Postać|Bohaterowie|Bohater|Osoby|Kto",
        scene: "Scena|Sceny",
        chapter: "Rozdział|Rozdziały|Numer rozdziału",
        summary: "Streszczenie|Opis|Co się dzieje|Wydarzenie|Wydarzenia",
        notes: "Notatka|Notatki|Uwaga|Uwagi|Komentarz|Komentarze|Badania",
        when: "Data|Daty|Czas|Kiedy|Dzień|Rok|Godzina",
        place: "Miejsce|Miejsca|Lokalizacja|Lokalizacje|Gdzie",
        pov: "Punkt widzenia|Narrator|Narratorka|Perspektywa",
        plotlines: "Wątek|Wątki|Fabuła|Wątek poboczny",
        keywords: "Słowo kluczowe|Słowa kluczowe|Etykieta|Etykiety|Temat|Tematy|Motyw|Motywy",
        details: "Wiek|Urodziny|Data urodzenia|Zawód|Rola|Płeć|Oczy|Kolor oczu|Włosy|Kolor włosów|Wzrost|Waga|Pseudonim|Przezwisko|Osobowość|Charakter|Wygląd|Przeszłość|Historia|Cel|Cele|Motywacja|Lęki|Mocne strony|Słabości|Słabe strony|Relacje|Rodzina",
    },
    Names {
        language: Language::Czech,
        name: "Jméno|Jména|Křestní jméno|Celé jméno|Název|Název scény|Název místa",
        surname: "Příjmení",
        characters: "Postavy|Postava|Osoby|Osoba|Kdo",
        scene: "Scéna|Scény",
        chapter: "Kapitola|Kapitoly|Číslo kapitoly",
        summary: "Shrnutí|Popis|Obsah|Co se děje|Co se stane|Událost|Události",
        notes: "Poznámka|Poznámky|Komentář|Komentáře|Rešerše",
        when: "Datum|Čas|Kdy|Den|Rok|Hodina",
        place: "Místo|Místa|Lokace|Kde",
        pov: "Úhel pohledu|Vypravěč|Vypravěčka|Perspektiva",
        plotlines: "Zápletka|Zápletky|Dějová linie|Dějové linie|Linie|Děj",
        keywords: "Klíčové slovo|Klíčová slova|Štítek|Štítky|Téma|Témata",
        details: "Věk|Narozeniny|Datum narození|Povolání|Zaměstnání|Role|Pohlaví|Oči|Barva očí|Vlasy|Barva vlasů|Výška|Váha|Přezdívka|Osobnost|Povaha|Vzhled|Minulost|Cíl|Cíle|Motivace|Strachy|Obavy|Silné stránky|Slabé stránky|Vztahy|Rodina",
    },
    Names {
        language: Language::Indonesian,
        name: "Nama|Nama lengkap|Nama depan|Judul|Judul adegan|Nama tempat|Nama tokoh",
        surname: "Nama belakang|Nama keluarga",
        characters: "Tokoh|Karakter|Orang|Siapa|Para tokoh",
        scene: "Adegan",
        chapter: "Bab|Nomor bab",
        summary: "Ringkasan|Deskripsi|Sinopsis|Apa yang terjadi|Peristiwa|Kejadian",
        notes: "Catatan|Komentar|Keterangan|Riset|Penelitian",
        when: "Tanggal|Waktu|Kapan|Hari|Tahun|Jam",
        place: "Tempat|Lokasi|Latar|Di mana",
        pov: "Sudut pandang|Narator|Pencerita",
        plotlines: "Alur|Alur cerita|Plot|Subplot",
        keywords: "Kata kunci|Label|Tema",
        details: "Umur|Usia|Ulang tahun|Tanggal lahir|Pekerjaan|Profesi|Peran|Jenis kelamin|Mata|Warna mata|Rambut|Warna rambut|Tinggi|Tinggi badan|Berat|Berat badan|Nama panggilan|Julukan|Kepribadian|Penampilan|Latar belakang|Tujuan|Motivasi|Ketakutan|Kekuatan|Kelemahan|Hubungan|Keluarga",
    },
    Names {
        language: Language::Vietnamese,
        name: "Tên|Họ tên|Họ và tên|Tên nhân vật|Tiêu đề|Tên cảnh|Tên địa điểm",
        surname: "Họ",
        characters: "Nhân vật|Các nhân vật|Người|Ai",
        scene: "Cảnh|Các cảnh",
        chapter: "Chương|Số chương",
        summary: "Tóm tắt|Mô tả|Nội dung|Chuyện gì xảy ra|Sự kiện",
        notes: "Ghi chú|Bình luận|Nhận xét|Nghiên cứu",
        when: "Ngày|Thời gian|Khi nào|Năm|Giờ|Ngày tháng",
        place: "Địa điểm|Nơi|Nơi chốn|Bối cảnh|Ở đâu",
        pov: "Điểm nhìn|Góc nhìn|Người kể chuyện|Người kể",
        plotlines: "Cốt truyện|Tuyến truyện|Mạch truyện",
        keywords: "Từ khóa|Từ khoá|Nhãn|Thẻ|Chủ đề",
        details: "Tuổi|Ngày sinh|Sinh nhật|Nghề nghiệp|Công việc|Vai trò|Giới tính|Mắt|Màu mắt|Tóc|Màu tóc|Chiều cao|Cân nặng|Biệt danh|Tính cách|Ngoại hình|Quá khứ|Tiểu sử|Mục tiêu|Mục đích|Động lực|Nỗi sợ|Điểm mạnh|Điểm yếu|Quan hệ|Các mối quan hệ|Gia đình",
    },
    Names {
        language: Language::Greek,
        name: "Όνομα|Ονόματα|Ονοματεπώνυμο|Τίτλος|Τίτλος σκηνής|Όνομα τόπου|Όνομα χαρακτήρα",
        surname: "Επώνυμο|Επίθετο",
        characters: "Χαρακτήρες|Χαρακτήρας|Πρόσωπα|Ήρωες|Ποιος|Ποιοι",
        scene: "Σκηνή|Σκηνές",
        chapter: "Κεφάλαιο|Κεφάλαια|Αριθμός κεφαλαίου",
        summary: "Περίληψη|Περιγραφή|Σύνοψη|Τι συμβαίνει|Γεγονός|Γεγονότα",
        notes: "Σημείωση|Σημειώσεις|Σχόλιο|Σχόλια|Παρατηρήσεις|Έρευνα",
        when: "Ημερομηνία|Χρόνος|Πότε|Ημέρα|Μέρα|Έτος|Χρονιά|Ώρα",
        place: "Τόπος|Τόποι|Τοποθεσία|Τοποθεσίες|Μέρος|Μέρη|Πού",
        pov: "Οπτική γωνία|Αφηγητής|Αφηγήτρια",
        plotlines: "Πλοκή|Πλοκές|Υποπλοκή|Ιστορία",
        keywords: "Λέξη κλειδί|Λέξεις κλειδιά|Ετικέτα|Ετικέτες|Θέμα|Θέματα",
        details: "Ηλικία|Γενέθλια|Ημερομηνία γέννησης|Επάγγελμα|Δουλειά|Ρόλος|Φύλο|Μάτια|Χρώμα ματιών|Μαλλιά|Χρώμα μαλλιών|Ύψος|Βάρος|Παρατσούκλι|Προσωπικότητα|Εμφάνιση|Παρελθόν|Στόχος|Στόχοι|Κίνητρο|Κίνητρα|Φόβοι|Δυνάμεις|Αδυναμίες|Σχέσεις|Οικογένεια",
    },
    Names {
        language: Language::Russian,
        name: "Имя|Имена|Полное имя|ФИО|Название|Заголовок|Название сцены|Название места",
        surname: "Фамилия",
        characters: "Персонажи|Персонаж|Герои|Герой|Действующие лица|Люди|Кто",
        scene: "Сцена|Сцены",
        chapter: "Глава|Главы|Номер главы",
        summary: "Краткое содержание|Описание|Содержание|Синопсис|Что происходит|Событие|События",
        notes: "Заметка|Заметки|Примечание|Примечания|Комментарий|Комментарии|Исследования",
        when: "Дата|Даты|Время|Когда|День|Год|Час",
        place: "Место|Места|Локация|Локации|Место действия|Где",
        pov: "Точка зрения|Рассказчик|Рассказчица|Повествователь",
        plotlines: "Сюжет|Сюжеты|Сюжетная линия|Сюжетные линии|Линия|Побочный сюжет",
        keywords: "Ключевое слово|Ключевые слова|Метка|Метки|Теги|Тег|Тема|Темы",
        details: "Возраст|День рождения|Дата рождения|Профессия|Работа|Занятие|Роль|Пол|Глаза|Цвет глаз|Волосы|Цвет волос|Рост|Вес|Прозвище|Характер|Личность|Внешность|Прошлое|Предыстория|Цель|Цели|Мотивация|Страхи|Сильные стороны|Слабые стороны|Слабости|Отношения|Семья",
    },
    Names {
        language: Language::Ukrainian,
        name: "Ім'я|Ім’я|Імена|Повне ім’я|ПІБ|Назва|Заголовок|Назва сцени|Назва місця",
        surname: "Прізвище",
        characters: "Персонажі|Персонаж|Герої|Герой|Дійові особи|Люди|Хто",
        scene: "Сцена|Сцени",
        chapter: "Розділ|Розділи|Глава|Номер розділу",
        summary: "Короткий зміст|Опис|Зміст|Синопсис|Що відбувається|Подія|Події",
        notes: "Нотатка|Нотатки|Примітка|Примітки|Коментар|Коментарі|Дослідження",
        when: "Дата|Дати|Час|Коли|День|Рік",
        place: "Місце|Місця|Локація|Локації|Місце дії|Де",
        pov: "Точка зору|Оповідач|Оповідачка",
        plotlines: "Сюжет|Сюжети|Сюжетна лінія|Сюжетні лінії|Лінія",
        keywords: "Ключове слово|Ключові слова|Мітка|Мітки|Теги|Тег|Тема|Теми",
        details: "Вік|День народження|Дата народження|Професія|Робота|Роль|Стать|Очі|Колір очей|Волосся|Колір волосся|Зріст|Вага|Прізвисько|Характер|Особистість|Зовнішність|Минуле|Передісторія|Мета|Цілі|Мотивація|Страхи|Сильні сторони|Слабкі сторони|Слабкості|Стосунки|Родина|Сім'я|Сім’я",
    },
    Names {
        language: Language::Arabic,
        name: "الاسم|اسم|الاسم الكامل|الاسم الأول|العنوان|عنوان المشهد|اسم المكان|اسم الشخصية",
        surname: "اللقب|اسم العائلة",
        characters: "الشخصيات|شخصيات|الشخصية|الأشخاص|من",
        scene: "المشهد|مشهد|المشاهد|مشاهد",
        chapter: "الفصل|فصل|الفصول|فصول|رقم الفصل",
        summary: "الملخص|ملخص|الوصف|وصف|ماذا يحدث|الحدث|الأحداث",
        notes: "ملاحظة|ملاحظات|الملاحظات|تعليق|تعليقات|التعليقات|بحث",
        when: "التاريخ|تاريخ|الوقت|الزمن|الزمان|متى|اليوم|السنة|العام|الساعة",
        place: "المكان|مكان|الأماكن|أماكن|الموقع|المواقع|أين",
        pov: "وجهة النظر|الراوي|الراوية",
        plotlines: "الحبكة|حبكة|الحبكات|الخط الروائي|القصة",
        keywords: "كلمة مفتاحية|الكلمات المفتاحية|كلمات مفتاحية|وسم|الوسوم|الموضوع|المواضيع",
        details: "العمر|السن|تاريخ الميلاد|عيد الميلاد|المهنة|الوظيفة|العمل|الدور|الجنس|العينان|العيون|لون العينين|الشعر|لون الشعر|الطول|الوزن|الكنية|الشخصية والطباع|الطباع|المظهر|الخلفية|الماضي|الهدف|الأهداف|الدافع|الدوافع|المخاوف|نقاط القوة|نقاط الضعف|العلاقات|العائلة|الأسرة",
    },
    Names {
        language: Language::Hindi,
        name: "नाम|पूरा नाम|शीर्षक|दृश्य का नाम|स्थान का नाम|पात्र का नाम",
        surname: "उपनाम|कुलनाम",
        characters: "पात्र|चरित्र|लोग|कौन|किरदार",
        scene: "दृश्य",
        chapter: "अध्याय|अध्याय संख्या",
        summary: "सारांश|विवरण|क्या होता है|घटना|घटनाएँ|घटनाएं",
        notes: "नोट|नोट्स|टिप्पणी|टिप्पणियाँ|टिप्पणियां|शोध",
        when: "तारीख|तारीख़|दिनांक|समय|कब|दिन|साल|वर्ष",
        place: "स्थान|जगह|जगहें|कहाँ|कहां",
        pov: "दृष्टिकोण|कथावाचक|सूत्रधार",
        plotlines: "कथानक|कथासूत्र|उपकथा|कहानी",
        keywords: "मुख्य शब्द|कीवर्ड|टैग|विषय",
        details: "उम्र|आयु|जन्मदिन|जन्म तिथि|जन्मतिथि|पेशा|व्यवसाय|काम|भूमिका|लिंग|आँखें|आंखें|आँखों का रंग|बाल|बालों का रंग|कद|वजन|वज़न|उपाधि|व्यक्तित्व|स्वभाव|रूप|पृष्ठभूमि|अतीत|लक्ष्य|उद्देश्य|प्रेरणा|डर|ताकत|कमजोरी|कमज़ोरी|कमज़ोरियाँ|रिश्ते|संबंध|परिवार",
    },
    Names {
        language: Language::Korean,
        name: "이름|성명|제목|장면 제목|장소 이름|인물 이름",
        surname: "성",
        characters: "등장인물|인물|캐릭터|누가|사람들",
        scene: "장면|씬",
        chapter: "장|챕터|장 번호",
        summary: "요약|줄거리|설명|개요|무슨 일|사건|사건들",
        notes: "메모|노트|비고|참고|댓글|의견|자료 조사|자료조사",
        when: "날짜|시간|언제|일자|날|연도|년도|시각",
        place: "장소|위치|배경 장소|어디|어디서",
        pov: "시점|화자|관점|서술자",
        plotlines: "플롯|이야기 줄기|서브플롯|스토리라인",
        keywords: "키워드|태그|주제|테마",
        details: "나이|생일|생년월일|직업|역할|성별|눈|눈 색|눈동자 색|머리|머리 색|머리색|키|몸무게|체중|별명|성격|외모|배경|과거|목표|동기|두려움|강점|장점|약점|단점|관계|가족",
    },
    Names {
        language: Language::Japanese,
        name: "名前|氏名|題名|タイトル|場面名|場所名|人物名|キャラクター名",
        surname: "名字|苗字|姓",
        characters: "登場人物|人物|キャラクター|キャラ|誰",
        scene: "場面|シーン",
        chapter: "章|章番号|話",
        summary: "あらすじ|概要|要約|説明|内容|出来事|何が起こるか",
        notes: "メモ|ノート|備考|注|コメント|資料",
        when: "日付|日時|時間|いつ|日|年|時",
        place: "場所|舞台|どこ|ロケーション",
        pov: "視点|語り手|視点人物",
        plotlines: "プロット|筋|伏線|サブプロット|ストーリーライン",
        keywords: "キーワード|タグ|テーマ|主題",
        details: "年齢|誕生日|生年月日|職業|仕事|役割|役|性別|目|目の色|瞳の色|髪|髪の色|髪色|身長|体重|あだ名|愛称|性格|外見|容姿|背景|過去|生い立ち|目標|目的|動機|恐れ|長所|短所|弱点|強み|人間関係|関係|家族",
    },
    Names {
        language: Language::Chinese,
        name: "姓名|名字|名称|名稱|标题|標題|场景名称|場景名稱|地点名称|地點名稱|角色名|人物姓名",
        surname: "姓|姓氏",
        characters: "人物|角色|出场人物|出場人物|登场人物|登場人物|谁|誰",
        scene: "场景|場景|场次|場次",
        chapter: "章|章节|章節|章回|章号",
        summary: "摘要|概要|简介|簡介|描述|内容|內容|梗概|发生了什么|發生了什麼|事件",
        notes: "笔记|筆記|备注|備註|备忘|注释|註釋|批注|评论|評論|资料|資料|研究",
        when: "日期|时间|時間|何时|何時|日|年|天|年份",
        place: "地点|地點|位置|场所|場所|哪里|哪裡|何处",
        pov: "视角|視角|叙述者|敘述者|叙事视角",
        plotlines: "情节|情節|剧情|劇情|故事线|故事線|情节线|支线|支線|主线",
        keywords: "关键词|關鍵詞|关键字|標籤|标签|主题|主題",
        details: "年龄|年齡|生日|出生日期|职业|職業|工作|身份|作用|性别|性別|眼睛|眼睛颜色|眼睛顏色|头发|頭髮|发色|髮色|身高|体重|體重|绰号|綽號|外号|性格|外貌|外表|背景|过去|過去|经历|目标|目標|动机|動機|恐惧|恐懼|优点|優點|长处|缺点|缺點|弱点|弱點|关系|關係|人际关系|家庭|家人",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_its_own_words_once() {
        assert_eq!(Language::ALL.len(), NAMES.len() + 3);
        for n in &NAMES {
            for list in [n.name, n.characters, n.scene, n.chapter, n.notes, n.when, n.place, n.details] {
                assert!(list.split('|').all(|w| !plain(w).is_empty() && w == w.trim()), "{list}");
            }
        }
    }

    #[test]
    fn worksheets_say_what_they_hold_in_every_language() {
        for n in &NAMES {
            for word in n.characters.split('|').take(1) {
                assert_eq!(target(word), Some(Target::Sheets(SheetKind::Character)), "{word}");
            }
            for word in n.scene.split('|').chain(n.chapter.split('|').take(1)) {
                assert_eq!(target(&format!("1 {word}")), Some(Target::Scenes), "{word}");
            }
            let place = n.place.split('|').next().unwrap();
            assert_eq!(target(place), Some(Target::Sheets(SheetKind::Place)), "{place}");
        }
        assert_eq!(target("人物一覧表"), Some(Target::Sheets(SheetKind::Character)));
        assert_eq!((target("Tabelle1"), target("")), (None, None));
    }
}
