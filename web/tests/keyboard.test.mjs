// The text keeps the keyboard while the mouse is busy round it, as in WriteNow, where no other window takes the keys then.
import assert from "node:assert/strict";
import { FIREFOX, WEBKIT, becomes, pageTest } from "./page.mjs";

/** What has the keyboard: the text, or what else. */
const holder = (tab) => tab.page.evaluate(() => (document.activeElement.id === "keys" ? "the text" : document.activeElement.outerHTML.slice(0, 80)));
const box = (tab, name) => tab.page.locator(name).first().boundingBox();
const scrolled = (tab) => tab.page.evaluate(() => document.getElementById("desk").scrollTop);

for (const look of ["Modern", "Classic"]) {
  pageTest(`after a press beside the text it is typed in still, ${look}`, async (tab) => {
    const { mouse } = tab.page;
    await tab.page.evaluate((classic) => localStorage.setItem("writethen.preferences", JSON.stringify({ classic })), look === "Classic");
    await tab.reload();
    await tab.fill("Alpha\n".repeat(120));
    await tab.press("⇧⌘t");
    await tab.answer("OK");
    // The insertion point in one cell: some of the table tools are dimmed.
    await tab.press("Tab");
    const pressed = async (what, x, y) => {
      await mouse.click(x, y);
      assert.equal(await holder(tab), "the text", what);
    };
    const [desk, ruler] = [await box(tab, "#desk"), await box(tab, "#ruler .buttons")];
    const [right, middle] = [desk.x + desk.width, desk.y + desk.height / 2];
    const dimmed = await box(tab, "#palette button:disabled");
    await pressed("a dimmed table tool", dimmed.x + 12, dimmed.y + 12);
    await pressed("the grey beside the page, or the paper", desk.x + 3, middle);
    await pressed("the ruler's end", ruler.x + ruler.width - 8, ruler.y + 8);
    const scale = await box(tab, "#ruler .scale");
    await pressed("the ruler's scale", scale.x + scale.width / 2, scale.y + 5);

    // WebKit's own scroll bars here are over the page, and do not show.
    if (!WEBKIT || look === "Classic") {
      const before = await scrolled(tab);
      await pressed("the scroll bar's track", right - 6, desk.y + 40);
      await becomes("scrolled up", async () => (await scrolled(tab)) < before, true);
      // The browser may still be on its way there, and its thumb comes after that.
      await becomes("at the top", () => tab.page.evaluate(async () => {
        const desk = document.getElementById("desk");
        desk.scrollTop = 0;
        await new Promise((resolve) => setTimeout(resolve, 200));
        return desk.scrollTop;
      }), 0);
      await tab.drag([right - 6, desk.y + 30], [right - 6, desk.y + 130]);
      assert.equal(await holder(tab), "the text", "the scroll bar's thumb");
      await becomes("dragged", async () => (await scrolled(tab)) > 0, true);
    }
    if (look === "Classic") {
      await pressed("the desk's pattern", 4, middle);
      const corner = await box(tab, "#size-box");
      await pressed("the size box", corner.x + 6, corner.y + 6);
      await pressed("an arrow of the scroll bar", right - 6, desk.y + 6);
    }

    // A menu that is put away by a click beside it.
    await tab.page.locator("#menus button", { hasText: "Edit" }).first().click();
    await pressed("the desk while a menu is open", desk.x + 3, desk.y + desk.height - 30);
    assert.equal(await tab.page.locator("#menus .open").count(), 0);
    await tab.type("omega");
    await becomes("typed", async () => (await tab.text()).includes("omega"), true);
  }, { width: 1100, height: 700, bars: true });
}

pageTest("a pop-up of the ruler that is shut without a choice leaves what is typed to the text", async (tab) => {
  const popUp = tab.page.getByTitle(/^Fixed spacing stays/);
  await tab.type("Alpha ");
  const before = await tab.ruler();
  await popUp.click();
  await tab.press("Escape");
  await tab.type("flies");
  assert.equal(await tab.text(), "Alpha flies");
  assert.deepEqual(await tab.ruler(), before, "and chooses nothing in the pop-up");
  await popUp.click();
  await tab.press("Escape", "⌘a");
  assert.equal(await tab.selected(), "Alpha flies", "a command too");
  // Who came to it with the keys goes on there.
  await popUp.focus();
  await tab.type("fi");
  await becomes("chosen by its letters", async () => (await tab.ruler()).fixed, true);
}, { skip: WEBKIT });

pageTest("a number typed on the ruler counts when the desk is clicked", async (tab) => {
  await tab.page.getByLabel("Line spacing in points").fill("30");
  const desk = await box(tab, "#desk");
  await tab.page.mouse.click(desk.x + 3, desk.y + 100);
  assert.equal((await tab.ruler()).spacing, 30);
  assert.equal(await holder(tab), "the text");
});

