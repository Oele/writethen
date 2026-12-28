// The menu of a right click in the text, which the look of today has and WriteNow has not.

import assert from "node:assert/strict";
import { becomes, pageTest, png } from "./page.mjs";
import { held } from "./site.mjs";

const context = (tab) => tab.page.locator("#context");
/** Where on the screen a place in the view is. */
const screen = (tab, x, y) => tab.page.evaluate(([x, y]) => window.writethen.pages.toScreen(x, y), [x, y]);
/** A press of the right button so far across from where the insertion point is. */
async function rightClick(tab, across = 0) {
  const { x, y, height } = (await tab.view()).caret;
  await tab.page.mouse.click(...(await screen(tab, x + across, y + height / 2)), { button: "right" });
}
const item = (tab, label) => context(tab).locator("button").filter({ hasText: new RegExp(`^${label}((Ctrl\\+|⌘).)?$`) });
/** What stands in the menu: its headings, a dash for a line, and the items, with brackets round the dimmed ones. */
const items = (tab) => context(tab).evaluate((menu) => (menu.hidden ? null : [...menu.querySelectorAll("h2, hr, button")].map((e) => {
  const label = e.firstElementChild?.textContent ?? e.textContent;
  return e.matches("hr") ? "-" : e.disabled ? `(${label})` : label;
})));
const focused = (tab) => tab.page.evaluate(() => document.activeElement.id || document.activeElement.firstElementChild?.textContent);
const offset = (tab) => tab.page.evaluate(() => document.getElementById("keys").selectionStart);
const NONE = ["(Cut)", "(Copy)", "Paste", "(Clear)", "-", "Select All"];
const SOME = ["Cut", "Copy", "Paste", "Clear", "-", "Select All"];
const TOOLS = ["-", "Add Columns", "Add Rows", "Remove Columns", "Remove Rows", "Split Cells into Rows", "Split Cells into Columns", "(Join Cells)", "Fill…", "Borders…"];
pageTest("a right click puts the insertion point there, but in the selection, and opens a menu", async (tab) => {
  await tab.type("alpha bravo charlie");
  await rightClick(tab, -60);
  await becomes("the menu", () => items(tab), NONE);
  const at = await offset(tab);
  assert.ok(at > 6 && at < 14, `${at} in the text`);
  assert.equal(await focused(tab), "context", "the keyboard is the menu's");
  await tab.page.keyboard.press("Escape");
  await becomes("the menu gone", () => items(tab), null);
  assert.equal(await focused(tab), "keys");
  // Copy, of what is selected.
  await tab.press("End", "⌘ArrowRight", "⌥⇧ArrowLeft");
  assert.equal(await tab.selected(), "charlie");
  const { highlight: [{ x, y, width }] } = await tab.view();
  const inside = await screen(tab, x + width / 2, y + 5);
  await tab.page.mouse.click(...inside, { button: "right" });
  await becomes("the menu", () => items(tab), SOME);
  await item(tab, "Cut").click();
  await tab.shows("alpha bravo ");
  await becomes("the clipboard", () => tab.page.evaluate(() => navigator.clipboard.readText()), "charlie");
  assert.equal(await focused(tab), "keys");
  await rightClick(tab);
  await item(tab, "Paste").click();
  await tab.shows("alpha bravo charlie");
  // A press elsewhere closes it, and is one like any other.
  await rightClick(tab);
  await becomes("the menu", async () => (await items(tab))?.length, 6);
  const start = await screen(tab, 72, y + 5);
  await tab.page.mouse.click(...start);
  await becomes("the menu gone", () => items(tab), null);
  assert.equal(await offset(tab), 0);
  assert.equal(await focused(tab), "keys");
  await tab.type("x");
  await tab.shows("xalpha bravo charlie");
});

pageTest("the menu stays in the window", async (tab) => {
  await tab.type("a");
  for (const [x, y] of [[600, 200], [300, 390]]) {
    await tab.page.mouse.click(x, y, { button: "right" });
    await becomes("the menu", async () => (await items(tab))?.length, 6);
    const box = await context(tab).boundingBox();
    assert.ok(box.x > 0 && box.x + box.width <= 640 && box.y > 0 && box.y + box.height <= 400, JSON.stringify(box));
    await tab.page.keyboard.press("Escape");
  }
}, { width: 640, height: 400 });

