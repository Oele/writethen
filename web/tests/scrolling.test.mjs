import assert from "node:assert/strict";
import { CHROMIUM, FIREFOX, becomes, pageTest } from "./page.mjs";

const PAGE = 802; // From the top of a page to the next one's: Letter, and the band between.

pageTest("scrolling by hand, by Home and End, and back by typing", async (tab) => {
  const desk = tab.page.locator("#desk");
  /** The pages in the window, from 0, and those whose header is shown. */
  const seen = () => tab.page.evaluate((page) => {
    const { clientHeight } = document.getElementById("desk");
    const { view, pages: { top } } = window.writethen;
    const inWindow = view.pages.flatMap((p, k) => (p.y < top + clientHeight && p.y + p.height > top ? [k] : []));
    const headers = [...new Set(view.decorations.map((d) => Math.floor(d.top / page)))];
    return [inWindow, headers];
  }, PAGE);

  await tab.press("⇧⌘h");
  await tab.type("Top of page");
  await tab.press("⌘d", "⇧⌘b", "⇧⌘b", "⇧⌘b", "⇧⌘b");
  await becomes("five pages, the last ones in the window", seen, [[3, 4], [3, 4]]);
  const last = await tab.scrolled();
  await tab.scrollTo(3 * PAGE - 200);
  await becomes("scrolled by hand", seen, [[2, 3], [2, 3]]);
  await tab.press("Home");
  await becomes("Home", async () => [await tab.scrolled(), await seen()], [0, [[0], [0]]]);
  await tab.type("x"); // The insertion point is still on the last page.
  await becomes("typing", async () => [await tab.scrolled(), await seen()], [last, [[3, 4], [3, 4]]]);
  await tab.press("Home", "PageDown");
  await becomes("Page Down", async () => (await tab.scrolled()) > 0, true);
  await tab.press("End");
  await becomes("End", async () => (await seen())[0].at(-1), 4);
}, { classic: true });

pageTest("a long document: the page has the lines in the window, and all of it is there", async (tab) => {
  const desk = tab.page.locator("#desk");
  const count = 400;
  const all = Array.from({ length: count }, (_, k) => `Line ${k + 1}`);
  await tab.fill(all.join("\n"));
  /** The lines in the window that the page has, and whether each is drawn there. */
  const seen = () => tab.page.evaluate(() => {
    const [canvas, { clientHeight }] = [document.getElementById("view"), document.getElementById("desk")];
    const { view, pages: { top: above } } = window.writethen;
    const scale = canvas.width / canvas.getBoundingClientRect().width;
    const inWindow = view.lines.filter((l) => l.top >= above && l.top + l.height <= above + clientHeight);
    const isDrawn = ({ top, height, pieces: [{ x }] }) => canvas.getContext("2d")
      .getImageData(x * scale, (top - above) * scale, 40 * scale, height * scale).data.some((v, k) => k % 4 === 0 && v < 100);
    return { all: view.lines.length, texts: inWindow.map((l) => l.pieces[0].text), drawn: inWindow.every(isDrawn) };
  });
  const lines = (from, to) => all.slice(from - 1, to);
  let here = await seen();
  assert.equal(here.texts.at(-1), `Line ${count}`, "typed to the end");
  assert.ok(here.all < 160 && here.drawn, `the lines of three pages at most: ${here.all}`);
  for (const to of [0, 3000, 3700, 1500]) {
    await tab.scrollTo(to);
    await becomes(`at ${to}`, async () => (here = await seen()).drawn && here.texts.length > 20, true);
    const first = Number(here.texts[0].slice(5));
    assert.deepEqual(here.texts, lines(first, first + here.texts.length - 1), "one after another");
    assert.ok(here.all < 160, `${here.all}`);
  }
  // Selected from the first line to the last, though the window has some of it.
  await tab.press("⌘a");
  assert.equal(await tab.selected(), all.join("\n"));
  // A selection that is not in the window at all can still be copied and typed over.
  await tab.scrollTo(0);
  await becomes("the start", () => tab.scrolled(), 0);
  const { x, y } = await desk.boundingBox();
  const line = (await tab.view()).lines[0];
  const left = await tab.page.locator("#view").evaluate((v) => v.getBoundingClientRect().left);
  await tab.page.mouse.dblclick(Math.max(left, x) + line.pieces[0].x + 8, y + line.top + 8);
  await becomes("a word", () => tab.selected(), "Line");
  await tab.scrollTo(4000);
  await becomes("scrolled away", async () => (await tab.view()).highlight.length, 0);
  assert.equal(await tab.selected(), "Line");
  await tab.type("Row");
  await becomes("back at it", async () => (await tab.scrolled()) < 100, true);
  assert.equal((await tab.lines())[0], "Row 1");
});

