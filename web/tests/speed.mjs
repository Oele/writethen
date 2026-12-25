// How long the page takes over what people do in a long document, and how much memory the core has then:
// `WRITETHEN_SPEED=book.wn node --test web/tests/speed.mjs`, after web/build.sh, with the variables of web/test.sh.
// core/examples/wnspeed.rs makes such a book. A busy computer takes longer: of a few runs the least time counts.

import { readFile } from "node:fs/promises";
import { pageTest } from "./page.mjs";

pageTest("speed", async (tab, open) => {
  const { page } = tab;
  await page.addInitScript(() => {
    const load = WebAssembly.instantiateStreaming;
    WebAssembly.instantiateStreaming = async (...given) => {
      const made = await load.apply(WebAssembly, given);
      window.memory = made.instance.exports.memory;
      return made;
    };
  });
  await tab.reload();
  page.setDefaultTimeout(600_000);
  const bytes = await readFile(process.env.WRITETHEN_SPEED);
  await page.evaluate((text) => {
    const plain = atob(text);
    window.book = Uint8Array.from(plain, (c) => c.charCodeAt(0));
  }, bytes.toString("base64"));
  const rows = await page.evaluate(async () => {
    const rows = [];
    const Session = writethen.session.constructor;
    // What each question to the core takes.
    let parts = {};
    let inside = false; // one of them asks another
    for (const name of ["json", "call", "say", "text", "bytes", "find"]) {
      const real = Session.prototype[name];
      Session.prototype[name] = function (what, ...given) {
        if (inside) return real.call(this, what, ...given);
        const from = performance.now();
        inside = true;
        try {
          return real.call(this, what, ...given);
        } finally {
          inside = false;
          parts[what] = (parts[what] ?? 0) + performance.now() - from;
        }
      };
    }
    const megabytes = () => Math.round(window.memory.buffer.byteLength / 2 ** 20);
    const frame = () => new Promise((done) => requestAnimationFrame(() => setTimeout(done)));
    const tell = (name, took, of) => {
      const order = took.map((_, k) => k).sort((a, b) => took[a] - took[b]);
      const usual = order[order.length >> 1];
      const most = Object.entries(of[usual]).sort((a, b) => b[1] - a[1]).slice(0, 5);
      rows.push([name, took[usual], took[order.at(-1)], megabytes(), most.map(([what, ms]) => `${what} ${ms.toFixed(1)}`).join(", ")]);
    };
    const time = async (name, times, what) => {
      const [took, of] = [[], []];
      for (let k = 0; k < times; k++) {
        await frame();
        parts = {};
        const from = performance.now();
        writethen.act((s) => what(s, k));
        took.push(performance.now() - from);
        of.push(parts);
      }
      tell(name, took, of);
    };
    const step = async (name, what) => {
      await time(name, 1, what);
      await time("  Undo", 1, (s) => s.call("undo"));
      await time("  Redo", 1, (s) => s.call("redo"));
    };
    const key = (name) => (s) => s.say("key", name);
    const copies = [];

    // Opening, as the page does it with a file that is dropped.
    const before = writethen.session;
    const from = performance.now();
    const dataTransfer = new DataTransfer();
    dataTransfer.items.add(new File([window.book], "book.wn"));
    parts = {};
    document.getElementById("view").dispatchEvent(new DragEvent("drop", { dataTransfer, bubbles: true, cancelable: true }));
    while (writethen.session === before || !writethen.view.lines.length) await new Promise((done) => setTimeout(done));
    tell("open and show", [performance.now() - from], [parts]);

    const pages = writethen.view.pages.length;
    const go = (page) => {
      writethen.act((s) => s.call("go_to_page", page));
      writethen.act((s) => s.call("click", 200, writethen.view.scroll + 300, 1));
    };
    for (const [name, page] of [["the start", 1], ["the middle", pages >> 1], ["the end", pages]]) {
      go(page);
      await time(`a letter at ${name}`, 25, (s) => s.say("type", "n"));
    }
    go(pages >> 1);
    await time("a space", 15, (s) => s.say("type", " "));
    await time("BackSpace", 15, key("BackSpace"));
    await step("Return", key("Return"));
    await time("an arrow", 15, key("Right"));
    await time("Go to Page: the last", 4, (s, k) => s.call("go_to_page", k % 2 ? 1 : pages));
    go(2);
    writethen.act((s) => { for (let k = 0; k < 7; k++) s.say("key", "super+shift+Down"); });
    writethen.act(key("alt+c"));
    go(pages >> 1);
    await step("Paste of a page", key("alt+v"));
    await step("Body Style changed", (s) => {
      s.call("style_list", 4, 1);
      s.call("size", 13);
      s.say("key", "Return");
    });
    go(pages);
    writethen.act((s) => s.say("type", "zebra "));
    go(1);
    await time("Find, at the end of the text", 1, (s) => s.find("zebra", "", 0, 1));
    await step("Replace All", (s) => {
      s.find("machine", "engine", 0, 4);
      s.say("key", "Return");
    });
    const list = await (await fetch("words/english.txt")).text();
    const words = Session.words(list);
    writethen.act((s) => s.setWords([words]));
    go(1);
    await time("Check Spelling, to the first", 1, (s) => { s.call("spelling", 0); s.call("spelling", 1); });
    await time("Check Spelling, the next", 1, (s) => s.call("spelling", 1));
    writethen.act((s) => s.call("spelling", 6));
    writethen.act(key("alt+a"));
    await time("Select All", 3, key("alt+a"));
    await step("bold for all", key("alt+b"));
    await step("Cut of all", key("alt+x"));
    await time("Undo", 1, (s) => s.call("undo"));
    go(pages >> 1);
    await time("saving", 3, (s) => s.bytes("save"));
    await time("the pages for printing", 1, (s) => s.json("print_json"));
    writethen.act((s) => s.call("show_view", 2));
    await time("a letter in Footnote View", 15, (s) => s.say("type", "n"));
    writethen.act((s) => s.call("show_view", 0));
    // What is kept against a crash while somebody types.
    for (let k = 0; k < 3; k++) {
      writethen.act((s) => s.say("type", "n"));
      await frame();
      parts = {};
      const from = performance.now();
      writethen.session.bytes("copy");
      copies.push(performance.now() - from);
    }
    tell("a copy for recovery", copies, copies.map(() => ({})));
    const somewhere = async (name, times) => {
      const [took, of] = [[], []];
      for (let k = 0; k < times; k++) {
        go(1 + ((k * 7) % pages));
        await frame();
        parts = {};
        const from = performance.now();
        writethen.act((s) => s.say("type", "n "));
        took.push(performance.now() - from);
        of.push(parts);
        parts = {};
      }
      tell(name, took, of);
    };
    await somewhere("a word somewhere, 1000 steps", 1000);
    go(pages >> 1);
    writethen.act(key("Right"));
    window.took = [];
    let pressed;
    addEventListener("keydown", () => (pressed = performance.now()), true);
    // The page has done with the key when it gets to this.
    addEventListener("input", () => setTimeout(() => window.took.push(performance.now() - pressed)), true);
    return rows;
  });
  for (let k = 0; k < 40; k++) {
    await page.keyboard.press("n");
    await page.waitForFunction((k) => window.took.length > k, k);
  }
  const keys = (await page.evaluate(() => window.took)).sort((a, b) => a - b);
  rows.push(["a letter from the keyboard", keys[20], keys.at(-1), rows.at(-1)[3], "with what the browser does"]);
  const wide = (text, n) => String(text).padStart(n);
  console.log(`${"ms".padEnd(34)}${wide("usual", 9)}${wide("at most", 9)}${wide("memory", 10)}  of which`);
  for (const [name, usual, most, megabytes, of] of rows) {
    console.log(`${name.padEnd(34)}${wide(usual.toFixed(1), 9)}${wide(most.toFixed(1), 9)}${wide(megabytes, 7)} MB  ${of}`);
  }
});
