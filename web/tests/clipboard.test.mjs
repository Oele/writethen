import assert from "node:assert/strict";
import { FIREFOX, becomes, pageTest } from "./page.mjs";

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

// Firefox 159 reads RTF well, and writes it for other programs with two bytes for each sign (DataTransfer.cpp and
// nsPrimitiveHelpers.cpp): LibreOffice pasted "rtf1 b" and so on as text.
pageTest("other programs get the formats as RTF, but from Firefox the text alone", async (tab) => {
  const copied = async () => {
    await tab.type("Alpha");
    await tab.press("⌘a", "⌘b");
    return tab.page.evaluate(() => {
      const clipboardData = new DataTransfer();
      document.getElementById("keys").dispatchEvent(new ClipboardEvent("copy", { clipboardData, bubbles: true, cancelable: true }));
      return ["text/plain", "text/rtf", "application/x-writethen"].map((type) => clipboardData.getData(type));
    });
  };
  const [text, rtf, all] = await copied();
  assert.ok(text === "Alpha" && rtf.startsWith(FIREFOX ? "" : "{\\rtf1") && all, rtf.slice(0, 40));
  await tab.page.addInitScript(() => Object.defineProperty(navigator, "userAgent", {
    value: "Mozilla/5.0 (X11; Linux x86_64; rv:159.0) Gecko/20100101 Firefox/159.0" }));
  await tab.menu("File", "New");
  await tab.answer("Don’t Save");
  await tab.reload();
  const [alone, none, own] = await copied();
  assert.deepEqual([alone, none, !!own], ["Alpha", "", true]);
});

pageTest("Undo gives back what was on the clipboard before Copy and Cut", async (tab) => {
  await tab.type("Alpha bravo");
  await tab.press("⌘a", "⌘b", "⌘c");
  await becomes("the system's clipboard", () => system(tab), "Alpha bravo");
  await tab.press("ArrowRight", "⇧ArrowLeft", "⌘x");
  await tab.shows("Alpha brav");
  await becomes("what was cut", () => system(tab), "o");
  assert.equal(await tab.undoes(), "Undo Cut");
  await tab.press("⌘z");
  await becomes("the system's clipboard after Undo", () => system(tab), "Alpha bravo");
  await tab.press("ArrowRight", "Enter", "⌘v");
  await pasted(tab, ["Alpha bravo/1", "Alpha bravo/1"]);
  await tab.press("⌘a", "⌘c");
  assert.equal(await tab.undoes(), "Undo Copy");
  // Something copied in another program meanwhile stays.
  await write(tab, "from elsewhere");
  await tab.page.evaluate(() => window.dispatchEvent(new Event("blur")));
  await tab.menu("Edit", "Undo Copy");
  assert.equal(await tab.undoes(), "Redo Copy");
  assert.equal(await system(tab), "from elsewhere");
}, { classic: true });

pageTest("in Modern Copy is no step, and Undo of Cut leaves the clipboard", async (tab) => {
  await tab.type("Alpha");
  await tab.press("⌘a", "⌘c");
  assert.equal(await tab.undoes(), "Undo Typing");
  await tab.press("ArrowRight", "⇧ArrowLeft", "⌘x");
  await tab.shows("Alph");
  await becomes("what was cut", () => system(tab), "a");
  await tab.press("⌘z");
  await tab.shows("Alpha");
  await tab.press("ArrowRight", "Enter", "⌘v");
  await tab.shows("Alpha\na");
  assert.equal(await system(tab), "a");
});

pageTest("text from another program", async (tab) => {
  await tab.type("Alpha");
  await tab.press("⌘a", "⌘b");
  await write(tab, "from elsewhere\r\nsecond");
  await tab.press("⌘v");
  // It takes the format of the text it replaces.
  await pasted(tab, ["from elsewhere/1", "second/1"]);
  // As macOS gives the names of files: a letter and its accent, for which there is one character.
  await tab.press("⌘a");
  await write(tab, "Ame\u0301lie");
  await tab.press("⌘v");
  await pasted(tab, ["Amélie/1"]);
});

