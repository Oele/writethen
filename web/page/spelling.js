// Edit ▸ Check Spelling…: a panel at the bottom of the window. It takes no keys: they go to the
// text, where the wrong word is selected.

import { alertBox, pickFile } from "./dialogs.js";
import { contents, host, keep, kept } from "./host.js";
import { choose, hear, isHere, language, languagePopUp, list as fetchList } from "./lists.js";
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

/** Fills the panel; `current` gives the document's session, or null once the core has stopped, `act` runs one of the core's
    commands and shows the result, `textOf` reads a file's bytes as text. Returns `open`, which shows it, `ready`,
    which gives a new session the words and closes the panel, `learned`, which gives a session those that are kept,
    `fetchWords`, which gets the words before anybody asks for them, `checkIn`, which takes another language, and `follow`,
    which looks whether there is one. */
export function buildSpelling(panel, Session, current, act, textOf, focusText, mac) {
  let list; // the words of a language, {code, text}
  let own; // the user's list beside it, {name, text}
  let words; // both
  let waiting = 0;
  let opening = 0;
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
  const action = (k) => waiting || run((s) => {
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
    const before = words;
    words = Session.words(`${list.text}\n${own?.text ?? ""}`);
    if (before) Session.freeWords(before);
    remove.hidden = !own;
    if (own) dress(remove, { textContent: `Remove ${own.name}` });
  };
  /** Whether the words are there for the language to check in, after trying to get them. */
  const loaded = async () => {
    if (list?.code === language()) return true;
    const next = await fetchList();
    const its = list ? null : await keptOwn();
    if (!next || !current()) return false;
    // Asked for twice, or another was chosen meanwhile.
    if (list?.code === next.code || next.code !== language() && list?.code === language()) return true;
    if (!list) own = its;
    list = next;
    useWords();
    return true;
  };
  /** The same with the panel open, which has nothing else to do so long. */
  const waited = async () => {
    const wait = (more) => {
      waiting += more;
      for (const button of buttons.querySelectorAll("button, input")) button.disabled = !!waiting;
    };
    if (list?.code !== language()) {
      guesses.replaceChildren();
      tell("The word list is being fetched…");
    }
    wait(1);
    const there = await loaded().finally(() => wait(-1));
    languages.value = list?.code ?? language();
    return there;
  };
  /** Gives the document the words there are now, and looks up again what is selected. */
  const lookAgain = () => {
    if (!words) return;
    if (panel.hidden) return act((s) => s.setWords(words));
    run((s) => {
      s.setWords(words);
      for (const what of [6, 0]) s.call("spelling", what);
    });
  };
  /** Checks in another language, from now on. */
  const checkIn = async (code) => {
    const before = choose(code);
    if (panel.hidden) return;
    // Opened again meanwhile, it looks by itself.
    if (await waited()) return language() === code && !opening && lookAgain();
    if (language() === code) choose(before);
    languages.value = list?.code ?? language();
    if (current()) alertBox("The word list could not be loaded.", ["OK"]).then(lookAgain);
  };
  const languages = languagePopUp({ ariaLabel: "Language", onchange: () => checkIn(languages.value) });
  /** The language may be another now, because the interface's is or because another window has chosen. */
  const follow = async () => {
    if (list && list.code !== language() && !panel.hidden && (await waited())) lookAgain();
  };
  /** Load…: a list of the user's beside those of the languages, instead of the one loaded before. */
  const load = async (file) => {
    const text = textOf(await contents(file));
    const count = Session.countWords(text);
    if (!count) return alertBox(`“${file.name}” is not a list of words, with one word on each line.`, ["OK"]);
    own = { name: file.name, text };
    keepOwn(own);
    useWords();
    act((s) => s.setWords(words));
    guesses.replaceChildren();
    tell(`${file.name}: ${count.toLocaleString(locale())} words, for every language.`);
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
  const buttons = element("div", { className: "buttons" },
    ...ACTIONS.map((label, k) => element("button", { type: "button", textContent: label, onclick: () => action(k + 1) })),
    element("button", { type: "button", textContent: "Load…", onclick: () => pickFile(file, "Load Words", load) }), remove, file,
    element("label", {}, after, element("span", { textContent: "Check after replace" })),
    element("label", {}, element("span", { textContent: "Language:" }), languages));
  panel.replaceChildren(element("form", {}, buttons, guesses,
    element("button", { type: "button", className: "close", textContent: "×", ariaLabel: "Close", onclick: hide })));

  const ready = (session) => {
    panel.hidden = true;
    if (words) session.setWords(words);
    session.say("set_learned_words", kept(KEPT) ?? "");
  };
  const open = async () => {
    panel.hidden = false;
    opening += 1;
    if (!(await waited().finally(() => (opening -= 1)))) {
      panel.hidden = true;
      return false;
    }
    // It may have been shut meanwhile.
    if (panel.hidden) return true;
    act((s) => s.setWords(words));
    action(0);
    return true;
  };
  /** Another window of the program has kept something: words, or a language. */
  const learned = async (session) => {
    session.say("set_learned_words", kept(KEPT) ?? "");
    hear();
    await follow();
  };
  /** For the guesses of a right click. `unasked` it is in a quiet moment, and fetches no list that is not here yet. */
  const fetchWords = async (unasked) => {
    if (unasked && !(await isHere(language()))) return;
    if (await loaded()) current()?.setWords(words);
  };
  return { open, ready, learned, fetchWords, checkIn, follow };
}
