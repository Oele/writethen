// Documents of Word: opened, put in, dropped on the window and saved (docs/docx.md).

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { asProgram } from "./menus.mjs";
import { SAVE, becomes, crash, drop, pageTest, png } from "./page.mjs";
import { held } from "./site.mjs";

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

/** What the dialog says below its message. */
const more = (tab) => tab.page.evaluate(() => document.querySelector("#dialog .more")?.textContent ?? null);
/** Opens that letter. */
async function open(tab) {
  await tab.choose("#file", "letter.docx", letter);
  await tab.asked(TOLD);
  await tab.answer("OK");
}
const LOST = "This would be lost or changed: 2 comments, the tracked changes and 1 picture that it cannot show. Save a copy to keep the file as it is.";
/** The question before something is lost. */
async function asksOfLoss(tab) {
  await tab.asked("WriteThen cannot save everything that is in “letter.docx”.");
  assert.equal(await more(tab), LOST);
}

pageTest("a document of Word opens, says what is left out, and is saved in its place", async (tab) => {
  await open(tab);
  assert.equal(await tab.title(), "letter.docx – WriteThen");
  assert.equal(await text(tab), TEXT);
  const looks = await tab.pieces((p) => [p.text, p.font, p.size, p.style]);
  assert.deepEqual(looks.filter(([text]) => /garden|seeds/.test(text)), [["The garden", "Times New Roman", 18, 1], ["seeds", "Times New Roman", 12, 1]]);
  assert.deepEqual(await pictures(tab), [[80, 40]]);
  await tab.type("X");
  await tab.press("⌘s");
  await asksOfLoss(tab);
  await tab.press("Escape");
  await becomes("the dialog", () => tab.asks(), null);
  assert.equal(await tab.title(), "• letter.docx – WriteThen", "nothing is saved");
  await tab.press("⌘s");
  await asksOfLoss(tab);
  const saved = await tab.saved(() => tab.answer("Save Anyway"));
  assert.equal(saved.name, "letter.docx");
  await becomes("the title", () => tab.title(), "letter.docx – WriteThen");
  // Once is enough, and what was written has nothing more to lose.
  await tab.type("Y");
  const again = await tab.saved(() => tab.press("⌘s"));
  assert.equal(await tab.dialog.isVisible(), false);
  await tab.menu("File", "New");
  await tab.choose("#file", again.name, again.content);
  await becomes("the text", () => text(tab), `XY${TEXT}`);
  await tab.type("Z");
  assert.equal((await tab.saved(() => tab.press("⌘s"))).name, "letter.docx");
  assert.equal(await tab.dialog.isVisible(), false);
});

pageTest("a copy of a document of Word leaves its file as it is", async (tab) => {
  await open(tab);
  await tab.type("X");
  await tab.press("⌘s");
  await asksOfLoss(tab);
  await tab.press("Enter");
  assert.equal(await nameField(tab).inputValue(), "letter copy.docx");
  assert.equal(await type(tab, "Word (.docx)").isChecked(), true);
  // Whoever gives it up there has agreed to nothing.
  await tab.answer("Cancel");
  await tab.press("⌘s");
  await asksOfLoss(tab);
  await tab.answer("Save a Copy");
  const saved = await tab.saved(() => tab.answer("Save"));
  assert.equal(saved.name, "letter copy.docx");
  await becomes("the title", () => tab.title(), "letter copy.docx – WriteThen");
  await tab.type("Y");
  assert.equal((await tab.saved(() => tab.press("⌘s"))).name, "letter copy.docx");
  assert.equal(await tab.dialog.isVisible(), false);
  // Another type has a name of its own, and Save As… proposes Word again.
  await tab.menu("File", "Save As…");
  assert.equal(await nameField(tab).inputValue(), "letter copy.docx");
  await type(tab, "WriteThen (.wn, opens in WriteNow 4 too)").check();
  assert.equal((await tab.saved(() => tab.answer("Save"))).name, "letter copy.wn");
  await becomes("the title", () => tab.title(), "letter copy.wn – WriteThen");
});

