// The keys of today's programs, which Modern has (docs/deviations.md, "The habits of today"), and WriteNow's in Classic.

import assert from "node:assert/strict";
import { asMac } from "./menus.mjs";
import { CHROMIUM, becomes, pageTest } from "./page.mjs";

const TEXT = "Alpha bravo charlie\nDelta echo foxtrot\nGolf hotel";
/** The paragraph where the insertion point is after these keys, with a sign there. */
async function after(tab, ...keys) {
  for (const key of keys) await tab.page.keyboard.press(key);
  await tab.type("|");
  const line = (await tab.text()).split("\n").find((line) => line.includes("|"));
  await tab.page.evaluate(() => window.writethen.act((s) => s.call("undo")));
  await tab.shows(TEXT);
  return line;
}
/** What is selected after these keys, or the text after them. */
async function selects(tab, ...keys) {
  for (const key of keys) await tab.page.keyboard.press(key);
  return tab.selected();
}
async function leaves(tab, ...keys) {
  for (const key of keys) await tab.page.keyboard.press(key);
  const text = await tab.text();
  await tab.page.evaluate(() => window.writethen.act((s) => s.call("undo")));
  await tab.shows(TEXT);
  return text;
}

pageTest("Modern's keys that move the insertion point, select and delete", async (tab) => {
  await tab.fill(TEXT);
  assert.equal(await after(tab, "Control+Home"), "|Alpha bravo charlie");
  assert.equal(await after(tab, "Control+ArrowRight"), "Alpha |bravo charlie");
  assert.equal(await after(tab, "End"), "Alpha bravo charlie|");
  assert.equal(await after(tab, "Home"), "|Alpha bravo charlie");
  assert.equal(await after(tab, "Control+ArrowDown", "ArrowRight"), "D|elta echo foxtrot");
  assert.equal(await after(tab, "Control+ArrowUp"), "|Delta echo foxtrot");
  assert.equal(await after(tab, "Control+ArrowUp"), "|Alpha bravo charlie");
  assert.equal(await after(tab, "Control+End"), "Golf hotel|");
  assert.equal(await after(tab, "Control+ArrowLeft"), "Golf |hotel");
  // As far as there is text: to the last line, and from there to its end.
  assert.equal(await after(tab, "Control+Home", "PageDown"), "|Golf hotel");
  assert.equal(await after(tab, "PageDown"), "Golf hotel|");
  assert.equal(await after(tab, "PageUp", "PageUp"), "|Alpha bravo charlie");

  assert.equal(await selects(tab, "Control+Home", "Control+Shift+ArrowRight"), "Alpha ");
  assert.equal(await selects(tab, "Shift+End"), "Alpha bravo charlie");
  assert.equal(await selects(tab, "Control+Shift+ArrowDown"), "Alpha bravo charlie\n");
  assert.equal(await selects(tab, "Control+Shift+End"), TEXT);
  assert.equal(await selects(tab, "Shift+Home"), "Alpha bravo charlie\nDelta echo foxtrot\n");
  assert.equal(await selects(tab, "Control+Home", "Shift+PageDown", "Shift+PageDown"), TEXT);

  assert.equal(await leaves(tab, "Control+Home", "Control+Delete"), TEXT.slice(6));
  assert.equal(await leaves(tab, "Control+End", "Control+Backspace"), TEXT.slice(0, -5));
});

