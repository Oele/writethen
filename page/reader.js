// What a screen reader finds of the text, which is drawn on a canvas and so is nothing to it. The field that
// gets the keys has the lines round the insertion point in it, with the same selected (wt_reading_json): the
// reader says them as those of any other field. It works the other way round too: what the reader, a voice
// or a keyboard that corrects words does to the field is done to the document.

import { say } from "./words.js";

/** The styles by their bits in wt_format_json. */
const STYLES = [["Bold", 1], ["Italic", 2], ["Outline", 8], ["Shadow", 16], ["Condense", 32], ["Extend", 64]];

/** How long a window takes at most, in milliseconds, before the text has the keyboard for good. */
const OPENING = 5000;

/** In a field with so much text a small change is made as typing would, as the browser takes much longer for another
    value: 40 milliseconds for as many pages as whoever listens has. */
const LONG = 10000;

/** What of `before` has become something else in `now`: from where to where, and what is there instead. */
function difference(before, now) {
  const most = Math.min(now.length, before.length);
  let [from, after] = [0, 0];
  while (from < most && now[from] === before[from]) from++;
  while (after < most - from && now.at(-1 - after) === before.at(-1 - after)) after++;
  // Not between the two halves of a character.
  if (/[\ud800-\udbff]/.test(before[from - 1] ?? "")) from--;
  if (/[\udc00-\udfff]/.test(before[before.length - after] ?? "")) after--;
  return { start: from, end: before.length - after, typed: now.slice(from, now.length - after) };
}

/** Takes the keyboard from `element` and gives it back after `change`, which nothing in the page hears of. */
function anew(element, change = () => {}) {
  const quiet = (e) => e.stopImmediatePropagation();
  const kinds = ["blur", "focus", "focusin", "focusout"];
  kinds.forEach((kind) => window.addEventListener(kind, quiet, true));
  element.blur();
  change();
  element.focus({ preventScroll: true });
  kinds.forEach((kind) => window.removeEventListener(kind, quiet, true));
}

/** `keys` is the field, `said` an element whose text is spoken when it changes. `session` gives the session,
    and `act` does something with it and shows the result. `steps` has Undo and Redo, by the names that a browser has for
    its own. `mute` is host.js's. */
