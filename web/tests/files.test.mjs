import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { SAVE, becomes, pageTest, png } from "./page.mjs";

const BREAKS = (name) => `Does the text file “${name}” have line breaks inserted?`;
const nameField = (tab) => tab.dialog.locator("input:not([type=radio])");
/** File ▸ Save As… with a name and a type. */
async function saveAs(tab, name, type) {
  await tab.menu("File", "Save As…");
  await nameField(tab).fill(name);
  await tab.dialog.locator("label").filter({ hasText: new RegExp(`^${type}( \\(|$)`) }).locator("input").check();
  return tab.saved(() => tab.answer("Save"));
}

/** The kinds of file in Save As…, with a line where there is one. */
const kinds = (tab) => tab.page.evaluate(() => [...document.querySelector("#dialog [role=radiogroup]").children].map((one) => one.textContent || "-"));

pageTest("Save As… in Modern and in Classic, and what is asked before a document goes", async (tab) => {
  const more = () => tab.page.evaluate(() => document.querySelector("#dialog .more")?.textContent ?? null);
  await tab.type("One");
  await tab.menu("File", "New");
  await tab.asked(SAVE("Untitled"));
  assert.equal(await more(), "If you do not, all that you wrote in it is lost.");
  assert.equal(await tab.page.evaluate(() => document.getElementById(document.getElementById("dialog").getAttribute("aria-describedby")).textContent), await more());
  await tab.answer("Cancel");
  await tab.menu("File", "Save As…");
  assert.deepEqual(await kinds(tab), ["WriteThen (.wn, opens in WriteNow 4 too)", "RTF", "Word (.docx)", "Text", "Text with line breaks", "-", "MacWrite", "WriteNow 2.2"]);
  await tab.answer("Cancel");
  await saveAs(tab, "Letter", "WriteThen");
  await tab.type("Two");
  await tab.menu("File", "New");
  await tab.asked(SAVE("Letter.wn"));
  assert.equal(await more(), "If you do not, what you changed since you last saved it is lost.");
  await tab.answer("Cancel");
  await tab.look("Classic");
  await tab.menu("File", "New");
  await tab.asked("Save changes to the WriteNow document “Letter.wn” before closing?");
  assert.equal(await more(), null);
  await tab.answer("Cancel");
  await tab.menu("File", "Save As…");
  assert.deepEqual(await kinds(tab), ["WriteNow", "Text", "Text with line breaks", "MacWrite", "WriteNow 2.2", "RTF", "Word (.docx)"]);
  await tab.answer("Cancel");
});

pageTest("Save As… in each type", async (tab) => {
  const text = `${"The quick brown fox jumps over the lazy dog and goes on. ".repeat(3)}\nSecond “é”`;
  await tab.fill(text);
  await tab.shows(text);
  const plain = await saveAs(tab, "My letter", "Text");
  assert.deepEqual([plain.name, plain.content.toString()], ["My letter.txt", text]);
  const broken = await saveAs(tab, "My letter", "Text with line breaks");
  const lines = broken.content.toString().split("\n");
  assert.equal(broken.name, "My letter.txt");
  assert.ok(lines.length > 2, "a line to each line of the page");
  assert.equal(`${lines.slice(0, -1).join("")}\n${lines.at(-1)}`, text);
  // Those were copies without its looks: the document is still to be saved.
  assert.equal(await tab.title(), "• Untitled – WriteThen");
  const rtf = await saveAs(tab, "My letter", "RTF");
  assert.equal(rtf.name, "My letter.rtf");
  assert.match(rtf.content.toString("latin1"), /^\{\\rtf1[^]*The quick brown fox[^]*\\par[^]*Second[^]*\}\s*$/);
  // A copy too, though with everything: the document has no name yet.
  await becomes("the title", () => tab.title(), "Untitled – WriteThen");
  const own = await saveAs(tab, "My letter", "WriteThen");
  assert.equal(own.name, "My letter.wn");
  assert.equal(own.content.toString("latin1", 0, 8), "WriteNow");
  await becomes("the title", () => tab.title(), "My letter.wn – WriteThen");

  await tab.choose("#file", "copy.wn", own.content);
  await becomes("the document opened", () => tab.title(), "copy.wn – WriteThen");
  await tab.shows(text);
});

