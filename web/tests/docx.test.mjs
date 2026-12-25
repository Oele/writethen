// Documents of Word: opened, put in, dropped on the window and saved (docs/docx.md).

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { becomes, drop, pageTest, png } from "./page.mjs";

/** With a heading, tracked changes, two comments, a table, a footer, a PNG picture and one that nobody can show. */
const letter = await readFile(new URL("../../core/tests/files/edited.docx", import.meta.url));
const TOLD = "WriteThen left out 2 comments, the text that was marked as deleted and 1 picture that it cannot show.";
const TEXT = "The garden\nDear Ann, the new seeds are in.\nBeans\t12\nPeas\t30\n[Picture: The plan]";

const text = (tab) => tab.page.evaluate(() => writethen.session.text("export", 0));
const nameField = (tab) => tab.dialog.locator("input:not([type=radio])");
const type = (tab, name) => tab.dialog.getByRole("radio", { name, exact: true });
/** How wide and high its pictures are. */
const pictures = async (tab) => (await tab.pieces((p) => p.graphic?.frame)).filter(Boolean)
  .map(([top, left, bottom, right]) => [right - left, bottom - top]);

pageTest("a document of Word opens as a new one, and says what is left out", async (tab) => {
  await tab.choose("#file", "letter.docx", letter);
  await tab.asked(TOLD);
  await tab.answer("OK");
  assert.equal(await tab.title(), "letter – WriteThen");
  assert.equal(await text(tab), TEXT);
  const looks = await tab.pieces((p) => [p.text, p.font, p.size, p.style]);
  assert.deepEqual(looks.filter(([text]) => /garden|seeds/.test(text)), [["The garden", "Times New Roman", 18, 1], ["seeds", "Times New Roman", 12, 1]]);
  assert.deepEqual(await pictures(tab), [[80, 40]]);
  // Save asks for a name, and proposes a WriteThen document.
  await tab.press("⌘s");
  assert.equal(await nameField(tab).inputValue(), "letter.wn");
  await tab.answer("Cancel");
});

pageTest("what the page saves for Word comes back", async (tab) => {
  await tab.type("Alpha ");
  await tab.press("⌘b");
  await tab.type("bravo");
  await tab.choose("#insert-file", "red.png", png(40, 20));
  await becomes("the picture", () => pictures(tab), [[40, 20]]);
  const before = [await text(tab), await tab.pieces((p) => [p.text, p.font, p.size, p.style]), await pictures(tab)];
  await tab.menu("File", "Save As…");
  await nameField(tab).fill("copy");
  await type(tab, "Word (.docx)").check();
  const saved = await tab.saved(() => tab.answer("Save"));
  assert.equal(saved.name, "copy.docx");
  assert.ok(saved.content.includes("word/media/image1.png"), "the picture as Word shows it");
  // It has everything: there is nothing to tell of it, and nothing to save when the document goes.
  await becomes("the title", () => tab.title(), "Untitled – WriteThen");
  assert.equal(await tab.dialog.isVisible(), false);
  await tab.choose("#file", saved.name, saved.content);
  await becomes("the title", () => tab.title(), "copy – WriteThen");
  assert.deepEqual([await text(tab), await tab.pieces((p) => [p.text, p.font, p.size, p.style]), await pictures(tab)], before);
  assert.equal(await tab.dialog.isVisible(), false);
});

pageTest("a copy for Word is no file of the document's own", async (tab) => {
  const copy = async () => {
    await tab.menu("File", "Save As…");
    await type(tab, "Word (.docx)").check();
    await tab.saved(() => tab.answer("Save"));
  };
  await tab.type("Alpha");
  await copy();
  await becomes("nothing to save", () => tab.title(), "Untitled – WriteThen");
  await tab.type(" bravo");
  assert.equal(await tab.title(), "• Untitled – WriteThen", "but what is typed after it");
  await tab.press("⌘s");
  await tab.saved(() => tab.answer("Save"));
  await becomes("the title", () => tab.title(), "Untitled.wn – WriteThen");
  await tab.type(" charlie");
  await copy();
  assert.equal(await tab.title(), "• Untitled.wn – WriteThen", "its own file does not have that yet");
  await tab.look("Classic");
  await tab.menu("File", "New");
  await tab.asked("Save changes to the WriteNow document “Untitled.wn” before closing?");
  await tab.answer("Don’t Save");
  await tab.type("Alpha");
  await copy();
  await tab.menu("File", "New");
  await tab.asked("Save changes to the WriteNow document “Untitled” before closing?");
  await tab.answer("Cancel");
});

