// The guide (docs/guide): that it speaks of all there is and of nothing else, and that it opens.

import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { asProgram, keysTable, macCommands, pageMenus, plain } from "./menus.mjs";
import { becomes, pageTest } from "./page.mjs";

const FOLDER = fileURLToPath(new URL("../../docs/guide/", import.meta.url));
const MADE = fileURLToPath(new URL("../../target/web/guide/", import.meta.url));
const pages = async (folder) => {
  const names = (await readdir(folder)).filter((name) => name.endsWith(".html"));
  return Object.fromEntries(await Promise.all(names.map(async (name) => [name, await readFile(folder + name, "utf8")])));
};
/** The commands the text names, `Menu ▸ Command`, without the table of all keys. */
const named = async () => {
  const { "keys.html": keys, ...rest } = await pages(FOLDER);
  assert.ok(keys, "a page with the keys");
  return new Set(Object.values(rest).flatMap((text) => [...text.matchAll(/<b>([^<]*)<\/b>/g)].map(([, name]) => name.replaceAll("&amp;", "&"))));
};

/** Commands the guide leaves out, by menu: lists of which it shows a few, and names that are the user's. */
const LEFT_OUT = [
  ["Size", null, /^\d+ Point$/], ["Font", null, /^[^…]+$/],
  ["View", "Zoom", /^\d+%$/], ["View", null, /^Untitled$/],
  ["Custom", "Paragraph Styles", /^\u2003*(Body|Header|Footer|Footnote|Table) Style$/],
];
const isLeftOut = ([menu, heading, label]) => LEFT_OUT.some(([m, h, names]) => m === menu && h === heading && names.test(label));
const path = ([menu, heading, label]) => [menu, heading, plain(label)].filter(Boolean).join(" ▸ ");

/** Brings about what gives items other names, or shows them at all. */
async function otherNames(tab) {
  await tab.type("some text");
  await tab.press("⌘a");
  for (const item of ["Show Markers", "Show Invisibles", "Hide Graphics"]) await tab.menu("View", item);
  await tab.menu("Edit", "Show Clipboard");
}

pageTest("the guide names every command of the page's menus", async (tab) => {
  const found = [...await pageMenus(tab)];
  await otherNames(tab);
  found.push(...await pageMenus(tab));
  await tab.page.evaluate(() => window.writethen.act((s) => s.call("character_style", -1)));
  found.push(...await pageMenus(tab));
  await asProgram(tab);
  found.push(...await pageMenus(tab));
  const there = new Set(found.filter((item) => !isLeftOut(item)).map(path));
  for (const one of ["Edit ▸ Count Selection…", "Format ▸ Text to Table…", "View ▸ Hide Markers", "Style ▸ Opaque", "File ▸ Quit"]) {
    assert.ok(there.has(one), `${one} has been looked at`);
  }
  const names = await named();
  assert.deepEqual([...there].filter((one) => !names.has(one)), [], "commands that the guide does not name");
  // And the other way round: what it names is there, on the page or on the Mac.
  const all = new Set(found.map(path));
  const mac = await macCommands();
  const source = await readFile(new URL("../page/menus.js", import.meta.url), "utf8");
  const known = (name) => all.has(name) || mac.has(name.split(" ▸ ").at(-1)) || source.includes(`"${name.split(" ▸ ").at(-1)}"`);
  assert.deepEqual([...names].filter((name) => !name.includes(" ▸ ") || !known(name)), [], "names that no menu has");
});

test("the guide names every command of the Mac's menus", async () => {
  const names = new Set([...await named()].map((name) => name.split(" ▸ ").at(-1)));
  const commands = [...await macCommands()].map(plain);
  assert.ok(commands.length > 90, `${commands.length} commands found in Menus.swift`);
  assert.deepEqual(commands.filter((one) => !names.has(one)), []);
});

pageTest("the guide's table of keys is that of the menus", async (tab) => {
  const table = await keysTable(tab);
  const { "keys.html": page } = await pages(FOLDER);
  assert.ok(page.includes(table), `docs/guide/pictures.sh keys writes it anew:\n${table}`);
});

