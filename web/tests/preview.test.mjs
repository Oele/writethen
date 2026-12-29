import assert from "node:assert/strict";
import { becomes, drop, pageTest, png } from "./page.mjs";

const PAGE = 802; // From the top of a page in the document to the next one's.

/** Twelve pages with a line on each; the insertion point is on the last. */
async function twelve(tab) {
  await tab.type("This is page 1.");
  for (let page = 2; page <= 12; page++) {
    await tab.press("⇧⌘b");
    await tab.type(`This is page ${page}.`);
  }
  await becomes("the pages", async () => (await tab.view()).pages.length, 12);
}
const panel = (tab) => {
  const { page } = tab;
  const button = (title) => page.locator(`.panel button[title^="${title}"]`);
  return {
    pages: (what, wanted) => becomes(what, () => page.locator(".sheets canvas").evaluateAll((all) => all.map((c) => +c.title.slice(5))), wanted),
    says: (wanted) => becomes("the panel", () => page.locator(".panel p").textContent(), wanted),
    button,
    press: (title) => button(title).click(),
    sheet: (n) => page.locator(".sheets canvas").nth(n),
    facing: page.locator(".panel input"),
    top: () => page.locator(".sheets").evaluate((sheets) => sheets.scrollTop),
  };
};
const upTo = (n, from = 1) => Array.from({ length: n - from + 1 }, (_, k) => from + k);

pageTest("Print Preview: the views, by keys and wheel", async (tab) => {
  await twelve(tab);
  await tab.press("⇧⌘p");
  const { pages, press, says, button, facing } = panel(tab);
  await pages("it opens at the insertion point", [12]);
  await tab.press("Home");
  await pages("Home", [1]);
  await tab.press("PageDown");
  await pages("Page Down", [2]);
  await press("Two Pages");
  await pages("two pages", [1, 2]);
  await says("Pages 1–2 of 12");
  await tab.page.mouse.move(300, 300);
  await tab.page.mouse.wheel(0, 80);
  await pages("a turn of the wheel", [3, 4]);
  await tab.page.mouse.wheel(0, 80);
  await pages("another", [5, 6]);
  // Page 1 stands alone on the right of its spread.
  await facing.check();
  await pages("facing pages", upTo(7, 4));
  await tab.press("End");
  await pages("End", [10, 11, 12]);
  await press("One Spread");
  await pages("one spread", [10, 11]);
  await press("Many Spreads");
  await pages("many spreads", upTo(12));
  assert.ok((await tab.page.locator(".sheets .blank").count()) > 0, "dashed empty halves");
  await facing.uncheck();
  await press("Many Pages");
  await pages("many pages", upTo(12));
  assert.equal(await button("Move the Page").isDisabled(), true, "there is nothing to move");
  await tab.press("Enter");
  await tab.page.locator("#preview").waitFor({ state: "hidden" });
  await tab.press("⇧⌘p");
  await pages("it opens in the last view", upTo(12));
  await tab.press("Escape");
  await tab.page.locator("#preview").waitFor({ state: "hidden" });
}, { width: 900 });

pageTest("Print Preview: the magnifier, the hand and the way back", async (tab) => {
  await twelve(tab);
  await tab.menu("File", "Print Preview");
  const { pages, press, says, button, sheet, top } = panel(tab);
  await press("Many Pages");
  await pages("many pages", upTo(12));
  const box = await sheet(6).boundingBox();
  await tab.page.mouse.click(box.x + box.width / 2, box.y + box.height * 0.6);
  await pages("one page", [7]);
  await says("Page 7 of 12");
  assert.equal(await button("Two Pages").isDisabled(), true);
  // The height clicked comes to the middle of the window, as far as the page goes.
  const room = await tab.page.locator(".sheets").evaluate((s) => [s.clientHeight, s.scrollHeight - s.clientHeight]);
  await becomes("the place clicked", async () => Math.abs((await top()) - Math.min(792 * 0.6 + 8 - room[0] / 2, room[1])) < 5, true);
  await tab.press("Home");
  await becomes("Home", top, 0);
  await press("Move the Page");
  await tab.drag([300, 400], [300, 330]);
  await becomes("the hand", async () => Math.round(await top()), 70);
  await press("Back to the Whole Page");
  await sheet(0).click();
  await pages("many pages again", upTo(12));
  await press("Go to the Page");
  await sheet(4).click();
  await tab.page.locator("#preview").waitFor({ state: "hidden" });
  const shown = async () => (await tab.scrolled()) / PAGE;
  await becomes("page 5 in the document", shown, 4);
  await tab.type("#"); // The insertion point stayed on page 12.
  await becomes("typing", async () => (await shown()) > 10, true);
  assert.ok((await tab.text()).endsWith("page 12.#"));
}, { width: 900 });

