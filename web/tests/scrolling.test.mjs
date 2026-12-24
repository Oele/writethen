import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

const PAGE = 802; // From the top of a page to the next one's: Letter, and the band between.

pageTest("scrolling by hand, by Home and End, and back by typing", async (tab) => {
  const desk = tab.page.locator("#desk");
  const top = () => desk.evaluate((d) => d.scrollTop);
  /** The pages in the window, from 0, and those whose header is shown. */
  const seen = () => tab.page.evaluate((page) => {
    const { scrollTop, clientHeight } = document.getElementById("desk");
    const { view } = window.writethen;
    const inWindow = view.pages.flatMap((p, k) => (p.y < scrollTop + clientHeight && p.y + p.height > scrollTop ? [k] : []));
    const headers = [...new Set(view.decorations.map((d) => Math.floor(d.top / page)))];
    return [inWindow, headers];
  }, PAGE);

  await tab.press("⇧⌘h");
  await tab.type("Top of page");
  await tab.press("⌘d", "⇧⌘b", "⇧⌘b", "⇧⌘b", "⇧⌘b");
  await becomes("five pages, the last ones in the window", seen, [[3, 4], [3, 4]]);
  const last = await top();
  await desk.evaluate((d, to) => (d.scrollTop = to), 3 * PAGE - 200);
  await becomes("scrolled by hand", seen, [[2, 3], [2, 3]]);
  await tab.press("Home");
  await becomes("Home", async () => [await top(), await seen()], [0, [[0], [0]]]);
  await tab.type("x"); // The insertion point is still on the last page.
  await becomes("typing", async () => [await top(), await seen()], [last, [[3, 4], [3, 4]]]);
  await tab.press("Home", "PageDown");
  await becomes("Page Down", async () => (await top()) > 0, true);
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
    const [canvas, { scrollTop, clientHeight }] = [document.getElementById("view"), document.getElementById("desk")];
    const { view } = window.writethen;
    const scale = canvas.width / canvas.getBoundingClientRect().width;
    const inWindow = view.lines.filter((l) => l.top >= scrollTop && l.top + l.height <= scrollTop + clientHeight);
    const isDrawn = ({ top, height, pieces: [{ x }] }) => canvas.getContext("2d")
      .getImageData(x * scale, (top - scrollTop) * scale, 40 * scale, height * scale).data.some((v, k) => k % 4 === 0 && v < 100);
    return { all: view.lines.length, texts: inWindow.map((l) => l.pieces[0].text), drawn: inWindow.every(isDrawn) };
  });
  const lines = (from, to) => all.slice(from - 1, to);
  let here = await seen();
  assert.equal(here.texts.at(-1), `Line ${count}`, "typed to the end");
  assert.ok(here.all < 160 && here.drawn, `the lines of three pages at most: ${here.all}`);
  for (const to of [0, 3000, 3700, 1500]) {
    await desk.evaluate((d, y) => (d.scrollTop = y), to);
    await becomes(`at ${to}`, async () => (here = await seen()).drawn && here.texts.length > 20, true);
    const first = Number(here.texts[0].slice(5));
    assert.deepEqual(here.texts, lines(first, first + here.texts.length - 1), "one after another");
    assert.ok(here.all < 160, `${here.all}`);
  }
  // Selected from the first line to the last, though the window has some of it.
  await tab.press("⌘a");
  assert.equal(await tab.selected(), all.join("\n"));
  // A selection that is not in the window at all can still be copied and typed over.
  await desk.evaluate((d) => (d.scrollTop = 0));
  const { x, y } = await desk.boundingBox();
  const line = (await tab.view()).lines[0];
  const left = await tab.page.locator("#view").evaluate((v) => v.getBoundingClientRect().left);
  await tab.page.mouse.dblclick(Math.max(left, x) + line.pieces[0].x + 8, y + line.top + 8);
  await becomes("a word", () => tab.selected(), "Line");
  await desk.evaluate((d) => (d.scrollTop = 4000));
  await becomes("scrolled away", async () => (await tab.view()).highlight.length, 0);
  assert.equal(await tab.selected(), "Line");
  await tab.type("Row");
  await becomes("back at it", () => desk.evaluate((d) => d.scrollTop < 100), true);
  assert.equal((await tab.lines())[0], "Row 1");
});

pageTest("Go to Page…", async (tab) => {
  await tab.press("⇧⌘b", "⇧⌘b", "⇧⌘g");
  await tab.dialog.locator("input[type=number]").fill("2");
  await tab.answer("OK");
  await becomes("the second page's top", () => tab.page.locator("#desk").evaluate((d) => d.scrollTop), PAGE);
  assert.equal(await tab.asks(), null);
});

pageTest("a drag held still below the window, and above it", async (tab) => {
  const desk = tab.page.locator("#desk");
  const top = () => desk.evaluate((d) => d.scrollTop);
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
  await mouse.move(box.x + 300, box.y + box.height - 40);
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
