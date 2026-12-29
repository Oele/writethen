// RTF: opened, put in, dropped on the window and pasted (spec/import.md).

import assert from "node:assert/strict";
import { SAVE, becomes, drop, pageTest, png } from "./page.mjs";

const nameField = (tab) => tab.dialog.locator("input:not([type=radio])");
const type = (tab, name) => tab.dialog.locator("label").filter({ hasText: new RegExp(`^${name}( \\(|$)`) }).locator("input");
const looks = (tab) => tab.pieces((p) => [p.text, p.font, p.size, p.style]);

/** How wide and high its pictures are. */
const pictures = async (tab) => (await tab.pieces((p) => p.graphic?.frame)).filter(Boolean)
  .map(([top, left, bottom, right]) => [right - left, bottom - top]);

const image = `{\\pict\\pngblip\\picwgoal2400\\pichgoal1600 ${png(240, 160).toString("hex")}}`;
const letter = `{\\rtf1\\ansi\\ansicpg1252\\deff0{\\fonttbl{\\f0\\froman Times New Roman;}{\\f1\\fswiss Helvetica;}}
{\\stylesheet{\\s0 Normal;}{\\s1\\b\\fs36 heading 1;}}{\\*\\generator Somebody's;}
\\pard\\s1\\b\\fs36 Caf\\'e9\\par
\\pard\\plain\\f0\\fs24 Dear {\\f1\\i Ann}\\u8212? hello ${image}\\par}`;

/** What another program's copy gives the page when it is pasted. */
const paste = (tab, types) => tab.page.evaluate((types) => {
  const clipboardData = new DataTransfer();
  for (const [type, text] of types) clipboardData.setData(type, text);
  document.getElementById("keys").dispatchEvent(new ClipboardEvent("paste", { clipboardData, bubbles: true, cancelable: true }));
}, types);

pageTest("an RTF file opens as a new document, and is never written over", async (tab) => {
  await tab.choose("#file", "letter.rtf", letter);
  await becomes("the title", () => tab.title(), "letter – WriteThen");
  assert.deepEqual((await looks(tab)).slice(0, 3), [["Café", "Times New Roman", 18, 1], ["Dear ", "Times New Roman", 12, 0], ["Ann", "Helvetica", 12, 2]]);
  assert.deepEqual(await pictures(tab), [[120, 80]]);

  // Save asks for a name, and proposes a WriteNow document.
  await tab.press("⌘s");
  assert.deepEqual([await nameField(tab).inputValue(), await type(tab, "WriteThen").isChecked()], ["letter.wn", true]);
  const saved = await tab.saved(() => tab.answer("Save"));
  assert.equal(saved.content.toString("latin1", 0, 8), "WriteNow");
});

const states = { closed: SAVE("letter"), title: "• letter – WriteThen", revert: ["Revert to Saved", false] };
for (const [look, classic, { begun, closed, title, revert }] of [
  ["Modern", false, { ...states, begun: "letter – WriteThen" }],
  ["Classic", true, {
    begun: "letter (WN4) – WriteThen", closed: "Save changes to the WriteNow document “letter (WN4)” before closing?",
    title: "letter (WN4) – WriteThen", revert: ["Revert to Saved", true],
  }],
]) {
  pageTest(`what is made of a file has nothing to save before it is changed, but in WriteNow: ${look}`, async (tab) => {
    const begins = async () => {
      await tab.choose("#file", "letter.rtf", letter);
      await becomes("the title", () => tab.title(), begun);
    };
    const goes = async () => {
      await tab.menu("File", "New");
      await tab.asked(closed);
      await tab.answer("Don’t Save");
      await tab.shows("");
    };
    await begins();
    // All of it is in the file.
    if (classic) await goes();
    else {
      await tab.menu("File", "New");
      await tab.shows("");
      assert.equal(await tab.asks(), null);
    }
    await begins();
    const was = await tab.text();
    await tab.type("x");
    assert.equal(await tab.title(), title);
    // "Saved" is what it never was.
    await tab.page.locator("#menus .menu > button", { hasText: /^File$/ }).click();
    const item = tab.page.locator("#menus .open .items button", { hasText: "Revert to" });
    assert.deepEqual([await item.textContent(), await item.isEnabled()], revert);
    await tab.press("Escape");
    if (classic) {
      // B2 rtf: to the text of the file, not to an empty document.
      await tab.menu("File", "Revert to Saved");
      await tab.shows(was);
      await tab.press("⌘z");
      await tab.shows(`x${was}`);
    }
    await goes();
  }, { classic });
}