pageTest("the menu key and ⇧F10 open it at the insertion point", async (tab) => {
  await tab.type("alpha");
  for (const key of ["ContextMenu", "Shift+F10"]) {
    await tab.page.keyboard.press(key);
    await becomes("the menu", () => items(tab), NONE);
    assert.equal(await focused(tab), "Paste", "the first that is not dimmed");
    const { x, y, height } = (await tab.view()).caret;
    const [left, top] = await screen(tab, x, y + height);
    const box = await context(tab).boundingBox();
    assert.ok(Math.abs(box.x - left) < 2 && Math.abs(box.y - top) < 2, `${JSON.stringify(box)} and not ${left}, ${top}`);
    await tab.press("ArrowDown");
    assert.equal(await focused(tab), "Select All");
    await tab.press("ArrowDown");
    assert.equal(await focused(tab), "Paste", "round and round");
    await tab.press("End");
    assert.equal(await focused(tab), "Select All");
    await tab.press("p");
    assert.equal(await focused(tab), "Paste");
    await tab.press("Tab");
    await becomes("the menu gone", () => items(tab), null);
    assert.equal(await focused(tab), "keys");
  }
  await tab.page.keyboard.press("Shift+F10");
  await tab.press("s", "Enter");
  assert.equal(await tab.selected(), "alpha");
  assert.equal(await focused(tab), "keys");
  // As a screen reader finds it.
  await tab.page.keyboard.press("Shift+F10");
  const menu = tab.page.getByRole("menu", { name: "Context menu" });
  assert.equal(await menu.getByRole("menuitem", { name: "Copy" }).getAttribute("aria-keyshortcuts"), "Control+C");
  assert.equal(await menu.getByRole("menuitem").count(), 5);
});

pageTest("Classic has no such menu, and the browser's does not come either", async (tab) => {
  await tab.page.evaluate(() => {
    window.prevented = [];
    window.addEventListener("contextmenu", (e) => window.prevented.push(e.defaultPrevented));
  });
  await tab.type("alpha");
  const right = () => tab.page.mouse.click(500, 300, { button: "right" });
  await right();
  await becomes("the menu", async () => (await items(tab))?.length, 6);
  await tab.page.keyboard.press("Escape");
  await tab.look("Classic");
  await right();
  await tab.page.keyboard.press("Shift+F10");
  await tab.page.keyboard.press("ContextMenu");
  await becomes("asked for with the mouse", () => tab.page.evaluate(() => window.prevented.length >= 2 && window.prevented.every((p) => p)), true);
  assert.equal(await items(tab), null);
});

pageTest("in a table it has the tools for the cells", async (tab) => {
  await tab.page.evaluate(() => window.writethen.act((s) => s.call("insert_table", 1, 2, 2)));
  await tab.type("a");
  await rightClick(tab);
  await becomes("the menu", () => items(tab), [...NONE, ...TOOLS]);
  const { x, y } = (await tab.view()).caret;
  await item(tab, "Add Rows").click();
  await tab.shows("\na\t\n\t\n\t\n");
  // Chosen cells stay so.
  const from = await screen(tab, x - 2, y + 5);
  await tab.drag(from, [from[0] + 250, from[1]]);
  const chosen = () => tab.page.evaluate(() => window.writethen.session.call("chosen_cells"));
  assert.equal(await chosen(), 2);
  await rightClickAt(tab, x + 240, y + 5);
  await item(tab, "Join Cells").click();
  await tab.shows("\na\n\n\t\n\t\n");
  await rightClickAt(tab, x, y + 5);
  await item(tab, "Fill…").click();
  await tab.dialog.locator(".swatches button").nth(3).click();
  await becomes("the cells with a colour", async () => (await tab.view()).fills.filter((f) => String(f.color) !== "65535,65535,65535").length, 1);
});

pageTest("cells are not joined over one that reaches further", async (tab) => {
  await tab.page.evaluate(() => window.writethen.act((s) => s.call("insert_table", 1, 2, 3)));
  await tab.type("a");
  const { x, y } = (await tab.view()).caret;
  const row = (n, by = 0) => screen(tab, x + by, y + 5 + 21 * n);
  const isGrey = () => tab.page.locator("[data-tool='7']").isDisabled();
  const chosen = () => tab.page.evaluate(() => window.writethen.session.call("chosen_cells"));
  assert.deepEqual([await chosen(), await isGrey()], [1, true]);
  await tab.drag(await row(1), await row(1, 250));
  assert.deepEqual([await chosen(), await isGrey()], [2, false]);
  await tab.page.locator("[data-tool='7']").click();
  await tab.shows("\na\t\n\n\n\t\n");
  await tab.drag(await row(0), await row(3));
  assert.deepEqual([await chosen(), await isGrey()], [2, true]);
  await rightClickAt(tab, x, y + 5);
  await becomes("the menu", async () => (await items(tab)).filter((name) => /Join/.test(name)), ["(Join Cells)"]);
});

