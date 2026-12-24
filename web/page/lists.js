// The word lists of Check Spelling, one for a language, and which language it is to check in.

import { host, keep, kept } from "./host.js";
import { element, spoken } from "./words.js";

const KEPT = "writethen.spelling-language";
/** The languages by their own names. Of their lists only the English one is among the files that are kept from the
    first visit on (web/build.sh): another is large, and comes when somebody needs it. */
const LISTS = {
  en: { name: "English", file: "words/english.txt" },
  nl: { name: "Nederlands", file: "words/dutch.txt" },
};
let chosen = kept(KEPT);

/** The language to check in: that of WriteThen's own texts until the user chooses one. */
export const language = () => [chosen, spoken(), "en"].find((code) => code in LISTS);
/** Chooses one, for the next time too; `null` is no choice. What was chosen before. */
export function choose(code) {
  const before = chosen;
  chosen = code;
  keep(KEPT, code);
  return before;
}
/** In a program another window may have chosen. */
export const hear = () => host && (chosen = kept(KEPT));

/** Whether a language's list is on this computer already. */
export const isHere = async (code) =>
  !!host || code === "en" || !!(await globalThis.caches?.match(LISTS[code].file).catch(() => null));

const coming = new Map();
/** A list as text, asked for once at a time; null if it cannot be had. */
function text(code) {
  if (!coming.has(code)) {
    // The connection can break in the middle of it too.
    const list = fetch(LISTS[code].file).then((answer) => (answer.ok ? answer.text() : null)).catch(() => null);
    coming.set(code, list.finally(() => coming.delete(code)));
  }
  return coming.get(code);
}
/** The list of the language to check in, {code, text}, or null. If nobody chose that, the English one will do. */
export async function list() {
  for (const code of chosen in LISTS ? [chosen] : new Set([language(), "en"])) {
    const words = await text(code);
    if (words !== null) return { code, text: words };
  }
  return null;
}

/** A pop-up with them, which has the language to check in now. */
export function languagePopUp(props) {
  const options = Object.entries(LISTS).map(([value, { name }]) => element("option", { value, lang: value }, name));
  const select = element("select", props, ...options);
  select.value = language();
  return select;
}
