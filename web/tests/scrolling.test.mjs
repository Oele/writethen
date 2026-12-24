import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

const PAGE = 802; // From the top of a page to the next one's: Letter, and the band between.

pageTest("scrolling by hand, by Home and End, and back by typing", async (tab) => {
  const desk = tab.page.locator("#desk");
  /** The pages in the window, from 0, and those whose header is shown. */
  const seen = () => tab.page.evaluate((page) => {
    const { clientHeight } = document.getElementById("desk");
    const { view, pages: { top } } = window.writethen;
    const inWindow = view.pages.flatMap((p, k) => (p.y < top + clientHeight && p.y + p.height > top ? [k] : []));
    const headers = [...new Set(view.decorations.map((d) => Math.floor(d.top / page)))];
    return [inWindow, headers];
  }, PAGE);

  await tab.press("⇧⌘h");
  await tab.type("Top of page");
  await tab.press("⌘d", "⇧⌘b", "⇧⌘b", "⇧⌘b", "⇧⌘b");
  await becomes("five pages, the last ones in the window", seen, [[3, 4], [3, 4]]);
  const last = await tab.scrolled();
  await tab.scrollTo(3 * PAGE - 200);
  await becomes("scrolled by hand", seen, [[2, 3], [2, 3]]);
  await tab.press("Home");
  await becomes("Home", async () => [await tab.scrolled(), await seen()], [0, [[0], [0]]]);
  await tab.type("x"); // The insertion point is still on the last page.
  await becomes("typing", async () => [await tab.scrolled(), await seen()], [last, [[3, 4], [3, 4]]]);
  await tab.press("Home", "PageDown");
  await becomes("Page Down", async () => (await tab.scrolled()) > 0, true);
  await tab.press("End");
  await becomes("End", async () => (await seen())[0].at(-1), 4);
});

pageTest("a long document: the page has the lines in the window, and all of it is there", async (tab) => {
  const desk = tab.page.locator("#desk");
  const count = 400;
  const all = Array.from({ length: count }, (_, k) => `Line ${k + 1}`);
  await tab.fill(all.join("\n"));
  /** The lines in the window that the page has, and whether each is drawn there. */
  const seen = () => tab.page.evaluate(() => {
    const [canvas, { clientHeight }] = [document.getElementById("view"), document.getElementById("desk")];
    const { view, pages: { top: above } } = window.writethen;
    const scale = canvas.width / canvas.getBoundingClientRect().width;
    const inWindow = view.lines.filter((l) => l.top >= above && l.top + l.height <= above + clientHeight);
    const isDrawn = ({ top, height, pieces: [{ x }] }) => canvas.getContext("2d")
      .getImageData(x * scale, (top - above) * scale, 40 * scale, height * scale).data.some((v, k) => k % 4 === 0 && v < 100);
    return { all: view.lines.length, texts: inWindow.map((l) => l.pieces[0].text), drawn: inWindow.every(isDrawn) };
  });
  const lines = (from, to) => all.slice(from - 1, to);
  let here = await seen();
  assert.equal(here.texts.at(-1), `Line ${count}`, "typed to the end");
  assert.ok(here.all < 160 && here.drawn, `the lines of three pages at most: ${here.all}`);
  for (const to of [0, 3000, 3700, 1500]) {
    await tab.scrollTo(to);
    await becomes(`at ${to}`, async () => (here = await seen()).drawn && here.texts.length > 20, true);
    const first = Number(here.texts[0].slice(5));
    assert.deepEqual(here.texts, lines(first, first + here.texts.length - 1), "one after another");
    assert.ok(here.all < 160, `${here.all}`);
  }
  // Selected from the first line to the last, though the window has some of it.
  await tab.press("⌘a");
  assert.equal(await tab.selected(), all.join("\n"));
  // A selection that is not in the window at all can still be copied and typed over.
  await tab.scrollTo(0);
  const { x, y } = await desk.boundingBox();
  const line = (await tab.view()).lines[0];
  const left = await tab.page.locator("#view").evaluate((v) => v.getBoundingClientRect().left);
  await tab.page.mouse.dblclick(Math.max(left, x) + line.pieces[0].x + 8, y + line.top + 8);
  await becomes("a word", () => tab.selected(), "Line");
  await tab.scrollTo(4000);
  await becomes("scrolled away", async () => (await tab.view()).highlight.length, 0);
  assert.equal(await tab.selected(), "Line");
  await tab.type("Row");
  await becomes("back at it", async () => (await tab.scrolled()) < 100, true);
  assert.equal((await tab.lines())[0], "Row 1");
});

pageTest("Go to Page…", async (tab) => {
  await tab.press("⇧⌘b", "⇧⌘b", "⇧⌘g");
  await tab.dialog.locator("input[type=number]").fill("2");
  await tab.answer("OK");
  await becomes("the second page's top", () => tab.scrolled(), PAGE);
  assert.equal(await tab.asks(), null);
});

