import assert from "node:assert/strict";
import { FIREFOX, becomes, pageTest } from "./page.mjs";

const EDGE = 12; // The desk that shows round the window.

/** Where something is: left, top, right and bottom. */
const place = (tab, name) => tab.page.locator(name).evaluate((e) => {
  const { left, top, right, bottom } = e.getBoundingClientRect();
  return [left, top, right, bottom].map(Math.round);
});
const windowIs = (tab) => place(tab, "#window");
/** The page in Classic, a place on the title and the corner where the window is sized. */
async function classic(tab) {
  await tab.page.evaluate(() => localStorage.setItem("writethen.preferences", JSON.stringify({ classic: true })));
  await tab.reload();
}
const onTitle = async (tab, from = 60) => {
  const [left, top] = await place(tab, "#title");
  return [left + from, top + 10];
};
const corner = async (tab) => (await windowIs(tab)).slice(2).map((n) => n - 6);
const by = ([x, y], across, down) => [x + across, y + down];

pageTest("Classic's window as it opens: in the middle, as wide as the paper, and with nothing that does nothing", async (tab) => {
  const boxes = () => Promise.all(["#zoom-box", "#size-box"].map((box) => tab.page.locator(box).isVisible()));
  assert.deepEqual(await boxes(), [false, false], "Modern has no window of its own");
  await classic(tab);
  const [, , , menus] = await place(tab, "#menus");
  const [left, top, right, bottom] = await windowIs(tab);
  assert.deepEqual([left + right, top, bottom], [1400, menus + EDGE, 900 - EDGE]);
  assert.equal(right - left, 612 + 18, "the paper, a scroll bar and two lines");
  assert.deepEqual(await boxes(), [true, true]);
  assert.equal(await tab.page.locator("#window").getByRole("button", { name: "Zoom Window" }).count(), 1, "the zoom box has a name");
  assert.equal(await tab.page.locator("#title button").count(), 1, "and there is no close box");
}, { width: 1400, height: 900 });

pageTest("Classic's window is dragged by its title, sized at its corner, and there again the next time", async (tab) => {
  await classic(tab);
  await tab.type("Alpha");
  const start = await windowIs(tab);
  const title = await onTitle(tab);
  await tab.drag(title, by(title, -200, 90));
  // It gets lower instead of running off the desk.
  const moved = [start[0] - 200, start[1] + 90, start[2] - 200, start[3]];
  assert.deepEqual(await windowIs(tab), moved);
  await tab.type(" bravo");
  await tab.shows("Alpha bravo");
  assert.equal(await tab.undoes(), "Undo Typing");

  await tab.drag(await corner(tab), by(await corner(tab), 150, -200));
  const sized = [moved[0], moved[1], moved[2] + 150, moved[3] - 200];
  assert.deepEqual(await windowIs(tab), sized);
  const lefts = () => tab.page.evaluate(() => ["#space", "#ruler rect.paper"].map((s) => document.querySelector(s).getBoundingClientRect().left));
  await becomes("the ruler over the page", async () => { const [page, ruler] = await lefts(); return Math.abs(page - ruler) < 1; }, true);
  // What is in the window goes along: the text is where it is clicked.
  const at = await tab.page.evaluate(() => window.writethen.pages.toScreen(74, window.writethen.view.lines[0].top + 8));
  await tab.page.mouse.click(...at);
  await tab.type("1");
  await tab.shows("1Alpha bravo");
  await tab.drag(await corner(tab), by(await corner(tab), 0, 100));
  await tab.drag(await corner(tab), by(await corner(tab), 0, -100));

  await tab.reload();
  assert.deepEqual(await windowIs(tab), sized, "after a reload");
  // Without the page's script. (No worker, which would have kept it: taken away while it is still being installed,
  // WebKit's hangs.)
  await tab.page.route("**/writethen.js", (route) => route.abort());
  await tab.page.reload();
  assert.equal(await tab.page.evaluate(() => typeof window.writethen), "undefined");
  assert.deepEqual(await windowIs(tab), sized, "from the first paint on");
  tab.faults.length = 0; // The script that was kept away.
}, { width: 1400, height: 900, worker: "block" });

pageTest("Classic's window: how far a hand can go", async (tab) => {
  await classic(tab);
  const [, top, , bottom] = await windowIs(tab);
  let title = await onTitle(tab);
  await tab.drag(title, [2, title[1] - 60]);
  assert.deepEqual((await windowIs(tab)).slice(0, 2), [EDGE, top], "the corner of the desk");
  title = await onTitle(tab);
  await tab.drag(title, [1399, 899]);
  const [left, down, right, end] = await windowIs(tab);
  assert.deepEqual([right, right - left, end], [1400 - EDGE, 630, bottom], "right as far as it is whole");
  assert.equal(end - down, 224, "down as far as something shows");
  await tab.drag(await onTitle(tab), [left + 60, 60]);
  assert.deepEqual((await windowIs(tab))[3], bottom, "up again it is as high as the desk has room for");
  await tab.drag(await corner(tab), [5, 5]);
  const small = await windowIs(tab);
  assert.deepEqual([small[2] - small[0], small[3] - small[1]], [320, 224], "the least");
  await tab.drag(await corner(tab), [1399, 899]);
  assert.deepEqual((await windowIs(tab)).slice(2), [1400 - EDGE, bottom], "the most");
}, { width: 1400, height: 900 });

