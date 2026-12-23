// Edit ▸ Check Spelling…: a panel at the bottom of the window. It takes no keys: they go to the
// text, where the wrong word is selected.

const ACTIONS = ["Check", "Ignore", "Learn", "Forget"];
const KEPT = "writethen.learned";

const element = (tag, props = {}, ...children) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...children);
  return e;
};

/** Fills the panel; `act` runs one of the core's commands and shows the result. Returns `open`,
    which shows it, and `ready`, which gives a new session the words and closes the panel. */
export function buildSpelling(panel, Session, act, focusText) {
  let words;
  const guesses = element("div", { className: "guesses", ariaLive: "polite" });
  const after = element("input", { type: "checkbox", checked: true });
  const show = (s) => {
    const now = s.json("spelling_json");
    after.checked = now.check_after_replace;
    guesses.replaceChildren(...now.guesses.map((guess, k) =>
      element("button", { type: "button", textContent: guess, disabled: now.used, onclick: () => run((s) => s.call("use_guess", k)) })), now.message);
  };
  const run = (f) => act((s) => {
    f(s);
    show(s);
  });
  const action = (k) => run((s) => {
    s.call("spelling", k);
    // Learn and Forget: for the next documents, and for the next visit where the browser keeps it.
    if (k === 3 || k === 4) try { localStorage.setItem(KEPT, s.text("learned_words")); } catch { /* not kept */ }
  });
  const hide = () => {
    panel.hidden = true;
    act((s) => s.call("spelling", 6));
    focusText();
  };
  after.addEventListener("change", () => action(5));
  panel.replaceChildren(element("form", {},
    element("div", { className: "buttons" },
      ...ACTIONS.map((label, k) => element("button", { type: "button", textContent: label, onclick: () => action(k + 1) })),
      element("label", {}, after, " Check after replace")),
    guesses,
    element("button", { type: "button", className: "close", textContent: "×", ariaLabel: "Close", onclick: hide })));

  const ready = (session) => {
    panel.hidden = true;
    if (words) session.setWords(words);
    try { session.say("set_learned_words", localStorage.getItem(KEPT) ?? ""); } catch { /* none */ }
  };
  const open = async (session) => {
    if (!words) {
      const list = await fetch("words/english.txt");
      if (!list.ok) return false;
      words = Session.words(await list.text());
      session.setWords(words);
    }
    panel.hidden = false;
    action(0);
    return true;
  };
  return { open, ready };
}
