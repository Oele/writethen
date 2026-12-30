// WriteThen in Dutch (i18n/): the page in the computer's language or the one chosen, and nothing left in English.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { becomes, pageTest } from "./page.mjs";
import { asMac } from "./menus.mjs";

const bar = (tab) => tab.page.locator("#menus > .menu > button").allTextContents();
const DUTCH = ["Bestand", "Bewerken", "Opmaak", "Stijlen", "Lettertype", "Grootte", "Letterstijl", "Beeld", "Help"];
const ENGLISH = ["File", "Edit", "Format", "Custom", "Font", "Size", "Style", "View", "Help"];
const speaks = (tab) => tab.page.evaluate(() => document.documentElement.lang);

/** What is to be seen or read out and still is one of the page's English texts, and the buttons that are too narrow
    for theirs. */
const wrong = (tab) => tab.page.evaluate(() => {
  const { said } = window.writethen.session.constructor;
  const isEnglish = (text) => !!text && (said(text.trim(), "") ?? text.trim()) !== text.trim();
  const found = [];
  for (const e of document.body.querySelectorAll("*")) {
    // The document's name and its text are the user's.
    if (!e.checkVisibility() || ["name", "keys"].includes(e.id)) continue;
    const own = [...e.childNodes].filter((n) => n.nodeType === Node.TEXT_NODE).map((n) => n.data);
    if (e.matches("select")) found.push(...[...e.options].map((o) => o.text).filter(isEnglish));
    found.push(...[...own, e.title, e.ariaLabel, e.getAttribute("aria-label")].filter(isEnglish));
    // The ring round a button of Classic's stands outside it.
    const text = document.createRange();
    text.selectNodeContents(e);
    const isWide = e.matches("button") ? text.getBoundingClientRect().width > e.clientWidth + 1 : e.scrollWidth > e.clientWidth + 1;
    if (isWide && e.matches("button, dialog, dialog form")) found.push(`narrow: ${e.textContent}`);
  }
  return [...new Set(found)];
});

/** Opens everything that has texts, and looks at it with `look`. */
async function everything(tab, look) {
  const menus = tab.page.locator("#menus > .menu > button, #pop-ups .menu > button");
  for (let n = 0; n < await menus.count(); n++) {
    await menus.nth(n).click();
    await look(`menu ${n}`);
    await menus.nth(n).click();
  }
  // Commands by what the menus run, whatever these are called.
  const { page } = tab;
  const open = async (menu, item) => {
    await page.locator("#menus > .menu > button").nth(menu).click();
    await page.locator("#menus .open .items button").getByText(item, { exact: true }).first().click();
  };
  const dialogs = [
    [0, "Pagina-instelling…"], [0, "Afdruk samenvoegen…"], [0, "Voorkeuren voor WriteThen…"], [0, "Opslaan als…"],
    [0, "Opslaan als standaarddocument…"], [0, "Over WriteThen…"], [1, "Woorden tellen…"], [1, "Hoofdletters en kleine letters…", "⌘a"],
    [2, "Tabel invoegen…", "ArrowLeft"], [2, "Datum/tijd invoegen…"], [2, "Horizontale lijn invoegen…"], [2, "Ruimte tussen alinea’s…"], [5, "Anders…"], [6, "Kleur…"],
    [7, "Naar pagina gaan…"],
  ];
  for (const [menu, item, key] of dialogs) {
    if (key) await tab.press(key);
    await open(menu, item);
    await tab.dialog.waitFor();
    await look(item);
    await page.keyboard.press("Escape");
  }
  for (const [menu, item, panel] of [[1, "Zoeken/vervangen…", "find"], [1, "Spelling controleren…", "spelling"], [0, "Samenvoeghulp", "merge"],
    [1, "Klembord tonen", "clipboard"], [3, "Nieuw…", "styles"]]) {
    await open(menu, item);
    if (panel === "merge") await tab.dialog.waitFor().then(() => page.keyboard.press("Escape"));
    await page.locator(`#${panel}`).waitFor();
    await look(item);
    await page.keyboard.press("Escape");
    await page.locator(`#${panel}`).waitFor({ state: "hidden" });
  }
  await page.keyboard.press("ControlOrMeta+Shift+e");
  await look("the styles");
  await page.keyboard.press("Escape");
  await open(0, "Afdrukvoorbeeld");
  await page.locator("#preview").waitFor();
  await look("the preview");
  await page.locator("#preview .default").click();
}

