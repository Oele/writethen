// The fonts of the Font menu: those of WriteNow's time, and the computer's others once the user has
// asked for them, where the browser can name them. The program round the page names them unasked.

import { cssFont, inOwnLetters, sizesOf } from "./core.js";
import { host } from "./host.js";

export const CLASSIC = ["Chicago", "Courier", "Geneva", "Helvetica", "Monaco", "New York", "Palatino", "Symbol", "Times"];

let found = [];
/** The computer's others, as far as they are known. */
export const others = () => found;
/** Whether the browser may tell of more. */
export const more = () => !host && !found.length && "queryLocalFonts" in window;

/** Asks the browser, which asks the user the first time: whether it named any. */
export async function findOthers() {
  const families = host ? await host.fonts() : (await window.queryLocalFonts().catch(() => [])).map((font) => font.family);
  const names = new Set(families.filter((name) => !CLASSIC.includes(name) && !name.startsWith(".")));
  found = [...names].sort((a, b) => a.localeCompare(b));
  return found.length > 0;
}

// Who allowed it on an earlier visit need not ask again.
if (host) findOthers();
else if (more()) navigator.permissions?.query({ name: "local-fonts" }).then(({ state }) => state === "granted" && findOthers(), () => {});

// How many milliseconds of a frame the names may take; what the browser does with them then comes on top of that.
const SHARE = 5;
// No more of them than this are in sight at a time.
const MOST = 80;
/** The fonts whose names were in sight once. */
const seen = new Set();

/** The names of fonts in a menu, in the fonts' own letters if they are to be `actual`: `rows` has the font of each button.
    The browser has to read a font for that, which takes some milliseconds each, so the names stand there in the menu's
    letters first and get their own once they are in sight, a few in each frame. Nothing moves then: they keep their rows,
    their line and the menu's width. Returns what ends it, for when the menu goes. */
export function showNames(list, rows, actual) {
  const { fontSize, fontFamily, lineHeight } = getComputedStyle(list);
  const { below, wide } = sizesOf([...rows.values()], `${fontSize} ${fontFamily}`);
  // Some fonts are wider than the menu's.
  const room = Math.ceil(1.1 * wide);
  list.style.setProperty("--names", `${room}px`);
  if (!actual) return () => {};
  const size = parseFloat(fontSize);
  const dress = (row) => {
    const font = rows.get(row);
    seen.add(font);
    const own = inOwnLetters(font);
    if (!own) return;
    const fits = Math.min(size, room / own.wide);
    const { style } = row.firstChild;
    style.font = cssFont(font, fits, 0);
    Object.assign(style, { lineHeight, top: `${below - own.below * fits}px` });
  };
  // Those that are known have them from the start. The menu opens where it was left the last time.
  const all = [...rows.keys()];
  const from = Math.max(Math.floor(list.scrollTop / all[0].offsetHeight) - 3, 0);
  for (const row of all.slice(from, from + MOST)) if (seen.has(rows.get(row))) dress(row);
  const waiting = new Set();
  let frame = 0;
  const work = () => {
    const start = performance.now();
    for (const row of waiting) {
      waiting.delete(row);
      sight.unobserve(row);
      dress(row);
      if (performance.now() - start > SHARE) break;
    }
    frame = waiting.size && requestAnimationFrame(work);
  };
  const sight = new IntersectionObserver((entries) => {
    entries.forEach(({ target, isIntersecting }) => (isIntersecting ? waiting.add(target) : waiting.delete(target)));
    if (waiting.size) frame ||= requestAnimationFrame(work);
  }, { root: list, rootMargin: "200px 0px" });
  all.forEach((row) => sight.observe(row));
  return () => {
    sight.disconnect();
    cancelAnimationFrame(frame);
  };
}
