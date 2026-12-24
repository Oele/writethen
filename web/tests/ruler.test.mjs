import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

/** The middle of something on the ruler. */
async function middle(tab, what) {
  const box = await what.boundingBox();
  return [box.x + box.width / 2, box.y + box.height / 2];
}
const handle = (tab, title) => middle(tab, tab.page.locator("#ruler .handle").filter({ hasText: title }).first());
const by = ([x, y], across) => [x + across, y];

pageTest("the margins, a tab and the alignment", async (tab) => {
  await tab.type("Alpha");
  const start = await tab.ruler();
  assert.deepEqual([start.left, start.first, start.right, start.alignment], [72, 72, 540, 0]);
  assert.deepEqual(start.tabs, [{ at: 108, kind: 0 }, { at: 144, kind: 0 }, { at: 432, kind: 0 }]);

  const left = await handle(tab, "Left margin");
  await tab.drag(left, by(left, 36));
  // The first line goes along with the left margin (spec/ruler.md).
  await becomes("the left margin", async () => { const r = await tab.ruler(); return [r.left, r.first]; }, [108, 108]);
  const right = await handle(tab, "Right margin");
  await tab.drag(right, by(right, -72));
  await becomes("the right margin", async () => (await tab.ruler()).right, 468);
  await tab.page.getByTitle("Justify").click();
  await becomes("the alignment", async () => (await tab.ruler()).alignment, 1);
  // Let go at 340 points it lands on the nearest sixteenth of an inch.
  await tab.drag(await middle(tab, tab.page.locator("#ruler .well").nth(3)), by(right, -200));
  await becomes("the decimal tab", async () => (await tab.ruler()).tabs.find((t) => t.kind === 3), { at: 342, kind: 3 });

  const tabMarker = await handle(tab, "Decimal tab");
  await tab.drag(tabMarker, [tabMarker[0], tabMarker[1] + 200]);
  await becomes("a tab dragged off is gone", async () => (await tab.ruler()).tabs, start.tabs);
  await tab.press("⌘z");
  await becomes("Undo", async () => (await tab.ruler()).tabs.length, 4);
});

/** Where the ink of each line in the window ends, in points from the paper's left edge. */
function inkEnds(tab) {
  return tab.page.evaluate(() => {
    const { view } = window.writethen;
    const canvas = document.getElementById("view");
    const [box, { top: above }] = [canvas.getBoundingClientRect(), window.writethen.pages];
    const scale = canvas.width / box.width;
    const left = Math.max(0, Math.floor((box.width - view.pages[0].width) / 2));
    const c = canvas.getContext("2d");
    return view.lines.map((line) => {
      const [top, height] = [Math.round((line.top - above) * scale), Math.round(line.height * scale)];
      const across = Math.round(view.pages[0].width * scale);
      const { data } = c.getImageData(Math.round(left * scale), top, across, height);
      let end = 0;
      for (let at = 0; at < data.length; at += 4) {
        if (data[at] + data[at + 1] + data[at + 2] < 300) end = Math.max(end, (at / 4) % across);
      }
      return Math.round(end / scale);
    });
  });
}

pageTest("justified lines are drawn to the right margin", async (tab) => {
  await tab.fill("The quick brown fox jumps over the lazy dog, and the dog does not mind it at all. ".repeat(4) + "End.");
  await tab.press("⌘Home");
  const { right } = await tab.ruler();
  const ragged = await inkEnds(tab);
  assert.ok(ragged.length >= 4, `lines: ${ragged}`);
  assert.ok(ragged.slice(0, -1).some((end) => end < right - 6), `without it some lines are shorter: ${ragged}`);
  await tab.page.getByTitle("Justify").click();
  await becomes("the alignment", async () => (await tab.ruler()).alignment, 1);
  await new Promise((resolve) => setTimeout(resolve, 200));
  const ends = await inkEnds(tab);
  for (const end of ends.slice(0, -1)) assert.ok(Math.abs(end - right) <= 3, `lines end at ${ends}, not at ${right}`);
  assert.equal(ends.at(-1), ragged.at(-1), "but the paragraph's last line does not");
});

pageTest("the buttons for the line spacing", async (tab) => {
  const spacing = async () => (await tab.ruler()).spacing;
  const [less, more] = ["Less line spacing", "More line spacing"].map((title) => tab.page.getByTitle(title));
  await tab.type("first");
  await tab.press("Enter");
  await tab.type("second");
  assert.equal(await spacing(), 16);
  await more.click();
  await becomes("a point more", spacing, 17);
  // With Command every paragraph gets a point more than it has (spec/ruler.md, R3).
  await tab.press("⌘a");
  await more.click({ modifiers: ["ControlOrMeta"] });
  await becomes("the first one", spacing, 17);
  await tab.press("ArrowRight");
  await becomes("the second one", spacing, 18);
  // Held down it goes on, until it is let go; all of it is one step for Undo (R4).
  await less.hover();
  await tab.page.mouse.down();
  await becomes("held down", async () => (await spacing()) <= 14, true);
  await tab.page.mouse.up();
  const stopped = await spacing();
  await new Promise((resolve) => setTimeout(resolve, 600));
  assert.equal(await spacing(), stopped, "let go");
  await tab.press("⌘z");
  await becomes("Undo", spacing, 18);
});

