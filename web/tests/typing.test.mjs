import assert from "node:assert/strict";
import { CHROMIUM, becomes, pageTest } from "./page.mjs";

pageTest("typing with sizes, styles and underlines", async (tab) => {
  await tab.type("WriteThen in a web page");
  await tab.press("⌘a");
  await tab.menu("Size", "24 Point");
  await tab.menu("Style", "Bold");
  await tab.press("ArrowRight", "Enter");
  await tab.menu("Style", "Plain Text");
  await tab.menu("Size", "12 Point");
  const sentence = "The quick brown fox jumps over the lazy dog, and then goes on until the line is full and wraps to the next one. ";
  await tab.type(sentence);
  await tab.menu("Style", "Double");
  await tab.type("double");
  await tab.menu("Style", "Plain Text");
  await tab.type(" and H");
  await tab.menu("Style", "Subscript");
  await tab.type("2");
  await tab.menu("Style", "No Superscript or Subscript");
  await tab.type("O");
  await tab.shows(`WriteThen in a web page\n${sentence}double and H2O`);
  const pieces = await tab.pieces((p) => [p.text, p.size, p.style, p.underline, Math.sign(p.vertical)]);
  assert.deepEqual(pieces[0], ["WriteThen in a web page", 24, 1, 0, 0]);
  assert.deepEqual(pieces.slice(-4), [["double", 12, 4, 2, 0], [" and H", 12, 0, 0, 0], ["2", 12, 0, 0, -1], ["O", 12, 0, 0, 0]]);
  assert.ok((await tab.view()).lines.length > 2, "the sentence wraps");
});

// The core says where the signs are, from the top of their line (spec/screen.md, "Show Invisibles").
pageTest("Show Invisibles draws its signs at the text", async (tab) => {
  /** For each sign whether something is drawn at its place. */
  const drawn = (lines) => tab.page.evaluate((lines) => {
    const canvas = document.getElementById("view");
    const [scale, top] = [canvas.width / canvas.clientWidth, window.writethen.pages.top];
    return lines.map((line) => line.invisibles.map((sign) => {
      const place = [sign.x, line.top + sign.y - top, sign.width, sign.height].map((n) => Math.round(n * scale));
      const { data } = canvas.getContext("2d").getImageData(...place);
      return data.some((light, k) => k % 4 < 3 && light < 250);
    }));
  }, lines);
  await tab.type("one two");
  await tab.press("Enter", "Tab");
  await tab.type("three");
  await tab.press("⌘;");
  await becomes("the signs", async () => (await tab.view()).lines.map((l) => l.invisibles.map((i) => i.kind)), [["space", "paragraph"], ["tab", "paragraph"]]);
  const { lines } = await tab.view();
  await becomes("the signs drawn", () => drawn(lines), [[true, true], [true, true]]);
  await tab.menu("View", "Hide Invisibles");
  await becomes("no signs", () => drawn(lines), [[false, false], [false, false]]);
});

pageTest("Show Invisibles draws the printer's edges, the header's end and what is kept on one page", async (tab) => {
  /** The columns in which something is drawn on a row of the first page, of those from `from` to `to`. */
  const row = (y, from, to) => tab.page.evaluate(([y, from, to]) => {
    const canvas = document.getElementById("view");
    const [scale, top] = [canvas.width / canvas.clientWidth, window.writethen.pages.top];
    const columns = Array.from({ length: to - from }, (_, k) => from + k);
    const light = (x) => canvas.getContext("2d").getImageData((x + 0.5) * scale, (y - top + 0.5) * scale, 1, 1).data[0];
    return columns.filter((x) => light(x) < 200);
  }, [y, from, to]);
  await tab.type("one");
  await tab.press("Enter");
  await tab.type("two");
  await tab.press("⇧⌘k", "ArrowLeft");
  assert.deepEqual((await tab.view()).guides, []);
  await tab.press("⌘;");
  await becomes("the signs", async () => (await tab.view()).guides.length > 0, true);
  const { guides, lines, decorations } = await tab.view();
  assert.deepEqual(guides.map(({ kind }) => kind), ["edge", "edge", "edge", "edge", "band", "band", "from", "to"]);
  assert.ok(decorations.every((line) => line.invisibles.at(-1).kind === "paragraph"), "the header's paragraphs have their signs");
  const { top, height } = lines[1];
  await becomes("points down", () => row(top, 0, 24), [3, 5, 11, 13, 19, 21]);
  assert.deepEqual(await row(top + 1, 0, 24), [4, 12, 20]);
  assert.deepEqual(await row(top + height - 2, 0, 24), [4, 12, 20]);
  assert.deepEqual(await row(top + height - 1, 0, 24), [3, 5, 11, 13, 19, 21]);
  // The left edge, every other row, between them.
  assert.deepEqual([await row(top + 4, 24, 40), await row(top + 5, 24, 40)].sort((a, b) => a.length - b.length), [[], [30]]);
  await tab.menu("View", "Hide Invisibles");
  await becomes("no points", () => row(top, 0, 24), []);
  assert.deepEqual((await tab.view()).guides, []);
});

