// What was not saved comes back after a crash: the copy of a changed document, kept in the browser.

import assert from "node:assert/strict";
import { asProgram } from "./menus.mjs";
import { CHROMIUM, SAVE, WEBKIT, becomes, browserTest, crash, pageTest } from "./page.mjs";
import { held } from "./site.mjs";

/** The copies that are kept, as the page stores them: their names and formats, and whether they have `text`. */
const copies = (tab, text = "") => tab.page.evaluate((text) => new Promise((resolve, reject) => {
  const asked = indexedDB.open("writethen", 1);
  asked.onupgradeneeded = () => asked.result.createObjectStore("copies", { keyPath: "id" });
  asked.onerror = () => reject(asked.error);
  asked.onsuccess = () => {
    const all = asked.result.transaction("copies").objectStore("copies").getAll();
    const has = (bytes) => new TextDecoder("latin1").decode(bytes).includes(text);
    all.onsuccess = () => (asked.result.close(), resolve(all.result.map(({ name, format, bytes }) => [name, format, has(bytes)])));
  };
}), text);
const kept = (tab, ...names) => becomes("the copies", async () => (await copies(tab)).map(([name]) => name).sort(), names);
/** Closes a tab as a user does, who tells the browser that it may go. */
async function shut({ page }, asks = true) {
  const asked = asks && page.waitForEvent("dialog").then((dialog) => dialog.accept());
  await Promise.all([asked, page.waitForEvent("close"), page.close({ runBeforeUnload: true })]);
}
/** What else the browser keeps about copies, the first word of each. */
const words = () => Object.keys(localStorage).map((name) => name.split(".")[1]).filter((name) => name !== "look-chosen");
const marks = (tab, wanted) => becomes("the marks", () => tab.page.evaluate(words), wanted);
/** Waits for what another page of the site sees, which is none of WriteThen's. A tab that ends is not enough: the browser
    lets go of its locks a moment later, and WebKit's program that keeps localStorage hears late what the tab put there. */
async function elsewhere(tab, what, get, wanted) {
  const page = await tab.page.context().newPage();
  await page.goto(new URL("guide/index.html", tab.page.url()).href);
  await becomes(what, () => page.evaluate(get), wanted);
  await page.close();
}
/** The tabs that are gone have let go of their copies; `alive` others have theirs. */
const released = (tab, alive = 0) => elsewhere(tab, "the copies that a tab has", async () =>
  (await navigator.locks.query()).held.filter(({ name }) => name.startsWith("writethen-copy-")).length, alive);
const broughtBack = (tab, name) => becomes("the message", async () =>
  (await tab.asks())?.replace(/ at \d\d?:\d\d( [AP]M)?,/, " at TIME,") ?? null,
`“${name}” was brought back as it was at TIME, before it could be saved.`);
const changed = ({ page }) => page.evaluate(() => window.writethen.session.call("changed"));

pageTest("a crash of the tab", async (tab, open) => {
  await tab.type("Dear Ann");
  await kept(tab, "Untitled");
  // Saved in another format it is still an unsaved document.
  await tab.menu("File", "Save As…");
  await tab.dialog.getByLabel("Text", { exact: true }).check();
  await tab.saved(() => tab.answer("Save"));
  await crash(tab.page);
  await released(tab);
  // Closed without an answer it stays for the next time.
  const seen = await open();
  await broughtBack(seen, "Untitled");
  await shut(seen, false);
  await released(tab);
  const next = await open();
  await broughtBack(next, "Untitled");
  await next.answer("OK");
  await next.shows("Dear Ann");
  assert.equal(await changed(next), 1);
  // It goes on as the document of this tab, whose copy it is now.
  await next.type("e");
  await next.menu("File", "Save As…");
  await next.dialog.locator("input:not([type=radio])").fill("letter.wn");
  const { name } = await next.saved(() => next.answer("Save"));
  assert.equal(name, "letter.wn");
  await kept(next);
  await next.type("!");
  await kept(next, "letter.wn");
  await crash(next.page);
  await released(tab);
  const last = await open();
  await broughtBack(last, "letter.wn");
  await last.answer("OK");
  // Save knows its name.
  const again = await last.saved(() => last.press("⌘s"));
  assert.equal(again.name, "letter.wn");
  await kept(last);
});