pageTest("in Modern the name says whether there are changes that are not saved", async (tab) => {
  const shown = async () => [(await tab.page.locator("#menus .name span:visible").allTextContents()).join(""), await tab.title()];
  const saved = ["Letter.wn", "Letter.wn – WriteThen"];
  const edited = ["Letter.wn – Edited", "• Letter.wn – WriteThen"];
  assert.deepEqual(await shown(), ["Untitled", "Untitled – WriteThen"]);
  await tab.type("Alpha");
  assert.deepEqual(await shown(), ["Untitled – Edited", "• Untitled – WriteThen"]);
  await saveAs(tab, "Letter", "WriteThen");
  assert.deepEqual(await shown(), saved);
  await tab.type("!");
  assert.deepEqual(await shown(), edited);
  await tab.press("⌘z");
  assert.deepEqual(await shown(), saved, "Undo brings back what was saved");
  await tab.press("⌘a", "⌘b");
  assert.deepEqual(await shown(), edited);
  // The paper and a PDF file have the name alone.
  const titles = await tab.page.evaluate(() => ["beforeprint", "afterprint"].map((what) => (window.dispatchEvent(new Event(what)), document.title)));
  assert.deepEqual(titles, [saved[1], edited[1]]);
  await tab.look("Classic");
  assert.deepEqual([await tab.page.locator("#title").innerText(), await tab.title()], saved, "Classic does not say it, as WriteNow");
  await tab.look("Modern");
  assert.deepEqual(await shown(), edited);
  await tab.saved(() => tab.press("⌘s"));
  assert.deepEqual(await shown(), saved);
});

// As in the applications (desktop/src/ask.rs), so that the computer knows what opens the file.
pageTest("a file's name gets the extension of its type", async (tab) => {
  const type = (label) => tab.dialog.getByRole("radio", { name: label, exact: true });
  const save = () => tab.saved(() => tab.answer("Save"));
  await tab.type("Alpha");
  await tab.press("⌘s");
  assert.equal(await nameField(tab).inputValue(), "Untitled.wn");
  // The name alone is selected; with another type the extension becomes another.
  await tab.type("Report");
  assert.equal(await nameField(tab).inputValue(), "Report.wn");
  await type("RTF").check();
  assert.equal(await nameField(tab).inputValue(), "Report.rtf");
  await type("MacWrite").check();
  assert.equal((await save()).name, "Report.mw");
  for (const [given, saved] of [["Letter", "Letter.wn"], ["To Dr. Jones", "To Dr. Jones.wn"], ["Version 1.5", "Version 1.5.wn"], ["letter.old", "letter.old"]]) {
    await tab.menu("File", "Save As…");
    await nameField(tab).fill(given);
    assert.equal((await save()).name, saved);
    await becomes("the title", () => tab.title(), `${saved} – WriteThen`);
  }
  // One that ends as those of another type do means that type.
  await tab.menu("File", "Save As…");
  await nameField(tab).fill("Letter.RTF");
  const { name, content: rtf } = await save();
  assert.deepEqual([name, rtf.toString("latin1", 0, 5)], ["Letter.RTF", "{\\rtf"]);
  // Nor does a document of an old Mac, which has no extension, go without one.
  const { content } = await tab.saved(() => tab.press("⌘s"));
  await tab.choose("#file", "Old letter", content);
  await becomes("opened", () => tab.title(), "Old letter – WriteThen");
  assert.equal((await tab.saved(() => tab.press("⌘s"))).name, "Old letter.wn");
});

pageTest("An empty document as text", async (tab) => {
  assert.equal((await saveAs(tab, "Nothing", "Text")).content.length, 0);
});

