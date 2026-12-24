// The menu bar, with WriteNow's menus and items.

import { cssFont } from "./core.js";
import { CLASSIC, more, others } from "./fonts.js";
import { host } from "./host.js";
import { preferences } from "./preferences.js";
import { keyLabel } from "./styles.js";

const LINE = null;
const key = (label, k) => ({ label, key: k, run: (c) => c.key(k) });
const call = (label, f, ...args) => ({ label, run: (c) => c.call(f, ...args) });
/** Applies a style, or with Option (Alt) opens it, to be changed. */
const styled = (f, number) => (c, e) => (e.altKey ? c.call("style_list", 4, number) : c.call(f, number));
const named = (label, command, k) => ({ label, key: k, run: (c) => c[command]() });
/** One of the styles. What looks different with it is drawn so, by the class of its name (style.css). */
const style = (label, item, k) => ({ label, key: k, look: label.toLowerCase().replace(" ", "-"), run: (c) => c.call("style", item) });

// Insert Table, or Text to Table while text is selected.
const tableItems = (item) => [
  named(item === 2 ? "Text to Table…" : "Insert Table…", "table", "alt+shift+t"), call("Table to Text", "table_to_text"),
];

// `off` dims an item; those the core dims as things are (`dimmed_json`) need not say so.
const MENUS = {
  File: (s) => [
    // In a browser its own New Window and Close Tab have these two keys.
    named("New", "new", host && "alt+n"), named("Open…", "open", "alt+o"), named("Insert Document/Graphic…", "insertFile"), LINE,
    ...(host ? [named("Close", "close", "alt+w")] : []), named("Save", "save", "alt+s"), named("Save As…", "saveAs"),
    { ...call(s.call("revert_item") === 2 ? "Revert to Backup" : "Revert to Saved", "revert"), off: !s.call("revert_item") }, LINE,
    named("Page Setup…", "pageSetup", "alt+shift+u"), named("Print Preview", "preview", "alt+shift+p"),
    named("Print…", "print", "alt+p"), named("Merge…", "merge"), named("Merge Helper", "mergeHelper", "alt+m"), LINE,
    named("Save As Default Document", "saveAsDefault"), named("WriteThen Preferences…", "preferences"),
    named("About WriteThen…", "about"), ...(host ? [LINE, named("Quit", "quit", "alt+q")] : []),
  ],
  Edit: (s) => {
    const undo = s.text("undo_item");
    const selected = s.json("count_json").of === "selection";
    return [
      { ...named(undo, "undo", "alt+z"), off: undo === "Can't Undo" }, LINE,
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
    { ...call("Insert Soft Hyphen", "insert", 1), key: "alt+minus" }, LINE,
    named("Insert Horizontal Line…", "line"), LINE,
    { ...call("Page Break", "insert", 2), key: "alt+shift+b" }, call("Column Break", "insert", 3),
    key("Keep on Same Page", "alt+shift+k"), key("Allow to Cross Page", "alt+shift+a"),
  ],
  Custom: (s) => {
    const styles = s.json("styles_json");
    return [
      key("Copy Ruler", "alt+1"), key("Paste Ruler", "alt+2"), LINE,
      key("Copy Font-Size-Style", "alt+3"), key("Paste Font-Size-Style", "alt+4"), LINE,
      { heading: "Paragraph Styles" },
      { ...call("New…", "paragraph_style", 0), key: "alt+shift+y" }, call("Remove Changes", "style_remove", 0),
      ...styles.paragraph.map((p) => ({
        label: `${"\u2003".repeat(p.depth)}${p.name}`, checked: p.checked, note: p.key?.label, run: styled("paragraph_style", p.number),
      })), LINE,
      { heading: "Character Styles" },
      call("New…", "character_style", -1), call("Remove Changes", "style_remove", 1),
      ...styles.character.map((p) => ({
        label: p.name, checked: p.checked, note: p.key?.label, run: styled("character_style", p.number),
      })), LINE,
      { ...call("Edit/Delete Style…", "edit_delete_style"), key: "alt+shift+e" },
      { ...call("Add to Style", "add_to_style"), key: "alt+shift+z" }, named("Import Styles…", "importStyles"),
    ];
  },
  Font: (s) => {
    const { font } = s.json("format_json");
    const looks = !preferences().plainFonts;
    const choose = (f) => ({ label: f, checked: f === font, font: looks && f, run: (c) => c.font(f) });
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
      LINE, named("Other…", "size"), LINE, key("Smaller", "alt+j"), key("Larger", "alt+k"),
    ];
  },
  Style: (s) => {
    const f = s.json("format_json");
    const bit = (label, item, b, k) => ({ ...style(label, item, k), checked: !!(f.style & b) });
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
      bit("Condense", 6, 32), bit("Extend", 7, 64), { ...style("Strike Thru", 8), checked: f.strike }, LINE,
      { heading: "Underline" }, line("Single", 1, "alt+u"),
      ...["Double", "Thick", "Gray", "Charcoal", "Dashed", "Dotted"].map((u, k) => line(u, 2 + k)), LINE,
      named("Color…", "colour"), LINE,
      { ...style("Superscript", 9, "alt+h"), checked: f.vertical > 0 },
      { ...style("None", 11), checked: !f.vertical },
      { ...style("Subscript", 10, "alt+l"), checked: f.vertical < 0 },
    ];
  },
  View: (s) => {
    const { view } = s.json("view_json");
    const shows = (label, k, kind, shortcut) => ({ ...call(label, "show_view", k), key: shortcut, checked: view === kind });
    return [
      shows("Document View", 0, "document", "alt+d"), shows("Header/Footer View", 1, "headerfooter"),
      shows("Footnote View", 2, "footnotes"), LINE,
      { ...call(s.call("markers", 1) ? "Hide Markers" : "Show Markers", "markers", 0), key: "alt+y" },
      { ...call(s.call("invisibles", 1) ? "Hide Invisibles" : "Show Invisibles", "invisibles", 0), key: "alt+;" },
      call(s.call("graphics_hidden", 1) ? "Show Graphics" : "Hide Graphics", "graphics_hidden", 0), LINE,
      call("Go to Selection", "go_to_selection"), named("Go to Page…", "goToPage", "alt+shift+g"),
    ];
  },
  // WriteThen's own.
  Help: () => [named("WriteThen Guide", "guide", "help")],
};

