// Serves the page of WriteThen from a folder and asks the page things from outside, with no driver in the browser: a script
// before the page's own notes what the page hears, and runs what it is asked. So the browser is as a user has it.
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { isDeepStrictEqual } from "node:util";

const TYPES = {
  html: "text/html; charset=utf-8", js: "text/javascript", css: "text/css", wasm: "application/wasm", svg: "image/svg+xml",
  txt: "text/plain; charset=utf-8", ttf: "font/ttf", png: "image/png",
};
export const pause = (time) => new Promise((resolve) => setTimeout(resolve, time));

/** In the page, before anything else. */
function head(options) {
  const me = Math.random().toString(36).slice(2);
  window.me = me;
  window.faults = [];
  addEventListener("error", (e) => faults.push(e.message));
  addEventListener("unhandledrejection", (e) => faults.push(String(e.reason)));
  // GitHub's virtual Macs with Apple's processor draw on no canvas unless it does without the graphics processor.
  try {
    const tried = document.createElement("canvas").getContext("2d");
    tried.fillRect(0, 0, 1, 1);
    if (tried.getImageData(0, 0, 1, 1).data[3] !== 255) throw new Error("nothing drawn");
  } catch {
    window.without = true;
    const { getContext } = HTMLCanvasElement.prototype;
    HTMLCanvasElement.prototype.getContext = function (kind) { return getContext.call(this, kind, { willReadFrequently: true }); };
  }
  if (options.chosen) try { localStorage.setItem("writethen.look-chosen", "1"); } catch { /* nothing is kept */ }
  window.heard = [];
  const note = (e, more) => {
    const { target: t } = e;
    const of = t === window ? "window" : t === document ? "document" : `${t.localName ?? "?"}${t.id ? `#${t.id}` : ""}`;
    heard.push([Math.round(performance.now()), e.type, of, ...more]);
    if (heard.length > 3000) heard.splice(0, 1000);
    if (/^page|beforeunload|visibility/.test(e.type) && navigator.sendBeacon) navigator.sendBeacon(`/told?${me}`, JSON.stringify(heard.at(-1)));
  };
  for (const type of ["pointerdown", "pointerup", "pointercancel", "lostpointercapture", "click", "dblclick", "contextmenu", "gesturestart", "gesturechange", "gestureend"])
    addEventListener(type, (e) => note(e, [Math.round(e.clientX), Math.round(e.clientY), e.pointerType ?? "", e.scale ?? "", e.button, e.detail]), { capture: true, passive: true });
  // For a page that cannot prevent the press of the mouse. It comes before the page's own listeners.
  addEventListener("mousedown", (e) => window.deaf && Object.defineProperty(e, "preventDefault", { value: () => {} }), true);
  // What the browser makes of a touch besides, and whether the page prevented it.
  for (const type of ["mousedown", "mouseup", "mousemove"]) addEventListener(type, (e) => (type !== "mousemove" || e.target !== heard.over) && (heard.over = e.target, note(e, [Math.round(e.clientX), Math.round(e.clientY), e.defaultPrevented ? "prevented" : "not prevented"])));
  document.addEventListener("selectionchange", () => note({ type: "selectionchange", target: document.activeElement ?? document }, [document.activeElement?.selectionStart, document.activeElement?.selectionEnd]));
  // Whether the page itself moves what is selected in a field, or the browser does.
  const { setSelectionRange } = HTMLTextAreaElement.prototype;
  HTMLTextAreaElement.prototype.setSelectionRange = function (...to) {
    if (this.selectionStart !== to[0] || this.selectionEnd !== to[1]) note({ type: "page selects", target: this }, [this.selectionStart, this.selectionEnd, "->", ...to]);
    return setSelectionRange.apply(this, to);
  };
  let moves = 0;
  addEventListener("pointermove", (e) => (moves++ % 8 ? 0 : note(e, [Math.round(e.clientX), Math.round(e.clientY), e.buttons])), { capture: true, passive: true });
  for (const type of ["keydown", "keyup"]) addEventListener(type, (e) => note(e, [e.key, e.code, e.keyCode, e.isComposing]), true);
  for (const type of ["beforeinput", "input"]) addEventListener(type, (e) => note(e, [e.inputType, e.data, e.isComposing]), true);
  for (const type of ["compositionstart", "compositionupdate", "compositionend", "focusin", "focusout", "copy", "cut", "paste", "beforecopy"]) addEventListener(type, (e) => note(e, [e.data ?? ""]), true);
  addEventListener("paste", (e) => (window.pasted = [...e.clipboardData.types].map((type) => [type, e.clipboardData.getData(type).slice(0, 1500)]).concat([...e.clipboardData.files].map((f) => [f.name, f.type, f.size]))), true);
  for (const type of ["pagehide", "pageshow", "beforeunload", "visibilitychange", "focus", "blur", "beforeprint", "afterprint", "resize"])
    addEventListener(type, (e) => note(e, [e.persisted ?? "", document.visibilityState]));
  // When the page asks for paper, and how long it keeps what it wants on it.
  const { print } = window;
  window.print = () => { note({ type: "print called", target: window }, []); print.call(window); note({ type: "print returned", target: window }, []); };
  addEventListener("DOMContentLoaded", () => {
    const paper = document.getElementById("print");
    if (paper) new MutationObserver(() => note({ type: "on paper", target: paper }, [paper.childElementCount])).observe(paper, { childList: true });
  });
  document.addEventListener("scroll", () => note({ type: "root scroll", target: document }, [scrollX, scrollY]));
  visualViewport?.addEventListener("resize", () => note({ type: "vv resize", target: window }, [visualViewport.width, visualViewport.height, visualViewport.scale]));
  visualViewport?.addEventListener("scroll", () => note({ type: "vv scroll", target: window }, [visualViewport.offsetLeft, visualViewport.offsetTop, visualViewport.pageTop]));
  if (!options.silent) (async () => {
    for (;;) {
      try {
        const answer = await fetch(`/ask?${me}`, { method: "POST" });
        if (answer.status !== 200) continue;
        const { n, code, args } = await answer.json();
        let said;
        try { said = { value: await (0, eval)(`(${code})`)(...args) }; } catch (error) { said = { error: `${error}` }; }
        await fetch(`/said?${n}`, { method: "POST", body: JSON.stringify(said) });
      } catch { await new Promise((then) => setTimeout(then, 300)); }
    }
  })();
}

