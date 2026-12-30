// The zoom (docs/deviations.md): how large the pages show, and nothing else.

import assert from "node:assert/strict";
import { asMac, pageMenus, pageSizes } from "./menus.mjs";
import { FIREFOX, becomes, pageTest, png } from "./page.mjs";

const SIZES = [50, 75, 100, 125, 150, 200, 300, 400];
const zoom = (tab) => tab.page.evaluate(() => Math.round(window.writethen.pages.zoom * 100));
const choose = async (tab, size) => {
  await tab.sizes(size === "fit" ? "Fit Width" : `${size}%`);
  if (size !== "fit") await becomes("the zoom", () => zoom(tab), size);
};
/** Which size is ticked in the pop-up, and which of the View menu's two commands is dimmed. */
async function marked(tab) {
  const { page } = tab;
  await page.locator("#menus .menu > button").filter({ hasText: /^View$/ }).click();
  const off = await page.locator("#menus .open .items button:disabled", { hasText: /^Zoom/ }).evaluateAll((all) =>
    all.map((b) => b.firstChild.textContent));
  await page.keyboard.press("Escape");
  return { ticked: (await pageSizes(tab)).filter((size) => size[2]).map(([size]) => size), off };
}
/** A place in the view as one in the window, and the other way round. */
const toScreen = (tab, x, y) => tab.page.evaluate((at) => window.writethen.pages.toScreen(...at), [x, y]);
const fromScreen = (tab, x, y) => tab.page.evaluate((at) => window.writethen.pages.fromScreen(...at), [x, y]);
const deskIs = (tab) => tab.page.evaluate(() => {
  const desk = document.getElementById("desk");
  const { left, top } = desk.getBoundingClientRect();
  return { left, top, right: left + desk.clientWidth, bottom: top + desk.clientHeight, scrolled: desk.scrollLeft, most: desk.scrollWidth - desk.clientWidth };
});
/** Whether all of the insertion point is in the window. */
const caretShows = (tab) => tab.page.evaluate(() => {
  const { view: { caret }, pages } = window.writethen;
  const desk = document.getElementById("desk");
  const { left, top } = desk.getBoundingClientRect();
  const [x, y] = pages.toScreen(caret.x, caret.y);
  const [, below] = pages.toScreen(caret.x, caret.y + caret.height);
  return x >= left - 1 && x < left + desk.clientWidth && y >= top - 1 && below <= top + desk.clientHeight + 1;
});

pageTest("Zoom In and Zoom Out go from one size to the next, by their keys too", async (tab) => {
  assert.equal(await zoom(tab), 100, "it starts as large as on paper");
  assert.deepEqual(await marked(tab), { ticked: ["100%"], off: [] });
  await tab.menu("View", "Zoom In");
  assert.equal(await zoom(tab), 125);
  assert.deepEqual((await marked(tab)).ticked, ["125%"]);
  await tab.menu("View", "Zoom Out");
  const seen = [];
  for (let k = 0; k < 6; k++) {
    await tab.press("⌘+");
    seen.push(await zoom(tab));
  }
  assert.deepEqual(seen, [125, 150, 200, 300, 400, 400]);
  assert.deepEqual(await marked(tab), { ticked: ["400%"], off: ["Zoom In"] });
  seen.length = 0;
  for (let k = 0; k < 8; k++) {
    await tab.press("⌘-");
    seen.push(await zoom(tab));
  }
  assert.deepEqual(seen, [300, 200, 150, 125, 100, 75, 50, 50]);
  assert.deepEqual(await marked(tab), { ticked: ["50%"], off: ["Zoom Out"] });
  assert.equal(await tab.page.locator("#said").textContent(), "50%", "a screen reader says it");
  // The sign with Shift and without, and the number pad's.
  assert.deepEqual(await pressed(tab, [["+", "Equal", true], ["=", "Equal"], ["+", "NumpadAdd"], ["-", "NumpadSubtract"], ["-", "Minus"], ["-", "Slash"]]),
    [75, 100, 125, 100, 75, 50]);
  assert.deepEqual(await pressed(tab, [["0", "Digit0"], ["+", "Equal"], ["0", "Numpad0"]]), [100, 125, 100]);
  await tab.type("Alpha");
  await tab.shows("Alpha");
  assert.equal(await tab.undoes(), "Undo Typing");
});

