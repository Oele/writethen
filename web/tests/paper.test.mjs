import assert from "node:assert/strict";
import { asProgram } from "./menus.mjs";
import { CHROMIUM, WEBKIT, becomes, pageTest, png } from "./page.mjs";
import { texts } from "./pdf.mjs";
import { held } from "./site.mjs";

/** Without the worker that keeps the page for later: a program has none. */
const PROGRAM = { worker: "block" };
/** Prints as in a program that prints pages for itself (web/page/host.js); `look` sees what there is for the printer. */
async function printing(tab, look) {
  const { page } = tab;
  let [asked, end] = [];
  const ended = new Promise((resolve) => (end = resolve));
  held.set("print", (question) => ((asked = question), ended));
  try {
    await tab.press("⌘p");
    await becomes("that the page prints", () => !!asked, true);
    await page.emulateMedia({ media: "print" });
    await look(asked);
  } finally {
    await page.emulateMedia({ media: null });
    end();
  }
  await page.waitForFunction(() => !document.getElementById("print").firstChild);
}
/** A page of US Letter: two of CSS's pixels are left free, or WebKit might print an empty sheet after it. */
const SHEET = [612, 790.5];
/** What is on paper: for each page what it is made of, its size in points, its words and how many pictures it has. */
const pages = ({ page }) => page.locator("#print > :not(style)").evaluateAll((all) => all.map((one) => {
  const { width, height } = one.getBoundingClientRect();
  return { is: one.localName, size: [width * 0.75, height * 0.75], text: [...one.querySelectorAll("text")].map((text) => text.textContent).join("").trim(),
    pictures: one.querySelectorAll("image").length };
}));
/** Puts a file's picture in the text, once there are so many. */
const insert = async (tab, name, content, count) => {
  await tab.choose("#insert-file", name, content);
  await becomes("the picture", async () => (await tab.view()).lines.flatMap((line) => line.pieces.filter((p) => p.graphic)).length, count);
};
/** A picture that is not for SVG: a letter, and a rectangle that inverts it. */
function inverted() {
  const words = (...list) => list.flatMap((n) => [n >> 8, n & 255]);
  const picture = [...words(0, 0, 40, 60), 0x11, 1, 0x28, ...words(30, 10), 1, 0x48, 0x33, ...words(10, 0, 40, 60), 0xff];
  return Buffer.from([...new Array(512).fill(0), ...words(picture.length + 2), ...picture]);
}
const act = ({ page }, script, given) => page.evaluate(`writethen.act((s) => (${script})(s, ${JSON.stringify(given)}))`);

pageTest("a program that prints for itself gets the text of the pages", async (tab) => {
  await asProgram(tab);
  await tab.type("One “é”  two ");
  await tab.press("⇧⌘b");
  await tab.type("Three");
  await printing(tab, async (asked) => {
    assert.deepEqual(asked, { ask: "print", width: 612, height: 792, pages: 2 });
    assert.deepEqual(await pages(tab), [
      { is: "svg", size: SHEET, text: "One “é”  two", pictures: 0 }, { is: "svg", size: SHEET, text: "Three", pictures: 0 },
    ]);
  });
}, PROGRAM);

