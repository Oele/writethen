// Every command of the menus with its keys: on the page, in the program round it (desktop/) and on the Mac.
// For the guide and its test.

import { readFile } from "node:fs/promises";

/** What a program that opens the page in a window of its own gives it (web/page/host.js), and no more. */
export async function asProgram(tab) {
  const { page } = tab;
  const asked = [];
  await page.route("**/host/**", (route) => {
    const what = JSON.parse(decodeURIComponent(route.request().url().split("/host/")[1]));
    asked.push(what.ask);
    return what.ask === "fonts" ? route.fulfill({ json: [] }) : route.fulfill({ status: 204 });
  });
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
  for (const title of await page.locator("#menus .menu > button").allTextContents()) {
    const button = page.locator("#menus .menu > button").filter({ hasText: new RegExp(`^${title}$`) });
    await button.click();
    all.push(...await page.locator("#menus .open .items").evaluate((items, title) => {
      let heading = null;
      const found = [];
      for (const item of items.children) {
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
  const kinds = /\b(?:usual|CommandItem|pressing|item|raising|opacity)\(\s*"([^"\\]+)"|title: [^\n]*\? "([^"]+)"/g;
  return new Set([...source.matchAll(kinds)].map(([, title, other]) => title ?? other)).add("Services");
}

/** The Mac's own that have a key: Menus.swift has them so, and the self-test says whether it is right. */
const MAC_KEYS = [["Settings…", "⌘,"], ["Send Window Behind", "⌘="]];

/** What an item is called that has the last step's name in it. */
export const plain = (label) => label.replace(/^(Can't )?Undo.*|^Redo.*/, "Undo");

/** The table of keys in docs/guide/keys.html, of what `pageMenus` found in the program on a Mac. */
export function keysTable(menus) {
  const row = (label, keys) => `<tr><td><kbd${keys === "⌘?" ? ' class="help"' : ""}>${keys}</kbd></td><td>${label}</td></tr>`;
  const part = (title, items) => [`<tr><th colspan="2">${title}</th></tr>`, ...items.map(([label, keys]) => row(label, keys))];
  const titles = [...new Set(menus.map(([title]) => title))];
  const parts = titles.map((title) => [title, menus.filter((m) => m[0] === title && m[3]).map((m) => [[m[1], plain(m[2])].filter(Boolean).join(" ▸ "), m[3]])]);
  const rows = [...parts.filter(([, items]) => items.length), ["On the Mac only", MAC_KEYS]].flatMap(([title, items]) => part(title, items));
  return `<table class="keys">\n${rows.join("\n")}\n</table>`;
}
