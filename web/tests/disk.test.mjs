// Documents in files of the user's own, which Chrome and Edge let a page write in (web/page/disk.js). No test can answer
// the browser's own dialogs, so others stand in their places here. The files they give are real ones, in a folder that
// the browser keeps for the site.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { CHROMIUM, SAVE, becomes, crash, drop, pageTest } from "./page.mjs";

/** In the page, before it begins: those dialogs. `disk` tells what they were asked, and has the answers. */
const files = () => {
  const disk = (window.disk = {
    asked: [], // in short, the last one last
    answers: [], // of the dialogs: a name, true for the one that is proposed, or null for Cancel; without one they stay open
    agrees: true, // whether the user lets the page write in a file
    fails: {}, // what goes wrong: "create", "write" or "close", each with a kind of error
    waits: null, // what the writing waits for
    open: 0, // how many there are now
  });
  const rights = new Map(); // by name: "read" or "readwrite", for as long as the page is there
  const root = () => navigator.storage.getDirectory();
  const clicked = () => {
    if (!navigator.userActivation.isActive) throw new DOMException("Must be handling a user gesture.", "SecurityError");
  };
  const answer = async (proposed) => {
    disk.open++;
    while (!disk.answers.length) await new Promise((then) => setTimeout(then, 20));
    disk.open--;
    const given = disk.answers.shift();
    if (given === null) throw new DOMException("The user aborted a request.", "AbortError");
    return given === true ? proposed : given;
  };
  window.showOpenFilePicker = async () => {
    clicked();
    disk.asked.push("open");
    const handle = await (await root()).getFileHandle(await answer());
    if (!rights.has(handle.name)) rights.set(handle.name, "read");
    return [handle];
  };
  window.showSaveFilePicker = async ({ suggestedName, types: [{ description, accept }], startIn }) => {
    clicked();
    disk.asked.push(`save ${suggestedName} as ${description} ${Object.values(accept)}${startIn ? ` beside ${startIn.name}` : ""}`);
    const handle = await (await root()).getFileHandle(await answer(suggestedName), { create: true });
    rights.set(handle.name, "readwrite");
    await (await handle.createWritable()).close(); // As Chrome does, it empties a file that is there.
    return handle;
  };
  DataTransferItem.prototype.getAsFileSystemHandle = async function () {
    const { name } = window.disk.dropped;
    rights.set(name, "read");
    return (await root()).getFileHandle(name);
  };
  Object.defineProperty(window, "launchQueue", { value: { setConsumer: (opens) => {
    disk.launch = async (name) => {
      rights.set(name, "read");
      opens({ files: [await (await root()).getFileHandle(name)] });
    };
  } } });
  const { prototype } = FileSystemFileHandle;
  const has = (handle, mode) => (mode === "read" ? rights.has(handle.name) : rights.get(handle.name) === "readwrite");
  prototype.queryPermission = async function ({ mode }) { return has(this, mode) ? "granted" : "prompt"; };
  prototype.requestPermission = async function ({ mode }) {
    clicked();
    disk.asked.push(`may ${mode} ${this.name}`);
    if (disk.agrees) rights.set(this.name, mode);
    return has(this, mode) ? "granted" : "prompt";
  };
  const [{ getFile, createWritable }, denied] = [prototype, () => { throw new DOMException("No", "NotAllowedError"); }];
  prototype.getFile = async function () { return has(this, "read") ? getFile.call(this) : denied(); };
  prototype.createWritable = async function (...options) {
    if (!has(this, "readwrite")) denied();
    const fail = (step) => { if (disk.fails[step]) throw new DOMException("It went wrong.", disk.fails[step]); };
    fail("create");
    const out = await createWritable.apply(this, options);
    const { write, close } = out;
    out.write = async (bytes) => {
      await write.call(out, bytes);
      disk.asked.push("write");
      await disk.waits;
      fail("write");
    };
    out.close = async () => (fail("close"), close.call(out));
    return out;
  };
  // What another program does with the files.
  disk.put = async (name, bytes) => {
    const out = await createWritable.call(await (await root()).getFileHandle(name, { create: true }));
    await out.write(new Uint8Array(bytes));
    await out.close();
  };
  disk.get = async (name) => {
    const handle = await (await root()).getFileHandle(name).catch(() => null);
    return handle && [...new Uint8Array(await (await getFile.call(handle)).arrayBuffer())];
  };
  disk.remove = async (name) => (await root()).removeEntry(name);
  disk.names = async () => (await Array.fromAsync((await root()).keys())).sort();
};

