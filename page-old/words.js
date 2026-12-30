// The page's own texts, in the language chosen. They are written in English, and looked up in the core's table
// (i18n/README.md) where they come on the screen: `element` and `dress` do that. What a user wrote, such as a
// file's name, is no text of the page's, and becomes an element's child instead.

import { host, keep, kept } from "./host.js";

const KEPT = "writethen.language";
/** What an element can say. */
const TEXTS = ["textContent", "ariaLabel", "title"];

let core = null;
let mac = false;
let code = "en";
const found = new Map();
/** The English texts of the elements that have some, and the context they are looked up in. */
const english = new WeakMap();

/** An English text in the language chosen. `context` tells which is meant of a word with two meanings. */
export function say(text, context = "") {
  if (code === "en" || (!context && !/\p{L}/u.test(text))) return text;
  const key = `${context}/${text}`;
  let said = found.get(key);
  if (said === undefined) {
    // A core that has stopped is asked nothing: then what was not said before stays English.
    try { said = core.said(text, context) ?? text; } catch { return text; }
    // There is no end to what can be filled in.
    if (found.size > 5000) found.clear();
    found.set(key, said);
  }
  return said;
}

/** A number of the core's, which has a decimal point. */
export const number = (text) => say(String(text).replace(".", say(".", "decimals")));

/** The number that somebody typed, with a comma or a point, or null if it is none. */
export const typed = (text) => core.typed(text);

/** Gives an element texts, some of TEXTS, with the `context` for those that need one: now, and again when
    another language is chosen. */
export function dress(e, { context, ...texts }) {
  english.set(e, { ...english.get(e), ...texts, context: context ?? english.get(e)?.context });
  for (const [what, text] of Object.entries(texts)) e[what] = text && say(text, context);
  return e;
}

/** What `dress` gave an element, in English: for another that is to say the same. */
export const inEnglish = (e) => english.get(e);

/** An element with `props`, of which the page's own texts are said in the language; its children are as given. */
export function element(tag, props = {}, ...children) {
  const own = ([name]) => name === "context" || TEXTS.includes(name);
  const all = Object.entries(props);
  const e = Object.assign(document.createElement(tag), Object.fromEntries(all.filter((p) => !own(p))));
  if (all.some(own)) dress(e, Object.fromEntries(all.filter(own)));
  e.append(...children);
  return e;
}

/** The languages there are, as {code, name}, and the one that was chosen; "" is the computer's. */
export const languages = () => core.languages();
export const chosenLanguage = () => kept(KEPT) ?? "";
export const keepLanguage = (chosen) => keep(KEPT, chosen || null);

/** The language that the texts are in now. */
export const spoken = () => code;
/** For the browser to write dates and numbers in. */
export const locale = () => (code === "en" ? "en-GB" : code);
export const date = (when, form = { dateStyle: "long" }) => when.toLocaleDateString(locale(), form);
/** The time of day as the computer writes it, unless another language was chosen. */
export const clock = (when) => when.toLocaleTimeString(chosenLanguage() ? locale() : [], { timeStyle: "short" });

/** The first of the computer's that there is a table for. */
function computers() {
  const wanted = (host?.languages ?? navigator.languages).map((l) => l.toLowerCase().split(/[-_]/)[0]);
  return wanted.find((l) => languages().some((there) => there.code === l)) ?? "en";
}

/** Speaks the language chosen from now on, also in what is on the page: whether that is another than before. */
export function speak() {
  const before = code;
  code = chosenLanguage() || computers();
  if (code === before) return false;
  found.clear();
  core.speak(code, mac);
  document.documentElement.lang = code;
  for (const e of document.querySelectorAll("*")) if (english.has(e)) dress(e, english.get(e));
  return true;
}

/** Gets the core's table, and the texts that index.html has. */
export function readWords(Session, isMac) {
  [core, mac] = [Session, isMac];
  core.speak(code, mac);
  for (const e of document.body.querySelectorAll("*")) {
    const { ariaLabel, title, textContent } = e;
    const own = { ...(ariaLabel && { ariaLabel }), ...(title && { title }), ...(!e.children.length && textContent.trim() && { textContent }) };
    if (Object.keys(own).length) dress(e, own);
  }
  speak();
}
