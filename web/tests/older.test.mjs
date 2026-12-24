// Documents of WriteNow 2.2 and older (spec/file-format-2.md).

import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { becomes, pageTest } from "./page.mjs";

const SAVE = (name) => `Save changes to the WriteNow document “${name}” before closing?`;
const nameField = (tab) => tab.dialog.locator("input:not([type=radio])");
const type = (tab, name) => tab.dialog.locator("label").filter({ hasText: new RegExp(`^${name}$`) }).locator("input");

/** File ▸ Save As… with the type WriteNow 2.2. */
async function saveOlder(tab, name) {
  await tab.menu("File", "Save As…");
  await nameField(tab).fill(name);
  await type(tab, "WriteNow 2.2").check();
  return tab.saved(() => tab.answer("Save"));
}

pageTest("a document saved as WriteNow 2.2 opens as a new one", async (tab) => {
  await tab.type("Alpha ");
  await tab.press("⌘b");
  await tab.type("bravo");
  await tab.menu("Font", "Times");
  await tab.type(" charlie");
  const older = await saveOlder(tab, "letter");
  assert.equal(older.name, "letter.wn");
  assert.deepEqual([...older.content.subarray(0, 8)], [0, 0, 0, 0, 0, 0, 0, 0], "no signature");
  // That was a copy.
  assert.equal(await tab.title(), "• Untitled – WriteThen");
  await tab.menu("File", "New");
  await tab.asked(SAVE("Untitled"));
  await tab.answer("Don’t Save");
  await tab.shows("");

  await tab.choose("#file", "letter.wn", older.content);
  await becomes("the title", () => tab.title(), "• letter (WN4) – WriteThen");
  await tab.shows("Alpha bravo charlie");
  assert.deepEqual(await tab.pieces((p) => [p.font, p.style]), [["Geneva", 0], ["Geneva", 1], ["Times", 1]]);
  // Nobody has saved the new document, and Save asks where to.
  await tab.menu("File", "New");
  await tab.asked(SAVE("letter (WN4)"));
  await tab.answer("Cancel");
  await tab.press("⌘s");
  assert.deepEqual([await nameField(tab).inputValue(), await type(tab, "WriteNow").isChecked()], ["letter (WN4).wn", true]);
  const saved = await tab.saved(() => tab.answer("Save"));
  assert.equal(saved.content.toString("latin1", 0, 8), "WriteNow");
  await becomes("the title once saved", () => tab.title(), "letter (WN4).wn – WriteThen");
});

pageTest("a paragraph too large for WriteNow 2.2", async (tab) => {
  await tab.fill("Eight.. ".repeat(9000));
  await tab.menu("File", "Save As…");
  await type(tab, "WriteNow 2.2").check();
  await tab.answer("Save");
  await tab.asked("This operation cannot be completed because a picture or paragraph is too large.");
  await tab.answer("OK");
});

pageTest("WriteNow shows question marks for what Mac OS Roman lacks", async (tab) => {
  await tab.fill("café →");
  const { content } = await saveOlder(tab, "signs");
  await tab.asked("WriteNow shows question marks for 1 character that it does not have. WriteThen still shows it in the copy.");
  await tab.answer("OK");
  await tab.press("⌘a");
  await tab.type("x");
  await tab.choose("#file", "signs.wn", content);
  await tab.asked(SAVE("Untitled"));
  await tab.answer("Don’t Save");
  await tab.shows("café →");
});

pageTest("an older document as the data document of a merge", async (tab) => {
  await tab.fill("Name\tCity\nAnn\tParis\nBob\tRome");
  const people = await saveOlder(tab, "people");
  await tab.press("⌘a");
  await tab.fill("«DATA people»Dear «Name» of «City»");
  await tab.menu("File", "Merge…");
  await tab.answer("New Document");
  await tab.asked("Select the Data Document:");
  await tab.choose("#dialog input[type=file]", "people.wn", people.content);
  await tab.answer("Open");
  await tab.asked(SAVE("Untitled"));
  await tab.answer("Don’t Save");
  await tab.shows("Dear Ann of Paris\nDear Bob of Rome");
});

// A manual that WriteNow 2 wrote (O2), if the lab has it.
const manual = `${process.env.WRITETHEN_LAB}/samples/old/Set_Paths_Docs`;
pageTest("a document that WriteNow 2 wrote", async (tab) => {
  await tab.choose("#file", "Set Paths", await readFile(manual));
  await becomes("the title", () => tab.title(), "• Set Paths (WN4) – WriteThen");
  assert.ok((await tab.text()).includes("Hello, and welcome to Set Paths version 1.3"));
}, { skip: !existsSync(manual) });