/** What a test does with them. */
class Disk {
  constructor({ page }) {
    this.page = page;
  }
  put(name, content) {
    return this.page.evaluate(([name, bytes]) => disk.put(name, bytes), [name, [...Buffer.from(content)]]);
  }
  async get(name) {
    const bytes = await this.page.evaluate((name) => disk.get(name), name);
    return bytes && Buffer.from(bytes);
  }
  set(what) {
    return this.page.evaluate((what) => void Object.assign(disk, what), what);
  }
  answer(...answers) {
    return this.page.evaluate((answers) => void disk.answers.push(...answers), answers);
  }
  /** Cancel, in the dialog that is open. */
  async cancel() {
    await this.answer(null);
    await becomes("the browser's dialogs", () => this.page.evaluate(() => disk.open), 0);
    await this.page.evaluate(() => new Promise((then) => setTimeout(then, 50)));
  }
  /** The next file is not written before `goes`. */
  holds() {
    return this.page.evaluate(() => void (disk.waits = new Promise((go) => (disk.go = go))));
  }
  goes() {
    return this.page.evaluate(() => (disk.waits = null, disk.go()));
  }
  remove(name) {
    return this.page.evaluate((name) => disk.remove(name), name);
  }
  names() {
    return this.page.evaluate(() => disk.names());
  }
  /** Waits until this was asked since the last time. */
  async asked(...wanted) {
    await becomes("what the browser asked", () => this.page.evaluate(() => disk.asked), wanted);
    await this.page.evaluate(() => (disk.asked.length = 0));
  }
}
const fileTest = (name, body, options) => pageTest(name, (tab, open) => body(tab, new Disk(tab), open), {
  files, skip: !CHROMIUM && "Safari and Firefox have no such files", ...options,
});

const letter = await readFile(new URL("../../core/tests/files/edited.docx", import.meta.url));
const TOLD = "WriteThen left out 2 comments, the text that was marked as deleted and 1 picture that it cannot show.";
const LOSS = "WriteThen cannot save everything that is in “letter.docx”.";
const PROPOSED = "save Untitled.wn as WriteThen .wn";
const titled = (tab, title) => becomes("the title", () => tab.title(), `${title} – WriteThen`);
const more = (tab) => tab.page.evaluate(() => document.querySelector("#dialog .more")?.textContent ?? null);
const buttons = (tab) => tab.dialog.locator(".buttons button").allTextContents();
const type = (tab, name) => tab.dialog.getByRole("radio", { name, exact: true });
const isWn = (bytes) => bytes.toString("latin1", 0, 8) === "WriteNow";
const isDocx = (bytes) => bytes.toString("latin1", 0, 2) === "PK";

/** A document with this text in a file, and nothing in the window. */
async function made(tab, disk, name, text) {
  await tab.type(text);
  await tab.press("⌘s");
  await disk.answer(name);
  await titled(tab, name);
  await tab.menu("File", "New");
  await tab.shows("");
  await tab.reload(); // The page forgets that it may write there.
  await disk.asked();
}
async function open(tab, disk, name) {
  await disk.answer(name);
  await tab.menu("File", "Open…");
  await titled(tab, name);
  await disk.asked("open");
}

fileTest("Save writes in the file that was opened, and the browser asks for that once", async (tab, disk) => {
  await made(tab, disk, "letter.wn", "One");
  const before = await disk.get("letter.wn");
  await open(tab, disk, "letter.wn");
  await tab.shows("One");
  await tab.type(" two");
  assert.equal(await tab.title(), "• letter.wn – WriteThen");
  assert.deepEqual(await disk.get("letter.wn"), before);
  await tab.press("⌘s");
  await titled(tab, "letter.wn");
  await disk.asked("may readwrite letter.wn", "write");
  const after = await disk.get("letter.wn");
  assert.ok(isWn(after) && after.includes("One two"));
  await tab.type(" three");
  await tab.menu("File", "Save");
  await titled(tab, "letter.wn");
  await disk.asked("write");
  assert.ok((await disk.get("letter.wn")).includes("One two three"));
  // The text has the keyboard all the time, and nothing is asked by WriteThen.
  await tab.type("!");
  await tab.shows("One two three!");
  assert.equal(await tab.asks(), null);
  assert.deepEqual(await disk.names(), ["letter.wn"]);
  // Another document has nothing to do with that file.
  await tab.menu("File", "New");
  await tab.asked(SAVE("letter.wn"));
  await tab.answer("Save");
  await titled(tab, "Untitled");
  await disk.asked("write");
  await tab.type("Other");
  await tab.press("⌘s");
  await disk.asked(PROPOSED);
  await disk.cancel();
  assert.ok((await disk.get("letter.wn")).includes("One two three!"));
});

for (const classic of [false, true]) {
  fileTest(`a new document goes where the browser's dialog says${classic ? ", in Classic" : ""}`, async (tab, disk) => {
    const asks = classic ? PROPOSED.replace("WriteThen", "WriteNow") : PROPOSED;
    await tab.type("One");
    await tab.press("⌘s");
    await disk.asked(asks);
    assert.equal(await tab.asks(), null, "one dialog");
    await disk.cancel();
    // It is as it was, and can be saved again.
    await becomes("changed", () => tab.page.evaluate(() => writethen.session.call("changed")), 1);
    await tab.press("⌘s");
    await disk.asked(asks);
    await disk.answer("letter.wn");
    await titled(tab, "letter.wn");
    await disk.asked("write");
    assert.ok(isWn(await disk.get("letter.wn")));
    await tab.type(" two");
    await tab.press("⌘s");
    await disk.asked("write");
    await becomes("the file", async () => (await disk.get("letter.wn")).includes("One two"), true);
  }, { classic });
}