pageTest("what is typed is drawn", async (tab) => {
  /** How many pixels of the first line are dark, and how many are neither dark nor white. */
  const ink = () => tab.page.evaluate(() => {
    const canvas = document.getElementById("view");
    const { view } = window.writethen;
    const scale = canvas.width / canvas.clientWidth;
    const line = view.lines[0];
    // The canvas shows the part of the page in the window.
    const [x, y] = [line.pieces[0].x, line.top - window.writethen.pages.top].map((n) => n * scale);
    const { data } = canvas.getContext("2d").getImageData(x, y, 200 * scale, line.height * scale);
    let [dark, tinted] = [0, 0];
    for (let k = 0; k < data.length; k += 4) {
      const light = data[k] + data[k + 1] + data[k + 2];
      if (light < 200) dark++;
      else if (light < 740) tinted++;
    }
    return [dark, tinted];
  });
  await tab.type("HHHHHHHHHHHH");
  await becomes("dark pixels", async () => (await ink())[0] > 100, true);
  const [, before] = await ink();
  await tab.press("⌘a");
  await becomes("the selection is tinted", async () => (await ink())[1] > before + 500, true);
});

pageTest("Return and Delete are the same with Shift or Option", async (tab) => {
  await tab.type("One");
  await tab.press("⇧Enter");
  await tab.type("Twoo");
  await tab.press("⇧Backspace", "⌥Enter");
  await tab.type("Three");
  await tab.shows("One\nTwo\nThree");
});

pageTest("Undo and Redo", async (tab) => {
  assert.equal(await tab.undoes(), "Can't Undo");
  await tab.type("Alpha");
  assert.equal(await tab.undoes(), "Undo Typing");
  await tab.press("⌘z");
  await tab.shows("");
  assert.equal(await tab.undoes(), "Redo Typing");
  await tab.press("⌘z");
  await tab.shows("Alpha");
}, { classic: true });

pageTest("a dialog and a panel end a Typing step, a visit to another program does not", async (tab) => {
  await tab.type("Alpha");
  await tab.menu("Edit", "Count…");
  await tab.answer("OK");
  await tab.type(" bravo");
  await tab.menu("Edit", "Find/Replace…");
  await tab.page.keyboard.press("Escape");
  await tab.type(" charlie");
  // As the browser tells it when its window goes to the back: the field keeps the focus in the page.
  await tab.page.evaluate(() => {
    const has = document.hasFocus;
    document.hasFocus = () => false;
    document.activeElement.dispatchEvent(new FocusEvent("blur"));
    document.hasFocus = has;
  });
  await tab.type(" delta");
  await tab.press("⌘z");
  await tab.shows("Alpha bravo");
}, { classic: true });

pageTest("the alignment has keys, and more of them are one step", async (tab) => {
  const left = async () => (await tab.view()).lines[0].pieces[0].x;
  await tab.type("Alpha");
  const margin = await left();
  await tab.press("⇧⌘c", "⇧⌘r");
  assert.ok((await left()) > margin + 400, "at the right margin");
  assert.equal(await tab.undoes(), "Undo Ruler Change");
  await tab.press("⌘z");
  assert.equal(await left(), margin);
}, { classic: true });

pageTest("Undo from another view goes back to the step's", async (tab) => {
  await tab.type("Alpha");
  await tab.menu("Format", "Insert New Footnote");
  assert.equal(await tab.undoes(), "Undo Insert");
  await tab.type("One");
  await tab.menu("View", "Document View");
  assert.deepEqual(await tab.lines(), ["Alpha1"]);
  await tab.press("⌘z");
  assert.equal((await tab.view()).view, "footnotes");
  assert.equal((await tab.lines()).join().includes("One"), false);
  await tab.press("⌘z");
  assert.deepEqual([(await tab.view()).view, await tab.lines()], ["document", ["Alpha1"]]);
}, { classic: true });