/** spec/file-format.md, "The characters Mac OS Roman lacks". */
pageTest("Letters and signs that WriteNow has not come back from a file", async (tab) => {
  const text = "Naar Łódź → 😀, 12 €\nПривет?";
  await tab.type("Naar Łódź → 😀, 12 €");
  await tab.press("Enter");
  await tab.type("Привет?");
  await tab.shows(text);
  assert.equal((await saveAs(tab, "Letter", "Text")).content.toString(), text);
  await tab.press("⌘a");
  assert.equal(await tab.selected(), text, "copied");
  for (const type of ["WriteThen", "WriteNow 2.2"]) {
    const { content } = await saveAs(tab, "Letter", type);
    assert.ok(content.includes("Naar ?\x97d? ? ?, 12 \xdb\r??????", "latin1"), `what WriteNow sees of a ${type} file`);
    if (type === "WriteNow 2.2") {
      await tab.asked("WriteNow shows question marks for 10 characters that it does not have. WriteThen still shows them in the copy.");
      await tab.answer("OK");
    }
    await tab.menu("File", "New");
    await tab.shows("");
    await tab.choose("#file", "Letter.wn", content);
    await tab.shows(text);
  }
});

pageTest("New, Open and Save ask what they have to", async (tab) => {
  await tab.type("One");
  await tab.menu("File", "New");
  await tab.asked(SAVE("Untitled"));
  assert.equal(await tab.page.evaluate(() => document.activeElement.textContent), "Save", "Return saves");
  await tab.answer("Cancel");
  await tab.asked(null);
  await tab.shows("One");
  await tab.menu("File", "Save");
  assert.equal(await nameField(tab).inputValue(), "Untitled.wn");
  await nameField(tab).fill("Letter");
  const first = await tab.saved(() => tab.answer("Save"));
  assert.equal(first.name, "Letter.wn");
  await tab.type("!");
  const second = await tab.saved(() => tab.press("⌘s"));
  assert.deepEqual([second.name, await tab.asks()], ["Letter.wn", null], "a second time without a question");
  await tab.menu("File", "New");
  await becomes("a new document, without a question after saving", () => tab.title(), "Untitled – WriteThen");
  await tab.shows("");

  await tab.type("gone");
  await tab.choose("#file", "Letter.wn", second.content);
  await tab.asked(SAVE("Untitled"));
  await tab.answer("Don’t Save");
  await becomes("the title", () => tab.title(), "Letter.wn – WriteThen");
  await tab.shows("One!");
});

pageTest("Save in the question saves before the document goes", async (tab) => {
  await tab.type("kept");
  await tab.menu("File", "New");
  await tab.answer("Save");
  await nameField(tab).fill("Kept");
  const file = await tab.saved(() => tab.answer("Save"));
  assert.equal(file.name, "Kept.wn");
  await becomes("the next document", () => tab.title(), "Untitled – WriteThen");
  await tab.choose("#file", file.name, file.content);
  await tab.shows("kept");
});

const ENDS = (name) => `Where does a paragraph of “${name}” end?`;
/** Two lines of which nothing tells whether they are one paragraph, and another. */
const TWO = ["This is the first line of a note, which goes on in", "the second.", "", "Line four"];
const [EACH, JOINED] = [TWO.join("\n"), `${TWO[0]} ${TWO[1]}\n\n${TWO[3]}`];

pageTest("opening a text file, whose lines tell whether they were broken by hand, or not", async (tab) => {
  const broken = "Thank you for the parcel that you sent me last week. It came on\nMonday, with everything in it as it should be, and the children were\nvery glad with the books. They have read the first of them already,\nand ask for more.\n\nBob";
  await tab.choose("#file", "mail.txt", broken);
  await tab.shows(broken.replace(/([^\n])\n(?!\n)/g, "$1 "));
  await tab.choose("#file", "list.txt", "Milk\nBread\nApples");
  await tab.shows("Milk\nBread\nApples");
  await tab.choose("#file", "note.txt", EACH);
  await tab.asked(ENDS("note.txt"));
  const samples = () => tab.page.evaluate(() => [...document.querySelectorAll("#dialog .sample")].map((one) => [one.querySelector("input").checked, [...one.querySelectorAll("p")].map((p) => p.textContent)]));
  assert.deepEqual(await samples(), [[false, [TWO[0], TWO[1], TWO[3]]], [true, [`${TWO[0]} ${TWO[1]}`, TWO[3]]]]);
  await tab.answer("Cancel");
  await tab.shows("Milk\nBread\nApples");
  await tab.choose("#file", "note.txt", EACH);
  await tab.asked(ENDS("note.txt"));
  await tab.press("Enter");
  await tab.shows(JOINED);
  await tab.choose("#file", "note.txt", EACH);
  await tab.dialog.getByText("At the end of every line").click();
  await tab.answer("OK");
  await tab.shows(EACH);
  await tab.choose("#insert-file", "more.txt", EACH);
  await tab.asked(ENDS("more.txt"));
  await tab.answer("OK");
  await tab.shows(JOINED + EACH);
});