/** Serves `folder`; `options` can change what the next page gets. */
export async function serve(folder, options = { chosen: true }) {
  const questions = []; // that no page has yet
  const answers = new Map();
  const waiting = []; // pages that wait for a question
  const told = []; // what pages said as they went
  let count = 0;
  const give = () => {
    while (questions.length && waiting.length) {
      const { response } = waiting.pop(); // the newest page
      if (response.writableEnded || response.destroyed) continue;
      response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(questions.shift()));
    }
  };
  const server = createServer(async (request, response) => {
    const { pathname, search } = new URL(request.url, "http://localhost");
    if (request.method === "POST") {
      const sent = await new Response(request).text().catch(() => "");
      if (pathname === "/ask") {
        const page = { response };
        waiting.push(page);
        setTimeout(() => {
          if (waiting.includes(page)) waiting.splice(waiting.indexOf(page), 1);
          if (!response.writableEnded) response.writeHead(204).end();
        }, 20_000);
        response.on("close", () => waiting.includes(page) && waiting.splice(waiting.indexOf(page), 1));
        return give();
      }
      if (pathname === "/said") answers.get(Number(search.slice(1)))?.(JSON.parse(sent));
      if (pathname === "/told") told.push(`${search.slice(1)} ${sent}`);
      return response.end();
    }
    const name = pathname === "/" ? "index.html" : pathname.slice(1).replace(/\/$/, "/index.html");
    let content = name.includes("..") ? null : await readFile(`${folder}/${name}`).catch(() => null);
    if (name === "index.html") content = String(content).replace("<title>", () => `<script>(${head})(${JSON.stringify(options)})</script><title>`);
    response.writeHead(content ? 200 : 404, { "content-type": TYPES[name.split(".").at(-1)] ?? "application/octet-stream", ...(options.headers ?? {}) });
    response.end(content || "");
  });
  await new Promise((resolve) => server.listen(options.port ?? 0, "127.0.0.1", resolve));
  /** Calls a function in the page that came last. */
  const there = (f, ...args) => new Promise((resolve, reject) => {
    const n = ++count;
    const late = setTimeout(() => (answers.delete(n), questions.splice(0), reject(new Error("the page does not answer"))), options.patience ?? 25_000);
    answers.set(n, ({ value, error }) => (clearTimeout(late), answers.delete(n), error ? reject(new Error(error)) : resolve(value)));
    questions.push({ n, code: String(f), args });
    give();
  });
  const close = () => new Promise((resolve) => (server.close(resolve), server.closeAllConnections()));
  return { address: `http://127.0.0.1:${server.address().port}/`, port: server.address().port, there, told, options, close };
}

