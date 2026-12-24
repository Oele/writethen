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
