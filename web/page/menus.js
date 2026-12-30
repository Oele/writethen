// The menu bar, with WriteNow's menus and items.

import { FIREFOX } from "./core.js";
import { CLASSIC, more, others, showNames } from "./fonts.js";
import { ZOOMS } from "./desk.js";
import { host } from "./host.js";
import { MAC } from "./keys.js";
import { preferences } from "./preferences.js";
import { isStyleKey, keyLabel } from "./styles.js";
import { element, say } from "./words.js";

/** For a press of the pointer that leaves the keyboard where it is, and selects nothing. The press of the mouse that comes
    next has a part in it too: Safari on an iPhone and an iPad sends one after a finger's all the same, and took the
    keyboard away. In Firefox it is the only one, as the mouse could not drag a scroll bar any more, but a dimmed
    button gets none. */
export function leaveKeyboard(e) {
  if (!FIREFOX || e.target.closest(":disabled")) e.preventDefault();
  left = true;
}
let left = false;
window.addEventListener("pointerdown", () => (left = false), true);
window.addEventListener("mousedown", (e) => left && e.preventDefault(), true);

// An item has a `label` in English, by which the core knows it too, or the `name` of a font, a style or a document. One
// with `checked` is one of several, of which one is; with `toggles` too it is on or off by itself.
const LINE = null;
const key = (label, k) => ({ label, key: k, run: (c) => c.key(k) });
const call = (label, f, ...args) => ({ label, run: (c) => c.call(f, ...args) });
/** Applies a style, or with Option (Alt) opens it, to be changed. */
const styled = (f, number) => (c, e) => (e.altKey ? c.call("style_list", 4, number) : c.call(f, number));
const named = (label, command, k) => ({ label, key: k, run: (c) => c[command]() });
/** One of the styles. What looks different with it is drawn so, by the class of its name (style.css). */
const style = (label, item, k) => ({ label, key: k, look: label.toLowerCase().replace(" ", "-"), run: (c) => c.call("style", item) });

/** Keys that a browser keeps for itself (docs/features.md), which its menus do not promise: Safari some of its own.
    An installed page has a window without tabs, and there Chromium gives it all of them. */
const KEPT = /^Apple/.test(navigator.vendor)
  ? ["alt+t", "alt+shift+n", "alt+o", "alt+m", "alt+h", "alt+l", "alt+1", "alt+2", "alt+3", "alt+4"]
  : matchMedia("(display-mode: standalone)").matches ? [] : ["alt+t", "alt+shift+n", "alt+shift+t", "alt+shift+w"];
const isKept = (k) => !host && KEPT.includes(k);

/** The key of an item that has another one in each look, or none: Classic has WriteNow's. */
const byLook = (modern, classic) => (preferences().classic ? classic : modern);

// Insert Table, or Text to Table while text is selected.
const tableItems = (item) => [
  named(item === 2 ? "Text to Table…" : "Insert Table…", "table", "alt+shift+t"), call("Table to Text", "table_to_text"),
];

/** How large the pages show, which is WriteThen's own: `zoom` says how large now (desk.js). */
let zoom;
const percent = () => Math.round(zoom.zoom * 100);
function sizeItems(s) {
  const { chosen } = zoom;
  // One that a hand has made with the wheel stands among the others.
  const sizes = chosen === "fit" || ZOOMS.includes(chosen) ? ZOOMS : [...ZOOMS, chosen].sort((a, b) => a - b);
  return [
    ...sizes.map((n) => ({
      label: `${n}%`, key: n === 100 && !isStyleKey(s, "⌘0") && byLook("alt+0"), checked: n === chosen, run: (c) => c.zoom(n),
    })),
    { label: "Fit Width", checked: chosen === "fit", run: (c) => c.zoom("fit") },
  ];
}

/** The two pop-ups at the right of the bar, beside the menus: a name for who does not see where they are, what each
    shows, and its items. */
const POP_UPS = [
  ["Zoom", () => `${percent()}%`, sizeItems],
  ["Look & Feel", () => (preferences().classic ? "Classic" : "Modern"), () => {
    const { classic } = preferences();
    const look = (label, is) => ({ label, checked: classic === is, run: (c) => c.look(is) });
    return [look("Modern", false), look("Classic", true)];
  }],
];

/** The end of the View menu in a program that gives each document a window; `window` keeps an item apart from the
    commands, whatever its document is called. */