/** Waits until `get` gives `wanted`, or for which `wanted` says yes; gives what it was. */
export async function becomes(what, get, wanted, patience = 10_000) {
  const end = Date.now() + patience;
  for (;;) {
    const actual = await get();
    if (typeof wanted === "function" ? wanted(actual) : isDeepStrictEqual(actual, wanted)) return actual;
    if (Date.now() > end) throw new Error(`${what}: ${JSON.stringify(actual)}${typeof wanted === "function" ? "" : ` instead of ${JSON.stringify(wanted)}`}`);
    await pause(100);
  }
}

/** What the page shows, for a look at it in the log. */
export const state = () => {
  const { session, view } = window.writethen ?? {};
  const desk = document.getElementById("desk").getBoundingClientRect();
  const keys = document.getElementById("keys");
  const at = view?.caret && window.writethen.pages.toScreen(view.caret.x, view.caret.y);
  const vv = visualViewport;
  return {
    text: session?.text("export", 0)?.slice(0, 200), selected: view?.selected, caret: at?.map(Math.round), caretHigh: view?.caret && Math.round(view.caret.height * window.writethen.pages.zoom),
    zoom: window.writethen?.pages.zoom, focus: document.activeElement?.id || document.activeElement?.localName, hasFocus: document.hasFocus(),
    window: [innerWidth, innerHeight], root: [document.documentElement.clientWidth, document.documentElement.clientHeight, scrollX, scrollY],
    vv: [vv.width, vv.height, vv.offsetLeft, vv.offsetTop, vv.scale].map((n) => Math.round(n * 100) / 100),
    desk: [desk.left, desk.top, desk.right, desk.bottom].map(Math.round), scrolled: [document.getElementById("desk").scrollLeft, document.getElementById("desk").scrollTop],
    keys: keys && [keys.style.left, keys.style.top, keys.style.height, keys.selectionStart, keys.selectionEnd, keys.value.length],
    dialog: document.querySelector("#dialog[open]")?.textContent.replace(/\s+/g, " ").slice(0, 200) ?? null, without: !!window.without, faults: window.faults.splice(0),
  };
};

/** Where the middle of a word of the text is on the page; it has to be in the window. */
export const wordAt = async (wanted) => {
  const { widthOf } = await import("/core.js");
  for (const line of window.writethen.view.lines) for (const p of line.pieces) {
    const k = p.text?.indexOf(wanted) ?? -1;
    if (k < 0) continue;
    const wide = (text) => [...text].reduce((sum, c) => sum + widthOf(p.font, p.size, p.style, c), 0);
    return window.writethen.pages.toScreen(p.x + wide(p.text.slice(0, k)) + wide(wanted) / 2, line.top + line.height / 2).map(Math.round);
  }
  return null;
};
