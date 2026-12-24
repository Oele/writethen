// Classic's window (classic.css) goes where the hand puts it: dragged by its title bar and sized at its corner, and
// a double click on the title, or the zoom box, makes it as large as the desk and then what it was again. That is
// kept. Numbers are pixels, from the corner of the desk below the menus; without one the window has the paper's
// width, or goes down to the desk's end.

import { keep, kept } from "./host.js";

const KEPT = "writethen.window";
const [LEAST_WIDTH, LEAST_HEIGHT] = [320, 224];
const root = document.documentElement;

/** `frame` is the window, `menus` what is above the desk. */
export function buildWindow(frame, title, zoomBox, sizeBox, menus) {
  let now = {}; // first.js has shown it so
  try { now = JSON.parse(kept(KEPT)) ?? {}; } catch { /* as it opens */ }

  function set(next) {
    now = next;
    for (const name of ["left", "top", "width", "height"]) {
      if (now[name] === undefined) root.style.removeProperty(`--window-${name}`);
      else root.style.setProperty(`--window-${name}`, `${now[name]}px`);
    }
    root.toggleAttribute("data-largest", !!now.largest);
  }
  const store = () => keep(KEPT, JSON.stringify(now));
  const is = () => {
    const { left, top, width, height } = frame.getBoundingClientRect();
    return { left, top: top - menus.getBoundingClientRect().bottom, width, height };
  };
  /** Whether it can be moved: not in Modern, nor on a small screen. */
  const isLoose = () => getComputedStyle(sizeBox).display !== "none";

  /** Drags `part`: `begin` gives what is done with how far the pointer has gone. */
  function drags(part, begin) {
    part.addEventListener("mousedown", (e) => e.preventDefault()); // The text keeps the keyboard.
    part.addEventListener("pointerdown", (e) => {
      if (e.button !== 0 || e.target === zoomBox || !isLoose()) return;
      part.setPointerCapture(e.pointerId);
      let move;
      const go = (m) => {
        const by = [m.clientX - e.clientX, m.clientY - e.clientY];
        if (!move && Math.hypot(...by) < 3) return;
        move ??= begin(e);
        move(...by);
      };
      part.addEventListener("pointermove", go);
      part.addEventListener("lostpointercapture", () => {
        part.removeEventListener("pointermove", go);
        if (move) store();
      }, { once: true });
    });
  }
  drags(title, (e) => {
    const from = is();
    if (now.largest) {
      // As large as it was, with the same part of its title under the pointer.
      set({ ...now, largest: undefined });
      from.left = e.clientX - ((e.clientX - from.left) / from.width) * is().width;
    }
    return (x, y) => {
      set({ ...now, left: from.left + x, top: from.top + y });
      const { left, top } = is();
      Object.assign(now, { left, top });
    };
  });
  drags(sizeBox, () => {
    const from = is();
    const rim = parseFloat(getComputedStyle(root).getPropertyValue("--edge"));
    const most = root.clientWidth - rim - from.left;
    return (x, y) => {
      set({ left: from.left, top: from.top, width: Math.min(Math.max(from.width + x, LEAST_WIDTH), most), height: Math.max(from.height + y, LEAST_HEIGHT) });
      now.height = is().height;
    };
  });
  const zoom = () => {
    set({ ...now, largest: now.largest ? undefined : true });
    store();
  };
  title.addEventListener("dblclick", (e) => e.target !== zoomBox && isLoose() && zoom());
  zoomBox.addEventListener("click", zoom);
}
