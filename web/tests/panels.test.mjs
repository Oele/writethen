import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

// In Safari on a Mac a click on a button or a check box does not give that the keyboard. What is round it gets
// it, as it does in every browser where there is nothing to click on: there these tests click.

pageTest("Return and Escape after a click in the Find panel", async (tab) => {
  const panel = tab.page.locator("#find");
  await tab.type("one two one");
  await tab.press("⌘Home", "⌘f");
  await tab.type("two");
  await panel.click({ position: { x: 900, y: 20 } });
  await tab.press("Enter");
  await becomes("found", () => tab.selected(), "two");
  await panel.click({ position: { x: 900, y: 20 } });
  await tab.press("Escape");
  assert.equal(await panel.isVisible(), false);
  await tab.type("three");
  await tab.shows("one three one");
});

pageTest("and in the panels of the styles, the clipboard and the preview", async (tab) => {
  const panel = tab.page.locator("#styles");
  const heading = panel.locator("h2");
  await tab.type("Alpha");
  await tab.press("⇧⌘e");
  await heading.click();
  await tab.press("Enter"); // Edit…
  await becomes("the dialog of a style", () => heading.textContent(), "Paragraph Style");
  await heading.click();
  await tab.press("Escape");
  await panel.waitFor({ state: "hidden" });

  await tab.menu("Edit", "Show Clipboard");
  const clipboard = tab.page.locator("#clipboard");
  await clipboard.locator("h2").click();
  await tab.press("Escape");
  assert.equal(await clipboard.isVisible(), false);

  await tab.press("⇧⌘p");
  const preview = tab.page.locator("#preview");
  await preview.locator(".panel h2").first().click();
  await tab.press("Enter"); // Done
  await preview.waitFor({ state: "hidden" });
  await tab.type(" beta");
  await tab.shows("Alpha beta");
});

pageTest("and in a dialog", async (tab) => {
  await tab.type("Alpha");
  await tab.menu("File", "New");
  await tab.dialog.locator("p").first().click();
  await tab.press("Escape");
  await tab.shows("Alpha");
  await tab.menu("Format", "Insert Table…");
  assert.equal(await tab.page.evaluate(() => document.activeElement.matches("#dialog form *")), true, "something in it has the keyboard");
  await tab.dialog.locator(".buttons").click({ position: { x: 5, y: 10 } });
  await tab.press("Enter");
  await becomes("the table", async () => (await tab.text()).includes("\t\t\t\t"), true);
});

// Safari on an iPhone and an iPad opened the first pop-up at once, over what the dialog asks.
pageTest("a dialog that begins with a pop-up does not open it on an iPhone", async (tab) => {
  const has = () => tab.page.evaluate(() => document.activeElement.localName);
  await tab.menu("File", "Page Setup…");
  assert.equal(await has(), "select", "elsewhere it has the keyboard, as in every dialog");
  await tab.press("Escape");
  await tab.page.addInitScript(() => {
    Object.defineProperty(Navigator.prototype, "vendor", { get: () => "Apple Computer, Inc." });
    Object.defineProperty(Navigator.prototype, "maxTouchPoints", { get: () => 5 });
  });
  await tab.reload();
  await tab.page.setViewportSize({ width: 402, height: 500 });
  for (const item of ["Page Setup…", "WriteThen Preferences…"]) {
    await tab.menu("File", item);
    assert.equal(await has(), "form", item);
    assert.equal(await tab.dialog.evaluate((dialog) => dialog.scrollTop), 0, "it shows from its top");
    await tab.press("Tab");
    assert.equal(await has(), "select", `${item} and the Tab key`);
    await tab.press("Escape");
  }
  await tab.menu("File", "Save As…");
  assert.equal(await has(), "input", "a field that is typed in has it");
  await tab.press("Escape");
});

