// Classic's window (classic.css) goes where the hand puts it: dragged by its title bar and sized at its corner, and
// a double click on the title, or the zoom box, makes it as large as the desk and then what it was again. That is
// kept. Numbers are pixels, from the corner of the desk below the menus; without one the window has the paper's
// width, or goes down to the desk's end. And the panels that look like windows are dragged by their title too.

import { keep, kept } from "./host.js";
import { element, inEnglish } from "./words.js";

const [KEPT, KEPT_PANELS] = ["writethen.window", "writethen.panels"];
const [LEAST_WIDTH, LEAST_HEIGHT] = [320, 224];
const root = document.documentElement;
const under = (menus) => menus.getBoundingClientRect().bottom;

/** Drags by `part` where it `may`, which gets the event: `begin` gives what is done with how far the pointer has gone,
    and `end` comes after it. */
function drags(part, may, begin, end) {
  part.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || !may(e)) return;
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
      if (move) end();
    }, { once: true });
  });
}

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
    return { left, top: top - under(menus), width, height };
  };
  /** Whether it can be moved: not in Modern, nor on a small screen. */
  const isLoose = () => getComputedStyle(sizeBox).display !== "none";

  for (const part of [title, sizeBox]) part.addEventListener("mousedown", (e) => e.preventDefault()); // The text keeps the keyboard.
  drags(title, (e) => e.target !== zoomBox && isLoose(), (e) => {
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
  }, store);
  drags(sizeBox, isLoose, () => {
    const from = is();
    const rim = parseFloat(getComputedStyle(root).getPropertyValue("--edge"));
    const most = root.clientWidth - rim - from.left;
    return (x, y) => {
      set({ left: from.left, top: from.top, width: Math.min(Math.max(from.width + x, LEAST_WIDTH), most), height: Math.max(from.height + y, LEAST_HEIGHT) });
      now.height = is().height;
    };
  }, store);
  const zoom = () => {
    set({ ...now, largest: now.largest ? undefined : true });
    store();
  };
  title.addEventListener("dblclick", (e) => e.target !== zoomBox && isLoose() && zoom());
  zoomBox.addEventListener("click", zoom);
}

/** The panels that look like windows: in Classic all of them, in Modern only the `loose` ones, which have a heading;
    the `bars` are parts of the page there. One stays where it opens until it is dragged, and is there again the next
    time. It stays whole on the desk, also when that gets smaller, and what was opened or pressed last is in front. */
export function buildPanels(bars, loose, menus) {
  for (const bar of bars) {
    bar.prepend(element("div", { className: "title", textContent: inEnglish(bar).ariaLabel, ariaHidden: "true" }));
  }
  const panels = [...bars, ...loose];
  let places = {}; // left and top, by the panel's name
  try { places = JSON.parse(kept(KEPT_PANELS)) ?? {}; } catch { /* as they open */ }
  const inFront = [];

  /** Puts it as near to where it was left as there is room for, and says where that is. */
  function put(panel) {
    const place = places[panel.id];
    if (!place) return;
    panel.dataset.moved = ""; // From here on it is as large as it will be there.
    const { width, height } = panel.getBoundingClientRect();
    const within = (at, least, most) => Math.max(least, Math.min(at, most));
    const at = [within(place[0], 0, root.clientWidth - width), within(place[1], under(menus), root.clientHeight - height)];
    ["--left", "--top"].forEach((name, k) => panel.style.setProperty(name, `${at[k]}px`));
    return at;
  }
  function toFront(panel) {
    if (inFront.includes(panel)) inFront.splice(inFront.indexOf(panel), 1);
    inFront.push(panel);
    inFront.forEach((p, k) => (p.style.zIndex = k)); // The menus are over the last one.
  }
  let open = [];
  const room = new ResizeObserver(() => {
    const now = panels.filter((panel) => !panel.hidden);
    now.forEach(put);
    now.filter((panel) => !open.includes(panel)).forEach(toFront);
    open = now;
  });
  for (const e of [root, ...panels]) room.observe(e);

  for (const panel of panels) {
    const onTitle = (e) => !!e.target.closest(".title, h2");
    panel.addEventListener("pointerdown", () => toFront(panel));
    // A field in it that has the keyboard keeps that.
    panel.addEventListener("mousedown", (e) => {
      const field = document.activeElement.closest("input, select");
      if (onTitle(e) && panel.contains(field)) e.preventDefault();
    });
    drags(panel, onTitle, () => {
      const { left, top } = panel.getBoundingClientRect();
      return (x, y) => {
        places[panel.id] = [left + x, top + y];
        places[panel.id] = put(panel);
      };
    }, () => keep(KEPT_PANELS, JSON.stringify(places)));
  }
}