fileTest("Save As… asks for the kind, and the browser for the name and the place", async (tab, disk) => {
  await tab.type("One");
  const saveAs = async (label, ...answers) => {
    await tab.menu("File", "Save As…");
    await becomes("the dialog", () => tab.dialog.locator("input").evaluateAll((all) => all.map((one) => one.type)), Array(7).fill("radio"));
    assert.equal(await tab.page.evaluate(() => document.activeElement.checked), true, "the kind that is proposed has the keyboard");
    await type(tab, label).check();
    await tab.answer("Save");
    await disk.answer(...answers);
  };
  await saveAs("Text", true);
  await disk.asked("save Untitled.txt as Text .txt", "write");
  assert.equal((await disk.get("Untitled.txt")).toString(), "One");
  assert.equal(await tab.title(), "• Untitled – WriteThen", "that was a copy");
  await saveAs("WriteThen (.wn, opens in WriteNow 4 too)", "letter.wn");
  await disk.asked(PROPOSED, "write");
  await titled(tab, "letter.wn");
  // A copy in a kind whose files are called the same does not go in its place.
  await saveAs("WriteNow 2.2", true);
  await disk.asked("save letter copy.wn as WriteNow 2.2 .wn beside letter.wn", "write");
  await titled(tab, "letter.wn");
  const [own, old] = [await disk.get("letter.wn"), await disk.get("letter copy.wn")];
  assert.ok(isWn(own) && !old.equals(own));
  await saveAs("WriteNow 2.2", "letter.wn");
  await tab.asked("That document is currently in use. Save with a different name.");
  assert.deepEqual(await disk.get("letter.wn"), own, "the document is still in its file");
  await tab.answer("OK");
  await disk.cancel();
  await disk.asked("save letter copy.wn as WriteNow 2.2 .wn beside letter.wn", "write", "save letter copy.wn as WriteNow 2.2 .wn beside letter.wn");
  // It goes on in a .docx, and the other file stays.
  await tab.type(" two");
  await saveAs("Word (.docx)", true);
  await titled(tab, "letter.docx");
  await disk.asked("save letter.docx as Word .docx beside letter.wn", "write");
  await tab.type(" three");
  await tab.press("⌘s");
  await titled(tab, "letter.docx");
  await disk.asked("write");
  assert.ok(isDocx(await disk.get("letter.docx")));
  assert.deepEqual(await disk.get("letter.wn"), own);
  // Its own file may be chosen: that is Save.
  await tab.type(" four");
  await saveAs("Word (.docx)", true);
  await titled(tab, "letter.docx");
  await disk.asked("save letter.docx as Word .docx beside letter.docx", "write", "write");
  await open(tab, disk, "letter.docx");
  await tab.shows("One two three four");
});

fileTest("in Classic only a document of WriteNow has a file of its own", async (tab, disk) => {
  await disk.put("letter.docx", letter);
  await disk.answer("letter.docx");
  await tab.menu("File", "Open…");
  await tab.asked(TOLD);
  await tab.answer("OK");
  await titled(tab, "letter (WN4)");
  await tab.press("⌘s");
  await disk.asked("open", "save letter (WN4).wn as WriteNow .wn");
  await disk.answer(true);
  await titled(tab, "letter (WN4).wn");
  assert.deepEqual(await disk.get("letter.docx"), letter);
  await tab.menu("File", "Save As…");
  await type(tab, "Word (.docx)").check();
  await tab.answer("Save");
  await disk.answer("other.docx");
  await becomes("the copy", async () => isDocx((await disk.get("other.docx")) ?? Buffer.alloc(0)), true);
  await titled(tab, "letter (WN4).wn");
}, { classic: true });

fileTest("files of other kinds stay as they are", async (tab, disk) => {
  await tab.type("One");
  const kinds = ["Text", "RTF", "MacWrite", "WriteNow 2.2"];
  const names = ["one.txt", "one.rtf", "one.mw", "one.wn"];
  for (const [k, name] of names.entries()) {
    await tab.menu("File", "Save As…");
    await type(tab, kinds[k]).check();
    await tab.answer("Save");
    await disk.answer(name);
    await becomes("the copy", async () => (await disk.get(name))?.length > 0, true);
  }
  await disk.put("form.dotx", letter);
  const before = await Promise.all([...names, "form.dotx"].map((name) => disk.get(name)));
  await tab.menu("File", "New");
  await tab.shows("");
  await tab.reload();
  for (const name of [...names, "form.dotx"]) {
    await disk.answer(name);
    await tab.menu("File", "Open…");
    if (name === "form.dotx") {
      await tab.asked(TOLD);
      await tab.answer("OK");
    }
    await titled(tab, name.split(".")[0]);
    await tab.type("X");
    await tab.press("⌘s");
    await disk.asked("open", `save ${name.split(".")[0]}.wn as WriteThen .wn`);
    await disk.cancel();
    await tab.menu("File", "New");
    await tab.answer("Don’t Save");
    await titled(tab, "Untitled");
  }
  assert.deepEqual(await Promise.all([...names, "form.dotx"].map((name) => disk.get(name))), before);
});