pageTest("a template of Word is a new document", async (tab) => {
  for (const kind of ["dotx", "docm"]) {
    await tab.choose("#file", `letter.${kind}`, letter);
    await tab.asked(TOLD);
    await tab.answer("OK");
    assert.equal(await tab.title(), "letter – WriteThen");
    await tab.press("⌘s");
    assert.equal(await nameField(tab).inputValue(), "letter.wn");
    await tab.answer("Cancel");
  }
});

pageTest("a document of Word is a new one in Classic", async (tab) => {
  await open(tab);
  assert.equal(await tab.title(), "letter (WN4) – WriteThen");
  await tab.press("⌘s");
  assert.equal(await nameField(tab).inputValue(), "letter (WN4).wn");
  await tab.answer("Cancel");
  await tab.look("Modern");
  await tab.press("⌘s");
  assert.equal(await nameField(tab).inputValue(), "letter (WN4).wn", "it stays what it was when it was opened");
}, { classic: true });

pageTest("a document of Word stays that in the other look", async (tab) => {
  await open(tab);
  await tab.look("Classic");
  await tab.type("X");
  await tab.press("⌘s");
  await asksOfLoss(tab);
  await tab.answer("Save a Copy");
  assert.equal(await nameField(tab).inputValue(), "letter copy.docx");
  await tab.saved(() => tab.answer("Save"));
  await becomes("the title", () => tab.title(), "letter copy.docx – WriteThen");
  await tab.type("Y");
  assert.equal((await tab.saved(() => tab.press("⌘s"))).name, "letter copy.docx");
  // What is asked for there is a copy, as in WriteNow.
  await tab.menu("File", "Save As…");
  assert.equal(await nameField(tab).inputValue(), "letter copy.wn");
  await nameField(tab).fill("other");
  await type(tab, "Word (.docx)").check();
  assert.equal((await tab.saved(() => tab.answer("Save"))).name, "other.docx");
  assert.equal(await tab.title(), "letter copy.docx – WriteThen");
});

pageTest("what Word has no place for is asked about before a document goes on in a .docx", async (tab) => {
  await tab.type("Alpha");
  await tab.press("⌘s");
  await nameField(tab).fill("letter");
  await tab.saved(() => tab.answer("Save"));
  await tab.menu("File", "Page Setup…");
  await tab.field("Page Wrap Factor").fill("30");
  await tab.answer("OK");
  await tab.asked("Are you sure you want to change the page wrap factor?");
  await tab.answer("OK");
  const asWord = async () => {
    await tab.menu("File", "Save As…");
    await type(tab, "Word (.docx)").check();
    await tab.answer("Save");
    await tab.asked("“letter.docx” cannot hold everything that is in this document.");
    assert.equal(await more(tab), "This would be lost or changed: settings that only WriteThen has. Save a copy to go on in the document as it is.");
  };
  await asWord();
  await tab.answer("Cancel");
  await asWord();
  assert.equal((await tab.saved(() => tab.answer("Save a Copy"))).name, "letter.docx");
  assert.equal(await tab.title(), "• letter.wn – WriteThen", "it goes on where it was");
  await asWord();
  assert.equal((await tab.saved(() => tab.answer("Save Anyway"))).name, "letter.docx");
  await becomes("the title", () => tab.title(), "letter.docx – WriteThen");
  await tab.type(" bravo");
  assert.equal((await tab.saved(() => tab.press("⌘s"))).name, "letter.docx");
  assert.equal(await tab.dialog.isVisible(), false);
  // Undo goes back to before that.
  await tab.press("⌘z");
  await tab.shows("Alpha ");
});