pageTest("the Color palette shows the colour there is, and the one under the pointer", async (tab) => {
  const told = () => tab.dialog.locator(".now").innerText();
  const marked = () => tab.dialog.locator(".swatches [aria-current]").evaluateAll((all) => all.map((b) => b.ariaLabel));
  await tab.type("Alpha ");
  await tab.menu("Style", "Color…");
  assert.deepEqual([(await told()).trim(), await marked()], ["Black", ["Black"]]);
  await tab.dialog.getByRole("button", { name: "Teal", exact: true }).hover();
  await becomes("under the pointer", async () => (await told()).trim(), "Teal");
  await tab.dialog.locator(".now").hover();
  await becomes("beside the colours", async () => (await told()).trim(), "Black");
  await tab.dialog.getByRole("button", { name: "Dark Red", exact: true }).click();
  await tab.type("bravo");
  await becomes("red", () => tab.pieces((piece) => piece.color), [[0, 0, 0], [43690, 0, 0]]);
  await tab.menu("Style", "Color…");
  assert.deepEqual([(await told()).trim(), await marked()], ["Dark Red", ["Dark Red"]]);
  await tab.answer("Cancel");
  // Of a selection the first character counts.
  await tab.press("⌘a");
  await tab.menu("Style", "Color…");
  assert.deepEqual(await marked(), ["Black"]);
});

pageTest("a table, with Tab from cell to cell and its palette", async (tab) => {
  const palette = tab.page.locator("#palette");
  assert.equal(await palette.isVisible(), false);
  await tab.type("above");
  await tab.press("Enter");
  await tab.menu("Format", "Insert Table…");
  assert.deepEqual([await tab.field("Columns").inputValue(), await tab.field("Rows").inputValue()], ["5", "3"]);
  await tab.field("Columns").fill("3");
  await tab.field("Rows").fill("2");
  await tab.answer("OK");
  await palette.waitFor();
  for (const cell of ["A1", "B1", "C1"]) {
    await tab.type(cell);
    await tab.press("Tab");
  }
  await tab.type("A2");
  await tab.shows("above\nA1\tB1\tC1\nA2\t\t\n");
  await tab.press("⇧Tab");
  // The cell's text is selected, with the mark that ends it.
  assert.equal(await tab.selected(), "C1\n");
  await tab.press("⇧Tab");
  // As WebKitGTK tells it.
  await tab.page.evaluate(() => document.activeElement.dispatchEvent(
    new KeyboardEvent("keydown", { key: "Unidentified", code: "Tab", shiftKey: true, bubbles: true, cancelable: true })));
  await tab.type("a1");
  await tab.shows("above\na1\tB1\tC1\nA2\t\t\n");
  // Tab in the last cell adds a row.
  await tab.press("Tab", "Tab", "Tab", "Tab", "Tab", "Tab");
  await tab.type("A3");
  await tab.shows("above\na1\tB1\tC1\nA2\t\t\nA3\t\t\n");
  const fill = async () => {
    await tab.page.getByTitle("Fill…").click();
    return tab.dialog.locator(".swatches [aria-current]").getAttribute("aria-label");
  };
  assert.equal(await fill(), "White");
  assert.equal(await tab.dialog.locator(".heading").innerText(), "Fill");
  await tab.dialog.getByRole("button", { name: "Light Yellow", exact: true }).click();
  assert.equal(await fill(), "Light Yellow");
});