const windowItems = ({ windows, cleanUp, sendBehind }) => [
  LINE, { ...named("Clean Up Windows…", "cleanUp"), off: !cleanUp },
  { ...named("Send Window Behind", "sendBehind", byLook(null, "alt+=")), off: !sendBehind }, LINE,
  ...windows.map(({ window, name, front }) => ({ name, window, checked: front, run: (c) => c.raise(window) })),
];

// `off` dims an item; those the core dims as things are (`dimmed_json`) need not say so.
const MENUS = {
  File: (s) => [
    // In a browser its own New Window and Close Tab have these two keys.
    named("New", "new", host && "alt+n"), named("Open…", "open", "alt+o"), named("Insert Document/Graphic…", "insertFile"), LINE,
    ...(host ? [named("Close", "close", "alt+w")] : []), named("Save", "save", "alt+s"), named("Save As…", "saveAs", !isStyleKey(s, "⇧⌘S") && byLook("alt+shift+s")),
    { ...call(s.call("revert_item") === 2 ? "Revert to Backup" : "Revert to Saved", "revert"), off: !s.call("revert_item") }, LINE,
    named("Page Setup…", "pageSetup", "alt+shift+u"), named("Print Preview", "preview", "alt+shift+p"),
    named("Print…", "print", "alt+p"), named("Merge…", "merge"), named("Merge Helper", "mergeHelper", byLook(!MAC && "alt+m", "alt+m")), LINE,
    named("Save As Default Document…", "saveAsDefault"), named("WriteThen Preferences…", "preferences"),
    named("About WriteThen…", "about"), ...(host ? [LINE, named("Quit", "quit", "alt+q")] : []),
  ],
  Edit: (s) => {
    // WriteNow's one item does both.
    const [undo, redo] = [s.text("undo_item"), s.text("redo_item")];
    const nothing = ["Undo", "Redo", "Can't Undo"];
    const selected = s.json("count_json").of === "selection";
    return [
      { ...named(undo, "undo", "alt+z"), off: nothing.includes(undo) },
      ...(preferences().classic ? [] : [{ ...named(redo, "redo", MAC ? "alt+shift+z" : "alt+y"), off: nothing.includes(redo) }]), LINE,
      named("Cut", "cut", "alt+x"), named("Copy", "copy", "alt+c"), named("Paste", "paste", "alt+v"), call("Clear", "clear"), key("Select All", "alt+a"), LINE,
      named("Find/Replace…", "find", "alt+f"), named("Find Again", "findAgain", "alt+g"), LINE,
      named(s.json("spelling_json").next ? "Check Next" : "Check Spelling…", "spelling", "alt+e"),
      named(selected ? "Count Selection…" : "Count…", "count"), named("Change Case…", "changeCase", "alt+shift+w"), LINE,
      named(document.getElementById("clipboard").hidden ? "Show Clipboard" : "Hide Clipboard", "clipboard"),
    ];
  },
  Format: (s) => [
    key("Insert New Header", "alt+shift+h"), key("Insert New Footer", "alt+shift+f"),
    key("Insert New Footnote", "alt+shift+n"), LINE,
    ...tableItems(s.call("table_item")), LINE,
    call("Insert Page #", "insert", 0), named("Insert Date/Time…", "date"),
    { ...call("Insert Soft Hyphen", "insert", 1), key: byLook("alt+shift+minus", "alt+minus") }, LINE,
    named("Insert Horizontal Line…", "line"), LINE,
    { ...call("Page Break", "insert", 2), key: "alt+shift+b" }, call("Column Break", "insert", 3),
    key("Keep on Same Page", "alt+shift+k"), key("Allow to Cross Page", "alt+shift+a"),
    // WriteThen's own. It defines a paragraph style too, as the ruler does.
    ...(preferences().classic ? [] : [LINE, {
      ...named("Space Between Paragraphs…", "paragraphSpace"), defines: s.json("styles_json").dialog?.kind === "paragraph",
    }]),
  ],
  Custom: (s) => {
    const styles = s.json("styles_json");
    return [
      key("Copy Ruler", "alt+1"), key("Paste Ruler", "alt+2"), LINE,
      key("Copy Font-Size-Style", "alt+3"), key("Paste Font-Size-Style", "alt+4"), LINE,
      { heading: "Paragraph Styles" },
      { ...call("New…", "paragraph_style", 0), key: "alt+shift+y" }, call("Remove Changes", "style_remove", 0),
      ...styles.paragraph.map((p) => ({
        name: `${"\u2003".repeat(p.depth)}${p.name}`, checked: p.checked, note: p.key?.label, run: styled("paragraph_style", p.number),
      })), LINE,
      { heading: "Character Styles" },
      call("New…", "character_style", -1), call("Remove Changes", "style_remove", 1),
      ...styles.character.map((p) => ({
        name: p.name, checked: p.checked, note: p.key?.label, run: styled("character_style", p.number),
      })), LINE,
      { ...call("Edit/Delete Style…", "edit_delete_style"), key: "alt+shift+e" },
      { ...call("Add to Style", "add_to_style"), key: byLook("alt+shift+x", "alt+shift+z") }, named("Import Styles…", "importStyles"),
    ];
  },
  Font: (s) => {
    const { font } = s.json("format_json");
    const choose = (f) => ({ name: f, checked: f === font, font: f, run: (c) => c.font(f) });
    const own = CLASSIC.includes(font) || others().includes(font) ? [] : [font];
    return [
      ...[...CLASSIC, ...own].map(choose), ...(others().length ? [LINE, ...others().map(choose)] : []),
      ...(more() ? [LINE, { label: "This Computer’s Fonts…", run: (c, e, again) => c.findFonts().then((some) => some && again()) }] : []),
    ];
  },
  Size: (s) => {
    const { size } = s.json("format_json");
    return [
      ...[9, 10, 12, 14, 18, 24, 36, 48, 60, 72].map((n) => ({ ...call(`${n} Point`, "size", n), checked: n === size })),
      LINE, named("Other…", "size", "alt+shift+o"), LINE, key("Smaller", "alt+j"), key("Larger", "alt+k"),
    ];
  },
  Style: (s) => {
    const f = s.json("format_json");
    const bit = (label, item, b, k) => ({ ...style(label, item, k), checked: !!(f.style & b), toggles: true });
    const line = (label, k, shortcut) => ({ ...style(label, 19 + k, shortcut), checked: f.underline === k });
    const { dialog } = s.json("styles_json");
    const opacity = dialog?.kind !== "character" || dialog.marker ? [] : [
      { ...call("Opaque", "style_transparent", 0), checked: !dialog.transparent },
      { ...call("Transparent", "style_transparent", 1), checked: dialog.transparent }, LINE,
    ];
    return [
      ...opacity,
      { ...style("Plain Text", 0, "alt+t"), checked: !f.style && !f.strike },
      bit("Bold", 1, 1, "alt+b"), bit("Italic", 2, 2, "alt+i"), bit("Outline", 4, 8), bit("Shadow", 5, 16),
      bit("Condense", 6, 32), bit("Extend", 7, 64), { ...style("Strike Thru", 8), checked: f.strike, toggles: true }, LINE,
      { heading: "Underline" }, line("Single", 1, "alt+u"),
      ...["Double", "Thick", "Gray", "Charcoal", "Dashed", "Dotted"].map((u, k) => line(u, 2 + k)), LINE,
      named("Color…", "colour"), LINE,
      { ...style("Superscript", 9, dialog ? "alt+h" : byLook("alt+period", "alt+h")), checked: f.vertical > 0 },
      { ...style(byLook("No Superscript or Subscript", "None"), 11), checked: !f.vertical },
      { ...style("Subscript", 10, "alt+l"), checked: f.vertical < 0 },
    ];
  },
  View: (s) => {
    const { view } = s.json("view_json");
    const shows = (label, k, kind, shortcut) => ({ ...call(label, "show_view", k), key: shortcut, checked: view === kind });
    const isBack = view !== "document" && !preferences().classic;
    return [
      isBack ? { ...call("Back to the Text", "show_view", 0), key: "alt+d" } : shows("Document View", 0, "document", "alt+d"), shows("Header/Footer View", 1, "headerfooter"),
      shows("Footnote View", 2, "footnotes"), LINE,
      { ...call(s.call("markers", 1) ? "Hide Markers" : "Show Markers", "markers", 0), key: byLook("alt+shift+d", "alt+y") },
      { ...call(s.call("invisibles", 1) ? "Hide Invisibles" : "Show Invisibles", "invisibles", 0), key: "alt+;" },
      call(s.call("graphics_hidden", 1) ? "Show Graphics" : "Hide Graphics", "graphics_hidden", 0), LINE,
      call("Go to Selection", "go_to_selection"), named("Go to Page…", "goToPage", "alt+shift+g"), LINE,
      { ...named("Zoom In", "zoomIn", byLook("alt+plus", "alt+shift+period")), off: percent() >= ZOOMS.at(-1) },
      { ...named("Zoom Out", "zoomOut", byLook("alt+minus", "alt+shift+comma")), off: percent() <= ZOOMS[0] },
      ...(host ? windowItems(host.windows()) : []),
    ];
  },
  // WriteThen's own.
  Help: () => [named("WriteThen Guide", "guide", "help")],
};

