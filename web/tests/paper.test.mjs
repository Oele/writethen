import assert from "node:assert/strict";
import { asProgram } from "./menus.mjs";
import { becomes, pageTest, png } from "./page.mjs";

/** Without the worker that keeps the page for later: a program has none, and `printing` may not see what goes through it. */
const PROGRAM = { worker: "block" };
/** Prints as in a program that prints pages for itself (web/page/host.js); `look` sees what there is for the printer. */
async function printing(tab, look) {
  const { page } = tab;
  let [begin, end] = [];
  const [begun, ended] = [new Promise((resolve) => (begin = resolve)), new Promise((resolve) => (end = resolve))];
  await page.route(/%22print%22/, async (route) => {
    begin(JSON.parse(decodeURIComponent(route.request().url().split("/host/")[1])));
    await ended;
    await route.fulfill({ status: 204 });
  });
  await tab.press("⌘p");
  const asked = await begun;
  await page.emulateMedia({ media: "print" });
  try {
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
  const words = (...list) => list.flatMap((n) => [n >> 8, n & 255]);
  // A letter, and a rectangle that is inverted.
  const picture = [...words(0, 0, 40, 60), 0x11, 1, 0x28, ...words(30, 10), 1, 0x48, 0x33, ...words(10, 0, 40, 60), 0xff];
  await tab.type("One");
  await tab.press("⇧⌘b");
  await insert(tab, "inverted", Buffer.from([...new Array(512).fill(0), ...words(picture.length + 2), ...picture]), 1);
  await printing(tab, async () => {
    assert.deepEqual((await pages(tab)).map(({ is, size }) => [is, ...size]), [["svg", ...SHEET], ["img", ...SHEET]]);
  });
}, PROGRAM);