pageTest("it looks there as on a canvas", async (tab) => {
  const { page } = tab;
  await asProgram(tab);
  await act(tab, `(s) => {
    for (const [font, size] of [["Geneva", 12], ["Times", 18], ["Courier", 10], ["Helvetica", 24]]) {
      s.say("font", font);
      s.call("size", size);
      for (let style = 0; style <= 10; style++) if (style !== 3) ["style", "style"].forEach((name, n) => s.call(name, n * style)), s.say("type", "AVATo fi ");
      s.call("style", 0);
      s.say("type", "\\r");
    }
    s.call("size", 12);
    for (let line = 20; line <= 26; line++) s.call("style", line), s.say("type", "line"), s.call("style", 0), s.say("type", " ");
    s.call("color", 56000, 0, 0);
    s.say("type", "red\\r");
    s.call("insert_line", 3, 0);
  }`);
  await insert(tab, "picture.png", png(90, 60), 2);
  await act(tab, `(s) => { s.say("key", "Right"); s.say("type", "\\r"); s.call("insert_table", 1, 3, 2); s.say("type", "Cell"); }`);
  await printing(tab, async () => {
    const [{ is, pictures }] = await pages(tab);
    assert.deepEqual([is, pictures], ["svg", 2], "the line is one too");
    const paper = page.locator("#print > :not(style)").first();
    const drawn = await paper.screenshot();
    await paper.evaluate(async (svg) => {
      const { drawPrinted } = await import("./draw.js");
      const canvas = Object.assign(document.createElement("canvas"), { width: 1632, height: 2112 });
      const c = canvas.getContext("2d");
      c.scale(1632 / 612, 1632 / 612);
      drawPrinted(c, writethen.session.json("print_json").pages[0], (id) => writethen.session.picture(id));
      svg.replaceWith(canvas);
    });
    const wanted = await paper.screenshot();
    // How light squares of 8 by 8 dots are: letters may lie half a dot elsewhere.
    const off = await page.evaluate(async (files) => {
      const [one, other] = await Promise.all(files.map(async (file) => {
        const { width, height, data } = await fetch(`data:image/png;base64,${file}`).then((r) => r.blob()).then(createImageBitmap).then((image) => {
          const c = Object.assign(document.createElement("canvas"), { width: image.width, height: image.height }).getContext("2d");
          c.drawImage(image, 0, 0);
          return c.getImageData(0, 0, image.width, image.height);
        });
        const squares = new Array((width / 8) * Math.ceil(height / 8)).fill(0);
        for (let n = 0; n < width * height; n++) {
          squares[(n / width >> 3) * (width / 8) + (n % width >> 3)] += (data[4 * n] + data[4 * n + 1] + data[4 * n + 2]) / 192;
        }
        return squares;
      }));
      return { most: Math.max(...one.map((light, n) => Math.abs(light - other[n]))), dark: other.filter((light) => light < 200).length };
    }, [drawn, wanted].map((file) => file.toString("base64")));
    assert.ok(off.dark > 1000 && off.most < 40, JSON.stringify(off));
  });
}, { ...PROGRAM, scale: 2 });

pageTest("a page that SVG might show otherwise is a picture", async (tab) => {
  await asProgram(tab);
  await tab.type("One");
  await tab.press("⇧⌘b");
  await insert(tab, "inverted", inverted(), 1);
  await printing(tab, async () => {
    assert.deepEqual((await pages(tab)).map(({ is, size }) => [is, ...size]), [["svg", ...SHEET], ["img", ...SHEET]]);
  });
}, PROGRAM);

// Only Chromium makes a PDF here.
pageTest("a browser prints text as text, each word where it belongs", async (tab) => {
  const { page } = tab;
  // The last font below comes with the page, once something asks for it, and is measured as another until then.
  await page.evaluate(() => document.fonts.load('12px "WriteThen Classic"'));
  await act(tab, `(s) => {
    s.setPageSetup({ ...s.pageSetup(), paperWidth: 842, paperHeight: 595, scale: 75 });
    s.call("ruler_align", 1, 0);
    for (const [font, size] of [["Geneva", 12], ["Times", 14], ["Courier", 9], ["Helvetica", 24], ["WriteThen Classic", 12]]) {
      s.say("font", font);
      s.call("size", size);
      for (const style of [0, 1, 2]) s.call("style", style), s.say("type", "Seven AVATo wizards mix a potion of jade for the affine king. ".repeat(3)), s.call("style", 0);
      s.say("type", "\\r");
    }
    s.call("insert", 2);
  }`);
  await insert(tab, "inverted", inverted(), 1);
  await page.evaluate(() => (window.print = () => (window.printed = true)));
  await tab.press("⌘p");
  await page.waitForFunction(() => window.printed);
  const wanted = await page.evaluate(async () => {
    const { textFont } = await import("./core.js");
    const { pages, scale } = writethen.session.json("print_json");
    const c = Object.assign(document.createElement("canvas").getContext("2d"), { fontKerning: "none", textRendering: "optimizeSpeed" });
    return pages.map(({ lines }) => lines.flatMap(({ top, baseline, pieces }) => pieces.filter((p) => p.text?.trim()).flatMap((p) => {
      c.font = textFont(p.font, p.size, p.style);
      // Each part of a piece has its own place, and how much wider its characters are laid out.
      return (p.words ?? [[0, 0, 0]]).flatMap(([from, x, spread], n, all) => {
        c.letterSpacing = `${spread}px`;
        const text = p.text.slice(from, all[n + 1]?.[0]);
        return Array.from(text.matchAll(/[^ ]+/g), ({ 0: word, index }) => (
          { word, x: ((p.x + x + c.measureText(text.slice(0, index)).width) * scale) / 100, y: ((top + baseline) * scale) / 100 }));
      });
    })));
  });
  await page.emulateMedia({ media: "print" });
  assert.deepEqual((await pages(tab)).map(({ is }) => is), [...wanted.slice(1).map(() => "svg"), "img"], "all text but for the last page");
  await page.emulateMedia({ media: null });
  const print = (pageRanges) => page.pdf({ preferCSSPageSize: true, pageRanges });
  for (const [n, words] of wanted.slice(0, -1).entries()) {
    const file = await print(`${n + 1}`);
    assert.match(file.toString("latin1"), /\/MediaBox\s*\[\s*0 0 (841|842)\.?\d* (594|595)\.?\d*\s*\]/);
    if (n === 0) assert.ok(file.includes("WriteThenClassic"), "a font that the page has loaded");
    const seen = texts(file);
    const missing = words.filter(({ x, y }) => !seen.some((there) => Math.abs(there.x - x) < 0.3 && Math.abs(there.y - y) < 0.05));
    assert.deepEqual(missing.slice(0, 3), [], `page ${n + 1}: ${missing.length} of ${words.length} words are not where they belong`);
    assert.ok(words.length > 100 || n > 0);
  }
  await assert.rejects(print(`${wanted.length + 1}`), "no page too many");
  await page.evaluate(() => window.dispatchEvent(new Event("afterprint")));
  assert.equal(await page.locator("#print > *").count(), 0);
}, { skip: !CHROMIUM });

