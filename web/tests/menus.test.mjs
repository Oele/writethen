import assert from "node:assert/strict";
import { asProgram, pageMenus } from "./menus.mjs";
import { CHROMIUM, WEBKIT, becomes, pageTest } from "./page.mjs";
import { answers } from "./site.mjs";

/** The items of a menu that are dimmed, and those that are ticked. */
const read = async (tab, title) => {
  const { page } = tab;
  await page.locator("#menus .menu > button").filter({ hasText: new RegExp(`^${title}$`) }).click();
  const items = await page.locator("#menus .open .items button").evaluateAll((all) =>
    all.map((b) => ({ label: b.firstChild.textContent, off: b.disabled, ticked: b.classList.contains("checked") })));
  await page.keyboard.press("Escape");
  const of = (which) => items.filter((i) => i[which]).map((i) => i.label);
  return { off: of("off"), ticked: of("ticked") };
};

const VIEWS = ["Insert New Header", "Insert New Footer", "Insert New Footnote", "Table to Text"];
const BREAKS = ["Page Break", "Column Break", "Keep on Same Page", "Allow to Cross Page"];

// spec/menus.md, "Dimmed items" (experiment M5).
pageTest("items are dimmed where they do nothing, and so are their keys", async (tab) => {
  await tab.type("one two");
  assert.deepEqual((await read(tab, "Edit")).off, ["Redo", "Cut", "Copy", "Clear", "Change Case…"]);
  assert.deepEqual((await read(tab, "Format")).off, ["Table to Text"]);
  assert.deepEqual(await read(tab, "View"), { off: ["Header/Footer View", "Footnote View"], ticked: ["Document View"] });
  assert.deepEqual((await read(tab, "Custom")).off, ["Paste Ruler", "Paste Font-Size-Style"]);
  await tab.press("⌘1", "⌘a");
  assert.deepEqual((await read(tab, "Edit")).off, ["Redo"]);
  assert.deepEqual((await read(tab, "Custom")).off, ["Paste Font-Size-Style"]);

  await tab.press("⇧⌘h");
  await tab.type("Head");
  assert.deepEqual((await read(tab, "File")).off,
    ["Revert to Saved", "Page Setup…", "Print Preview", "Merge…", "Merge Helper", "Save As Default Document…"]);
  assert.deepEqual((await read(tab, "Format")).off, [...VIEWS, ...BREAKS]);
  assert.deepEqual(await read(tab, "View"), { off: ["Footnote View", "Go to Page…"], ticked: ["Header/Footer View"] });
  await tab.press("⇧⌘g", "⇧⌘u", "⇧⌘p");
  assert.equal(await tab.dialog.isVisible(), false, "no dialog from a dimmed item's key");
  await tab.press("⌘d", "⇧⌘g");
  assert.equal(await tab.dialog.isVisible(), true, "Go to Page… in the text");
});

pageTest("Count… counts what the view shows", async (tab) => {
  const counted = async (item) => {
    await tab.menu("Edit", item);
    const [title, words] = [await tab.dialog.locator("p").textContent(), await tab.dialog.locator("td").first().textContent()];
    await tab.answer("OK");
    return [title, words];
  };
  await tab.type("one two");
  await tab.press("⇧⌘n");
  await tab.type("three");
  assert.deepEqual(await counted("Count…"), ["In footnotes", "1"]);
  await tab.press("⌘d");
  assert.deepEqual(await counted("Count…"), ["In the entire document", "2"]);
  await tab.press("⌘a");
  assert.deepEqual(await counted("Count Selection…"), ["In the selected text", "2"]);
});

