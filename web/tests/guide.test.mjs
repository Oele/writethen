// The guide (docs/guide): that it speaks of all there is and of nothing else, and that it opens.

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readdir, readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { asProgram, inLanguage, keysTable, macCommands, pageMenus, plain } from "./menus.mjs";
import { becomes, pageTest } from "./page.mjs";

const FOLDER = fileURLToPath(new URL("../../docs/guide/", import.meta.url));
const MADE = fileURLToPath(new URL("../../target/web/guide/", import.meta.url));
const pages = async (folder) => {
  const names = (await readdir(folder)).filter((name) => name.endsWith(".html"));
  return Object.fromEntries(await Promise.all(names.map(async (name) => [name, await readFile(folder + name, "utf8")])));
};
/** The other languages: a folder each, by the code. */
const OTHERS = (await readdir(FOLDER, { withFileTypes: true })).filter((one) => one.isDirectory() && one.name !== "pictures").map((one) => one.name);
const folderOf = (language) => (language === "en" ? "" : `${language}/`);
/** The commands the text names, `Menu ▸ Command`, without the table of all keys. */
const named = async () => {
  const { "keys.html": keys, ...rest } = await pages(FOLDER);
  assert.ok(keys, "a page with the keys");
  return new Set(Object.values(rest).flatMap((text) => [...text.matchAll(/<b>([^<]*)<\/b>/g)].map(([, name]) => name.replaceAll("&amp;", "&"))));
};

/** Commands the guide leaves out, by menu: lists of which it shows a few, and names that are the user's. */
const LEFT_OUT = [
  ["Size", null, /^\d+ Point$/], ["Font", null, /^[^…]+$/],
  ["View", null, /^Untitled$/],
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

for (const language of ["en", ...OTHERS]) {
  pageTest(`the guide's table of keys is that of the menus, ${language}`, async (tab) => {
    const table = await keysTable(tab, language);
    const { "keys.html": page } = await pages(FOLDER + folderOf(language));
    assert.ok(page.includes(table), `docs/guide/pictures.sh keys writes it anew:\n${table}`);
  });
}

/** What a page has of its parts that is not a matter of words, on a Mac and elsewhere: a set of each. */
function parts(text, isMac) {
  // What is there for the other kind of computer alone.
  const other = isMac ? /<(\w+)[^>]* class="[^"]*\belsewhere\b[^>]*>[^]*?<\/\1>/g : /<(\w+)[^>]* class="[^"]*\bmac\b[^>]*>[^]*?<\/\1>/g;
  const part = text.replace(other, "").replace(/<!-- keys[^]*<!-- end of keys -->/, "");
  const all = (pattern) => [...new Set([...part.matchAll(pattern)].map((found) => found.slice(1).join("")))].sort();
  const named = (tag) => {
    const found = [...part.matchAll(new RegExp(`<${tag}(?: data-elsewhere="([^"]*)")?>([^<]*)</${tag}>`, "g"))];
    return [...new Set(found.map(([, elsewhere, mac]) => ((isMac ? null : elsewhere) ?? mac).replaceAll("&amp;", "&")))].sort();
  };
  return {
    commands: named("b"), labels: named("i"), keys: all(/<kbd[^>]*>([^<]*)</g),
    links: all(/<a href="([^"]*)"/g), places: all(/ id="([^"]*)"/g), pictures: all(/<img src="([^"]*)"/g),
    headings: [text.match(/<h2/g)?.length],
  };
}

