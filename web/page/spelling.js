// Edit ▸ Check Spelling…: a panel at the bottom of the window. It takes no keys: they go to the
// text, where the wrong word is selected.

import { alertBox, pickFile } from "./dialogs.js";
import { contents, host, keep, kept } from "./host.js";
import { dress, element, locale } from "./words.js";

const ACTIONS = ["Check", "Ignore", "Learn", "Forget"];
const KEPT = "writethen.learned";

/** Where the browser keeps the user's own list, which can be too long for localStorage: `use` gets
    the cache; null where there is none, as on a page without https. */
const keeping = (use) => (globalThis.caches ? caches.open("writethen.dictionary").then(use).catch(() => null) : null);
const OWN = host ? "writethen.own-words" : "own-words";
const keepOwn = (own) => (host ? keep(OWN, JSON.stringify(own))
  : keeping((cache) => cache.put(OWN, new Response(own.text, { headers: { "x-name": encodeURIComponent(own.name) } }))));
const forgetOwn = () => (host ? keep(OWN, null) : keeping((cache) => cache.delete(OWN)));
const keptOwn = async () => (host ? JSON.parse(await host.kept(OWN)) : keeping(async (cache) => {
  const kept = await cache.match(OWN);
  return kept ? { name: decodeURIComponent(kept.headers.get("x-name")), text: await kept.text() } : null;
}));

/** Fills the panel; `act` runs one of the core's commands and shows the result, `textOf` reads a
    file's bytes as text. Returns `open`, which shows it, `ready`, which gives a new session the
    words and closes the panel, `learned`, which gives a session those that are kept, and `fetchWords`, which
    gets the words before anybody asks for them. */
export function buildSpelling(panel, Session, act, textOf, focusText, mac) {
  let english;
  let own; // the user's list beside it, {name, text}
  let words;
  const guesses = element("div", { className: "guesses", ariaLive: "polite" });
  const after = element("input", { type: "checkbox", checked: true, ariaLabel: "Check after replace" });
  const tell = (message) => guesses.append(element("span", { textContent: message }));
  const show = (s) => {
    const now = s.json("spelling_json");
    after.checked = now.check_after_replace;
    guesses.replaceChildren(...now.guesses.map((guess, k) =>
      element("button", { type: "button", disabled: k < now.dimmed, onclick: () => run((s) => s.call("use_guess", k)) }, guess)));
    tell(now.message);
  };
  const run = (f) => act((s) => {
    f(s);
    show(s);
  });
  const action = (k) => run((s) => {
    s.call("spelling", k);
    // Learn and Forget: for the next documents, and for the next visit where the browser keeps it.
    if (k === 3 || k === 4) keep(KEPT, s.text("learned_words"));
  });
  const hide = () => {
    panel.hidden = true;
    act((s) => s.call("spelling", 6));
    focusText();
  };
  after.addEventListener("change", () => action(5));
  // ⌘E is Check Next, also when one of its buttons has the keyboard.
  panel.addEventListener("keydown", (e) => {
    if (!(mac ? e.metaKey : e.ctrlKey) || e.shiftKey || e.altKey || e.key.toLowerCase() !== "e") return;
    e.preventDefault();
    action(1);
  });

  const useWords = () => {
    words = Session.words(`${english}\n${own?.text ?? ""}`);
    remove.hidden = !own;
    if (own) dress(remove, { textContent: `Remove ${own.name}` });
  };
  /** Whether the words are there, after trying to get them, unless the core has stopped meanwhile (`stopped`). */
  const loaded = async (stopped = () => false) => {
    if (words) return true;
    // The connection can break in the middle of them too.
    const text = await fetch("words/english.txt").then((list) => (list.ok ? list.text() : null)).catch(() => null);
    if (text === null) return false;
    const its = await keptOwn();
    if (words) return true; // Asked for twice.
    if (stopped()) return false;
    [english, own] = [text, its];
    useWords();
    return true;
  };
  /** Load…: a list of the user's beside the English one, instead of the one loaded before. */
  const load = async (file) => {
    const text = textOf(await contents(file));
    const count = Session.countWords(text);
    if (!count) return alertBox(`“${file.name}” is not a list of words, with one word on each line.`, ["OK"]);
    own = { name: file.name, text };
    keepOwn(own);
    useWords();
    act((s) => s.setWords(words));
    guesses.replaceChildren();
    tell(`${file.name}: ${count.toLocaleString(locale())} words beside the English ones.`);
  };
  const file = element("input", { type: "file", id: "words-file", hidden: true, onchange: () => file.files[0] && load(file.files[0]) });
  const remove = element("button", { type: "button", hidden: true, className: "own", onclick: () => {
    guesses.replaceChildren();
    tell(`${own.name} is not used any more.`);
    own = null;
    forgetOwn();
    useWords();
    act((s) => s.setWords(words));
  } });
  panel.replaceChildren(element("form", {},
    element("div", { className: "buttons" },
      ...ACTIONS.map((label, k) => element("button", { type: "button", textContent: label, onclick: () => action(k + 1) })),
      element("button", { type: "button", textContent: "Load…", onclick: () => pickFile(file, "Load Words", load) }), remove, file,
      element("label", {}, after, element("span", { textContent: "Check after replace" }))),
    guesses,
    element("button", { type: "button", className: "close", textContent: "×", ariaLabel: "Close", onclick: hide })));

  const ready = (session) => {
    panel.hidden = true;
    if (words) session.setWords(words);
    learned(session);
  };
  const learned = (session) => session.say("set_learned_words", kept(KEPT) ?? "");
  const open = async (session) => {
    if (!(await loaded())) return false;
    session.setWords(words);
    panel.hidden = false;
    action(0);
    return true;
  };
  /** For the guesses of a right click, in a quiet moment: `session` gives the document's, none when the core has stopped. */
  const fetchWords = async (session) => (await loaded(() => !session())) && session()?.setWords(words);
  return { open, ready, learned, fetchWords };
}
