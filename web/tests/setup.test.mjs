import assert from "node:assert/strict";
import { WEBKIT, becomes, pageTest } from "./page.mjs";

const setup = (tab) => tab.page.evaluate(() => window.writethen.session.pageSetup());
const page = (tab) => tab.menu("File", "Page Setup…");
const NARROWER = "The column width is narrower than it used to be.  You may want to reduce your left and right ruler margins.";

const HARDLY = "There is hardly any room left for the text between its margins. Drag the margins on the ruler further apart, or choose fewer columns or larger paper.";

pageTest("Page Setup: paper, binding margins and heights", async (tab) => {
  await tab.type("Alpha");
  const before = await setup(tab);
  assert.deepEqual([before.paperWidth, before.paperHeight, before.wrap, before.alternate, before.fixedBands], [612, 792, 24, 0, 0]);
  await tab.press("⇧⌘u");
  assert.equal(await tab.field("Header, in.").isDisabled(), true, "the heights are off");
  await tab.field("Paper").selectOption({ label: "A4" });
  await tab.field("Binding margin left").fill("0.5");
  await tab.field("Alternate").check();
  await tab.field("Set Header/Footer Height").check();
  await tab.field("Header, in.").fill("1.5");
  await tab.field("Page wrap factor").fill("30");
  await tab.answer("OK");
  await tab.asked("Are you sure you want to change the page wrap factor?");
  await tab.answer("OK");
  // The margins went along: there is nothing to say.
  await tab.asked(null);
  await becomes("the settings", () => setup(tab), {
    ...before, paperWidth: 595, paperHeight: 842, bindingLeft: 36, alternate: 1, fixedBands: 1, header: 108, wrap: 30,
  });
  // On the screen the page is narrower by the binding margins (spec/printing.md).
  await becomes("the page in the window", async () => (await tab.view()).pages[0].width, 595 - 36);
});

pageTest("Page Setup: narrower columns, and what is told of them", async (tab) => {
  const columns = async (n) => {
    await page(tab);
    await tab.field("Columns").fill(n);
    await tab.answer("OK");
  };
  await columns("3");
  await tab.asked(HARDLY);
  await tab.answer("OK");
  await columns("1");
  await tab.asked(null);
  await tab.look("Classic");
  await columns("2");
  await tab.asked(NARROWER);
  await tab.answer("OK");
});

// Where the language and the clock are, the paper and the unit; the last has a browser that was never set.
for (const [locale, timezoneId, paper, ticks, left, right] of [
  ["en-NL", "Europe/Amsterdam", [595, 842], 5, 70, 524],
  ["en-US", "Europe/Amsterdam", [595, 842], 5, 70, 524],
  ["en-CA", "America/Toronto", [612, 792], 5, 70, 541],
  ["en-US", "Asia/Manila", [612, 792], 8, 72, 540],
]) {
  pageTest(`a new document in ${locale} and ${timezoneId}: its paper, margins and unit`, async (tab) => {
    const shown = async () => {
      const [{ paperWidth, paperHeight }, ruler] = [await setup(tab), await tab.ruler()];
      return [paperWidth, paperHeight, ruler.ticks, ruler.left, ruler.right];
    };
    assert.deepEqual(await shown(), [...paper, ticks, left, right]);
    await tab.menu("File", "New");
    assert.deepEqual(await shown(), [...paper, ticks, left, right]);
  }, { locale, timezoneId });
}

pageTest("Preferences: a unit of one's own, and the usual one again", async (tab) => {
  const unit = async (label) => {
    await tab.menu("File", "WriteThen Preferences…");
    await tab.field("Ruler increments").selectOption({ label });
    await tab.answer("OK");
  };
  const ticks = async () => (await tab.ruler()).ticks;
  await tab.look("Classic");
  assert.equal(await ticks(), 5, "another choice leaves it as it was");
  await unit("Inches");
  await becomes("inches", ticks, 8);
  await tab.reload();
  assert.equal(await ticks(), 8);
  await unit("Centimeters");
  await becomes("centimetres", ticks, 5);
  assert.equal(await tab.page.evaluate(() => JSON.parse(localStorage["writethen.preferences"]).unit), null);
  // Kept before a region counted: true is a choice, false may be none.
  for (const [centimetres, zone] of [[false, 5], [true, 5]]) {
    await tab.page.evaluate((centimetres) => localStorage.setItem("writethen.preferences", JSON.stringify({ centimetres })), centimetres);
    await tab.reload();
    assert.equal(await ticks(), zone);
  }
}, { locale: "en-NL", timezoneId: "Europe/Amsterdam" });