pageTest("a menu opens as the button goes down, and letting go on a command chooses it", async (tab) => {
  const { page } = tab;
  const { mouse } = page;
  const title = (name) => page.locator("#menus .menu > button").filter({ hasText: new RegExp(`^${name}$`) });
  const item = (name) => page.locator("#menus .open .items button").filter({ hasText: new RegExp(`^${name}`) });
  const open = () => page.locator("#menus .open > button").allTextContents();
  const marked = () => page.locator("#menus .under > span").allTextContents();
  const to = async (there) => {
    const { x, y, width, height } = await there.boundingBox();
    await mouse.move(x + width / 2, y + height / 2, { steps: 4 });
  };
  const style = () => tab.told("format_json");
  await tab.type("one two");
  for (const look of ["Modern", "Classic"]) {
    await tab.look(look);
    await tab.press("⌘a");
    const before = await style();
    // As far as a command, by way of another menu.
    await to(title("Edit"));
    await mouse.down();
    assert.deepEqual(await open(), ["Edit"], `${look}: before it is let go`);
    await to(title("Style"));
    assert.deepEqual(await open(), ["Style"]);
    await to(item("Bold"));
    assert.deepEqual(await marked(), ["Bold"]);
    const colour = await item("Bold").evaluate((b) => getComputedStyle(b).backgroundColor);
    assert.notEqual(colour, "rgba(0, 0, 0, 0)", "the command under the pointer is seen");
    assert.equal((await style()).style, before.style, "not before it is let go");
    await mouse.up();
    assert.deepEqual([(await style()).style, await open(), await marked()], [before.style ^ 1, [], []]);
    // What stands under a heading, where WriteNow has a submenu.
    await to(title("Style"));
    await mouse.down();
    await to(item("Double"));
    await mouse.up();
    assert.equal((await style()).underline, 2);
    // Dimmed, on a line, and beside the menu: nothing but that it closes.
    const now = JSON.stringify(await style());
    for (const there of [item("Table to Text"), page.locator("#menus .open hr").first(), page.locator("#desk")]) {
      await to(title("Format"));
      await mouse.down();
      assert.deepEqual(await open(), ["Format"]);
      await to(there);
      assert.deepEqual(await marked(), []);
      await mouse.up();
      assert.deepEqual([await open(), JSON.stringify(await style())], [[], now], `${look}: ${there}`);
    }
    // On its title it stays, for a click on a command; and a click on the title closes it.
    await title("Style").click();
    assert.deepEqual(await open(), ["Style"]);
    await item("Plain Text").click();
    assert.deepEqual([(await style()).style, await open()], [0, []]);
    await title("Style").click();
    await title("Style").click();
    assert.deepEqual(await open(), []);
    // Without the mouse, as a program that helps with reading does it.
    await title("Style").evaluate((b) => b.click());
    assert.deepEqual(await open(), ["Style"]);
    await title("Style").evaluate((b) => b.click());
    assert.deepEqual(await open(), []);
    // The text has kept the keyboard.
    await tab.press("ArrowRight");
    await tab.type("!");
  }
  assert.equal(await tab.text(), "one two!!");
});

pageTest("held at the end of a menu that is higher than the window, it goes on", async (tab) => {
  const { page } = tab;
  const { mouse } = page;
  const { x, y, height } = await page.locator("#menus .menu > button").filter({ hasText: /^Size$/ }).boundingBox();
  await mouse.move(x + 5, y + height / 2);
  await mouse.down();
  await mouse.move(x + 20, 193, { steps: 5 });
  const last = page.locator("#menus .open .items button").last();
  await becomes("the last one", () => last.evaluate((b) => Math.round(b.getBoundingClientRect().bottom) <= innerHeight), true);
  const scrolled = () => page.locator("#menus .open .items").evaluate((list) => list.scrollTop);
  assert.ok((await scrolled()) > 0);
  await mouse.move(x + 20, y + height + 6, { steps: 5 });
  await becomes("back at the first", scrolled, 0);
  await mouse.up();
}, { height: 200 });

pageTest("on a narrow window the document's name gives way before the menus take a second line", async (tab) => {
  const bar = () => tab.page.evaluate(() => {
    const [menus, one] = [document.getElementById("menus"), document.querySelector("#menus .menu")];
    return [Math.round(menus.clientHeight / one.clientHeight), document.documentElement.scrollWidth <= innerWidth];
  });
  for (const look of ["Modern", "Classic"]) {
    await tab.page.setViewportSize({ width: 900, height: 500 });
    await tab.page.locator("#pop-ups .menu:last-child > button").click();
    await tab.page.locator("#pop-ups .open .items button").getByText(look, { exact: true }).click();
    for (const [width, lines] of [[900, 1], [640, 1], [360, 2]]) {
      await tab.page.setViewportSize({ width, height: 500 });
      assert.deepEqual(await bar(), [lines, true], `${look}, ${width} wide`);
      for (const title of ["File", "Style", "Help", "100%", look]) {
        const button = tab.page.locator("#menus .menu > button").filter({ hasText: new RegExp(`^${title}$`) });
        await button.click();
        const { x, width: across } = await tab.page.locator("#menus .open .items").boundingBox();
        assert.ok(x >= 0 && x + across <= width, `${title} from ${x} to ${x + across} in ${width}`);
        await button.click();
      }
    }
  }
});

