// What the tests of the web page share: a server for target/web, the browser, and the hands of
// someone who uses the page. `web/test.sh` runs them.

import assert from "node:assert/strict";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { crc32, deflateSync } from "node:zlib";
import { PATIENCE, becomes, held, serve } from "./site.mjs";

export { becomes };

// Playwright from WRITETHEN_PLAYWRIGHT, the folder of the package, or as any module; the browser from
// WRITETHEN_BROWSER, a program, or the Chrome that is installed. Playwright's own WebKit, which is close to
// Safari, has "webkit" in its path, and its Firefox "firefox".
const playwright = createRequire(import.meta.url)(process.env.WRITETHEN_PLAYWRIGHT || "playwright-core");
const program = process.env.WRITETHEN_BROWSER;
export const [WEBKIT, FIREFOX] = [/webkit/i, /firefox/i].map((name) => name.test(program ?? ""));
/** Some things Playwright can only do there: fingers, input methods, printing, all that asks for its own session. */
export const CHROMIUM = !WEBKIT && !FIREFOX;
const engine = WEBKIT ? playwright.webkit : FIREFOX ? playwright.firefox : playwright.chromium;
const started = {
  ...(program ? { executablePath: program } : { channel: "chrome" }),
  // Without a window Firefox has no scroll bars, and only text on its clipboard. On Linux they take room, as on Windows.
  ...(FIREFOX && { headless: false, firefoxUserPrefs: { "widget.gtk.overlay-scrollbars.enabled": false } }),
};

let site, browser;
before(async () => {
  site = await serve();
  browser = await engine.launch(started);
});
after(async () => {
  await browser?.close();
  await site?.close();
});

const escaped = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
/** A label, with the shortcut that may follow it. */
const labelled = (label) => new RegExp(`^\\s*${escaped(label)}\\s*((Ctrl\\+|⇧|⌘|F\\d).*)?$`);

/** Kills the program that shows a page, without a word to the page. Only Chromium's has a public way. */
export async function crash(page) {
  const crashed = page.waitForEvent("crash");
  const session = CHROMIUM ? await page.context().newCDPSession(page) : inside(page).delegate._session;
  session.send("Page.crash").catch(() => {}); // Nobody is left to answer.
  await crashed;
}
/** Playwright's own side of one of its objects. */
const inside = (object) => object._connection.toImpl(object);

/** The page in one tab, and what can be done with it and seen on it. */
export class Tab {
  constructor(page) {
    this.page = page;
    this.faults = [];
    this.dialog = page.locator("#dialog");
    page.setDefaultTimeout(PATIENCE);
    // Not faults: what a ResizeObserver did gave something it watches another size, which it hears of in the next
    // frame; and WebKit's page went away while it fetched the words for a menu that nobody has opened yet, or
    // while its worker kept a file; or Firefox's, while anything was on its way.
    const known = /ResizeObserver loop completed|(english|dutch)\.txt due to access control checks|Context is stopped|A ServiceWorker intercepted the request|NetworkError when attempting to fetch/;
    const fault = (text) => known.test(text) || this.faults.push(text);
    page.on("pageerror", (error) => fault(error.stack || String(error)));
    // Without this the system's own dialog comes over Firefox's window for a moment, which draws nothing behind it.
    if (FIREFOX) page.on("filechooser", () => {});
    page.on("console", (message) => message.type() === "error" && fault(message.text()));
    // What the page asks the program round it (web/page/host.js), until it has the answer.
    this.questions = new Set();
    page.on("request", (request) => new URL(request.url()).pathname.startsWith("/host/") && this.questions.add(request));
    for (const end of ["requestfinished", "requestfailed"]) page.on(end, (request) => this.questions.delete(request));
  }