fileTest("a document of Word is replaced, or goes on in a copy", async (tab, disk) => {
  await disk.put("letter.docx", letter);
  await disk.answer("letter.docx");
  await tab.menu("File", "Open…");
  await tab.asked(TOLD);
  await tab.answer("OK");
  await tab.type("X");
  await tab.press("⌘s");
  await tab.asked(LOSS);
  assert.deepEqual(await buttons(tab), ["Cancel", "Replace", "Save a Copy"]);
  await disk.asked("open");
  await tab.answer("Save a Copy");
  // Its name and place are all that there is to ask.
  await disk.asked("save letter copy.docx as Word .docx beside letter.docx");
  assert.equal(await tab.asks(), null);
  await disk.cancel();
  await tab.press("⌘s");
  await tab.asked(LOSS);
  await tab.answer("Save a Copy");
  await disk.answer(true);
  await titled(tab, "letter copy.docx");
  await disk.asked("save letter copy.docx as Word .docx beside letter.docx", "write");
  assert.deepEqual(await disk.get("letter.docx"), letter);
  await tab.type("Y");
  await tab.press("⌘s");
  await titled(tab, "letter copy.docx");
  await disk.asked("write");
  assert.deepEqual(await disk.get("letter.docx"), letter);

  // The browser's dialog does not say that comments go: that comes before, also if the file itself is chosen there.
  await disk.answer("letter.docx");
  await tab.menu("File", "Open…");
  await tab.asked(TOLD);
  await tab.answer("OK");
  await tab.type("Z");
  await tab.menu("File", "Save As…");
  await tab.answer("Save");
  await disk.answer(true);
  await tab.asked(LOSS);
  assert.deepEqual(await disk.get("letter.docx"), letter, "it is as it was until that is answered");
  await tab.answer("Cancel");
  assert.deepEqual(await disk.get("letter.docx"), letter);
  await titled(tab, "• letter.docx");
  await tab.press("⌘s");
  await tab.answer("Replace");
  await titled(tab, "letter.docx");
  const saved = await disk.get("letter.docx");
  assert.ok(isDocx(saved) && !saved.equals(letter));
});

fileTest("who says no to the browser is asked again what may be lost", async (tab, disk) => {
  await disk.put("letter.docx", letter);
  await disk.set({ agrees: false });
  await disk.answer("letter.docx");
  await tab.menu("File", "Open…");
  await tab.asked(TOLD);
  await tab.answer("OK");
  await tab.type("X");
  for (let k = 0; k < 2; k++) {
    await tab.press("⌘s");
    await tab.asked(LOSS);
    await tab.answer("Replace");
    await tab.asked("“letter.docx” is not saved.");
    await tab.answer("Cancel");
  }
  assert.deepEqual(await disk.get("letter.docx"), letter);
  // The same for a copy that came to nothing: here the document has what the format has not.
  await tab.menu("File", "Page Setup…");
  await tab.field("Page Wrap Factor").fill("30");
  await tab.answer("OK");
  await tab.answer("OK");
  await tab.press("⌘s");
  await tab.asked(LOSS);
  assert.match(await more(tab), /settings that only WriteThen has/);
  await tab.answer("Save a Copy");
  await disk.cancel();
  await tab.press("⌘s");
  await tab.asked(LOSS);
  assert.match(await more(tab), /settings that only WriteThen has/);
  await disk.set({ agrees: true });
  await tab.answer("Replace");
  await titled(tab, "letter.docx");
  await tab.type("Y");
  await tab.press("⌘s");
  await titled(tab, "letter.docx");
  assert.equal(await tab.asks(), null, "once is enough");
});