pageTest("Go to Page…", async (tab) => {
  await tab.press("⇧⌘b", "⇧⌘b", "⇧⌘g");
  await tab.dialog.getByRole("spinbutton").fill("2");
  await tab.answer("OK");
  await becomes("the second page's top", () => tab.scrolled(), PAGE);
  assert.equal(await tab.asks(), null);
  // A title page can be page 0.
  await tab.press("⇧⌘u");
  await tab.field("Starting page number").fill("0");
  await tab.answer("OK");
  await tab.press("⇧⌘g");
  await tab.dialog.getByRole("spinbutton").fill("0");
  await tab.answer("OK");
  await becomes("the first page's top", () => tab.scrolled(), 0);
});

pageTest("a drag held still below the window, and above it", async (tab) => {
  const desk = tab.page.locator("#desk");
  const top = () => tab.scrolled();
  await tab.fill("first" + "\n".repeat(60) + "last");
  /** Where the window is with the last line at its lower edge. */
  const last = await desk.evaluate((d) => {
    const line = window.writethen.view.lines.at(-1);
    return Math.floor(line.top + line.height - d.clientHeight);
  });
  await tab.scrollTo(-20);
  await becomes("the text's start", top, 0);
  const box = await desk.boundingBox();
  const { mouse } = tab.page;
  await mouse.move(box.x + 300, box.y + 200);
  await mouse.down();
  await mouse.move(box.x + 300, box.y + box.height + 5);
  await becomes("below, the text's end without another move", async () => (await top()) >= last, true);
  // In the text, also where a slow computer has gone on to the pages' own end: the foot of the last is not.
  await mouse.move(box.x + 300, box.y + box.height / 2);
  const here = await top();
  await tab.page.waitForTimeout(200);
  assert.equal(await top(), here, "back in the window it stops");
  await mouse.up();
  // How high the menus are says whether the last line is there by then.
  assert.match(await tab.selected(), /^\n{40,}(last)?$/);

  await tab.page.waitForTimeout(500); // Not a double click.
  await mouse.down();
  await mouse.move(box.x + 300, box.y - 5);
  await becomes("above, its start", top, 0);
  await mouse.up();
  await tab.scrollTo(300);
  await becomes("scrolled by hand", top, 300);
  await tab.page.waitForTimeout(200);
  assert.equal(await top(), 300, "let go of, it stops");
  assert.match(await tab.selected(), /^first\n{40,}(last)?$/);
}, { skip: FIREFOX && "Playwright's mouse stays in the window there" });

pageTest("nothing to scroll where the window is higher than the document", async (tab) => {
  await tab.page.setViewportSize({ width: 1200, height: 1300 });
  const desk = (less) => tab.page.evaluate((less) => {
    const desk = document.getElementById("desk");
    document.body.style.height = `${innerHeight - less}px`;
    // Before the page hears of it.
    return [desk.clientHeight, desk.scrollHeight - desk.clientHeight];
  }, less);
  await becomes("the desk", async () => (await desk(0))[1], 0);
  const [high] = await desk(0);
  assert.ok(high > (await tab.view()).pages[0].height + 100);
  assert.deepEqual(await desk(100), [high - 100, 0]);
});

/** The grey above the first page and below the last, in the window. */
const grey = (tab) => tab.page.evaluate(() => {
  const { view, pages } = window.writethen;
  const desk = document.getElementById("desk");
  const { top } = desk.getBoundingClientRect();
  const bottom = top + desk.clientHeight; // Without the scroll bar.
  const [first, last] = [view.pages[0], view.pages.at(-1)];
  return [pages.toScreen(0, first.y)[1] - top, bottom - pages.toScreen(0, last.y + last.height)[1]].map(Math.round);
});