for (const language of OTHERS) {
  pageTest(`the guide in another language has what the English one has, ${language}`, async (tab) => {
    const [english, there] = [await pages(FOLDER), await pages(FOLDER + folderOf(language))];
    assert.ok(there["index.html"] && there["keys.html"]);
    assert.deepEqual(Object.keys(there).filter((name) => !english[name]), [], "pages that there are not in English");
    const texts = Object.values(english).flatMap((text) => [...text.matchAll(/<[bi]>([^<]*)<\/[bi]>/g)].map(([, name]) => name.replaceAll("&amp;", "&")));
    const words = await inLanguage(tab, language, texts);
    const said = (names, isMac) => [...new Set(names.map((name) => words[texts.indexOf(name)][Number(isMac)]))].sort();
    let compared = 0;
    for (const [name, text] of Object.entries(there)) {
      // Git's own name for the English text that it follows.
      const mark = text.match(/^<!-- English: ([0-9a-f]{40}) -->\n<h1>/)?.[1];
      assert.ok(mark, `${language}/${name} begins with the mark of the English page (docs/guide/behind.sh)`);
      const bytes = Buffer.from(english[name]);
      if (mark !== createHash("sha1").update(`blob ${bytes.length}\0`).update(bytes).digest("hex")) {
        console.log(`${language}/${name} is behind the English page: docs/guide/behind.sh`);
        continue;
      }
      compared++;
      for (const isMac of [true, false]) {
        const { commands, labels, ...rest } = parts(english[name], isMac);
        const wanted = { commands: said(commands, isMac), labels: said(labels, isMac), ...rest };
        assert.deepEqual(parts(text, isMac), wanted, `${language}/${name}, ${isMac ? "on a Mac" : "elsewhere"}`);
      }
    }
    assert.ok(compared, "a page that is not behind");
  });

  test(`what the guide says of other computers is the program's, ${language}`, async () => {
    const table = Object.values(JSON.parse(await readFile(new URL(`../../i18n/${language}.json`, import.meta.url), "utf8"))).flatMap(Object.values);
    // Undo and Redo by themselves, without a step.
    const bare = (text) => text.replace(/\{1 [^}]*\}/, "").replace(/[…:]$/, "").trim().toLowerCase();
    const pairs = new Set(table.filter(Array.isArray).map(([elsewhere, mac]) => `${bare(mac)}/${bare(elsewhere)}`));
    for (const [name, text] of Object.entries(await pages(FOLDER + folderOf(language)))) {
      for (const [, elsewhere, mac] of text.matchAll(/ data-elsewhere="([^"]+)">([^<]*)</g)) {
        const isKnown = (one, other) => pairs.has(`${bare(one)}/${bare(other)}`);
        // A name can have a comma in it, and there are cells with two names.
        const [others, macs] = isKnown(mac, elsewhere) ? [[], []] : [elsewhere, mac].map((path) => path.split(/ ▸ |, /));
        assert.equal(others.length, macs.length, `${name}: ${mac}`);
        const strange = macs.filter((one, n) => one !== others[n] && !isKnown(one, others[n]));
        // The one step that is named: Undo Typing.
        assert.deepEqual(strange.filter((one) => !/typen/.test(one)), [], `${name}: ${mac} is not ${elsewhere}`);
      }
    }
  });
}

test("the guide's buttons and fields are the program's", async () => {
  const folders = [new URL("../page/", import.meta.url), new URL("../../mac/Sources/WriteThen/", import.meta.url), new URL("../../ffi/src/", import.meta.url)];
  const files = (await Promise.all(folders.map(async (folder) => (await readdir(folder)).filter((n) => /\.(js|html|swift|rs)$/.test(n)).map((n) => new URL(n, folder))))).flat();
  const source = (await Promise.all(files.map((file) => readFile(file, "utf8")))).join("\n");
  const labels = new Set(Object.values(await pages(FOLDER)).flatMap((text) => [...text.matchAll(/<i>([^<]*)<\/i>/g)].map((m) => m[1].replaceAll("&amp;", "&"))));
  const quoted = (label) => new RegExp(`["'\`>]${label.replace(/[.*+?^\${}()|[\]\\]/g, "\\$&")}[:",…<'\`.]`);
  assert.deepEqual([...labels].filter((label) => !quoted(label).test(source)), []);
});