/** The zoom after each of these keys with Control: what it types, which it is, and whether Shift is with it. */
const pressed = (tab, keys) => tab.page.evaluate((keys) => keys.map(([key, code, shiftKey = false]) => {
  document.getElementById("keys").dispatchEvent(new KeyboardEvent("keydown", { key, code, ctrlKey: true, shiftKey, bubbles: true, cancelable: true }));
  return Math.round(window.writethen.pages.zoom * 100);
}), keys);

pageTest("in Classic the zoom has other keys, as the usual ones are WriteNow's for something else", async (tab) => {
  await tab.look("Classic");
  // On an American keyboard, a German one, a French one and Dvorak's.
  const keys = [[">", "Period"], ["<", "Comma"], [":", "Period"], [".", "Comma"], [">", "KeyE"], ["<", "Comma"], [";", "Comma"], ["<", "KeyW"]];
  assert.deepEqual(await pressed(tab, keys.map((key) => [...key, true])), [125, 100, 125, 150, 200, 150, 125, 100]);
  await tab.type("ab");
  await tab.press("⌘-");
  assert.equal(await tab.undoes(), "Undo Soft Hyphen");
  await tab.press("⌘+", "⌘0", "⌘=");
  assert.equal(await zoom(tab), 100);
  // The same keys again in Modern.
  await tab.look("Modern");
  await tab.press("⌘-");
  assert.equal(await zoom(tab), 75);
  await tab.press("⇧⌘Period");
  assert.equal(await zoom(tab), 75);
  await tab.type("c");
  assert.equal(await tab.undoes(), "Undo Typing");
  await tab.press("⌘_");
  assert.equal(await tab.undoes(), "Undo Soft Hyphen");
});

pageTest("a style that has ⌘0 keeps it", async (tab) => {
  const { page } = tab;
  await tab.sizes("125%");
  await page.evaluate(() => window.writethen.act((s) => s.call("character_style", -1)));
  await page.locator("#styles input").first().fill("Loud");
  await page.locator("#styles select").first().selectOption({ label: "Ctrl+0 (instead of Zoom to 100%)" });
  await tab.menu("Style", "Bold");
  await page.locator("#styles button").filter({ hasText: /^OK$/ }).click();
  await tab.press("⌘0");
  await tab.type("a");
  assert.equal(await zoom(tab), 125);
  assert.deepEqual(await tab.pieces((p) => `${p.text}/${p.style}`), ["a/1"]);
  assert.equal((await pageSizes(tab)).find(([size]) => size === "100%")[1], "", "and the pop-up says so");
});

pageTest("the sizes and keys on a Mac", async (tab) => {
  await asMac(tab);
  const shown = async () => {
    const items = (await pageMenus(tab)).filter(([menu]) => menu === "View");
    const last = items.slice(items.findIndex(([, , label]) => label === "Zoom In")).map(([, , label, keys]) => [label, keys]);
    return [...last, ...(await pageSizes(tab)).map(([size, keys]) => [size, keys])];
  };
  // There Shift is not in the sign when ⌘ is held.
  await tab.type("a");
  await tab.page.evaluate(() => document.getElementById("keys").dispatchEvent(
    new KeyboardEvent("keydown", { key: "-", code: "Minus", metaKey: true, shiftKey: true, bubbles: true, cancelable: true })));
  assert.equal(await tab.undoes(), "Undo Soft Hyphen");
  assert.equal(await zoom(tab), 100);
  const sizes = (own) => [...SIZES.map((n) => [`${n}%`, n === 100 ? own : ""]), ["Fit Width", ""]];
  assert.deepEqual(await shown(), [["Zoom In", "⌘+"], ["Zoom Out", "⌘-"], ...sizes("⌘0")]);
  await tab.look("Classic");
  assert.deepEqual(await shown(), [["Zoom In", "⇧⌘."], ["Zoom Out", "⇧⌘,"], ...sizes("")]);
});