fileTest("the browser may not write in the file", async (tab, disk) => {
  await made(tab, disk, "letter.wn", "One");
  const before = await disk.get("letter.wn");
  await open(tab, disk, "letter.wn");
  await disk.set({ agrees: false });
  await tab.type("!");
  await tab.press("⌘s");
  await tab.asked("“letter.wn” is not saved.");
  assert.equal(await more(tab), "The browser lets WriteThen change the file only if you agree to that. Try again, or save the document in another file.");
  assert.deepEqual(await buttons(tab), ["Cancel", "Save As…", "Try Again"]);
  await disk.asked("may readwrite letter.wn");
  await tab.answer("Try Again");
  await disk.asked("may readwrite letter.wn");
  await tab.asked("“letter.wn” is not saved.");
  await tab.press("Escape");
  await tab.asked(null);
  await titled(tab, "• letter.wn");
  assert.deepEqual(await disk.get("letter.wn"), before);
  // The question before a document goes: it stays.
  await tab.menu("File", "New");
  await tab.answer("Save");
  await tab.asked("“letter.wn” is not saved.");
  await tab.answer("Cancel");
  await tab.shows("One!");
  // Another file will do.
  await tab.press("⌘s");
  await tab.answer("Save As…");
  await disk.answer("other.wn");
  await titled(tab, "other.wn");
  assert.deepEqual(await disk.get("letter.wn"), before);
  assert.ok((await disk.get("other.wn")).includes("One!"));
  await tab.type("?");
  await tab.press("⌘s");
  await titled(tab, "other.wn");
  assert.ok((await disk.get("other.wn")).includes("One!?"));
});

const OTHERS = "Another program has changed “letter.wn” since it was opened or saved here. Replace it all the same?";
fileTest("the same in Dutch", async (tab, disk) => {
  await tab.type("Dag");
  await tab.press("⌘s");
  await disk.asked("save Naamloos.wn as WriteThen .wn");
  await disk.answer("brief.wn");
  await titled(tab, "brief.wn");
  await tab.reload(); // The page forgets that it may write there.
  await disk.set({ agrees: false });
  await tab.menu("Bestand", "Openen…");
  await disk.answer("brief.wn");
  await titled(tab, "brief.wn");
  await tab.type("!");
  await tab.press("⌘s");
  await tab.asked("“brief.wn” is niet opgeslagen.");
  assert.equal(await more(tab), "De browser laat WriteThen het bestand alleen veranderen als jij dat goedvindt. Probeer het opnieuw, of sla het document op in een ander bestand.");
  assert.deepEqual(await buttons(tab), ["Annuleren", "Opslaan als…", "Opnieuw proberen"]);
  await tab.answer("Annuleren");
  await disk.remove("brief.wn");
  await disk.set({ agrees: true });
  await tab.press("⌘s");
  await tab.asked("“brief.wn” is niet opgeslagen.");
  assert.equal(await more(tab), "Het bestand staat niet meer waar het stond. Misschien is het verplaatst of weggegooid, of is de schijf niet aangesloten.");
}, { locale: "nl-NL" });

fileTest("another program, or another tab, has changed the file", async (tab, disk, another) => {
  await made(tab, disk, "letter.wn", "One");
  await open(tab, disk, "letter.wn");
  const second = await another();
  const its = new Disk(second);
  await open(second, its, "letter.wn");
  await second.type(" second");
  await second.press("⌘s");
  await titled(second, "letter.wn");
  const theirs = await disk.get("letter.wn");
  await tab.page.bringToFront();
  await tab.type(" first");
  await tab.press("⌘s");
  await tab.asked(OTHERS);
  assert.deepEqual(await buttons(tab), ["Replace", "Cancel"]);
  await tab.press("Enter");
  await titled(tab, "• letter.wn");
  assert.deepEqual(await disk.get("letter.wn"), theirs);
  await tab.press("⌘s");
  await tab.answer("Replace");
  await titled(tab, "letter.wn");
  assert.ok((await disk.get("letter.wn")).includes("One first"));
  // The same bytes with another date are the same file.
  await disk.put("letter.wn", await disk.get("letter.wn"));
  await tab.type("X");
  await tab.press("⌘s");
  await titled(tab, "letter.wn");
  assert.equal(await tab.asks(), null);

  // It happens while the new file is on its way.
  await disk.holds();
  await tab.type("Y");
  await tab.page.evaluate(() => (disk.asked.length = 0));
  await tab.press("⌘s");
  await disk.asked("write");
  await disk.put("letter.wn", theirs);
  await disk.goes();
  await tab.asked(OTHERS);
  assert.deepEqual(await disk.get("letter.wn"), theirs);
  await tab.answer("Cancel");
  await titled(tab, "• letter.wn");
});

fileTest("the file is gone", async (tab, disk) => {
  await made(tab, disk, "letter.wn", "One");
  await open(tab, disk, "letter.wn");
  await disk.remove("letter.wn");
  await tab.type("X");
  await tab.press("⌘s");
  await tab.asked("“letter.wn” is not saved.");
  assert.equal(await more(tab), "The file is no longer where it was. It may have been moved or deleted, or its disk is not connected.");
  assert.deepEqual(await buttons(tab), ["Cancel", "Try Again", "Save As…"]);
  await titled(tab, "• letter.wn");
  assert.deepEqual(await disk.names(), []);
  await disk.asked("may readwrite letter.wn");
  // One answer puts it back where it was.
  await tab.press("Enter");
  await disk.asked("save letter.wn as WriteThen .wn beside letter.wn");
  await disk.answer(true);
  await titled(tab, "letter.wn");
  assert.ok((await disk.get("letter.wn")).includes("OneX"));
  await tab.type("Y");
  await tab.press("⌘s");
  await titled(tab, "letter.wn");
  assert.ok((await disk.get("letter.wn")).includes("OneXY"));
});

