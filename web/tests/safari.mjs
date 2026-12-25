// The page in the real Safari, by Safari's own driver and nothing else: what a user does first, and what a
// browser may do in its own way. On a Mac, with target/web there (web/build.sh), Safari closed, and once
// `sudo safaridriver --enable` was said: `node web/tests/safari.mjs`, or `node web/tests/safari.mjs 300` to
// try out 300 fresh cores too (`cores`). target/safari gets pictures, and reports of crashes. WRITETHEN_DRIVER and
// WRITETHEN_CAPABILITIES name another browser's driver and what it is to be asked for.

import assert from "node:assert/strict";
import { execFileSync, spawn, spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { fileURLToPath } from "node:url";
import { becomes, serve } from "./site.mjs";

const OUT = fileURLToPath(new URL("../../target/safari/", import.meta.url));
const DOWNLOADS = `${homedir()}/Downloads`;
const REPORTS = `${homedir()}/Library/Logs/DiagnosticReports`;
const SAFARI = "Safari.app/Contents/MacOS/Safari";
const MAC = process.platform === "darwin";
// The second time another one, as a silent driver keeps its own.
const AGAIN = !!process.env.WRITETHEN_AGAIN;
const PORT = AGAIN ? 4712 : 4711;
const KEYS = { "⌘": MAC ? "\uE03D" : "\uE009", "⇧": "\uE008", Enter: "\uE006", Tab: "\uE004", ArrowRight: "\uE014" };
const pause = (time) => new Promise((resolve) => setTimeout(resolve, time));

// The driver (W3C WebDriver): a request for each thing it does.

let session = "";
let crashes = 0;
class Silent extends Error {}
async function ask(method, path, body, patience = 70_000) {
  const sent = body && { headers: { "content-type": "application/json" }, body: JSON.stringify(body) };
  const signal = AbortSignal.timeout(patience);
  const { value } = await fetch(`http://127.0.0.1:${PORT}${session}${path}`, { method, signal, ...sent })
    .then((response) => response.json())
    .catch((error) => { throw error.name === "TimeoutError" ? new Silent(`${path}: the driver does not answer`) : error; });
  if (value?.error) throw new Error(`${path}: ${value.error}: ${value.message}`);
  return value;
}
/** Calls a function in the page. */
async function there(f, ...args) {
  const script = `const args = [...arguments], done = args.pop();
    (async () => (${f})(...args))().then((value) => done({ value }), (error) => done({ error: String(error) }));`;
  const said = await ask("POST", "/execute/async", { script, args });
  if (!said) {
    crashes++;
    throw new Error("the page has gone");
  }
  if (said.error) throw new Error(said.error);
  return said.value;
}
const keys = (actions) => ask("POST", "/actions", { actions: [{ type: "key", id: "keyboard", actions }] });
const down = (value) => ({ type: "keyDown", value });
const up = (value) => ({ type: "keyUp", value });
const type = (text) => keys([...text].flatMap((key) => [down(key), up(key)]));
/** Keys such as "⌘a" and "Enter". */
async function press(...combinations) {
  for (const keyed of combinations) {
    const held = [...keyed].filter((key) => "⌘⇧".includes(key)).map((key) => KEYS[key]);
    const key = keyed.replace(/[⌘⇧]/g, "");
    await keys([...held.map(down), down(KEYS[key] ?? key), up(KEYS[key] ?? key), ...held.reverse().map(up)]);
  }
}
/** The driver's name for the first element that has a selector. Once, in Safari 27.2, the driver answered "unknown
    error" and nothing else, although the page had just named the element: it is asked twice. */
const element = async (value) => {
  const find = () => ask("POST", "/element", { using: "css selector", value });
  const found = await find().catch((error) => {
    if (!error.message.includes("unknown error")) throw error;
    console.log("       the driver found nothing, and is asked again");
    return find();
  });
  return Object.values(found)[0];
};
/** Clicks on the element that a function in the page gives. */
async function click(what, find, ...args) {
  // It goes from page to driver by a mark that is put on it.
  const mark = `(...args) => {
    document.querySelector("[data-wanted]")?.removeAttribute("data-wanted");
    const wanted = (${find})(...args);
    wanted?.setAttribute("data-wanted", "");
    return !!wanted;
  }`;
  await becomes(what, () => there(mark, ...args), true);
  await ask("POST", `/element/${await element("[data-wanted]")}/click`, {});
}
const button = (where, label) => click(label, (where, label) =>
  [...document.querySelectorAll(where)].find((b) => (b.querySelector("span") ?? b).textContent.trim() === label), where, label);
async function menu(title, item) {
  await button("#menus .menu > button", title);
  await button("#menus .open .items button", item);
}
const answer = (label) => button("#dialog .buttons button", label);
/** Puts a text in a field, once it is there. */
const fill = (selector, text) => becomes(selector, () => there((selector, text) => {
  const field = document.querySelector(selector);
  if (field) field.value = text;
  return field?.value ?? null;
}, selector, text), text);

// What the page shows.

const text = () => there(() => window.writethen.session.text("export", 0));
const pieces = () => there(() => window.writethen.view.lines.flatMap((l) => l.pieces.map((p) => `${p.text}/${p.style}`)));
const asks = () => there(() => document.querySelector("#dialog[open] p")?.textContent ?? null);
const shows = (wanted) => becomes("the text", text, wanted);
const faults = [];
async function open(address) {
  await ask("POST", "/url", { url: address });
  await becomes("the page", () => there(() => !!window.writethen), true);
}
/** Gives a file to one of the page's fields for files. Safari's sandbox keeps the page from a file that its
    driver chooses; Safari's own way is in `asUser`. */
const choose = (field, name, content) => there((field, name, content) => {
  const chosen = new DataTransfer();
  chosen.items.add(new File([Uint8Array.from(atob(content), (c) => c.charCodeAt(0))], name));
  const input = document.getElementById(field);
  input.files = chosen.files;
  input.dispatchEvent(new Event("change"));
}, field, name, content);
/** A PNG file, 16 pixels wide and high. */
const BLACK = "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQAQAAAAA3iMLMAAAADElEQVR42mNgIA0AAAAwAAEodEl9AAAAAElFTkSuQmCC";
/** A new document, whatever becomes of the old one. */
async function anew() {
  await menu("File", "New");
  if ((await asks()) !== null) await answer("Don’t Save");
  await shows("");
}

let wrong = 0;
/** One thing to try, which may give why it cannot be tried here. */
async function step(name, body) {
  const start = Date.now();
  try {
    const why = await body();
    console.log(why ? `-      ${name}: ${why}` : `ok     ${name} (${Date.now() - start} ms)`);
  } catch (error) {
    if (error instanceof Silent) again(name, error);
    wrong++;
    console.log(`WRONG  ${name}: ${error.message}`);
    screen(`${wrong}-${name.replace(/\W+/g, "-")}`);
  }
  // They go with the page, and most steps leave it there.
  for (const fault of await there(() => window.faults?.splice(0) ?? []).catch(() => [])) faults.push(`${name}: ${fault}`);
}
/** Safari's driver sometimes stops answering, while the page goes on. Then everything is tried once more. */
function again(name, error) {
  console.log(`${AGAIN ? "WRONG " : "-     "} ${name}: ${error.message}${AGAIN ? "" : "; everything once more"}`);
  screen(AGAIN ? "silent-again" : "silent");
  driver.kill("SIGKILL");
  if (MAC) for (const id of running(SAFARI)) execFileSync("kill", ["-9", id]);
  if (AGAIN) process.exit(1);
  const { status } = spawnSync(process.execPath, process.argv.slice(1), { stdio: "inherit", env: { ...process.env, WRITETHEN_AGAIN: "yes" } });
  process.exit(status ?? 1);
}
/** A picture of the whole screen, as the browser itself may ask something. */
function screen(name) {
  try { execFileSync("screencapture", ["-x", `${OUT}${name}.png`], { timeout: 20_000 }); } catch { /* not a Mac */ }
}
/** What macOS writes down when a program that shows pages crashes, a minute later. */
const reports = () => {
  try { return readdirSync(REPORTS).filter((name) => name.includes("WebKit.WebContent")); } catch { return []; }
};
async function report() {
  const fresh = () => reports().filter((name) => !known.includes(name));
  for (let tries = 0; tries < 90 && fresh().length < crashes; tries++) await pause(1_000);
  for (const name of fresh()) copyFileSync(`${REPORTS}/${name}`, OUT + name);
  console.log(`       ${fresh().length} crash reports`);
}
async function picture(name) {
  writeFileSync(`${OUT}${name}.png`, Buffer.from(await ask("GET", "/screenshot"), "base64"));
}
/** Safari may ask first whether the page may save files: then the answer is Allow. */
async function allow() {
  if (!MAC) return;
  await pause(2_000);
  const script = `with timeout of 20 seconds
    tell application "System Events" to tell process "Safari"
      repeat with one in windows
        set parts to entire contents of (contents of one)
        repeat with part in parts
          try
            if role of part is "AXButton" and name of part is "Allow" then
              click part
              return "Safari asked whether the page may save files"
            end if
          end try
        end repeat
      end repeat
      return "Safari asked nothing"
    end tell
  end timeout`;
  try { console.log(`       ${execFileSync("osascript", ["-e", script], { encoding: "utf8", timeout: 60_000 }).trim()}`); } catch (error) { console.log(`       ${error.message}`); }
}
/** The programs that run with this in their names. */
const running = (name) => {
  try { return execFileSync("pgrep", ["-f", name], { encoding: "utf8" }).trim().split("\n"); } catch { return []; }
};

/** Types the same letter in as many fresh cores as `count`, each compiled anew while it runs, and compares what
    the window shows after every character with what the very first one showed: a fingerprint of that, and what
    went otherwise. */
async function cores(count) {
  const { loadCore } = await import("/core.js");
  const letter = "Dear Ann,\r\rThank you for your letter, which came on Tuesday. The garden is as you left it, and the cat "
    + "sends her love.\r\tWe shall be at the station at ten; do bring the photographs, and a coat.\r\rYours, as ever,\rBob";
  const different = [];
  for (let n = 0; n < count; n++) {
    const views = [];
    try {
      const Session = await loadCore("writethen_web.wasm", () => {});
      const session = Session.create();
      for (const character of letter) {
        session.say("type", character);
        views.push(session.text("view_json"));
      }
      session.close();
    } catch (error) {
      views.push(String(error));
    }
    window.first ??= views;
    const k = window.first.findIndex((view, k) => view !== views[k]);
    if (k >= 0) different.push(`after ${k} characters ${String(views[k]).slice(0, 200)}`);
  }
  let print = 0;
  for (const c of window.first.join("\n")) print = (print * 31 + c.charCodeAt(0)) | 0;
  return { print, different };
}

/** The page in a window as a user has it, which no driver works: its keys come from System Events, and the page
    itself says how it is. There a file can come from Safari's own panel, and the window outlives its page. */
async function asUser(file) {
  const events = (line) => execFileSync("osascript", ["-e", `tell application "System Events" to ${line}`], { timeout: 30_000 });
  const RETURN = "key code 36";
  let said = {};
  const site = await serve(`${HEAD}<script>setInterval(() => fetch("/", { method: "POST", body: JSON.stringify({
    since: performance.timeOrigin, there: !!window.writethen, text: window.writethen?.session.text("export", 0), title: document.title,
    asks: document.querySelector("#dialog[open] p")?.textContent ?? null, faults: faults.splice(0), buttons: buttons(),
    copied: isCopied,
  }) }), 200);
  let isCopied = false;
  setInterval(async () => (isCopied = await (${copied})(", not saved").catch(() => false)), 500);
  // Its window closes without a question.
  addEventListener("beforeunload", (e) => e.stopImmediatePropagation());
  // Where they are on the screen.
  const buttons = () => Object.fromEntries([...document.querySelectorAll("#menus button")].flatMap((b) => {
    const { x, y, width, height } = b.getBoundingClientRect();
    const at = [screenX + x + width / 2, screenY + outerHeight - innerHeight + y + height / 2].map(Math.round);
    return width ? [[(b.querySelector("span") ?? b).textContent, at]] : [];
  }));</script>`, (state) => {
    said = JSON.parse(state);
    faults.push(...said.faults);
  });
  const is = (what, name, wanted) => becomes(what, () => said[name], wanted);
  const click = async (label) => {
    await becomes(label, () => !!said.buttons?.[label], true);
    // A window that has just come does not take one yet.
    for (let tries = 1; ; tries++) {
      try { return events(`click at {${said.buttons[label]}}`); } catch (error) { if (tries === 10) throw error; }
      await pause(1_000);
    }
  };
  /** Ends Safari, which can take its time. */
  const quit = async () => {
    execFileSync("osascript", ["-e", 'if application "Safari" is running then tell application "Safari" to quit'], { timeout: 30_000 });
    for (let tries = 0; tries < 60 && running(SAFARI).length; tries++) await pause(1_000);
  };
  // It would use a program that it had already for the page.
  await quit();
  const before = running("WebKit.WebContent");
  await step("a file from Safari's own panel", async () => {
    execFileSync("open", ["-a", "Safari", site.address]);
    await is("the page", "there", true);
    // Not with its key, which is Safari's own for opening a file in a tab.
    await click("File");
    await click("Open…");
    await pause(3_000);
    events('keystroke "g" using {command down, shift down}');
    await pause(2_000);
    events(`keystroke "${DOWNLOADS}/${file}"`);
    await pause(2_000);
    events(RETURN);
    await pause(2_000);
    events(RETURN);
    await is("its name", "title", `${file} – WriteThen`);
    await is("the text", "text", "from elsewhere");
    screen("window");
  });
  await step("what was not saved comes back when the page's program was killed", async () => {
    events('keystroke ", not saved"');
    await is("the text", "text", "from elsewhere, not saved");
    await is("a copy for after a crash", "copied", true);
    // Safari loads the page anew by itself, but not if the next program ends as well. So they go one by one, as
    // Safari has spare ones, until the page that was there says no more.
    const { since } = said;
    for (const id of running("WebKit.WebContent").filter((id) => !before.includes(id))) {
      execFileSync("kill", ["-9", id]);
      await pause(500);
      said = {};
      for (let tries = 0; tries < 100 && !said.since; tries++) await pause(100);
      if (said.since !== since) break;
    }
    await becomes("the message", () => said.asks?.replace(/ at .*,/, ","), `“${file}” was brought back as it was, before it could be saved.`);
    events(RETURN);
    await is("the message", "asks", null);
    await is("the text", "text", "from elsewhere, not saved");
  });
  await quit();
  await site.close();
}

/** Whether the page has kept a copy of its document with these words in it (web/page/recover.js), which it does when
    nothing was typed for three seconds. */
const copied = (words) => new Promise((resolve, reject) => {
  const asked = indexedDB.open("writethen", 1);
  asked.onupgradeneeded = () => asked.result.createObjectStore("copies", { keyPath: "id" });
  asked.onerror = () => reject(asked.error);
  asked.onsuccess = () => {
    const all = asked.result.transaction("copies").objectStore("copies").getAll();
    all.onerror = () => reject(all.error);
    all.onsuccess = () => {
      asked.result.close();
      resolve(all.result.some(({ bytes }) => String.fromCharCode(...bytes).includes(words)));
    };
  };
});

/** Goes before everything else in the page. */
const HEAD = `<script>
  localStorage.setItem("writethen.look-chosen", "1");
  window.faults = [];
  addEventListener("error", (e) => faults.push(e.message));
  addEventListener("unhandledrejection", (e) => faults.push(String(e.reason)));
  // On GitHub's Macs with Apple's processor Safari draws on no canvas of any page, unless it does so without
  // the graphics processor. That is the virtual machine's fault, not Safari's or the page's.
  try {
    const tried = document.createElement("canvas").getContext("2d");
    tried.fillRect(0, 0, 1, 1);
    tried.getImageData(0, 0, 1, 1);
  } catch {
    window.without = true;
    const { getContext } = HTMLCanvasElement.prototype;
    HTMLCanvasElement.prototype.getContext = function (kind) { return getContext.call(this, kind, { willReadFrequently: true }); };
  }
</script>`;
const saved = `writethen-test-${process.pid}.wn`;
const [program, ...options] = (process.env.WRITETHEN_DRIVER ?? "safaridriver").split(" ");
if (!AGAIN) rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT, { recursive: true });
const known = MAC ? reports() : [];
const site = await serve(HEAD);
let driver;
/** Starts the driver, and a browser with it, which on a slow machine does not always come in time. */
async function begin() {
  for (let tries = 1; ; tries++) {
    try { return await start(); } catch (error) { if (tries === 3) throw error; console.log(error.message); }
    await end();
  }
}
async function start() {
  driver = spawn(program, [...options, "-p", String(PORT)], { stdio: "inherit" });
  session = "";
  for (let tries = 0; ; tries++) {
    try { await ask("GET", "/status"); break; } catch (error) { if (tries === 50) throw error; }
    await pause(200);
  }
  const wanted = JSON.parse(process.env.WRITETHEN_CAPABILITIES ?? '{"browserName": "safari"}');
  const { sessionId, capabilities } = await ask("POST", "/session", { capabilities: { alwaysMatch: wanted } });
  session = `/session/${sessionId}`;
  await ask("POST", "/timeouts", { script: 60_000, pageLoad: 60_000 });
  return `${capabilities.browserName} ${capabilities.browserVersion}, ${process.arch}`;
}
async function end() {
  await ask("DELETE", "", undefined, 10_000).catch(() => {});
  driver.kill();
  await pause(2_000);
}
try {
  console.log(await begin());
  await step("the page starts", async () => {
    await open(site.address);
    console.log(`       ${await there(() => navigator.userAgent)}`);
    if (await there(() => !!window.without)) console.log("       It draws on no canvas here, in any page; so it does without the graphics processor.");
    await shows("");
  });
  await step("typing", async () => {
    await type("Dear Ann");
    await press("Enter");
    await type("Hello");
    await shows("Dear Ann\nHello");
    const dark = () => there(() => {
      const canvas = document.getElementById("view");
      const { data } = canvas.getContext("2d").getImageData(0, 0, canvas.width, canvas.height);
      return data.filter((value, k) => k % 4 === 0 && value < 80 && data[k + 3] > 200).length;
    });
    await becomes("more than 100 dark pixels, as it is drawn", async () => (await dark()) > 100, true);
  });
  await step("a style, and Undo", async () => {
    await press("⌘a");
    await menu("Style", "Bold");
    await becomes("the text", pieces, ["Dear Ann/1", "Hello/1"]);
    await press("⌘z");
    await becomes("the text", pieces, ["Dear Ann/0", "Hello/0"]);
    await press("⌘b");
    await becomes("the text", pieces, ["Dear Ann/1", "Hello/1"]);
  });
  await step("a table", async () => {
    await press("ArrowRight", "Enter");
    await menu("Format", "Insert Table…");
    await answer("OK");
    await becomes("the dialog", asks, null);
    await type("A1");
    await press("Tab");
    await type("B1");
    await becomes("the cells", async () => (await text()).includes("A1\tB1\t"), true);
    await picture("table");
  });
  await step("copying and pasting with the keys", async () => {
    await anew();
    await type("Alpha");
    await press("⌘a", "⌘b", "⌘c", "ArrowRight", "Enter", "⌘v");
    await becomes("the text", pieces, ["Alpha/1", "Alpha/1"]);
  });
  await step("copying and pasting from the menu", async () => {
    await press("⌘a");
    await menu("Edit", "Cut");
    await shows("");
    await menu("Edit", "Paste");
    await becomes("the text", pieces, ["Alpha/1", "Alpha/1"]);
  });
  if (MAC) await step("text from another program", async () => {
    execFileSync("pbcopy", { input: "from elsewhere" });
    await press("⌘a", "⌘v");
    await shows("from elsewhere");
    execFileSync("pbcopy", { input: "" });
  });
  await step("saving", async () => {
    await menu("File", "Save As…");
    await fill("#dialog input:not([type=radio])", saved);
    await answer("Save");
    await allow();
    await becomes("in the folder for downloads", async () => readdirSync(DOWNLOADS).filter((name) => name.includes(saved.slice(0, -3))), [saved]);
    await becomes("what counts as changed", () => there(() => window.writethen.session.call("changed")), 0);
  });
  await step("opening a file", async () => {
    const wanted = await text();
    await anew();
    await choose("file", saved, readFileSync(`${DOWNLOADS}/${saved}`, "base64"));
    await shows(wanted);
    await becomes("its name", () => there(() => document.title), `${saved} – WriteThen`);
  });
  if (MAC) await step("a picture for another program", async () => {
    await anew();
    await choose("insert-file", "black.png", BLACK);
    const pictures = () => there(() => window.writethen.view.lines.flatMap((line) => line.pieces).filter((p) => p.graphic).length);
    await becomes("pictures", pictures, 1);
    for (const copy of [() => press("⌘a", "⌘c"), () => menu("Edit", "Copy")]) {
      execFileSync("pbcopy", { input: "" });
      await copy();
      const kinds = () => execFileSync("osascript", ["-e", "clipboard info"], { encoding: "utf8" });
      await becomes("a PNG file on the clipboard", () => kinds().includes("PNGf"), true);
    }
  });
  await step("the pages for the printer", async () => {
    await anew();
    await choose("insert-file", "black.png", BLACK);
    await becomes("the picture", () => there(() => window.writethen.view.lines.some(({ pieces }) => pieces.some((p) => p.graphic))), true);
    const lines = await there(() => {
      window.writethen.act((s) => {
        for (const font of ["Geneva", "Times", "Helvetica", "Courier", "Chicago", "New York"]) {
          s.say("font", font);
          for (const style of [0, 1, 2, 4]) s.call("style", style), s.say("type", "Seven AVATo wizards, affine. "), s.call("style", 0);
        }
        s.call("insert", 2);
        s.say("type", "The last page");
      });
      window.print = () => (window.printed = true);
      return window.writethen.session.json("print_json").pages.map(({ lines }) => lines.length);
    });
    assert.equal(lines.length, 2);
    await menu("File", "Print…");
    await becomes("the pages", () => there(() => !!window.printed), true);
    const made = await there(() => {
      const box = document.getElementById("print");
      const pages = [...box.querySelectorAll(":scope > :not(style)")];
      Object.assign(box.style, { display: "block", position: "fixed", inset: 0, zIndex: 99, overflow: "auto", background: "#fff" });
      const ruler = document.createElement("canvas").getContext("2d");
      const words = [...pages[0].querySelectorAll("text")].map((word) => {
        const { a, e, f } = word.getCTM();
        const x = e + a * parseFloat(word.getAttribute("x"));
        // Where the last letter begins, and its width: the length of a text and the end of a letter are without the
        // space after it in Safari.
        const { fontStyle, fontWeight, fontSize, fontFamily, letterSpacing } = word.style;
        const font = [fontStyle, fontWeight, fontSize, fontFamily].join(" ");
        const last = Object.assign(ruler, { font }).measureText(word.textContent.at(-1)).width + parseFloat(letterSpacing);
        const end = e + a * (word.getStartPositionOfChar(word.getNumberOfChars() - 1).x + last);
        return { x, end, y: f + a * word.getAttribute("y"), text: word.textContent, look: word.style.cssText + word.getAttribute("stroke") };
      });
      // How many pixels a word ends from where the next one on the line begins: in one look, and where another begins,
      // which has the place that the layout gave it.
      const off = (same) => words.slice(1).flatMap((word, n) => {
        const before = words[n];
        if (word.y !== before.y || word.x <= before.x || (word.look === before.look) !== same) return [];
        return [[Math.abs(word.x - before.end), before.text + word.text, before.look]];
      }).sort(([a], [b]) => b - a);
      return { are: pages.map((page) => page.localName), words: words.length, off: off(true).slice(0, 3), between: off(false).slice(0, 3) };
    });
    await picture("printed");
    await there(() => (document.getElementById("print").style = ""));
    console.log(`       ${JSON.stringify(made)}`);
    assert.deepEqual(made.are, ["svg", "svg"], "text, and no pictures of it");
    assert.ok(made.words > 60 && made.off[0][0] < 1 && made.between[0][0] < 3, "each word is as wide as it was laid out");
    let file;
    try {
      const paper = { page: { width: 21.59, height: 27.94 }, margin: { top: 0, bottom: 0, left: 0, right: 0 }, shrinkToFit: false };
      file = Buffer.from(await ask("POST", "/print", paper), "base64");
    } catch (error) {
      if (error instanceof Silent) throw error;
      return `right on the screen, but this driver does not print: ${error.message}`;
    } finally {
      await there(() => void window.dispatchEvent(new Event("afterprint")));
    }
    writeFileSync(`${OUT}printed.pdf`, file);
    const inside = file.toString("latin1");
    assert.equal(inside.match(/\/Type\s*\/Page\b/g)?.length, 2, "pages");
    assert.match(inside, /\/FontFile|\/FontDescriptor/, "letters");
  });
  const kept = async () => {
    await anew();
    await type("Not saved");
    await becomes("a copy for after a crash", () => there(copied, "Not saved"), true);
  };
  const comesBack = async () => {
    await becomes("the message", async () => (await asks())?.replace(/ at .*,/, ","), "“Untitled” was brought back as it was, before it could be saved.");
    await answer("OK");
    await shows("Not saved");
  };
  await step("what was not saved comes back when the core has stopped and the page is loaded anew", async () => {
    await kept();
    await there(() => {
      try { window.writethen.session.insertPict({ length: -1 }); } catch { /* it asked for more room than there can be */ }
    });
    await becomes("the message", async () => (await asks())?.startsWith("Something went wrong in WriteThen"), true);
    await answer("OK");
    await comesBack();
  });
  const count = Number(process.argv[2] ?? 0);
  if (count) await step(`${count} fresh cores do the same`, async () => {
    const [prints, different, gone] = [new Set(), [], []];
    for (let done = 0; done < count; done += 25) {
      try {
        const here = await there(cores, Math.min(25, count - done));
        prints.add(here.print);
        different.push(...here.different);
      } catch (error) {
        if (error instanceof Silent) throw error;
        // The page's program has ended, and Safari's driver with it.
        gone.push(done);
        crashes = Math.max(crashes, gone.length);
        console.log(`       the page has gone, after ${done} to ${done + 25}: ${error.message}`);
        await end();
        await begin();
        await open(site.address);
      }
    }
    assert.equal(different.length, 0, `${different.length} went otherwise than the first:\n${different.join("\n")}`);
    assert.equal(prints.size, 1, "the first of each page did the same");
    // Safari's engine does that on Apple's processors, now and then (docs/plan.md).
    assert.ok(gone.length <= (process.arch === "arm64" ? 4 : 0), `the page has gone ${gone.length} times`);
  });
  await step("without a network", async () => {
    await anew();
    await there(async () => {
      if (!navigator.serviceWorker) throw new Error("no service worker");
      await navigator.serviceWorker.ready;
    });
    await site.close();
    await open(site.address);
    await type("No network");
    await shows("No network");
  });
} finally {
  await end();
  await site.close().catch(() => {});
}
if (MAC) await asUser(saved);
if (MAC && crashes) await report();
rmSync(`${DOWNLOADS}/${saved}`, { force: true });
await step("no faults in the page", async () => assert.deepEqual(faults, []));
console.log(wrong ? `${wrong} wrong` : "all right");
process.exit(wrong ? 1 : 0);
