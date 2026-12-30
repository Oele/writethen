import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

/** The Find/Replace panel. */
const panel = (tab) => {
  const at = tab.page.locator("#find");
  return {
    at,
    find: at.locator("label", { hasText: "Find text:" }).locator("input"),
    replace: at.locator("label", { hasText: "Replace with:" }).locator("input"),
    box: (label) => at.locator(".boxes label", { hasText: label }).locator("input"),
    press: (label) => at.locator(".buttons button").filter({ hasText: new RegExp(`^${label}$`) }).click(),
  };
};
/** The selected text, and whether it stands at the start of the line. */
const found = async (tab) => {
  const { lines, highlight } = await tab.view();
  return [await tab.selected(), highlight[0]?.x === lines[0].pieces[0].x];
};

// With the keyboard of an iPad "ine" became "One" at Return, and was not found.
pageTest("what is looked for is what was typed", async (tab) => {
  await tab.press("⌘f");
  const { find, replace } = panel(tab);
  for (const field of [find, replace]) {
    const said = await field.evaluate((field) => ["autocorrect", "autocapitalize", "autocomplete", "spellcheck"].map((name) => field.getAttribute(name)));
    assert.deepEqual(said, ["off", "off", "off", "false"]);
  }
});

// The text and what is found in it are those of experiment S1 (spec/find.md).
const TEXT = "catalog Cat cat CAT cat.";
pageTest("Find goes from match to match", async (tab) => {
  await tab.type(TEXT);
  await tab.press("⌘ArrowUp", "⌘f"); // From the first line that goes to the start.
  const { find, box, press, at } = panel(tab);
  await tab.type("cat"); // The field has the keyboard.
  await tab.press("⌘f");
  await becomes("the first, by Find Next", () => found(tab), ["cat", true]);
  await find.press("Enter");
  await becomes("the second, by Return in the field", () => found(tab), ["Cat", false]);
  await box("Match Case").check();
  await press("Find");
  await becomes("the third, with its case", () => tab.selected(), "cat");
  await at.locator(".close").click();
  await tab.press("⌘g");
  await becomes("the last, with Find Again", () => tab.selected(), "cat");
  await tab.press("⌘g");
  await tab.asked("Text not found.");
  await tab.answer("OK");
  await tab.press("⌘f");
  assert.deepEqual([await find.inputValue(), await box("Match Case").isChecked()], ["cat", true], "the panel keeps its settings");
  await box("Match Case").uncheck();
  await box("Wrap Around").check();
  await press("Find");
  await becomes("the first again", () => found(tab), ["cat", true]);
}, { classic: true });

pageTest("in Modern Find goes round the whole document by itself, and ⌘H begins at the words to replace with", async (tab) => {
  await tab.type("cat");
  await tab.press("⇧⌘n");
  await tab.type("a cat in the note");
  const { at, find, replace, box, press } = panel(tab);
  await tab.press("⌘h");
  await tab.type("dog"); // The field has the keyboard.
  assert.equal(await box("Wrap Around").isVisible(), false);
  await find.fill("cat");
  const place = async () => [(await tab.view()).view, await tab.selected()];
  for (const view of ["document", "footnotes", "document"]) {
    await press("Find");
    await becomes(`found, ${view}`, place, [view, "cat"]);
  }
  await find.focus();
  await tab.press("⌘h");
  await tab.type("cow");
  assert.deepEqual([await find.inputValue(), await replace.inputValue()], ["cat", "cow"], "from the panel too");
  await press("Replace All");
  await tab.asked("2 occurrences were replaced.");
  await tab.answer("OK");
  await at.locator(".close").click();
  await tab.look("Classic");
  await tab.press("⌘h");
  assert.equal(await at.isVisible(), false, "Superscript in Classic");
  await tab.press("⌘f");
  assert.equal(await box("Wrap Around").isVisible(), true);
});

pageTest("Returns and tabs, as ^R and ^T", async (tab) => {
  await tab.type("one");
  await tab.press("Tab");
  await tab.type("two");
  await tab.press("Enter");
  await tab.type("three");
  await tab.press("⌘a", "⌘c", "⌘f");
  const { find, replace, press } = panel(tab);
  await find.focus();
  await tab.press("⌘a", "⌘v");
  await becomes("what was copied, in the field", () => find.inputValue(), "one^Ttwo^Rthree");
  await find.fill("^R");
  await replace.fill("^T");
  await press("Replace All");
  await tab.asked("1 occurrences were replaced.");
  await tab.answer("OK");
  await tab.shows("one\ttwo\tthree");
}, { classic: true });

pageTest("Replace, and Replace All", async (tab) => {
  await tab.type(TEXT);
  await tab.press("⌘Home", "⌘f");
  const { find, replace, box, press } = panel(tab);
  await find.fill("cat");
  await replace.fill("dog");
  await press("Find");
  await press("Replace");
  await tab.shows("dogalog Cat cat CAT cat.");
  assert.equal(await tab.selected(), "dog");
  await box("Whole Word").check();
  await press("Replace All");
  await tab.asked("4 occurrences were replaced.");
  await tab.answer("OK");
  await tab.shows("dogalog dog dog dog dog.");
  assert.equal(await tab.undoes(), "Undo Replace");
});

pageTest("Replace All in a long text, all of it one step for Undo", async (tab) => {
  const text = Array.from({ length: 60 }, (_, n) => `${n} alpha bravo charlie delta echo cat foxtrot golf`).join("\n");
  await tab.fill(text);
  await tab.press("⌘f");
  await panel(tab).find.fill("cat");
  await panel(tab).replace.fill("dog");
  await panel(tab).press("Replace All");
  await tab.asked("60 occurrences were replaced.");
  await tab.answer("OK");
  await tab.shows(text.replaceAll("cat", "dog"));
  await tab.menu("Edit", "Undo Replace");
  await tab.shows(text);
});

// The words are those of experiment E4 (spec/editing.md).
pageTest("Change Case…", async (tab) => {
  await tab.type("alpha BRAVO charlie-delta o'neil 3d mcdonald");
  await tab.press("⇧⌘w");
  assert.equal(await tab.asks(), null, "it needs a selection");
  const change = async (press, wanted) => {
    await tab.press("⌘a", "⇧⌘w");
    await tab.asked("Change case of selected text to:");
    await press();
    await tab.shows(wanted);
  };
  await change(() => tab.answer("Capitalize Words"), "Alpha BRAVO Charlie-Delta O’neil 3d Mcdonald");
  await change(() => tab.press("Enter"), "ALPHA BRAVO CHARLIE-DELTA O’NEIL 3D MCDONALD");
  await change(() => tab.answer("Lowercase"), "alpha bravo charlie-delta o’neil 3d mcdonald");
  assert.equal(await tab.undoes(), "Undo Change Case");
});