pageTest("Print Preview: a file that is dropped on it takes nothing away under it", async (tab) => {
  await twelve(tab);
  await tab.saved(async () => {
    await tab.press("⌘s");
    await tab.answer("Save");
  });
  await tab.press("⇧⌘p");
  const { pages, press } = panel(tab);
  await pages("it opens", [12]);
  await drop(tab, "letter.txt", "text/plain", "another text\n");
  await press("Many Pages");
  await pages("every page", upTo(12));
  await tab.press("Escape");
  assert.match(await tab.text(), /^This is page 1\./);
});

pageTest("Print Preview: a key that comes at once", async (tab) => {
  await twelve(tab);
  // In one turn of the page, before it has another frame.
  const seen = await tab.page.evaluate(() => {
    const preview = document.getElementById("preview");
    const press = (key, more) => {
      document.activeElement.dispatchEvent(new KeyboardEvent("keydown", { key, ...more, bubbles: true, cancelable: true }));
      return [preview.hidden, preview.querySelector(".sheets canvas")?.title];
    };
    return [press("p", { shiftKey: true, ctrlKey: true, metaKey: true }), press("Home"), press("Enter")];
  });
  assert.deepEqual(seen, [[false, "Page 12"], [false, "Page 1"], [true, undefined]]);
}, { width: 900 });

/** Makes printing leave what it would print, instead of opening the browser's dialog. */
const catchPrint = (tab) => tab.page.evaluate(() => {
  window.print = () => {
    window.printed = {
      pages: [...document.querySelectorAll("#print > :not(style)")].map((page) => [page.localName, page.textContent]),
      style: document.querySelector("#print style").textContent,
    };
    window.dispatchEvent(new Event("afterprint"));
  };
});
pageTest("Print… gives the browser the text of every page", async (tab) => {
  await tab.type("Page one");
  await tab.press("⇧⌘b");
  await tab.type("Two");
  await catchPrint(tab);
  await tab.press("⌘p");
  await tab.page.waitForFunction(() => window.printed);
  const { pages, style } = await tab.page.evaluate(() => window.printed);
  assert.deepEqual(pages, [["svg", "Page one"], ["svg", "Two"]]);
  assert.match(style, /size: 612pt 792pt/);
  await becomes("nothing is left behind", () => tab.page.locator("#print > *").count(), 0);
  // From the preview too.
  await tab.page.evaluate(() => (window.printed = null));
  await tab.press("⇧⌘p");
  await tab.page.locator(".panel button", { hasText: "Print…" }).click();
  await tab.page.waitForFunction(() => window.printed);
  assert.equal(await tab.page.locator("#preview").isVisible(), false);
});

pageTest("printing says that it is at work when that lasts", async (tab) => {
  for (let k = 1; k < 10; k++) {
    await tab.type(`${k}`);
    await tab.press("⇧⌘b");
  }
  // The first page has a picture, and that one takes long.
  await tab.press("⌘Home");
  await tab.choose("#insert-file", "picture.png", png(20, 20));
  await becomes("the picture", async () => (await tab.view()).lines.some(({ pieces }) => pieces.some((p) => p.graphic)), true);
  await catchPrint(tab);
  await tab.page.evaluate(() => {
    const decode = SVGImageElement.prototype.decode;
    const waits = new Promise((resolve) => (window.goOn = resolve));
    SVGImageElement.prototype.decode = async function () {
      await waits;
      return decode.call(this);
    };
  });
  const told = tab.page.locator("#printing");
  assert.equal(await told.isVisible(), false);
  await tab.press("⌘p");
  await told.waitFor();
  assert.match(await told.innerText(), /^Preparing the pages…/);
  // Meanwhile somebody goes on to something else, which keeps the keyboard.
  await tab.press("⇧⌘p");
  await tab.page.evaluate(() => window.goOn());
  await tab.page.waitForFunction(() => window.printed);
  const { pages } = await tab.page.evaluate(() => window.printed);
  assert.equal(pages.map(([, text]) => text).join(" "), "1 2 3 4 5 6 7 8 9 ", "in their order");
  assert.equal(await told.isVisible(), false);
  await tab.press("Enter");
  await tab.page.locator("#preview").waitFor({ state: "hidden" });
});

pageTest("Print Preview says the numbers that are on the pages", async (tab) => {
  await tab.press("⇧⌘b", "⇧⌘b", "⇧⌘u");
  await tab.field("Starting page number").fill("5");
  await tab.answer("OK");
  await tab.press("⇧⌘p");
  const { pages, press, says } = panel(tab);
  await pages("the last", [7]);
  await says("Page 7 of 7");
  await press("Two Pages");
  await tab.press("Home");
  await says("Pages 5–6 of 7");
}, { width: 900 });