// The next line starts at the same place, and there the insertion point showed.
pageTest("End on a line that ends without a space", async (tab) => {
  await tab.fill("a".repeat(250));
  const { keyboard } = tab.page;
  const caret = () => tab.page.evaluate(() => {
    const { caret, lines } = window.writethen.view;
    return [lines.findIndex((line) => caret.y < line.top + line.height), Math.round(caret.x)];
  });
  await keyboard.press("Control+Home");
  const [, left] = await caret();
  await keyboard.press("End");
  const [line, end] = await caret();
  assert.ok(line === 0 && end > left + 300, `${line}, ${end}`);
  await keyboard.press("ArrowDown");
  assert.equal((await caret())[0], 1);
  await keyboard.press("Home");
  assert.deepEqual(await caret(), [1, left]);
  await keyboard.press("ArrowUp");
  await keyboard.press("End");
  await keyboard.press("End");
  assert.deepEqual(await caret(), [0, end]);
  const selected = await selects(tab, "Shift+Home");
  assert.equal(selected.length, await tab.page.evaluate(() => window.writethen.view.lines[0].pieces.map((p) => p.text).join("").length));
});

pageTest("Modern's keys for the text on a Mac's keyboard", async (tab) => {
  await asMac(tab);
  await tab.fill(TEXT);
  assert.equal(await after(tab, "Meta+ArrowUp"), "|Alpha bravo charlie");
  assert.equal(await after(tab, "Alt+ArrowRight"), "Alpha| bravo charlie");
  assert.equal(await after(tab, "Alt+ArrowDown"), "Alpha bravo charlie|");
  assert.equal(await after(tab, "Alt+ArrowLeft"), "Alpha bravo |charlie");
  assert.equal(await after(tab, "Meta+ArrowLeft"), "|Alpha bravo charlie");
  assert.equal(await after(tab, "Meta+ArrowRight"), "Alpha bravo charlie|");
  assert.equal(await after(tab, "Alt+ArrowUp"), "|Alpha bravo charlie");
  assert.equal(await after(tab, "Control+e"), "Alpha bravo charlie|");
  assert.equal(await after(tab, "Control+e", "Control+a"), "|Alpha bravo charlie");
  assert.equal(await after(tab, "Meta+ArrowDown"), "Golf hotel|");
  // These only scroll, and with Shift they select.
  assert.equal(await after(tab, "Home"), "Golf hotel|");
  assert.equal(await after(tab, "PageUp"), "Golf hotel|");
  assert.equal(await selects(tab, "Shift+Home"), TEXT);
  assert.equal(await selects(tab, "Meta+ArrowUp", "Alt+Shift+ArrowRight"), "Alpha");
  assert.equal(await selects(tab, "Meta+Shift+ArrowRight"), "Alpha bravo charlie");
  assert.equal(await selects(tab, "Meta+ArrowDown", "Alt+Shift+PageUp", "Shift+PageUp"), TEXT);

  assert.equal(await leaves(tab, "Meta+ArrowDown", "Alt+Backspace"), TEXT.slice(0, -5));
  assert.equal(await leaves(tab, "Meta+ArrowDown", "Meta+Backspace"), TEXT.slice(0, -10));
  assert.equal(await leaves(tab, "Meta+ArrowUp", "Alt+Delete"), TEXT.slice(5));
  assert.equal(await leaves(tab, "Meta+ArrowUp", "Control+k"), TEXT.slice(19));
  // The system's own, which a browser does not give to the page either.
  const left = await tab.page.evaluate(() => ["h", "m"].map((key) => document.getElementById("keys").dispatchEvent(
    new KeyboardEvent("keydown", { key, metaKey: true, bubbles: true, cancelable: true }))));
  assert.deepEqual(left, [true, true], "Hide and Minimize");
  // Those with Control beside it, which it does give to the page: the emoji and the full screen, also from Find's field.
  const systems = () => tab.page.evaluate(() => [[" ", "Space"], ["f", "KeyF"]].map(([key, code]) => document.activeElement.dispatchEvent(
    new KeyboardEvent("keydown", { key, code, metaKey: true, ctrlKey: true, bubbles: true, cancelable: true }))));
  await tab.press("Meta+ArrowUp");
  assert.deepEqual([await systems(), await tab.page.locator("#find").isVisible()], [[true, true], false]);
  await tab.press("Meta+f");
  await tab.type("bravo");
  assert.deepEqual([await systems(), await tab.selected()], [[true, true], ""]);
});