pageTest("a Dutch computer has a page in Dutch, in both looks", async (tab) => {
  assert.deepEqual(await bar(tab), DUTCH);
  assert.equal(await tab.page.evaluate(() => document.documentElement.translate), false, "Chrome offers no translation");
  assert.equal(await speaks(tab), "nl");
  assert.equal(await tab.title(), "Naamloos – WriteThen");
  const faults = [];
  const look = async (place) => faults.push(...(await wrong(tab)).map((text) => `${place}: ${text}`));
  await tab.type("Zaai de bonen in mei.");
  // The names of the styles, the date and what Undo says come from the core.
  await tab.page.evaluate(() => window.writethen.act((s) => { s.call("character_style", -1); s.say("key", "Return"); s.call("insert_table", 1, 2, 2); }));
  await look("the table's tools");
  const inMenu = () => tab.page.locator("#context button").allTextContents();
  await tab.page.keyboard.press("Shift+F10");
  await look("the menu in a table");
  assert.deepEqual((await inMenu()).slice(-4), ["Cellen splitsen in kolommen", "Cellen samenvoegen", "Vulling…", "Randen…"]);
  await tab.page.keyboard.press("Escape");
  await tab.press("ArrowLeft");
  await everything(tab, look);
  await tab.page.evaluate(() => { document.documentElement.dataset.appearance = "classic"; });
  await everything(tab, look);
  assert.deepEqual([...new Set(faults)], []);
}, { locale: "nl-NL" });

pageTest("the words that are painted on the page are in Dutch too", async (tab) => {
  await tab.page.evaluate(() => {
    const { fillText } = CanvasRenderingContext2D.prototype;
    window.painted = new Set();
    CanvasRenderingContext2D.prototype.fillText = function (text, ...rest) {
      window.painted.add(text);
      return fillText.call(this, text, ...rest);
    };
  });
  // The bar below a header and a footer, in their own view.
  for (const [item, name] of [["Nieuwe koptekst invoegen", "Koptekst"], ["Nieuwe voettekst invoegen", "Voettekst"]]) {
    await tab.menu("Opmaak", item);
    const names = [name, "Even", "Oneven"];
    await becomes(`the bar of the ${name}`, () => tab.page.evaluate((names) => names.filter((text) => window.painted.has(text)), names), names);
    await tab.menu("Beeld", "Terug naar de tekst");
  }
  assert.deepEqual(await tab.page.evaluate(() => ["Header", "Footer", "Odd"].filter((text) => window.painted.has(text))), []);
}, { locale: "nl-NL" });

pageTest("dates in Dutch, and what is asked and said of a file", async (tab) => {
  await tab.menu("Opmaak", "Datum/tijd invoegen…");
  const [long, weekday, numbers, time, date] = await tab.dialog.locator("label").allTextContents();
  assert.match(long, /^\d\d? \p{Ll}+ \d{4}$/u);
  assert.match(weekday, new RegExp(`^\\p{Ll}+dag ${long}$`, "u"));
  assert.match(numbers, /^\d\d?-\d\d?-\d{4}$/);
  assert.match(time, /^\d\d:\d\d$/);
  assert.match(date, /^\p{Ll}\p{Ll} \d\d? \p{Ll}{3} \d{4}$/u);
  await tab.answer("OK");
  await tab.shows(long);
  await tab.choose("#file", "brief.docx", Buffer.from("PK\x03\x04\0\0word/document.xml\0\x01", "latin1"));
  await tab.asked("“brief.docx” is een document van Word dat niet te lezen is. Misschien is het beschadigd.");
  assert.deepEqual(await wrong(tab), []);
  await tab.answer("OK");
  await tab.choose("#insert-file", "tuin.docx", await readFile(new URL("../../core/tests/files/edited.docx", import.meta.url)));
  await tab.asked("Weggelaten: 2 opmerkingen, de tekst die als verwijderd was gemarkeerd en 1 afbeelding die WriteThen niet kan tonen.");
  assert.deepEqual(await wrong(tab), []);
  await tab.answer("OK");
  await tab.choose("#insert-file", "Cut.txt", "This is the first line of a note, which goes on in\nthe second.\n\nCut");
  await tab.asked("Waar eindigt een alinea in “Cut.txt”?");
  assert.deepEqual(await tab.dialog.locator(".sample p").allTextContents(), ["This is the first line of a note, which goes on in", "the second.", "Cut",
    "This is the first line of a note, which goes on in the second.", "Cut"], "what is in the file stays as it is");
  await tab.answer("Annuleren");
  await tab.menu("Bestand", "Nieuw");
  await tab.asked("Wil je de wijzigingen in “Naamloos” opslaan?");
  assert.deepEqual(await wrong(tab), []);
  await tab.answer("Annuleren");
}, { locale: "nl-NL", timezoneId: "Europe/Amsterdam" });