/** The tools for the cells of a table, in the order of the core's numbers, from 1. */
export const TOOLS = [
  "Add Columns", "Add Rows", "Remove Columns", "Remove Rows", "Split Cells into Rows", "Split Cells into Columns", "Join Cells", "Fill…", "Borders…",
];

/** The menu of a right click in the text, with what fits what is there: `on` a "Header", "Footer" or "Footnote" of
    the page, which `edit` opens, or on a `picture`, which is chosen then. */
const contextItems = (s, { on, edit, picture }) => {
  const guesses = on ? [] : s.json("guesses_json");
  return [
    ...(on ? [{ label: { Header: "Edit Header", Footer: "Edit Footer", Footnote: "Edit Footnote" }[on], run: edit }, LINE] : []),
    ...(guesses.length ? [{ heading: "Spelling" }, ...guesses.map((name) => ({ name, run: (c) => c.guess(name) })), LINE] : []),
    named("Cut", "cut", "alt+x"), named("Copy", "copy", "alt+c"), named("Paste", "paste", "alt+v"), call("Clear", "clear"), LINE,
    picture ? { ...call("Original Size", "original_size", 0), off: !s.call("original_size", 1) } : key("Select All", "alt+a"),
    ...(s.call("table_item") === 3
      ? [LINE, ...TOOLS.map((label, k) => ({ label, off: k === 6 && !s.call("can_join"), run: (c) => c.tool(k + 1) }))] : []),
  ];
};