pageTest("the choice of a look waits until what came back was told", async (tab, open) => {
  const look = (one) => becomes("the choice", () => one.dialog.locator(".looks input").count(), 2);
  await look(tab);
  await tab.press("Enter");
  await tab.type("Dear Bea");
  await kept(tab, "Untitled");
  await tab.page.evaluate(() => localStorage.removeItem("writethen.look-chosen"));
  await elsewhere(tab, "nothing is chosen", () => localStorage.getItem("writethen.look-chosen"), null);
  await crash(tab.page);
  await released(tab);
  const next = await open();
  await broughtBack(next, "Untitled");
  await next.answer("OK");
  await look(next);
  await next.press("Enter");
  assert.equal(await next.asks(), null);
  await next.shows("Dear Bea");
}, { chosen: false });

/** The core stops: it is asked for more room than there can be, and panics. */
const fault = ({ page }) => page.evaluate(() => {
  try { window.writethen.session.insertPict({ length: -1 }); } catch (error) { return String(error); }
});
const wentWrong = (tab, lost) => becomes("the message", async () =>
  (await tab.asks())?.replace(/ at \d\d?:\d\d( [AP]M)?\./, " at TIME.") ?? null,
`Something went wrong in WriteThen, and it cannot go on. ${lost}`);

pageTest("the core stops", async (tab) => {
  await tab.type("Dear Cy");
  await kept(tab, "Untitled");
  // Also while something else is asked.
  await tab.menu("File", "Page Setup…");
  assert.match(await fault(tab), /unreachable/i);
  await wentWrong(tab, "The document opens again as it was at TIME.");
  // Nothing is asked of it any more, though its memory would still answer.
  const again = await tab.page.evaluate(() => {
    try { return window.writethen.session.call("changed"); } catch (error) { return String(error); }
  });
  assert.match(again, /unreachable/i);
  const loaded = tab.page.waitForEvent("load");
  await tab.answer("OK");
  await loaded;
  await tab.ready();
  await broughtBack(tab, "Untitled");
  await tab.answer("OK");
  await tab.shows("Dear Cy");
  assert.equal(await changed(tab), 1);
  // What was brought back is kept too, without a change to it.
  await fault(tab);
  await wentWrong(tab, "The document opens again as it was at TIME.");
  await shut(tab, false);
});

pageTest("in a program Close and Quit still answer when the core has stopped", async (tab) => {
  const asked = await asProgram(tab);
  const times = (what) => () => asked.filter((one) => one === what).length;
  await tab.type("Dear Di");
  assert.match(await fault(tab), /unreachable/i);
  await becomes("the program is told", times("stopped"), 1);
  await tab.press("⌘w");
  await becomes("and once more by Close", times("stopped"), 2);
  await tab.press("⌘q");
  await becomes("Quit", times("quit"), 1);
});

pageTest("in a program Quit asks in each window before any closes", async (tab) => {
  const asked = await asProgram(tab);
  const closes = () => asked.filter((one) => one === "close").length;
  /** Quit's question, the button for an answer, and whether the window may close. */
  const quits = async (button) => {
    const answer = tab.page.evaluate(() => window.writethenHost.onquit());
    if (button) await tab.answer(button);
    return answer;
  };
  const close = () => tab.page.evaluate(() => window.writethenHost.onclose(true));
  assert.equal(await quits(), true, "nothing to save, no question");
  await tab.type("Dear Di");
  assert.equal(await quits("Cancel"), false);
  assert.equal(await quits("Don’t Save"), true);
  await tab.shows("Dear Di");
  assert.deepEqual([closes(), await changed(tab)], [0, 1], "it waits for the other windows");
  // Something was done since: that is asked about again, whether by the user's hand or by one of the page's commands.
  await tab.page.evaluate(() => window.writethen.act((s) => s.say("type", "!")));
  await close();
  await tab.answer("Cancel");
  await tab.shows("Dear Di!");
  assert.equal(closes(), 0);
  assert.equal(await quits("Don’t Save"), true);
  await tab.shownAnew();
  await close();
  await becomes("closed without another question", closes, 1);
  // Its own Close asks, whatever was said to Quit.
  await tab.press("⌘w");
  await tab.answer("Don’t Save");
  await becomes("closed", closes, 2);
});