export function buildReader(keys, said, session, act, steps, mute) {
  let told = { text: "", start: 0, end: 0 }; // what the field was given last
  let composing = false;
  let moved = false; // whether it has just been said where the insertion point is
  let filling = false;

  /** The field gets what is round the insertion point now, and where that has come to is said. */
  function show() {
    if (composing) return;
    const before = told;
    told = session().json("reading_json");
    moved = told.place !== before.place;
    if (keys.value !== told.text) fill();
    select();
    if (moved) said.textContent = before.place ? told.place : "";
  }
  /** The field gets the text. WebKitGTK tells a reader of a field with another value that all of it is gone and
      all of it has come, and Orca reads that out from beginning to end. So a small change is made as somebody's
      typing would, and another page comes while the field is not there. What else has come, as a table's cell, is
      to be read. */
  function fill() {
    const { start, end, typed } = difference(keys.value, told.text);
    const isSmall = typed.length <= 200;
    if (mute ? document.activeElement !== keys || (moved && !told.place.startsWith(say("Page {1}").split("{")[0]))
      : moved || !isSmall || told.text.length < LONG || document.activeElement !== keys) {
      keys.value = told.text;
    } else if (moved || !isSmall) {
      anew(keys, () => {
        keys.style.display = "none";
        keys.offsetHeight;
        keys.value = told.text;
        keys.style.display = "";
        keys.offsetHeight;
      });
    } else {
      filling = true;
      keys.setSelectionRange(start, end);
      document.execCommand(typed ? "insertText" : "delete", false, typed);
      filling = false;
      if (keys.value !== told.text) keys.value = told.text;
    }
  }
  function select() {
    keys.setSelectionRange(told.start, told.end, told.backward ? "backward" : "forward");
  }

  /** What has happened to the field's text: from where to where something else has come. */
  function changed() {
    const { value } = keys;
    const { text, start, end } = told;
    // Typed in the place of what was selected, or something else, that the words round it tell.
    const length = value.length - text.length + end - start;
    if (length >= 0 && value.startsWith(text.slice(0, start)) && value.endsWith(text.slice(end))) {
      return { start, end, typed: value.slice(start, start + length) };
    }
    return difference(text, value);
  }
  function take() {
    if (filling || keys.value === told.text) return;
    const { start, end, typed } = changed();
    act((s) => {
      if (start !== told.start || end !== told.end) s.call("read_at", start, end, 0);
      if (typed) s.say("type", typed.replaceAll("\n", "\r"));
      else s.say("key", "BackSpace");
    });
  }
  keys.addEventListener("compositionstart", () => (composing = true));
  keys.addEventListener("compositionend", () => {
    composing = false;
    take();
  });
  keys.addEventListener("input", (e) => e.isComposing || take());
  /** Ends a composition, before a press: not every browser does that for a finger, and what was composed would come where
      the insertion point has gone to, or too late for the command. */
  const settle = () => composing && anew(keys);

  // After a dialog Chromium has forgotten where it was.
  keys.addEventListener("focus", () => composing || select());
  // How to go somewhere else is said once, and not each time that one comes back. As the window opens the first dialog
  // takes the keyboard, or the program does for a moment (focus_anew in desktop/src/windows/web.rs), before it is heard.
  keys.addEventListener("blur", () => performance.now() < OPENING || keys.removeAttribute("aria-describedby"));
  // The browser's own Undo, from its menu or a tablet's keyboard, would take letters out of the document: the core has the
  // steps. From an empty field elsewhere it comes here too, and is not for the text.
  keys.addEventListener("beforeinput", (e) => {
    if (!/^history/.test(e.inputType)) return;
    e.preventDefault();
    if (document.activeElement === keys) steps[e.inputType]();
  });

  // The keys that move are the core's; this is somebody else, such as the reader or a braille display.
  document.addEventListener("selectionchange", () => {
    if (composing || document.activeElement !== keys || keys.value !== told.text) return;
    const [start, end] = [keys.selectionStart, keys.selectionEnd];
    if (start === told.start && end === told.end) return;
    const now = performance.now();
    if (now - left < 100) return select();
    before = { ...told, now };
    const all = end > start && start === 0 && end === told.text.length;
    act((s) => (all ? s.say("key", "alt+a") : s.call("read_at", start, end, keys.selectionDirection === "backward" ? 1 : 0)));
  });
  // Safari forgets it too, just before the window loses the keyboard to its question whether the page may download: after
  // the first Save one would type at the start of the document.
  let before = { now: -1000 };
  let left = -1000; // when the window lost the keyboard
  window.addEventListener("blur", () => {
    left = performance.now();
    if (left - before.now < 100) act((s) => s.call("read_at", before.start, before.end, before.backward ? 1 : 0));
  });

  /** Says how letters look now, if that is not as before, where the insertion point has stayed. */
  function tell(before, now) {
    if (moved) return;
    const turned = (name, on) => say(on ? `${name} on` : `${name} off`, "looks");
    const looks = STYLES.filter(([, bit]) => (before.style ^ now.style) & bit).map(([name, bit]) => turned(name, now.style & bit));
    if (before.strike !== now.strike) looks.push(turned("Strike Thru", now.strike));
    if (!before.underline !== !now.underline) looks.push(turned("Underline", now.underline));
    if (before.vertical !== now.vertical) looks.push(say(now.vertical > 0 ? "Superscript" : now.vertical ? "Subscript" : "No superscript or subscript"));
    if (before.font !== now.font) looks.push(now.font);
    if (before.size !== now.size) looks.push(say(`${now.size} point`));
    const [was, is] = [before, now].map(({ ruler }) => ["Align left", "Justify", "Centre", "Align right"][ruler.alignment]);
    if (was !== is) looks.push(say(is));
    if (looks.length) said.textContent = looks.join(", ");
  }

  /** Says what has been selected, with the rest of its line, to who is in another field, as that of Find: the reader
      follows only what has the keyboard. */
  function tellSelected() {
    if (document.activeElement === keys || told.start === told.end) return;
    const [line] = told.text.slice(told.start).split("\n");
    said.textContent = moved ? `${told.place}: ${line}` : line;
  }

  /** `backward`: whether what is selected ends at its start. `composed`: what is being composed with an input method or a
      dead key, which the document does not have yet. */
  return {
    show, settle, tell, tellSelected,
    get backward() { return !!told.backward; },
    get composed() { return composing && keys.value !== told.text ? changed().typed : ""; },
  };
}

/** For a program whose web view leaves a screen reader without some of it (host.js): `say` gets what is in the
    elements that are to be read out when they change, and what has the keyboard is told anew when the window gets
    that back, as after a dialog of the system's. */
export function buildVoice(say) {
  const LIVE = "[role=status], [aria-live]";
  new MutationObserver((changes) => {
    const changed = new Set(changes.map(({ target }) => (target.closest ? target : target.parentElement)?.closest(LIVE)));
    for (const element of changed) {
      if (!element?.checkVisibility()) continue;
      const texts = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
      const words = [];
      while (texts.nextNode()) if (texts.currentNode.data.trim()) words.push(texts.currentNode.data.trim());
      if (words.length) say(words.join(", "));
    }
  }).observe(document.body, { subtree: true, childList: true, characterData: true, attributeFilter: ["hidden"] });

  window.addEventListener("focus", () => setTimeout(() => {
    const now = document.activeElement;
    // A field with something typed in it would take that for finished.
    if (now !== document.body && !now.matches("input:not([type=checkbox], [type=radio])")) anew(now);
  }));
}