pageTest("lines, pages, paper and file are the same at every zoom", async (tab) => {
  await tab.fill(Array.from({ length: 30 }, (_, k) => `${k + 1} ` + "The quick brown fox jumps over the lazy dog. ".repeat(1 + (k % 7))).join("\n"));
  await tab.press("⇧⌘n");
  await tab.type("A note.");
  await tab.press("⌘d", "⌘Home");
  /** Everything but what the window shows. */
  const all = () => tab.page.evaluate(() => {
    const { session, pages } = window.writethen;
    const lines = [];
    const { pages: sheets } = session.json("view_json");
    for (const { y } of sheets) {
      // Down to every page, as the core gives what the window has.
      pages.top = y;
      session.call("set_scroll", y);
      for (const { top, pieces } of session.json("view_json").lines) {
        const line = [top, ...pieces.map((p) => [p.x, p.text])];
        if (!lines.some((l) => l[0] === top)) lines.push(line);
      }
    }
    pages.top = 0;
    session.call("set_scroll", 0);
    return JSON.stringify([sheets, lines.sort((a, b) => a[0] - b[0]), session.json("print_json"), session.text("export", 0), session.text("export", 1),
      session.json("preview_json", 600, 500, sheets.length, 0, 0, 0, 0)]);
  });
  const before = await all();
  assert.ok(JSON.parse(before)[0].length >= 2 && JSON.parse(before)[1].length > 60, "it is long enough to say something");
  for (const size of [...SIZES, "fit"]) {
    await choose(tab, size);
    assert.ok((await all()) === before, `at ${size}`);
  }
  await tab.press("⌘z");
  assert.notEqual(await all(), before);
  assert.equal(await tab.redoes(), "Redo Typing", "and it is no step for Undo");
});

pageTest("it is no change to the document, and its file has nothing of it", async (tab) => {
  const saved = async () => (await tab.saved(() => tab.press("⌘s"))).content;
  await tab.type("Alpha");
  await tab.menu("File", "Save");
  await tab.dialog.waitFor();
  const [download] = await Promise.all([tab.page.waitForEvent("download"), tab.answer("Save")]);
  await download.path();
  // Where the window is, is in the file, and the core hears that a moment later.
  const toTop = async () => {
    await tab.scrollTo(0);
    await becomes("scrolled", () => tab.scrolled(), 0);
  };
  await toTop();
  const before = await saved();
  for (const size of [200, "fit"]) {
    await choose(tab, size);
    assert.equal(await tab.page.evaluate(() => window.writethen.session.call("changed")), 0, `at ${size}`);
    await toTop();
    assert.ok(Buffer.compare(await saved(), before) === 0, `the file at ${size}`);
  }
});

pageTest("a click lands where it is made, and the text is drawn there, at every zoom", async (tab) => {
  await tab.fill("Alpha bravo\nCharlie delta\nEcho foxtrot");
  for (const size of [50, 75, 125, 200, 400]) {
    await choose(tab, size);
    await tab.press("⌘Home", "Home");
    const { lines } = await tab.view();
    const line = lines[1];
    const [piece] = line.pieces;
    await tab.page.mouse.click(...(await toScreen(tab, piece.x + 1, line.top + line.height / 2)));
    await becomes(`the second line's start at ${size}`, async () => {
      const { caret } = await tab.view();
      return [Math.round(caret.x - piece.x), caret.y >= line.top && caret.y < line.top + line.height];
    }, [0, true]);
    // There is ink from the line's start on, and none left of it.
    const ink = await tab.page.evaluate(([x, top, height]) => {
      const { pages } = window.writethen;
      const canvas = document.getElementById("view");
      const box = canvas.getBoundingClientRect();
      const dots = canvas.width / box.width;
      const [left, up] = pages.toScreen(x, top);
      const dark = (from, across) => canvas.getContext("2d")
        .getImageData((left + from * pages.zoom - box.left) * dots, (up - box.top) * dots, across * pages.zoom * dots, height * pages.zoom * dots)
        .data.some((v, k, all) => k % 4 === 0 && v < 100 && all[k + 3] > 200);
      return [dark(-20, 18), dark(2, 20)];
    }, [piece.x, line.top, line.height]);
    assert.deepEqual(ink, [false, true], `at ${size}`);
  }
});

