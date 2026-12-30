import assert from "node:assert/strict";
import { CHROMIUM, becomes, pageTest } from "./page.mjs";
import { texts } from "./pdf.mjs";

/** The page in a program that prints one sheet at a time (web/page/host.js). `print` prints with the key for it: `use`
    gets what the program is asked, and a function for the PDF of a sheet. */
async function inProgram(tab) {
  const { page } = tab;
  let print;
  await page.addInitScript(() => (window.writethenHost = { region: "US", kept: {}, sheet: {} }));
  await page.route("**/host/**", async (route) => {
    const what = JSON.parse(decodeURIComponent(route.request().url().split("/host/")[1]));
    if (what.ask === "print") await print(what);
    await route.fulfill(what.ask === "fonts" ? { json: [] } : { status: 204 });
  });
  await page.reload();
  await page.waitForFunction(() => window.writethen?.view);
  const sheet = async (sheet, nth, count) => {
    await page.evaluate((now) => (writethenHost.sheet = now), { sheet, nth, count });
    return page.pdf({ preferCSSPageSize: true, printBackground: true });
  };
  return {
    print: async (use) => {
      let used;
      print = (what) => (used = use(what, sheet));
      await page.keyboard.press("Control+p");
      await becomes("that the page prints", () => !!used, true);
      await used;
      await page.waitForFunction(() => !document.getElementById("print").firstChild && document.getElementById("printing").hidden);
    },
  };
}

// Only WebView2 prints so, and only Chromium makes a PDF here.
pageTest("a program prints sheets with text as text, each where it belongs", async (tab) => {
  const { print } = await inProgram(tab);
  const { page } = tab;
  await page.evaluate(() => writethen.act((s) => {
    const lines = (name) => s.say("type", `${name}${"\r".repeat(20)}low`);
    lines("One");
    s.call("insert", 2);
    lines("Two");
  }));
  for (const [paperWidth, paperHeight, scale] of [[612, 792, 100], [842, 595, 75]]) {
    await page.evaluate((setup) => writethen.act((s) => s.setPageSetup({ ...s.pageSetup(), ...setup })), { paperWidth, paperHeight, scale });
    const { pages, paper } = await page.evaluate(() => writethen.session.json("print_json"));
    await print(async (asked, sheet) => {
      const [width, height] = paper.map((length) => (length * scale) / 100);
      assert.deepEqual(asked, { ask: "print", width, height, pages: 2 });
      for (const [nth, number] of [1, 0].entries()) {
        const wanted = pages[number].lines.flatMap(({ top, baseline, pieces }) => pieces.filter(({ text }) => text?.trim())
          .map((p) => ({ x: p.x, y: top + baseline, size: p.size })));
        const seen = texts(await sheet(number, nth, 2));
        assert.equal(seen.length, wanted.length, `texts on sheet ${number}, not a picture of them, and nothing else`);
        // What takes long says so on the screen, and the next sheet does not show that.
        await page.locator("#printing").waitFor();
        assert.deepEqual(await page.locator("#printing progress").evaluate(({ value, max }) => [value, max]), [nth + 1, 2]);
        for (const [k, place] of wanted.entries()) {
          for (const what of ["x", "y", "size"]) {
            const right = (place[what] * scale) / 100;
            assert.ok(Math.abs(seen[k][what] - right) < 0.05, `sheet ${number} at ${scale} %, ${what}: ${seen[k][what]} for ${right}`);
          }
        }
      }
    });
  }
}, { skip: !CHROMIUM, worker: "block" });
