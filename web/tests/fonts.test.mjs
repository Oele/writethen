import assert from "node:assert/strict";
import { WEBKIT, becomes, pageTest } from "./page.mjs";

const CLASSIC = ["Chicago", "Courier", "Geneva", "Helvetica", "Monaco", "New York", "Palatino", "Symbol", "Times"];
// Safari tells a page nothing of the computer's fonts.
const MORE = WEBKIT ? [] : ["This Computer’s Fonts…"];
/** The items of the Font menu, which `open` opens. */
const items = (tab) => tab.page.locator("#menus .open .items button").allTextContents();
const open = (tab) => tab.page.locator("#menus .menu > button", { hasText: /^Font$/ }).click();
const font = async (tab) => (await tab.told("format_json")).font;

pageTest("the computer's fonts are in the Font menu once the user asks for them", async (tab) => {
  const { page } = tab;
  await tab.type("Alpha");
  await tab.press("⌘a");
  await open(tab);
  assert.deepEqual(await items(tab), [...CLASSIC, ...MORE]);
  // Not allowed to name them, the browser gives none.
  await page.locator("#menus .open button", { hasText: MORE[0] }).click();
  await tab.asked("The browser does not let WriteThen see this computer’s fonts. Its settings for this page say whether it may.");
  await tab.answer("OK");
  await page.context().grantPermissions(["local-fonts"]);
  const families = await page.evaluate(async () => [...new Set((await window.queryLocalFonts()).map((f) => f.family))]);
  const others = families.filter((name) => !CLASSIC.includes(name)).sort();
  assert.ok(others.length > 0, "the computer has fonts");
  await tab.menu("Font", MORE[0]);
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
}, { skip: WEBKIT });

pageTest("a font that only the document has is in the Font menu", async (tab) => {
  await tab.type("Alpha");
  await tab.press("⌘a");
  await tab.page.evaluate(() => window.writethen.act((s) => s.say("font", "No Such Font")));
  await open(tab);
  assert.deepEqual(await items(tab), [...CLASSIC, "No Such Font", ...MORE]);
  assert.deepEqual(await tab.page.locator("#menus .open .checked").allTextContents(), ["No Such Font"]);
});

pageTest("the menus show the fonts and the styles as they look", async (tab) => {
  const css = (name, of) => tab.page.locator("#menus .open .items button span", { hasText: new RegExp(`^${name}$`) })
    .evaluate((span, of) => getComputedStyle(span)[of], of);
  await open(tab);
  assert.match(await css("Courier", "fontFamily"), /^Courier/);
  assert.match(await css("New York", "fontFamily"), /^"?New York/);
  const size = await css("Times", "fontSize");
  await tab.press("Escape");
  await tab.page.locator("#menus .menu > button", { hasText: /^Style$/ }).click();
  assert.equal(await css("Plain Text", "fontSize"), size);
  assert.equal(await css("Bold", "fontWeight"), "700");
  assert.equal(await css("Italic", "fontStyle"), "italic");
  assert.equal(await css("Strike Thru", "textDecorationLine"), "line-through");
  for (const [name, line] of [["Single", "solid"], ["Double", "double"], ["Dashed", "dashed"], ["Dotted", "dotted"]]) {
    assert.deepEqual([await css(name, "textDecorationLine"), await css(name, "textDecorationStyle")], ["underline", line]);
  }
  await tab.press("Escape");
  // The preference takes the fonts back to the menu's own, also after a reload.
  await tab.menu("File", "WriteThen Preferences…");
  assert.equal(await tab.field("Actual fonts").isChecked(), true);
  await tab.field("Actual fonts").uncheck();
  await tab.answer("OK");
  await tab.reload();
  await open(tab);
  assert.doesNotMatch(await css("Courier", "fontFamily"), /Courier/);
});

pageTest("Symbol shows its own signs, and the text keeps its characters", async (tab) => {
  await tab.menu("Font", "Symbol");
  await tab.type("a >= b");
  await tab.menu("Font", "Geneva");
  await tab.type(" a");
  await becomes("the window", () => tab.pieces((p) => [p.text, p.font]), [["α >= β", "Symbol"], [" a", "Geneva"]]);
  assert.equal((await tab.text()).trim(), "a >= b a");
});
