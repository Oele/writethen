// What the tests of the web page share: a server for target/web, the browser, and the hands of
// someone who uses the page. `web/test.sh` runs them.

import assert from "node:assert/strict";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { createServer } from "node:http";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { crc32, deflateSync } from "node:zlib";

/** How long something may take to come about, in milliseconds: the computer may be busy. */
const PATIENCE = 20_000;
const SITE = fileURLToPath(new URL("../../target/web/", import.meta.url));
const TYPES = {
  html: "text/html; charset=utf-8", js: "text/javascript", css: "text/css", wasm: "application/wasm", svg: "image/svg+xml",
  txt: "text/plain; charset=utf-8", ttf: "font/ttf",
};

// Playwright from WRITETHEN_PLAYWRIGHT, the folder of the package, or as any module; the browser from
// WRITETHEN_BROWSER, a program, or the Chrome that is installed.
const { chromium } = createRequire(import.meta.url)(process.env.WRITETHEN_PLAYWRIGHT || "playwright-core");
const program = process.env.WRITETHEN_BROWSER;

let server, browser, address;
before(async () => {
  server = createServer(async (request, response) => {
    const { pathname } = new URL(request.url, "http://localhost");
    const name = pathname === "/" ? "index.html" : pathname.slice(1);
    const known = /^[\w-]+(\/[\w-]+)*(\.\w+)?$/.test(name);
    const content = known && (await readFile(SITE + name).catch(() => null));
    response.writeHead(content ? 200 : 404, { "content-type": TYPES[name.split(".").at(-1)] ?? "application/octet-stream" });
    response.end(content || "");
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  address = `http://127.0.0.1:${server.address().port}/`;
  browser = await chromium.launch(program ? { executablePath: program } : { channel: "chrome" });
});
after(async () => {
  await browser?.close();
  server?.close();
});

/** Waits until `get` gives what is wanted, and fails with what it gave last. */
export async function becomes(what, get, wanted) {
  const end = Date.now() + PATIENCE;
  for (;;) {
    const actual = await get();
    if (isDeepStrictEqual(actual, wanted)) return;
    if (Date.now() > end) {
      const message = `${what}: ${JSON.stringify(actual)} instead of ${JSON.stringify(wanted)}`;
      throw new assert.AssertionError({ message, actual, expected: wanted, operator: "becomes" });
    }
    await new Promise((resolve) => setTimeout(resolve, 40));
  }
}

const escaped = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
/** A label, with the shortcut that may follow it. */
const labelled = (label) => new RegExp(`^\\s*${escaped(label)}\\s*((Ctrl\\+|⇧|⌘|F\\d).*)?$`);

/** The page in one tab, and what can be done with it and seen on it. */
export class Tab {
  constructor(page) {
    this.page = page;
    this.faults = [];
    this.dialog = page.locator("#dialog");
    page.setDefaultTimeout(PATIENCE);
    page.on("pageerror", (error) => this.faults.push(error.stack ?? String(error)));
    page.on("console", (message) => message.type() === "error" && this.faults.push(message.text()));
  }

  async open() {
    await this.page.goto(address);
    await this.ready();
  }
  async reload() {
    // Its question about a changed document.
    const accept = (dialog) => dialog.accept();
    this.page.once("dialog", accept);
    await this.page.reload();
    this.page.off("dialog", accept);
    await this.ready();
  }
  ready() {
    return this.page.waitForFunction(() => window.writethen);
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
  /** A button of the dialog, when the dialog has it. */
  answer(label) {
    return this.dialog.locator(".buttons button").filter({ hasText: labelled(label) }).click();
  }
  field(label) {
    return this.dialog.locator("label", { hasText: label }).locator("input, select");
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
    return { name: download.suggestedFilename(), content: await readFile(await download.path()) };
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
  /** The main text, a line to each paragraph. */
  text() {
    return this.page.evaluate(() => window.writethen.session.text("export", 0));
  }
  /** The text of the story in the window, by its lines. */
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
      if (!view.highlight.length) return "";
      session.say("key", "alt+c");
      return session.text("clipboard_text", 0);
    });
  }
  undoes() {
    return this.page.evaluate(() => window.writethen.session.text("undo_item"));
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

/** A test with the page in a new browser profile. A fault in the page fails it. */
export function pageTest(name, body, { width = 1000, height = 640, skip = false } = {}) {
  test(name, { skip }, async () => {
    const context = await browser.newContext({ viewport: { width, height }, permissions: ["clipboard-read", "clipboard-write"] });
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
      await context.close();
    }
  });
}

/** Drops a file on the window. */
export const drop = (tab, name, mime, content) => tab.page.evaluate(([name, type, bytes]) => {
  const dataTransfer = new DataTransfer();
  dataTransfer.items.add(new File([new Uint8Array(bytes)], name, { type }));
  const [over, drop] = ["dragover", "drop"].map((kind) => new DragEvent(kind, { dataTransfer, bubbles: true, cancelable: true }));
  document.getElementById("view").dispatchEvent(over);
  document.getElementById("view").dispatchEvent(drop);
  return [over.defaultPrevented, drop.defaultPrevented];
}, [name, mime, [...Buffer.from(content)]]);

/** A test with a browser of its own, which `restart` kills and starts again: what is on the disk stays. */
export function browserTest(name, body) {
  test(name, async () => {
    const profile = await mkdtemp(join(tmpdir(), "writethen-"));
    let context;
    const start = async () => {
      context = await chromium.launchPersistentContext(profile, program ? { executablePath: program } : { channel: "chrome" });
      const tab = new Tab(context.pages()[0] ?? (await context.newPage()));
      await tab.open();
      return tab;
    };
    try {
      await body(await start(), async () => {
        const devtools = await context.newCDPSession(context.pages()[0]);
        const gone = context.waitForEvent("close");
        devtools.send("Browser.crash").catch(() => {}); // Nobody is left to answer.
        await gone;
        return start();
      });
    } finally {
      await context.close();
      await rm(profile, { recursive: true, force: true, maxRetries: 5 });
    }
  });
}