pageTest("a character typed before Tab is let go fills its room", async (tab) => {
  const { keyboard } = tab.page;
  /** From now on the events of the page come at this time, in milliseconds, however fast the computer is. */
  const at = (time) => tab.page.evaluate((time) => Object.defineProperty(Event.prototype, "timeStamp", { value: time, configurable: true }), time);
  /** The first line's pieces, the leaders' characters after each other as one. */
  const shown = async () => (await tab.lines())[0].replace(/(.)\1{2,}/g, "[$1]");
  // From the third stop, at 2 inches, the tab goes to the one at 6.
  await tab.press("Tab", "Tab");
  await tab.type("Soup");
  await at(1000);
  await keyboard.down("Tab");
  await at(1250);
  await tab.type(".");
  await keyboard.up("Tab");
  await tab.type("2.");
  await becomes("a dotted line", shown, "Soup[.]2.");
  await tab.shows("\t\tSoup\t2.");
  const [first, second] = (await tab.view()).lines[0].pieces.filter((p) => p.text === ".");
  assert.ok(second.x > first.x);
  // Taken back with the rest of the typing, and there again.
  await tab.press("⌘z");
  await tab.shows("");
  await tab.press("⌘z");
  await becomes("the dotted line again", shown, "Soup[.]2.");
  // The next Tab is an ordinary one, and so is one whose key was let go before the character.
  await tab.press("Enter", "Tab");
  await tab.type(".x");
  await tab.shows("\t\tSoup\t2.\n\t.x");
  assert.equal((await tab.lines())[1], ".x");
  // Typed fast, the next letter often comes before Tab is up.
  await tab.press("Enter");
  await at(3000);
  await keyboard.down("Tab");
  await at(3150);
  await tab.type("z");
  await keyboard.up("Tab");
  assert.equal((await tab.lines())[2], "z");
  // The window loses the keyboard while the key is down: it is as if it was let go.
  await tab.press("Enter");
  await at(5000);
  await keyboard.down("Tab");
  await at(5250);
  await tab.page.evaluate(() => document.activeElement.blur());
  await tab.page.evaluate(() => window.writethen.act(() => {}));
  await tab.type("y");
  await keyboard.up("Tab");
  await tab.shows("\t\tSoup\t2.\n\t.x\n\tz\n\ty");
  assert.equal((await tab.lines())[3], "y");
}, { classic: true });

/** Several characters for Unicode, one for a reader: a family, a flag, a skin tone, a letter with an accent. */
const SEVERAL = ["👨\u200d👩\u200d👧", "🇳🇱", "👍🏽", "❤\ufe0f", "x\u0301"];

pageTest("what a reader sees as one character is one for the keys and the mouse", async (tab) => {
  /** Where a place in the canvas is in the window. */
  const at = (x, y) => tab.page.evaluate(([x, y]) => {
    const box = document.getElementById("view").getBoundingClientRect();
    return [box.x + x, box.y + y - window.writethen.pages.top];
  }, [x, y]);
  for (const one of SEVERAL) {
    await tab.press("⌘a");
    await tab.type(`a${one}b`);
    await tab.press("ArrowLeft", "Backspace");
    await tab.shows("ab");
    await tab.press("⌘z", "ArrowLeft", "Delete");
    await tab.shows("ab");
    await tab.press("⌘z", "⇧ArrowRight");
    assert.equal(await tab.selected(), one);
  }
  const one = SEVERAL[0];
  await tab.press("⌘a");
  await tab.type(`a${one}b`);
  await tab.press("ArrowLeft", "⇧ArrowLeft");
  const { x, y, width, height } = (await tab.view()).highlight[0];
  // On its left half, on its right half, and over both.
  for (const [part, wanted] of [[0.2, `a|${one}b`], [0.8, `a${one}|b`]]) {
    await tab.page.mouse.click(...await at(x + width * part, y + height / 2));
    await tab.type("|");
    await tab.shows(wanted);
    await tab.press("⌘z");
    await tab.shows(`a${one}b`);
  }
  await tab.drag(await at(x + width * 0.2, y + height / 2), await at(x + width * 0.8, y + height / 2));
  assert.equal(await tab.selected(), one);
});

pageTest("it is as wide as it is drawn", async (tab) => {
  const wrong = await tab.page.evaluate(async (all) => {
    const [{ cssFont, extraWidth, widthOf }, wrong] = [await import("./core.js"), []];
    const canvas = document.createElement("canvas").getContext("2d");
    [canvas.fontKerning, canvas.textRendering] = ["none", "optimizeSpeed"];
    for (const font of ["Geneva", "Times"]) for (const style of [0, 1, 2, 8, 24, 32, 64]) for (const one of all) {
      canvas.font = cssFont(font, 24, style);
      canvas.letterSpacing = `${extraWidth(style)}px`;
      const [laid, drawn] = [widthOf(font, 24, style, one), canvas.measureText(one).width];
      if (Math.abs(laid - drawn) > 0.01) wrong.push([font, style, one, laid, drawn]);
    }
    return wrong;
  }, SEVERAL);
  assert.deepEqual(wrong, []);
  // And that is the room the core gives it: what follows in another format starts there, on a whole point.
  for (const one of SEVERAL) {
    await tab.press("⌘a");
    await tab.type(one);
    await tab.menu("Style", "Bold");
    await tab.type("b");
    await tab.menu("Style", "Plain Text");
    const [first, second] = (await tab.view()).lines[0].pieces;
    assert.deepEqual([first.text, second.text], [one, "b"]);
    const width = await tab.page.evaluate(async (p) => (await import("./core.js")).widthOf(p.font, p.size, p.style, p.text), first);
    assert.ok(Math.abs(second.x - first.x - width) < 1, `${one}: ${second.x - first.x}, drawn ${width}`);
  }
});

