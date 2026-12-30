// Custom ▸ New…, Edit/Delete Style…: a panel beside the text, so that the Font, Size and Style
// menus and the ruler can define the style while it is open, as in WriteNow.

import { keyOf } from "./keys.js";
import { dress, element, say } from "./words.js";

const AFFECTS = ["Font", "Size", "Style", "Color", "Super/Sub", "Left Margin", "First Line Indent", "Right Margin",
  "Alignment", "Line Spacing", "Tabs"];

/** A style's key as this computer has it: Ctrl for ⌘ elsewhere than on a Mac. */
export const keyLabel = (label, mac) => (mac ? label : label.replace("⇧⌘", "Ctrl+Shift+").replace("⌘", "Ctrl+"));

/** Whether a style has this key, with the name the core gives it: "⌘0" or "F6". */
export function isStyleKey(session, label) {
  const { paragraph, character } = session.json("styles_json");
  return [...paragraph, ...character].some((style) => style.key?.label === label);
}

/** A pop-up: `items` are null for a line, or have a value and a text, or the name of a style or key. */
function popup(items, value, change, disabled = false) {
  const select = element("select", { disabled }, ...items.map((item) => (item
    ? element("option", { value: item.value, disabled: !!item.taken }, item.text ? say(item.text) : `${"\u2003".repeat(item.depth ?? 0)}${item.name}`)
    : document.createElement("hr"))));
  select.value = value;
  select.onchange = () => change(+select.value);
  return select;
}

/** Keeps the panel as the core says: `run` does something with the session and refreshes, `focus`
    gives the keyboard back to the text. Returns what to call after every refresh. */