pageTest("the keys of Save, Open, Print and Find work from a panel and the ruler, and are never the browser's", async (tab) => {
  const { page } = tab;
  await page.evaluate(() => {
    window.left = []; // what the browser does something with
    window.addEventListener("keydown", (e) => setTimeout(() => e.defaultPrevented || (e.key.length === 1 && (e.ctrlKey || e.metaKey) && window.left.push(e.key))));
    window.print = () => window.left.push("printed");
  });
  // After what waits for a key that came before.
  const left = () => page.evaluate(() => new Promise((then) => setTimeout(() => then(window.left.splice(0).join()))));
  const find = page.locator("#find input").first();
  await tab.type("Alpha");
  await tab.press("⌘f");
  await find.waitFor();
  // From the panel, for a document that has no name yet. In the dialog that comes then the keys do nothing.
  await tab.press("⌘s");
  assert.equal(await tab.asks(), "Save As");
  await tab.press("⌘s", "⌘o", "⌘p", "⌘f", "⌘g", "⇧⌘s");
  assert.equal(await tab.asks(), "Save As");
  const saved = await tab.saved(() => tab.answer("Save"));
  assert.equal(saved.name, "Untitled.wn");
  assert.equal(await left(), "");
  // And with a name, from the ruler too.
  await tab.press("⌘f");
  assert.equal((await tab.saved(() => tab.press("⌘s"))).name, "Untitled.wn");
  await page.locator("#ruler input").first().focus();
  assert.equal((await tab.saved(() => tab.press("⌘s"))).name, "Untitled.wn");
  await page.locator("#ruler input").first().focus();
  await tab.press("⌘f");
  await becomes("Find has the keyboard", () => find.evaluate((e) => e === document.activeElement), true);
  // What belongs to a field stays its own.
  await find.fill("one");
  await tab.press("⌘a");
  assert.equal(await find.evaluate((e) => e.selectionEnd - e.selectionStart), 3);
  assert.equal(await left(), "a");
});

pageTest("a table's columns are made wider with the mouse, and make room for another", async (tab) => {
  const columns = async () => (await tab.view()).columns.map((line) => line.x);
  const { mouse } = tab.page;
  const pointer = () => tab.page.locator("#view").evaluate((canvas) => canvas.style.cursor);
  const at = async (n) => {
    const line = (await tab.view()).columns[n];
    return tab.page.evaluate(([x, y]) => window.writethen.pages.toScreen(x, y), [line.x + 2, line.y + 4]);
  };
  await tab.menu("Format", "Insert Table…");
  await tab.field("Columns").fill("3");
  await tab.field("Rows").fill("1");
  await tab.answer("OK");
  await tab.type("One");
  await tab.shows("\nOne\t\t\n");
  const [first, second, end] = await columns();
  await mouse.move(...(await at(0)));
  assert.equal(await pointer(), "col-resize");
  const [x, y] = await at(0);
  await tab.drag([x, y], [x + 50, y]);
  assert.deepEqual(await columns(), [first + 50, second, end]);
  assert.equal(await tab.undoes(), "Undo Set Column Width");
  await tab.press("⌘z");
  assert.deepEqual(await columns(), [first, second, end]);
  await tab.page.getByTitle("Add Columns").click();
  await becomes("four columns", async () => (await columns()).length, 4);
  assert.ok((await columns())[3] <= end + 2 && (await columns())[0] < first, "in the same room");
  assert.equal(await tab.dialog.isVisible(), false);
  // The whole table goes only after a question.
  await tab.press("⌘z", "⌘z", "⌘z");
  await tab.menu("Format", "Insert Table…");
  await tab.field("Columns").fill("1");
  await tab.answer("OK");
  await tab.page.getByTitle("Remove Columns").click();
  await tab.dialog.locator("p", { hasText: "This deletes the whole table, as cells in all of its columns are chosen." }).waitFor();
  await tab.answer("Cancel");
  assert.equal((await columns()).length, 1);
  await tab.look("Classic");
  assert.deepEqual(await columns(), []);
});

pageTest("the borders of cells, with a picture of them", async (tab) => {
  const { page } = tab;
  const of = (label) => tab.dialog.locator("label").filter({ has: page.locator("span", { hasText: new RegExp(`^${label}$`) }) }).locator("select");
  const all = () => tab.dialog.locator("select").evaluateAll((selects) => selects.map((select) => select.selectedOptions[0].textContent));
  const paths = () => tab.dialog.locator(".cells svg path").count();
  await page.evaluate(() => window.writethen.act((s) => s.call("insert_table", 1, 2, 2)));
  const borders = () => page.getByTitle("Borders…").click();
  await borders();
  assert.deepEqual(await all(), ["Line", "Line", "Line", "Line", "Line"], "all round and each edge as they are");
  const before = await paths();
  await of("All round").selectOption({ label: "Double" });
  assert.deepEqual(await all(), ["Double", "Double", "Double", "Double", "Double"]);
  assert.equal(await paths(), before + 4, "the picture has them");
  await of("Left").selectOption({ label: "None" });
  assert.deepEqual(await all(), ["Different", "Double", "Double", "Double", "None"]);
  await tab.answer("OK");
  assert.equal(await tab.undoes(), "Undo Set Cell Border");
  await borders();
  assert.deepEqual(await all(), ["Different", "Double", "Double", "Double", "None"], "and so it is now");
  await tab.answer("Cancel");
  await tab.look("Classic");
  await borders();
  assert.deepEqual([...new Set(await all())], ["Leave as it is"]);
  await tab.answer("Cancel");
});