for (const scale of [1, 2]) {
  pageTest(`sharp: drawn dot by dot, with ${scale} to the pixel`, async (tab) => {
    await tab.menu("Format", "Insert Table…");
    await tab.answer("OK");
    await tab.press("⌘Home");
    assert.ok((await tab.view()).rules.length > 6, "a table's lines");
    for (const size of [75, 100, 125, 150, 300]) {
      await choose(tab, size);
      const { drawn, wanted, blacks, greys } = await tab.page.evaluate(() => {
        const canvas = document.getElementById("view");
        const { view, pages } = window.writethen;
        const dots = window.devicePixelRatio;
        // Down through the middle of the paper: the paper's white and the lines' black, and nothing half and half.
        const [x] = pages.toScreen(view.pages[0].width / 2, 0);
        const { data } = canvas.getContext("2d").getImageData((x - canvas.getBoundingClientRect().left) * dots, 0, 1, canvas.height);
        const column = Array.from({ length: canvas.height }, (_, y) => [data[4 * y], data[4 * y + 3]]);
        return {
          drawn: canvas.width, wanted: Math.ceil(Math.min(document.getElementById("space").clientWidth, document.getElementById("desk").clientWidth) * dots - 0.01),
          blacks: column.filter(([v, alpha]) => alpha === 255 && v === 0).length,
          // One dot that is like neither of its neighbours; a cell's own grey is higher.
          greys: column.filter(([v, alpha], y) => alpha > 0 && (alpha < 255
            || (v > 0 && v < 255 && [y - 1, y + 1].every((n) => column[n]?.[0] !== v)))).length,
        };
      });
      assert.equal(drawn, wanted, `at ${size}: as many dots as the screen has there`);
      assert.ok(blacks > 2 && greys === 0, `at ${size}: ${blacks} black dots, and ${greys} on an edge between two`);
    }
  }, { scale });
}

pageTest("the ruler stands over the page, and goes in the same steps", async (tab) => {
  await tab.type("Alpha");
  const handle = async (title) => {
    const box = await tab.page.locator("#ruler .handle").filter({ hasText: title }).locator("rect").first().boundingBox();
    return [box.x + box.width / 2, box.y + box.height / 2];
  };
  for (const [size, by] of [[50, 9], [75, 9], [150, 9], [200, -4.5]]) {
    await choose(tab, size);
    const [ruler, paper] = await tab.page.evaluate(() => [document.querySelector("#ruler rect.paper"), document.getElementById("space")].map((e) => {
      const { left, width } = e.getBoundingClientRect();
      return [left, width];
    }));
    assert.ok(ruler.every((n, k) => Math.abs(n - paper[k]) < 1.5), `${ruler} over ${paper} at ${size}`);
    const { left } = await tab.ruler();
    const [marker] = await handle("Left margin");
    const [margin] = await toScreen(tab, left, 0);
    assert.ok(Math.abs(marker - margin) < 6, `the marker at ${marker} over ${margin} at ${size}`);
    const from = await handle("Left margin");
    await tab.drag(from, [from[0] + (by * 4 * size) / 100, from[1]]);
    await becomes(`dragged as far in points at ${size}`, async () => (await tab.ruler()).left, left + by * 4);
  }
  // Numbers and lines have room at every zoom.
  for (const size of [50, 400]) {
    await choose(tab, size);
    const gaps = await tab.page.evaluate(() => {
      const xs = [...document.querySelector("#ruler .ticks").getAttribute("d").matchAll(/M([\d.-]+) /g)].map((m) => +m[1]).sort((a, b) => a - b);
      return Math.min(...xs.slice(1).map((x, k) => x - xs[k]));
    });
    assert.ok(gaps >= 3, `${gaps} pixels between two lines at ${size}`);
  }
});