pageTest("what the page saves as RTF comes back", async (tab) => {
  await tab.type("Alpha ");
  await tab.press("⌘b");
  await tab.type("bravo");
  await tab.menu("Font", "Times");
  await tab.type(" charlie");
  const before = await looks(tab);
  await tab.menu("File", "Save As…");
  await nameField(tab).fill("copy");
  await type(tab, "RTF").check();
  const saved = await tab.saved(() => tab.answer("Save"));
  assert.equal(saved.name, "copy.rtf");
  await tab.choose("#file", saved.name, saved.content);
  await becomes("the title", () => tab.title(), "copy – WriteThen");
  assert.deepEqual(await looks(tab), before);
});

pageTest("Insert Document/Graphic… and Import Styles… with RTF", async (tab) => {
  await tab.type("Alpha ");
  await tab.choose("#insert-file", "letter.rtf", letter);
  await becomes("the first line", async () => (await tab.lines())[0], "Alpha Café");
  assert.equal(await tab.undoes(), "Undo Insert");
  assert.equal(await tab.title(), "• Untitled – WriteThen");
  await tab.press("⌘z");
  await tab.shows("Alpha ");

  const names = async () => (await tab.told("styles_json")).paragraph.map((s) => s.name);
  assert.ok(!(await names()).includes("Letter head"));
  await tab.choose("#styles-file", "styles.rtf", "{\\rtf1{\\stylesheet{Normal;}{\\s1\\b Letter head;}}x}");
  await becomes("the new style", async () => (await names()).includes("Letter head"), true);
});

pageTest("an RTF file as the data document of a merge", async (tab) => {
  await tab.fill("«DATA people»Dear «Name» of «City»");
  await tab.menu("File", "Merge…");
  await tab.answer("New Document");
  await tab.asked("Select the Data Document:");
  await tab.choose("#dialog input[type=file]", "people.rtf",
    "{\\rtf1\\ansi\\ansicpg1250 Name\\tab City\\par Ann\\tab \\'a3\\'f3d\\'9f\\par}");
  await tab.answer("Open");
  await tab.asked(SAVE("Untitled"));
  await tab.answer("Don’t Save");
  await tab.shows("Dear Ann of Łódź");
});

pageTest("files dropped on the window", async (tab) => {
  assert.deepEqual(await drop(tab, "letter.rtf", "application/rtf", letter), [true, true]);
  await becomes("the title", () => tab.title(), "letter – WriteThen");
  // A picture goes in the text.
  await tab.press("⌘a", "Backspace");
  await drop(tab, "photo.png", "image/png", png(240, 160));
  await becomes("the picture", () => pictures(tab), [[240, 160]]);
  assert.equal(await tab.title(), "• letter – WriteThen");
});

pageTest("another program's text is pasted with its formats", async (tab) => {
  const rtf = "{\\rtf1\\ansi{\\fonttbl{\\f0 Helvetica;}}\\f0\\fs28 plain {\\b bold}\\par}";
  await tab.type("Alpha ");
  await paste(tab, [["text/plain", "plain bold"], ["text/rtf", rtf]]);
  await becomes("the text", () => looks(tab), [["Alpha ", "Geneva", 12, 0], ["plain ", "Helvetica", 14, 0], ["bold", "Helvetica", 14, 1]]);
  assert.equal(await tab.undoes(), "Undo Paste");
  // Copied with the end of its line, it starts a new paragraph after it.
  await tab.press("⌘a", "Backspace");
  await paste(tab, [["text/plain", "plain bold\r\n"], ["text/rtf", rtf]]);
  await tab.type("next");
  await tab.shows("plain bold\nnext");
  // What is no RTF is pasted as text.
  await tab.press("⌘a", "Backspace");
  await paste(tab, [["text/plain", "words"], ["text/rtf", "no RTF"]]);
  await tab.shows("words");
});

pageTest("what is pasted is what is on the clipboard now, also if that has no text", async (tab) => {
  await tab.choose("#insert-file", "red.png", png(30, 20));
  await becomes("the picture", () => pictures(tab), [[30, 20]]);
  await tab.press("⌘a", "⌘c", "Backspace");
  // Another program's picture comes without a text, as the one that was copied here.
  await paste(tab, [["text/rtf", `{\\rtf1 ${image}}`]]);
  await becomes("the other program's picture", () => pictures(tab), [[120, 80]]);
  // A file, or nothing after a password was taken away again.
  await tab.press("⌘a", "Backspace");
  await paste(tab, []);
  await paste(tab, [["text/uri-list", "file:///photo.jpg"]]);
  await tab.type("next");
  await tab.shows("next");
  assert.deepEqual(await pictures(tab), []);
});