pageTest("the core stops before there is a copy", async (tab) => {
  await fault(tab);
  await tab.page.setViewportSize({ width: 700, height: 500 }); // It is asked for nothing then.
  await wentWrong(tab, "What was changed since the document was last saved is lost.");
  await tab.answer("OK");
  await becomes("a new document", () => tab.page.evaluate(() => window.writethen?.session.at > 0).catch(() => false), true);
});

browserTest("a crash of the browser", async (tab, restart) => {
  await tab.type("Dear Bob");
  await kept(tab, "Untitled");
  const next = await restart();
  await broughtBack(next, "Untitled");
  await next.answer("OK");
  await next.shows("Dear Bob");
});

pageTest("while someone goes on typing", async (tab, open) => {
  const { clock } = tab.page;
  await clock.install();
  await tab.page.reload();
  await tab.ready();
  // The time that the test itself takes does not count: on a busy computer it came to more than the two seconds left.
  await clock.pauseAt(await tab.page.evaluate(() => Date.now() + 60_000));
  for (let seconds = 0; seconds < 28; seconds += 2) {
    await tab.type("a");
    await clock.runFor(2_000);
  }
  assert.deepEqual(await copies(tab), []);
  await tab.type("b");
  await clock.runFor(2_500);
  await kept(tab, "Untitled");
  await crash(tab.page);
  await released(tab);
  const next = await open();
  await next.shows("aaaaaaaaaaaaaab");
});

// There the browser asks nothing before the page goes.
pageTest("on an iPhone there is a copy sooner", async (tab) => {
  const { clock } = tab.page;
  await tab.page.addInitScript(() => {
    Object.defineProperty(Navigator.prototype, "vendor", { get: () => "Apple Computer, Inc." });
    Object.defineProperty(Navigator.prototype, "maxTouchPoints", { get: () => 5 });
  });
  await clock.install();
  await tab.page.reload();
  await tab.ready();
  await clock.pauseAt(await tab.page.evaluate(() => Date.now() + 60_000));
  await tab.type("a");
  await clock.runFor(1_100);
  await kept(tab, "Untitled");
  await tab.press("⌘z");
  await kept(tab);
  for (let k = 0; k < 11; k++) {
    await tab.type("a");
    await clock.runFor(500);
  }
  await kept(tab, "Untitled");
});

pageTest("what is brought back only goes after the usual question", async (tab, open) => {
  await tab.type("Nothing much");
  await kept(tab, "Untitled");
  await crash(tab.page);
  await released(tab);
  const next = await open();
  await broughtBack(next, "Untitled");
  assert.deepEqual(await next.dialog.locator(".buttons button").allTextContents(), ["OK"]);
  await next.answer("OK");
  await next.shows("Nothing much");
  await next.menu("File", "New");
  await next.asked(SAVE("Untitled"));
  await next.answer("Don’t Save");
  await next.shows("");
  assert.equal(await changed(next), 0);
  await kept(next);
  await next.reload();
  assert.equal(await next.asks(), null);
});

pageTest("the copy goes when nothing is unsaved", async (tab) => {
  await tab.type("One");
  await kept(tab, "Untitled");
  await tab.press("⌘z");
  await tab.shows("");
  await kept(tab);
  await tab.type("Two");
  await kept(tab, "Untitled");
  await tab.menu("File", "Open…");
  await tab.choose("#file", "note.txt", "Three");
  await tab.answer("Don’t Save");
  await tab.shows("Three");
  await kept(tab);
});

pageTest("what Undo took back has a copy again when Redo brings it back", async (tab) => {
  await tab.type("Dear");
  await kept(tab, "Untitled");
  await tab.press("⌘z");
  await tab.shows("");
  await kept(tab);
  await tab.press("⌘y");
  await tab.shows("Dear");
  await kept(tab, "Untitled");
});

pageTest("who is asked while the tab closes, and stays, has a copy all the same", async (tab, open) => {
  await tab.type("Dear Dan");
  const { page } = tab;
  await Promise.all([page.waitForEvent("dialog").then((dialog) => dialog.dismiss()), page.close({ runBeforeUnload: true })]);
  await kept(tab, "Untitled");
  await crash(page);
  await released(tab);
  const next = await open();
  await broughtBack(next, "Untitled");
  await next.answer("OK");
  await next.shows("Dear Dan");
});