pageTest("Page Setup: Cancel, and a page wrap factor taken back", async (tab) => {
  const before = await setup(tab);
  await page(tab);
  await tab.field("Landscape").check();
  await tab.answer("Cancel");
  await tab.asked(null);
  await page(tab);
  await tab.field("Page wrap factor").fill("12");
  await tab.answer("OK");
  await tab.asked("Are you sure you want to change the page wrap factor?");
  await tab.answer("Cancel");
  await tab.asked(null);
  assert.deepEqual(await setup(tab), before);
});

pageTest("Preferences: straight quotation marks, and centimetres", async (tab) => {
  const straight = () => tab.dialog.getByLabel("Quotation marks");
  const unit = () => tab.dialog.getByLabel("Ruler increments");
  await tab.type('"a" ');
  await tab.menu("File", "WriteThen Preferences…");
  await straight().selectOption({ label: 'Straight: " "' });
  await unit().selectOption({ label: "Centimeters" });
  await tab.answer("OK");
  await becomes("ticks to a centimetre", async () => (await tab.ruler()).ticks, 5);
  await tab.type('"b"');
  await tab.shows('“a” "b"');
  // WriteNow's centimetre is a hair too long (D3).
  assert.equal((await tab.ruler()).number.toFixed(3), "28.367");
  await page(tab);
  assert.equal(await tab.field("Header, cm").inputValue(), "2.29");
  await tab.answer("Cancel");

  // The browser keeps them, for every document.
  await tab.reload();
  assert.equal((await tab.ruler()).ticks, 5);
  await tab.type('"c"');
  await tab.shows('"c"');
  await tab.menu("File", "WriteThen Preferences…");
  await straight().selectOption({ label: "Curly: “ ”" });
  await unit().selectOption({ label: "Inches" });
  await tab.answer("OK");
  await becomes("ticks to an inch", async () => (await tab.ruler()).ticks, 8);
});

pageTest("Page Setup: Fractional Widths, and letters drawn, clicked and printed where they are laid out", async (tab) => {
  // Every bar shows where its character stands. In WriteNow each is 7 points wide in Courier 12 (spec/layout.md).
  await tab.menu("Font", "Courier");
  await tab.type(`${"|".repeat(50)} |`);
  const own = await tab.page.evaluate(async () => (await import("./core.js")).widthOf("Courier", 12, 0, "|"));
  assert.ok(Math.abs(own - 7) > 0.1, `the font's own bar is ${own} wide`);
  /** Where the bars are drawn, from the line's start, on the page in the window or as it is printed. */
  const bars = (printed) => tab.page.evaluate(async (printed) => {
    const { drawPrinted } = await import("./draw.js");
    const { view, session } = window.writethen;
    let [canvas, line, top] = [document.getElementById("view"), view.lines[0], window.writethen.pages.top];
    const scale = printed ? 4 : devicePixelRatio;
    if (printed) {
      const [page] = session.json("print_json").pages;
      [canvas, line, top] = [new OffscreenCanvas(612 * scale, 200 * scale), page.lines.find((l) => l.pieces[0]?.text.startsWith("|")), 0];
      const c = canvas.getContext("2d");
      c.fillStyle = "white";
      c.fillRect(0, 0, canvas.width, canvas.height);
      c.scale(scale, scale);
      drawPrinted(c, page, () => null);
    }
    const [x, y] = [line.pieces[0].x, line.top + line.baseline - 4 - top];
    const { data } = canvas.getContext("2d").getImageData(x * scale, y * scale, 450 * scale, 1);
    const dark = (k) => data[4 * k + 3] > 40 && data[4 * k] < 200;
    const starts = [];
    for (let k = 1; k < 450 * scale; k++) if (dark(k) && !dark(k - 1)) starts.push(k / scale);
    return starts;
  }, printed);
  const caret = async () => { const { caret, lines } = await tab.view(); return caret.x - lines[0].pieces[0].x; };
  const click = async (x) => {
    const { lines: [line] } = await tab.view();
    const at = await tab.page.evaluate(([x, y]) => {
      const { left, top } = document.getElementById("view").getBoundingClientRect();
      return [left + x, top + y - window.writethen.pages.top];
    }, [line.pieces[0].x + x, line.top + 8]);
    await tab.page.mouse.click(...at);
  };
  const near = (seen, wanted, by, what) => assert.ok(Math.abs(seen - wanted) < by, `${what}: ${seen}, not ${wanted}`);
  const look = async (step) => {
    near(await caret(), 52 * step, 0.01, "the insertion point after the last bar");
    for (const printed of [true, false]) {
      // Not the insertion point, which stands after the last bar.
      const seen = (await bars(printed)).slice(0, 51);
      assert.equal(seen.length, 51);
      seen.forEach((x, n) => near(x - seen[0], (n < 50 ? n : 51) * step, 1.1, `bar ${n}${printed ? " on paper" : ""}`));
    }
    // A click right after a bar puts the insertion point there, and the highlight ends between two bars.
    await click(30 * step - 1);
    await becomes("30 bars before the insertion point", async () => (await caret()).toFixed(2), (30 * step).toFixed(2));
    await tab.press("Shift+ArrowRight");
    const { highlight: [chosen], lines: [line] } = await tab.view();
    near(chosen.x - line.pieces[0].x, 30 * step, 0.01, "the highlight");
    near(chosen.width, step, 0.01, "one bar of it");
    await tab.press("⌘a", "ArrowRight");
  };
  await look(7);

  await page(tab);
  assert.equal(await tab.field("Fractional Widths").isChecked(), false, "off in a new document");
  await tab.field("Fractional Widths").check();
  await tab.answer("OK");
  await becomes("the font's own widths", async () => (await caret()).toFixed(2), (52 * own).toFixed(2));
  await look(own);
  await page(tab);
  assert.equal(await tab.field("Fractional Widths").isChecked(), true);
});