for (const [look, above, below] of [["Modern", 20, 20], ["Classic", 0, 10]]) {
  pageTest(`above the first page and below the last, ${look}`, async (tab) => {
    await tab.page.evaluate((classic) => localStorage.setItem("writethen.preferences", JSON.stringify({ classic })), look === "Classic");
    await tab.reload();
    // On a low window a new document opens with its first line near the top in Classic, as in WriteNow.
    const opens = look === "Modern" ? [0, above] : [85, -85];
    assert.deepEqual([await tab.scrolled(), (await grey(tab))[0]], opens);
    // By hand in Modern, where Home and End go to the ends of the line.
    const scroll = (key) => (look === "Classic" ? tab.press(key) : tab.scrollTo(key === "Home" ? -20 : 9999));
    await tab.press("⇧⌘b", "⇧⌘b");
    await scroll("Home");
    await becomes("Home", () => tab.scrolled(), 0);
    assert.equal((await grey(tab))[0], above);
    // The canvas has its own pixels of that: the first white one is the page's.
    const white = await tab.page.locator("#view").evaluate((canvas) => {
      const { data } = canvas.getContext("2d").getImageData(50, 0, 1, 100);
      return Array.from({ length: 100 }, (_, y) => data[4 * y + 3]).findIndex((alpha) => alpha === 255);
    });
    assert.equal(white, above);
    await scroll("End");
    await becomes("End", async () => (await grey(tab))[1], below);
    // The core hears of it a moment after the page.
    await becomes("the core's end", async () => (await tab.scrolled()) > above, true);
    const end = await tab.scrolled();
    await scroll("End");
    assert.deepEqual([await tab.scrolled(), (await grey(tab))[1]], [end, below], "it is the end");
    await tab.press("PageUp", "PageUp", "PageUp", "PageUp", "PageUp", "PageUp", "PageUp");
    await becomes("Page Up, to the start", async () => (await grey(tab))[0], above);
    // Down the page line by line, while the grey shows: the insertion point is always in the window.
    await tab.press("⌘a", "ArrowLeft");
    await tab.fill("\r".repeat(40));
    await tab.press("⌘a", "ArrowLeft");
    await scroll("Home");
    const isSeen = () => tab.page.evaluate(() => {
      const { view: { caret }, pages } = window.writethen;
      const desk = document.getElementById("desk");
      const { top } = desk.getBoundingClientRect();
      const bottom = top + desk.clientHeight;
      const [from, to] = [0, caret.height].map((down) => pages.toScreen(0, caret.y + down)[1]);
      return from >= top && to <= bottom;
    });
    for (let line = 0; line < 38; line++) {
      await tab.press("ArrowDown");
      assert.ok(await isSeen(), `line ${line + 2}`);
    }
    assert.ok((await tab.scrolled()) > 0, "further than the window is high");
  }, { height: 600 });
}

