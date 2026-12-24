import assert from "node:assert/strict";
import { WEBKIT, becomes, pageTest } from "./page.mjs";

/** Chooses an appearance in Preferences…, which shows it at once. */
async function choose(tab, look) {
  await tab.menu("File", "WriteThen Preferences…");
  await tab.field("Look & Feel").selectOption({ label: look });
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
  assert.equal(await tab.field("Look & Feel").evaluate((select) => select.selectedOptions[0].textContent), "Classic");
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
  const handle = await tab.page.locator("#ruler .handle").filter({ hasText: "Left margin" }).locator("rect").boundingBox();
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

for (const classic of [false, true]) {
  pageTest(`dialogs say what they are, with their fields in line, ${classic ? "Classic" : "Modern"}`, async (tab) => {
    if (classic) await choose(tab, "Classic");
    const { dialog } = tab;
    const dialogs = [["File", "Page Setup…", "Page Setup"], ["File", "Save As…", "Save As"], ["Format", "Insert Table…", "Insert Table"],
      ["Style", "Color…", "Color"], ["File", "WriteThen Preferences…", "WriteThen Preferences"]];
    for (const [menu, item, title] of dialogs) {
      await tab.menu(menu, item);
      assert.equal(await dialog.locator("p").first().innerText(), title);
      const lefts = await dialog.locator(".fields :is(input, select)").evaluateAll((all) => all.map((e) => Math.round(e.getBoundingClientRect().left)));
      assert.equal(lefts.length, { "Insert Table": 2, "WriteThen Preferences": 6 }[title] ?? 0);
      assert.ok(new Set(lefts).size < 2, `${title}: its fields begin at ${lefts}`);
      if (title === "Save As") {
        const lines = await dialog.locator(".above span").evaluate((e) => e.getClientRects()[0].height / parseFloat(getComputedStyle(e).lineHeight));
        assert.ok(lines < 1.5, `the label of its field has ${lines} lines`);
      }
      if (title === "Color") {
        const [last, sample] = [".swatches button >> nth=-1", ".now > div >> nth=0"].map((name) => dialog.locator(name).boundingBox());
        const gap = (await sample).y - (await last).y - (await last).height;
        assert.ok(gap >= 8, `the sample is ${gap} below the colours`);
      }
      await tab.press("Escape");
      await dialog.waitFor({ state: "hidden" });
    }
  });
}

pageTest("a panel is closed at its right end, and the page stays where it is when the scroll bar comes", async (tab) => {
  for (const [menu, item, panel] of [["Edit", "Find/Replace…", "#find"], ["Edit", "Check Spelling…", "#spelling"]]) {
    await tab.menu(menu, item);
    await tab.page.locator(`${panel} .close`).waitFor();
    const [bar, close] = await Promise.all([panel, `${panel} .close`].map((name) => tab.page.locator(name).boundingBox()));
    const beside = bar.x + bar.width - close.x - close.width;
    assert.ok(beside >= 0 && beside < 20, `${panel}: ${beside} from the end`);
    await tab.page.locator(`${panel} .close`).click();
  }
  const page = () => tab.page.evaluate(() => {
    const desk = document.getElementById("desk");
    return [document.getElementById("space").getBoundingClientRect().left, desk.scrollHeight > desk.clientHeight];
  });
  const [left, before] = await page();
  assert.equal(before, false, "all of the page shows");
  await tab.menu("Format", "Page Break");
  assert.deepEqual(await page(), [left, true]);
}, { width: 1400, height: 1200, bars: true });