pageTest("where the screen rounds how wide letters are, each has its place on paper", async (tab) => {
  const { page } = tab;
  const places = () => page.evaluate(async () => {
    const { Paper } = await import("./paper.js");
    const paper = Object.assign(new Paper(200, 100), { font: "10px monospace", letterSpacing: "0.5px" });
    paper.fillText("Two words", 7, 20);
    return Array.from(paper.sheet.querySelectorAll("text"), (text) => [text.textContent, text.getAttribute("x")]);
  });
  // As a browser does it for a screen with few pixels.
  await page.addInitScript(() => {
    const { measureText } = CanvasRenderingContext2D.prototype;
    if (location.hash) CanvasRenderingContext2D.prototype.measureText = function (text) {
      const { width } = measureText.call(this, text);
      return parseFloat(this.font) < 50 ? { width: 7 * text.length } : { width };
    };
  });
  await tab.reload();
  const [[one, first], [two, second]] = await places();
  assert.deepEqual([one, two, first], ["Two ", "words", "7"]);
  assert.ok(Math.abs(second - 33) < 1, `${second}`);
  await page.goto(`${page.url()}#rounded`);
  await tab.reload();
  assert.deepEqual(await places(), [["Two ", "7 14.5 22 29.5"], ["words", "37 44.5 52 59.5 67"]]);
});

pageTest("a line that only the upper of two cells has is there on paper", async (tab) => {
  // As a document of Word may have it: WriteThen's own commands give both cells the line between them.
  const dark = await tab.page.evaluate(async () => {
    const { drawPrinted } = await import("./draw.js");
    const c = new OffscreenCanvas(50, 41).getContext("2d");
    const cell = (y, rules, dotted) => ({ x: 0, y, width: 50, height: 21, fill: [65535, 65535, 65535], rules, dotted });
    const level = { x: 0, y: 20, width: 50, height: 1 };
    drawPrinted(c, { boxes: [cell(0, [level], []), cell(20, [], [])], lines: [], rules: [] }, () => null);
    return [10, 20, 30].map((y) => c.getImageData(25, y, 1, 1).data[0]);
  });
  assert.deepEqual(dark, [255, 0, 255]);
});

pageTest("Print chosen twice prints once, and what is printed stays for the printer", async (tab) => {
  await asProgram(tab);
  await tab.fill("Line\n".repeat(200));
  const asked = [];
  let end;
  held.set("print", (question) => (asked.push(question), new Promise((resolve) => (end = resolve))));
  // As with a key that is held a little too long, before the pages are there.
  await tab.page.evaluate(() => {
    const [ctrlKey, metaKey] = /Mac/.test(navigator.platform) ? [false, true] : [true, false];
    const press = () => new KeyboardEvent("keydown", { key: "p", code: "KeyP", ctrlKey, metaKey, bubbles: true, cancelable: true });
    for (let time = 0; time < 3; time++) document.getElementById("keys").dispatchEvent(press());
  });
  await becomes("that the page prints", () => asked.length, 1);
  await tab.page.waitForTimeout(500);
  assert.deepEqual([asked.length, (await pages(tab)).length], [1, 6]);
  end();
  await tab.page.waitForFunction(() => !document.getElementById("print").firstChild);
  await tab.press("⌘p");
  await becomes("that it prints again", () => asked.length, 2);
  end();
}, PROGRAM);