pageTest("a tab that was closed does not come back", async (tab, open) => {
  await tab.type("Given up");
  await kept(tab, "Untitled");
  const next = await open();
  // The document of a tab that is open is left to it.
  assert.equal(await next.asks(), null);
  await shut(tab);
  // Only then is its mark swept up.
  await released(next);
  await next.reload();
  assert.equal(await next.asks(), null);
  await kept(next);
  await marks(next, []);
  // Nor one that is loaded anew.
  await next.type("Given up too");
  await kept(next, "Untitled");
  await next.reload();
  await next.shows("");
  await kept(next);
  assert.equal(await next.asks(), null);
});

pageTest("what was given up stays away, however long the next page takes to come", async (tab) => {
  const { page } = tab;
  await tab.type("Given up");
  await kept(tab, "Untitled");
  // Until then the page goes on in Chrome and Firefox, and shows its document anew when something was fetched, or has
  // another size. WebKit's stands still.
  let come;
  const drawn = new Promise((resolve) => (come = resolve));
  held.set("guide/index.html", () => come(true));
  held.set("index.html", () => Promise.race([drawn, new Promise((resolve) => setTimeout(resolve, WEBKIT ? 500 : 15_000))]).then(() => {}));
  await page.evaluate(() => window.addEventListener("beforeunload", () => {
    const { view } = window.writethen;
    const look = setInterval(() => {
      document.getElementById("desk").style.width = "500px";
      if (window.writethen.view === view) return;
      clearInterval(look);
      fetch("guide/index.html");
    }, 50);
  }));
  await tab.reload();
  if (!WEBKIT) assert.equal(await Promise.race([drawn, false]), true, "it was shown anew");
  await tab.shows("");
  assert.equal(await tab.asks(), null);
  await kept(tab);
}, { worker: "block" });

pageTest("who stayed and goes on writing has a copy when the page goes without a question", async (tab) => {
  const { page } = tab;
  await tab.type("Dear");
  await kept(tab, "Untitled");
  // As it is told on a telephone.
  const goes = () => page.evaluate(() => {
    window.dispatchEvent(new PageTransitionEvent("pagehide", { persisted: true }));
    return Object.keys(localStorage).filter((name) => name.startsWith("writethen.closed.")).length;
  });
  await Promise.all([page.waitForEvent("dialog").then((dialog) => dialog.dismiss()), page.close({ runBeforeUnload: true })]);
  await tab.type(" Eve");
  await tab.shows("Dear Eve");
  assert.equal(await goes(), 0);
});

pageTest("several tabs, each with its own", async (tab, open) => {
  const second = await open();
  const alive = await open();
  for (const [k, one] of [tab, second, alive].entries()) {
    await one.page.bringToFront();
    await one.type(`Number ${k + 1}`);
    await becomes("the copies", async () => (await copies(one)).length, k + 1);
  }
  await crash(tab.page);
  await crash(second.page);
  await released(tab, 1);
  const next = await open();
  await broughtBack(next, "Untitled");
  // The newest first, and the other in a tab of its own.
  const [popup] = await Promise.all([next.page.context().waitForEvent("page"), next.answer("OK")]);
  await next.shows("Number 2");
  const other = open.tab(popup);
  await other.ready();
  await broughtBack(other, "Untitled");
  await other.answer("OK");
  await other.shows("Number 1");
  await alive.shows("Number 3");
  assert.equal(await alive.asks(), null);
  assert.equal((await copies(alive)).length, 3);
  assert.equal(alive.page.context().pages().filter((page) => !page.isClosed()).length, 5);
});

pageTest("a copy of another version stays as it is", async (tab, open) => {
  await tab.page.evaluate(() => new Promise((resolve) => {
    const asked = indexedDB.open("writethen", 1);
    asked.onsuccess = () => {
      const work = asked.result.transaction("copies", "readwrite");
      work.objectStore("copies").put({ id: "later", format: 9, name: "Plan", when: Date.now(), pages: [] });
      work.oncomplete = () => (asked.result.close(), resolve());
    };
  }));
  await tab.type("Mine");
  await becomes("the copies", async () => (await copies(tab)).length, 2);
  await crash(tab.page);
  await released(tab);
  const next = await open();
  // What it can read first, and the other when there is nothing else to show.
  await broughtBack(next, "Untitled");
  await next.answer("OK");
  await next.menu("File", "New");
  await next.asked(SAVE("Untitled"));
  await next.answer("Don’t Save");
  await kept(next, "Plan");
  await next.page.reload();
  await next.ready();
  const strange = "A copy of “Plan” was kept by another version of WriteThen, and this one cannot read it.";
  await next.asked(strange);
  await next.shownAnew();
  await next.answer("OK");
  await kept(next, "Plan");
  await next.type("Another");
  await kept(next, "Plan", "Untitled");
  await next.press("⌘z");
  await becomes("the copies", () => copies(next), [["Plan", 9, true]]);
  await next.page.reload();
  await next.ready();
  await next.asked(strange);
  await next.answer("Discard");
  await kept(next);
});