for (const step of ["create", "write", "close"]) {
  fileTest(`the file cannot be written: ${step}`, async (tab, disk) => {
    await made(tab, disk, "letter.wn", "One");
    const before = await disk.get("letter.wn");
    await open(tab, disk, "letter.wn");
    await disk.set({ fails: { [step]: "QuotaExceededError" } });
    await tab.type("X");
    await tab.press("⌘s");
    await tab.asked("“letter.wn” is not saved.");
    assert.equal(await more(tab), "The disk may be full, or the file may be protected or in use by another program.");
    assert.deepEqual(await disk.get("letter.wn"), before, "the old one is whole");
    await tab.answer("Cancel");
    await titled(tab, "• letter.wn");
    // What is typed after it is saved with it, once there is room.
    await tab.type("Y");
    await disk.set({ fails: {} });
    await tab.press("⌘s");
    await titled(tab, "letter.wn");
    assert.ok((await disk.get("letter.wn")).includes("OneXY"));
    // A new place that does not work either leaves the document where it was.
    await disk.set({ fails: { write: "QuotaExceededError" } });
    await tab.menu("File", "Save As…");
    await tab.answer("Save");
    await disk.answer("other.wn");
    await tab.asked("“other.wn” is not saved.");
    await tab.answer("Cancel");
    await titled(tab, "letter.wn");
  });
}

fileTest("its own file, chosen in Save As… when the disk is full", async (tab, disk) => {
  await made(tab, disk, "letter.wn", "One");
  await open(tab, disk, "letter.wn");
  await disk.set({ fails: { write: "QuotaExceededError" } });
  await tab.menu("File", "Save As…");
  await tab.answer("Save");
  await disk.answer(true);
  await tab.asked("“letter.wn” is not saved.");
  await tab.answer("Cancel");
  // The browser has emptied it: what was in it is in the window only.
  assert.equal((await disk.get("letter.wn")).length, 0);
  await titled(tab, "• letter.wn");
  await disk.set({ fails: {} });
  await tab.press("⌘s");
  await tab.asked(OTHERS);
  await tab.answer("Replace");
  await titled(tab, "letter.wn");
  assert.ok((await disk.get("letter.wn")).includes("One"));
});

fileTest("typing goes on while the file is written, and Save twice is Save once more", async (tab, disk) => {
  await made(tab, disk, "letter.wn", "One");
  await open(tab, disk, "letter.wn");
  await disk.holds();
  await tab.type("A");
  await tab.press("⌘s", "⌘s", "⌘s");
  await disk.asked("may readwrite letter.wn", "write");
  await tab.type("B");
  await disk.goes();
  // The second Save is for what came after the first, and the third finds nothing to do.
  await disk.asked("write");
  await titled(tab, "letter.wn");
  assert.ok((await disk.get("letter.wn")).includes("OneAB"));

  await disk.holds();
  await tab.type("C");
  await tab.press("⌘s");
  await disk.asked("write");
  await tab.type("D");
  // A document does not go before its Save has ended.
  await tab.menu("File", "New");
  await tab.shows("OneABCD");
  await disk.goes();
  await tab.asked(SAVE("letter.wn"));
  await titled(tab, "• letter.wn");
  assert.ok((await disk.get("letter.wn")).includes("OneABC"), "D is not in it");
  await tab.answer("Cancel");
  await tab.menu("File", "Revert to Saved");
  await tab.shows("OneABC");
  await titled(tab, "letter.wn");
});

fileTest("what is typed while Save, in the question before a document goes, writes the file is asked about too", async (tab, disk) => {
  await made(tab, disk, "letter.wn", "One");
  await open(tab, disk, "letter.wn");
  await tab.type(" two");
  await disk.holds();
  await tab.menu("File", "New");
  await tab.asked(SAVE("letter.wn"));
  await tab.answer("Save");
  await disk.asked("may readwrite letter.wn", "write");
  // The dialog is gone and the text has the keyboard, as the file is still on its way.
  assert.equal(await tab.asks(), null);
  await tab.type(" three");
  await tab.shows("One two three");
  await disk.goes();
  await tab.asked(SAVE("letter.wn"));
  await tab.answer("Save");
  await tab.shows("");
  await disk.asked("write");
  assert.ok((await disk.get("letter.wn")).includes("One two three"));
});

