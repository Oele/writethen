import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

/** The middle of something on the ruler. */
async function middle(tab, what) {
  const box = await what.boundingBox();
  return [box.x + box.width / 2, box.y + box.height / 2];
}
const handle = (tab, title) => middle(tab, tab.page.locator("#ruler .handle").filter({ hasText: title }).locator("rect").first());
const by = ([x, y], across) => [x + across, y];

pageTest("the margins, a tab and the alignment", async (tab) => {
  await tab.type("Alpha");
  const start = await tab.ruler();
  assert.deepEqual([start.left, start.first, start.right, start.alignment], [72, 72, 540, 0]);
  assert.deepEqual(start.tabs, [{ at: 108, kind: 0 }, { at: 144, kind: 0 }, { at: 432, kind: 0 }]);

  const left = await handle(tab, "Left margin");
  await tab.drag(left, by(left, 36));
  // The first line goes along with the left margin (spec/ruler.md).
  await becomes("the left margin", async () => { const r = await tab.ruler(); return [r.left, r.first]; }, [108, 108]);
  const right = await handle(tab, "Right margin");
  await tab.drag(right, by(right, -72));
  await becomes("the right margin", async () => (await tab.ruler()).right, 468);
  await tab.page.getByTitle("Justify").click();
  await becomes("the alignment", async () => (await tab.ruler()).alignment, 1);
  // Let go at 340 points it lands on the nearest sixteenth of an inch.
  await tab.drag(await middle(tab, tab.page.locator("#ruler .well").nth(3)), by(right, -200));
  await becomes("the decimal tab", async () => (await tab.ruler()).tabs.find((t) => t.kind === 3), { at: 342, kind: 3 });

  const tabMarker = await handle(tab, "Decimal tab");
  await tab.drag(tabMarker, [tabMarker[0], tabMarker[1] + 200]);
  await becomes("a tab dragged off is gone", async () => (await tab.ruler()).tabs, start.tabs);
  await tab.press("⌘z");
  await becomes("Undo", async () => (await tab.ruler()).tabs.length, 4);
});

/** Where the text of each line starts, on a ruler with a decimal tab at 90 points. */
async function amounts(tab) {
  // The right margin is the last of them, by its place and not by its name.
  const handles = await tab.page.locator("#ruler .handle rect").all();
  const right = (await Promise.all(handles.map((one) => middle(tab, one)))).reduce((a, b) => (b[0] > a[0] ? b : a));
  const { right: margin } = await tab.ruler();
  await tab.drag(await middle(tab, tab.page.locator("#ruler .well").nth(3)), by(right, 90 - margin));
  await becomes("the decimal tab", async () => (await tab.ruler()).tabs[0], { at: 90, kind: 3 });
  await tab.fill(["4.50", "4,50", "4,-", "450"].map((amount) => `\t${amount}`).join("\n"));
  return tab.page.evaluate(() => window.writethen.view.lines.map(({ pieces }) => pieces.at(-1).x));
}

pageTest("a decimal comma stands where a decimal point does, whatever the language", async (tab) => {
  const [point, comma, whole, none] = await amounts(tab);
  assert.deepEqual([comma, whole], [point, point]);
  assert.ok(none < point, `${none} is left of ${point}`);
  assert.equal(await tab.page.evaluate(() => document.documentElement.lang), "en");
});

pageTest("so it does in Dutch", async (tab) => {
  const [point, comma, whole, none] = await amounts(tab);
  assert.equal(await tab.page.evaluate(() => document.documentElement.lang), "nl");
  assert.deepEqual([comma, whole], [point, point]);
  assert.ok(none < point, `${none} is left of ${point}`);
}, { locale: "nl-NL" });