pageTest("a document opens at the top of its page in Modern, where WriteNow's window is just above the text", async (tab) => {
  /** The grey above, how far the core's window is scrolled, and whether the insertion point is in the window. */
  const opened = async () => {
    const isSeen = await tab.page.evaluate(() => {
      const { view: { caret }, pages } = window.writethen;
      const { top } = document.getElementById("desk").getBoundingClientRect();
      const [from, to] = [caret.y, caret.y + caret.height].map((y) => pages.toScreen(0, y)[1]);
      return from >= top && to <= top + document.getElementById("desk").clientHeight;
    });
    return [(await grey(tab))[0], await tab.scrolled(), isSeen];
  };
  const appearance = (classic) => tab.page.evaluate((classic) => localStorage.setItem("writethen.preferences", JSON.stringify({ classic })), classic);
  /** The document as a file of this name, with the window scrolled so far. */
  const file = async (scroll) => Buffer.from(await tab.page.evaluate((scroll) => {
    const { session } = window.writethen;
    session.call("set_scroll", scroll);
    return [...session.save()];
  }, scroll));
  const open = async (name, content) => {
    await tab.choose("#file", `${name}.wn`, content);
    await becomes("the file", () => tab.title(), `${name}.wn – WriteThen`);
  };
  assert.deepEqual(await opened(), [20, 0, true], "a new one");
  assert.equal(await tab.page.evaluate(() => window.writethen.session.call("changed")), 0, "which is no change");

  await tab.fill("Alpha\n".repeat(60));
  await tab.press("⌘a", "ArrowLeft");
  const files = [await file(85), await file(300)];
  await tab.press("⌘a", "ArrowRight");
  files.push(await file(85));
  await tab.page.evaluate(() => { window.writethen.act((s) => s.call("saved")); });
  await open("Start", files[0]);
  assert.deepEqual(await opened(), [20, 0, true], "one from WriteNow, with the insertion point at its start");
  await open("Elsewhere", files[1]);
  assert.deepEqual((await opened()).slice(1), [300, false], "one that was scrolled stays where it was");
  await open("End", files[2]);
  assert.deepEqual(await opened(), [20, 0, false], "nothing is lost of an insertion point out of the window");

  // Where the insertion point would be out of the window it goes first, until there is room.
  await tab.page.setViewportSize({ width: 1366, height: 200 });
  await open("Low", files[0]);
  assert.deepEqual((await opened()).slice(1), [85, true], "in a low window");
  await tab.page.setViewportSize({ width: 1366, height: 633 });
  await becomes("and a higher one", opened, [20, 0, true]);

  await appearance(true);
  await tab.reload();
  assert.deepEqual(await opened(), [-85, 85, true], "Classic");
  await appearance(false);
  await tab.menu("File", "WriteThen Preferences…");
  await tab.field("Look & Feel").selectOption({ label: "Modern" });
  await tab.answer("OK");
  await becomes("Modern again", opened, [20, 0, true]);
}, { width: 1366, height: 633 });

pageTest("a high window has the first page under the grey, whichever appearance is chosen then", async (tab) => {
  await tab.fill("Alpha\nBravo");
  const [above, below] = await grey(tab);
  assert.ok(above === 20 && below > 20, `${above} above and ${below} below`);
  // A click there goes to the first line, as one between two pages goes to the nearest.
  const press = async (x, y) => tab.page.mouse.click(...(await tab.page.evaluate((at) => window.writethen.pages.toScreen(...at), [x, y])));
  await press(72, -10);
  await tab.type("1");
  const [, bravo] = (await tab.view()).lines;
  await press(72, bravo.top + 5);
  await tab.type("2");
  await tab.shows("1Alpha\n2Bravo");
  for (const [look, above] of [["Classic", 0], ["Modern", 20]]) {
    await tab.menu("File", "WriteThen Preferences…");
    await tab.field("Look & Feel").selectOption({ label: look });
    await tab.answer("OK");
    await becomes(look, async () => (await grey(tab))[0], above);
  }
}, { width: 1200, height: 1100 });

/** Where the desk is scrolled to, and the insertion point's or the selection's last line on it, in dots. */
const deskIs = (tab) => tab.page.evaluate(() => {
  const { scrollTop: top, clientHeight: high, scrollHeight: all } = document.getElementById("desk");
  const { view: { caret, highlight }, pages: { zoom, start } } = window.writethen;
  const { y, height } = caret ?? highlight.at(-1);
  const [from, to] = [y, y + height].map((y) => (y - start) * zoom);
  return { top, bottom: top + high, high, from, to, zoom, grey: -start * zoom, most: all - high };
});

/** Presses a key, or types a letter: nothing moves while the line is whole in the window, and else no more than shows it
    with a little room, or takes the grey above away. Where a page goes the window goes to the new end. */
async function calmly(tab, key) {
  const was = await deskIs(tab);
  await (key.length === 1 && key !== " " ? tab.type(key) : tab.press(key));
  const now = await deskIs(tab);
  const told = `${key}: ${JSON.stringify([was, now])}`;
  const room = 8 * now.zoom + 1;
  if (was.top > now.most) assert.ok(now.most - now.top <= 1 || now.from >= now.top, told);
  else if (now.from >= was.top && now.to <= was.bottom) assert.equal(now.top, was.top, told);
  else if (now.to > was.bottom) {
    assert.ok(now.to <= now.bottom + 1 && now.top <= Math.max(now.to + room - now.high, now.grey + now.zoom + 1), told);
  } else assert.ok(now.from >= now.top - 1 && now.top >= Math.min(now.from - room, was.top), told);
  return now.top - was.top;
}

