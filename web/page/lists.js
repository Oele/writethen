// The word lists of Check Spelling, one for a language, and which languages it is to check in.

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

/** The language to check in that the user has chosen; "" is whatever each paragraph is in. */
export const choice = () => (chosen in LISTS ? chosen : "");
/** The languages to check in now, that of WriteThen's own texts first: where a text's words do not tell, it counts. */
export const languages = () =>
  choice() ? [chosen] : [spoken(), ...Object.keys(LISTS)].filter((code, k, all) => code in LISTS && all.indexOf(code) === k);
/** Chooses one, for the next time too. What was chosen before. */
export function choose(code) {
  const before = choice();
  chosen = code;
  keep(KEPT, code || null);
  return before;
}
/** In a program another window may have chosen. */
export const hear = () => host && (chosen = kept(KEPT));

/** Whether a language's list is on this computer already. */
export const isHere = async (code) =>
  !!host || code === "en" || !!(await globalThis.caches?.match(LISTS[code].file).catch(() => null));

const coming = new Map();
/** A language's list as text, asked for once at a time; null if it cannot be had. */
export function list(code) {
  if (!coming.has(code)) {
    // The connection can break in the middle of it too.
    const text = fetch(LISTS[code].file).then((answer) => (answer.ok ? answer.text() : null)).catch(() => null);
    coming.set(code, text.finally(() => coming.delete(code)));
  }
  return coming.get(code);
}

/** A pop-up with them, which has what is chosen now. */
export function languagePopUp(props) {
  const options = Object.entries(LISTS).map(([value, { name }]) => element("option", { value, lang: value }, name));
  options.unshift(element("option", { value: "", textContent: "Automatic" }));
  const select = element("select", props, ...options);
  select.value = choice();
  return select;
}
