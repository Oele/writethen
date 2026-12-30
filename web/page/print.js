// File ▸ Print… and Print Preview: the core's printed pages, drawn page by page.

import { IOS } from "./core.js";
import { drawPrinted } from "./draw.js";
import { host } from "./host.js";
import { Paper } from "./paper.js";
import { dress, element } from "./words.js";

/** One printed page as a canvas with `scale` pixels to the point; `whole` makes numbers of pixels whole. */
function pageCanvas(session, { paper: [width, height] }, page, scale, whole = Math.round) {
  const canvas = Object.assign(document.createElement("canvas"), { width: whole(width * scale), height: whole(height * scale) });
  const c = canvas.getContext("2d");
  c.scale(scale, scale);
  c.fillStyle = "#fff";
  c.fillRect(0, 0, width, height);
  drawPrinted(c, page, (id) => session.picture(id));
  return canvas;
}

/** One as SVG, with real text, and what waits for its pictures; or null if it has something that is for a canvas only. */
function drawSheet(session, { paper }, page) {
  const drawn = new Paper(...paper);
  try {
    drawPrinted(drawn, page, (id) => session.picture(id));
  } catch {
    // Nobody needs its pictures now, whether they can be shown or not.
    void Promise.allSettled(drawn.pictures);
    return null;
  }
  return { sheet: drawn.sheet, ready: Promise.all(drawn.pictures) };
}
/** The same once its pictures are there; null also if this browser cannot do them. */
async function pageSheet(session, printed, page) {
  const drawn = drawSheet(session, printed, page);
  return drawn && drawn.ready.then(() => drawn.sheet, () => null);
}
/** One as a picture of 288 dots to the inch. */
async function pageImage(session, printed, page) {
  const canvas = pageCanvas(session, printed, page, 4);
  const blob = await new Promise((resolve) => canvas.toBlob(resolve));
  canvas.width = 0; // Its memory goes now, not when somebody looks for it.
  const image = Object.assign(new Image(), { alt: `Page ${page.number}`, src: URL.createObjectURL(blob) });
  await image.decode();
  return image;
}

/** So many pages are made at a time: a picture takes 30 MB until it is one. */
const AT_ONCE = 4;
/** After so many milliseconds the page says that it is at work. */
const LONG = 500;
/** So many milliseconds at a time the page may be deaf. */
const BRIEF = 50;

/** Tells how many pages are ready, if they take long: `begins` is for so many, `ready` for each of them. */
function atWork() {
  const told = document.getElementById("printing");
  const bar = told.querySelector("progress");
  let wait;
  return {
    begins: (count) => {
      Object.assign(bar, { max: count, value: 0 });
      wait = setTimeout(() => (told.hidden = false), LONG);
    },
    ready: () => (bar.value += 1),
    ends: () => {
      clearTimeout(wait);
      told.hidden = true;
    },
  };
}

/** The document that is being printed, and when that is done: `#print` has room for one at a time. */
let now = null;
/** Prints a document. Asked again before its pages are with the printer, as with a key that is held a little too long,
    it is the same print. */
export async function printDocument(session) {
  if (now?.session === session) return;
  while (now) await now.done.catch(() => {});
  now = { session, done: print(session).finally(() => (now = null)) };
  await now.done;
}
/** Frees a document that gives way to another; one that is being printed is asked for its pictures until that is done. */
export function closeDocument(session) {
  const close = () => session.close();
  if (now?.session === session) now.done.then(close, close);
  else close();
}
/** For Print in the browser's own menu, which says that it begins and waits for nothing: puts the pages there at once,
    unless they are there. */
export function showPages(session) {
  const box = document.getElementById("print");
  if (box.firstChild) return;
  const printed = session.json("print_json");
  const pages = printed.pages.map((page) => {
    const drawn = drawSheet(session, printed, page);
    drawn?.ready.catch(() => {});
    return drawn?.sheet ?? pageCanvas(session, printed, page, 4);
  });
  box.replaceChildren(onPaper(sizeOf(printed)), ...pages);
  window.addEventListener("afterprint", () => box.replaceChildren(), { once: true });
}