pageTest("the field and the switch for the line spacing", async (tab) => {
  await tab.type("Alpha");
  const field = tab.page.getByLabel("Line spacing in points");
  assert.match(await field.getAttribute("title"), /^Line spacing: how many points high a line is/);
  await field.fill("30");
  await field.press("Enter");
  await tab.page.locator("#ruler select").selectOption({ label: "Fixed" });
  await becomes("fixed at 30", async () => { const r = await tab.ruler(); return [r.spacing, r.fixed]; }, [30, true]);
  // 127 points are the most (R4).
  await field.fill("500");
  await field.press("Enter");
  await becomes("the most", async () => (await tab.ruler()).spacing, 127);
});

for (const classic of [false, true]) {
  pageTest(`all of the ruler in a narrow window, ${classic ? "Classic" : "Modern"}`, async (tab) => {
    const { page } = tab;
    await page.evaluate((classic) => localStorage.setItem("writethen.preferences", JSON.stringify({ classic })), classic);
    await tab.reload();
    for (const part of await page.locator("#ruler .buttons :is(button, input, select)").all()) {
      const { x, width } = await part.boundingBox();
      assert.ok(x >= 0 && x + width <= 390, `${await part.getAttribute("title")}: ${x} to ${x + width}`);
    }
    // The ruler goes along with a page scrolled sideways.
    const lefts = () => page.evaluate(() => ["#space", "#ruler rect.paper"].map((s) => document.querySelector(s).getBoundingClientRect().left));
    await page.locator("#desk").evaluate((d) => (d.scrollLeft = 100));
    await becomes("the ruler over the page", async () => { const [page, ruler] = await lefts(); return page < 0 && Math.abs(page - ruler) < 1; }, true);
  }, { width: 390, height: 500 });
}

/** Where the ruler's buttons begin, the paper and the table's tools are, across the window; and the first page's top,
    the ruler's lower edge and the tools' top. */
const tools = (tab) => tab.page.evaluate(() => {
  const [bar, first, last, paper, table] = ["#ruler", "#ruler .buttons > :first-child", "#ruler .buttons > :last-child", "#space", "#palette"]
    .map((name) => document.querySelector(name).getBoundingClientRect());
  return {
    from: Math.round(first.left - paper.left), left: first.left, end: last.right,
    beside: Math.round(table.left - paper.right), right: table.right, bottom: table.bottom, under: Math.round(table.top - bar.bottom),
  };
});

pageTest("on a wide screen the ruler's buttons begin over the paper, and the table's tools stand beside it", async (tab) => {
  const { page } = tab;
  const zoom = (size) => page.evaluate((size) => {
    window.writethen.pages.zoomTo(size, 0, 200);
    window.writethen.act(() => {});
  }, size);
  await tab.menu("Format", "Insert Table…");
  await tab.answer("OK");
  await page.locator("#palette").waitFor();
  for (const [width, height, sizes] of [[1366, 633, [50, 100, 200]], [1920, 950, [50, 100, 200]], [2560, 1300, [100, 200, 300]]]) {
    await page.setViewportSize({ width, height });
    for (const size of sizes) {
      await zoom(size);
      const { from, beside, under } = await tools(tab);
      // A paper of half a pixel more or less has them on whole ones.
      const near = [from, beside, under].every((n, k) => Math.abs(n - [0, 10, 20][k]) <= 1);
      assert.ok(near, `${size} % in ${width}: ${[from, beside, under]}`);
    }
  }
  // Nothing moves while one types, also to the next page.
  const before = await tools(tab);
  await tab.type("Alpha");
  await tab.press("Tab");
  await tab.type("Bravo");
  assert.deepEqual(await tools(tab), before);

  // Where there is no room they stay in the window: with a large zoom, in a narrow window and in a low one.
  for (const [width, height, size] of [[1366, 633, 400], [1366, 633, "fit"], [640, 700, 100], [700, 700, 50], [390, 700, 100], [1366, 380, 100]]) {
    await page.setViewportSize({ width, height });
    await zoom(size);
    await becomes(`${size} in ${width} by ${height}`, async () => {
      const { left, end, right, bottom, under } = await tools(tab);
      return [left >= 9, end <= width - 9, right <= width - 15, bottom <= height - 8, under === 20 || height < 400];
    }, Array(5).fill(true));
  }
  // And back again.
  await page.setViewportSize({ width: 1920, height: 950 });
  await zoom(100);
  await becomes("back", async () => { const { from, beside, under } = await tools(tab); return [from, beside, under]; }, [0, 10, 20]);
  await tab.menu("File", "WriteThen Preferences…");
  await tab.field("Appearance").selectOption({ label: "Classic" });
  await tab.answer("OK");
  const [bar, first] = await page.evaluate(() => ["#ruler", "#ruler button"].map((s) => document.querySelector(s).getBoundingClientRect().left));
  assert.equal(first - bar, 8, "in Classic they begin at the window's edge");
});