pageTest("the wheel with Control: the place under the pointer stays there, over the text only", async (tab) => {
  await tab.fill(Array.from({ length: 200 }, (_, k) => `Line ${k + 1}`).join("\n"));
  await tab.scrollTo(1200);
  const { left, top, right } = await deskIs(tab);
  const { mouse, keyboard } = tab.page;
  // On a window as narrow as this the paper is wider at every zoom here; else it stays in the middle.
  const at = [(left + right) / 2 + 60, top + 200];
  const under = await fromScreen(tab, ...at);
  await mouse.move(...at);
  await keyboard.down("Control");
  const isUnder = async (what) => {
    const now = await fromScreen(tab, ...at);
    assert.ok(now.every((n, k) => Math.abs(n - under[k]) <= 3), `${what}: ${now}, not ${under}`);
  };
  for (const [turns, by] of [[6, -100], [3, 100]]) {
    for (let k = 0; k < turns; k++) {
      const before = await zoom(tab);
      await mouse.wheel(0, by);
      await becomes("larger or smaller", async () => (await zoom(tab)) !== before, true);
      await isUnder(`${by} at ${await zoom(tab)}`);
    }
  }
  const size = await zoom(tab);
  assert.ok(size > 110 && size < 200, `${size}`);
  await keyboard.up("Control");
  assert.deepEqual((await marked(tab)).ticked, [`${size}%`], "the menu has it, also when it is none of its own");
  // Without the key the wheel scrolls.
  const before = await tab.scrolled();
  await mouse.move(...at);
  await mouse.wheel(0, 120);
  await becomes("scrolled", async () => (await tab.scrolled()) > before + 30, true);
  assert.equal(await zoom(tab), size);
  // On the ruler and the menus it is the browser's own.
  const taken = await tab.page.evaluate(() => ["menus", "ruler", "desk"].map((id) =>
    !document.getElementById(id).dispatchEvent(new WheelEvent("wheel", { deltaY: 1, ctrlKey: true, bubbles: true, cancelable: true }))));
  assert.deepEqual(taken, [false, false, true]);
}, { width: 500 });

pageTest("two fingers in Safari", async (tab) => {
  await tab.fill("Alpha\n".repeat(100));
  await tab.scrollTo(900);
  const { left, top } = await deskIs(tab);
  const at = [left + 300, top + 150];
  const under = await fromScreen(tab, ...at);
  const spread = () => tab.page.evaluate(([clientX, clientY]) => {
    const tell = (type, scale) => !document.getElementById("view").dispatchEvent(
      Object.assign(new Event(type, { bubbles: true, cancelable: true }), { scale, clientX, clientY }));
    return [tell("gesturestart", 1), tell("gesturechange", 1.2), tell("gesturechange", 1.5), tell("gestureend", 1.5)];
  }, at);
  assert.deepEqual(await spread(), [true, true, true, true], "Safari does not make the whole page larger");
  assert.equal(await zoom(tab), 150);
  const now = await fromScreen(tab, ...at);
  assert.ok(now.every((n, k) => Math.abs(n - under[k]) <= 3), `${now}, not ${under}`);
  // On a dialog they do, and nothing in the page made it smaller again.
  await tab.page.evaluate(() => Object.defineProperty(VisualViewport.prototype, "scale", { get: () => 1.6 }));
  assert.deepEqual(await spread(), [false, false, false, false], "the whole page is Safari's until it is as it was");
  assert.equal(await zoom(tab), 150);
  const lets = () => tab.page.evaluate(() => getComputedStyle(document.getElementById("view")).touchAction);
  assert.equal(await lets(), "pan-y");
  await tab.page.addInitScript(() => {
    Object.defineProperty(Navigator.prototype, "vendor", { get: () => "Apple Computer, Inc." });
    Object.defineProperty(Navigator.prototype, "maxTouchPoints", { get: () => 5 });
  });
  await tab.page.reload();
  await tab.ready();
  assert.equal(await lets(), "pan-y pinch-zoom", "on an iPhone");
}, { width: 500 });