export function buildStyles(panel, session, run, focus, mac) {
  let open = null;
  const button = (textContent, press, props = {}) => element("button", { type: "button", textContent, onclick: press, ...props });
  const leave = (f) => {
    run(f);
    if (!panel.hidden) return;
    focus();
  };

  const definition = (lines) => {
    const shown = element("div", { role: "group", className: "definition", ariaLabel: "Definition" }, ...lines.map((line) =>
      (line === null ? document.createElement("hr") : element("div", {}, line))));
    // In an application a screen reader reads only what has the keyboard, with its description.
    shown.setAttribute("aria-description", lines.filter((line) => line !== null).join(", "));
    return shown;
  };

  /** The Paragraph Style or Character Style dialog. */
  const dialog = (d, styles) => {
    const paragraph = d.kind === "paragraph";
    const title = d.marker ? "Footnote Style" : paragraph ? "Paragraph Style" : "Character Style";
    const list = (paragraph ? styles.paragraph : styles.character.filter((s) => s.number)).map((s) => ({ value: s.number, name: s.name, depth: s.depth }));
    const name = element("input", { type: "text", value: d.name, disabled: d.fixed, autocomplete: "off", spellcheck: false });
    // Without a name there is no OK.
    const ok = element("button", { type: "submit", textContent: "OK", className: "default", disabled: !d.name });
    name.oninput = () => {
      session().say("style_dialog_name", name.value);
      ok.disabled = !name.value;
    };
    const named = (k) => (k.from ? `${keyLabel(k.label, mac)} (instead of ${k.from})` : keyLabel(k.label, mac));
    const keys = session().json("style_keys_json").map((k) => k && { value: k.key, text: named(k), taken: k.taken });
    const choose = (key, next, base) => run((s) => s.call("style_dialog_choose", key, next, base));
    const row = (label, input) => {
      dress(input, { ariaLabel: label });
      return element("label", {}, element("span", { textContent: label }), input);
    };
    const rows = [row("Name:", name), row(mac ? "⌘ Key:" : "Key:", popup(keys, d.key, (k) => choose(k, -1, -1)))];
    if (paragraph) {
      const next = [{ value: 0, text: "This Style" }, null, ...list.map((s) => ({ ...s, taken: s.value === d.number }))];
      rows.push(row("Next paragraph use:", popup(next, d.next, (n) => choose(-1, n, -1))));
    }
    // Not itself or a style based on it. Body Style has none.
    const bases = [{ value: 0, text: "None" }, null, ...list.filter((s) => d.bases.includes(s.value))];
    rows.push(row("Base this style on:", popup(bases, d.based_on, (b) => choose(-1, -1, b), d.number === 1)));
    const boxes = d.affects && element("fieldset", {}, element("legend", { textContent: "Affects:" }),
      ...AFFECTS.slice(0, paragraph ? 11 : 5).map((label, k) => {
        const box = element("input", { type: "checkbox", checked: d.affects[k] });
        box.onchange = () => run((s) => s.call("style_affects", k));
        return element("label", {}, box, element("span", { textContent: label }));
      }));
    // The footnote styles have only these.
    if (d.marker) rows.length = 1;
    const form = element("form", {}, element("h2", { textContent: title }), ...rows,
      ...(boxes ? [boxes] : []), definition(d.definition),
      element("div", { className: "buttons" }, button("Cancel", () => leave((s) => s.say("key", "alt+period"))),
        ok));
    form.onsubmit = (e) => {
      e.preventDefault();
      leave((s) => s.say("key", "Return"));
    };
    return [form, d.fixed ? ok : name];
  };

  /** Edit/Delete Style. */
  const lister = (l) => {
    const act = (action, number = 0) => (action ? leave : run)((s) => s.call("style_list", action, number));
    // Firefox has no dblclick for a button that is no longer there after the click: this list is another one then.
    const choose = (e, r) => {
      act(0, r.number);
      if (e.detail === 2) act(2);
    };
    const rows = l.rows.map((r) => (r
      ? element("button", { type: "button", onclick: (e) => choose(e, r),
        ariaPressed: r.number === l.selected, style: `padding-left:${0.6 + 1.2 * r.depth}rem` }, r.name)
      : document.createElement("hr")));
    const form = element("form", {}, element("h2", { textContent: "Edit/Delete Style" }),
      element("div", { className: "list" }, ...rows), definition(l.definition),
      element("div", { className: "buttons" }, button("Cancel", () => act(3)), button("Delete", () => act(1), { disabled: !l.deletable }),
        element("button", { type: "submit", textContent: "Edit…", className: "default" })));
    form.onsubmit = (e) => {
      e.preventDefault();
      act(2);
    };
    return [form, form.querySelector("[aria-pressed=true]")];
  };

  panel.addEventListener("keydown", (e) => {
    // The Style menu's and the Size menu's keys define the style here too.
    const command = mac ? e.metaKey : e.ctrlKey;
    if (command && !e.altKey && !e.shiftKey && "tbiuhljk".includes(keyOf(e))) {
      e.preventDefault();
      run((s) => s.say("key", `alt+${keyOf(e)}`));
      return;
    }
    const enter = e.key === "Enter" && e.target === panel;
    if (!enter && e.key !== "Escape") return;
    e.preventDefault();
    if (enter) panel.querySelector("form").requestSubmit();
    else leave((s) => (s.json("styles_json").list ? s.call("style_list", 3, 0) : s.say("key", "alt+period")));
  });
  return () => {
    const styles = session().json("styles_json");
    const shown = styles.dialog ?? styles.list;
    panel.hidden = !shown;
    if (!shown) {
      open = null;
      return;
    }
    const kind = styles.dialog ? `dialog ${styles.dialog.kind} ${styles.dialog.editing}` : "list";
    const [form, first] = styles.dialog ? dialog(styles.dialog, styles) : lister(styles.list);
    // What had the keyboard keeps it when the panel is made anew.
    const controls = (f) => [...f.querySelectorAll("input, select, button")];
    const old = panel.firstChild ? controls(panel).indexOf(document.activeElement) : -1;
    panel.replaceChildren(form);
    if (open !== kind) {
      first?.focus();
      if (first instanceof HTMLInputElement) first.select();
    } else if (old >= 0) controls(form)[old]?.focus();
    open = kind;
  };
}

/** The two pop-ups at the bottom of the window (spec/screen.md): the paragraph's style, and to its right the character
    style, in Classic empty for none. Above each stands its name, which Classic does not show. Only a document with a
    style of its own has them. */
export function buildStyleBar(bar, session, act) {
  let shown = "";
  return function show() {
    const styles = session().json("styles_json");
    bar.hidden = !styles.bar;
    const now = JSON.stringify([say("Remove Changes"), styles.bar, styles.paragraph, styles.character, !!(styles.dialog || styles.list)]);
    if (bar.hidden || now === shown) return;
    shown = now;
    const make = (what, another, list, name, apply, fresh, remove) => {
      const items = [{ value: -2, text: another }, { value: -3, text: "Remove Changes" }, null,
        ...list.map((s) => ({ value: s.number, name: s.name, depth: s.depth }))];
      const select = popup(items, list.find((s) => s.name === name)?.number, (n) => act((s) => {
        shown = ""; // Whatever was chosen, it shows again what the text has.
        if (n === -2) s.call(apply, fresh);
        else if (n === -3) s.call("style_remove", remove);
        else s.call(apply, n);
      }), !!(styles.dialog || styles.list));
      return element("label", {}, element("span", { textContent: what }), dress(select, { title: what, ariaLabel: what }));
    };
    bar.replaceChildren(
      make("Paragraph Style", "New Paragraph Style…", styles.paragraph, styles.bar.paragraph, "paragraph_style", 0, 0),
      make("Character Style", "New Character Style…", styles.character, styles.bar.character, "character_style", -1, 1));
  };
}