/** Where the ink of each line in the window ends, in points from the paper's left edge. */
function inkEnds(tab) {
  return tab.page.evaluate(() => {
    const { view } = window.writethen;
    const canvas = document.getElementById("view");
    const [box, { top: above }] = [canvas.getBoundingClientRect(), window.writethen.pages];
    const scale = canvas.width / box.width;
    const left = Math.max(0, Math.floor((box.width - view.pages[0].width) / 2));
    const c = canvas.getContext("2d");
    return view.lines.map((line) => {
      const [top, height] = [Math.round((line.top - above) * scale), Math.round(line.height * scale)];
      const across = Math.round(view.pages[0].width * scale);
      const { data } = c.getImageData(Math.round(left * scale), top, across, height);
      let end = 0;
      for (let at = 0; at < data.length; at += 4) {
        if (data[at] + data[at + 1] + data[at + 2] < 300) end = Math.max(end, (at / 4) % across);
      }
      return Math.round(end / scale);
    });
  });
}

pageTest("justified lines are drawn to the right margin", async (tab) => {
  await tab.fill("The quick brown fox jumps over the lazy dog, and the dog does not mind it at all. ".repeat(4) + "End.");
  await tab.press("⌘Home");
  const { right } = await tab.ruler();
  const ragged = await inkEnds(tab);
  assert.ok(ragged.length >= 4, `lines: ${ragged}`);
  assert.ok(ragged.slice(0, -1).some((end) => end < right - 6), `without it some lines are shorter: ${ragged}`);
  await tab.page.getByTitle("Justify").click();
  await becomes("the alignment", async () => (await tab.ruler()).alignment, 1);
  let ends;
  await becomes(`the lines but the last end at ${right}`, async () =>
    (ends = await inkEnds(tab)).slice(0, -1).filter((end) => Math.abs(end - right) > 3), []);
  assert.equal(ends.length, ragged.length);
  assert.equal(ends.at(-1), ragged.at(-1), "but the paragraph's last line does not");
});

pageTest("the buttons for the line spacing", async (tab) => {
  const spacing = async () => (await tab.ruler()).spacing;
  const [less, more] = ["Less line spacing", "More line spacing"].map((title) => tab.page.getByTitle(title));
  await tab.type("first");
  await tab.press("Enter");
  await tab.type("second");
  assert.equal(await spacing(), 16);
  await more.click();
  await becomes("a point more", spacing, 17);
  // With Command every paragraph gets a point more than it has (spec/ruler.md, R3).
  await tab.press("⌘a");
  await more.click({ modifiers: ["ControlOrMeta"] });
  await becomes("the first one", spacing, 17);
  await tab.press("ArrowRight");
  await becomes("the second one", spacing, 18);
  // Held down it goes on, until it is let go; all of it is one step for Undo (R4).
  await less.hover();
  await tab.page.mouse.down();
  await becomes("held down", async () => (await spacing()) <= 14, true);
  await tab.page.mouse.up();
  const stopped = await spacing();
  await new Promise((resolve) => setTimeout(resolve, 600));
  assert.equal(await spacing(), stopped, "let go");
  await tab.press("⌘z");
  await becomes("Undo", spacing, 18);
});

pageTest("the field and the switch for the line spacing", async (tab) => {
  await tab.type("Alpha");
  const field = tab.page.getByLabel("Line spacing in points");
  assert.match(await field.getAttribute("title"), /^Line spacing: how many points high a line is/);
  await field.fill("30");
  await field.press("Enter");
  await tab.page.locator("#ruler select").selectOption({ label: "Fixed" });
  await becomes("fixed at 30", async () => { const r = await tab.ruler(); return [r.spacing, r.fixed]; }, [30, true]);
  // 127 points are the most (R4).
  await field.fill("500");
  await field.press("Enter");
  await becomes("the most", async () => (await tab.ruler()).spacing, 127);
});

