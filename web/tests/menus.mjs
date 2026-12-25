// Every command of the menus with its keys: on the page, in the program round it (desktop/) and on the Mac.
// For the guide and its test.

import { readFile } from "node:fs/promises";
import { asked } from "./site.mjs";

/** The page as in a program that gives it a window of its own (web/page/host.js), and no more: what it asks for
    from now on. */
export async function asProgram(tab) {
  const { page } = tab;
  asked.length = 0;
  await page.addInitScript(() => (window.writethenHost = { region: "US", kept: {} }));
  await page.reload();
  await tab.ready();
  return asked;
}

/** From now on the page takes the computer for a Mac. */
export async function asMac(tab) {
  await tab.page.addInitScript(() => Object.defineProperty(navigator, "platform", { value: "MacIntel" }));
  await tab.page.reload();
  await tab.ready();
}

/** The page's menus as they are now: [menu, heading or null, command, keys] each. */
export async function pageMenus({ page }) {
  const all = [];
  for (const title of await page.locator("#menus > .menu > button").allTextContents()) {
    const button = page.locator("#menus > .menu > button").filter({ hasText: new RegExp(`^${title}$`) });
    await button.click();
    all.push(...await page.locator("#menus .open .items").evaluate((items, title) => {
      let heading = null;
      const found = [];
      for (const item of items.querySelectorAll("h2, hr, button")) {
        if (item.tagName === "H2") heading = item.textContent;
        else if (item.tagName === "HR") heading = null;
        else found.push([title, heading, item.firstChild.textContent, item.querySelector("kbd")?.textContent ?? ""]);
      }
      return found;
    }, title));
    // Escape would cancel a panel too.
    await button.click();
  }
  return all;
}

/** The sizes in the pop-up beside them: [size, keys, whether it is ticked] each. */
export async function pageSizes(tab) {
  await tab.sizes();
  const found = await tab.page.locator("#pop-ups .open .items button").evaluateAll((all) =>
    all.map((b) => [b.firstChild.textContent, b.querySelector("kbd")?.textContent ?? "", b.classList.contains("checked")]));
  await tab.press("Escape");
  return found;
}

/** The commands in the source of the Mac's menu bar, whose self-test looks at the menus themselves. */
export async function macCommands() {
  const source = await readFile(new URL("../../mac/Sources/WriteThen/Menus.swift", import.meta.url), "utf8");
  const kinds = /\b(?:usual|CommandItem|pressing|item|raising|zooming|opacity)\(\s*"([^"\\]+)"|title: [^\n]*\? "([^"]+)"/g;
  return new Set([...source.matchAll(kinds)].map(([, title, other]) => title ?? other)).add("Services");
}

/** What the program says in another language for its English texts: what elsewhere and what on a Mac, for each. A
    command's path through the menus is a text too, `Edit ▸ Undo`, with what the item is called without a step. */
export const inLanguage = (tab, code, texts) => tab.page.evaluate(([code, texts]) => {
  const Session = window.writethen.session.constructor;
  const said = (text, ...contexts) => ["", ...contexts].map((context) => Session.said(text, context)).find((one) => one !== null) ?? text;
  const capital = (text) => text[0].toUpperCase() + text.slice(1);
  const item = (name) => /^(Undo|Redo)$/.test(name)
    ? capital(said(`${name} Typing`).replace(new RegExp(said("Typing", "step"), "i"), "").trim())
    : said(name, "style");
  const [elsewhere, mac] = [false, true].map((isMac) => {
    Session.speak(code, isMac);
    return texts.map((text) => text.split(" ▸ ").map(item).join(" ▸ "));
  });
  Session.speak("en", false);
  return texts.map((_, n) => [elsewhere[n], mac[n]]);
}, [code, texts]);

/** The Mac's own that have a key: Menus.swift has them so, and the self-test says whether it is right. */
const MAC_KEYS = [["Settings…", "⌘,"], ["Hide WriteThen", "⌘H", "Modern"], ["Minimize", "⌘M", "Modern"]];
const ON_THE_MAC = { en: "On the Mac only", nl: "Alleen op de Mac" };

/** What an item is called that has the last step's name in it. */
export const plain = (label) => label.replace(/^(?:Can't )?(Undo|Redo)\b.*/, "$1");

/** The table of keys in docs/guide/keys.html, of what the program's menus have on a Mac; `code` is the language of the
    guide. A row for one of the looks alone says which in a third cell, which the Mac's self-test reads too;
    `data-elsewhere` is what stands there on another computer (guide.js), if that is something else. */
export async function keysTable(tab, code = "en") {
  const label = ([, heading, item]) => [heading, plain(item)].filter(Boolean).join(" ▸ ");
  const read = async () => {
    // One of the sizes has a key too.
    const sizes = (await pageSizes(tab)).map(([size, keys]) => ["View", size, keys]);
    const items = [...(await pageMenus(tab)).map((item) => [item[0], label(item), item[3]]), ...sizes];
    return { items, key: (title, label) => items.find((item) => item[0] === title && item[1] === label)?.[2] ?? "" };
  };
  await asProgram(tab);
  const elsewhere = await read();
  await asMac(tab);
  const modern = await read();
  await tab.look("Classic");
  const classic = await read();
  await tab.look("Modern");
  // All items of Classic are in Modern too.
  const parts = [...new Set(modern.items.map(([title]) => title))].map((title) => [title, modern.items.filter((item) => item[0] === title).flatMap(([, label, now]) => {
    const then = classic.key(title, label);
    if (now === then) return [[label, now]];
    const both = !now && elsewhere.key(title, label) === then.replace("⇧⌘", "Ctrl+Shift+").replace("⌘", "Ctrl+");
    return [[label, now, "Modern"], [label, then, "Classic", both ? "" : "Classic"]];
  }).filter(([, keys]) => keys)]);
  const all = [...parts.filter(([, items]) => items.length), [null, MAC_KEYS]];
  const texts = [...new Set(all.flatMap(([title, items]) => [title, ...items.flatMap(([label, , look, other]) => [label, look, other])]).filter(Boolean))];
  const words = new Map((await inLanguage(tab, code, texts)).map((said, n) => [texts[n], said]));
  const cell = (start, text, end, other = text) => {
    const [mac, elsewhere] = [words.get(text)[1], other && words.get(other)[0]];
    return `<${start}${mac === elsewhere ? "" : ` data-elsewhere="${elsewhere}"`}>${mac}</${end}>`;
  };
  const row = (start) => ([label, keys, look, other]) =>
    `${start}<td><kbd${keys === "⌘?" ? ' class="help"' : ""}>${keys}</kbd></td>${cell("td", label, "td")}${look ? cell("td", look, "td", other) : ""}</tr>`;
  const head = (title) => (title ? cell('th colspan="3"', title, "th") : `<th colspan="3">${ON_THE_MAC[code]}</th>`);
  const rows = all.flatMap(([title, items]) => {
    // guide.js hides the Mac's own elsewhere.
    const start = title ? "<tr>" : '<tr class="mac">';
    return [`${start}${head(title)}</tr>`, ...items.map(row(start))];
  });
  return ["<table class=\"keys\">", ...rows, "</table>"].join("\n");
}
