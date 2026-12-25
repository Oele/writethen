import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

/** The lines with the headers and notes of the page, as the window draws them besides the main text. */
const besides = async (tab) => (await tab.view()).decorations.map((line) => line.pieces.map((piece) => piece.text).join(""));
/** The middle of a line's first piece, in the window. */
const middle = (tab, line, among = "lines") => tab.page.evaluate(([n, among]) => {
  const { left, top } = document.getElementById("view").getBoundingClientRect();
  const line = window.writethen.view[among][n];
  return [left + line.pieces.at(-1).x, top + line.top + line.baseline - 3 - window.writethen.pages.top];
}, [line, among]);

pageTest("a table in a header is typed in", async (tab) => {
  const palette = tab.page.locator("#palette");
  await tab.type("Alpha");
  await tab.menu("Format", "Insert New Header");
  await tab.type("Head");
  await tab.press("Enter");
  await tab.menu("Format", "Insert Table…");
  await tab.field("Columns").fill("2");
  await tab.field("Rows").fill("1");
  await tab.answer("OK");
  await palette.waitFor();
  await tab.type("one");
  await tab.press("Tab");
  await tab.type("two");
  await becomes("its cells", async () => (await tab.lines()).filter((line) => line), ["Head", "one", "two"]);
  await tab.menu("View", "Back to the Text");
  await palette.waitFor({ state: "hidden" });
  assert.deepEqual((await besides(tab)).filter((line) => line), ["Head", "one", "two"]);
  assert.deepEqual(await tab.lines(), ["Alpha"]);
  // Printed, it has two cells.
  assert.equal((await tab.told("print_json")).pages[0].boxes.length, 2);
});

pageTest("a double click on a header on the page opens it", async (tab) => {
  await tab.type("Alpha");
  await tab.menu("Format", "Insert New Header");
  await tab.type("Head");
  await tab.menu("View", "Back to the Text");
  await tab.scrollTo(0);
  await becomes("the page's top", () => tab.scrolled(), 0);
  const at = await middle(tab, (await besides(tab)).indexOf("Head"), "decorations");
  await tab.page.mouse.click(...at);
  await tab.type(" bravo");
  await becomes("the text", () => tab.lines(), ["Alpha bravo"]);
  // Elsewhere in the header, or it counts as a third click.
  await tab.page.mouse.dblclick(at[0] - 100, at[1]);
  await tab.type("er");
  await becomes("the header", async () => (await tab.lines()).at(-1), "Header");
});

pageTest("all notes selected change at once, and are not typed over", async (tab) => {
  await tab.type("Alpha");
  for (const note of ["One", "Second"]) {
    await tab.menu("Format", "Insert New Footnote");
    await tab.type(note);
    await tab.menu("View", "Back to the Text");
    await tab.type(" bravo");
  }
  await tab.menu("View", "Footnote View");
  const bold = async () => (await tab.view()).lines.map((line) => line.pieces.every((piece) => piece.style & 1));
  const lines = await tab.lines();
  await tab.press("⌘a");
  await tab.menu("Style", "Bold");
  assert.deepEqual(await bold(), [true, true]);
  await tab.type("x");
  await tab.asked("The selection goes over more than one header, footer or footnote. Delete or replace the text of one at a time.");
  await tab.answer("OK");
  assert.deepEqual(await tab.lines(), lines);
  await tab.press("⌘z");
  assert.deepEqual(await bold(), [false, false]);
  // Dragged from the first into the second.
  await tab.press("ArrowRight");
  await tab.drag(await middle(tab, 0), (await middle(tab, 1)).map((n, i) => (i ? n : n + 300)));
  await tab.press("⌘b");
  assert.deepEqual((await tab.view()).lines.map((line) => line.pieces.at(-1).style & 1), [1, 1]);
});

pageTest("text stands behind a note's number of two digits, not on it", async (tab) => {
  for (let note = 1; note <= 10; note++) {
    await tab.type("a");
    await tab.menu("Format", "Insert New Footnote");
    await tab.type(`note ${note}`);
    await tab.menu("View", "Back to the Text");
  }
  await tab.type("behind");
  await becomes("the text", async () => (await tab.lines())[0].endsWith("10behind"), true);
  /** By how much each piece runs into the next one of its line, where it does. */
  const overlaps = () => tab.page.evaluate(async () => {
    const { textFont } = await import(new URL("core.js", document.querySelector("script[type=module][src]").src));
    const c = document.createElement("canvas").getContext("2d");
    // As the page draws text.
    [c.fontKerning, c.textRendering] = ["none", "optimizeSpeed"];
    const { lines, decorations } = window.writethen.view;
    return [...lines, ...decorations].flatMap(({ pieces }) => pieces.slice(1).flatMap((next, i) => {
      const { font, size, style, text, x, words } = pieces[i];
      c.font = textFont(font, size, style);
      // The last word, with what each of its letters is moved by.
      const [from, start, spread, wide = 1] = words?.at(-1) ?? [0, 0, 0];
      const last = text.slice(from);
      const over = x + start + c.measureText(last).width * wide + last.length * spread - next.x;
      return over > 0.5 ? [`${text}|${next.text}: ${over}`] : [];
    }));
  });
  const numbers = async () => {
    const { lines, decorations } = await tab.view();
    return [...lines, ...decorations].flatMap((line) => line.pieces).filter((piece) => piece.text === "10").length;
  };
  assert.deepEqual([await numbers(), await overlaps()], [2, []]);
  await tab.menu("View", "Footnote View");
  assert.deepEqual([await numbers(), await overlaps()], [1, []]);
});

pageTest("what goes with deleted text is said first, and Return does not delete it", async (tab) => {
  const asked = (label) => tab.dialog.locator("p", { hasText: label }).waitFor();
  await tab.type("Alpha");
  await tab.menu("Format", "Insert New Footnote");
  await tab.type("Note");
  await tab.menu("View", "Back to the Text");
  await tab.press("⌘a", "Backspace");
  await asked("This also deletes the footnote that belongs to this text.");
  await tab.page.keyboard.press("Enter");
  await tab.dialog.waitFor({ state: "hidden" });
  assert.match((await tab.lines()).join(""), /^Alpha/);
  await tab.press("⌘a", "Backspace");
  await tab.answer("Delete");
  await becomes("deleted", async () => (await tab.lines()).join(""), "");
  await tab.press("⌘z");
  await tab.look("Classic");
  await tab.press("⌘a", "Backspace");
  await asked("This operation will delete a header, footer, or footnote marker.");
  // Its button keeps the keyboard when all is drawn anew, as in a window that becomes another size. The page hears that
  // before this does.
  await tab.page.evaluate(() => {
    const desk = document.getElementById("desk");
    window.sizes = [desk.clientWidth];
    new ResizeObserver(() => window.sizes.push(desk.clientWidth)).observe(desk);
  });
  await tab.page.setViewportSize({ width: 500, height: 800 });
  await becomes("a narrower window", () => tab.page.evaluate(() => window.sizes.at(-1) < window.sizes[0]), true);
  await tab.page.keyboard.press("Enter");
  await becomes("OK", async () => (await tab.lines()).join(""), "");
});
