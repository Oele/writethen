// Edit ▸ Check Spelling…: a panel at the bottom of the window. It takes no keys: they go to the
// text, where the wrong word is selected.

import { alertBox, pickFile } from "./dialogs.js";
import { contents, host, keep, kept } from "./host.js";
import { keyOf } from "./keys.js";
import { choice, choose, hear, isHere, languagePopUp, languages, list } from "./lists.js";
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
    commands and shows the result. Returns `open`, which shows it, `ready`, which gives a new session the words and closes
    the panel, `learned`, which gives a session those that are kept, `fetchWords`, which gets the words before anybody asks
    for them, and `follow`, which looks whether the languages were changed elsewhere. */
export function buildSpelling(panel, Session, current, act, focusText, mac) {
  const lists = new Map(); // the words of each language that was needed, {text, words}, those of `own` among them
  const failed = new Set(); // the languages of which they could not be had
  let own; // the user's list beside them, {name, text}
  let looked = ""; // the languages that the panel shows what it shows in
  let waiting = 0;
  let everything; // that it waits for
  let opening = 0;
  let began = false; // whether the check has begun by itself and nothing was done since
  const guesses = element("div", { className: "guesses", ariaLive: "polite" });
  const after = element("input", { type: "checkbox", checked: true, ariaLabel: "Check after replace" });
  const tell = (message) => guesses.append(element("span", { textContent: message }));
  const show = (s) => {
    const now = s.json("spelling_json");
    began = now.began;
    after.checked = now.check_after_replace;
    guesses.replaceChildren(...now.guesses.map((guess, k) =>
      element("button", { type: "button", disabled: k < now.dimmed, onclick: () => run((s) => s.call("use_guess", k)) }, guess)));
    tell(now.message);
  };
  const run = (f) => act((s) => {
    // Another tab may have learned words since, which would be lost when this one keeps its own.
    const words = kept(KEPT);
    if (words !== null) s.say("set_learned_words", words);
    f(s);
    show(s);
  });
  const isRight = () => current()?.json("spelling_json").dimmed === 1;
  const action = async (k) => {
    if (waiting) return;
    run((s) => {
      s.call("spelling", k);
      // Learn and Forget: for the next documents, and for the next visit where the browser keeps it.
      if (k === 3 || k === 4) keep(KEPT, s.text("learned_words"));
    });
    // A word may be wrong only because the paragraph was written in another language since the panel opened.
    if (isRight() || !missing().length || !isForeign(false)) return;
    const there = await waited(false);
    if (panel.hidden) return;
    lookAgain();
    if (isRight()) run((s) => s.call("spelling", 1));
    if (!there) alertBox("The word list could not be loaded.", ["OK"]);
  };
  const hide = () => {
    panel.hidden = true;
    act((s) => s.call("spelling", 6));
    focusText();
  };
  after.addEventListener("change", () => action(5));
  // ⌘E is Check Next, also when one of its buttons has the keyboard.
  panel.addEventListener("keydown", (e) => {
    if (!(mac ? e.metaKey : e.ctrlKey) || e.shiftKey || e.altKey || keyOf(e) !== "e") return;
    e.preventDefault();
    action(1);
  });

  const parsed = (text) => ({ text, words: Session.words(`${text}\n${own?.text ?? ""}`) });
  /** After another list of the user's, or none. */
  const useOwn = () => {
    for (const [code, { text, words }] of lists) {
      lists.set(code, parsed(text));
      Session.freeWords(words);
    }
    showOwn();
    act(give);
  };
  const showOwn = () => {
    remove.hidden = !own;
    if (own) dress(remove, { textContent: `Remove ${own.name}` });
  };
  /** Gives a document the words there are, if there are any for the languages to check in. */
  const give = (s) => {
    const all = languages().flatMap((code) => lists.get(code)?.words ?? []);
    if (all.length) s.setWords(all);
    return !!all.length;
  };
  const missing = () => languages().filter((code) => !lists.has(code) && !failed.has(code));
  /** Whether the text needs another list than those it has: that of the paragraph, or `anywhere`. */
  const isForeign = (anywhere) => !!current()?.call("in_another_language", anywhere);
  const loaded = async (code) => {
    const text = await list(code);
    const its = own === undefined ? await keptOwn() : own;
    if (text === null || !current()) return false;
    if (own === undefined) {
      own = its;
      showOwn();
    }
    // It may have been asked for twice.
    if (!lists.has(code)) lists.set(code, parsed(text));
    return true;
  };
  /** Gets the words that the paragraph needs, or the text `anywhere`, and gives them to the document: those of the first
      language, and of another when the text is not in that one; if the first cannot be had, another has to do. `unasked`
      it fetches nothing that is not on this computer yet. Whether there is all that is needed. */
  const getWords = async (anywhere, unasked) => {
    let all = true;
    for (const code of missing()) {
      if (code !== languages()[0] && current() && give(current()) && !isForeign(anywhere)) return true;
      if (unasked && !(await isHere(code))) return false;
      if (waiting) {
        guesses.replaceChildren();
        tell("The word list is being fetched…");
      }
      if (await loaded(code)) continue;
      failed.add(code);
      all = false;
    }
    return !!current() && give(current()) && (all || !isForeign(anywhere));
  };
  /** The same with the panel open, which has nothing else to do so long. */
  const waited = (anywhere) => {
    const words = waitFor(anywhere);
    everything = Promise.allSettled([everything, words]).then(() => {});
    return words;
  };
  const waitFor = async (anywhere) => {
    const wait = (more) => {
      waiting += more;
      for (const button of buttons.querySelectorAll("button, input")) button.disabled = !!waiting;
    };
    wait(1);
    const there = await getWords(anywhere).finally(() => wait(-1));
    popUp.value = choice();
    looked = languages().join();
    return there;
  };
  /** Gives the document the words there are now, and looks up again what is selected. */
  const lookAgain = () => {
    if (panel.hidden) return act(give);
    run((s) => {
      give(s);
      s.call("spelling", 7);
    });
  };
  /** Checks in another language from now on, or with "" in the one that each paragraph is in. */
  const checkIn = async (code) => {
    const before = choose(code);
    failed.clear();
    if (panel.hidden) return;
    const there = await waited(true);
    if (choice() === code && current() && !give(current())) choose(before);
    popUp.value = choice();
    // Opened again meanwhile, it looks by itself.
    if (opening || !current()) return;
    lookAgain();
    if (!there) alertBox("The word list could not be loaded.", ["OK"]);
  };
  const popUp = languagePopUp({ ariaLabel: "Language", onchange: () => checkIn(popUp.value) });
  /** The languages may be others now, because the interface's is or because another window has chosen. */
  const follow = async () => {
    if (panel.hidden) return current() && give(current());
    if (looked === languages().join()) return;
    await waited(true);
    if (!opening) lookAgain();
  };
  /** Load…: a list of the user's beside those of the languages, instead of the one loaded before. */
  const load = async (file) => {
    const text = Session.textOf(await contents(file));
    const count = Session.countWords(text);
    if (!count) return alertBox(`“${file.name}” is not a list of words, with one word on each line.`, ["OK"]);
    own = { name: file.name, text };
    keepOwn(own);
    useOwn();
    guesses.replaceChildren();
    tell(`${file.name}: ${count.toLocaleString(locale())} words, for every language.`);
  };
  const file = element("input", { type: "file", id: "words-file", hidden: true, onchange: () => file.files[0] && load(file.files[0]) });
  const remove = element("button", { type: "button", hidden: true, className: "own", onclick: () => {
    guesses.replaceChildren();
    tell(`${own.name} is not used any more.`);
    own = null;
    forgetOwn();
    useOwn();
  } });
  const buttons = element("div", { className: "buttons" },
    ...ACTIONS.map((label, k) => element("button", { type: "button", textContent: label, onclick: () => action(k + 1) })),
    element("button", { type: "button", textContent: "Load…", onclick: () => pickFile(file, "Load Words", load) }), remove, file,
    element("label", {}, after, element("span", { textContent: "Check after replace" })),
    element("label", {}, element("span", { textContent: "Language:" }), popUp));
  panel.replaceChildren(element("form", {}, buttons, guesses,
    element("button", { type: "button", className: "close", textContent: "×", ariaLabel: "Close", onclick: hide })));

  const ready = (session) => {
    panel.hidden = true;
    give(session);
    session.say("set_learned_words", kept(KEPT) ?? "");
  };
  /** Whether there is all that is needed; without any words the panel does not open. */
  const open = async () => {
    // Its command again is Check Next.
    if (!panel.hidden && !waiting) return action(0);
    panel.hidden = false;
    failed.clear();
    opening += 1;
    let there;
    try {
      // Another language may be chosen while these words are on their way: then it goes by the words of that one, once
      // whoever has chosen it has them too. Before that a check does nothing.
      for (let now; waiting || now !== languages().join();) {
        now = languages().join();
        there = await waited(true);
        await everything;
      }
    } finally {
      opening -= 1;
    }
    // It may have been shut meanwhile.
    if (panel.hidden || !current()) return true;
    panel.hidden = !give(current());
    if (!panel.hidden) action(0);
    // A screen reader is told of what comes in a place that it knows, and this one has just come itself.
    const words = [...guesses.childNodes].map((guess) => guess.textContent).filter(Boolean);
    if (!host?.mute) setTimeout(() => (document.getElementById("said").textContent = words.join(", ")), 100);
    return there;
  };
  /** After anything in the text: whoever goes on typing has ended a check that began by itself. */
  const followText = (s) => began && !s.json("spelling_json").began && show(s);
  /** Return in the text, in Modern: Check, until something is done in the text. Whether it was. */
  const checksByReturn = () => {
    if (panel.hidden || waiting || !current().json("spelling_json").next) return false;
    action(1);
    return true;
  };
  /** Another window of the program has kept something: words, or a language. */
  const learned = async (session) => {
    session.say("set_learned_words", kept(KEPT) ?? "");
    hear();
    await follow();
  };
  /** For the guesses of a right click. `unasked` it is in a quiet moment, and fetches no list that is not here yet, nor
      forgets that one could not be had: Check would ask for that again, and say so twice. */
  const fetchWords = async (unasked) => {
    if (!unasked) failed.clear();
    if (current()) give(current());
    const before = lists.size;
    await getWords(!!unasked, unasked);
    if (lists.size > before && !panel.hidden && !waiting) lookAgain();
  };
  return { open, ready, learned, fetchWords, follow, followText, checksByReturn };
}