pageTest("the panels that leave the keyboard to the text keep to it, and Escape closes them", async (tab) => {
  const { page } = tab;
  const open = () => page.evaluate(() => ["clipboard", "spelling", "merge", "find"].filter((id) => !document.getElementById(id).hidden));
  await tab.type("Alpha ");
  await tab.press("⌘e");
  await tab.menu("Edit", "Show Clipboard");
  await page.locator("#spelling form").click({ position: { x: 600, y: 60 } });
  await page.locator("#clipboard h2").click();
  await page.locator("#clipboard .clip").click({ position: { x: 200, y: 40 } });
  await tab.type("bravo");
  assert.equal(await tab.text(), "Alpha bravo");
  // Its corner sizes it still; Playwright's WebKit has no such corner there.
  const { x, y, width, height } = await box(tab, "#clipboard");
  await tab.drag([x + width - 5, y + height - 5], [x + width - 65, y + height - 5]);
  if (!WEBKIT) await becomes("made narrower", async () => Math.round(width - (await box(tab, "#clipboard")).width), 60);

  // An open menu closes first.
  await page.locator("#menus button", { hasText: "Edit" }).first().click();
  await tab.press("Escape");
  assert.deepEqual(await open(), ["clipboard", "spelling"]);
  await tab.press("Escape");
  assert.deepEqual(await open(), ["spelling"]);
  await tab.press("⌘a", "Escape");
  assert.deepEqual(await open(), []);
  await tab.press("Escape");
  await tab.type("x");
  assert.equal(await tab.text(), "x");
  // From the panel itself too.
  await tab.press("⌘e", "F6", "F6");
  await becomes("in the panel", () => page.evaluate(() => document.activeElement.textContent), "Check");
  await tab.press("Escape");
  assert.deepEqual([await open(), await holder(tab)], [[], "the text"]);
  // Find keeps the keyboard, also when something else is clicked on.
  await tab.press("⌘f");
  await tab.type("x");
  const desk = await box(tab, "#desk");
  await page.mouse.click(desk.x + 3, desk.y + 60);
  await tab.type("y");
  assert.equal(await page.getByLabel("Find text:").inputValue(), "xy");
}, { bars: true });

// spec/dialogs.md: the size, the page and the columns are selected; Tab goes from the columns to the rows.
pageTest("what is typed in a dialog that opens takes the place of what its first field has", async (tab) => {
  const cells = async () => (await tab.told("reading_json")).place;
  await tab.type("Alpha");
  await tab.menu("Size", "Other…");
  await tab.type("18");
  await tab.press("Enter");
  assert.equal((await tab.told("format_json")).size, 18);
  await tab.press("⇧⌘o");
  await tab.type("20");
  await tab.press("Enter");
  assert.equal((await tab.told("format_json")).size, 20, "by its key");
  await tab.press("⇧⌘b", "⇧⌘b", "⇧⌘g");
  await tab.type("2");
  await tab.press("Enter");
  assert.equal(await tab.asks(), null, "2, and not a page that there is not");
  await tab.press("⇧⌘t");
  await tab.type("2");
  await tab.press("Tab");
  await tab.type("4");
  await tab.press("Enter");
  assert.equal(await cells(), "Table, row 1, column 1");
  await tab.press("⌘s");
  await tab.type("Report");
  assert.equal((await tab.saved(() => tab.press("Enter"))).name, "Report.wn");
});

pageTest("Undo and Redo are the document's with the keyboard on the ruler, and a field's own in a field", async (tab) => {
  const command = process.platform === "darwin" ? "Meta" : "Control";
  const redo = process.platform === "darwin" ? "Meta+Shift+z" : "Control+y";
  const onRuler = async () => {
    await tab.press("F6");
    assert.ok(await tab.page.evaluate(() => !!document.activeElement.closest("#ruler")));
  };
  const isCentered = () => tab.page.getByRole("button", { name: "Centre", exact: true }).getAttribute("aria-pressed");
  await tab.type("Some words");
  await onRuler();
  await tab.press("Tab", "Tab", "Enter");
  assert.equal(await isCentered(), "true");
  await onRuler();
  await tab.page.keyboard.press(`${command}+z`);
  assert.deepEqual([await isCentered(), await tab.text()], ["false", "Some words"], "the last step");
  await onRuler();
  await tab.page.keyboard.press(redo);
  assert.equal(await isCentered(), "true");
  await tab.press("F10");
  await tab.page.keyboard.press(`${command}+z`);
  assert.deepEqual([await isCentered(), await tab.text()], ["false", "Some words"], "in the menus too");
  await tab.press("⌘f");
  await tab.type("word");
  for (let k = 0; k < 6; k++) await tab.page.keyboard.press(`${command}+z`);
  assert.equal(await tab.page.evaluate(() => document.activeElement.value), "", "what was typed in the field");
  assert.deepEqual([await isCentered(), await tab.text()], ["false", "Some words"], "and nothing of the document");
});

// A press that is prevented leaves nothing for the scroll bar in Firefox: the thumb could not be dragged there. The
// test above has a real one, if it runs in Firefox.
pageTest("in Firefox a press beside the text leaves the scroll bar to the mouse, and the keyboard to the text", async (tab) => {
  const pressed = (where) => tab.page.evaluate((where) => {
    const element = document.querySelector(where);
    return [[PointerEvent, "pointerdown"], [MouseEvent, "mousedown"]]
      .map(([Kind, name]) => !element.dispatchEvent(new Kind(name, { bubbles: true, cancelable: true, isPrimary: true })));
  }, where);
  assert.equal((await pressed("#desk"))[0], !FIREFOX);
  await tab.page.addInitScript(() => Object.defineProperty(navigator, "userAgent", { value: "Gecko/20100101 Firefox/159.0" }));
  await tab.reload();
  for (const where of ["#desk", ".menu .items"]) assert.deepEqual(await pressed(where), [false, true], where);
  // It has no press of the mouse on a dimmed button.
  await tab.page.evaluate(() => document.getElementById("ruler").append(Object.assign(document.createElement("button"), { disabled: true })));
  assert.equal((await pressed("#ruler button:disabled"))[0], true);
  assert.deepEqual(await pressed("#menus .menu > button"), [false, true]);
  assert.equal((await pressed("#ruler select"))[1], false, "a control gets its press");
});