/** How near to its end a menu goes on, and how far each time, in pixels. */
const ROLLS = 16;
/** So many names of fonts stand together, for the browser to pass over as long as they are out of sight (style.css). */
const BLOCK = 50;

/** Fills the bar. `pages` says how large the pages show. `focus` gives the keyboard back to the text. Returns `enter`,
    which goes to the bar with the keyboard; `isDimmed`: whether the item with a key is dimmed, as the key does nothing
    then either; `tell`, for when the document's name, whether it has changes, or what a pop-up shows is another; and `openContext`, for the menu
    of a right click. */
export function buildMenus(bar, session, commands, pages, focus, mac) {
  zoom = pages;
  const shown = (k) => {
    if (k === "help") return mac ? "⌘?" : "F1";
    const parts = k.split("+");
    const last = { plus: "+", minus: "-", period: ".", comma: "," }[parts.at(-1)] ?? parts.at(-1).toUpperCase();
    const shift = parts.includes("shift");
    return mac ? `${shift ? "⇧" : ""}⌘${last}` : `Ctrl+${shift ? "Shift+" : ""}${last}`;
  };
  const isOff = (item, dimmed) => item.off ?? (item.window === undefined && dimmed.includes(item.label));
  const context = element("div", {
    id: "context", className: "items", role: "menu", ariaLabel: "Context menu", tabIndex: -1, hidden: true,
  });
  const titles = [];
  const isOpen = () => bar.querySelector(".open");
  let endNames;
  const close = () => {
    endNames?.();
    titles.forEach((title) => {
      title.parentElement.classList.remove("open");
      title.ariaExpanded = "false";
    });
    if (context.hidden) return;
    context.hidden = true;
    focus();
  };
  /** What a command looks like in its menu. */
  const entry = (item, off, again) => {
    const label = element("span", { className: item.look ?? "" }, item.name ?? say(item.label));
    const button = element("button", { className: item.font ? "font" : "", disabled: !!off, tabIndex: -1 }, label);
    button.role = item.checked === undefined ? "menuitem" : item.toggles ? "menuitemcheckbox" : "menuitemradio";
    if (item.checked !== undefined) button.ariaChecked = !!item.checked;
    button.classList.toggle("checked", !!item.checked);
    const shortcut = item.key ? !isKept(item.key) && shown(item.key) : item.note && keyLabel(item.note, mac);
    if (shortcut) {
      button.append(element("kbd", { ariaHidden: "true" }, shortcut));
      button.setAttribute("aria-keyshortcuts", shortcut.replace("Ctrl", "Control").replace("⇧", "Shift+").replace("⌘", "Meta+").replace("++", "+Plus"));
    }
    button.addEventListener("click", (e) => {
      close();
      // As after a click with the mouse: a menu that has gone would leave nothing with the keyboard after a dialog.
      if (bar.contains(document.activeElement)) focus();
      item.run(commands, e, again);
    });
    return button;
  };
  /** Puts the items in a list; `off` dims all but what defines the style whose dialog is open. Returns the buttons that are
      the name of a font, with that. */
  const fill = (list, items, off, again) => {
    const dimmed = session().json("dimmed_json");
    list.replaceChildren();
    const fonts = new Map();
    let place = list; // the list, or what stands under a heading
    for (const item of items) {
      if (item === LINE) {
        place = list;
        list.append(document.createElement("hr"));
      } else if (item.heading) {
        place = element("div", { role: "group", ariaLabel: item.heading }, element("h2", { textContent: item.heading, ariaHidden: "true" }));
        list.append(place);
      } else {
        if (item.font && fonts.size && fonts.size % BLOCK === 0) list.append((place = element("div", { className: "block", role: "none" })));
        const button = entry(item, (off && !item.defines) || isOff(item, dimmed), again);
        place.append(button);
        if (item.font) fonts.set(button, item.font);
      }
    }
    for (const block of list.querySelectorAll(".block")) block.style.setProperty("--rows", block.childElementCount);
    return fonts;
  };
  const open = (menu, items) => {
    close();
    const list = menu.querySelector(".items");
    // While a style is being defined only what defines it works, and Help.
    const styles = session().json("styles_json");
    const off = items !== MENUS.Help && !pops.contains(menu) && (styles.list || (styles.dialog && ![MENUS.Font, MENUS.Size, MENUS.Style].includes(items)));
    const fonts = fill(list, items(session()), off, () => open(menu, items));
    menu.classList.add("open");
    if (fonts.size) endNames = showNames(list, fonts, !preferences().plainFonts);
    // As high as there is room for under the bar.
    list.style.setProperty("--top", `${menu.getBoundingClientRect().bottom}px`);
    list.classList.remove("long");
    list.classList.toggle("long", list.scrollHeight > list.clientHeight);
    // The last ones would go over the edge of a narrow window.
    list.style.left = "";
    // The window need not be a whole number of pixels wide, and clientWidth is one: past the edge by less than one, the
    // whole page would get scroll bars.
    const over = list.getBoundingClientRect().right - document.documentElement.getBoundingClientRect().right;
    if (over > 0) list.style.left = `${-Math.ceil(over)}px`;
    menu.firstChild.ariaExpanded = "true";
  };

  // The keys, as in any menu bar: the arrows, Home and End, a letter, Return and Escape.
  const entries = () => [...bar.querySelectorAll(".open .items button:enabled")];
  /** Goes to a title, and opens its menu if one is open. */
  const goTo = (title) => {
    title.focus();
    if (isOpen()) title.show();
  };
  const step = (list, by) => {
    const at = list.indexOf(document.activeElement);
    return list.at(at < 0 ? (by > 0 ? 0 : -1) : (at + by) % list.length);
  };
  /** The next item, or title, that begins with a letter; null if the key is none. */
  const lettered = (list, { key, ctrlKey, metaKey, altKey }) => {
    if (!/^\S$/.test(key) || ctrlKey || metaKey || altKey) return null;
    const at = list.indexOf(document.activeElement);
    const starts = (b) => b.textContent.trim().toLowerCase().startsWith(key.toLowerCase());
    return [...list.slice(at + 1), ...list.slice(0, at + 1)].find(starts);
  };
  const move = (e) => {
    const { key } = e;
    const menu = isOpen();
    const inMenu = menu && entries().includes(document.activeElement);
    const title = menu?.firstChild ?? document.activeElement;
    if (key === "ArrowLeft" || key === "ArrowRight") {
      goTo(titles.at((titles.indexOf(title) + (key === "ArrowRight" ? 1 : -1)) % titles.length));
      if (inMenu) entries()[0]?.focus();
    } else if (key === "ArrowDown" || key === "ArrowUp") {
      if (!menu) title.show();
      step(entries(), key === "ArrowDown" ? 1 : -1)?.focus();
    } else if (key === "Home" || key === "End") {
      const list = inMenu ? entries() : titles;
      (inMenu ? (b) => b.focus() : goTo)(list.at(key === "Home" ? 0 : -1));
    } else if (key === "Escape") {
      close();
      if (inMenu) goTo(title);
      else focus();
    } else {
      const next = lettered(inMenu ? entries() : titles, e);
      if (next === null) return;
      if (next) (inMenu ? (b) => b.focus() : goTo)(next);
    }
    e.preventDefault();
    e.stopPropagation();
  };
  bar.addEventListener("keydown", (e) => {
    // Return and the space bar open a menu with its first item; on an item they are a click.
    if ((e.key === "Enter" || e.key === " ") && titles.includes(e.target)) {
      e.preventDefault();
      e.target.show();
      entries()[0]?.focus();
    } else move(e);
  });
  // A menu opened with the mouse, while the text has the keyboard.
  document.addEventListener("keydown", (e) => {
    if (isOpen() && !bar.contains(e.target) && /^(Arrow|Escape)/.test(e.key)) move(e);
  }, true);
  bar.addEventListener("focusin", ({ target }) => titles.includes(target) && titles.forEach((t) => (t.tabIndex = t === target ? 0 : -1)));
  bar.addEventListener("focusout", (e) => e.relatedTarget && !bar.contains(e.relatedTarget) && close());

  // With the mouse a menu opens as the button goes down. Who lets go on the title finds it open, and who holds the button
  // down until the pointer is on a command chooses that by letting go, as in the menus of a system.
  let press = null; // from then on: where the pointer is, and the title whose menu was open already, if any
  let pointer; // what a menu was pressed with last
  const under = () => document.elementFromPoint(press.x, press.y);
  const commandAt = (at) => (isOpen()?.contains(at) ? at.closest(".items button:enabled") : null);
  // While the button is down a browser leaves `:hover` where it was.
  const mark = (command) => {
    bar.querySelector(".under")?.classList.remove("under");
    command?.classList.add("under");
  };
  const goOn = () => {
    const title = titles.find((title) => title.contains(under()));
    if (title && title !== isOpen().firstChild) title.show();
    mark(commandAt(under()));
  };
  /** Held at the upper or lower end of a menu that is higher than the window, it goes on there. */
  const roll = () => {
    const list = isOpen()?.querySelector(".items.long");
    if (!list?.contains(under())) return;
    const { top, bottom } = list.getBoundingClientRect();
    list.scrollTop += press.y > bottom - ROLLS ? ROLLS : press.y < top + ROLLS ? -ROLLS : 0;
    goOn();
  };
  const letGo = () => {
    clearInterval(press.rolling);
    mark(null);
    press = null;
  };
  window.addEventListener("pointermove", ({ clientX: x, clientY: y, buttons }) => {
    if (!press) return;
    // Let go where the page did not hear of it.
    if (!buttons) return letGo();
    Object.assign(press, { x, y });
    // Escape may have closed it.
    if (isOpen()) goOn();
  });
  window.addEventListener("pointerup", (e) => {
    if (!press) return;
    Object.assign(press, { x: e.clientX, y: e.clientY });
    const [at, { wasOpen }] = [under(), press];
    const command = commandAt(at);
    letGo();
    if (command) command.dispatchEvent(new MouseEvent("click", e));
    else if (wasOpen?.contains(at) || !titles.some((title) => title.contains(at))) close();
  });
  window.addEventListener("pointercancel", () => press && (letGo(), close()));

  const add = (place, name, items) => {
    const title = element("button", {
      textContent: name, role: "menuitem", ariaHasPopup: "menu", ariaExpanded: "false", tabIndex: titles.length ? -1 : 0,
    });
    title.show = () => open(menu, items);
    titles.push(title);
    const menu = element("div", { className: "menu", role: "none" }, title, element("div", { className: "items", role: "menu", ariaLabel: name }));
    // The text keeps the keyboard while a menu is used with the mouse.
    menu.addEventListener("pointerdown", (e) => {
      leaveKeyboard(e);
      pointer = e.pointerType;
    });
    title.addEventListener("pointerdown", ({ pointerType, button, clientX: x, clientY: y }) => {
      if (pointerType !== "mouse" || button) return;
      const wasOpen = menu.classList.contains("open") ? title : null;
      if (!wasOpen) title.show();
      press = { x, y, wasOpen, rolling: setInterval(roll, 50) };
    });
    // By a finger, or by a program that helps with reading. The mouse has done it by then.
    title.addEventListener("click", (e) => {
      if (e.detail && pointer === "mouse") return;
      if (menu.classList.contains("open")) close();
      else title.show();
    });
    title.addEventListener("pointerenter", () => isOpen() && open(menu, items));
    place.append(menu);
    return title;
  };
  for (const [name, items] of Object.entries(MENUS)) add(bar, name, items);
  const [nameOf, edited] = [element("span"), element("span")];
  const about = element("div", { className: "name", ariaHidden: "true" }, nameOf, edited);
  const pops = element("div", { id: "pop-ups", role: "none" });
  // A program has it in the title of its window, just above.
  bar.append(...(host ? [] : [about]), pops);
  const shows = POP_UPS.map(([name, now, items]) => {
    const title = add(pops, name, items);
    return () => {
      const [shown, told] = [say(now()), `${say(name)}: ${say(now())}`];
      if (title.textContent !== shown) title.textContent = shown;
      if (title.ariaLabel !== told) title.ariaLabel = told;
    };
  });
  const tell = (name, isEdited) => {
    nameOf.textContent = name;
    edited.textContent = ` – ${say("Edited")}`;
    edited.hidden = !isEdited;
    shows.forEach((show) => show());
  };
  document.addEventListener("pointerdown", (e) => bar.contains(e.target) || close());
  document.addEventListener("keydown", (e) => e.key === "Escape" && close());
  /** With a letter to the first item of the menu that begins with it: whether there is one. */
  const enter = (letter) => {
    const title = titles.find((t) => (letter ? t.textContent.toLowerCase().startsWith(letter) : t.tabIndex === 0));
    if (!title) return false;
    goTo(title);
    if (letter) {
      title.show();
      entries()[0]?.focus();
    }
    return true;
  };
  const isDimmed = (k) => {
    // One menu at a time: the program has to be asked for the end of View.
    for (const items of Object.values(MENUS)) {
      const item = items(session()).find((i) => i?.key === k);
      if (item) return !!isOff(item, session().json("dimmed_json"));
    }
    return false;
  };

  // The menu of a right click has the keyboard as long as it is there, also when the mouse has opened it.
  document.body.append(context);
  context.addEventListener("keydown", (e) => {
    const list = [...context.querySelectorAll("button:enabled")];
    const { key } = e;
    if (key === "Enter" || key === " ") return; // A click.
    const next = key === "ArrowDown" ? step(list, 1) : key === "ArrowUp" ? step(list, -1)
      : key === "Home" ? list[0] : key === "End" ? list.at(-1) : lettered(list, e);
    next?.focus();
    if (/^(Escape|Tab|F6)$/.test(key) || (key === "F10" && !e.shiftKey)) close();
    else if (next === null) return;
    e.preventDefault();
    e.stopPropagation();
  });
  context.addEventListener("pointerdown", (e) => {
    leaveKeyboard(e);
    e.stopPropagation();
  });
  context.addEventListener("contextmenu", (e) => e.preventDefault());
  window.addEventListener("wheel", (e) => context.contains(e.target) || context.hidden || close());
  window.addEventListener("resize", () => context.hidden || close());
  window.addEventListener("blur", () => context.hidden || close());
  /** Opens it under what is from `top` to `bottom` at `x`, or above that if there is no room; `byKey` goes to its
      first item. */
  const openContext = (x, top, bottom, there, byKey) => {
    close();
    fill(context, contextItems(session(), there));
    context.hidden = false;
    const { width, height } = context.getBoundingClientRect();
    const { clientWidth, clientHeight } = document.documentElement;
    const y = bottom + height <= clientHeight ? bottom : top - height;
    context.style.left = `${Math.max(x + width <= clientWidth ? x : x - width, 0)}px`;
    context.style.top = `${Math.max(y, 0)}px`;
    (byKey ? context.querySelector("button:enabled") : context).focus({ preventScroll: true });
  };
  return { enter, isDimmed, tell, openContext };
}