pageTest("in Modern the text goes up only when one types on below the window", async (tab) => {
  for (const [high, size, count] of [[633, "100%", 40], [633, "200%", 25], [330, "100%", 30], [330, "50%", 40], [330, "150%", 20]]) {
    const at = `at ${size} in a window of ${high}`;
    await tab.page.setViewportSize({ width: 1366, height: high });
    await tab.press("⌘a", "Backspace");
    await tab.sizes(size);
    await tab.press("⌘a", "Backspace");
    const moves = [];
    for (let k = 0; k < count; k++) moves.push(await calmly(tab, "Enter") + await calmly(tab, "a"));
    // From the first that moves it each line does so by its own height, once the grey is gone; but at a page's end the
    // next line is on the next page.
    const first = moves.findIndex((by) => by > 0);
    const line = await deskIs(tab);
    assert.ok(first > 0 && first < count - 5, `${at}: ${moves}`);
    const others = moves.slice(first + 4).filter((by) => Math.abs(by - (line.to - line.from)) > 1.01);
    assert.ok(others.length <= 1 && others.every((by) => by > 100 * line.zoom), `${at}: ${moves}`);
    // In the window one goes to and fro without moving it, and out of it by as little.
    for (const key of ["Backspace", "b", "⌘z", "⇧⌘z", "ArrowLeft", "ArrowRight", "⌘b"]) assert.equal(await calmly(tab, key), 0, `${at}: ${key}`);
    for (let k = 0; k < count; k++) await calmly(tab, "ArrowUp");
    for (let k = 0; k < count; k++) await calmly(tab, "ArrowDown");
    for (let k = 0; k < 6; k++) await calmly(tab, "Backspace");
  }
}, { width: 1366, height: 633 });

pageTest("in Modern pasting, undoing and typing after scrolling away move no further than they must", async (tab) => {
  await tab.fill(Array.from({ length: 150 }, (_, k) => `Line ${k + 1}`).join("\n"));
  await tab.press("⌘a", "⌘c");
  await tab.press("⌘End");
  const end = await deskIs(tab);
  // The pasted text's end comes in from below.
  await calmly(tab, "⌘v");
  assert.ok((await deskIs(tab)).top > end.top + 1000);
  await tab.press("⌘z");
  await becomes("back where it was", async () => (await deskIs(tab)).top, end.top);
  // From out of sight the line comes a quarter of the window down.
  for (let k = 0; k < 60; k++) await calmly(tab, "ArrowUp");
  await tab.scrollTo(300);
  await becomes("scrolled away", async () => Math.abs((await tab.scrolled()) - 300) <= 1, true);
  await tab.type("x");
  const back = await deskIs(tab);
  assert.ok(back.from > back.top && back.to < back.top + back.high / 3, `typing after that: ${JSON.stringify(back)}`);
  // What is found in the window moves nothing, what is not comes a quarter down.
  const find = async (text) => {
    await tab.press("⌘f");
    await tab.page.locator("#find input").first().fill(text);
    await tab.press("Enter");
  };
  await tab.press("⌘Home");
  await becomes("the first line", async () => { const { top, from } = await deskIs(tab); return from - top; }, 8);
  const { top } = await deskIs(tab);
  const place = async (text) => tab.page.evaluate((text) => {
    const { view, pages } = window.writethen;
    const line = view.lines.find((l) => l.pieces.map((p) => p.text).join("") === text);
    return line && (line.top - pages.top) * pages.zoom / document.getElementById("desk").clientHeight;
  }, text);
  await find("Line 12");
  await becomes("found", () => tab.selected(), "Line 12");
  assert.equal((await deskIs(tab)).top, top, "in sight");
  await tab.press("Enter");
  await becomes("the next", async () => (await tab.selected()) === "Line 12", true);
  await becomes("a quarter down", async () => { const at = await place("Line 120"); return at > 0.15 && at < 0.3; }, true);
}, { width: 1366, height: 633 });