// Chromium takes the second click of two that are close for one that widens a selection there is, and that was the
// text's: the field had the keyboard, and what was typed went nowhere.
pageTest("a click in the field for the line spacing soon after Return is for the field", async (tab) => {
  await tab.type("Alpha");
  await tab.press("⌘a");
  const field = tab.page.getByLabel("Line spacing in points");
  const { mouse, keyboard } = tab.page;
  await mouse.move(...(await middle(tab, field)));
  for (const [clickCount, points] of [[1, 30], [2, 40], [3, 50]]) {
    await mouse.down({ clickCount });
    await mouse.up({ clickCount });
    await keyboard.press("Home");
    await keyboard.press("Shift+End");
    await keyboard.type(`${points}`);
    assert.equal(await field.inputValue(), `${points}`, `click ${clickCount}`);
    await keyboard.press("Enter");
    await becomes("the line spacing", async () => (await tab.ruler()).spacing, points);
  }
});

pageTest("Return and Escape in the field for the line spacing go back to the text", async (tab) => {
  await tab.type("Alpha");
  const field = tab.page.getByLabel("Line spacing in points");
  const spacing = async () => (await tab.ruler()).spacing;
  // Without a change, with one, and with one that is not to be.
  for (const [typed, key, wanted] of [[null, "Enter", 16], ["30", "Enter", 30], ["40", "Escape", 30], ["", "Escape", 30], ["2x", "Escape", 30]]) {
    await field.click();
    if (typed !== null) await field.fill(typed);
    await field.press(key);
    await becomes(`${key} after ${typed}`, () => tab.page.evaluate(() => document.activeElement.id), "keys");
    assert.deepEqual([await spacing(), await field.inputValue()], [wanted, `${wanted}`], `${key} after ${typed}`);
    await tab.page.keyboard.type("b");
  }
  await tab.shows("Alphabbbbb");
  const steps = [];
  while (steps.length < 9 && (await tab.undoes()) !== "Undo") {
    steps.push(await tab.undoes());
    await tab.press("⌘z");
  }
  assert.equal(steps.filter((step) => step === "Undo Ruler Change").length, 1, `one step for the one change: ${steps}`);
  assert.equal(await spacing(), 16);
  // The arrow keys go on in the field, a step each.
  await field.click();
  for (const key of ["ArrowUp", "ArrowUp", "ArrowDown", "ArrowUp"]) await tab.page.keyboard.press(key);
  assert.deepEqual([await spacing(), await field.inputValue()], [18, "18"]);
  await tab.page.keyboard.press("Escape");
  assert.equal(await spacing(), 18);
  // What is no number stays to be mended.
  await field.click();
  await field.fill("2x");
  await field.press("Enter");
  assert.deepEqual([await field.evaluate((input) => input === document.activeElement), await field.inputValue()], [true, "2x"]);
});

pageTest("a line spacing that was typed is for the paragraph that it was typed for", async (tab) => {
  await tab.type("Alpha");
  await tab.press("Enter");
  await tab.type("Bravo");
  const field = tab.page.getByLabel("Line spacing in points");
  const heights = async () => (await tab.view()).lines.map((line) => line.height);
  const typed = async (points) => {
    await field.click();
    await field.fill(points);
  };
  await typed("30");
  const [line] = (await tab.view()).lines;
  const [x, y] = await tab.page.evaluate(({ x, y }) => window.writethen.pages.toScreen(x, y), { x: line.pieces[0].x + 5, y: line.top + 8 });
  await tab.page.mouse.click(x, y);
  await becomes("not for the one that is clicked", heights, [16, 30]);
  await typed("20");
  await tab.menu("Edit", "Select All");
  await becomes("nor for all that is selected then", heights, [20, 30]);
  await tab.press("ArrowLeft", "⌘s");
  await tab.saved(() => tab.answer("Save"));
  await typed("25");
  await tab.saved(() => tab.press("⌘s"));
  assert.deepEqual([await heights(), await tab.title()], [[25, 30], "Untitled.wn – WriteThen"], "and it is saved");
});

