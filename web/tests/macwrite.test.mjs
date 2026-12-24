// MacWrite documents: opened, put in, their styles taken over, merged, dropped and saved (spec/macwrite.md).

import assert from "node:assert/strict";
import { macwrite, ruler, text } from "./macwrite.mjs";
import { becomes, drop, pageTest } from "./page.mjs";

const SAVE = (name) => `Save changes to the WriteNow document “${name}” before closing?`;
const nameField = (tab) => tab.dialog.locator("input:not([type=radio])");
const type = (tab, name) => tab.dialog.locator("label").filter({ hasText: new RegExp(`^${name}$`) }).locator("input");
const looks = (tab) => tab.pieces((p) => [p.text, p.font, p.size, p.style]);

const letter = macwrite(
  [ruler(), text(["Dear "], ["Ann", 14, 1, 20], [",\r"]), text(["caf\x8e"])],
  [ruler(), text(["Page"])], 240,
);

pageTest("a MacWrite document opens as a new one, and is never written over", async (tab) => {
  await tab.choose("#file", "letter", letter);
  await becomes("the title", () => tab.title(), "• letter (WN4) – WriteThen");
  assert.deepEqual(await looks(tab), [["Dear ", "Geneva", 12, 0], ["Ann", "Times", 14, 1], [",", "Geneva", 12, 0], ["café", "Geneva", 12, 0]]);

  await tab.menu("File", "New");
  await tab.asked(SAVE("letter (WN4)"));
  await tab.answer("Cancel");
  // Save asks for a name, and proposes a WriteNow document.
  await tab.press("⌘s");
  assert.deepEqual([await nameField(tab).inputValue(), await type(tab, "WriteNow").isChecked()], ["letter (WN4).wn", true]);
  const saved = await tab.saved(() => tab.answer("Save"));
  assert.equal(saved.content.toString("latin1", 0, 8), "WriteNow");
});

pageTest("Insert Document/Graphic… and Import Styles… with a MacWrite document", async (tab) => {
  await tab.type("Alpha ");
  await tab.choose("#insert-file", "letter", letter);
  await becomes("the first line", async () => (await tab.lines())[0], "Alpha Dear Ann,");
  assert.equal(await tab.undoes(), "Undo Insert");
  assert.equal(await tab.title(), "• Untitled – WriteThen");
  await tab.press("⌘z");
  await tab.shows("Alpha ");
  await tab.press("⌘a");
  await tab.choose("#insert-file", "letter", letter);
  await tab.shows("Dear Ann,\ncafé");
  await tab.press("⌘z");
  // The text keeps its looks, also those it starts with.
  await tab.choose("#insert-file", "times", macwrite([ruler(), text(["Times", 18, 0, 20])]));
  await becomes("its looks", () => looks(tab), [["Times", "Times", 18, 0]]);
  await tab.press("⌘z");

  // It has no styles: Body Style is what its text starts with.
  await tab.choose("#styles-file", "times", macwrite([ruler(), text(["Times", 18, 0, 20])]));
  await becomes("the text", () => looks(tab), [["Alpha ", "Times", 18, 0]]);
});

pageTest("a MacWrite document as the data document of a merge", async (tab) => {
  await tab.fill("«DATA people»Dear «Name» of «City»");
  await tab.menu("File", "Merge…");
  await tab.answer("New Document");
  await tab.asked("Select the Data Document:");
  await tab.choose("#dialog input[type=file]", "people", macwrite([ruler(), text(["Name\tCity\r"]), text(["Ann\tParis\r"]), text([""])]));
  await tab.answer("Open");
  await tab.asked(SAVE("Untitled"));
  await tab.answer("Don’t Save");
  await tab.shows("Dear Ann of Paris");
});

pageTest("a MacWrite document dropped on the window", async (tab) => {
  assert.deepEqual(await drop(tab, "letter.mw", "", letter), [true, true]);
  await becomes("the title", () => tab.title(), "• letter (WN4) – WriteThen");
  await tab.shows("Dear Ann,\ncafé");
});

/** File ▸ Save As… with the type MacWrite. */
async function saveMacWrite(tab, name) {
  await tab.menu("File", "Save As…");
  await nameField(tab).fill(name);
  await type(tab, "MacWrite").check();
}

pageTest("a document saved as MacWrite opens as a new one", async (tab) => {
  await tab.type("Dear ");
  await tab.press("⌘b");
  await tab.type("Ann");
  await tab.press("⌘b");
  await tab.menu("Font", "Times");
  await tab.type(", café");
  await saveMacWrite(tab, "letter");
  const copy = await tab.saved(() => tab.answer("Save"));
  assert.equal(copy.name, "letter.mw");
  assert.deepEqual([copy.content.readUInt16BE(0), copy.content.includes("Dear Ann, caf\x8e", 0, "latin1")], [6, true]);
  // That was a copy: the document has not been saved.
  assert.equal(await tab.title(), "• Untitled – WriteThen");
  await tab.menu("File", "New");
  await tab.asked(SAVE("Untitled"));
  await tab.answer("Don’t Save");
  await tab.shows("");

  await tab.choose("#file", "letter.mw", copy.content);
  await becomes("the title", () => tab.title(), "• letter (WN4) – WriteThen");
  assert.deepEqual(await looks(tab), [["Dear ", "Geneva", 12, 0], ["Ann", "Geneva", 12, 1], [", café", "Times", 12, 0]]);
});

pageTest("a document too long for MacWrite", async (tab) => {
  await tab.fill("x\n".repeat(4100));
  await saveMacWrite(tab, "long");
  await tab.answer("Save");
  await tab.asked("This document is too long for MacWrite, which has room for 4,095 paragraphs, pictures and changes of the ruler.");
  await tab.answer("OK");
});

pageTest("what a MacWrite copy lacks is said once it is saved", async (tab) => {
  await tab.fill("a → b 👨‍👩‍👧, café");
  await saveMacWrite(tab, "signs");
  const copy = await tab.saved(() => tab.answer("Save"));
  assert.ok(copy.content.includes("a ? b ?, caf\x8e", 0, "latin1"));
  await tab.asked("2 characters that MacWrite does not have became question marks in the copy. The document itself has not changed.");
  await tab.answer("OK");
  await tab.shows("a → b 👨‍👩‍👧, café");
});

pageTest("a file cut off in the middle", async (tab) => {
  await tab.choose("#file", "cut", letter.subarray(0, 310));
  await tab.asked("“cut” is not a WriteNow document or a text file.");
  await tab.answer("OK");
});