pageTest("Fit Width goes along with the window", async (tab) => {
  await choose(tab, "fit");
  const beside = async () => {
    const { left, right, most } = await deskIs(tab);
    const paper = await tab.page.evaluate(() => { const { left, right } = document.getElementById("space").getBoundingClientRect(); return [left, right]; });
    return [Math.round(paper[0] - left), Math.round(right - paper[1]), most];
  };
  const near = (all, wanted) => all.every((n, k) => Math.abs(n - wanted[k]) <= 1);
  await becomes("grey as above it", async () => near(await beside(), [20, 20, 0]), true);
  assert.deepEqual((await marked(tab)).ticked, ["Fit Width"]);
  const first = await zoom(tab);
  await tab.page.setViewportSize({ width: 1300, height: 640 });
  await becomes("a wider window", async () => near(await beside(), [20, 20, 0]) && (await zoom(tab)) > first + 20, true);
  await tab.page.setViewportSize({ width: 390, height: 640 });
  await becomes("a telephone", async () => near(await beside(), [10, 10, 0]) && (await zoom(tab)) < 65, true);
  await tab.page.setViewportSize({ width: 1000, height: 640 });
  await becomes("as at first", () => zoom(tab), first);
  await tab.press("⌘-");
  await becomes("smaller, the next of the pop-up's", () => zoom(tab), SIZES.findLast((n) => n < first));
  assert.equal((await marked(tab)).ticked[0], `${await zoom(tab)}%`, "and it follows no longer");
});

pageTest("a window that is minimized has no size in Windows, and shows the same place after that", async (tab) => {
  const { page } = tab;
  await page.evaluate(() => window.writethen.act((s) => s.say("type", "Alpha\r".repeat(200))));
  // No browser makes a page that small.
  const room = async (style, is) => {
    await page.evaluate((style) => (document.body.style.cssText = style), style);
    await becomes("the room for the pages", async () => { const { right, left } = await deskIs(tab); return right > left; }, is);
    await page.evaluate(() => new Promise((then) => requestAnimationFrame(() => setTimeout(then))));
  };
  for (const size of [100, "fit"]) {
    await choose(tab, size);
    const down = () => page.evaluate(() => Math.round(document.getElementById("desk").scrollTop));
    await page.evaluate(() => document.getElementById("desk").scrollTo(0, 1e6));
    const before = await down();
    assert.ok(before > 1000, `${before}`);
    await room("width: 0; height: 0; overflow: hidden", false);
    await room("", true);
    assert.equal(await down(), before, `at ${size}`);
  }
});

pageTest("the last choice counts for the next window and the next time", async (tab, open) => {
  await tab.type("Alpha");
  await choose(tab, 150);
  const kept = () => tab.page.evaluate(() => localStorage.getItem("writethen.zoom"));
  await becomes("kept", kept, "150");
  const other = await open();
  assert.equal(await zoom(other), 150, "another window");
  await choose(other, "fit");
  await becomes("kept", kept, '"fit"');
  assert.equal(await zoom(tab), 150, "one that is open stays as it is");
  await tab.reload();
  assert.deepEqual((await marked(tab)).ticked, ["Fit Width"]);
  for (const wrong of ["7", "\"wide\"", "{", "null", "1000", "\"150\"", "[150]"]) {
    await tab.page.evaluate((wrong) => localStorage.setItem("writethen.zoom", wrong), wrong);
    await tab.reload();
    assert.equal(await zoom(tab), 100, wrong);
  }
});

pageTest("typing and moving stay in the window at every zoom", async (tab) => {
  for (const size of [200, 400, 50]) {
    await tab.press("⌘a", "Backspace");
    await choose(tab, size);
    for (let k = 0; k < 14; k++) {
      await tab.press("Enter");
      assert.ok(await caretShows(tab), `line ${k + 2} at ${size}`);
    }
    await tab.type("The quick brown fox jumps over the lazy dog and does not mind it at all");
    await becomes(`the end of a line at ${size}`, () => caretShows(tab), true);
    await tab.press("⌘ArrowLeft");
    for (let k = 0; k < 3; k++) await tab.press("ArrowUp");
    await becomes(`back at the left at ${size}`, () => caretShows(tab), true);
    await tab.scrollTo(size === 50 ? 0 : 500);
    await becomes(`scrolled away at ${size}`, () => tab.scrolled(), size === 50 ? 0 : 500);
    await tab.type("x");
    await becomes(`typing after scrolling at ${size}`, () => caretShows(tab), true);
  }
});

