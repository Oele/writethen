import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

const system = (tab) => tab.page.evaluate(() => navigator.clipboard.readText());
const write = (tab, text) => tab.page.evaluate((text) => navigator.clipboard.writeText(text), text);
/** The text with its style: 1 for bold. */
const look = (tab) => tab.pieces((p) => `${p.text}/${p.style}`);
const pasted = (tab, wanted) => becomes("the text", () => look(tab), wanted);

pageTest("copying and pasting with the keys", async (tab) => {
  await write(tab, "before");
  await tab.type("Alpha bravo");
  await tab.press("⌘a", "⌘b", "⌘c");
  await becomes("the system's clipboard", () => system(tab), "Alpha bravo");
  await write(tab, "kept");
  await tab.press("ArrowRight", "⌘c");
  assert.equal(await system(tab), "kept", "with nothing selected Copy does nothing");
  await tab.press("⌘a", "⌘c", "ArrowRight", "Enter", "⌘v");
  await pasted(tab, ["Alpha bravo/1", "Alpha bravo/1"]);
  await tab.menu("File", "New");
  await tab.answer("Don’t Save");
  await tab.shows("");
  await tab.press("⌘v");
  await pasted(tab, ["Alpha bravo/1"]);
});

pageTest("text from another program", async (tab) => {
  await tab.type("Alpha");
  await tab.press("⌘a", "⌘b");
  await write(tab, "from elsewhere\r\nsecond");
  await tab.press("⌘v");
  // It takes the format of the text it replaces.
  await pasted(tab, ["from elsewhere/1", "second/1"]);
});

pageTest("Cut, Copy and Paste from the menu, also to another tab", async (tab, open) => {
  await tab.type("a");
  await tab.press("Enter");
  await tab.type("b");
  await tab.press("⌘a", "⌘b");
  await tab.menu("Edit", "Copy");
  await becomes("the system's clipboard", () => system(tab), "a\nb");
  const other = await open();
  await other.menu("Edit", "Paste");
  await pasted(other, ["a/1", "b/1"]);
  await other.press("⌘a", "⌘v");
  await pasted(other, ["a/1", "b/1"]);
  await tab.page.bringToFront();
  await tab.press("⌘a");
  await tab.menu("Edit", "Cut");
  await tab.shows("");
  await other.page.bringToFront();
  await other.press("⌘a");
  await other.type("-");
  await other.menu("Edit", "Paste");
  await becomes("the text cut elsewhere", () => other.text(), "-a\nb");
});