// At 150 % a window is seldom a whole number of pixels wide.
pageTest("a pop-up at the window's edge brings no scroll bars for the whole page", async (tab) => {
  const { page } = tab;
  const session = await page.context().newCDPSession(page);
  const { windowId } = await session.send("Browser.getWindowForTarget");
  const bars = () => page.evaluate(() => [innerWidth - document.documentElement.clientWidth, innerHeight - document.documentElement.clientHeight]);
  for (const width of [900, 903, 906, 909]) {
    await session.send("Browser.setWindowBounds", { windowId, bounds: { width, height: 700 } });
    // Chrome may round it to its own steps.
    await becomes("the width", async () => Math.abs((await page.evaluate(() => innerWidth)) - width) < 2, true);
    const button = page.locator("#pop-ups .menu:last-child > button");
    await button.click();
    assert.deepEqual(await bars(), [0, 0], `in a window of ${width}`);
    await button.click();
  }
}, { bars: true, dots: 1.5, skip: !CHROMIUM });

pageTest("in a program the View menu ends with the documents' windows", async (tab) => {
  const { page } = tab;
  const asked = await asProgram(tab);
  assert.equal(await tab.page.locator("#menus .name").count(), 0, "the window's own title has the document's name");
  const times = (what) => asked.filter((one) => one === what).length;
  /** What the program is asked for when `action` is done. */
  const told = async (action) => {
    const request = page.waitForRequest((r) => /%22(raise|send-behind|clean-up)%22/.test(r.url()));
    await action();
    return JSON.parse(decodeURIComponent((await request).url().split("/host/")[1]));
  };
  const views = ["Header/Footer View", "Footnote View"];
  assert.deepEqual(await read(tab, "View"), { off: [...views, "Send Window Behind"], ticked: ["Document View", "Untitled"] });
  await tab.look("Classic");
  await tab.press("⌘=");
  assert.equal(times("send-behind"), 0, "with one window its key, in Classic, does nothing either");

  // Whatever a document is called, it is none of the commands.
  const windows = [[3, "letter.wn"], [4, "Copy"], [9, "Untitled 2"]].map(([window, name]) => ({ window, name, front: window === 4 }));
  const { windows: before } = answers;
  answers.windows = { windows, cleanUp: true, sendBehind: true };
  try {
    assert.deepEqual(await read(tab, "View"), { off: views, ticked: ["Document View", "Copy"] });
    assert.deepEqual(await told(() => tab.menu("View", "Untitled 2")), { ask: "raise", window: 9 });
    assert.deepEqual(await told(() => tab.menu("View", "Copy")), { ask: "raise", window: 4 });
    assert.deepEqual(await told(() => tab.press("⌘=")), { ask: "send-behind" });
    const count = 1;
    await becomes("that was noted", () => times("send-behind"), count);
    await tab.look("Modern");
    await tab.press("⌘=");
    await becomes("the zoom in Modern", () => tab.page.evaluate(() => window.writethen.pages.zoom), 1.25);
    assert.equal(times("send-behind"), count);
    await becomes("the others leave the program alone", async () => {
      const count = times("windows");
      await tab.press("⌘b", "⌘b");
      return times("windows") - count;
    }, 0);

    await tab.menu("View", "Clean Up Windows…");
    const buttons = tab.dialog.locator(".arrangements button");
    assert.deepEqual(await buttons.evaluateAll((all) => all.map((b) => [b.title, b.querySelector("path + path") !== null])),
      [["Each title above the next", true], ["On one place", false], ["Above each other", true], ["Beside each other", true], ["Small, in rows", true]]);
    // The front window is drawn last, on the left; the other is as wide.
    assert.deepEqual(await buttons.nth(3).locator("path").evaluateAll((all) => all.map((path) => {
      const { x, y, width, height } = path.getBBox();
      return [x, y, width, height];
    })), [[22.5, 0.5, 20, 34], [0.5, 0.5, 20, 34]]);
    await tab.press("Escape");
    assert.equal(await tab.dialog.isVisible(), false);
    assert.equal(times("clean-up"), 0, "Cancel");
    await tab.menu("View", "Clean Up Windows…");
    assert.deepEqual(await told(() => buttons.nth(3).click()), { ask: "clean-up", arrangement: 3 });
    // With the keyboard.
    await tab.menu("View", "Clean Up Windows…");
    await buttons.first().focus();
    await tab.press("ArrowRight");
    assert.deepEqual(await told(() => tab.press("Enter")), { ask: "clean-up", arrangement: 1 });
  } finally {
    answers.windows = before;
  }
});