for (const [what, without] of [
  ["without a database", () => Object.defineProperty(window, "indexedDB", { value: { open() { throw new DOMException("No", "SecurityError"); } } })],
  ["without locks", () => Object.defineProperty(navigator, "locks", { value: undefined })],
  ["on a full disk", () => { IDBObjectStore.prototype.put = () => { throw new DOMException("Full", "QuotaExceededError"); }; }],
]) {
  pageTest(what, async (tab) => {
    await tab.page.addInitScript(without);
    await tab.page.reload();
    await tab.ready();
    await tab.type("Always");
    await new Promise((resolve) => setTimeout(resolve, 4_000));
    assert.equal(await tab.asks(), null);
    await tab.press("⌘z");
    await tab.shows("");
  });
}

pageTest("a document that stops the page", async (tab, open) => {
  await tab.type("Trouble");
  // A slow computer makes one already while this is typed.
  await becomes("the copy of all of it", async () => (await copies(tab, "Trouble")).map(([, , all]) => all), [true]);
  await crash(tab.page);
  await released(tab);
  // The page dies while it shows the document.
  const dying = await tab.page.context().newPage();
  await dying.addInitScript(() => {
    const put = CanvasRenderingContext2D.prototype.fillText;
    CanvasRenderingContext2D.prototype.fillText = function (text, ...at) {
      // Where the browser rounds how wide letters are, each is drawn by itself.
      if (text.startsWith("T")) throw new Error("no more");
      return put.call(this, text, ...at);
    };
  });
  await dying.goto(tab.page.url());
  // Firefox shows nothing in a window that is behind another.
  await becomes("its own mark", () => dying.evaluate(words), ["tried"]);
  await elsewhere(tab, "the mark", words, ["tried"]);
  await dying.close();
  await released(tab);
  const question = "WriteThen stopped when it brought back “Untitled”. Try once more?";
  for (const answer of ["Cancel", "Try Again"]) {
    const other = await open();
    await other.asked(question);
    await other.shownAnew();
    await other.answer(answer);
    if (answer === "Cancel") {
      await other.shows("");
      await kept(other, "Untitled");
      await other.page.close();
      await released(tab);
    } else {
      await broughtBack(other, "Untitled");
      await other.shows("Trouble");
      await marks(other, []);
    }
  }
});

pageTest("copies are kept again after the browser has thrown away what it kept", async (tab) => {
  await tab.type("Dear Ann");
  await kept(tab, "Untitled");
  const cdp = await tab.page.context().newCDPSession(tab.page);
  await cdp.send("Storage.clearDataForOrigin", { origin: new URL(tab.page.url()).origin, storageTypes: "indexeddb" });
  await becomes("it is gone", () => copies(tab).catch(() => null), []);
  await tab.type(", dear Bob");
  await kept(tab, "Untitled");
}, { skip: !CHROMIUM });

pageTest("without anything that a browser keeps for a page it is there all the same, as in Firefox without cookies", async (tab) => {
  await tab.page.addInitScript(() => {
    const refused = () => { throw new DOMException("The operation is insecure.", "SecurityError"); };
    window.BroadcastChannel = class { constructor() { refused(); } };
    for (const name of ["localStorage", "sessionStorage"]) Object.defineProperty(window, name, { get: refused });
    IDBFactory.prototype.open = refused;
    LockManager.prototype.request = async () => refused();
  });
  await tab.reload();
  // It does not know that a look was chosen.
  await tab.dialog.waitFor();
  await tab.press("Escape");
  await tab.type("Dear Ann");
  await tab.press("⌘a", "⌘c", "ArrowRight", "⌘v");
  await tab.shows("Dear AnnDear Ann");
});