pageTest("text files of Windows and the Macintosh, with their letters", async (tab) => {
  for (const [text, bytes] of [
    ["Zoë has € 1", Buffer.from("\ufeffZoë has € 1", "utf16le")],
    ["Zoë has € 2", Buffer.from("Zo\xeb has \x80 2", "latin1")],
    ["Zoë has £ 3", Buffer.from("Zo\x91 has \xa3 3", "latin1")],
  ]) {
    await tab.choose("#file", "note.txt", bytes);
    await tab.shows(text);
  }
});

pageTest("opening a text file in Classic, with and without line breaks", async (tab) => {
  const file = "Line one\nLine two\n\nLine four";
  await tab.choose("#file", "notes.txt", file);
  await tab.asked(BREAKS("notes.txt"));
  await tab.press("Enter"); // No is the default button.
  await tab.shows(file);
  // It is a new document, which has to be saved under a name.
  await becomes("the title", () => tab.title(), "notes – WriteThen");
  await tab.press("⌘s");
  assert.equal(await nameField(tab).inputValue(), "notes.wn");
  await tab.answer("Cancel");
  await tab.choose("#file", "more.txt", file);
  await tab.asked(BREAKS("more.txt"));
  await tab.answer("Yes");
  // The first was never saved (B2 text-close).
  await tab.asked("Save changes to the WriteNow document “notes” before closing?");
  await tab.answer("Don’t Save");
  await tab.shows("Line one Line two\n\nLine four");
}, { classic: true });

pageTest("Insert Document/Graphic… with a document and a text file", async (tab) => {
  await tab.type("Centred one");
  await tab.page.getByTitle("Centre", { exact: true }).click();
  await tab.press("Enter");
  await tab.page.getByTitle("Align left").click();
  await tab.menu("Font", "Times");
  await tab.type("Times two");
  const source = await saveAs(tab, "two", "WriteThen");
  await tab.menu("File", "New");
  await tab.shows("");
  await tab.type("Alpha ");
  await tab.choose("#insert-file", "two", source.content);
  await tab.shows("Alpha Centred one\nTimes two");
  await tab.type("#");
  await tab.shows("Alpha Centred one\nTimes two#");
  assert.deepEqual(await tab.pieces((p) => p.font), ["Geneva", "Times"]);
  await tab.choose("#insert-file", "words.txt", "Line one\nLine two\n\nLine four");
  await tab.shows("Alpha Centred one\nTimes two#Line one\nLine two\n\nLine four");
  await tab.press("⌘z");
  await tab.shows("Alpha Centred one\nTimes two#");
});

pageTest("files that are no documents", async (tab) => {
  const bytes = [1, 2, 3, 0, 255];
  await tab.type("Alpha");
  await tab.choose("#file", "thing", bytes);
  await tab.asked("WriteThen does not know what kind of file “thing” is.");
  await tab.answer("OK");
  await tab.choose("#insert-file", "thing", bytes);
  await tab.asked("WriteThen does not know what kind of file “thing” is.");
  await tab.answer("OK");
  const more = () => tab.page.evaluate(() => document.querySelector("#dialog .more")?.textContent ?? null);
  await tab.choose("#file", "minutes.pdf", "%PDF-1.4\n");
  await tab.asked("“minutes.pdf” is a PDF, which is made to be read and printed, and not to be changed.");
  assert.match(await more(), /^Open the document that it was made from/);
  await tab.answer("OK");
  await tab.choose("#file", "red.png", png(2, 2));
  await tab.asked("“red.png” is a picture.");
  assert.match(await more(), /Insert Document/);
  await tab.answer("OK");
  await tab.choose("#insert-file", "red.png", png(2, 2).subarray(0, 40));
  await tab.asked("“red.png” is a kind of picture that WriteThen cannot read here.");
  await tab.answer("OK");
  await tab.choose("#styles-file", "words.txt", "Alpha");
  await tab.asked("“words.txt” has text alone, and no styles.");
  await tab.answer("OK");
  await tab.shows("Alpha");
});