pageTest("the key that ends a composition does nothing else", async (tab) => {
  await tab.page.evaluate(() => {
    const keys = document.getElementById("keys");
    keys.dispatchEvent(new CompositionEvent("compositionstart"));
    keys.value = "日本";
    keys.dispatchEvent(new CompositionEvent("compositionend", { data: "日本" }));
    // As in Safari, where Return comes after that.
    keys.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", keyCode: 229, cancelable: true }));
  });
  await tab.type("!");
  await tab.shows("日本!");
});

pageTest("Insert Date/Time…: the forms of a letter, the last one first, and a marker", async (tab) => {
  const forms = () => tab.dialog.locator("label").allInnerTexts();
  const checked = () => tab.dialog.locator("label:has(input:checked)").innerText();
  await tab.menu("Format", "Insert Date/Time…");
  const all = await forms();
  // The narrow space that some browsers have before PM is a plain one in the document.
  const wanted = [/^\d+ \p{L}+ \d{4}$/u, /^\p{L}+, \d+ \p{L}+ \d{4}$/u, /^\d+-\d+-\d{4}$/, /^\d\d:\d\d$/, /^\w{3}, \w{3} \d+, \d{4}$/, /^\d+:\d\d [AP]M$/];
  assert.equal(all.length, wanted.length);
  all.forEach((text, n) => assert.match(text, wanted[n]));
  assert.equal(await checked(), all[0]);
  await tab.dialog.getByText(all[2], { exact: true }).click();
  await tab.answer("OK");
  await tab.shows(all[2]);
  await tab.type("!");
  await tab.shows(`${all[2]}!`);
  await tab.press("⌘z", "⌘z");
  await tab.shows("");
  await tab.reload();
  await tab.menu("Format", "Insert Date/Time…");
  // A minute may have gone by.
  const still = (texts) => texts.map((text) => text.replace(/\d+:\d\d/, "0:00"));
  assert.deepEqual(still(await forms()), still([all[2], ...all.filter((_, n) => n !== 2)]), "the last choice comes first");
  assert.equal(await checked(), all[2]);
  await tab.dialog.getByText(all[4], { exact: true }).click();
  await tab.answer("OK");
  await becomes("a marker", async () => (await tab.lines()).join(""), all[4]);
  await tab.menu("View", "Show Markers");
  await becomes("its icon", async () => (await tab.view()).lines.flatMap((line) => line.icons).map((icon) => icon.marker), ["date"]);
  await tab.look("Classic");
  await tab.menu("Format", "Insert Date/Time…");
  assert.deepEqual(await forms(), ["Date", "Time", "Fixed Text", "Updating Marker"]);
  await tab.answer("Cancel");
}, { locale: "en-NL", timezoneId: "Europe/Amsterdam" });

pageTest("the time as text and that of the marker are of one clock", async (tab) => {
  const { clock } = tab.page;
  await clock.setFixedTime(new Date("2026-12-25T01:45:59"));
  await tab.type("a");
  // What was drawn last is of a minute ago.
  await clock.setFixedTime(new Date("2026-12-25T01:46:01"));
  // And a form that an older WriteThen has kept is not missed.
  await tab.page.evaluate(() => { localStorage["writethen.date-form"] = "short"; });
  await tab.menu("Format", "Insert Date/Time…");
  const all = await tab.dialog.locator("label").allInnerTexts();
  const [text, marker] = [all[3], all[5]].map((time) => time.match(/\d+:\d\d/)?.[0]);
  assert.equal(text, marker);
  assert.match(text, /:46$/);
  assert.equal(await tab.dialog.locator("label:has(input:checked)").innerText(), all[0]);
  await tab.answer("Cancel");
});

pageTest("three clicks colour the paragraph, and nothing of the line after it", async (tab) => {
  await tab.type("Alpha");
  await tab.press("Enter");
  await tab.type("Bravo");
  const { lines } = await tab.view();
  const at = await tab.page.evaluate(([x, y]) => window.writethen.pages.toScreen(x, y), [lines[0].pieces[0].x + 8, lines[0].top + 6]);
  await tab.page.mouse.click(...at, { clickCount: 3 });
  assert.equal(await tab.selected(), "Alpha\n");
  assert.deepEqual((await tab.view()).highlight.map((rect) => rect.y), [lines[0].top]);
  await tab.look("Classic");
  assert.equal((await tab.view()).highlight.length, 2);
});