const spaces = (tab) => tab.page.evaluate(() => window.writethen.view.lines.map((line) => line.top));
const SPACE = "Space Between Paragraphs…";

pageTest("space between paragraphs, and the highlight over it", async (tab) => {
  await tab.fill("One\nTwo\nThree");
  const [first] = await spaces(tab);
  const lines = (...tops) => becomes("where the lines are", () => spaces(tab), tops.map((top) => first + top));
  const [above, below] = [tab.field("Above, in points"), tab.field("Below, in points")];
  const told = () => Promise.all([above, below].map((field) => field.inputValue()));
  await tab.menu("Format", SPACE);
  assert.deepEqual(await told(), ["0", "0"]);
  await above.fill("6.5");
  await tab.answer("OK");
  await lines(0, 16, 39);
  assert.equal(await tab.undoes(), "Undo Ruler Change");

  // What differs is empty, and stays as it is.
  await tab.press("⌘a");
  await tab.menu("Format", SPACE);
  assert.deepEqual(await told(), ["", "0"]);
  assert.equal(await above.evaluate((input) => input === document.activeElement), true, "the first field has the keyboard");
  await below.fill("10");
  await below.press("Enter");
  await lines(0, 26, 52);
  const { highlight } = await tab.view();
  const { left } = await tab.ruler();
  assert.deepEqual(highlight.map((r) => [r.y - first, r.x, r.height]), [[0, left, 16], [16, 0, 10], [26, 0, 16], [42, 0, 10], [52, 0, 16]]);
  // The highlight as it is drawn: the desk beside the paper has no part of it.
  const drawn = () => tab.page.evaluate((y) => {
    const { view, pages } = window.writethen;
    const canvas = document.getElementById("view");
    const [x, down] = pages.toScreen(view.pages[0].width / 2, y);
    const { left, top, width } = canvas.getBoundingClientRect();
    const dots = canvas.width / width;
    return [...canvas.getContext("2d").getImageData(Math.round((x - left) * dots), Math.round((down - top) * dots), 1, 1).data.slice(0, 3)];
  }, first + 21);
  assert.notDeepEqual(await drawn(), [255, 255, 255]);

  // None within a style, as a file can have it, stays when the rest is changed.
  await tab.page.evaluate(() => window.writethen.act((s) => s.call("set_paragraph_space", -1, -1, 1)));
  await lines(0, 16, 32);
  await tab.menu("Format", SPACE);
  assert.deepEqual(await told(), ["", "10"]);
  await below.fill("9");
  await tab.answer("OK");
  assert.deepEqual(await tab.told("paragraph_space_json"), { above: null, below: 9, none: true });
  await tab.press("⌘z", "⌘z");
  await lines(0, 26, 52);
  // Nothing changed is no step.
  await tab.press("ArrowRight");
  await tab.menu("Format", SPACE);
  assert.deepEqual(await told(), ["6.5", "10"]);
  await tab.answer("OK");
  await tab.press("⌘z");
  await lines(0, 16, 32 + 7);
  await tab.press("⇧⌘z");
  await lines(0, 26, 52);

  // No more than Word has, and nothing below none.
  await tab.menu("Format", SPACE);
  await below.fill("2000");
  await tab.answer("OK");
  assert.equal(await tab.dialog.isVisible(), true);
  await tab.answer("Cancel");
  await lines(0, 26, 52);

  // Classic shows it, and has no command for it.
  await tab.look("Classic");
  await lines(0, 26, 52);
  await tab.press("⌘a");
  assert.deepEqual(await drawn(), [0, 0, 0]);
  await tab.page.locator("#menus .menu > button").filter({ hasText: /^Format$/ }).click();
  assert.equal(await tab.page.locator("#menus .open .items button").filter({ hasText: SPACE }).count(), 0);
});