test("the guide's buttons and fields are the program's", async () => {
  const folders = [new URL("../page/", import.meta.url), new URL("../../mac/Sources/WriteThen/", import.meta.url), new URL("../../ffi/src/", import.meta.url)];
  const files = (await Promise.all(folders.map(async (folder) => (await readdir(folder)).filter((n) => /\.(js|html|swift|rs)$/.test(n)).map((n) => new URL(n, folder))))).flat();
  const source = (await Promise.all(files.map((file) => readFile(file, "utf8")))).join("\n");
  const labels = new Set(Object.values(await pages(FOLDER)).flatMap((text) => [...text.matchAll(/<i>([^<]*)<\/i>/g)].map((m) => m[1].replaceAll("&amp;", "&"))));
  const quoted = (label) => new RegExp(`["'\`>]${label.replace(/[.*+?^\${}()|[\]\\]/g, "\\$&")}[:",…<'\`.]`);
  assert.deepEqual([...labels].filter((label) => !quoted(label).test(source)), []);
});

test("every link and picture of the guide is there", async () => {
  const all = await pages(MADE);
  assert.deepEqual(Object.keys(all).sort(), Object.keys(await pages(FOLDER)).sort(), "a page that build.sh does not know");
  const files = new Set((await readdir(MADE, { recursive: true })).map((name) => name.replaceAll("\\", "/")));
  // The page's own, beside the guide.
  files.add("../icon.svg");
  const used = new Set();
  for (const [name, text] of Object.entries(all)) {
    for (const [, address] of text.matchAll(/(?:href|src)="([^"]*)"/g)) {
      if (address.startsWith("https://")) continue;
      const [file, part] = address.split("#");
      assert.ok(!file || files.has(file), `${name}: ${address}`);
      if (part) assert.ok(all[file || name].includes(`id="${part}"`), `${name}: ${address}`);
      used.add(file);
    }
    // In a program's window a link to elsewhere goes to the browser only so.
    assert.equal(text.match(/href="https:/g)?.length, text.match(/href="https:[^"]*" target="_blank" rel="noopener"/g)?.length, name);
    for (const [, picture, width, alt] of text.matchAll(/<img src="([^"]*)" width="(\d+)" alt="([^"]*)"/g)) {
      // Two pixels to the point, as pictures.mjs makes them.
      assert.equal((await readFile(MADE + picture)).readUInt32BE(16), 2 * width, `${name}: ${picture} is as wide as it says`);
      assert.ok(alt, `${name}: ${picture} is told in words`);
    }
    assert.equal(text.match(/<img/g)?.length ?? 0, text.match(/<img src="[^"]*" width="\d+" alt="[^"]+"/g)?.length ?? 0, name);
  }
  const script = await readFile(FOLDER + "pictures.mjs", "utf8");
  const made = [...script.matchAll(/^picture\("([^"]+)"/gm)].map(([, name]) => `pictures/${name}.png`);
  const shown = [...used].filter((file) => file.startsWith("pictures/"));
  assert.deepEqual([...files].filter((file) => file.startsWith("pictures/")).sort(), made.sort(), "pictures that the script does not make");
  assert.deepEqual(shown.sort(), made, "pictures in no page");
});

/** Its key where the test runs. */
const HELP = process.platform === "darwin" ? "Meta+?" : "F1";
/** The guide in the tab it opens in. */
const opened = async (tab, open, action) => {
  const [page] = await Promise.all([tab.page.context().waitForEvent("page"), action()]);
  await page.locator("h1").waitFor();
  return open.tab(page);
};

pageTest("Help opens the guide in a tab of its own", async (tab, open) => {
  await tab.type("mine");
  const guide = await opened(tab, open, () => tab.menu("Help", "WriteThen Guide"));
  assert.equal(await guide.title(), "WriteThen Guide");
  assert.equal(new URL(guide.page.url()).pathname, "/guide/index.html");
  // All pages one after the other, by the links at the bottom.
  const seen = [await guide.page.locator("h1").textContent()];
  while (await guide.page.locator("footer [rel=next]").count()) {
    await guide.page.locator("footer [rel=next]").click();
    await becomes("the page in the contents", () => guide.page.locator("nav [aria-current]").textContent(), await guide.page.locator("h1").textContent());
    seen.push(await guide.page.locator("h1").textContent());
  }
  assert.deepEqual(seen, await guide.page.locator("nav a").allTextContents());
  // From the key it is the same tab, as it was left, and a dialog is no hindrance.
  await guide.page.evaluate(() => (window.mark = true));
  await tab.menu("File", "Page Setup…");
  await tab.dialog.waitFor();
  await tab.press(HELP);
  await tab.page.waitForTimeout(300);
  assert.deepEqual([new URL(guide.page.url()).pathname, await guide.page.evaluate(() => window.mark)], ["/guide/writenow.html", true]);
  assert.equal(tab.page.context().pages().length, 2);
  await tab.shows("mine");
});

pageTest("the guide has the keys of the computer it is read on", async (tab) => {
  const on = (platform) => tab.page.addInitScript((value) => Object.defineProperty(navigator, "platform", { value, configurable: true }), platform);
  const keys = async (name) => {
    await tab.page.goto(new URL(`guide/${name}.html`, tab.page.url().replace(/guide\/.*/, "")).href);
    return tab.page.locator("kbd").allTextContents();
  };
  await on("Linux x86_64");
  const all = [...await keys("keys"), ...await keys("typing")];
  assert.deepEqual(all.filter((key) => /[⌘⌥⇧⌫⌦]|Return/.test(key)), []);
  for (const key of ["Ctrl+N", "Ctrl+Shift+U", "Ctrl+-", "Alt+←", "Shift", "Backspace", "Enter", "F1"]) assert.ok(all.includes(key), key);
  await on("MacIntel");
  const mac = await keys("keys");
  for (const key of ["⌘N", "⇧⌘U", "⌘-", "⌥←", "⇧", "⌫", "Return", "⌘?"]) assert.ok(mac.includes(key), key);
});

test("the guide's contents have their groups", async () => {
  const all = await pages(MADE);
  const groups = (await readFile(FOLDER + "build.sh", "utf8")).match(/^group\(\)[^]*?^}/m)[0].match(/echo "[^"]+"/g).map((one) => one.slice(6, -1));
  assert.ok(groups.length > 1);
  for (const [name, text] of Object.entries(all)) {
    assert.deepEqual([...text.split("<nav")[1].matchAll(/<h2>([^<]*)<\/h2>/g)].map(([, heading]) => heading), groups, name);
  }
});