/** An input method composes this. */
async function compose(tab, text) {
  const cdp = await tab.page.context().newCDPSession(tab.page);
  await cdp.send("Input.imeSetComposition", { text, selectionStart: text.length, selectionEnd: text.length });
}
/** Where on the screen the letters of a line begin. */
const beginning = (tab, text) => tab.page.evaluate((text) => {
  const { view, pages } = window.writethen;
  const line = view.lines.find(({ pieces }) => pieces.map((p) => p.text).join("").includes(text));
  return pages.toScreen(line.pieces[0].x + 2, line.top + line.height / 2);
}, text);

pageTest("what an input method composes shows where it goes", async (tab) => {
  /** Whether there is ink behind the insertion point. */
  const isInked = () => tab.page.evaluate(() => {
    const { view: { caret }, pages } = window.writethen;
    const canvas = document.getElementById("view");
    const { left, top } = canvas.getBoundingClientRect();
    const [x, y] = pages.toScreen(caret.x, caret.y);
    const { data } = canvas.getContext("2d").getImageData(x - left + 3, y - top, 30, caret.height);
    return data.some((n, k) => k % 4 === 0 && n < 100);
  });
  await tab.type("Alpha ");
  assert.equal(await isInked(), false);
  await compose(tab, "안녕");
  assert.equal(await isInked(), true);
  assert.equal(await tab.text(), "Alpha ", "the document does not have it yet");
  await compose(tab, "");
  await becomes("given up", isInked, false);
}, { skip: !CHROMIUM });

pageTest("what is composed stands on the baseline of its line", async (tab) => {
  const rows = await tab.page.evaluate(async () => {
    const { drawView } = await import("./draw.js");
    window.writethen.act((s) => {
      s.say("font", "Times");
      s.call("size", 48);
      s.say("type", "H");
    });
    const { view } = window.writethen;
    const composed = { text: "H", font: "Times", size: 48, style: 0 };
    const [height, width] = [200, 612];
    const canvas = document.createElement("canvas");
    drawView(canvas, { ...view, composed }, { top: 0, width, height }, false, null);
    const dots = canvas.width / width;
    /** Where the stem of the H begins that stands at x, from the top. */
    const top = (x) => {
      const { data } = canvas.getContext("2d").getImageData(Math.round(x * dots), 0, Math.round(16 * dots), canvas.height);
      return data.findIndex((n, k) => k % 4 === 0 && n < 100) / 4 / Math.round(16 * dots) | 0;
    };
    return [view.lines[0].pieces[0].x, view.caret.x + 1].map(top);
  });
  assert(rows[0] > 0 && Math.abs(rows[0] - rows[1]) <= 1, `${rows}`);
});

// Chromium on a computer ends it before the page hears of the mouse, and not for a finger, nor on a telephone.
pageTest("a press ends what is being composed, in its place", async (tab) => {
  await tab.type("first\nsecond ");
  await compose(tab, "녕");
  await tab.page.mouse.click(...await beginning(tab, "first"));
  await tab.shows("first\nsecond 녕");
  await tab.type("The ");
  await tab.shows("The first\nsecond 녕");
  await compose(tab, "안");
  await tab.menu("Style", "Bold");
  await tab.shows("The 안first\nsecond 녕");
  await tab.type("b");
  await becomes("the command was for what comes next", async () => (await tab.told("format_json")).style & 1, 1);
}, { skip: !CHROMIUM });

// Safari's menu has it, and the keyboard on an iPad's screen a button: it did nothing.
pageTest("the browser's own Undo and Redo are those of the document", async (tab) => {
  await tab.type("Dear ");
  await tab.press("⌘b");
  await tab.type("Ann");
  /** What the browser tells before it does so; whether the page lets it. */
  const step = (inputType) => tab.page.evaluate((inputType) =>
    document.getElementById("keys").dispatchEvent(new InputEvent("beforeinput", { inputType, bubbles: true, cancelable: true })), inputType);
  assert.equal(await step("historyUndo"), false);
  await tab.shows("Dear ");
  assert.equal(await step("historyRedo"), false);
  await tab.shows("Dear Ann");
  // From an empty field elsewhere it comes to the text's as well, where it was typed last.
  await tab.press("⌘f");
  await becomes("Find has the keyboard", () => tab.page.evaluate(() => !!document.activeElement.closest("#find")), true);
  assert.equal(await step("historyUndo"), false);
  assert.equal(await tab.text(), "Dear Ann");
});