pageTest("Classic's window is as large as the desk after a double click on the title, and what it was after another", async (tab) => {
  await classic(tab);
  await tab.type("Alpha");
  const start = await windowIs(tab);
  const all = [EDGE, start[1], 1400 - EDGE, 900 - EDGE];
  await tab.page.mouse.dblclick(...(await onTitle(tab)));
  assert.deepEqual(await windowIs(tab), all);
  await tab.reload();
  assert.deepEqual(await windowIs(tab), all, "after a reload");
  await tab.page.locator("#zoom-box").click();
  assert.deepEqual(await windowIs(tab), start, "the zoom box does the same");
  await tab.drag(await corner(tab), by(await corner(tab), -100, -300));
  const own = await windowIs(tab);
  await tab.page.locator("#zoom-box").click();
  assert.deepEqual(await windowIs(tab), all);
  await tab.type("#");
  await tab.shows("#");
  // Dragged away it has its own size again, and stays under the pointer.
  const title = await onTitle(tab, 1100);
  await tab.drag(title, by(title, 0, 40));
  const [left, top, right, bottom] = await windowIs(tab);
  assert.deepEqual([right - left, bottom - top], [own[2] - own[0], own[3] - own[1]]);
  assert.ok(left < title[0] && title[0] < right && top === own[1] + 40, `${left} to ${right}, ${top}`);
}, { width: 1400, height: 900 });

pageTest("Classic's window in a browser window that gets smaller", async (tab) => {
  await classic(tab);
  const title = await onTitle(tab);
  await tab.drag(title, by(title, 350, 100));
  await tab.drag(await corner(tab), by(await corner(tab), -20, -50));
  const own = await windowIs(tab);
  await tab.page.setViewportSize({ width: 800, height: 600 });
  const [left, top, right, bottom] = await windowIs(tab);
  assert.deepEqual([right - left, right, top], [own[2] - own[0], 800 - EDGE, own[1]], "it goes to the left");
  assert.ok(bottom <= 600 - EDGE, `and gets lower: ${bottom}`);
  await tab.menu("Edit", "Find/Replace…");
  const [, , , lower] = await windowIs(tab);
  const [, find, , end] = await place(tab, "#find");
  assert.ok(lower < find && end <= 600, "the panel has its place under it");
  await tab.press("Escape");
  await tab.page.setViewportSize({ width: 1400, height: 900 });
  await becomes("back", () => windowIs(tab), own);
  assert.deepEqual(await tab.page.evaluate(() => [document.documentElement.scrollWidth, document.documentElement.scrollHeight]), [1400, 900]);

  // On a telephone it is the whole screen, and stays so.
  await tab.page.setViewportSize({ width: 390, height: 700 });
  const [, , , menus] = await place(tab, "#menus");
  const all = [0, menus, 390, 700];
  assert.deepEqual(await windowIs(tab), all);
  assert.ok(!(await tab.page.locator("#zoom-box").isVisible()) && !(await tab.page.locator("#size-box").isVisible()));
  await tab.drag(await onTitle(tab), [200, 400]);
  await tab.page.mouse.dblclick(...(await onTitle(tab)));
  assert.deepEqual(await windowIs(tab), all);
  await tab.page.setViewportSize({ width: 1400, height: 900 });
  await becomes("back again", () => windowIs(tab), own);
}, { width: 1400, height: 900 });

pageTest("Classic: the table tools stand beside the window, or on the page where there is no room", async (tab) => {
  await classic(tab);
  await tab.menu("Format", "Insert Table…");
  await tab.answer("OK");
  await tab.page.locator("#palette").waitFor();
  const beside = async () => (await place(tab, "#palette"))[0] - (await windowIs(tab))[2];
  assert.ok((await beside()) >= 0 && (await beside()) < 20, `${await beside()}`);
  await tab.page.locator("#zoom-box").click();
  const [[left, , right], [, , end]] = [await place(tab, "#palette"), await windowIs(tab)];
  assert.ok(right <= end - 17 && left > end - 80, `${left} to ${right} in a window to ${end}`);
}, { width: 1400, height: 900 });

