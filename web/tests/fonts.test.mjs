import assert from "node:assert/strict";
import { CHROMIUM, becomes, pageTest } from "./page.mjs";

const CLASSIC = ["Chicago", "Courier", "Geneva", "Helvetica", "Monaco", "New York", "Palatino", "Symbol", "Times"];
// Safari tells a page nothing of the computer's fonts.
const MORE = CHROMIUM ? ["This Computer’s Fonts…"] : [];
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
}, { skip: !CHROMIUM });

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
  await becomes("Courier in its own letters", async () => /^Courier/.test(await css("Courier", "fontFamily")), true);
  await becomes("New York too", async () => /^"?New York/.test(await css("New York", "fontFamily")), true);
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
  await tab.page.waitForTimeout(300);
  assert.doesNotMatch(await css("Courier", "fontFamily"), /Courier/);
});

// The browser has to read a font before it can say anything of its letters, which takes milliseconds for each.
pageTest("the Font menu asks nothing of a font before its name is in sight, and nothing moves when it has its letters", async (tab) => {
  const { page } = tab;
  await page.evaluate(async () => {
    const all = Array.from({ length: 800 }, (_, k) => `Made Up ${String(k).padStart(3, "0")}`);
    window.queryLocalFonts = async () => all.map((family) => ({ family }));
    await (await import("./fonts.js")).findOthers();
    const { measureText } = CanvasRenderingContext2D.prototype;
    window.asked = [];
    CanvasRenderingContext2D.prototype.measureText = function (text) {
      const font = /Made Up \d+/.exec(this.font)?.[0];
      if (font && text === "x") window.asked.push(font);
      return measureText.call(this, text);
    };
    const title = [...document.querySelectorAll("#menus .menu > button")].find((b) => b.textContent === "Font");
    const list = title.nextSibling;
    /** Where the names and the menu are, and which names have letters of their own. */
    window.names = () => {
      const { top, right, bottom } = list.getBoundingClientRect();
      const rows = [...list.querySelectorAll("button")].filter((b) => b.checkVisibility({ contentVisibilityAuto: true }))
        .map((b) => ({ name: b.textContent, box: b.getBoundingClientRect(), own: !!b.firstChild.style.fontFamily }))
        .filter(({ box }) => box.bottom > top && box.top < bottom);
      return { places: rows.map(({ name, box }) => `${name} ${box.top} ${box.bottom}`), own: rows.map((row) => row.own), right, height: list.scrollHeight };
    };
    /** The menu as it is once it is open, before anything else is done, or as the first frame shows it. */
    window.opened = async (inFrame) => {
      title.click();
      const [asked, all] = [window.asked.length, list.querySelectorAll("button").length];
      if (inFrame) await new Promise((shown) => requestAnimationFrame(() => setTimeout(shown)));
      return { ...window.names(), asked, all };
    };
  });
  const names = () => page.evaluate(() => window.names());
  const named = (place) => place.replace(/ [\d.]+ [\d.]+$/, "");
  const asked = () => page.evaluate(() => new Set(window.asked).size);
  const settled = () => becomes("all in sight have their own letters", async () => (await names()).own.every(Boolean), true);
  const first = await page.evaluate(() => window.opened());
  assert.ok(first.places.length > 15, `${first.places.length} names in sight`);
  assert.deepEqual([first.own.some(Boolean), first.asked, first.all >= 809], [false, 0, true]);
  await settled();
  const then = await names();
  assert.deepEqual([then.places, then.right], [first.places, first.right]);
  // Those in sight, and some below them.
  const fonts = await asked();
  assert.ok(fonts < 2 * first.places.length, `${fonts} fonts with ${first.places.length} in sight`);
  // At the end of the menu too, and those between are left alone.
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("End");
  await becomes("the last one", async () => (await names()).places.some((place) => /^Made Up 799|^This/.test(place)), true);
  await settled();
  const later = await asked();
  assert.ok(later > fonts && later < 4 * first.places.length, `${later} fonts then`);
  const last = await names();
  assert.ok(Math.abs(last.height - first.height) < 2, "the menu is as long as it was");
  assert.equal(await page.evaluate(() => document.activeElement.textContent), "Made Up 799");
  // The second time it is where it was, and they are there from the first frame.
  await tab.press("Escape", "Escape");
  await page.evaluate(() => (window.asked = []));
  const again = await page.evaluate(() => window.opened(true));
  assert.deepEqual([again.places.map(named), again.right, again.own.every(Boolean), again.asked], [last.places.map(named), last.right, true, 0]);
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
    // The menu's names get their letters from the top down.
    await becomes("Times has its own letters", () => tab.page.locator("#menus .open .items .font").evaluateAll((all) => all.some((row) => row.firstChild.style.fontFamily.includes("Times"))), true);
    await tab.page.waitForTimeout(100);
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