pageTest("Cut, Copy and Paste from the menu, also to another tab", async (tab, open) => {
  await tab.type("a");
  await tab.press("Enter");
  await tab.type("b");
  await tab.press("⌘a", "⌘b");
  await tab.menu("Edit", "Copy");
  await becomes("the system's clipboard", () => system(tab), "a\nb");
  const other = await open();
  // It has asked the other tabs what was copied last. Who asks after it has the answer after it.
  await other.page.evaluate(() => {
    const tabs = new BroadcastChannel("writethen");
    tabs.onmessage = ({ data }) => data.all && (window.told = true);
    tabs.postMessage("latest?");
  });
  await becomes("the other tab's answer", () => other.page.evaluate(() => !!window.told), true);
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

pageTest("Show Clipboard", async (tab, open) => {
  const shown = (t = tab) => t.page.evaluate(() =>
    (window.writethen.clipboard.view?.lines ?? []).map((l) => l.pieces.map((p) => `${p.text}/${p.style}`).join(" ")));
  const panel = tab.page.locator("#clipboard");
  await write(tab, "from elsewhere\nsecond");
  await tab.menu("Edit", "Show Clipboard");
  await becomes("the Clipboard window", () => shown(), ["from elsewhere/0", "second/0"]);
  await tab.type("Alpha ");
  await tab.press("⌘b");
  await tab.type("bravo");
  assert.deepEqual(await tab.text(), "Alpha bravo", "the document keeps the keyboard");
  await tab.press("⌘a", "⌘c");
  await becomes("what was copied here", () => shown(), ["Alpha /0 bravo/1"]);
  const other = await open();
  await other.type("Charlie");
  await other.press("⌘a", "⌘x");
  await becomes("what was cut in another tab", () => shown(), ["Charlie/0"]);
  await tab.page.bringToFront();
  await tab.menu("Edit", "Hide Clipboard");
  assert.equal(await panel.isVisible(), false);
  await tab.menu("Edit", "Show Clipboard");
  await becomes("the Clipboard window", () => shown(), ["Charlie/0"]);
  await panel.locator(".close").click();
  assert.equal(await panel.isVisible(), false);
});

pageTest("Paste in the menu goes by what is on the clipboard now", async (tab) => {
  await tab.type("Alpha");
  await tab.press("Enter");
  await tab.type("bravo");
  await tab.press("⌘a", "⌘b", "⌘c", "ArrowRight", "⌘b", "Enter");
  await becomes("the system's clipboard", () => system(tab), "Alpha\nbravo");
  // In Windows Chrome puts a text there with other line ends, and gives it back with those.
  const there = (kinds) => tab.page.evaluate((kinds) => {
    const item = { types: Object.keys(kinds), getType: async (type) => new Blob([kinds[type]], { type }) };
    navigator.clipboard.read = async () => [item];
  }, kinds);
  await there({ "text/plain": "Alpha\r\nbravo" });
  await tab.menu("Edit", "Paste");
  await pasted(tab, ["Alpha/1", "bravo/1", "Alpha/1", "bravo/1"]);
  // A file, or a part of a page without a text.
  await tab.press("Enter");
  await there({ "text/html": "<hr>" });
  await tab.menu("Edit", "Paste");
  await tab.menu("Edit", "Show Clipboard");
  await becomes("the Clipboard window", () => tab.page.evaluate(() => (window.writethen.clipboard.view?.lines ?? []).flatMap((l) => l.pieces)), []);
  await tab.shows("Alpha\nbravo\nAlpha\nbravo\n");
});

pageTest("Paste in the menu, where the browser keeps the clipboard to itself", async (tab) => {
  await tab.type("Alpha");
  await tab.press("⌘a", "⌘c", "ArrowRight", "Enter");
  await tab.page.evaluate(() => (navigator.clipboard.read = () => Promise.reject(new DOMException("no", "NotAllowedError"))));
  // What was copied here is known.
  await tab.menu("Edit", "Paste");
  await tab.shows("Alpha\nAlpha");
  // Something may have been copied in another program since.
  await tab.page.evaluate(() => window.dispatchEvent(new Event("blur")));
  await tab.menu("Edit", "Paste");
  await becomes("what it says", async () => /does not let WriteThen see the clipboard/.test(await tab.asks()), true);
  await tab.answer("OK");
  await tab.shows("Alpha\nAlpha");
});