pageTest("the question in Dutch", async (tab) => {
  await tab.choose("#file", "letter.docx", letter);
  await tab.asked("Weggelaten: 2 opmerkingen, de tekst die als verwijderd was gemarkeerd en 1 afbeelding die WriteThen niet kan tonen.");
  await tab.answer("OK");
  await tab.press("⌘s");
  await tab.asked("WriteThen kan niet alles opslaan wat in “letter.docx” staat.");
  assert.equal(await more(tab), "Dit gaat verloren of verandert: 2 opmerkingen, de bijgehouden wijzigingen en 1 afbeelding die WriteThen niet kan tonen. Sla een kopie op om het bestand te laten zoals het is.");
  if (process.env.WRITETHEN_SHOTS) await tab.page.screenshot({ path: `${process.env.WRITETHEN_SHOTS}/page-nl.png` });
  await tab.answer("Een kopie opslaan");
  assert.equal(await nameField(tab).inputValue(), "letter kopie.docx");
  await tab.answer("Annuleren");
}, { locale: "nl-NL" });

pageTest("a document of Word comes back after a crash", async (tab, another) => {
  await open(tab);
  await tab.type("X");
  await becomes("the copy", () => tab.page.evaluate(() => new Promise((resolve) => {
    const asked = indexedDB.open("writethen", 1);
    asked.onsuccess = () => {
      const all = asked.result.transaction("copies").objectStore("copies").getAll();
      all.onsuccess = () => (asked.result.close(), resolve(all.result.map(({ name, format }) => [name, format])));
    };
  })), [["letter.docx", 2]]);
  await crash(tab.page);
  const next = await another();
  await becomes("the message", async () => /^“letter\.docx” was brought back as it was at /.test(await next.asks()), true);
  await next.answer("OK");
  assert.equal(await next.title(), "• letter.docx – WriteThen");
  await next.press("⌘s");
  await asksOfLoss(next);
  assert.equal((await next.saved(() => next.answer("Save Anyway"))).name, "letter.docx");
  await becomes("the title", () => next.title(), "letter.docx – WriteThen");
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
  // It has everything: there is nothing to ask, and nothing to save when the document goes.
  await becomes("the title", () => tab.title(), "copy.docx – WriteThen");
  assert.equal(await tab.dialog.isVisible(), false);
  await tab.menu("File", "New");
  await tab.choose("#file", saved.name, saved.content);
  await becomes("the title", () => tab.title(), "copy.docx – WriteThen");
  assert.deepEqual([await text(tab), await tab.pieces((p) => [p.text, p.font, p.size, p.style]), await pictures(tab)], before);
  assert.equal(await tab.dialog.isVisible(), false);
});

/** Save As… for Word, with the name that is proposed. */
async function forWord(tab) {
  await tab.menu("File", "Save As…");
  await type(tab, "Word (.docx)").check();
  return tab.saved(() => tab.answer("Save"));
}

pageTest("a document goes on in the file that is saved for Word", async (tab) => {
  await tab.type("Alpha");
  assert.equal((await forWord(tab)).name, "Untitled.docx");
  await becomes("the title", () => tab.title(), "Untitled.docx – WriteThen");
  await tab.type(" bravo");
  assert.equal(await tab.title(), "• Untitled.docx – WriteThen");
  const { name, content } = await tab.saved(() => tab.press("⌘s"));
  assert.equal(name, "Untitled.docx");
  await becomes("the title", () => tab.title(), "Untitled.docx – WriteThen");
  await tab.press("⌘z");
  await tab.shows("Alpha ");
  await tab.menu("File", "New");
  await tab.answer("Don’t Save");
  await tab.choose("#file", name, content);
  await tab.shows("Alpha bravo");
});

pageTest("a copy for Word is no file of the document's own in Classic", async (tab) => {
  await tab.type("Alpha");
  await forWord(tab);
  await tab.menu("File", "New");
  await tab.asked("Save changes to the WriteNow document “Untitled” before closing?");
  await tab.answer("Cancel");
  await tab.press("⌘s");
  await tab.saved(() => tab.answer("Save"));
  await tab.type(" bravo");
  await forWord(tab);
  await tab.menu("File", "New");
  await tab.asked("Save changes to the WriteNow document “Untitled.wn” before closing?");
  await tab.answer("Cancel");
}, { classic: true });