/** How large the paper is, in points. */
const sizeOf = ({ paper, scale }) => paper.map((n) => (n * scale) / 100);
/** The style that makes the browser take paper of that size. */
function onPaper([width, height]) {
  const style = document.createElement("style");
  // Each page is a little shorter than the paper, and what is left out of it is white: WebKit counts the pixels of a
  // sheet in whole numbers, and puts what is over on a sheet of its own.
  // On an iPhone and an iPad the user chooses the paper, and its edges stay white, most of all above and below: as wide as
  // what is left a page was too high, and an empty sheet came after each. A4 across has room for 93 % and the others
  // for more; an A4 page on US Letter would need 87 %.
  const size = IOS ? "width: 92%; height: auto; margin-inline: auto"
    : `width: ${width}pt; height: calc(${height}pt - 2px); object-fit: cover; object-position: top`;
  style.textContent = `@page { size: ${width}pt ${height}pt; margin: 0 }
    #print > * { ${size} }`;
  return style;
}

/** Prints through the browser or the program round the page. Each page is SVG as large as the paper, so that text is
    text there too, or else a picture. A program that prints a sheet at a time gets a canvas that is drawn while it
    prints, which leaves text a text too. */
async function print(session) {
  const printed = session.json("print_json");
  const size = sizeOf(printed);
  const box = document.getElementById("print");
  const style = onPaper(size);
  const work = atWork();
  if (host?.sheets) {
    // Chromium rounds the size of what a canvas has drawn down to 64ths, and the whole page with it: so it gets just
    // four pixels to each of CSS's, of which there are 96 to the inch.
    const dots = (4 * 96 * printed.scale) / 7200;
    const draw = () => {
      const { sheet, nth, count } = host.sheet();
      if (nth === 0) work.begins(count);
      const canvas = pageCanvas(session, printed, printed.pages[sheet], dots, (n) => 4 * Math.floor(n / 4));
      Object.assign(canvas.style, { width: `${canvas.width / 4}px`, height: `${canvas.height / 4}px` });
      box.replaceChildren(style, canvas);
      work.ready();
    };
    window.addEventListener("beforeprint", draw);
    return host.print(...size, printed.pages.length).finally(() => {
      window.removeEventListener("beforeprint", draw);
      work.ends();
      box.replaceChildren();
    });
  }
  const pages = printed.pages.map(() => null);
  let next = 0;
  let since = performance.now();
  const some = async () => {
    while (next < pages.length) {
      const k = next++;
      const page = printed.pages[k];
      if (performance.now() - since > BRIEF) {
        await new Promise((resolve) => setTimeout(resolve));
        since = performance.now();
      }
      pages[k] = (await pageSheet(session, printed, page)) ?? (await pageImage(session, printed, page));
      work.ready();
    }
  };
  work.begins(pages.length);
  try {
    await Promise.all(Array.from({ length: AT_ONCE }, some));
  } finally {
    work.ends();
  }
  box.replaceChildren(style, ...pages);
  const done = () => {
    pages.forEach((page) => page.src && URL.revokeObjectURL(page.src));
    box.replaceChildren();
  };
  if (host) return host.print(...size, pages.length).finally(done);
  window.addEventListener("afterprint", done, { once: true });
  window.print();
}

const ICONS = {
  one: "M7 4h10v16H7z",
  two: "M3 6h8v12H3zM13 6h8v12h-8z",
  many: "M4 3h4v5H4zM10 3h4v5h-4zM16 3h4v5h-4zM4 10h4v5H4zM10 10h4v5h-4zM16 10h4v5h-4zM4 17h4v4H4zM10 17h4v4h-4zM16 17h4v4h-4z",
  oneFacing: "M3 6h9v12H3zM12 6h9v12h-9z",
  twoFacing: "M6 3h6v8H6zM12 3h6v8h-6zM6 13h6v8H6zM12 13h6v8h-6z",
  manyFacing: "M3 4h4v6H3zM7 4h4v6H7zM13 4h4v6h-4zM17 4h4v6h-4zM3 14h4v6H3zM7 14h4v6H7zM13 14h4v6h-4zM17 14h4v6h-4z",
  zoom: "M10 4a6 6 0 1 0 .1 0zM14.5 14.5l6 6M7 10h6M10 7v6",
  shrink: "M10 4a6 6 0 1 0 .1 0zM14.5 14.5l6 6M7 10h6",
  hand: "M8 12V6a1.5 1.5 0 0 1 3 0v5M11 10V4.5a1.5 1.5 0 0 1 3 0V11M14 6.5a1.5 1.5 0 0 1 3 0V12M17 9a1.5 1.5 0 0 1 3 0v5c0 4-2.500 7-6.500 7-3 0-4.500-1.500-6-4l-3-5c-.8-1.400 1-2.800 2.200-1.500L8 13",
  go: "M9 3h11v18H9v-5M9 8V3M3 12h11M10.500 8.500L14 12l-3.500 3.500",
};
const STEP = 80; // how many pixels of scrolling turn a row of pages
const INSET = 8; // grey kept free around the core's room