fileTest("a name that ends as those of another kind do means that kind", async (tab, disk) => {
  await tab.type("One");
  await tab.press("⌘s");
  await disk.answer("letter.docx");
  await titled(tab, "letter.docx");
  await disk.asked(PROPOSED, "write");
  assert.ok(isDocx(await disk.get("letter.docx")));
  // It goes on in it.
  await tab.type(" two");
  await tab.press("⌘s");
  await disk.asked("write");
  await titled(tab, "letter.docx");
  // The other way round, and a copy as text, with which the document stays as it is.
  await tab.menu("File", "Save As…");
  await type(tab, "Word (.docx)").check();
  await tab.answer("Save");
  await disk.answer("letter.wn");
  await titled(tab, "letter.wn");
  await disk.asked("save letter.docx as Word .docx beside letter.docx", "write");
  assert.ok(isWn(await disk.get("letter.wn")));
  await tab.type(" three");
  await tab.menu("File", "Save As…");
  await tab.answer("Save");
  await disk.answer("letter.TXT");
  await disk.asked(`${PROPOSED.replace("Untitled", "letter")} beside letter.wn`, "write");
  assert.equal((await disk.get("letter.TXT")).toString(), "One two three");
  assert.equal(await tab.title(), "• letter.wn – WriteThen");
  // What such a file cannot hold is asked about, and its own file is that also under another kind.
  await tab.menu("File", "Save As…");
  await type(tab, "Text").check();
  await tab.answer("Save");
  await disk.answer("letter.wn");
  await tab.asked("That document is currently in use. Save with a different name.");
  await tab.answer("OK");
  await disk.cancel();
  assert.ok(isWn(await disk.get("letter.wn")));
});

fileTest("a tab that goes while the file is written asks, and leaves the old file", async (tab, disk, another) => {
  await made(tab, disk, "letter.wn", "One");
  const before = await disk.get("letter.wn");
  await open(tab, disk, "letter.wn");
  await tab.type("X");
  await disk.holds();
  await tab.press("⌘s");
  await disk.asked("may readwrite letter.wn", "write");
  const second = await another();
  const asked = tab.page.waitForEvent("dialog").then((dialog) => dialog.accept());
  await Promise.all([asked, tab.page.waitForEvent("close"), tab.page.close({ runBeforeUnload: true })]);
  assert.deepEqual(await new Disk(second).get("letter.wn"), before);
});

const kept = (tab) => becomes("the copy", () => tab.page.evaluate(() => new Promise((resolve) => {
  const asked = indexedDB.open("writethen", 1);
  asked.onsuccess = () => {
    const all = asked.result.transaction("copies").objectStore("copies").getAll();
    all.onsuccess = () => (asked.result.close(), resolve(all.result.map(({ name, own }) => [name, own?.handle?.name ?? null])));
  };
})), [["letter.wn", "letter.wn"]]);
const comesBack = async (tab) => {
  await becomes("the message", async () => /^“letter\.wn” was brought back as it was at /.test(await tab.asks()), true);
  await tab.answer("OK");
};

fileTest("after a crash the document goes on in its file", async (tab, disk, another) => {
  await made(tab, disk, "letter.wn", "One");
  await open(tab, disk, "letter.wn");
  await tab.type("X");
  await kept(tab);
  await crash(tab.page);
  let next = await another();
  let its = new Disk(next);
  await comesBack(next);
  await titled(next, "• letter.wn");
  await next.press("⌘s");
  await titled(next, "letter.wn");
  await its.asked("may readwrite letter.wn", "write");
  assert.ok((await its.get("letter.wn")).includes("OneX"));
  // Another program was at it meanwhile.
  await next.type("Y");
  await kept(next);
  await its.put("letter.wn", "Something else");
  await crash(next.page);
  next = await another();
  its = new Disk(next);
  await comesBack(next);
  await next.press("⌘s");
  await next.asked(OTHERS);
  await next.answer("Cancel");
  assert.equal((await its.get("letter.wn")).toString(), "Something else");
  // And the file is gone.
  await its.remove("letter.wn");
  await kept(next);
  await crash(next.page);
  next = await another();
  its = new Disk(next);
  await comesBack(next);
  await next.press("⌘s");
  await next.asked("“letter.wn” is not saved.");
  await next.answer("Save As…");
  await its.answer(true);
  await titled(next, "letter.wn");
  assert.ok((await its.get("letter.wn")).includes("OneXY"));
});

fileTest("a copy without its file asks where that is", async (tab, disk, another) => {
  await made(tab, disk, "letter.wn", "One");
  await open(tab, disk, "letter.wn");
  await tab.type("X");
  await kept(tab);
  // As an older version of the page kept it.
  await tab.page.evaluate(() => new Promise((resolve) => {
    const asked = indexedDB.open("writethen", 1);
    asked.onsuccess = () => {
      const copies = asked.result.transaction("copies", "readwrite").objectStore("copies");
      copies.getAll().onsuccess = ({ target }) => {
        const [{ own, ...copy }] = target.result;
        copies.put(copy).onsuccess = () => (asked.result.close(), resolve());
      };
    };
  }));
  await crash(tab.page);
  const next = await another();
  const its = new Disk(next);
  await comesBack(next);
  await next.press("⌘s");
  await its.asked("save letter.wn as WriteThen .wn");
  await its.answer(true);
  await titled(next, "letter.wn");
  assert.ok((await its.get("letter.wn")).includes("OneX"));
});