/** What Undo and Redo say. */
const steps = async (tab) => [await tab.undoes(), await tab.redoes()];

pageTest("Undo and Redo in Modern, step by step", async (tab) => {
  await tab.type("Alpha bravo charlie");
  await tab.press("⌘z", "⌘z");
  await tab.shows("Alpha ");
  assert.deepEqual(await steps(tab), ["Undo Typing", "Redo Typing"]);
  await tab.press("⌘y");
  await tab.shows("Alpha bravo ");
  await tab.press("⇧⌘z");
  await tab.shows("Alpha bravo charlie");
  assert.deepEqual(await steps(tab), ["Undo Typing", "Redo"]);
  await tab.menu("Edit", "Undo Typing");
  await tab.menu("Edit", "Redo Typing");
  await tab.shows("Alpha bravo charlie");
  await tab.press("⌘z");
  await tab.type("x");
  assert.deepEqual(await steps(tab), ["Undo Typing", "Redo"], "a new change ends it");
  // With nothing to do again the key is not WriteNow's Add to Style.
  await tab.press("⌘a", "⌘b", "⇧⌘z", "⌘y");
  assert.deepEqual(await steps(tab), ["Undo Style Change", "Redo"]);
  // In Classic the last step stays, and undone it is Redo.
  await tab.look("Classic");
  await tab.press("⌘z");
  assert.deepEqual(await steps(tab), ["Redo Style Change", "Can't Redo"]);
  await tab.press("⌘z");
  assert.equal(await tab.undoes(), "Undo Style Change");
  await tab.shows("Alpha bravo x");
});

pageTest("commands that have another key in Modern, or a second one", async (tab) => {
  const { page } = tab;
  const heights = () => tab.pieces((p) => p.vertical);
  await tab.type("one");
  await tab.press("⌘a", "⌘.");
  assert.deepEqual(await heights(), [4], "Superscript");
  await tab.press("ArrowRight", "⌘Enter");
  assert.equal((await tab.view()).pages.length, 2, "Page Break");
  assert.equal(await tab.undoes(), "Undo Page Break");
  await tab.press("⇧⌘d");
  assert.equal(await page.evaluate(() => window.writethen.session.call("markers", 1)), 1, "Show Markers");
  await tab.press("⌘a", "⌘b", "⇧⌘x");
  assert.equal(await tab.undoes(), "Undo Add to Style");
  await tab.press("F7");
  await page.locator("#spelling").waitFor();
  await tab.press("Escape", "⇧⌘s");
  assert.match(await tab.dialog.innerText(), /WriteNow 2\.2/, "Save As…");
  await tab.press("Escape");
});

pageTest("Superscript and Subscript, and off again, by the menu and the keys", async (tab) => {
  await tab.type("one");
  await tab.press("⌘a");
  const looks = () => tab.page.evaluate(() => {
    const { session, view } = window.writethen;
    return [session.json("format_json").vertical, ...view.lines[0].pieces.map((p) => p.vertical)];
  });
  const [up, down] = [["Superscript", "⌘."], ["Subscript", "⌘l"]];
  for (const by of [(item) => tab.menu("Style", item[0]), (item) => tab.press(item[1])]) {
    for (const [item, height] of [[down, -4], [down, 0], [up, 4], [down, -4], [up, 4], [up, 0]]) {
      await by(item);
      await becomes(`${item[0]}, to ${height}`, looks, [height, height]);
    }
  }
});