pageTest("the start of a new line is in sight, and the page stays still within one", async (tab) => {
  const { page } = tab;
  await choose(tab, 200);
  const at = () => page.evaluate(() => document.getElementById("desk").scrollLeft);
  const startShows = async () => {
    const { left } = await tab.ruler();
    const [x] = await toScreen(tab, left, 0);
    return x >= (await deskIs(tab)).left;
  };
  // Typed as far as beyond the side, the page goes along by no more than what is typed.
  let before = await at();
  assert.ok(await startShows());
  for (const letter of "The quick brown fox jumps over the lazy dog, it ") {
    await tab.type(letter);
    assert.ok(await caretShows(tab), "typing");
    const now = await at();
    assert.ok(now >= before && now - before <= 40, `from ${before} to ${now}`);
    before = now;
  }
  assert.ok(!(await startShows()), "the line is wider than the window");
  // Back in the line the page stays, for as long as the insertion point shows.
  for (let k = 0; k < 5; k++) await tab.press("ArrowLeft");
  assert.equal(await at(), before);
  // A click in a line does not move it from under the hand.
  const { caret } = await tab.view();
  await page.mouse.click(...(await toScreen(tab, caret.x - 60, caret.y + 4)));
  await becomes("the click", async () => (await tab.view()).caret.x < caret.x - 30, true);
  assert.equal(await at(), before);
  await tab.press("⌘ArrowRight", "Enter");
  assert.deepEqual([await at(), await startShows(), await caretShows(tab)], [0, true, true], "a new line");
  await tab.type("Alpha bravo");
  assert.equal(await at(), 0, "where there is room for all of it the page does not move");
  // Scrolled by hand, so that the start is hidden: typing in the line leaves it, the next line does not.
  const [, second] = (await tab.view()).lines;
  const hidden = await page.evaluate((x) => {
    const desk = document.getElementById("desk");
    desk.scrollLeft = window.writethen.pages.toScreen(x, 0)[0] - desk.getBoundingClientRect().left + 20;
    return desk.scrollLeft;
  }, second.pieces[0].x);
  assert.ok(hidden > 0);
  await tab.type(" charlie");
  assert.equal(await at(), hidden);
  await tab.press("Enter");
  assert.deepEqual([await at(), await startShows()], [0, true]);
}, { width: 500 });

pageTest("larger pages show the start of the line where there is room for it", async (tab) => {
  await tab.type("The quick brown fox jumps over it");
  const shows = async () => {
    const { caret, lines } = await tab.view();
    const { left, right } = await deskIs(tab);
    const [start, end] = await Promise.all([lines[0].pieces[0].x, caret.x].map(async (x) => (await toScreen(tab, x, 0))[0]));
    return [start >= left, end < right];
  };
  for (const size of [150, 200, 100, 200]) {
    await choose(tab, size);
    assert.deepEqual(await shows(), [true, true], `at ${size} %`);
  }
  // Where there is none, the insertion point goes before.
  await choose(tab, 400);
  assert.deepEqual(await shows(), [false, true]);
  // Who reads elsewhere keeps the middle of what the window shows.
  await choose(tab, 100);
  await tab.type("\n".repeat(60));
  await tab.press("⌘Home", "⌘ArrowRight");
  const middle = () => tab.page.evaluate(() => {
    const desk = document.getElementById("desk");
    const { left } = desk.getBoundingClientRect();
    const [start, next] = [0, 1].map((x) => window.writethen.pages.toScreen(x, 0)[0]);
    return (left + desk.clientWidth / 2 - start) / (next - start);
  });
  await tab.page.evaluate(() => (document.getElementById("desk").scrollTop = 700));
  await becomes("the insertion point is out of sight", () => caretShows(tab), false);
  const before = await middle();
  await choose(tab, 200);
  assert.ok(Math.abs((await middle()) - before) < 2, `from ${before} to ${await middle()}`);
}, { width: 700 });