fileTest("where the browser cannot keep a file's place there is a copy all the same", async (tab, disk) => {
  await made(tab, disk, "letter.wn", "One");
  await open(tab, disk, "letter.wn");
  await tab.page.evaluate(() => {
    const { put } = IDBObjectStore.prototype;
    IDBObjectStore.prototype.put = function (value) {
      if (value.own) throw new DOMException("It cannot be cloned.", "DataCloneError");
      return put.call(this, value);
    };
  });
  await tab.type("X");
  await becomes("the copy", () => tab.page.evaluate(() => new Promise((resolve) => {
    const asked = indexedDB.open("writethen", 1);
    asked.onsuccess = () => {
      const all = asked.result.transaction("copies").objectStore("copies").getAll();
      all.onsuccess = () => (asked.result.close(), resolve(all.result.map(({ name, own }) => [name, own])));
    };
  })), [["letter.wn", null]]);
});

fileTest("a document that is dropped, and one that the computer opens", async (tab, disk) => {
  await made(tab, disk, "letter.wn", "One");
  await tab.page.evaluate(() => (disk.dropped = { name: "letter.wn" }));
  await drop(tab, "letter.wn", "", await disk.get("letter.wn"));
  await titled(tab, "letter.wn");
  await disk.asked();
  await tab.type("X");
  await tab.press("⌘s");
  await disk.asked("may readwrite letter.wn", "write");
  await titled(tab, "letter.wn");
  assert.ok((await disk.get("letter.wn")).includes("OneX"));

  await tab.reload();
  await tab.page.evaluate(() => disk.launch("letter.wn"));
  await titled(tab, "letter.wn");
  await tab.type("Y");
  await tab.press("⌘s");
  await disk.asked("may readwrite letter.wn", "write");
  await becomes("the file", async () => (await disk.get("letter.wn")).includes("OneXY"), true);
});

fileTest("a document opened once more comes as it was just saved", async (tab, disk) => {
  await made(tab, disk, "letter.wn", "One");
  await open(tab, disk, "letter.wn");
  await tab.type("X");
  await disk.answer("letter.wn");
  await tab.menu("File", "Open…");
  await tab.asked(SAVE("letter.wn"));
  await tab.answer("Save");
  await titled(tab, "letter.wn");
  await tab.shows("OneX");
  await disk.asked("open", "may readwrite letter.wn", "write");
  await tab.type("Y");
  await tab.press("⌘s");
  await titled(tab, "letter.wn");
  assert.equal(await tab.asks(), null, "nobody else has changed it");
});

fileTest("a browser that refuses its dialogs saves by downloads", async (tab) => {
  await tab.type("One");
  await tab.press("⌘s");
  const name = tab.dialog.locator("input:not([type=radio])");
  await becomes("the name that is proposed", () => name.inputValue(), "Untitled.wn");
  await name.fill("letter");
  const { name: saved, content } = await tab.saved(() => tab.answer("Save"));
  assert.equal(saved, "letter.wn");
  await titled(tab, "letter.wn");
  await tab.type("!");
  assert.equal((await tab.saved(() => tab.press("⌘s"))).name, "letter.wn");
  await tab.menu("File", "Save As…");
  assert.equal(await name.inputValue(), "letter.wn");
  await tab.answer("Cancel");
  const [chooser] = await Promise.all([tab.page.waitForEvent("filechooser"), tab.menu("File", "Open…")]);
  await chooser.setFiles({ name: "letter.wn", mimeType: "", buffer: content });
  await tab.shows("One");
}, {
  files: () => ["showOpenFilePicker", "showSaveFilePicker"].forEach((name) => {
    window[name] = async () => { throw new DOMException("Not here.", "NotAllowedError"); };
  }),
});

fileTest("and so does a page in a frame of another site", async ({ page }) => {
  const address = page.url();
  await page.goto(`${address.replace("127.0.0.1", "localhost")}guide/index.html`);
  await page.evaluate((address) => {
    document.body.replaceChildren(Object.assign(document.createElement("iframe"), { src: address, width: 900, height: 600 }));
  }, address);
  const frame = await (await page.waitForSelector("iframe")).contentFrame();
  await frame.waitForFunction(() => window.writethen);
  assert.equal(await frame.evaluate(() => typeof showSaveFilePicker), "function");
  await frame.locator("#keys").focus();
  await page.keyboard.type("One");
  await page.keyboard.press("ControlOrMeta+s");
  const name = frame.locator("#dialog input:not([type=radio])");
  assert.equal(await name.inputValue(), "Untitled.wn");
  const [download] = await Promise.all([page.waitForEvent("download"), page.keyboard.press("Enter")]);
  assert.equal(download.suggestedFilename(), "Untitled.wn");
}, { files: () => {} });
