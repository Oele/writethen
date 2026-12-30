// Edit ▸ Find/Replace…: a panel at the bottom of the window that stays while the text is worked on.

import { keyOf } from "./keys.js";
import { preferences } from "./preferences.js";
import { element } from "./words.js";

const BOXES = ["Find Backward", "Wrap Around", "Whole Word", "Match Case"];
const ACTIONS = ["Find", "Replace", "Replace, then Find", "Replace All"];

const SIGNS = { "\t": "^T", "^": "^^" };

/** Pastes into a field, with the signs for what it cannot hold: ^T a tab, ^R a return (spec/find.md). */
const pasteSigns = (e) => {
  const text = e.clipboardData.getData("text/plain");
  if (!/[\t\r\n^]/.test(text)) return;
  e.preventDefault();
  document.execCommand("insertText", false, text.replace(/\r\n?|[\n\t^]/g, (c) => SIGNS[c] ?? "^R"));
};

/** Fills the panel; `run(find, replace, options, action)` does what a button says. Returns what
    shows it, given the core's state, with the keyboard in the first field or in the one to replace with. */
export function buildFind(panel, run, close, mac) {
  const inputs = ["Find text:", "Replace with:"].map((label) => {
    const input = element("input", { type: "text", ariaLabel: label, autocomplete: "off", spellcheck: false, onpaste: pasteSigns });
    // Return took the word that an iPad had in mind, and that was looked for.
    for (const name of ["autocorrect", "autocapitalize"]) input.setAttribute(name, "off");
    return { input, row: element("label", {}, element("span", { textContent: label }), input) };
  });
  const [find, replace] = inputs.map((i) => i.input);
  const boxes = BOXES.map((label) => element("input", { type: "checkbox", ariaLabel: label }));
  const press = (action) =>
    run(find.value, replace.value, boxes.reduce((sum, b, k) => sum + (b.checked ? 1 << k : 0), 0), action);
  const buttons = ACTIONS.map((label, k) => {
    const button = element("button", { type: k ? "button" : "submit", textContent: label, className: k ? "" : "default" });
    if (k) button.onclick = () => press(k + 1);
    return button;
  });
  const form = element("form", {},
    ...inputs.map((i) => i.row),
    element("div", { className: "buttons" }, ...buttons),
    element("div", { className: "boxes" }, ...boxes.map((b, k) =>
      element("label", { className: k === 1 ? "wrap" : "" }, b, element("span", { textContent: BOXES[k] })))),
    element("button", { type: "button", className: "close", textContent: "×", ariaLabel: "Close", onclick: () => hide() }));
  const hide = () => {
    panel.hidden = true;
    close();
  };
  form.addEventListener("submit", (e) => {
    e.preventDefault();
    press(1);
  });
  // While the panel has the keyboard ⌘F is Find Next (spec/menus.md, "Dimmed items"), and ⌘G finds again.
  panel.addEventListener("keydown", (e) => {
    if (e.key === "Escape") hide();
    else if (e.key === "Enter" && e.target === panel) press(1);
    else if ((mac ? e.metaKey : e.ctrlKey) && !e.shiftKey && !e.altKey && "fg".includes(keyOf(e))) press(1);
    else if (!mac && !preferences().classic && e.ctrlKey && !e.shiftKey && !e.altKey && keyOf(e) === "h") goTo(replace);
    else return;
    e.preventDefault();
  });
  panel.replaceChildren(form);
  const goTo = (field) => {
    field.focus();
    field.select();
  };
  return (state, toReplace) => {
    if (panel.hidden) {
      [find.value, replace.value] = [state.find, state.replace];
      boxes.forEach((b, k) => (b.checked = !!(state.options & (1 << k))));
      panel.hidden = false;
    }
    goTo(toReplace ? replace : find);
  };
}