/** Types "Alpha" in each of these fonts and sizes, a line each. */
const typeIn = (tab, looks) => tab.page.evaluate((looks) => window.writethen.act((s) => {
  for (const [font, size] of looks) {
    s.say("font", font);
    s.call("size", size);
    s.say("type", "Alpha\r");
  }
}), looks);
const lineHeights = (tab, count) => tab.page.evaluate((count) =>
  window.writethen.session.json("print_json").pages.flatMap((page) => page.lines).slice(0, count).map((l) => l.height), count);

// What WriteNow has in 24 points, which is a bitmap font's in most, and in 30 (spec/layout.md).
pageTest("lines of WriteNow's fonts are as high as there, whatever font stands in for them", async (tab) => {
  const heights = {
    Chicago: [30, 37], Courier: [22, 30], Geneva: [28, 37], Helvetica: [25, 30], Monaco: [30, 37],
    "New York": [26, 37], Palatino: [25, 33], Symbol: [31, 30], Times: [24, 30],
  };
  const looks = Object.keys(heights).flatMap((font) => [24, 30].map((size) => [font, size]));
  await typeIn(tab, looks);
  assert.deepEqual(await lineHeights(tab, looks.length), Object.values(heights).flat());
});

// Firefox tells how high letters are in whole pixels, each rounded up.
pageTest("lines of other fonts are as high in Firefox as elsewhere", async (tab) => {
  const looks = ["Arial", "Georgia", "Verdana"].flatMap((font) => [9, 10, 12, 14, 18, 24, 48, 100].map((size) => [font, size]));
  await typeIn(tab, looks);
  const here = await lineHeights(tab, looks.length);
  await tab.page.addInitScript(() => Object.defineProperty(navigator, "userAgent", { value: "Gecko/20100101 Firefox/159.0" }));
  await tab.menu("File", "New");
  await tab.answer("Don’t Save");
  await tab.reload();
  await typeIn(tab, looks);
  assert.deepEqual(await lineHeights(tab, looks.length), here);
}, { skip: WEBKIT }); // It rounds in a way of its own.

pageTest("New York in another font's letters, and bold ones: as wide as in WriteNow, without standing far apart", async (tab) => {
  const text = "We have been busy here. John has finished painting it.";
  await tab.page.evaluate((text) => window.writethen.act((s) => {
    for (const font of ["New York", "Times"]) for (const size of [12, 14]) for (const style of [0, 1]) {
      s.say("font", font);
      s.call("size", size);
      s.call("style", style);
      s.say("type", text + "\r");
    }
  }), text);
  const { lines } = await tab.view();
  assert.deepEqual(lines.slice(0, 8).map((l) => l.pieces.map((p) => p.text).join("")), Array(8).fill(text));
  // Another font's letters are larger, not the lines: they are as in WriteNow, 14 and 3 for New York 14 (spec/layout.md).
  assert.deepEqual(lines.slice(0, 8).map((l) => l.height), [16, 16, 17, 17, 16, 16, 16, 16]);
  const sizes = await tab.page.evaluate(async () => {
    const { textFont } = await import("./core.js");
    return ["New York", "Times"].map((font) => parseFloat(textFont(font, 100, 0)));
  });
  assert.ok(sizes[0] > 100 && sizes[0] <= 120 && sizes[1] === 100, `${sizes}`);
  // WriteNow's widths of an n and a w do not matter here: the line as a whole is as wide as its room.
  const ends = await tab.page.evaluate(async () => {
    const { drawPrinted } = await import("./draw.js");
    const [page] = window.writethen.session.json("print_json").pages;
    const canvas = new OffscreenCanvas(612 * 4, 300 * 4);
    const c = canvas.getContext("2d", { willReadFrequently: true });
    c.fillStyle = "white";
    c.fillRect(0, 0, canvas.width, canvas.height);
    c.scale(4, 4);
    drawPrinted(c, page, () => null);
    return page.lines.slice(0, 8).map((l) => {
      const { data } = c.getImageData(0, (l.top + l.baseline - 7) * 4, 612 * 4, 7 * 4);
      let last = 0;
      for (let k = 0; k < data.length; k += 4) if (data[k] < 128) last = Math.max(last, (k / 4) % (612 * 4));
      return last / 4;
    });
  });
  for (const [n, line] of lines.slice(0, 8).entries()) {
    const [{ x, font, size, style, words: [[, , spread, wide = 1]] }] = line.pieces;
    const name = `${font} ${size}${style ? " bold" : ""}`;
    assert.ok(Math.abs(spread) < 0.35, `${name}: ${spread} apart`);
    assert.ok(style ? wide >= 1 && wide <= 1.08 : wide === 1, `${name}: ${wide} times as wide`);
    if (font === "Times" && style) assert.ok(wide > 1.05, `${name}: ${wide} times as wide`);
    await tab.page.evaluate((n) => window.writethen.act((s) => {
      s.say("key", "alt+a");
      s.say("key", "Left");
      for (let k = 0; k < n; k++) s.say("key", "Down");
      s.say("key", "alt+Right");
    }), n);
    const { caret } = await tab.view();
    assert.ok(caret.x > x && Math.abs(ends[n] - caret.x) < 2, `${name}: drawn to ${ends[n]}, laid out to ${caret.x}`);
  }
});