  async open() {
    await this.page.goto(site.address);
    await this.ready();
  }
  async reload() {
    // Its question about a changed document.
    const accept = (dialog) => dialog.accept();
    this.page.once("dialog", accept);
    // A page that is left while it asks something has a fault in WebKit.
    await becomes("the questions without an answer", () => this.questions.size, 0);
    await this.page.reload();
    this.page.off("dialog", accept);
    await this.ready();
  }
  /** The window has another size for a moment, for which the page shows its document anew. */
  async shownAnew() {
    const { width, height } = this.page.viewportSize();
    for (const less of [100, 0]) {
      await this.page.evaluate(() => (window.before = window.writethen.view));
      await this.page.setViewportSize({ width: width - less, height: height - less });
      await becomes("shown anew", () => this.page.evaluate(() => window.writethen.view !== window.before), true);
    }
  }
  ready() {
    return this.page.waitForFunction(() => window.writethen);
  }
  /** Waits until the page's worker has kept all its files, and gets what the page asks for (web/page/worker.js). */
  kept() {
    return becomes("that the page is kept for when there is no network", () =>
      this.page.evaluate(() => !!navigator.serviceWorker.controller), true);
  }

  // What a user does.

  type(text) {
    return this.page.keyboard.type(text);
  }
  /** Keys by Playwright's names; ⌘ is WriteNow's Command key, here Control unless on a Mac. */
  async press(...keys) {
    for (const key of keys) await this.page.keyboard.press(key.replace("⌘", "ControlOrMeta+").replace("⇧", "Shift+").replace("⌥", "Alt+"));
  }
  /** Chooses from a menu; `which` for the second item of that name. */
  async menu(title, item, which = 0) {
    await this.page.locator("#menus .menu > button").filter({ hasText: new RegExp(`^${title}$`) }).click();
    await this.page.locator("#menus .open .items button").filter({ hasText: labelled(item) }).nth(which).click();
  }
  /** Opens the pop-up that says how large the pages show, and chooses a size there, if one is given. */
  async sizes(item) {
    await this.page.locator("#pop-ups button[aria-haspopup]").first().click();
    if (item) await this.page.locator("#pop-ups .open .items button").filter({ hasText: labelled(item) }).click();
  }
  /** A button of the dialog, when the dialog has it. */
  answer(label) {
    return this.dialog.locator(".buttons button").filter({ hasText: labelled(label) }).click();
  }
  field(label) {
    return this.dialog.locator("label", { hasText: label }).locator("input, select");
  }
  /** Chooses "Modern" or "Classic". */
  async look(name) {
    await this.menu("File", "WriteThen Preferences…");
    await this.dialog.locator("select").filter({ has: this.page.locator("option", { hasText: name }) }).selectOption({ label: name });
    await this.answer("OK");
    await becomes("the look", () => this.page.evaluate(() => document.documentElement.dataset.appearance ?? "modern"), name.toLowerCase());
  }
  /** Drags with the mouse, in steps, as a hand does. */
  async drag([x, y], [toX, toY]) {
    const { mouse } = this.page;
    await mouse.move(x, y);
    await mouse.down();
    await mouse.move((x + toX) / 2, (y + toY) / 2, { steps: 3 });
    await mouse.move(toX, toY, { steps: 3 });
    await mouse.up();
  }
  /** Gives a file to one of the page's file inputs. */
  async choose(input, name, content) {
    await this.page.locator(input).setInputFiles({ name, mimeType: "application/octet-stream", buffer: Buffer.from(content) });
  }
  /** What `action` makes the browser save. */
  async saved(action) {
    const [download] = await Promise.all([this.page.waitForEvent("download"), action()]);
    // Playwright's WebKit for Linux has no spaces in names.
    const name = download.suggestedFilename();
    return { name: WEBKIT && process.platform === "linux" ? name.replaceAll("_", " ") : name, content: await readFile(await download.path()) };
  }
  /** Scrolls by hand, so that this height in the view is at the window's top. */
  scrollTo(y) {
    return this.page.evaluate((y) => (window.writethen.pages.top = y), y);
  }
  /** Types without the keyboard, for a long text. */
  fill(text) {
    return this.page.evaluate((text) => window.writethen.act((s) => s.say("type", text.replaceAll("\n", "\r"))), text);
  }

  // What it shows.