const lab = process.env.WRITETHEN_LAB && `${process.env.WRITETHEN_LAB}/sources/I1/two`;
pageTest("a document that WriteNow saved", async (tab) => {
  const content = await readFile(lab);
  await tab.choose("#file", "two", content);
  await tab.shows("Centred one\nTimes two");
  await tab.menu("File", "New");
  await tab.type("Alpha ");
  await tab.choose("#insert-file", "two", content);
  await tab.shows("Alpha Centred one\nTimes two");
}, { skip: !(lab && existsSync(lab)) && "needs the private lab" });

/** What the File menu has for Revert now, and whether it can be chosen. */
async function revertItem(tab) {
  await tab.page.locator("#menus .menu > button", { hasText: /^File$/ }).click();
  const found = tab.page.locator("#menus .open .items button", { hasText: "Revert to" });
  const state = [await found.textContent(), await found.isEnabled()];
  await tab.press("Escape");
  return state;
}

pageTest("in Classic a document that was never saved goes back to the empty one it began as", async (tab) => {
  // B1 never.
  await tab.type("One");
  assert.deepEqual(await revertItem(tab), ["Revert to Saved", true]);
  await tab.menu("File", "Revert to Saved");
  await tab.shows("");
  await tab.press("⌘z");
  await tab.shows("One");
}, { classic: true });

pageTest("and so does one made of a text file, whose words were put in it", async (tab) => {
  // B2 text, text-early.
  await tab.choose("#file", "list.txt", "Milk\nBread");
  await tab.asked(BREAKS("list.txt"));
  await tab.answer("No");
  await tab.shows("Milk\nBread");
  assert.deepEqual(await revertItem(tab), ["Revert to Saved", true]);
  await tab.type("Soft ");
  await tab.menu("File", "Revert to Saved");
  await tab.shows("");
  assert.deepEqual(await revertItem(tab), ["Revert to Saved", false]);
  await tab.press("⌘z");
  await tab.shows("Soft Milk\nBread");
}, { classic: true });

pageTest("Revert to Saved, and without changes Revert to Backup", async (tab) => {
  const item = () => revertItem(tab);
  await tab.type("One");
  // It was never saved, and is not emptied by a command that says so.
  assert.deepEqual(await item(), ["Revert to Saved", false]);
  await tab.menu("File", "Save");
  await tab.saved(() => tab.answer("Save"));
  assert.deepEqual(await item(), ["Revert to Backup", true]);
  await tab.type(" Two");
  await tab.saved(() => tab.press("⌘s"));
  await tab.type("Three");
  assert.deepEqual(await item(), ["Revert to Saved", true]);

  // Nothing is asked: Undo takes it back.
  await tab.menu("File", "Revert to Saved");
  await tab.shows("One Two");
  assert.equal(await tab.undoes(), "Undo Revert");
  await tab.press("⌘z");
  await tab.shows("One TwoThree");
  await tab.press("⌘z");
  await tab.shows("One Two");
  await tab.menu("File", "Revert to Backup");
  await tab.shows("One");
  assert.equal(await tab.title(), "• Untitled.wn – WriteThen");

  // The document that was saved last can still be had back.
  await tab.menu("File", "Revert to Saved");
  await tab.shows("One Two");
  assert.deepEqual(await item(), ["Revert to Backup", true]);
});