/** In a program (web/page/host.js), which has the files. */
pageTest("a document of Word in a program", async (tab) => {
  const { page } = tab;
  const asked = [];
  const last = (ask) => asked.findLast((what) => what.ask === ask);
  let place = { file: 1, name: "letter.docx", own: false };
  let changed = false;
  let lent = false;
  const answers = {
    lent: () => lent,
    "save-as": ({ types }) => ({ ...place, type: types.findIndex(({ label }) => label === "Word (.docx)") }),
    open: () => ({ file: 2, name: "other.docx" }),
    read: () => letter,
    save: ({ replace }) => (changed && !replace ? 409 : 204),
    write: () => 204, show: () => 204, adopt: () => 204,
  };
  for (const [ask, answer] of Object.entries(answers))
    held.set(ask, (what, body) => (asked.push({ ...what, body }), answer(what)));
  await asProgram(tab);
  await tab.type("Alpha");
  await becomes("something to save", () => page.title(), "• Untitled – WriteThen");
  await tab.menu("File", "Save As…");
  await becomes("the title", () => page.title(), "letter.docx – WriteThen");
  assert.deepEqual([last("save-as").chosen, last("save-as").types.map(({ own }) => own)], [0, [true, false, false, false, false, false, false]]);
  assert.deepEqual([last("write").file, last("write").own], [1, true]);
  assert.ok(last("write").body.subarray(0, 2).equals(Buffer.from("PK")));
  // A file that a program for mail opened is where nobody finds it again: Save asks for a place, as Save As… does.
  lent = true;
  place = { file: 5, name: "mine.docx", own: false };
  await tab.type("X");
  await tab.press("⌘s");
  await becomes("the title", () => page.title(), "mine.docx – WriteThen");
  assert.deepEqual([last("save"), last("write").file, last("write").own], [undefined, 5, true]);
  lent = false;
  place = { file: 1, name: "letter.docx", own: false };
  await tab.menu("File", "Save As…");
  await becomes("the title", () => page.title(), "letter.docx – WriteThen");
  // Another program may have changed it.
  changed = true;
  await tab.type("X");
  await tab.press("⌘s");
  await tab.asked("Another program has changed “letter.docx” since it was opened or saved here. Replace it all the same?");
  await tab.answer("Replace");
  await becomes("the title", () => page.title(), "letter.docx – WriteThen");
  assert.ok(last("save").replace && last("save").body.subarray(0, 2).equals(Buffer.from("PK")));
  changed = false;
  // The browser tells of the program's answer, which is no fault.
  tab.faults = tab.faults.filter((text) => !/status of 409/.test(text));
  // The window is taken: the next one gets a window of its own.
  await tab.menu("File", "Open…");
  await becomes("a window for the other", () => last("show")?.file, 2);
  // In an empty one it is the document's own file, which is not written over without a question, also not by Save As….
  await tab.menu("File", "New");
  await tab.reload();
  await tab.menu("File", "Open…");
  await tab.asked(TOLD);
  await tab.answer("OK");
  assert.equal(last("adopt").file, 2);
  assert.equal(await page.title(), "other.docx – WriteThen");
  asked.length = 0;
  place = { file: 2, name: "other.docx", own: true };
  await tab.menu("File", "Save As…");
  await tab.asked("WriteThen cannot save everything that is in “other.docx”.");
  assert.deepEqual([last("save-as").chosen, last("save-as").types.map(({ own }) => own)], [2, [false, false, true, false, false, false, false]]);
  await tab.answer("Cancel");
  await tab.press("⌘s");
  await tab.asked("WriteThen cannot save everything that is in “other.docx”.");
  assert.equal(last("save") ?? last("write"), undefined);
  await tab.answer("Cancel");
  // Quit saves it with the same question, and Cancel there keeps all windows open.
  const quits = () => page.evaluate(() => window.writethenHost.onquit());
  const save = "Do you want to save the changes to “other.docx”?";
  await tab.type("X");
  let may = quits();
  await tab.asked(save);
  await tab.answer("Save");
  await tab.asked("WriteThen cannot save everything that is in “other.docx”.");
  await tab.answer("Cancel");
  assert.equal(await may, false);
  assert.equal(last("save") ?? last("write"), undefined);
  assert.equal(await page.title(), "• other.docx – WriteThen");
  may = quits();
  await tab.asked(save);
  await tab.answer("Save");
  await tab.asked("WriteThen cannot save everything that is in “other.docx”.");
  await tab.answer("Replace");
  assert.equal(await may, true);
  assert.ok(last("save").body.subarray(0, 2).equals(Buffer.from("PK")));
  assert.equal(await tab.dialog.isVisible(), false);
});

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
  await becomes("the title", () => tab.title(), "letter.docx – WriteThen");
  const old = (name) => Buffer.concat([Buffer.from("d0cf11e0a1b11ae1", "hex"), Buffer.alloc(504), Buffer.from(name, "utf16le"), Buffer.alloc(128)]);
  for (const [name, content, said, advice] of [
    ["minutes.doc", old("WordDocument"), "“minutes.doc” is a document of an old Word (.doc).", /\(\.docx\)/],
    ["secret.docx", old("EncryptedPackage"), "“secret.docx” has a password, and WriteThen cannot open it.", /password/],
    ["half.docx", letter.subarray(0, 700), "“half.docx” is a document of Word that cannot be read. It may be damaged.", /backup/],
  ]) {
    await tab.choose("#file", name, content);
    await tab.asked(said);
    assert.match(await more(tab), advice);
    await tab.answer("OK");
  }
  assert.equal(await text(tab), TEXT);
  // Of one that broke off later there is something to show.
  await tab.choose("#file", "more.docx", letter.subarray(0, 1500));
  await becomes("the title", () => tab.title(), "more.docx – WriteThen");
  assert.match(await tab.dialog.textContent(), /The file is damaged\. What could be read of it is here\./);
  await tab.answer("OK");
  assert.match(await text(tab), /^The garden\nDear Ann, the new seeds are in\.\n/);
  await tab.press("⌘s");
  await tab.asked("WriteThen cannot save everything that is in “more.docx”.");
  assert.match(await more(tab), /what could not be read of the damaged file/);
  await tab.answer("Cancel");
});