pageTest("a drag held still below the window, and above it", async (tab) => {
  const desk = tab.page.locator("#desk");
  const top = () => tab.scrolled();
  await tab.fill("first" + "\n".repeat(60) + "last");
  /** Where the window is with the last line at its lower edge. */
  const last = await desk.evaluate((d) => {
    const line = window.writethen.view.lines.at(-1);
    return Math.floor(line.top + line.height - d.clientHeight);
  });
  await tab.press("Home");
  await becomes("the text's start", top, 0);
  const box = await desk.boundingBox();
  const { mouse } = tab.page;
  await mouse.move(box.x + 300, box.y + 200);
  await mouse.down();
  await mouse.move(box.x + 300, box.y + box.height + 5);
  await becomes("below, the text's end without another move", async () => (await top()) >= last, true);
  // In the text, also where a slow computer has gone on to the pages' own end: the foot of the last is not.
  await mouse.move(box.x + 300, box.y + box.height / 2);
  const here = await top();
  await tab.page.waitForTimeout(200);
  assert.equal(await top(), here, "back in the window it stops");
  await mouse.up();
  // How high the menus are says whether the last line is there by then.
  assert.match(await tab.selected(), /^\n{40,}(last)?$/);

  await tab.page.waitForTimeout(500); // Not a double click.
  await mouse.down();
  await mouse.move(box.x + 300, box.y - 5);
  await becomes("above, its start", top, 0);
  await mouse.up();
  await tab.press("End");
  await tab.page.waitForTimeout(200);
  assert.ok((await top()) > 0, "let go of, it stops");
  assert.match(await tab.selected(), /^first\n{40,}(last)?$/);
});

pageTest("nothing to scroll where the window is higher than the document", async (tab) => {
  await tab.page.setViewportSize({ width: 1200, height: 1300 });
  const desk = (less) => tab.page.evaluate((less) => {
    const desk = document.getElementById("desk");
    document.body.style.height = `${innerHeight - less}px`;
    // Before the page hears of it.
    return [desk.clientHeight, desk.scrollHeight - desk.clientHeight];
  }, less);
  await becomes("the desk", async () => (await desk(0))[1], 0);
  const [high] = await desk(0);
  assert.ok(high > (await tab.view()).pages[0].height + 100);
  assert.deepEqual(await desk(100), [high - 100, 0]);
});

/** The grey above the first page and below the last, in the window. */
const grey = (tab) => tab.page.evaluate(() => {
  const { view, pages } = window.writethen;
  const desk = document.getElementById("desk");
  const { top } = desk.getBoundingClientRect();
  const bottom = top + desk.clientHeight; // Without the scroll bar.
  const [first, last] = [view.pages[0], view.pages.at(-1)];
  return [pages.toScreen(0, first.y)[1] - top, bottom - pages.toScreen(0, last.y + last.height)[1]].map(Math.round);
});

for (const [look, above, below] of [["Modern", 20, 20], ["Classic", 0, 10]]) {
  pageTest(`above the first page and below the last, ${look}`, async (tab) => {
    await tab.page.evaluate((classic) => localStorage.setItem("writethen.preferences", JSON.stringify({ classic })), look === "Classic");
    await tab.reload();
    // On a low window a new document opens with its first line near the top.
    assert.equal(await tab.scrolled(), 85);
    assert.equal((await grey(tab))[0], -85);
    await tab.press("⇧⌘b", "⇧⌘b", "Home");
    await becomes("Home", () => tab.scrolled(), 0);
    assert.equal((await grey(tab))[0], above);
    // The canvas has its own pixels of that: the first white one is the page's.
    const white = await tab.page.locator("#view").evaluate((canvas) => {
      const { data } = canvas.getContext("2d").getImageData(50, 0, 1, 100);
      return Array.from({ length: 100 }, (_, y) => data[4 * y + 3]).findIndex((alpha) => alpha === 255);
    });
    assert.equal(white, above);
    await tab.press("End");
    await becomes("End", async () => (await grey(tab))[1], below);
    const end = await tab.scrolled();
    await tab.press("End");
    assert.deepEqual([await tab.scrolled(), (await grey(tab))[1]], [end, below], "it is the end");
    await tab.press("PageUp", "PageUp", "PageUp", "PageUp", "PageUp", "PageUp", "PageUp");
    await becomes("Page Up, to the start", async () => (await grey(tab))[0], above);
    // Down the page line by line, while the grey shows: the insertion point is always in the window.
    await tab.press("⌘a", "ArrowLeft");
    await tab.fill("\r".repeat(40));
    await tab.press("⌘a", "ArrowLeft", "Home");
    const isSeen = () => tab.page.evaluate(() => {
      const { view: { caret }, pages } = window.writethen;
      const desk = document.getElementById("desk");
      const { top } = desk.getBoundingClientRect();
      const bottom = top + desk.clientHeight;
      const [from, to] = [0, caret.height].map((down) => pages.toScreen(0, caret.y + down)[1]);
      return from >= top && to <= bottom;
    });
    for (let line = 0; line < 38; line++) {
      await tab.press("ArrowDown");
      assert.ok(await isSeen(), `line ${line + 2}`);
    }
    assert.ok((await tab.scrolled()) > 0, "further than the window is high");
  }, { height: 600 });
}

pageTest("a high window has the first page under the grey, whichever appearance is chosen then", async (tab) => {
  await tab.fill("Alpha\nBravo");
  const [above, below] = await grey(tab);
  assert.ok(above === 20 && below > 20, `${above} above and ${below} below`);
  // A click there goes to the first line, as one between two pages goes to the nearest.
  const press = async (x, y) => tab.page.mouse.click(...(await tab.page.evaluate((at) => window.writethen.pages.toScreen(...at), [x, y])));
  await press(72, -10);
  await tab.type("1");
  const [, bravo] = (await tab.view()).lines;
  await press(72, bravo.top + 5);
  await tab.type("2");
  await tab.shows("1Alpha\n2Bravo");
  for (const [look, above] of [["Classic", 0], ["Modern", 20]]) {
    await tab.menu("File", "WriteThen Preferences…");
    await tab.field("Appearance").selectOption({ label: look });
    await tab.answer("OK");
    await becomes(look, async () => (await grey(tab))[0], above);
  }
}, { width: 1200, height: 1100 });