// It describes Modern. Who has Classic reads in one place what is otherwise there, and in the table of keys.
test("the guide speaks of Classic in few places", async () => {
  const named = Object.entries(await pages(FOLDER)).filter(([, text]) => /\bClassic\b/.test(text)).map(([name]) => name);
  assert.deepEqual(named.sort(), ["index.html", "keys.html", "letter.html", "preferences.html", "writenow.html"]);
});

pageTest("the guide on a narrow window", async (tab) => {
  for (const name of Object.keys(await pages(FOLDER))) {
    await tab.page.goto(new URL(`guide/${name}`, tab.page.url().replace(/guide\/.*/, "")).href);
    const { scrollWidth, clientWidth } = await tab.page.evaluate(() => {
      const { scrollWidth, clientWidth } = document.documentElement;
      return { scrollWidth, clientWidth };
    });
    assert.ok(scrollWidth <= clientWidth, `${name} is ${scrollWidth} wide in ${clientWidth}`);
  }
}, { width: 360, height: 640 });

pageTest("the guide without a network", async (tab, open) => {
  const { page } = tab;
  await page.evaluate(() => navigator.serviceWorker.ready);
  await page.context().setOffline(true);
  const guide = await opened(tab, open, () => tab.press(HELP));
  await guide.page.locator("nav a").filter({ hasText: "Tables" }).click();
  await becomes("its picture", () => guide.page.locator("img").evaluate((img) => img.naturalWidth > 0), true);
  await guide.page.goto(new URL("./", guide.page.url()).href);
  assert.equal(await guide.title(), "WriteThen Guide");
  await page.context().setOffline(false);
});

pageTest("as a program it asks for the guide's window", async (tab) => {
  const asked = await asProgram(tab);
  await tab.press(HELP);
  await becomes("what is asked", () => asked.filter((what) => what === "guide").length, 1);
  await tab.menu("Help", "WriteThen Guide");
  await becomes("what is asked", () => asked.filter((what) => what === "guide").length, 2);
  // There the guide closes its window with a key.
  await tab.page.goto(new URL("guide/index.html", tab.page.url()).href);
  await tab.page.locator("h1").waitFor();
  for (const key of ["Escape", "Control+w"]) {
    const before = asked.filter((what) => what === "close").length;
    await tab.page.keyboard.press(key);
    await becomes(key, () => asked.filter((what) => what === "close").length, before + 1);
  }
});