pageTest("in Classic the text goes up from a third of the window, as WriteNow's", async (tab) => {
  for (let k = 0; k < 18; k++) await tab.press("Enter");
  const { top, from, high } = await deskIs(tab);
  assert.ok(top > 0 && Math.abs((from - top) - high / 3) < 3, `${from - top} of ${high}`);
}, { classic: true, width: 1366, height: 633 });

pageTest("a finger that scrolls leaves the insertion point where it is", async (tab) => {
  await tab.fill(Array.from({ length: 200 }, (_, k) => `line ${k}`).join("\n"));
  await tab.press("⌘Home");
  const cdp = await tab.page.context().newCDPSession(tab.page);
  await cdp.send("Emulation.setTouchEmulationEnabled", { enabled: true });
  /** Touches the start of a line, and goes from there through places as far from it. */
  const touch = async (text, ...steps) => {
    await tab.scrollTo(0);
    const place = () => tab.page.evaluate((text) => {
      const { view: { lines }, pages } = window.writethen;
      const line = lines.find(({ pieces }) => pieces[0]?.text === text);
      return line && pages.toScreen(line.pieces[0].x, line.top + 5);
    }, text);
    await becomes("the line is there", async () => !!(await place()), true);
    const [x, y] = await place();
    const send = (type, ...touchPoints) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints });
    await send("touchStart", { x, y });
    for (const [across, down] of steps) await send("touchMove", { x: x + across, y: y + down });
    await send("touchEnd");
  };
  await touch("line 10", [0, -4], [1, -20], [1, -60], [2, -120]);
  await becomes("scrolled", async () => (await tab.scrolled()) > 50, true);
  await tab.type("|");
  // At the start of the text there is nothing to scroll.
  await touch("line 10", [0, 5], [1, 20], [40, 60]);
  await tab.type("|");
  assert.deepEqual((await tab.lines()).slice(0, 2), ["||line 0", "line 1"]);
  // It chooses text and a place all the same.
  await touch("line 10", [4, 0], [20, 2], [30, 3]);
  await becomes("selected", async () => "line 10".includes((await tab.selected()) || "nothing"), true);
  await touch("line 14");
  await tab.type("|");
  assert.equal((await tab.text()).split("\n")[14], "|line 14");
  // To whom only reads, the keyboard does not come on the screen.
  const has = () => tab.page.evaluate(() => document.activeElement.id || document.activeElement.localName);
  await tab.page.evaluate(() => document.activeElement.blur());
  await touch("line 10", [0, -4], [1, -20], [1, -60], [2, -120]);
  await becomes("scrolled", async () => (await tab.scrolled()) > 50, true);
  assert.equal(await has(), "body");
  await touch("line 12");
  await becomes("the text has the keyboard", has, "keys");
}, { skip: !CHROMIUM });

// On an iPad and an iPhone that loaded the page anew, and what had just been typed was lost.
pageTest("a finger that pulls down at the top of the text pulls the page down no further", async (tab) => {
  assert.equal(await tab.page.evaluate(() => getComputedStyle(document.documentElement).overscrollBehaviorY), "none");
});

// Safari on an iPhone and an iPad sends the mouse's events after a finger's, also where the page has prevented that: the
// desk took the keyboard then, and it went from the screen at each tap in the text.
pageTest("the press of the mouse that comes after a finger's leaves the keyboard to the text", async (tab) => {
  await tab.type("Dear Ann");
  const tap = (selector) => tab.page.evaluate((selector) => {
    const element = document.querySelector(selector);
    const { left, top } = element.getBoundingClientRect();
    const at = { clientX: left + 100, clientY: top + 60, bubbles: true, cancelable: true, isPrimary: true };
    const send = (event) => element.dispatchEvent(event);
    element.setPointerCapture = () => {};
    send(new PointerEvent("pointerdown", { ...at, pointerType: "touch", button: 0, buttons: 1 }));
    send(new PointerEvent("pointerup", { ...at, pointerType: "touch", button: 0 }));
    const isPrevented = !send(new MouseEvent("mousedown", at));
    send(new MouseEvent("mouseup", at));
    send(new MouseEvent("click", at));
    return [isPrevented, document.activeElement.id];
  }, selector);
  assert.deepEqual(await tap("#view"), [true, "keys"], "in the text");
  assert.deepEqual(await tap("#desk"), [true, "keys"], "beside it");
  await tab.page.evaluate(() => document.activeElement.blur());
  assert.deepEqual(await tap("#desk"), [true, "keys"], "when it had gone");
});