/** The view and Facing the preview was left with: it opens with them again, as WriteNow. */
const kept = { view: 0, facing: false };

/** Print Preview (spec/screen.md): the pages reduced beside a panel with views and tools. The core
    says where they lie. Resolves when it is left, to "Print", "Done", or the index of the page to
    go to in the document. */
export function preview(session) {
  const printed = session.json("print_json");
  const [width, height] = printed.paper;
  const count = printed.pages.length;
  // Page Setup can have them begin with another number than 1.
  const last = printed.pages.at(-1).number;
  const box = document.getElementById("preview");
  let { view, facing } = kept;
  let [first, whole, tool] = [session.call("selection_page"), null, "zoom"];
  let shown; // the core's layout
  let drawn = new Map(); // pages drawn at the present size
  const icon = (path) => {
    const picture = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    picture.setAttribute("viewBox", "0 0 24 24");
    picture.setAttribute("aria-hidden", "true");
    picture.innerHTML = `<path d="${path}"/>`;
    return picture;
  };

  return new Promise((resolve) => {
    const sheets = element("div", { className: "sheets", tabIndex: 0, role: "group", ariaLabel: "Pages" });
    const layer = element("div", { className: "layer" });
    const length = element("div", { className: "length" });
    sheets.append(layer, length);
    const place = element("p", { ariaLive: "polite" });
    const button = (run) => element("button", { type: "button", onclick: run });
    const views = [0, 1, 2].map((k) => button(() => ((view = kept.view = k), draw())));
    const tools = ["zoom", "hand", "go"].map((name) => button(() => ((tool = name), draw())));
    const check = element("input", { type: "checkbox", ariaLabel: "Facing", onchange: () => ((facing = kept.facing = check.checked), draw()) });
    const mark = (b, name, title, pressed) => {
      b.replaceChildren(icon(ICONS[name]));
      dress(b, { title });
      b.ariaPressed = pressed;
    };

    const leave = (answer) => {
      box.hidden = true;
      box.replaceChildren();
      seen.disconnect();
      resolve(answer);
    };
    /** A page's canvas, `across` by `down` pixels. */
    const sheet = (page, across, down) => {
      const key = `${page} ${across}`;
      let canvas = drawn.get(key);
      if (!canvas) {
        canvas = pageCanvas(session, printed, printed.pages[page], (across / width) * (window.devicePixelRatio || 1));
        dress(canvas, { title: `Page ${printed.pages[page].number}` }).role = "img";
        drawn.set(key, canvas);
      }
      Object.assign(canvas.style, { width: `${across}px`, height: `${down}px` });
      canvas.onclick = (e) => pick(page, e, canvas.getBoundingClientRect());
      return canvas;
    };
    const put = (e, r) => {
      Object.assign(e.style, {
        left: `${r.x + INSET}px`, top: `${r.y + INSET}px`, width: `${r.width}px`, height: `${r.height}px`,
      });
      return e;
    };

    /** A click on a page with the magnifier or the third tool. */
    const pick = (page, e, r) => {
      if (tool === "go") return leave(page);
      if (tool !== "zoom") return;
      if (whole !== null) {
        whole = null;
        return draw();
      }
      whole = page;
      const at = [((e.clientX - r.left) * width) / r.width, ((e.clientY - r.top) * height) / r.height];
      draw();
      sheets.scrollTo(at[0] + INSET - sheets.clientWidth / 2, session.call("preview_zoomed", sheets.clientHeight, at[1]));
    };

    const draw = (turn = 0) => {
      const room = [sheets.clientWidth - 2 * INSET, sheets.clientHeight - 2 * INSET];
      if (!(room[0] > 0 && room[1] > 0)) return;
      const small = whole === null;
      if (small && tool === "hand") tool = "zoom";
      const suffix = facing ? "Facing" : "";
      const names = facing ? ["One Spread", "Two Spreads", "Many Spreads"] : ["One Page", "Two Pages", "Many Pages"];
      ["one", "two", "many"].forEach((name, k) => mark(views[k], name + suffix, names[k], view === k));
      mark(tools[0], small ? "zoom" : "shrink", small ? "Magnify Where You Click" : "Back to the Whole Page", tool === "zoom");
      mark(tools[1], "hand", "Move the Page", tool === "hand");
      mark(tools[2], "go", "Go to the Page You Click, in the Document", tool === "go");
      for (const b of [...views, check]) b.disabled = !small;
      check.checked = facing;
      tools[1].disabled = small;
      sheets.dataset.tool = small || tool !== "zoom" ? tool : "shrink";
      sheets.classList.toggle("whole", !small);
      if (!small) {
        const canvas = sheet(whole, width, height);
        canvas.removeAttribute("data-page");
        Object.assign(canvas.style, { left: "", top: "" });
        layer.replaceChildren(canvas);
        length.style.height = "0";
        dress(place, { textContent: `Page ${printed.pages[whole].number} of ${last}` });
        return;
      }
      const size = shown?.pages[0]?.rect.width;
      shown = session.json("preview_json", ...room, count, view, facing ? 1 : 0, first, turn);
      first = shown.first;
      if (shown.pages[0].rect.width !== size) drawn = new Map();
      layer.replaceChildren(
        ...shown.blanks.map((r) => put(element("div", { className: "blank" }), r)),
        ...shown.pages.map((p) => put(sheet(p.page, p.rect.width, p.rect.height), p.rect)),
        ...shown.pages.filter((p) => p.label).map((p) =>
          put(element("span", { className: "number", textContent: printed.pages[p.page].number }), p.label)),
      );
      length.style.height = `${(shown.rows - shown.visible) * STEP}px`;
      const from = printed.pages[shown.pages[0].page].number;
      const to = printed.pages[shown.pages.at(-1).page].number;
      dress(place, { textContent: from === to ? `Page ${from} of ${last}` : `Pages ${from}–${to} of ${last}` });
      if (Math.round(sheets.scrollTop / STEP) !== shown.row) sheets.scrollTop = shown.row * STEP;
    };
    sheets.onscroll = () => {
      const row = Math.round(sheets.scrollTop / STEP);
      if (whole === null && shown && row !== shown.row) draw(row - shown.row);
    };
    sheets.onpointerdown = (e) => {
      if (tool !== "hand" || whole === null || e.button) return;
      e.preventDefault();
      sheets.setPointerCapture(e.pointerId);
      const [x, y] = [sheets.scrollLeft + e.clientX, sheets.scrollTop + e.clientY];
      sheets.onpointermove = (m) => sheets.scrollTo(x - m.clientX, y - m.clientY);
      sheets.onpointerup = sheets.onpointercancel = () => (sheets.onpointermove = null);
    };

    const heading = (textContent) => element("h2", { textContent });
    box.replaceChildren(sheets, element("div", { className: "panel" },
      heading("Views"), element("div", {}, ...views), element("label", {}, check, element("span", { textContent: "Facing" })),
      heading("Tools"), element("div", {}, ...tools), place,
      dress(button(() => leave("Print")), { textContent: "Print…" }),
      dress(Object.assign(button(() => leave("Done")), { className: "default" }), { textContent: "Done" })));
    // A click on a button leaves the keyboard with the pages, so that Return still means Done.
    box.querySelector(".panel").onmousedown = (e) => e.target.closest("button") && e.preventDefault();
    box.hidden = false;
    box.onkeydown = (e) => {
      const page = sheets.clientHeight - 2 * INSET;
      const [rows, pixels] = {
        PageDown: [shown.visible, page], PageUp: [-shown.visible, -page], Home: [-shown.rows, -height], End: [shown.rows, height],
        ArrowDown: [1, 8], ArrowUp: [-1, -8], ArrowRight: [1, 0], ArrowLeft: [-1, 0],
      }[e.key] ?? [];
      if (e.key === "Escape" || (e.key === "." && (e.metaKey || e.ctrlKey))) leave("Done");
      else if (e.key === "Enter" && !(e.target.tagName === "BUTTON" && e.target.matches(":focus-visible"))) leave("Done");
      else if (rows === undefined) return;
      else if (whole !== null) sheets.scrollBy(0, pixels);
      else draw(rows);
      e.preventDefault();
    };
    // Now, and not in the next frame: a key can come before that.
    draw();
    const seen = new ResizeObserver(() => draw());
    seen.observe(sheets);
    sheets.focus();
  });
}