const OPEN = {
  find: (tab) => tab.press("⌘f"),
  spelling: (tab) => tab.menu("Edit", "Check Spelling…"),
  clipboard: (tab) => tab.menu("Edit", "Show Clipboard"),
  styles: (tab) => tab.press("⇧⌘y"),
};
async function openPanel(tab, id) {
  await OPEN[id](tab);
  await tab.page.locator(`#${id}`).waitFor();
  // Once it has its words this one looks at the selection, which may not change before that.
  if (id === "spelling") await tab.page.locator("#spelling button:enabled", { hasText: "Check" }).waitFor();
}
/** Drags a panel by its title, from left of the middle, where the name is. */
async function pull(tab, id, across, down) {
  const [left, top, right] = await place(tab, `#${id} :is(.title, h2)`);
  const from = [left + (right - left) / 4, top + 12];
  await tab.drag(from, by(from, across, down));
}

for (const [look, ids] of [["Classic", ["find", "spelling", "clipboard", "styles"]], ["Modern", ["clipboard", "styles"]]]) {
  pageTest(`${look}: panels are dragged by their title, stay whole on the desk, and are there again the next time`, async (tab) => {
    if (look === "Classic") await classic(tab);
    const [, , , menus] = await place(tab, "#menus");
    const places = {};
    for (const id of ids) {
      await openPanel(tab, id);
      const [left, top, right, bottom] = await place(tab, `#${id}`);
      // To the middle first, for there is room round it there.
      const [x, y] = [Math.round(700 - (left + right) / 2), Math.round(450 - (top + bottom) / 2)];
      await pull(tab, id, x, y);
      assert.deepEqual(await place(tab, `#${id}`), [left + x, top + y, right + x, bottom + y], id);
      await pull(tab, id, -1300, -800);
      assert.deepEqual((await place(tab, `#${id}`)).slice(0, 2), [0, menus], `${id} at the menus`);
      await pull(tab, id, 1300, 890);
      assert.deepEqual((await place(tab, `#${id}`)).slice(2), [1400, 900], `${id} in the other corner`);
      await pull(tab, id, -100, -150);
      places[id] = await place(tab, `#${id}`);
      assert.deepEqual(places[id].slice(2), [1300, 750]);
      await tab.press("Escape");
      await tab.page.locator(`#${id}`).waitFor({ state: "hidden" });
      await openPanel(tab, id);
      assert.deepEqual(await place(tab, `#${id}`), places[id], `${id} opened again`);
      await tab.press("Escape");
    }
    await tab.reload();
    for (const id of ids) {
      await openPanel(tab, id);
      await becomes(`${id}, the next time`, () => place(tab, `#${id}`), places[id]);
      const [left, top, right, bottom] = places[id];
      await tab.page.setViewportSize({ width: 900, height: 600 });
      await becomes(`${id} on a smaller desk`, () => place(tab, `#${id}`), [900 - (right - left), 600 - (bottom - top), 900, 600]);
      await tab.page.setViewportSize({ width: 1400, height: 900 });
      await becomes(`${id} on the large one`, () => place(tab, `#${id}`), places[id]);
      await tab.press("Escape");
    }
  }, { width: 1400, height: 900, skip: FIREFOX && "Playwright's mouse stays in the window there" });
}

pageTest("a panel that is dragged leaves the keyboard where it is, and its room to the document", async (tab) => {
  await classic(tab);
  await tab.type("Alpha bravo Alpha");
  await tab.press("⌘ArrowUp", "⌘f");
  await tab.type("Al");
  const [, , , low] = await windowIs(tab);
  await pull(tab, "find", 100, -300);
  assert.ok((await windowIs(tab))[3] > low + 100, "the window has the room");
  await tab.type("pha");
  await tab.press("Enter");
  await becomes("found", () => tab.selected(), "Alpha");
  await tab.press("Escape");
  // Check Spelling leaves it to the text, and stays there while one types.
  await openPanel(tab, "spelling");
  await pull(tab, "spelling", 100, -300);
  await tab.press("⌘a");
  await tab.type("Delta");
  await tab.shows("Delta");
  // The styles' panel is made anew with what is chosen for the style.
  await openPanel(tab, "styles");
  await pull(tab, "styles", -200, -100);
  const at = await place(tab, "#styles");
  await tab.page.locator("#ruler").getByRole("button", { name: "Centre", exact: true }).click();
  await becomes("the style", async () => (await tab.page.locator("#styles .definition").textContent()).includes("Center"), true);
  assert.deepEqual((await place(tab, "#styles")).slice(0, 2), at.slice(0, 2));
  // The one that was pressed last is in front, under the menus.
  const top = async (id) => {
    const [left, down] = await place(tab, `#${id}`);
    return tab.page.evaluate(([x, y]) => document.elementFromPoint(x, y).closest("section, nav").id, [left + 60, down + 10]);
  };
  const [left, down] = await place(tab, "#spelling");
  await pull(tab, "styles", left - at[0] + 10, down - at[1] - 5);
  assert.equal(await top("spelling"), "styles");
  await tab.page.locator("#spelling").click({ position: { x: 5, y: 60 } });
  assert.equal(await top("spelling"), "spelling");
  await pull(tab, "spelling", -1300, -800);
  await tab.page.locator("#menus button", { hasText: "File" }).first().click();
  assert.equal(await top("spelling"), "menus");
}, { width: 1400, height: 900 });
