/** Threads of the people in the loom further down the page. */
export const THREADS = ["#E9C46F", "#EB907B", "#82B4EA", "#C3A0DE", "#6CC9A2", "#A9C86A", "#EE9DBC", "#62C8D2", "#E3A869", "#D98FE0"];
export const PAPER = "#F6EBD2", EDGE = "#EBD9B4", GOLD = "#E8BC5E", INK = "#23483A";

/** A colour as the graphics chip wants it. */
export const parts = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
