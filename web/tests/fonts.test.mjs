import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

const CLASSIC = ["Chicago", "Courier", "Geneva", "Helvetica", "Monaco", "New York", "Palatino", "Symbol", "Times"];
const MORE = "This Computer’s Fonts…";
/** The items of the Font menu, which `open` opens. */
const items = (tab) => tab.page.locator("#menus .open .items button").allTextContents();
const open = (tab) => tab.page.locator("#menus .menu > button", { hasText: /^Font$/ }).click();
const font = async (tab) => (await tab.told("format_json")).font;

pageTest("the computer's fonts are in the Font menu once the user asks for them", async (tab) => {
  const { page } = tab;
  await tab.type("Alpha");
  await tab.press("⌘a");
  await open(tab);
  assert.deepEqual(await items(tab), [...CLASSIC, MORE]);
  // Not allowed to name them, the browser gives none.
  await page.locator("#menus .open button", { hasText: MORE }).click();
  await tab.asked("The browser does not let WriteThen see this computer’s fonts. Its settings for this page say whether it may.");
  await tab.answer("OK");
  await page.context().grantPermissions(["local-fonts"]);
  const families = await page.evaluate(async () => [...new Set((await window.queryLocalFonts()).map((f) => f.family))]);
  const others = families.filter((name) => !CLASSIC.includes(name)).sort();
  assert.ok(others.length > 0, "the computer has fonts");
  await tab.menu("Font", MORE);
  await becomes("the menu", async () => [(await items(tab)).slice(0, 9), (await items(tab)).slice(9).sort()], [CLASSIC, others]);
  await page.locator("#menus .open button").filter({ hasText: others[0] }).first().click();
  assert.ok(others.includes(await font(tab)));
  // Allowed once, they are there on the next visit.
  await tab.reload();
  await becomes("the menu after a reload", async () => {
    await open(tab);
    const shown = await items(tab);
    await tab.press("Escape");
    return shown.slice(9).sort();
  }, others);
});

pageTest("a font that only the document has is in the Font menu", async (tab) => {
  await tab.type("Alpha");
  await tab.press("⌘a");
  await tab.page.evaluate(() => window.writethen.act((s) => s.say("font", "No Such Font")));
  await open(tab);
  assert.deepEqual(await items(tab), [...CLASSIC, "No Such Font", MORE]);
  assert.deepEqual(await tab.page.locator("#menus .open .checked").allTextContents(), ["No Such Font"]);
});
