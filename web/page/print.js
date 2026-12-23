// File ▸ Print… and Print Preview: the core's printed pages, drawn page by page.

import { drawPrinted } from "./draw.js";

/** One printed page as a canvas with `scale` pixels to the point. */
function pageCanvas(session, { paper: [width, height] }, page, scale) {
  const canvas = Object.assign(document.createElement("canvas"), {
    width: Math.round(width * scale), height: Math.round(height * scale),
  });
  const c = canvas.getContext("2d");
  c.scale(scale, scale);
  c.fillStyle = "#fff";
  c.fillRect(0, 0, width, height);
  drawPrinted(c, page, (id) => session.picture(id));
  return canvas;
}

/** Prints through the browser: every page a picture of 288 dots to the inch as large as the paper. */
export async function printDocument(session) {
  const printed = session.json("print_json");
  const size = printed.paper.map((n) => (n * printed.scale) / 100);
  const box = document.getElementById("print");
  const style = document.createElement("style");
  style.textContent = `@page { size: ${size[0]}pt ${size[1]}pt; margin: 0 }
    #print img { width: ${size[0]}pt; height: ${size[1]}pt }`;
  const images = [];
  for (const page of printed.pages) {
    const canvas = pageCanvas(session, printed, page, 4);
    const blob = await new Promise((resolve) => canvas.toBlob(resolve));
    const image = Object.assign(new Image(), { src: URL.createObjectURL(blob), alt: `Page ${page.number}` });
    await image.decode();
    images.push(image);
  }
  box.replaceChildren(style, ...images);
  window.addEventListener("afterprint", () => {
    images.forEach((i) => URL.revokeObjectURL(i.src));
    box.replaceChildren();
  }, { once: true });
  window.print();
}

/** Print Preview: the pages reduced to fit beside a panel with its views; a click on a page shows
    it at full size, another puts it back. Resolves when it is left, to "Print" or "Done". */
export function preview(session) {
  const printed = session.json("print_json");
  const [width, height] = printed.paper;
  const count = printed.pages.length;
  const box = document.getElementById("preview");
  let [first, view, whole] = [0, 1, null];
  return new Promise((resolve) => {
    const desk = Object.assign(document.createElement("div"), { className: "sheets", tabIndex: 0 });
    const panel = document.createElement("div");
    panel.className = "panel";
    const place = Object.assign(document.createElement("p"), { ariaLive: "polite" });
    const make = (label, run, props = {}) => {
      const button = Object.assign(document.createElement("button"), { type: "button", textContent: label, ...props });
      button.onclick = run;
      return button;
    };
    const views = [["One page", 1], ["Two pages", 2], ["Many pages", 0]].map(([label, n]) =>
      make(label, () => ((view = n), (whole = null), draw())));
    const turn = (by) => {
      first = Math.max(0, Math.min(count - 1, first + by * (view || 1)));
      whole &&= printed.pages[first] && first + 1;
      draw();
    };
    const [back, on] = [make("◀", () => turn(-1), { ariaLabel: "Page back" }), make("▶", () => turn(1), { ariaLabel: "Page on" })];
    const leave = (answer) => {
      box.hidden = true;
      box.replaceChildren();
      seen.disconnect();
      resolve(answer);
    };
    const draw = () => {
      views.forEach((b, k) => (b.ariaPressed = [1, 2, 0][k] === view));
      const [gap, room] = [12, { width: desk.clientWidth - 32, height: desk.clientHeight - 32 }];
      if (!(room.width > 0 && room.height > 0)) return;
      const pages = whole ? [whole - 1] : view ? [first, first + 1].slice(0, view).filter((p) => p < count) : printed.pages.map((_, p) => p);
      const fitting = (across) => {
        const down = Math.ceil(pages.length / across);
        return Math.min((room.width - gap * (across - 1)) / across / width, (room.height - gap * (down - 1)) / down / height);
      };
      // Many pages lie in as many rows as let them be largest; the others beside each other.
      const reduced = view ? fitting(view) : Math.max(...pages.map((_, n) => fitting(n + 1)));
      const scale = whole ? 1 : Math.max(0.08, reduced);
      const sharp = scale * (window.devicePixelRatio || 1);
      desk.replaceChildren(...pages.map((p) => {
        const canvas = pageCanvas(session, printed, printed.pages[p], sharp);
        canvas.style.width = `${width * scale}px`;
        canvas.title = `Page ${printed.pages[p].number}`;
        canvas.onclick = () => ((whole = whole ? null : p + 1), whole && (first = p), draw());
        return canvas;
      }));
      desk.classList.toggle("whole", !!whole);
      const last = pages.at(-1);
      place.textContent = pages.length > 1
        ? `Pages ${printed.pages[pages[0]].number}–${printed.pages[last].number}` : `Page ${printed.pages[last].number}`;
      place.textContent += ` of ${count}`;
      back.disabled = !view || first === 0;
      on.disabled = !view || first + view >= count;
    };
    const turns = document.createElement("div");
    turns.append(back, on);
    const heading = Object.assign(document.createElement("h2"), { textContent: "Views" });
    panel.append(heading, ...views, turns, place, make("Print…", () => leave("Print")), make("Done", () => leave("Done"), { className: "default" }));
    box.replaceChildren(desk, panel);
    box.hidden = false;
    box.onkeydown = (e) => {
      const by = { PageDown: 1, ArrowRight: 1, PageUp: -1, ArrowLeft: -1 }[e.key];
      if (by) turn(by);
      else if (e.key === "Escape") leave("Done");
      else return;
      e.preventDefault();
    };
    const seen = new ResizeObserver(draw);
    seen.observe(desk);
    desk.focus();
  });
}
