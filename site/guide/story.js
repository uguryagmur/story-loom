// The made-up trilogy of the examples, the same one as on the first page.

/** Name, and who that is for those whose page can be opened. */
export const PEOPLE = {
  c: ["Clara Reed", "Mapmaker"],
  r: ["Ruth Reed", "Her younger sister"],
  a: ["Amos", "Ferry captain"],
  d: ["Dr Holt"], t: ["Thomas Reed"], h: ["Hannah"], g: ["Grant"], n: ["Nell"],
  m: ["Aunt Margaret"], o: ["Owen"], v: ["Viola Holt"], w: ["Old Walter"],
};
/** The colours of the threads: on paper, and at night. */
export const COLORS = {
  c: "#8f6a14", r: "#1f7a5c", a: "#a8433c", d: "#3f6ea5", t: "#6b4f9a", h: "#55792b",
  g: "#9c3f68", n: "#1f7a8a", m: "#94591f", o: "#566673", v: "#8a4aa0", w: "#6e6a4c",
};
export const NIGHT = {
  c: "#e9c46f", r: "#eb907b", a: "#82b4ea", d: "#c3a0de", t: "#6cc9a2", h: "#a9c86a",
  g: "#a9b4c0", n: "#ee9dbc", m: "#e3a869", o: "#62c8d2", v: "#d98fe0", w: "#d8d0b4",
};
/** Plotlines: the island, the sisters, the debt, the archive, Holt’s collection, Nell and Owen. */
export const PLOTLINES = { M: NIGHT.c, S: NIGHT.r, D: NIGHT.a, A: NIGHT.d, H: NIGHT.g, L: NIGHT.n };
export const PLACES = {
  l: ["The lighthouse", "#b99343"], k: ["Redcliff harbour", "#3f7d9e"], o: ["Open sea", "#2f6c74"], a: ["The archive", "#7a619b"],
  i: ["The island", "#4c9270"], h: ["Holt House", "#8d5349"], d: ["The drowned village", "#56638f"],
};
/** Books with their chapters: "Title|people, the first one tells it|place|plotlines|hundreds of words". */
const BOOKS = [
  ["The Salt Road", {
    "The Letter": "A key without a door|crm|l|MS|19;Ruth counts the cost|rcm|l|SD|14;The map in the stove|c|l|M|9",
    "Redcliff": "The ferry captain|can|k|M|21;An offer|rdv|k|DH|17;Papers, please|rg|k|D|11",
    "The Archive": "Hannah opens a drawer|hc|a|AM|16;Two signatures|chd|a|AH|18;What the father wrote|th|a|A|23",
    "Sisters": "The quarrel on the stairs|rc|l|S|20;What Ruth burned|rt|l|S|12;Aunt Margaret’s tea|mrc|l|SA|13",
    "Eleven Waves": "Clara goes on board|ca|o|M|15;The big one|ac|o|M|19;A light behind them|adv|o|MH|10",
    "The Chase": "Grant makes a call|gd|k|DH|9;Ruth follows|rgn|k|DS|14;Fog|ca|o|M|17",
    "Low Tide": "One hour a day|cad|i|MD|22;The door|cr|i|MS|18;The room below|crt|i|MSA|26",
  }],
  ["The Drowned Map", {
    "After the Tide": "Nobody believes them|crg|k|M|15;Holt sends flowers|rv|l|DH|12;Nell finds a coin|na|k|L|10",
    "The Diver": "Owen goes down|on|o|L|19;Roofs under water|onc|d|LM|24;Bad air|no|d|L|13",
    "Holt House": "Forty clocks|cd|h|H|20;Viola’s ledger|vr|h|HD|17;The empty frame|vd|h|H|11",
    "The Second Archive": "A shelf that is not there|hw|a|A|16;Old Walter talks|wh|l|A|21;Hannah lies|hc|a|AM|12",
    "Paid in Salt": "Ruth signs|rvd|h|DHS|15;The ferry is sold|an|k|DL|18;Clara finds out|cr|l|SD|22",
    "Below": "The bell in the church|ocn|d|ML|25;What Thomas hid|tw|d|A|19;The rope|no|d|L|10",
    "Storm Warning": "Everyone leaves|ag|k|D|13;Clara stays|cw|l|MS|16;The lamp goes out|wcm|l|MA|23",
  }],
  ["The Last Lamp", {
    "Dark Coast": "Eleven ships|ga|o|D|14;Ruth lights a fire|rm|l|S|11;A name in the log|cw|l|A|0",
    "The Auction": "Lot 41|dvc|h|HM|19;Viola raises her hand|vdr|h|HD|8;The wrong map|cd|h|HM|0",
    "Thomas": "The man on the pier|trcm|k|SA|6;Eight years|tc|l|SA|0",
    "The Way Back": "All in one boat|acrno|o|MLS|0;The drowned bell rings|ocn|d|ML|0;Holt alone|d|i|H|0",
    "The Last Lamp": "High water|crad|i|MSDH|0;Light|rcwth|l|MSA|0",
  }],
];
export const VOLUMES = [], SCENES = [];
for (const [book, chapters] of BOOKS) {
  VOLUMES.push({ name: book, from: SCENES.length });
  Object.entries(chapters).forEach(([chapter, list], n) => {
    list.split(";").forEach((line, i) => {
      const [title, who, place, lines, words] = line.split("|");
      SCENES.push({ title, who, place, lines, words: words * 100, book, chapter, opens: i === 0, begins: i === 0 && n === 0 });
    });
  });
}
/** The first chapters as [name, [scene, …]]. */
export const CHAPTERS = Object.entries(BOOKS[0][1]).map(([name, list]) => [name, list.split(";").map((s) => s.split("|")[0])]);

/** The opening scene. */
export const PAGE = [
  "The key came in an envelope without a stamp, on a Tuesday, when the ferry was not running.",
  "Clara turned it over in her palm. It was heavier than it looked, and it smelled of salt and lamp oil.",
  "“Where did you get that?” Ruth asked from the stairs.",
  "“It was under the door.”",
  "“Nothing is ever under the door. We live on a rock.”",
  "Outside, the lamp began its round. Clara counted the seconds until it came back, as she had done as a child.",
];