  /** One of the core's answers in JSON, such as "format_json". */
  told(name) {
    return this.page.evaluate((name) => window.writethen.session.json(name), name);
  }
  /** What the window shows (wt_view_json). */
  view() {
    return this.page.evaluate(() => window.writethen.view);
  }
  /** How far the window is scrolled, as the core has it. */
  async scrolled() {
    return (await this.told("view_json")).scroll;
  }
  /** The main text, a line to each paragraph. */
  text() {
    return this.page.evaluate(() => window.writethen.session.text("export", 0));
  }
  /** The text of the pages in the window, by its lines. */
  async lines() {
    return (await this.view()).lines.map((line) => line.pieces.map((piece) => piece.text).join(""));
  }
  /** The stretches of one format in the window: what `look` says of each. */
  async pieces(look) {
    return (await this.view()).lines.flatMap((line) => line.pieces.map(look));
  }
  /** The selected text; it goes through the core's own clipboard. */
  selected() {
    return this.page.evaluate(() => {
      const { session, view } = window.writethen;
      if (!view.selected) return "";
      session.say("key", "alt+c");
      return session.text("clipboard_text", 0);
    });
  }
  undoes() {
    return this.page.evaluate(() => window.writethen.session.text("undo_item"));
  }
  redoes() {
    return this.page.evaluate(() => window.writethen.session.text("redo_item"));
  }
  async ruler() {
    return (await this.told("format_json")).ruler;
  }
  title() {
    return this.page.title();
  }
  /** The dialog's message; null when none is open. */
  asks() {
    return this.page.evaluate(() => {
      const box = document.getElementById("dialog");
      return box.open ? box.querySelector("p")?.textContent ?? "" : null;
    });
  }

  // The same, waited for.

  shows(text) {
    return becomes("the text", () => this.text(), text);
  }
  asked(message) {
    return becomes("the dialog's message", () => this.asks(), message);
  }
}

/** What is asked before a changed document goes. */
export const SAVE = (name) => `Do you want to save the changes to “${name}”?`;

/** A red image as a PNG file. */
export function png(width, height) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const [length, check] = [data.length, crc32(body)].map((n) => { const b = Buffer.alloc(4); b.writeUInt32BE(n >>> 0); return b; });
    return Buffer.concat([length, body, check]);
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(width, 0);
  head.writeUInt32BE(height, 4);
  head.set([8, 2], 8);
  const row = Buffer.concat([Buffer.from([0]), Buffer.concat(Array(width).fill(Buffer.from([255, 0, 0])))]);
  const rows = deflateSync(Buffer.concat(Array(height).fill(row)));
  return Buffer.concat([Buffer.from("\x89PNG\r\n\x1a\n", "latin1"), chunk("IHDR", head), chunk("IDAT", rows), chunk("IEND", Buffer.alloc(0))]);
}

/** In the page, before it begins: the user has chosen a look at another time. */
const chooseLook = () => location.protocol === "http:" && localStorage.setItem("writethen.look-chosen", "1");
/** The same: Firefox makes no event with a clipboard that one gives it. */
const takeClipboard = () => {
  const Made = window.ClipboardEvent;
  window.ClipboardEvent = function (kind, { clipboardData, ...rest }) {
    return Object.defineProperty(new Made(kind, rest), "clipboardData", { value: clipboardData });
  };
};
/** The same: the page cannot write in the user's files, as in Safari and Firefox. */
const noFiles = () => ["showOpenFilePicker", "showSaveFilePicker"].forEach((name) => delete window[name]);

/** A test with the page in a new browser profile. A fault in the page fails it. With `worker` "block" the browser
    keeps no files of the page. A test that answers `host/` with `page.route` needs that: in WebKit the worker takes the
    request past the route. With `bars` there are scroll bars, which Playwright takes away in Chromium. With `dots` the
    screen has so many to a pixel, as with `scale`, but the window need not be a whole number of pixels wide, as on a
    computer. Without `chosen` nobody has chosen a look yet, and the page asks for it; with `classic` it was Classic, for
    WriteNow's keys and Undo. `locale` is the computer's language, with its region, and `timezoneId` where its clock is:
    without them it is in New York, with US Letter and inches. `speaks` is the language of the browser itself, which
    writes the numbers in fields as is usual there. `files` is what runs in the page before it begins to give it files
    that it can write in (disk.test.mjs): without it there are none, in Chromium too. */
