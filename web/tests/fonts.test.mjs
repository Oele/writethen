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

// What browsers say of these at 100 points: how far their x, p, H, l, i and m go up and down, and how wide i and m are.
const FONTS = {
  "Signs One": [[70, 11], [73, 0], [74, 0], [73, 0], [60, 0, 80], [60, 0, 28]], // Webdings
  "Signs Two": [[77, 23], [50, 2], [68, 0], [74, 0], [60, 0, 31], [60, 0, 54]], // Standard Symbols
  "Signs Three": [[70, 0], [70, 0], [71, 0], [71, 0], [70, 0, 65], [70, 0, 81]], // Dingbats
  "No Ink": [[0, 0], [0, 0], [0, 0], [0, 0], [0, 0, 0], [0, 0, 0]],
  "Letters One": [[44, 1], [44, 20], [69, 0], [70, 0], [66, 0, 24], [44, 0, 80]], // Computer Modern
  "Letters Two": [[41, 16], [41, 26], [68, 0], [68, 0], [60, 0, 24], [41, 0, 62]], // Zapf Chancery
  "Letters Three": [[42, 0], [43, 19], [56, 0], [60, 0], [63, 0, 60], [43, 0, 60]], // Courier in WebKitGTK, with the room beside each letter
  "Capitals Only": [[70, 0], [70, 0], [70, 0], [70, 0], [70, 0, 20], [70, 0, 80]],
};
pageTest("the name of a font with signs for letters is in the menu's own", async (tab) => {
  await tab.page.evaluate((fonts) => {
    const { measureText } = CanvasRenderingContext2D.prototype;
    CanvasRenderingContext2D.prototype.measureText = function (text) {
      const known = Object.keys(fonts).find((name) => this.font.includes(name));
      if (!known || !"xpHlim".includes(text)) return measureText.call(this, text);
      const [up, down, wide = 50] = fonts[known]["xpHlim".indexOf(text)];
      return { width: 50, actualBoundingBoxAscent: up, actualBoundingBoxDescent: down, actualBoundingBoxLeft: 0, actualBoundingBoxRight: wide };
    };
  }, FONTS);
  for (const name of Object.keys(FONTS)) {
    await tab.page.evaluate((name) => window.writethen.act((s) => s.say("font", name)), name);
    await open(tab);
    const family = await tab.page.locator("#menus .open .items button.checked span").first().evaluate((span) => getComputedStyle(span).fontFamily);
    assert.equal(family.includes(name), /Letters|Capitals/.test(name), `${name}: ${family}`);
    await tab.press("Escape");
  }
});

pageTest("Symbol shows its own signs, and the text keeps its characters", async (tab) => {
  await tab.menu("Font", "Symbol");
  await tab.type("a >= b");
  await tab.menu("Font", "Geneva");
  await tab.type(" a");
  await becomes("the window", () => tab.pieces((p) => [p.text, p.font]), [["α >= β", "Symbol"], [" a", "Geneva"]]);
  assert.equal((await tab.text()).trim(), "a >= b a");
});
