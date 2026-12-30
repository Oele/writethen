// The fields for a number. A browser's own (type=number) reads what is typed in the browser's language, which need not
// be the user's nor the page's: in an English one a typed 2,5 became 25. Here a comma and a point are both the decimal
// sign, and what is no number is refused and stays as it was typed.

import { element, number as shown, say, typed } from "./words.js";

/** A field for a number from `min` to `max`, a whole one unless `decimals`; an `optional` one can be empty. Its `number`
    is what is in it, null for nothing or for what is no number. */
export function numberField(value, min, max, { decimals = false, optional = false, ...props } = {}) {
  const input = element("input", {
    type: "text", className: "number", inputMode: decimals ? "decimal" : "numeric", role: "spinbutton", autocomplete: "off",
    spellcheck: false, required: !optional, ariaValueMin: min, ariaValueMax: max, ...props,
  });
  const right = (n) => n !== null && n >= min && n <= max && (decimals || Number.isInteger(n));
  const check = () => {
    const n = input.number;
    const wanted = decimals ? `Type a number from ${min} to ${max}.` : `Type a whole number from ${min} to ${max}.`;
    input.setCustomValidity(right(n) || (optional && input.value === "") ? "" : say(wanted));
    input.ariaValueNow = n;
    input.ariaValueText = n === null ? null : input.value;
  };
  Object.defineProperty(input, "number", {
    get: () => typed(input.value),
    set(n) {
      input.value = n === null ? "" : shown(n);
      check();
    },
  });
  input.number = value;
  input.addEventListener("input", check);

  // One more or less, by the arrow keys and by the small arrows at its edge that Modern draws (style.css).
  const step = (by) => {
    if (input.value !== "" && input.number === null) return;
    input.number = Math.min(Math.max(+((input.number ?? 0) + by).toFixed(2), min), max);
    for (const type of ["input", "change"]) input.dispatchEvent(new Event(type, { bubbles: true }));
  };
  input.addEventListener("keydown", (e) => {
    const by = { ArrowUp: 1, ArrowDown: -1 }[e.key];
    if (!by || e.shiftKey || e.ctrlKey || e.altKey || e.metaKey) return;
    e.preventDefault();
    step(by);
  });
  const arrow = (e) => {
    if (e.offsetX < input.clientWidth - 16 || getComputedStyle(input).backgroundImage === "none") return 0;
    return e.offsetY < input.clientHeight / 2 ? 1 : -1;
  };
  let next;
  input.addEventListener("mousedown", (e) => {
    if (arrow(e)) e.preventDefault(); // No other place for the caret.
    // The second click of two while the keyboard is elsewhere: Chromium would leave the selection where it is.
    else if (e.detail > 1) input.focus();
  });
  input.addEventListener("pointerdown", (e) => {
    const by = e.button === 0 && arrow(e);
    if (!by) return;
    input.focus();
    input.setPointerCapture(e.pointerId);
    const again = () => {
      step(by);
      next = setTimeout(again, 100);
    };
    step(by);
    next = setTimeout(again, 500);
  });
  for (const end of ["pointerup", "pointercancel"]) input.addEventListener(end, () => clearTimeout(next));
  input.addEventListener("pointermove", (e) => (input.style.cursor = arrow(e) ? "default" : ""));
  return input;
}