pageTest("while a style is defined ⌘. is Cancel and ⌘H Superscript, and a style keeps its key", async (tab) => {
  const { page } = tab;
  const panel = page.locator("#styles");
  const open = () => page.evaluate(() => window.writethen.act((s) => s.call("character_style", -1)));
  const press = (key) => page.evaluate((key) => document.getElementById("keys").dispatchEvent(
    new KeyboardEvent("keydown", { key, ctrlKey: true, bubbles: true, cancelable: true })), key);
  await tab.type("one");
  await open();
  await press("h");
  await becomes("Superscript", async () => (await tab.told("styles_json")).dialog.definition.some((line) => /^Super.*4/.test(line ?? "")), true);
  assert.equal(await page.locator("#find").isVisible(), false);
  await press(".");
  await panel.waitFor({ state: "hidden" });
  assert.deepEqual((await tab.told("styles_json")).character.length, 1, "nothing was made");

  await open();
  await panel.locator("label", { hasText: "Key:" }).locator("select").selectOption({ label: "Ctrl+Shift+S (instead of Save As)" });
  await tab.menu("Style", "Bold");
  await panel.locator("button").filter({ hasText: /^OK$/ }).click();
  await tab.press("⌘a", "⇧⌘s");
  assert.equal(await tab.dialog.isVisible(), false);
  assert.deepEqual(await tab.pieces((p) => `${p.text}/${p.style}`), ["one/1"]);
});

pageTest("in Classic the keys are WriteNow's", async (tab) => {
  await tab.fill(TEXT);
  assert.equal(await tab.undoes(), "Undo Typing");
  await tab.press("Home");
  await tab.type("|");
  await tab.shows(`${TEXT}|`);
  await tab.press("⌘ArrowLeft");
  await tab.type("|");
  await tab.shows(`${TEXT.slice(0, -10)}|Golf hotel|`);
  await tab.press("⌘Backspace", "F7", "⌘Enter");
  await tab.shows(`${TEXT.slice(0, -10)}|Golf hotel|`);
  await tab.press("⌘y");
  assert.equal(await tab.page.evaluate(() => window.writethen.session.call("markers", 1)), 1, "Show Markers");
  await tab.press("⌘a", "⌘h");
  assert.ok((await tab.pieces((p) => p.vertical)).every((v) => v === 1), "Superscript");
}, { classic: true });

/** Presses a key with Control, on a keyboard that has something else in its place than the English one. */
async function strike(tab, key, code) {
  const cdp = await tab.page.context().newCDPSession(tab.page);
  const number = code.at(-1).charCodeAt(0);
  for (const type of ["rawKeyDown", "keyUp"]) await cdp.send("Input.dispatchKeyEvent", { type, key, code, windowsVirtualKeyCode: number, modifiers: 2 });
}

pageTest("the keys of commands on a Russian, a Turkish and a French keyboard", async (tab) => {
  const style = async () => (await tab.told("format_json")).style;
  await tab.type("Alpha");
  await strike(tab, "ф", "KeyA");
  assert.equal(await tab.selected(), "Alpha");
  await strike(tab, "и", "KeyB");
  assert.equal(await style(), 1);
  await strike(tab, "ı", "KeyI");
  assert.equal(await style(), 3);
  await strike(tab, "ч", "KeyX");
  await tab.shows("");
  await strike(tab, "м", "KeyV");
  await tab.shows("Alpha");
  await strike(tab, "я", "KeyZ");
  await tab.shows("");
  // The digits are on Shift there, and - is a sign of its own.
  const zoom = () => tab.page.evaluate(() => Math.round(window.writethen.pages.zoom * 100));
  await strike(tab, "-", "Digit6");
  await becomes("smaller", async () => (await zoom()) < 100, true);
  await strike(tab, "à", "Digit0");
  await becomes("as on paper", zoom, 100);
  // In a panel too.
  await tab.type("Alpha bravo Alpha");
  await strike(tab, "а", "KeyF");
  const find = tab.page.locator("#find");
  await find.waitFor();
  await tab.type("Alpha");
  await strike(tab, "п", "KeyG");
  await becomes("found", () => tab.selected(), "Alpha");
  await find.locator(".close").click();
  await strike(tab, "ы", "KeyS");
  assert.equal(await tab.dialog.locator("input:not([type=radio])").count(), 1, "Save");
}, { skip: !CHROMIUM });