pageTest("on a picture it chooses that, and gives it its own size back", async (tab) => {
  await tab.type("ab");
  await tab.choose("#insert-file", "red.png", png(100, 60));
  const size = async () => (await tab.view()).lines.flatMap((l) => l.pieces).find((p) => p.graphic)?.graphic.frame;
  await becomes("the picture", size, [-60, 0, 0, 100]);
  await rightClick(tab, -50);
  const menu = ["Cut", "Copy", "Paste", "Clear", "-"];
  await becomes("the menu", () => items(tab), [...menu, "(Original Size)"]);
  await tab.page.keyboard.press("Escape");
  const { x, y, width, height } = (await tab.view()).chosen.frame;
  const corner = await screen(tab, x + width, y + height);
  await tab.drag([corner[0] - 2, corner[1] - 2], [corner[0] - 52, corner[1] - 32]);
  await becomes("the picture", size, [-30, 0, 0, 50]);
  // With the keyboard too.
  await tab.page.keyboard.press("Shift+F10");
  await becomes("the menu", () => items(tab), [...menu, "Original Size"]);
  await tab.press("o", "Enter");
  await becomes("the picture", size, [-60, 0, 0, 100]);
  assert.equal(await tab.undoes(), "Undo Original Size");
  await rightClickAt(tab, x + 5, y + 5);
  await item(tab, "Clear").click();
  await becomes("the picture", size, undefined);
  await tab.shows("ab");
});
const rightClickAt = async (tab, x, y) => tab.page.mouse.click(...(await screen(tab, x, y)), { button: "right" });

pageTest("on a header it opens that in its view", async (tab) => {
  await tab.type("text");
  await rightClickAt(tab, 100, 20);
  await becomes("the menu, without a header", () => items(tab), NONE);
  await tab.page.keyboard.press("Escape");
  await tab.menu("Format", "Insert New Header");
  await tab.type("Top");
  await tab.menu("View", "Back to the Text");
  await rightClickAt(tab, 100, 20);
  await becomes("the menu", () => items(tab), ["Edit Header", "-", ...NONE]);
  await item(tab, "Edit Header").click();
  await becomes("the view", async () => (await tab.view()).view, "headerfooter");
  await tab.type("x");
  assert.deepEqual((await tab.lines()).filter((line) => line.includes("Top")), ["Topx"]);
});

pageTest("a wrong word has its guesses there, once the list of words has come", async (tab) => {
  let come;
  const later = new Promise((resolve) => (come = resolve));
  held.set("words/english.txt", () => later);
  await tab.reload();
  await tab.type("The qick fox");
  await rightClick(tab, -22);
  await becomes("the menu, at once", () => items(tab), NONE);
  await tab.page.keyboard.press("Escape");
  come();
  await becomes("the guesses", async () => (await tab.told("guesses_json"))[0], "quick");
  await tab.page.keyboard.press("Shift+F10");
  const list = await items(tab);
  assert.deepEqual([list[0], list[1], ...list.slice(-7)], ["Spelling", "quick", "-", ...NONE]);
  assert.equal(await focused(tab), "quick");
  await tab.press("Enter");
  await tab.shows("The quick fox");
  await tab.type("er");
  await tab.shows("The quicker fox");
}, { worker: "block" });

pageTest("Paste says when the browser does not let it", async (tab) => {
  await tab.page.evaluate(() => (navigator.clipboard.read = () => Promise.reject(new DOMException("No", "NotAllowedError"))));
  await rightClick(tab);
  await item(tab, "Paste").click();
  await tab.asked("The browser does not let WriteThen see the clipboard here. Ctrl+V pastes what is on it.");
  await tab.answer("OK");
  // What was copied here it knows by itself.
  await tab.type("a");
  await tab.press("⌘a", "⌘c", "ArrowRight");
  await tab.menu("Edit", "Paste");
  await tab.shows("aa");
}, { worker: "block" });
