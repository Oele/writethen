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
