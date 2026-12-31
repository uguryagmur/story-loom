// The menus in 24 languages. Arabic turns the window round.
import { appWindow, el } from "../draw.js";

// Code, name, the names of the nine screens, and a sentence with the quotation marks of the language.
const LANGUAGES = `en|English|Write,Loom,Board,Timeline,World,Relations,Map,Progress,Publish|“It was under the door.”
tr|Türkçe|Yaz,Tezgâh,Pano,Zaman çizgisi,Dünya,İlişkiler,Harita,İlerleme,Yayımla|“Kapının altındaydı.”
id|Bahasa Indonesia|Tulis,Tenun,Papan,Linimasa,Dunia,Hubungan,Peta,Kemajuan,Terbitkan|“Ada di bawah pintu.”
cs|Čeština|Psaní,Stav,Nástěnka,Časová osa,Svět,Vztahy,Mapa,Pokrok,Vydání|„Ležel pode dveřmi.“
de|Deutsch|Schreiben,Webstuhl,Tafel,Zeitleiste,Welt,Beziehungen,Karte,Fortschritt,Veröffentlichen|„Er lag unter der Tür.“
es|Español|Escribir,Telar,Tablero,Cronología,Mundo,Relaciones,Mapa,Progreso,Publicar|«Estaba debajo de la puerta».
fr|Français|Écrire,Métier,Tableau,Chronologie,Monde,Relations,Carte,Progrès,Publier|« Elle était sous la porte. »
it|Italiano|Scrivi,Telaio,Bacheca,Cronologia,Mondo,Relazioni,Mappa,Progressi,Pubblica|«Era sotto la porta».
nl|Nederlands|Schrijven,Weefgetouw,Bord,Tijdlijn,Wereld,Relaties,Kaart,Voortgang,Publiceren|‘Hij lag onder de deur.’
nb|Norsk|Skriv,Vev,Tavle,Tidslinje,Verden,Relasjoner,Kart,Framgang,Publiser|«Den lå under døra.»
pl|Polski|Pisanie,Krosno,Tablica,Oś czasu,Świat,Relacje,Mapa,Postępy,Publikacja|„Był pod drzwiami”.
pt|Português|Escrever,Tear,Quadro,Linha do tempo,Mundo,Relações,Mapa,Progresso,Publicar|“Estava debaixo da porta.”
ro|Română|Scrie,Război,Panou,Cronologie,Lume,Relații,Hartă,Progres,Publică|„Era sub ușă.”
fi|Suomi|Kirjoita,Kangaspuut,Taulu,Aikajana,Maailma,Suhteet,Kartta,Edistyminen,Julkaise|”Se oli oven alla.”
sv|Svenska|Skriv,Vävstol,Tavla,Tidslinje,Värld,Relationer,Karta,Framsteg,Publicera|”Den låg under dörren.”
vi|Tiếng Việt|Viết,Khung dệt,Bảng,Dòng thời gian,Thế giới,Quan hệ,Bản đồ,Tiến độ,Xuất bản|“Nó nằm dưới khe cửa.”
el|Ελληνικά|Γραφή,Αργαλειός,Πίνακας,Χρονολόγιο,Κόσμος,Σχέσεις,Χάρτης,Πρόοδος,Έκδοση|«Ήταν κάτω από την πόρτα.»
ru|Русский|Текст,Станок,Доска,Хронология,Мир,Связи,Карта,Прогресс,Публикация|«Он лежал под дверью».
uk|Українська|Текст,Верстат,Дошка,Хронологія,Світ,Зв’язки,Мапа,Поступ,Публікація|«Він лежав під дверима».
ar|العربية|الكتابة,النول,اللوحة,الخط الزمني,العالم,العلاقات,الخريطة,التقدم,النشر|«كان تحت الباب.»
hi|हिन्दी|लिखें,करघा,बोर्ड,समयरेखा,संसार,रिश्ते,नक्शा,प्रगति,प्रकाशन|“वह दरवाज़े के नीचे थी।”
ko|한국어|쓰기,베틀,보드,타임라인,세계,관계,지도,진행,출판|“문 밑에 있었어.”
ja|日本語|執筆,織機,ボード,年表,世界,関係,地図,進み具合,出版|「ドアの下にあったの。」
zh|中文|写作,织机,卡片板,时间线,世界,关系,地图,进度,出版|“它就在门底下。”`.split("\n").map((l) => l.split("|"));

export function languages({ play, hand, done }) {
  const { app, view, rail, bar } = appWindow("Write");
  const names = [...rail.querySelectorAll("b")];
  const sentence = el("p.sentence"), about = el("p.about", { dir: "ltr" });
  const paper = el("div.paper-sheet", {}, el("i"), el("i"), sentence, el("i"), el("i"), el("i"));
  const list = LANGUAGES.map(([code, name], i) => el("button", { lang: code, click: () => take(code), "aria-pressed": "false", style: { "--n": i } }, name));
  const choice = el("div.choice", {}, el("h5", "Language of the menus"), el("div.tongues", { role: "group", "aria-label": "Language of the menus" }, ...list));
  view.append(el("div.desk", {}, paper, about), choice);
  let now = "";

  function put(code) {
    const [, name, menu, said] = LANGUAGES.find((l) => l[0] === code);
    now = code;
    menu.split(",").forEach((word, i) => {
      names[i].textContent = word;
      if (!play.still) names[i].animate([{ transform: "rotateX(90deg)", opacity: 0 }, { transform: "none", opacity: 1 }], { duration: 300, delay: 60 + i * 38, easing: "ease-out", fill: "backwards" });
    });
    sentence.textContent = said;
    sentence.lang = rail.lang = code;
    app.dir = code === "ar" ? "rtl" : "ltr";
    about.textContent = `The menus are in ${{ en: "English" }[code] || name} now.`;
    list.forEach((b, i) => {
      const on = LANGUAGES[i][0] === code;
      b.classList.toggle("on", on);
      b.setAttribute("aria-pressed", on);
    });
  }
  async function take(code) {
    const turns = (code === "ar") !== (now === "ar");
    if (!turns) put(code);
    // Every part of the window glides to the other side.
    else await play.flip([rail, ...bar.children, paper, choice], () => put(code), { ms: 900, each: 35 });
    if (code === "ar") done();
  }
  put("en");
  const pick = (code) => list[LANGUAGES.findIndex((l) => l[0] === code)];
  return {
    app,
    first: () => pick("ar"),
    steps: [
      async () => {
        await hand.click(pick("de"));
        await play.wait(700);
        await hand.click(pick("ja"));
        await play.wait(700);
      },
      async () => {
        await hand.click(pick("fr"));
        await hand.to(sentence, [0.3, 0.9]);
        await play.wait(700);
      },
      async () => {
        await hand.click(pick("ar"));
        hand.show(false);
        await play.wait(1500);
      },
    ],
  };
}
