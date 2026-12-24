// Every command of the menus with its keys: on the page, in the program round it (desktop/) and on the Mac.
// For the guide and its test.

import { readFile } from "node:fs/promises";
import { asked } from "./site.mjs";

/** The page as in a program that gives it a window of its own (web/page/host.js), and no more: what it asks for
    from now on. */
export async function asProgram(tab) {
  const { page } = tab;
  asked.length = 0;
  await page.addInitScript(() => (window.writethenHost = { kept: {} }));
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

/** The commands in the source of the Mac's menu bar, whose self-test looks at the menus themselves. */
export async function macCommands() {
  const source = await readFile(new URL("../../mac/Sources/WriteThen/Menus.swift", import.meta.url), "utf8");
  const kinds = /\b(?:usual|CommandItem|pressing|item|raising|zooming|opacity)\(\s*"([^"\\]+)"|title: [^\n]*\? "([^"]+)"/g;
  return new Set([...source.matchAll(kinds)].map(([, title, other]) => title ?? other)).add("Services");
}

/** The Mac's own that have a key: Menus.swift has them so, and the self-test says whether it is right. */
const MAC_KEYS = [["Settings…", "⌘,"]];

/** What an item is called that has the last step's name in it. */
export const plain = (label) => label.replace(/^(Can't )?Undo.*|^Redo.*/, "Undo");

/** The table of keys in docs/guide/keys.html, of what `pageMenus` found in the program on a Mac. A row for one of
    the looks alone says which in a third cell, which the Mac's self-test reads too. */
export async function keysTable(tab) {
  await asMac(tab);
  await asProgram(tab);
  const modern = await pageMenus(tab);
  await tab.look("Classic");
  const classic = await pageMenus(tab);
  await tab.look("Modern");
  const row = ([label, keys, look]) =>
    `<tr><td><kbd${keys === "⌘?" ? ' class="help"' : ""}>${keys}</kbd></td><td>${label}</td>${look ? `<td>${look}</td>` : ""}</tr>`;
  const part = (title, rows) => [`<tr><th colspan="3">${title}</th></tr>`, ...rows.map(row)];
  const titles = [...new Set(modern.map(([title]) => title))];
  const parts = titles.map((title) => [title, modern.flatMap((item, k) => {
    const label = [item[1], plain(item[2])].filter(Boolean).join(" ▸ ");
    const keys = item[3];
    // The items are the same in both.
    const others = classic[k][3];
    if (item[0] !== title) return [];
    return keys === others ? [[label, keys]] : [[label, keys, "Modern"], [label, others, "Classic"]];
  }).filter(([, keys]) => keys)]);
  const rows = [...parts.filter(([, items]) => items.length), ["On the Mac only", MAC_KEYS]].flatMap(([title, items]) => part(title, items));
  return `<table class="keys">\n${rows.join("\n")}\n</table>`;
}