pageTest("Save still works after a message came while it asked for a name", async (tab) => {
  await tab.type("Alpha");
  // The pictures of a file take the browser a moment.
  await tab.page.evaluate(() => {
    const decode = window.createImageBitmap;
    window.createImageBitmap = async (...given) => {
      await new Promise((then) => (window.goes = then));
      return decode(...given);
    };
  });
  await tab.choose("#insert-file", "letter.docx", letter);
  await becomes("it is being read", () => tab.page.evaluate(() => typeof window.goes), "function");
  await tab.press("⌘s");
  await becomes("Save asks for a name", () => tab.dialog.locator("input:not([type=radio])").count(), 1);
  // Then the pictures are there, and the message about the file.
  for (;;) {
    await tab.page.evaluate(() => window.goes());
    if ((await tab.asks()) === TOLD) break;
    await new Promise((then) => setTimeout(then, 50));
  }
  await tab.answer("OK");
  await becomes("no dialog", () => tab.asks(), null);
  // Save asks again.
  await tab.press("⌘s");
  await becomes("Save asks for a name", () => tab.dialog.locator("input:not([type=radio])").count(), 1);
});

pageTest("Cancel keeps what was typed before the file of a window was there", async (tab) => {
  const asked = [];
  let come;
  const read = new Promise((then) => (come = then));
  held.set("opened", () => ({ file: 1, name: "letter.docx" }));
  held.set("read", async () => (await read, letter));
  for (const ask of ["close", "adopt", "save", "write"]) held.set(ask, () => (asked.push(ask), 204));
  await tab.page.addInitScript(() => (window.writethenHost = { region: "US", kept: {} }));
  await tab.page.reload();
  await tab.page.waitForFunction(() => window.writethen);
  await tab.type("My own words");
  await tab.shows("My own words");
  come();
  await tab.asked(SAVE("Untitled"));
  await tab.answer("Cancel");
  await new Promise((then) => setTimeout(then, 1000));
  assert.deepEqual([asked, await tab.text()], [[], "My own words"]);
});