pageTest("space between paragraphs in a style", async (tab) => {
  await tab.fill("One\nTwo");
  await tab.press("⌘a");
  const [first] = await spaces(tab);
  await tab.menu("Custom", "New…");
  await tab.page.locator("#styles").waitFor();
  const format = tab.page.locator("#menus .menu > button").filter({ hasText: /^Format$/ });
  await format.click();
  assert.deepEqual(await tab.page.locator("#menus .open .items button:enabled").allTextContents(), [SPACE]);
  await format.click();
  await tab.menu("Format", SPACE);
  await tab.field("Below, in points").fill("8");
  await tab.answer("OK");
  await tab.page.locator("#styles .definition").getByText("Space below = 8 pt.").waitFor();
  assert.deepEqual(await spaces(tab), [first, first + 16], "not before the style is there");
  await tab.page.locator("#styles button[type=submit]").click();
  await becomes("where the lines are", () => spaces(tab), [first, first + 24]);
  // A character style has none.
  await tab.menu("Custom", "New…", 1);
  await tab.page.locator("#styles").waitFor();
  await format.click();
  assert.equal(await tab.page.locator("#menus .open .items button:enabled").count(), 0);
});

for (const classic of [false, true]) {
  pageTest(`all of the ruler in a narrow window, ${classic ? "Classic" : "Modern"}`, async (tab) => {
    const { page } = tab;
    await page.evaluate((classic) => localStorage.setItem("writethen.preferences", JSON.stringify({ classic })), classic);
    await tab.reload();
    for (const part of await page.locator("#ruler .buttons :is(button, input, select)").all()) {
      const { x, width } = await part.boundingBox();
      assert.ok(x >= 0 && x + width <= 390, `${await part.getAttribute("title")}: ${x} to ${x + width}`);
    }
    // The ruler goes along with a page scrolled sideways.
    const lefts = () => page.evaluate(() => ["#space", "#ruler rect.paper"].map((s) => document.querySelector(s).getBoundingClientRect().left));
    await page.locator("#desk").evaluate((d) => (d.scrollLeft = 100));
    await becomes("the ruler over the page", async () => { const [page, ruler] = await lefts(); return page < 0 && Math.abs(page - ruler) < 1; }, true);
  }, { width: 390, height: 500 });
}

/** Where the ruler's buttons begin, the paper and the table's tools are, across the window; and the first page's top,
    the ruler's lower edge and the tools' top. */
const tools = (tab) => tab.page.evaluate(() => {
  const [bar, first, last, paper, table] = ["#ruler", "#ruler .buttons > :first-child", "#ruler .buttons > :last-child", "#space", "#palette"]
    .map((name) => document.querySelector(name).getBoundingClientRect());
  // The paper may stand on half a pixel, and these on the next whole one.
  const [from, beside, under] = [first.left - paper.left, table.left - paper.right, table.top - bar.bottom].map((n) => Math.round(n - 0.3) + 0);
  return { from, left: first.left, end: last.right, beside, right: table.right, bottom: table.bottom, under };
});