pageTest("a document that gives way to a new one is printed with all of its pictures", async (tab) => {
  const { page } = tab;
  for (let n = 1; n <= 6; n++) {
    await tab.choose("#insert-file", `${n}.png`, png(20, 10 * n));
    await becomes("the picture", () => tab.undoes(), "Undo Insert");
    await tab.press("ArrowRight", "⇧⌘b");
    await becomes("the page", () => tab.undoes(), "Undo Page Break");
  }
  // Opened, so that nobody has seen the last pages.
  await tab.choose("#file", "photos.wn", Buffer.from(await page.evaluate(() => [...writethen.session.save()])));
  await tab.answer("Don’t Save");
  await becomes("the title", () => tab.title(), "photos.wn – WriteThen");
  // A computer that takes its time for pictures.
  await page.evaluate(() => {
    window.print = () => (window.printed = true);
    const { decode } = SVGImageElement.prototype;
    const go = new Promise((resolve) => (window.go = resolve));
    SVGImageElement.prototype.decode = function () {
      return go.then(() => decode.call(this));
    };
  });
  await tab.press("⌘p");
  await tab.menu("File", "New");
  await tab.shows("");
  await tab.fill("Something else.\n".repeat(100));
  await page.evaluate(() => window.go());
  await page.waitForFunction(() => window.printed);
  assert.deepEqual((await pages(tab)).map(({ pictures }) => pictures), [1, 1, 1, 1, 1, 1, 0]);
  await tab.press("⌘a");
  await tab.type("next");
  await tab.shows("next");
}, { skip: WEBKIT });

// The browser prints what is there when it says so: only Chromium does that here.
pageTest("Print in the browser's own menu prints the document too", async (tab) => {
  const { page } = tab;
  await tab.type("One");
  await tab.press("⇧⌘b");
  await tab.type("Two");
  const print = (pageRanges) => page.pdf({ preferCSSPageSize: true, pageRanges });
  for (const number of ["1", "2"]) {
    const [{ x, y }, ...others] = texts(await print(number));
    assert.ok(Math.abs(x - 72) < 0.5 && y > 80 && y < 100 && !others.length, `${number}: ${x}, ${y}`);
  }
  await assert.rejects(print("3"), "no page too many");
  assert.equal(await page.locator("#print > *").count(), 0);
}, { skip: !CHROMIUM });

// iOS 27.2 leaves so much of a sheet white, whatever the page says of its margins, and printed an empty one after each page.
pageTest("on an iPhone each page has one sheet of paper", async (tab) => {
  const { page } = tab;
  await page.addInitScript(() => {
    Object.defineProperty(Navigator.prototype, "vendor", { get: () => "Apple Computer, Inc." });
    Object.defineProperty(Navigator.prototype, "maxTouchPoints", { get: () => 5 });
  });
  await page.reload();
  await tab.ready();
  await tab.fill(Array.from({ length: 100 }, (_, k) => `line ${k}`).join("\n"));
  await page.evaluate(() => window.addEventListener("beforeprint", () => {
    const style = document.querySelector("#print style");
    style.textContent = style.textContent.replace(/@page \{.*?\}/, "");
  }));
  for (const [width, height] of [[612, 792], [792, 612], [595, 842], [842, 595]]) {
    const lines = await page.evaluate(([paperWidth, paperHeight]) => {
      writethen.act((s) => s.setPageSetup({ ...s.pageSetup(), paperWidth, paperHeight }));
      return writethen.session.json("print_json").pages.map((p) => p.lines.filter((l) => l.pieces.some(({ text }) => text?.trim())).length);
    }, [width, height]);
    assert.ok(lines.length > 2);
    const [beside, above, below] = width < height ? [40.5, 47, 91] : [39, 44, 48];
    const inch = (points) => `${points / 72}in`;
    const print = (pageRanges) => page.pdf({
      width: inch(width), height: inch(height), margin: { left: inch(beside), right: inch(beside), top: inch(above), bottom: inch(below) }, pageRanges,
    });
    for (const [n, count] of lines.entries())
      assert.equal(new Set(texts(await print(`${n + 1}`)).map(({ y }) => Math.round(y))).size, count, `lines on sheet ${n + 1} of ${width} by ${height}`);
    await assert.rejects(print(`${lines.length + 1}`), "no sheet too many");
  }
}, { skip: !CHROMIUM });