pageTest("two fingers choose nothing, and one of them does again after that", async (tab) => {
  await tab.fill(Array.from({ length: 30 }, (_, k) => `line ${k}`).join("\n"));
  await tab.press("⌘Home");
  const cdp = await tab.page.context().newCDPSession(tab.page);
  await cdp.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 2 });
  const [x, y] = await tab.page.evaluate(() => {
    const { view: { lines }, pages } = window.writethen;
    return pages.toScreen(lines[4].pieces[0].x, lines[4].top + 5);
  });
  const send = (type, ...places) => cdp.send("Input.dispatchTouchEvent", { type,
    touchPoints: places.map(([across, down], id) => ({ x: x + across, y: y + down, id })) });
  /** One finger, which may choose something first, then another beside it, and both go apart. Gives what was chosen. */
  const pinch = async (across) => {
    await send("touchStart", [0, 50]);
    if (across) await send("touchMove", [across, 50]);
    const before = await tab.selected();
    await send("touchStart", [across, 50], [140, 60]);
    for (const by of [10, 30, 60]) await send("touchMove", [across + by / 2, 50 - by], [140 + by, 60 + by]);
    await send("touchEnd", [across, 50]);
    await send("touchEnd");
    return [before, await tab.selected()];
  };
  assert.deepEqual(await pinch(0), ["", ""]);
  await tab.type("|");
  assert.equal((await tab.lines())[0], "|line 0", "the insertion point stayed");
  const [before, after] = await pinch(30);
  assert.ok(before && after === before, `${JSON.stringify(before)}, then ${JSON.stringify(after)}`);
  await send("touchStart", [0, 0]);
  await send("touchMove", [20, 1]);
  await send("touchMove", [45, 2]);
  await send("touchEnd");
  await becomes("one finger alone", async () => (await tab.selected()).startsWith("line"), true);
}, { skip: !CHROMIUM });

// Chrome on a telephone scrolls the field that has the keyboard above the one on its screen, and nothing beside it: of a
// field of one pixel, only the top of the line showed.
pageTest("the field for the keys is as high as the line it is on, and no higher than what shows of that", async (tab) => {
  await tab.fill(Array.from({ length: 60 }, (_, k) => `line ${k}`).join("\n"));
  const field = () => tab.page.evaluate(() => {
    const { view: { caret }, pages } = window.writethen;
    const { top, bottom } = document.getElementById("keys").getBoundingClientRect();
    const [, y] = pages.toScreen(caret.x, caret.y);
    return [top - y, bottom - y - caret.height * pages.zoom, bottom - document.getElementById("desk").getBoundingClientRect().bottom].map(Math.round);
  });
  await tab.press("⌘Home", "ArrowDown");
  assert.deepEqual((await field()).slice(0, 2), [0, 0]);
  await tab.sizes("200%");
  assert.deepEqual((await field()).slice(0, 2), [0, 0], "at 200%");
  await tab.press("⌘End");
  await tab.scrollTo(0);
  await becomes("below the window", async () => (await field())[2], 0);
});