for (const [width, height] of [[1366, 633], [640, 400]]) {
  pageTest(`in a window of ${width} by ${height} a menu is as high as there is room for, and shows all of its width`, async (tab) => {
    const { page } = tab;
    for (const classic of [false, true]) {
      await page.evaluate((classic) => localStorage.setItem("writethen.preferences", JSON.stringify({ classic })), classic);
      await tab.reload();
      for (const title of ["File", "Edit", "Format", "Custom", "Font", "Size", "Style", "View"]) {
        await page.locator("#menus .menu > button").filter({ hasText: new RegExp(`^${title}$`) }).click();
        const { below, hidden, aside, cut } = await page.locator("#menus .open .items").evaluate((items) => {
          const { bottom, left } = items.getBoundingClientRect();
          const within = left + items.clientLeft + items.clientWidth;
          return {
            below: innerHeight - bottom, hidden: items.scrollHeight - items.clientHeight, aside: items.scrollWidth - items.clientWidth,
            cut: [...items.querySelectorAll("button > *")].filter((e) => e.getBoundingClientRect().right > within).length,
          };
        });
        const what = `${classic ? "Classic" : "Modern"}, ${title}`;
        assert.deepEqual([aside, cut], [0, 0], `${what}: nothing to scroll aside to, nothing cut off`);
        assert.ok(below >= 0 && (hidden === 0 || below < 8), `${what}: ${below} left below it, and ${hidden} to scroll`);
        await page.keyboard.press("Escape");
      }
    }
    // The keys bring the last one into the window.
    await tab.press("F10", "End", "ArrowLeft", "ArrowDown", "End");
    const last = page.locator("#menus .open .items button").last();
    await becomes("the last command", () => last.evaluate((b) => {
      const [item, menu] = [b, b.closest(".items")].map((e) => e.getBoundingClientRect());
      return b === document.activeElement && item.bottom <= menu.bottom && item.top >= menu.top;
    }), true);
  }, { width, height, bars: true });
}

pageTest("the page's menus show no key that the browser keeps, and the applications' show all", async (tab) => {
  const without = async () => (await pageMenus(tab)).filter(([title, , , keys]) => !keys && title !== "Font").map(([, , label]) => label);
  // docs/features.md, "WriteNow's ⌘ keys for the menus' commands".
  const kept = WEBKIT
    ? ["Open…", "Merge Helper", "Insert New Footnote", "Copy Ruler", "Paste Ruler", "Copy Font-Size-Style", "Paste Font-Size-Style", "Plain Text", "Subscript"]
    : ["Change Case…", "Insert New Footnote", "Insert Table…", "Plain Text"];
  const onPage = await without();
  assert.equal(onPage.includes("New"), true);
  await tab.menu("Style", "Plain Text"); // It works all the same.
  // Where a key comes to the page, it still does what it did.
  await tab.press("⇧⌘n");
  await becomes("the footnote", async () => (await tab.told("reading_json")).place, "Footnote 1");
  await tab.menu("File", "New");
  await tab.answer("Don’t Save");
  await asProgram(tab);
  const inProgram = await without();
  assert.deepEqual(onPage.filter((label) => !inProgram.includes(label)), ["New", ...kept].sort((a, b) => onPage.indexOf(a) - onPage.indexOf(b)));
});

pageTest("installed, the page has a window of its own and all keys", async (tab) => {
  await tab.page.addInitScript(() => {
    const asked = window.matchMedia.bind(window);
    window.matchMedia = (query) => (query === "(display-mode: standalone)" ? { matches: true } : asked(query));
  });
  await tab.reload();
  const keys = Object.fromEntries((await pageMenus(tab)).map(([, , label, keys]) => [label, keys]));
  assert.deepEqual([keys["Insert Table…"], keys["Change Case…"], keys.New].map((k) => !!k), [true, true, false]);
}, { skip: WEBKIT });