pageTest("on a wide screen the ruler's buttons begin over the paper, and the table's tools stand beside it", async (tab) => {
  const { page } = tab;
  const zoom = (size) => page.evaluate((size) => {
    window.writethen.pages.zoomTo(size, 0, 200);
    window.writethen.act(() => {});
  }, size);
  await tab.menu("Format", "Insert Table…");
  await tab.answer("OK");
  await page.locator("#palette").waitFor();
  for (const [width, height, sizes] of [[1366, 633, [50, 100, 200]], [1920, 950, [50, 100, 200]], [2560, 1300, [100, 200, 300]]]) {
    await page.setViewportSize({ width, height });
    for (const size of sizes) {
      await zoom(size);
      const { from, beside, under } = await tools(tab);
      assert.deepEqual([from, beside, under], [0, 10, 20], `${size} % in ${width}`);
    }
  }
  // Nothing moves while one types, also to the next page.
  const before = await tools(tab);
  await tab.type("Alpha");
  await tab.press("Tab");
  await tab.type("Bravo");
  assert.deepEqual(await tools(tab), before);

  // Where there is no room they stay in the window: with a large zoom, in a narrow window and in a low one.
  for (const [width, height, size] of [[1366, 633, 400], [1366, 633, "fit"], [640, 700, 100], [700, 700, 50], [390, 700, 100], [1366, 380, 100]]) {
    await page.setViewportSize({ width, height });
    await zoom(size);
    await becomes(`${size} in ${width} by ${height}`, async () => {
      const { left, end, right, bottom, under } = await tools(tab);
      return [left >= 9, end <= width - 9, right <= width - 15, bottom < height - 7.99, under === 20 || height < 400];
    }, Array(5).fill(true));
  }
  // And back again.
  await page.setViewportSize({ width: 1920, height: 950 });
  await zoom(100);
  await becomes("back", async () => { const { from, beside, under } = await tools(tab); return [from, beside, under]; }, [0, 10, 20]);
  await tab.menu("File", "WriteThen Preferences…");
  await tab.field("Look & Feel").selectOption({ label: "Classic" });
  await tab.answer("OK");
  const [bar, first] = await page.evaluate(() => ["#ruler", "#ruler button"].map((s) => document.querySelector(s).getBoundingClientRect().left));
  assert.equal(first - bar, 8, "in Classic they begin at the window's edge");
});

pageTest("the margins' marks have their names beside them, and the first line's is easy to take", async (tab) => {
  await tab.page.setViewportSize({ width: 1200, height: 800 });
  const names = () => tab.page.locator("#ruler .name").allTextContents();
  const held = tab.page.locator("#ruler .held");
  const { mouse } = tab.page;
  await tab.type("Alpha");
  await becomes("their names", names, ["Right margin", "Left margin", "First line"]);
  // From below the circle and beside it, as a hand comes.
  const [x, y] = await handle(tab, "First line");
  await mouse.move(x + 7, y + 4);
  await mouse.down();
  await mouse.move(x + 25, y + 4);
  await mouse.move(x + 43, y + 4);
  assert.equal(await held.textContent(), "First line 1.5");
  assert.equal(await tab.page.locator("#ruler .name").first().isVisible(), false);
  await mouse.up();
  await becomes("the first line alone", async () => { const r = await tab.ruler(); return [r.left, r.first]; }, [72, 108]);
  assert.equal(await held.count(), 0);
  // A name can be dragged as well.
  const name = await middle(tab, tab.page.locator("#ruler .name", { hasText: "Right margin" }));
  await tab.drag(name, by(name, -72));
  await becomes("the right margin", async () => (await tab.ruler()).right, 468);
  // A finger that touches a tab is told what it is, for two seconds.
  const touched = await tab.page.evaluate(() => {
    const tab = [...document.querySelectorAll("#ruler .handle")].find((g) => g.textContent.includes("Left tab"));
    const { left, top } = tab.querySelector("rect").getBoundingClientRect();
    tab.setPointerCapture = () => {};
    for (const type of ["pointerdown", "pointerup"]) {
      tab.dispatchEvent(new PointerEvent(type, { pointerType: "touch", pointerId: 5, clientX: left + 6, clientY: top + 4, bubbles: true }));
    }
    return document.querySelector("#ruler .held").textContent;
  });
  assert.equal(touched, "Left tab");
  await held.waitFor({ state: "detached" });
  // There is no room for them in a narrow window, and none in Classic.
  await tab.page.setViewportSize({ width: 500, height: 800 });
  await becomes("only what fits", async () => (await names()).includes("Right margin"), false);
  await tab.page.setViewportSize({ width: 1200, height: 800 });
  await tab.look("Classic");
  await becomes("none in Classic", names, []);
  assert.equal(await tab.page.locator("#ruler .scale").evaluate((scale) => scale.clientHeight), 30);
});