// Safari on an iPad and an iPhone leaves the page as high as it was: what was typed there stood behind the keys.
pageTest("the keyboard on a tablet's screen lies over no line that is typed", async (tab) => {
  await tab.fill(Array.from({ length: 58 }, (_, k) => `line ${k}`).join("\n"));
  const keyboard = (high, scrolled = 0) => tab.page.evaluate(([high, scrolled]) => {
    const all = document.documentElement.clientHeight;
    Object.defineProperty(VisualViewport.prototype, "height", { get: () => all - high, configurable: true });
    Object.defineProperty(window, "innerHeight", { get: () => all - scrolled, configurable: true });
    visualViewport.dispatchEvent(new Event("resize"));
  }, [high, scrolled]);
  /** How much room there is under the insertion point's line, and how high the desk is. */
  const room = () => tab.page.evaluate(() => {
    const { view: { caret }, pages } = window.writethen;
    return [visualViewport.height - pages.toScreen(caret.x, caret.y + caret.height)[1], document.getElementById("desk").clientHeight];
  });
  const [under, high] = await room();
  assert.ok(under > 0 && under < 300, `${under} below the line`);
  await keyboard(337);
  assert.ok((await room())[0] > -1, "when it comes");
  assert.equal((await room())[1], high - 337);
  // What is behind the keyboard's place is not for paper: an iPhone printed it over the text.
  const behind = () => tab.page.evaluate(() => getComputedStyle(document.body, "::after").display);
  assert.equal(await behind(), "block");
  await tab.page.emulateMedia({ media: "print" });
  assert.equal(await behind(), "none", "on paper");
  await tab.page.emulateMedia({ media: null });
  for (let k = 0; k < 4; k++) {
    await tab.press("Enter");
    await tab.type("more");
    assert.ok((await room())[0] > -1, `line ${k} that is typed`);
  }
  // A menu ends above it too.
  await tab.page.setViewportSize({ width: 402, height: 714 });
  await keyboard(303);
  await tab.page.locator("#menus .menu > button", { hasText: "File" }).click();
  const low = await tab.page.locator("#menus .open .items").evaluate((items) => items.getBoundingClientRect().bottom);
  assert.ok(low <= 714 - 303, `the menu goes down to ${low}`);
  await tab.press("Escape");
  // So does a dialog, and the field that is typed in shows.
  await keyboard(0);
  await tab.menu("File", "Page Setup…");
  const field = tab.dialog.getByLabel("Binding margin left");
  await field.focus();
  await keyboard(303);
  const lowest = (place) => place.evaluate((element) => element.getBoundingClientRect().bottom);
  assert.ok(await lowest(tab.dialog) <= 714 - 303, "the dialog");
  assert.ok(await lowest(field) <= 714 - 303, "its field");
  // For one low in the window Safari has the page scrolled up at that moment, and says that it is less high.
  await keyboard(0);
  await keyboard(303, 245);
  assert.ok(await lowest(tab.dialog) <= 714 - 303, "the dialog, with the page scrolled up");
  await tab.press("Escape");
  // On a telephone on its side only the text has room, until the keyboard goes.
  await tab.page.setViewportSize({ width: 750, height: 338 });
  await keyboard(280);
  assert.ok((await room())[0] > -1, "on its side");
  assert.equal((await room())[1], 338 - 280);
  await keyboard(0);
  assert.ok((await room())[1] < 338 - 60, "the menus and the ruler are back");
  // For a field low in the window Safari scrolls the page itself up, and left it there.
  await tab.page.addStyleTag({ content: "html { height: 150vh }" });
  await tab.page.evaluate(() => scrollTo(0, 38));
  await becomes("the menus are in the window again", () => tab.page.evaluate(() => scrollY), 0);
}, { width: 820, height: 1094 });

pageTest("what Find finds shows above the keyboard on a telephone's screen", async (tab) => {
  await tab.fill(Array.from({ length: 60 }, (_, k) => `line ${k}.`).join("\n"));
  await tab.press("⌘Home", "⌘f");
  // Its browser shows the lower part of the window then, with the panel, or the upper.
  for (const [offsetTop, height] of [[310, 474], [0, 330]]) {
    await tab.page.evaluate((shown) => Object.defineProperty(window, "visualViewport", { value: shown, configurable: true }), { offsetTop, height });
    for (const n of [35, 50, 14, 22, 58]) {
      await tab.page.locator("#find input").first().fill(`line ${n}.`);
      await tab.press("Enter");
      await becomes("found", () => tab.selected(), `line ${n}.`);
      const [from, to] = await tab.page.evaluate(() => {
        const { view: { highlight: [at] }, pages } = window.writethen;
        return [at.y, at.y + at.height].map((y) => Math.round(pages.toScreen(at.x, y)[1]));
      });
      assert.ok(from >= offsetTop && to <= offsetTop + height, `line ${n} from ${from} to ${to}, shown ${offsetTop} to ${offsetTop + height}`);
    }
  }
}, { width: 412, height: 784 });