pageTest("Ruler Reduction takes the rulers along", async (tab) => {
  const reduce = async (percent) => {
    await page(tab);
    await tab.field("Ruler reduction").fill(String(percent));
    await tab.answer("OK");
  };
  const margins = async () => {
    const { left, right } = await tab.ruler();
    return [left, right];
  };
  await tab.type("Alpha");
  await reduce(80);
  await becomes("at 80 %", margins, [90, 522]);
  await page(tab);
  assert.equal(await tab.field("Header, in.").inputValue(), "0.72", "lengths are in the longer inch");
  // WriteNow takes 25 to 400.
  await tab.field("Ruler reduction").fill("24");
  await tab.answer("OK");
  assert.equal(await tab.dialog.evaluate((box) => box.open), true, "24 is refused");
  await tab.press("Escape");
  await tab.asked(null);
  await reduce(70);
  await becomes("at 70 %", margins, [102, 510]);

  // A tab let go at 279 points lands at 276, the 43rd sixteenth of the longer inch (D3 ruler70).
  const well = await tab.page.locator("#ruler .well").first().boundingBox();
  const scale = await tab.page.locator("#ruler .scale").boundingBox();
  const zero = await tab.page.evaluate(() =>
    document.getElementById("space").getBoundingClientRect().left + window.writethen.session.json("format_json").ruler.origin);
  await tab.drag([well.x + 10, well.y + 10], [zero + 279, scale.y + 20]);
  await becomes("the tabs", async () => (await tab.ruler()).tabs.map((t) => t.at), [153, 204, 276, 612]);
});

pageTest("what is chosen in one tab counts in the others, and is not undone there", async (tab, open) => {
  const other = await open();
  await tab.menu("File", "WriteThen Preferences…");
  await tab.dialog.getByLabel("Quotation marks").selectOption({ label: 'Straight: " "' });
  await tab.answer("OK");
  await becomes("told", () => other.page.evaluate(async () => (await import("./preferences.js")).preferences().straight), true);
  await other.type('"a"');
  await other.shows('"a"');
  await other.look("Classic");
  await becomes("the look", () => tab.page.evaluate(() => document.documentElement.dataset.appearance), "classic");
  await tab.type('"b"');
  await tab.shows('"b"');
  assert.equal(await tab.page.evaluate(() => JSON.parse(localStorage["writethen.preferences"]).straight), true);
});

pageTest("what is chosen in one tab leaves the keyboard of the others where it is", async (tab, open) => {
  await tab.type("Alpha beta");
  await tab.press("⌘f");
  await tab.type("be"); // In the panel's field.
  const other = await open();
  const choose = async (label) => {
    await other.menu("File", "WriteThen Preferences…");
    await other.dialog.getByLabel("Quotation marks").selectOption({ label });
    await other.answer("OK");
    const straight = label.startsWith("Straight");
    await becomes("told", () => tab.page.evaluate(async () => (await import("./preferences.js")).preferences().straight), straight);
  };
  await choose('Straight: " "');
  await tab.type("ta");
  assert.deepEqual([await tab.text(), await tab.page.locator("#find input").first().inputValue()], ["Alpha beta", "beta"]);
  await tab.press("Escape");
  await tab.menu("File", "Print Preview");
  await tab.page.locator(".sheets canvas").waitFor();
  await choose("Curly: “ ”");
  await tab.type("x");
  assert.equal(await tab.text(), "Alpha beta", "under the preview");
});
