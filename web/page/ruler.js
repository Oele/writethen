// The ruler: a scale with the margins' markers and the tabs, and the buttons for alignment,
// tabs and line spacing. Positions are points from the ruler's 0 (wt_format_json).

import { focusText } from "./dialogs.js";
import { numberField } from "./numbers.js";
import { dress, element, number, say } from "./words.js";

const SVG = "http://www.w3.org/2000/svg";
const svg = (tag, attributes, ...children) => {
  const e = document.createElementNS(SVG, tag);
  for (const [k, v] of Object.entries(attributes)) e.setAttribute(k, v);
  e.append(...children);
  return e;
};
const lines = (widths) => widths.map(([from, to], k) => `M${from} ${5 + 4 * k}H${to}`).join("");
const ALIGN = [
  ["Align left", lines([[3, 21], [3, 14], [3, 19], [3, 12]])],
  ["Justify", lines([[3, 21], [3, 21], [3, 21], [3, 21]])],
  ["Centre", lines([[3, 21], [7, 17], [4, 20], [8, 16]])],
  ["Align right", lines([[3, 21], [10, 21], [5, 21], [12, 21]])],
];
// Drawn round 0, their point on the scale: left, centre, right, decimal.
const TABS = [
  ["Left tab", "M-1 0v9l6-4.5z"], ["Centre tab", "M0 0l4.5 4.5L0 9l-4.5-4.5z"],
  ["Right tab", "M1 0v9l-6-4.5z"], ["Decimal tab", "M-4 1h8v8h-8zM-1.5 3.5v3h3v-3z"],
];

/** Which of several selected paragraphs a change is for: 1 with Shift, those with a ruler like the
    first one's; 2 with Command or Control, all by the same amount; 0 all alike. */
const held = (e) => (e.shiftKey ? 1 : e.metaKey || e.ctrlKey ? 2 : 0);