pageTest("a drag past the side of the window goes on there", async (tab) => {
  await tab.fill("The quick brown fox jumps over the lazy dog, and the dog does not mind it at all. ".repeat(3));
  await choose(tab, 400);
  await tab.press("⌘Home", "Home");
  await tab.page.evaluate(() => (document.getElementById("desk").scrollLeft = 0));
  const { left, right, most } = await deskIs(tab);
  assert.ok(most > 500);
  const { lines: [line] } = await tab.view();
  const from = await toScreen(tab, line.pieces[0].x + 1, line.top + 8);
  const { mouse } = tab.page;
  await mouse.move(...from);
  await mouse.down();
  await mouse.move(right + 4, from[1]);
  await becomes("to the right, held still", async () => (await deskIs(tab)).scrolled, most);
  await mouse.move(left + 300, from[1], { steps: 3 });
  const here = (await deskIs(tab)).scrolled;
  await tab.page.waitForTimeout(200);
  assert.equal((await deskIs(tab)).scrolled, here, "back in the window it stops");
  await mouse.move(left - 4, from[1]);
  await becomes("and to the left", async () => (await deskIs(tab)).scrolled, 0);
  await mouse.up();
}, { bars: true, skip: FIREFOX && "Playwright's mouse stays in the window there" }); // Without them Chromium scrolls less far than it says, by the room of one.

pageTest("a picture's handles are for the hand at every zoom", async (tab) => {
  await tab.choose("#insert-file", "red.png", png(100, 60));
  const frame = async () => (await tab.view()).chosen?.frame;
  await becomes("the picture", async () => (await tab.pieces((p) => !!p.graphic)).includes(true), true);
  const [{ graphic, x }] = (await tab.pieces((p) => p)).filter((p) => p.graphic);
  const { top, baseline } = (await tab.view()).lines[0];
  const [up, left] = graphic.frame;
  let width = 100;
  for (const size of [50, 75, 200]) {
    await choose(tab, size);
    await tab.page.waitForTimeout(450); // Not a click more.
    await tab.page.mouse.dblclick(...(await toScreen(tab, x + left + 30, top + baseline + up + 20)));
    await becomes("chosen", async () => (await frame())?.width, width);
    const { x: from, y, height } = await frame();
    // Seven pixels in from the corner, as the screen has them: in the handle, but at 50% not in the core's.
    const corner = await toScreen(tab, from + width, y + height);
    const press = size < 100 ? 7 : 4;
    const at = [corner[0] - press, corner[1] - press];
    await tab.page.mouse.move(...at);
    await becomes(`the pointer at ${size}`, () => tab.page.locator("#view").evaluate((view) => view.style.cursor), "nwse-resize");
    // A fifth larger both ways.
    await tab.drag(at, [at[0] + (width / 5) * (size / 100), at[1] + (height / 5) * (size / 100)]);
    await becomes(`scaled at ${size}`, async () => {
      const [picture] = (await tab.pieces((p) => p.graphic)).filter(Boolean);
      return Math.abs(picture.frame[3] - picture.frame[1] - width * 1.2) <= 2;
    }, true);
    await tab.press("⌘z", "ArrowRight");
    width = 100;
  }
});

// Safari itself is not here. Its WKWebViewIOS.mm (_zoomToFocusRect) goes to 16 points for a field, and no further than this.
pageTest("the fields of the page do not make it larger on an iPhone", async (tab) => {
  const scale = () => tab.page.evaluate(() => document.querySelector("meta[name=viewport]").content.split(", ").slice(1));
  assert.deepEqual(await scale(), ["initial-scale=1"], "elsewhere the user could not make it larger any more");
  await tab.page.addInitScript(() => Object.defineProperty(navigator, "platform", { value: "iPhone" }));
  await tab.reload();
  assert.deepEqual(await scale(), ["initial-scale=1", "maximum-scale=1"]);
});