pageTest("the language is chosen in the preferences, at once and for the next time", async (tab) => {
  assert.deepEqual(await bar(tab), ENGLISH);
  await tab.type("Beans ");
  await tab.menu("Edit", "Find/Replace…");
  await tab.menu("File", "WriteThen Preferences…");
  const names = () => tab.field("Language").locator("option").allTextContents();
  assert.deepEqual(await names(), ["As the computer has it", "English", "Nederlands"]);
  await tab.field("Language").selectOption({ label: "Nederlands" });
  await tab.answer("OK");
  assert.deepEqual(await bar(tab), DUTCH);
  assert.equal(await tab.title(), "• Naamloos – WriteThen");
  assert.equal(await tab.page.locator("#menus .name").evaluate((e) => e.innerText.replaceAll("\n", "")), "Naamloos – Bewerkt");
  assert.deepEqual(await wrong(tab), [], "what was open too");
  assert.equal(await tab.page.locator("#find .default").textContent(), "Zoeken");
  // Classic's panels have a title bar, which shows there only.
  const titles = () => tab.page.locator(".title").allTextContents();
  assert.deepEqual(await titles(), ["Zoeken en vervangen", "Spelling controleren", "Samenvoeghulp"]);
  assert.equal(await tab.page.locator("#ruler select").evaluate((s) => s.selectedOptions[0].textContent), "Flexibel");
  await tab.menu("Bewerken", "Typen ongedaan maken");
  await tab.shows("");
  await tab.menu("Bewerken", "Typen opnieuw uitvoeren");
  await tab.shows("Beans ");
  // The date of a marker is in the language too.
  await tab.page.evaluate(() => window.writethen.act((s) => {
    s.call("set_clock", 2027, 3, 1, 9, 5);
    s.say("key", "alt+a");
  }));
  await tab.menu("Opmaak", "Datum/tijd invoegen…");
  await tab.dialog.locator("[role=radiogroup]").last().locator("input").first().check();
  await tab.answer("OK");
  assert.match((await tab.lines()).join(""), /^(ma|di|wo|do|vr|za|zo) \d\d? \p{L}{3} \d{4}$/u);
  await tab.reload();
  assert.deepEqual(await bar(tab), DUTCH, "kept");
  await tab.menu("Bestand", "Voorkeuren voor WriteThen…");
  await tab.field("Taal").selectOption({ label: "English" });
  await tab.answer("OK");
  assert.deepEqual(await bar(tab), ENGLISH);
  assert.equal(await speaks(tab), "en");
  assert.equal(await tab.page.locator("#find input").first().evaluate((input) => input.ariaLabel), "Find text:");
  assert.deepEqual(await titles(), ["Find and replace", "Check Spelling", "Merge Helper"]);
});

pageTest("as the computer has it: the first of its languages that there is, with a Mac's words on a Mac", async (tab) => {
  const { page } = tab;
  const languages = (all) => page.addInitScript((all) => Object.defineProperty(navigator, "languages", { value: all, configurable: true }), all);
  for (const [all, code] of [[["fr-FR", "nl-BE", "en"], "nl"], [["en-US", "nl"], "en"], [["fr"], "en"]]) {
    await languages(all);
    await tab.reload();
    assert.equal(await speaks(tab), code, all.join());
  }
  await languages(["nl"]);
  await asMac(tab);
  assert.deepEqual((await bar(tab)).slice(0, 3), ["Archief", "Wijzig", "Opmaak"]);
  await tab.menu("Archief", "Pagina-instelling…");
  await tab.answer("Annuleer");
});

pageTest("a style's name is the user's, whatever it is", async (tab) => {
  const { page } = tab;
  await page.evaluate(() => window.writethen.act((s) => { s.call("paragraph_style", 0); s.say("style_dialog_name", "Cut"); s.say("key", "Return"); }));
  const named = () => page.locator("#style-bar select").first().evaluate((s) => s.selectedOptions[0].textContent);
  assert.equal(await named(), "Cut");
  await page.locator("#menus > .menu > button").nth(3).click();
  assert.ok((await page.locator("#menus .open .items button").allTextContents()).some((text) => text.startsWith("Cut")));
  assert.ok((await page.locator("#menus .open .items button").allTextContents()).some((text) => text.startsWith("Hoofdtekst")));
}, { locale: "nl-NL" });

pageTest("when the core has stopped, the page still says so in Dutch", async (tab) => {
  await tab.page.evaluate(() => { try { window.writethen.session.insertPict({ length: -1 }); } catch { /* as it should */ } });
  await tab.asked("Er is iets misgegaan in WriteThen, en het kan niet verder. Wat er is veranderd sinds het document is opgeslagen, is verloren.");
}, { locale: "nl-NL" });