for (const language of ["en", ...OTHERS]) {
  const [from, made] = [FOLDER + folderOf(language), MADE + folderOf(language)];
  test(`every link and picture of the guide is there, ${language}`, async () => {
    const all = await pages(made);
    assert.deepEqual(Object.keys(all).sort(), Object.keys(await pages(from)).sort(), "a page that build.sh does not know");
    const files = new Set((await readdir(MADE, { recursive: true })).map((name) => `/guide/${name.replaceAll("\\", "/")}`));
    // The page's own, beside the guide.
    files.add("/icon.svg");
    const places = Object.fromEntries((await Promise.all(["en", ...OTHERS].map(async (one) =>
      Object.entries(await pages(MADE + folderOf(one))).map(([name, text]) => [`/guide/${folderOf(one)}${name}`, text])))).flat());
    const used = new Set();
    for (const [name, text] of Object.entries(all)) {
      const here = `/guide/${folderOf(language)}${name}`;
      for (const [, address] of text.matchAll(/(?:href|src)="([^"]*)"/g)) {
        if (address.startsWith("https://")) continue;
        const { pathname, hash } = new URL(address, `http://writethen.test${here}`);
        assert.ok(files.has(pathname), `${name}: ${address}`);
        if (hash) assert.ok(places[pathname].includes(`id="${hash.slice(1)}"`), `${name}: ${address}`);
        used.add(pathname);
      }
      // In a program's window a link to elsewhere goes to the browser only so.
      assert.equal(text.match(/href="https:/g)?.length, text.match(/href="https:[^"]*" target="_blank" rel="noopener"/g)?.length, name);
      for (const [, picture, width, alt] of text.matchAll(/<img src="([^"]*)" width="(\d+)" alt="([^"]*)"/g)) {
        // Two pixels to the point, as pictures.mjs makes them.
        assert.equal((await readFile(made + picture)).readUInt32BE(16), 2 * width, `${name}: ${picture} is as wide as it says`);
        assert.ok(alt, `${name}: ${picture} is told in words`);
      }
      assert.equal(text.match(/<img/g)?.length ?? 0, text.match(/<img src="[^"]*" width="\d+" alt="[^"]+"/g)?.length ?? 0, name);
    }
    const script = await readFile(FOLDER + "pictures.mjs", "utf8");
    // Those with menus are there once more for the Mac's application, as large, where a Mac has other names for them.
    if (language !== "en") {
      const shows = [...script.matchAll(/^picture\("([^"]+)", \{ menus: true/gm)].map(([, name]) => `${name}.png`).sort();
      const onMac = new URL(`../../mac/guide/${folderOf(language)}pictures/`, import.meta.url);
      assert.deepEqual((await readdir(onMac)).sort(), shows, "the Mac's pictures");
      const size = async (file) => (await readFile(file)).subarray(16, 24).toString("hex");
      for (const name of shows) assert.equal(await size(new URL(name, onMac)), await size(`${FOLDER}${folderOf(language)}pictures/${name}`), name);
    }
    const known = [...script.matchAll(/^picture\("([^"]+)"/gm)].map(([, name]) => `/guide/${folderOf(language)}pictures/${name}.png`);
    const [there, shown] = [files, used].map((all) => [...all].filter((file) => file.startsWith(`/guide/${folderOf(language)}pictures/`)).sort());
    assert.deepEqual(there.filter((file) => !known.includes(file)), [], "pictures that the script does not make");
    assert.deepEqual(shown, there, "pictures in no page");
    if (language === "en") assert.deepEqual(there, known.sort(), "pictures that are not made");
  });
}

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
  const next = guide.page.locator("footer [rel=next]");
  while (await next.count()) {
    const to = await next.evaluate((link) => link.href);
    await next.click();
    await guide.page.waitForURL(to);
    assert.equal(await guide.page.locator("nav [aria-current]").textContent(), await guide.page.locator("h1").textContent());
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

pageTest("Help opens the guide in the language of the program", async (tab, open) => {
  const { page } = tab;
  const guide = await opened(tab, open, () => tab.menu("Help", "Handleiding"));
  const at = () => new URL(guide.page.url()).pathname;
  const [title, lang] = [await guide.title(), await guide.page.evaluate(() => document.documentElement.lang)];
  assert.deepEqual([at(), title, lang], ["/guide/nl/index.html", "Handleiding bij WriteThen", "nl"]);
  // Each page leads to the same one in the other language and back; one that is not there yet is the English one.
  await guide.page.locator("nav a").filter({ hasText: "Tabellen" }).click();
  await becomes("the page", at, "/guide/nl/tables.html");
  await guide.page.locator(".languages a").click();
  await becomes("the page", at, "/guide/tables.html");
  await guide.page.locator(".languages a").click();
  await becomes("the page", at, "/guide/nl/tables.html");
  assert.ok(await guide.page.locator("img").evaluate((img) => img.decode().then(() => img.naturalWidth > 0)), "its picture");
  const here = await pages(FOLDER);
  const there = await pages(FOLDER + "nl/");
  const missing = Object.keys(here).filter((name) => !there[name]);
  assert.equal(await guide.page.locator("nav a").count(), Object.keys(here).length);
  assert.equal(await guide.page.locator("nav a").filter({ hasText: "(Engels)" }).count(), missing.length);
  // As it was left, until the program speaks another language.
  await tab.press(HELP);
  await page.waitForTimeout(300);
  assert.equal(at(), "/guide/nl/tables.html");
  await tab.menu("Bestand", "Voorkeuren voor WriteThen…");
  await tab.dialog.getByLabel("Taal").selectOption("en");
  await tab.answer("OK");
  await tab.menu("Help", "WriteThen Guide");
  await becomes("the page", at, "/guide/index.html");
}, { locale: "nl-NL" });

pageTest("the guide has each language of the program", async (tab) => {
  const languages = await tab.page.evaluate(() => window.writethen.session.constructor.languages().map(({ code }) => code));
  assert.deepEqual(languages.filter((code) => code !== "en").sort(), OTHERS.toSorted());
});

pageTest("the guide has the commands of the computer it is read on", async (tab) => {
  const commands = async () => {
    await tab.page.goto(new URL("/guide/nl/safe.html", tab.page.url()).href);
    return [...await tab.page.locator("main b").allTextContents(), ...await tab.page.locator("main i").allTextContents()];
  };
  await tab.page.addInitScript(() => Object.defineProperty(navigator, "platform", { value: "Linux x86_64", configurable: true }));
  const elsewhere = await commands();
  for (const one of ["Bewerken ▸ Ongedaan maken", "Bestand ▸ Opslaan als…", "Niet opslaan"]) assert.ok(elsewhere.includes(one), one);
  await tab.page.addInitScript(() => Object.defineProperty(navigator, "platform", { value: "MacIntel" }));
  const mac = await commands();
  for (const one of ["Wijzig ▸ Herstel", "Archief ▸ Bewaar als…", "Bewaar niet"]) assert.ok(mac.includes(one), one);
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
  const script = await readFile(FOLDER + "build.sh", "utf8");
  for (const language of ["en", ...OTHERS]) {
    const words = script.match(new RegExp(`^    ${language}\\)[^]*?;;`, "m"))[0];
    const groups = [...words.matchAll(/ [a-z]+="([^"]+)"/g)].map(([, heading]) => heading);
    assert.equal(groups.length, 3);
    for (const [name, text] of Object.entries(await pages(MADE + folderOf(language)))) {
      assert.deepEqual([...text.split("<nav")[1].matchAll(/<h2>([^<]*)<\/h2>/g)].map(([, heading]) => heading), groups, name);
    }
  }
});

// It describes Modern. Who has Classic reads in one place what is otherwise there, and in the table of keys.
test("the guide speaks of Classic in few places", async () => {
  const few = ["index.html", "keys.html", "letter.html", "preferences.html", "writenow.html"];
  for (const language of ["en", ...OTHERS]) {
    const all = Object.entries(await pages(FOLDER + folderOf(language)));
    assert.deepEqual(all.filter(([, text]) => /\b(Classic|Klassiek)\b/.test(text)).map(([name]) => name).sort(), few.filter((name) => all.some(([one]) => one === name)));
  }
});

pageTest("the guide on a narrow window", async (tab) => {
  const names = await Promise.all(["en", ...OTHERS].map(async (one) => Object.keys(await pages(FOLDER + folderOf(one))).map((name) => folderOf(one) + name)));
  for (const name of names.flat()) {
    await tab.page.goto(new URL(`/guide/${name}`, tab.page.url()).href);
    const { scrollWidth, clientWidth } = await tab.page.evaluate(() => {
      const { scrollWidth, clientWidth } = document.documentElement;
      return { scrollWidth, clientWidth };
    });
    assert.ok(scrollWidth <= clientWidth, `${name} is ${scrollWidth} wide in ${clientWidth}`);
  }
}, { width: 360, height: 640 });

pageTest("the guide without a network", async (tab, open) => {
  const { page } = tab;
  await tab.kept();
  await page.context().setOffline(true);
  const guide = await opened(tab, open, () => tab.press(HELP));
  await guide.page.locator("nav a").filter({ hasText: "Tables" }).click();
  await becomes("its picture", () => guide.page.locator("img").evaluate((img) => img.naturalWidth > 0), true);
  await guide.page.goto(new URL("./", guide.page.url()).href);
  assert.equal(await guide.title(), "WriteThen Guide");
  await page.context().setOffline(false);
});

pageTest("as a program it asks for the guide's window", async (tab, open) => {
  const asked = await asProgram(tab);
  await tab.press(HELP);
  await becomes("what is asked", () => asked.filter((what) => what === "guide").length, 1);
  await tab.menu("Help", "WriteThen Guide");
  await becomes("what is asked", () => asked.filter((what) => what === "guide").length, 2);
  // There the guide closes its window with a key. Each has one of its own here: a page that is left while it asks for
  // something has a fault in WebKit.
  for (const [name, key] of [["index", "Escape"], ["index", "Control+w"], ["nl/index", "Escape"]]) {
    const { page } = open.tab(await tab.page.context().newPage());
    await page.addInitScript(() => (window.writethenHost = { region: "US", kept: {} }));
    await page.goto(new URL(`/guide/${name}.html`, tab.page.url()).href);
    await page.locator("h1").waitFor();
    const before = asked.filter((what) => what === "close").length;
    await page.keyboard.press(key);
    await becomes(key, () => asked.filter((what) => what === "close").length, before + 1);
  }
});
