import assert from "node:assert/strict";
import { pageTest } from "./page.mjs";

/** The items of a menu that are dimmed, and those that are ticked. */
const read = async (tab, title) => {
  const { page } = tab;
  await page.locator("#menus .menu > button").filter({ hasText: new RegExp(`^${title}$`) }).click();
  const items = await page.locator("#menus .open .items button").evaluateAll((all) =>
    all.map((b) => ({ label: b.firstChild.textContent, off: b.disabled, ticked: b.classList.contains("checked") })));
  await page.keyboard.press("Escape");
  const of = (which) => items.filter((i) => i[which]).map((i) => i.label);
  return { off: of("off"), ticked: of("ticked") };
};

const VIEWS = ["Insert New Header", "Insert New Footer", "Insert New Footnote", "Table to Text"];
const BREAKS = ["Page Break", "Column Break", "Keep on Same Page", "Allow to Cross Page"];

// spec/menus.md, "Dimmed items" (experiment M5).
pageTest("items are dimmed where they do nothing, and so are their keys", async (tab) => {
  await tab.type("one two");
  assert.deepEqual((await read(tab, "Edit")).off, ["Cut", "Copy", "Clear", "Change Case…"]);
  assert.deepEqual((await read(tab, "Format")).off, ["Table to Text"]);
  assert.deepEqual(await read(tab, "View"), { off: ["Header/Footer View", "Footnote View"], ticked: ["Document View"] });
  assert.deepEqual((await read(tab, "Custom")).off, ["Paste Ruler", "Paste Font-Size-Style"]);
  await tab.press("⌘1", "⌘a");
  assert.deepEqual((await read(tab, "Edit")).off, []);
  assert.deepEqual((await read(tab, "Custom")).off, ["Paste Font-Size-Style"]);

  await tab.press("⇧⌘h");
  await tab.type("Head");
  assert.deepEqual((await read(tab, "File")).off,
    ["Page Setup…", "Print Preview", "Merge…", "Merge Helper", "Save As Default Document"]);
  assert.deepEqual((await read(tab, "Format")).off, [...VIEWS, ...BREAKS]);
  assert.deepEqual(await read(tab, "View"), { off: ["Footnote View", "Go to Page…"], ticked: ["Header/Footer View"] });
  await tab.press("⇧⌘g", "⇧⌘u", "⇧⌘p");
  assert.equal(await tab.dialog.isVisible(), false, "no dialog from a dimmed item's key");
  await tab.press("⌘d", "⇧⌘g");
  assert.equal(await tab.dialog.isVisible(), true, "Go to Page… in the text");
});

pageTest("Count… counts what the view shows", async (tab) => {
  const counted = async (item) => {
    await tab.menu("Edit", item);
    const [title, words] = [await tab.dialog.locator("p").textContent(), await tab.dialog.locator("td").first().textContent()];
    await tab.answer("OK");
    return [title, words];
  };
  await tab.type("one two");
  await tab.press("⇧⌘n");
  await tab.type("three");
  assert.deepEqual(await counted("Count…"), ["Counting words in footnotes…", "1"]);
  await tab.press("⌘d");
  assert.deepEqual(await counted("Count…"), ["Counting words in entire document…", "2"]);
  await tab.press("⌘a");
  assert.deepEqual(await counted("Count Selection…"), ["Counting words in selected text…", "2"]);
});