export function pageTest(name, body, {
  width = 1000, height = 640, scale = 1, skip = false, worker = "allow", bars = false, dots = 0, chosen = true, classic = false,
  locale = "en-US", timezoneId = "America/New_York", speaks = null, files = noFiles,
} = {}) {
  test(name, { skip }, async () => {
    const others = {
      ...(bars && { ignoreDefaultArgs: ["--hide-scrollbars"] }), ...(dots && { args: [`--force-device-scale-factor=${dots}`] }),
      ...(speaks && { env: { ...process.env, LANGUAGE: speaks } }),
    };
    const own = Object.keys(others).length && CHROMIUM ? await engine.launch({ ...started, ...others }) : null;
    const context = await (own ?? browser).newContext({
      ...(dots ? { viewport: null } : { viewport: { width, height }, deviceScaleFactor: scale }), serviceWorkers: worker, locale, timezoneId,
      permissions: CHROMIUM ? ["clipboard-read", "clipboard-write"] : WEBKIT ? ["clipboard-read"] : [],
    });
    await context.addInitScript(files);
    if (FIREFOX) await context.addInitScript(takeClipboard);
    if (chosen) await context.addInitScript(chooseLook);
    if (classic) await context.addInitScript(() => {
      if (location.protocol === "http:") localStorage["writethen.preferences"] ??= JSON.stringify({ classic: true });
    });
    const tabs = [];
    const known = (page) => {
      const tab = new Tab(page);
      tabs.push(tab);
      return tab;
    };
    const open = async () => {
      const tab = known(await context.newPage());
      await tab.open();
      return tab;
    };
    // One that the page opened by itself.
    open.tab = known;
    try {
      await body(await open(), open);
      assert.deepEqual(tabs.flatMap((tab) => tab.faults), [], "faults in the page");
    } catch (error) {
      const faults = tabs.flatMap((tab) => tab.faults);
      if (faults.length) error.message += `\nThe page: ${faults.join("\n")}`;
      throw error;
    } finally {
      held.clear();
      await context.close();
      await own?.close();
    }
  });
}

/** Drops a file on the window, at a place in it, or takes other `steps` of a drag: whether the page took each. */
export const drop = (tab, name, mime, content, [clientX, clientY] = [0, 0], steps = ["dragover", "drop"]) =>
  tab.page.evaluate(([name, type, bytes, at, steps]) => {
    const dataTransfer = new DataTransfer();
    dataTransfer.items.add(new File([new Uint8Array(bytes)], name, { type }));
    return steps.map((step) => {
      const event = new DragEvent(step, { ...at, dataTransfer, bubbles: true, cancelable: true });
      document.getElementById("view").dispatchEvent(event);
      return event.defaultPrevented;
    });
  }, [name, mime, [...Buffer.from(content)], { clientX, clientY }, steps]);

/** A test with a browser of its own, which `restart` kills and starts again: what is on the disk stays. */
export function browserTest(name, body) {
  test(name, async () => {
    const profile = await mkdtemp(join(tmpdir(), "writethen-"));
    let context;
    const start = async () => {
      context = await engine.launchPersistentContext(profile, started);
      for (const script of [noFiles, chooseLook]) await context.addInitScript(script);
      const tab = new Tab(context.pages()[0] ?? (await context.newPage()));
      await tab.open();
      return tab;
    };
    try {
      await body(await start(), async () => {
        const gone = context.waitForEvent("close");
        inside(context)._browser.options.browserProcess.kill();
        await gone;
        return start();
      });
    } finally {
      await context.close();
      await rm(profile, { recursive: true, force: true, maxRetries: 5 });
    }
  });
}