pageTest("Save As Default Document", async (tab) => {
  const question = (name) => `Do you want every new document to begin like “${name}”, with all its words?`;
  // Not by way of ArrowUp: where that lands depends on how wide the browser's letters are.
  const beforeComma = Array(",\nYours".length).fill("ArrowLeft");
  await tab.press("⌘b");
  await tab.type("Dear ,\nYours");
  await tab.press(...beforeComma);
  await tab.menu("File", "Save As Default Document…");
  await tab.asked(question("Untitled"));
  // Return says no.
  await tab.press("Enter");
  await tab.menu("File", "New");
  await tab.answer("Don’t Save");
  await tab.shows("");

  await tab.press("⌘b");
  await tab.type("Dear ,\nYours");
  await tab.press(...beforeComma);
  await tab.menu("File", "Save As Default Document…");
  await tab.answer("Begin Like This");
  await tab.reload();
  await tab.shows("Dear ,\nYours");
  assert.equal(await tab.title(), "Untitled – WriteThen");
  // Nothing has changed, so nothing is asked; the insertion point is where it was.
  await tab.menu("File", "New");
  await tab.type("Ann");
  await tab.shows("Dear Ann,\nYours");
  assert.deepEqual(await tab.pieces((p) => p.style), [1, 1]);
  // A text file looks as what one would type there, without its words.
  await tab.choose("#file", "note.txt", "Milk");
  await tab.answer("Don’t Save");
  await tab.shows("Milk");
  assert.deepEqual(await tab.pieces((p) => p.style), [1]);

  await tab.menu("File", "Save As Default Document…");
  await tab.answer("Begin Empty Again");
  await tab.menu("File", "New");
  await tab.shows("");

  // In Classic it asks as WriteNow does.
  await tab.look("Classic");
  await tab.menu("File", "Save As Default Document…");
  await tab.asked("Replace existing WriteThen Default Document with “Untitled”?");
  await tab.answer("Replace");
  await tab.menu("File", "Save As Default Document…");
  await tab.answer("Restore Original");
});

pageTest("a document opens with its window where it was when it was saved", async (tab) => {
  const lines = Array.from({ length: 150 }, (_, i) => `Line ${i + 1}`);
  await tab.fill(lines.join("\n"));
  await tab.press("⇧ArrowLeft", "⇧ArrowLeft");
  await tab.scrollTo(700);
  await becomes("scrolled by hand", () => tab.scrolled(), 700);
  const kinds = [["Kept", "WriteThen"], ["Older", "WriteNow 2.2"]];
  const files = [];
  for (const [name, type] of kinds) files.push(await saveAs(tab, name, type));
  await tab.menu("File", "New");
  await becomes("a new document at its start", async () => [await tab.text(), (await tab.scrolled()) < 100], ["", true]);

  await tab.choose("#file", "Kept.wn", files[0].content);
  await becomes("the title", () => tab.title(), "Kept.wn – WriteThen");
  await becomes("the place", () => tab.scrolled(), 700);
  assert.equal(await tab.selected(), "50", "what was selected still is");
  assert.equal(await tab.page.evaluate(() => window.writethen.session.call("changed")), 0, "nothing has changed");
  await tab.type("!");
  await tab.shows([...lines.slice(0, -1), "Line 1!"].join("\n"));
  await tab.press("⌘z", "⌘s"); // To what was saved, for the next one to open without a question.

  // One of WriteNow 2.2 says only how far it was scrolled.
  await tab.choose("#file", "Older.wn", files[1].content);
  await becomes("the title", () => tab.title(), "Older – WriteThen");
  await becomes("the place", () => tab.scrolled(), 700);
  await tab.type("!");
  await tab.shows([`!${lines[0]}`, ...lines.slice(1)].join("\n"));
});

pageTest("a document saved in Header/Footer View opens in it", async (tab) => {
  await tab.type("Text");
  await tab.press("⇧⌘h");
  await tab.type("Head");
  const saved = await saveAs(tab, "Header", "WriteThen");
  await tab.menu("File", "New");
  await becomes("a new document", () => tab.text(), "");
  await tab.choose("#file", "Header.wn", saved.content);
  await becomes("the title", () => tab.title(), "Header.wn – WriteThen");
  await tab.type("ing");
  assert.ok((await tab.lines()).includes("Heading"), "typing goes on in the header");
  await tab.menu("View", "Back to the Text");
  await tab.shows("Text");
  assert.ok((await tab.lines()).includes("Text"), "the main text comes back");
});

pageTest("a file that cannot be read", async (tab) => {
  await tab.type("stays");
  // As when it has gone since it was chosen, or the browser is kept out of its folder.
  await tab.page.evaluate(() => {
    File.prototype.arrayBuffer = () => Promise.reject(new DOMException("The I/O read operation failed.", "NotReadableError"));
  });
  for (const input of ["#file", "#insert-file", "#styles-file"]) {
    await tab.choose(input, "letter.wn", "anything");
    await tab.asked("“letter.wn” cannot be read.");
    await tab.answer("OK");
  }
  await tab.shows("stays");
});