/** Makes the menu bar. Returns whether the item with a key is dimmed: the key does nothing then either. */
export function buildMenus(bar, session, commands, mac) {
  const shown = (k) => {
    if (k === "help") return mac ? "⌘?" : "F1";
    const parts = k.split("+");
    const last = { minus: "-" }[parts.at(-1)] ?? parts.at(-1).toUpperCase();
    const shift = parts.includes("shift");
    return mac ? `${shift ? "⇧" : ""}⌘${last}` : `Ctrl+${shift ? "Shift+" : ""}${last}`;
  };
  const close = () => bar.querySelectorAll(".open").forEach((m) => m.classList.remove("open"));
  const open = (menu, items) => {
    close();
    const list = menu.querySelector(".items");
    // While a style is being defined only the menus that define it work, and Help.
    const styles = session().json("styles_json");
    const off = items !== MENUS.Help && (styles.list || (styles.dialog && ![MENUS.Font, MENUS.Size, MENUS.Style].includes(items)));
    const dimmed = session().json("dimmed_json");
    list.replaceChildren(...items(session()).map((item) => {
      if (item === LINE) return document.createElement("hr");
      if (item.heading) return Object.assign(document.createElement("h2"), { textContent: item.heading });
      const label = Object.assign(document.createElement("span"), { textContent: item.label, className: item.look ?? "" });
      if (item.font) {
        // The size and the height of the line stay the menu's.
        label.style.font = cssFont(item.font, 16, 0);
        Object.assign(label.style, { fontSize: "inherit", lineHeight: "inherit" });
      }
      const button = Object.assign(document.createElement("button"), { disabled: off || item.off || dimmed.includes(item.label) });
      button.append(label);
      button.setAttribute("role", "menuitem");
      button.classList.toggle("checked", !!item.checked);
      const shortcut = item.key ? shown(item.key) : item.note && keyLabel(item.note, mac);
      if (shortcut) button.append(Object.assign(document.createElement("kbd"), { textContent: shortcut }));
      button.addEventListener("click", (e) => {
        close();
        item.run(commands, e, () => open(menu, items));
      });
      return button;
    }));
    menu.classList.add("open");
    // The last ones would go over the edge of a narrow window.
    list.style.left = "";
    const over = list.getBoundingClientRect().right - document.documentElement.clientWidth;
    if (over > 0) list.style.left = `${-over}px`;
  };
  for (const [title, items] of Object.entries(MENUS)) {
    const menu = Object.assign(document.createElement("div"), { className: "menu" });
    const button = Object.assign(document.createElement("button"), { textContent: title });
    button.setAttribute("role", "menuitem");
    const list = Object.assign(document.createElement("div"), { className: "items" });
    list.setAttribute("role", "menu");
    menu.append(button, list);
    // The text keeps the keyboard while a menu is used with the mouse.
    menu.addEventListener("pointerdown", (e) => e.preventDefault());
    button.addEventListener("click", () => (menu.classList.contains("open") ? close() : open(menu, items)));
    button.addEventListener("pointerenter", () => bar.querySelector(".open") && open(menu, items));
    bar.append(menu);
  }
  document.addEventListener("pointerdown", (e) => bar.contains(e.target) || close());
  document.addEventListener("keydown", (e) => e.key === "Escape" && close());
  return (k) => {
    try {
      const dimmed = session().json("dimmed_json");
      const item = Object.values(MENUS).flatMap((items) => items(session())).find((i) => i?.key === k);
      return !!item && (item.off || dimmed.includes(item.label));
    } catch {
      // The core has stopped: Close Window and Quit are to work all the same.
      return false;
    }
  };
}