export function buildRuler(place, act) {
  const buttons = document.createElement("div");
  buttons.className = "buttons";
  const scale = dress(svg("svg", { class: "scale", role: "group" }), { ariaLabel: "Margins and tabs" });
  place.append(buttons, scale);
  let shown; // the ruler drawn
  let left = 0; // where the paper's left edge is on the scale
  let zoom = 1; // how many pixels a point has there
  /** Where on the scale a place of the ruler is. */
  const across = (x) => left + (shown.origin + x) * zoom;

  const button = (title, path, press) => {
    // Its name too: the picture has none.
    const b = element("button", { title }, svg("svg", { viewBox: "0 0 24 24", "aria-hidden": true }, svg("path", { d: path })));
    b.addEventListener("click", press);
    buttons.append(b);
    return b;
  };
  const gap = () => buttons.append(document.createElement("i"));
  const align = ALIGN.map(([title, path], k) => button(title, path, (e) => act((s) => s.call("ruler_align", k, held(e)))));
  gap();
  TABS.forEach(([title, path], k) => {
    // Without a mouse Return or the space bar puts one behind the last, on the next whole number.
    const b = button(`${title}: drag it onto the ruler, or press Return`, "", (e) => {
      if (e.detail !== 0) return;
      const last = Math.max(shown.left, ...shown.tabs.map((t) => t.at));
      const at = snap(Math.min((Math.floor(last / shown.number) + 1) * shown.number, shown.width));
      act((s) => s.call("ruler_tab", -1, at, k, held(e)));
      focusHandle(title, at);
    });
    b.classList.add("well");
    dress(b, { ariaLabel: title });
    b.querySelector("path").setAttribute("d", path);
    b.querySelector("path").setAttribute("transform", "translate(12 7)");
    b.addEventListener("pointerdown", (e) => drag(e, (at, m) => at !== null && act((s) => s.call("ruler_tab", -1, at, k, held(m))), path, title));
  });
  gap();
  const spacing = numberField(null, 1, 127, { decimals: true, ariaLabel: "Line spacing in points",
    title: "Line spacing: how many points high a line is, from 1 to 127" });
  const kind = element("select", { ariaLabel: "Kind of line spacing",
    title: "Fixed spacing stays as it is; flexible spacing grows with larger type" },
  ...["Flexible", "Fixed"].map((textContent, value) => element("option", { textContent, value })));
  // A point less or more: at once, and held down on after half a second, five points a second
  // (spec/ruler.md, R4). What it does while held is one step for Undo.
  for (const [title, by, gap] of [["Less line spacing", -1, 3], ["More line spacing", 1, 5]]) {
    const path = Array.from({ length: Math.ceil(15 / gap) }, (_, k) => `M3 ${5 + gap * k}H21`).join("");
    const press = (e, goingOn) => act((s) => s.call("ruler_space_by", by, held(e), goingOn));
    // A click that no pointer made: Return or the space bar.
    const b = button(title, path, (e) => e.detail === 0 && press(e, false));
    let next;
    b.addEventListener("mousedown", (e) => e.preventDefault()); // The text keeps the keyboard.
    b.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      b.setPointerCapture(e.pointerId);
      let keys = e;
      const again = () => {
        press(keys, true);
        next = setTimeout(again, 200);
      };
      press(e, false);
      next = setTimeout(again, 500);
      b.onpointermove = (m) => (keys = m);
    });
    for (const end of ["pointerup", "pointercancel"]) b.addEventListener(end, () => clearTimeout(next));
  }
  // What is no number is refused: Return says so, and who goes elsewhere finds the spacing as it is. Else Return goes
  // back to the text, which sets what was typed. After an arrow key, which does so too, the field keeps the keyboard.
  spacing.addEventListener("keydown", (e) => {
    if (/^Arrow(Up|Down)$/.test(e.key) && e.defaultPrevented) spacing.focus();
    if (e.key !== "Enter") return;
    e.preventDefault();
    if (spacing.number === null) spacing.reportValidity();
    else focusText();
  });
  // Escape goes back to the text as well (writethen.js), and before that the spacing is as it was.
  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && e.target === spacing) spacing.number = shown.spacing;
  }, true);
  // A press elsewhere sets what was typed before it does anything: it is not for the paragraph that is clicked, or for all
  // that a menu selects.
  window.addEventListener("pointerdown", (e) => document.activeElement === spacing && e.target !== spacing && focusText(), true);
  spacing.addEventListener("change", () => {
    if (spacing.number === null) spacing.number = shown.spacing;
    else act((s) => s.call("ruler_spacing", spacing.number, 0));
  });
  // A pop-up's change does not tell which keys are held.
  let keys = {};
  for (const kindOf of ["pointerdown", "pointerup", "keydown", "keyup"]) kind.addEventListener(kindOf, (e) => (keys = e));
  kind.addEventListener("change", () => act((s) => s.call("ruler_fixed", +kind.value, held(keys))));
  buttons.append(spacing, kind);

  // As the core does it (wt_format_json), so that what is dragged shows where it will land.
  const snap = (x) => Math.floor(Math.round(x / shown.step) * shown.step);

  /** In Modern what is held has its name on the scale, and its place there. A finger that only touches it sees the
      name for a while: nothing else would tell it. */
  function nameHeld(e, title) {
    if (isClassic()) return { tell: () => {}, end: () => {} };
    const text = svg("text", { y: 34, class: "held", "aria-hidden": true });
    scale.querySelector(".held")?.remove();
    const tell = (screenX, place) => {
      text.textContent = place === undefined ? say(title) : `${say(title)} ${number(+(place / shown.number).toFixed(2))}`;
      scale.append(text);
      const { left, width } = scale.getBoundingClientRect();
      text.setAttribute("x", Math.max(0, Math.min(screenX - left + 12, width - text.getComputedTextLength() - 4)));
    };
    tell(e.clientX);
    return { tell, end: (moved) => (moved || e.pointerType === "mouse" ? text.remove() : setTimeout(() => text.remove(), 2000)) };
  }

  /** Follows the pointer with `path` and gives where it is let go, or null off the scale; `from` is where on the ruler
      it was. */
  function drag(e, done, path, title, from) {
    e.preventDefault();
    const target = e.currentTarget;
    target.setPointerCapture(e.pointerId);
    const ghost = svg("path", { d: path, class: "ghost" });
    // What was taken beside the mark, or by its name, moves as far as the pointer does.
    const grip = from === undefined || isClassic() ? 0 : e.clientX - scale.getBoundingClientRect().left - across(from);
    const at = (m) => {
      const r = scale.getBoundingClientRect();
      if (m.clientY < r.top - 12 || m.clientY > r.bottom + 12) return null;
      const x = (m.clientX - grip - r.left - left) / zoom - shown.origin;
      return Math.min(Math.max(m.altKey ? Math.round(x) : snap(x), 0), shown.width);
    };
    let moved = false;
    const name = nameHeld(e, title);
    const move = (m) => {
      moved ||= Math.hypot(m.clientX - e.clientX, m.clientY - e.clientY) > 2;
      const x = at(m);
      if (!moved || x === null) {
        if (moved) name.tell(m.clientX);
        return ghost.remove();
      }
      ghost.setAttribute("transform", `translate(${across(x)} ${title === "First line" ? rowOfFirst() : 17})`);
      scale.append(ghost);
      name.tell(scale.getBoundingClientRect().left + across(x), x);
    };
    const up = (m) => {
      target.removeEventListener("pointermove", move);
      target.removeEventListener("pointerup", up);
      target.removeEventListener("pointercancel", up);
      ghost.remove();
      name.end(moved);
      if (moved && m.type === "pointerup") done(at(m), m);
    };
    target.addEventListener("pointermove", move);
    target.addEventListener("pointerup", up);
    target.addEventListener("pointercancel", up);
  }

  /** `place` is where the pointer can take it: x, y, width and height from its point on the scale. In Modern a margin
      has its `name` beside it, on that side, which can be dragged as well. */
  const handle = (x, y, title, path, done, place = [-6, -1, 12, 11], name = 0) => {
    const [left, top, width, height] = place;
    const g = svg("g", {
      transform: `translate(${across(x)} ${y})`, class: "handle", tabindex: 0, role: "slider",
      "aria-valuemin": 0, "aria-valuemax": shown.width, "aria-valuenow": x, "aria-valuetext": +(x / shown.number).toFixed(2),
    }, svg("title", {}, say(title)), svg("rect", { x: left, y: top, width, height }), svg("path", { d: path }));
    if (name) {
      g.append(svg("text", { class: "name", x: 10 * name, y: 9, "text-anchor": name < 0 ? "end" : "start", "aria-hidden": true }, say(title)));
    }
    g.addEventListener("pointerdown", (e) => drag(e, done, path, title, x));
    // The arrows move it as far as a drag would at least, with Option a point; Delete takes a tab away.
    g.addEventListener("keydown", (e) => {
      const by = { ArrowLeft: -1, ArrowDown: -1, ArrowRight: 1, ArrowUp: 1 }[e.key];
      const isGone = /^(Delete|Backspace)$/.test(e.key) && TABS.some(([name]) => name === title);
      if (!by && !isGone) return;
      e.preventDefault();
      if (isGone) {
        done(null, e);
        return focusHandle(title, x);
      }
      const to = e.altKey ? x + by : Math.floor((Math.round(x / shown.step) + by) * shown.step);
      const at = Math.min(Math.max(to, 0), shown.width);
      done(at, e);
      focusHandle(title, at);
    });
    return g;
  };
  /** The names go where there is no room for them: off the scale, or over a tab. */
  function fitNames() {
    const { width } = scale.getBoundingClientRect();
    const box = (e) => e.getBoundingClientRect();
    const start = box(scale).left;
    const others = [...scale.querySelectorAll(".handle rect")].map(box);
    for (const name of scale.querySelectorAll(".name")) {
      const { left, right, top, bottom } = box(name);
      const own = box(name.parentNode.querySelector("rect"));
      const covers = (r) => r.left !== own.left && r.left < right && r.right > left && r.top < bottom - 5 && r.bottom > top + 5;
      if (left < start || right > start + width || others.some(covers)) name.remove();
    }
  }

  const isClassic = () => document.documentElement.dataset.appearance === "classic";
  const rowOfFirst = () => (isClassic() ? 23 : 26);

  /** The ruler is drawn anew after each change: the nearest of that name has the keyboard, or of all. The name may
      be in the language already. */
  function focusHandle(title, at) {
    const all = [...scale.querySelectorAll(".handle")];
    const named = all.filter((g) => g.firstChild.textContent === say(title));
    const far = (g) => Math.abs(g.getAttribute("aria-valuenow") - at);
    (named.length ? named : all).reduce((a, b) => (far(b) < far(a) ? b : a)).focus();
  }

  /** In Modern (style.css) the buttons begin over the paper's left edge, as the scale does, as far as there is room
      for them, and the table's tools stand beside the paper, below the ruler. */
  function lead(paper) {
    const root = document.documentElement.style;
    root.setProperty("--tools", "0px");
    const { left, right } = place.getBoundingClientRect();
    const [first, last] = [buttons.firstChild, buttons.lastChild].map((e) => e.getBoundingClientRect());
    // In two rows they need all there is.
    const room = first.bottom < last.top ? 0 : right - last.right - parseFloat(getComputedStyle(buttons).paddingRight);
    root.setProperty("--tools", `${Math.round(Math.min(paper.left, first.left + room) - left)}px`);
    root.setProperty("--paper-left", `${Math.round(paper.left - left)}px`);
    root.setProperty("--paper-right", `${Math.round(paper.right)}px`);
    root.setProperty("--ruler-bottom", `${Math.round(place.getBoundingClientRect().bottom)}px`);
  }

  let drawnAs = "";
  return function show(format, paper, size) {
    shown = format.ruler;
    zoom = size;
    left = paper.left - scale.getBoundingClientRect().left;
    if (document.activeElement !== spacing) spacing.number = shown.spacing;
    kind.value = shown.fixed ? "1" : "0";
    // Most keys change nothing here, and what has the keyboard keeps it.
    const classic = isClassic();
    const now = JSON.stringify([say("Left margin"), classic, shown, left, zoom, paper.right, place.clientWidth, place.offsetHeight]);
    if (now === drawnAs) return;
    drawnAs = now;
    lead(paper);
    const had = scale.contains(document.activeElement) ? document.activeElement : null;
    const zero = across(0);
    const drawn = [svg("rect", { x: zero, y: 0, width: shown.width * zoom, height: 16, class: "paper" })];
    let ticks = "";
    const tick = shown.number / shown.ticks;
    for (let k = 0; k * tick <= shown.width; k++) {
      const x = Math.round(across(Math.floor(k * tick))) + 0.5;
      const number = k % shown.ticks === 0;
      const half = (2 * k) % shown.ticks === 0;
      // Closer than that they are a grey band.
      if (!half && tick * zoom < 4) continue;
      ticks += `M${x} 16v-${number ? 16 : half ? 7 : 4}`;
      if (number && (shown.width - k * tick) * zoom > 12) drawn.push(svg("text", { x: x + 3, y: 10 }, String(k / shown.ticks)));
    }
    drawn.push(svg("path", { d: ticks, class: "ticks" }));
    const parts = [svg("g", { "aria-hidden": true }, ...drawn)];
    const marker = (k) => (to, e) =>
      to !== null && act((s) => s.call("ruler_marker", k, to, held(e)));
    for (const t of shown.tabs) {
      parts.push(handle(t.at, 17, TABS[t.kind][0], TABS[t.kind][1], (to, e) =>
        act((s) => s.call("ruler_tab", t.at, to ?? -1, t.kind, held(e)))));
    }
    // In Modern they are easier to take: the first line's has a row of its own, below the left margin's.
    const [wide, below] = classic ? [] : [[-9, -1, 18, 10], [-9, 0, 18, 12]];
    const round = classic ? "M0 0a3 3 0 1 0 .1 0z" : "M0 0a4 4 0 1 0 .1 0z";
    parts.push(
      handle(shown.right, 17, "Right margin", "M0 0l5 7h-10z", marker(2), wide, classic ? 0 : 1),
      handle(shown.left, 17, "Left margin", "M0 0l5 7h-10z", marker(0), wide, classic ? 0 : -1),
      handle(shown.first, rowOfFirst(), "First line", round, marker(1), below, classic ? 0 : 1),
    );
    scale.replaceChildren(...parts);
    if (!classic) fitNames();
    if (had) focusHandle(had.firstChild.textContent, +had.getAttribute("aria-valuenow"));
    align.forEach((b, k) => (b.ariaPressed = k === shown.alignment));
  };
}