/** In a program (web/page/host.js) an empty window takes the next file. */
pageTest("a letter that was saved for Word keeps its window", async (tab) => {
  const { page } = tab;
  const asked = [];
  await page.addInitScript(() => (window.writethenHost = { region: "US", kept: {} }));
  await page.route("**/host/**", (route) => {
    const what = JSON.parse(decodeURIComponent(route.request().url().split("/host/")[1]));
    asked.push(what.ask);
    if (what.ask === "save-as") return route.fulfill({ json: { file: 1, name: "letter.docx", type: what.types.findIndex(({ label }) => label === "Word (.docx)") } });
    if (what.ask === "open") return route.fulfill({ json: { file: 2, name: "other.docx" } });
    return what.ask === "fonts" ? route.fulfill({ json: [] }) : route.fulfill({ status: 204 });
  });
  await page.reload();
  await tab.ready();
  await tab.type("Alpha");
  await becomes("something to save", () => page.title(), "• Untitled – WriteThen");
  await tab.menu("File", "Save As…");
  await becomes("nothing to save", () => page.title(), "Untitled – WriteThen");
  await tab.menu("File", "Open…");
  await becomes("a window for the other", () => asked.includes("show"), true);
  assert.equal(await text(tab), "Alpha");
}, { worker: "block" });

pageTest("Insert Document/Graphic… and Import Styles… with a document of Word", async (tab) => {
  await tab.type("Alpha");
  await tab.choose("#insert-file", "letter.docx", letter);
  await tab.asked(TOLD);
  await tab.answer("OK");
  assert.equal(await text(tab), `Alpha${TEXT}`);
  await tab.menu("File", "New");
  await tab.answer("Don’t Save");
  await tab.choose("#styles-file", "letter.docx", letter);
  const names = async () => (await tab.told("styles_json")).paragraph.map((s) => s.name);
  await becomes("its styles are there", async () => (await names()).includes("Heading 1"), true);
});

pageTest("a document of Word dropped on the window, and one that cannot be read", async (tab) => {
  await drop(tab, "letter.docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document", letter);
  await tab.asked(TOLD);
  await tab.answer("OK");
  await becomes("the title", () => tab.title(), "letter – WriteThen");
  const more = () => tab.page.evaluate(() => document.querySelector("#dialog .more")?.textContent ?? null);
  const old = (name) => Buffer.concat([Buffer.from("d0cf11e0a1b11ae1", "hex"), Buffer.alloc(504), Buffer.from(name, "utf16le"), Buffer.alloc(128)]);
  for (const [name, content, said, advice] of [
    ["minutes.doc", old("WordDocument"), "“minutes.doc” is a document of an old Word (.doc).", /\(\.docx\)/],
    ["secret.docx", old("EncryptedPackage"), "“secret.docx” has a password, and WriteThen cannot open it.", /password/],
    ["half.docx", letter.subarray(0, 700), "“half.docx” is a document of Word that cannot be read. It may be damaged.", /backup/],
  ]) {
    await tab.choose("#file", name, content);
    await tab.asked(said);
    assert.match(await more(), advice);
    await tab.answer("OK");
  }
  assert.equal(await text(tab), TEXT);
  // Of one that broke off later there is something to show.
  await tab.choose("#file", "more.docx", letter.subarray(0, 1500));
  await becomes("the title", () => tab.title(), "more – WriteThen");
  assert.match(await tab.dialog.textContent(), /The file is damaged\. What could be read of it is here\./);
  await tab.answer("OK");
  assert.match(await text(tab), /^The garden\nDear Ann, the new seeds are in\.\n/);
});
