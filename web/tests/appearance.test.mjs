import assert from "node:assert/strict";
import { WEBKIT, becomes, pageTest } from "./page.mjs";

/** Chooses an appearance in Preferences…, which shows it at once. */
async function choose(tab, look) {
  await tab.menu("File", "WriteThen Preferences…");
  await tab.field("Appearance").selectOption({ label: look });
  await tab.answer("OK");
  await becomes("the appearance", () => shown(tab), look);
}
const shown = (tab) => tab.page.evaluate(() => (document.documentElement.dataset.appearance === "classic" ? "Classic" : "Modern"));

/** What of the paper is in the window, a number for the colour of each pixel, row by row, and how far
    it is scrolled; without the insertion point, which blinks. */
const paper = (tab) => tab.page.evaluate(() => {
  const { view, act } = window.writethen;
  act(() => {});
  const canvas = document.getElementById("view");
  const { width, height } = canvas;
  const pixels = new Uint32Array(canvas.getContext("2d").getImageData(0, 0, width, height).data.buffer);
  const [{ x, width: across }] = view.pages;
  const { caret } = view;
  const { top } = window.writethen.pages;
  const rows = [];
  for (let y = 0; y < Math.min(height, 200); y++) {
    const row = Array.from(pixels.subarray(y * width + x, y * width + x + across));
    if (caret && y + top >= caret.y && y + top < caret.y + caret.height) row[caret.x - x] = 0;
    rows.push(row);
  }
  return { rows, top };
});
/** The top of the page, as the numbers of its pixels' colours. */
const pixels = async (tab) => {
  const file = await tab.page.screenshot({ caret: "hide", clip: { x: 0, y: 0, width: 1000, height: 100 } });
  return tab.page.evaluate(async (bytes) => {
    const image = await createImageBitmap(new Blob([new Uint8Array(bytes)]));
    const context = new OffscreenCanvas(image.width, image.height).getContext("2d");
    context.drawImage(image, 0, 0);
    return Array.from(context.getImageData(0, 0, image.width, image.height).data);
  }, [...file]);
};
const colour = (tab, name, property) =>
  tab.page.evaluate(([name, property]) => getComputedStyle(document.querySelector(name))[property], [name, property]);

pageTest("Classic is chosen in the preferences and kept; Modern comes back as it was", async (tab) => {
  await tab.type("Alpha beta");
  assert.equal(await shown(tab), "Modern");
  const before = await pixels(tab);
  await choose(tab, "Classic");
  assert.equal(await colour(tab, "#menus", "backgroundColor"), "rgb(255, 255, 255)");
  assert.match(await colour(tab, "#menus button", "fontFamily"), /^"?WriteThen Classic/);
  await becomes("its letters", () => tab.page.evaluate(() => document.fonts.check('16px "WriteThen Classic"')), true);
  await tab.shows("Alpha beta");
  await tab.reload();
  assert.equal(await shown(tab), "Classic", "after a reload");
  await tab.menu("File", "WriteThen Preferences…");
  assert.equal(await tab.field("Appearance").evaluate((select) => select.selectedOptions[0].textContent), "Classic");
  await tab.answer("Cancel");
  await choose(tab, "Modern");
  await tab.type("Alpha beta");
  // WebKit does not draw the edge of a round mark the same each time; nobody sees that.
  const differs = (await pixels(tab)).filter((value, k) => Math.abs(value - before[k]) > (WEBKIT ? 24 : 0)).length;
  assert.equal(differs, 0, "the menus and the ruler look as before");
});

pageTest("a thick pointer over the text", async (tab) => {
  const pointer = async () => (await colour(tab, "#view", "cursor")).replace(/^url\(.*\)/, "a picture");
  assert.equal(await pointer(), "text");
  await tab.menu("File", "WriteThen Preferences…");
  await tab.field("Text pointer").selectOption({ label: "Thick" });
  await tab.answer("OK");
  await becomes("the pointer", pointer, "a picture 8 10, text");
  await tab.reload();
  assert.equal(await pointer(), "a picture 8 10, text", "after a reload");
});

pageTest("a page is the same in both, but for the selection, which Classic inverts", async (tab) => {
  await tab.type("Alpha beta gamma. ");
  await tab.press("⌘b");
  await tab.type("Bold, and long enough for a second line on a page as wide as this one is, whatever the letters.\nDelta");
  await tab.scrollTo(85); // Where Classic's window is.
  const modern = await paper(tab);
  await choose(tab, "Classic");
  // Not all of it at once: where that fails, Node would need gigabytes to say how.
  const { rows, top } = await paper(tab);
  const other = rows.findIndex((row, y) => row.some((colour, x) => colour !== modern.rows[y]?.[x]));
  assert.deepEqual([top, rows.length, other], [modern.top, modern.rows.length, -1], "with nothing selected: the first row that differs");
  await tab.press("⌘a");
  const [{ x, y, width, height }] = (await tab.view()).highlight;
  const inverted = await paper(tab);
  assert.equal(inverted.top, modern.top);
  const wrong = [];
  for (let row = Math.ceil(y - modern.top); row < Math.floor(y - modern.top + height); row++) {
    for (let column = Math.ceil(x); column < Math.floor(x + width); column++) {
      const [from, to] = [modern.rows[row][column], inverted.rows[row][column]];
      if ((from ^ to) >>> 0 !== 0x00ffffff) wrong.push([column, row, from, to]);
    }
  }
  assert.deepEqual(wrong.slice(0, 5), [], "white on black");
});

pageTest("Classic: the ruler goes with the page, and the keyboard's place shows", async (tab) => {
  await choose(tab, "Classic");
  await tab.type("Alpha");
  const left = (name) => tab.page.locator(name).first().evaluate((e) => e.getBoundingClientRect().left);
  const zero = await left("#ruler .paper");
  assert.equal(zero, (await left("#view")) + (await tab.view()).pages[0].x, "0 on the ruler is the paper's left edge");
  const handle = await tab.page.locator("#ruler .handle").filter({ hasText: "Left margin" }).boundingBox();
  const from = [handle.x + handle.width / 2, handle.y + handle.height / 2];
  await tab.drag(from, [from[0] + 36, from[1]]);
  await becomes("the left margin", async () => (await tab.ruler()).left, 108);
  await tab.menu("Edit", "Find/Replace…");
  const names = ["Find Backward", "Close"];
  for (const name of names) assert.equal(await tab.page.locator("#find").getByLabel(name).count(), 1, `${name} has its name`);
  for (const at of ["#find input", "#find button.default"]) {
    await tab.page.locator(at).first().focus();
    await tab.press("Shift+Tab", "Tab");
    assert.notEqual(await colour(tab, ":focus", "outlineStyle"), "none", at);
  }
  await tab.press("Escape");
  await tab.type("bet");
  await tab.shows("Alphabet");
});

pageTest("Classic in a small window: nothing runs out of it", async (tab) => {
  await choose(tab, "Classic");
  await tab.menu("Edit", "Find/Replace…");
  const { width, height } = await tab.page.evaluate(() => {
    const { scrollWidth, scrollHeight } = document.documentElement;
    return { width: scrollWidth, height: scrollHeight };
  });
  assert.deepEqual([width, height], [360, 600]);
}, { width: 360, height: 600 });
