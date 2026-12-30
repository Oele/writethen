// WriteThen Preferences…: the settings of WriteNow's that still have a use, kept for every document.

import { showAppearance } from "./appearance.js";
import { keep, kept } from "./host.js";

const [KEPT, CHOSEN] = ["writethen.preferences", "writethen.look-chosen"];
/** `classic` is the look: Classic, or else Modern. `unit` is the ruler's, "cm" or "in" where the user wants another than is usual here. */
let now = { straight: false, unit: null, classic: false, thick: false, drop: false, plainFonts: false };

/** What people measure with here: see Session.centimetres. */
let usual = false;

/** Those that were kept: at first, and when another window has changed them. */
export function readPreferences() {
  try {
    // `centimetres` was once kept for who had chosen it and for who had not.
    const { centimetres, ...rest } = JSON.parse(kept(KEPT)) ?? {};
    now = { ...now, ...(centimetres && { unit: "cm" }), ...rest };
  } catch { /* not ours */ }
  show();
}
export function preferences() {
  const { unit, ...rest } = now;
  return { ...rest, centimetres: unit ? unit === "cm" : usual };
}
export const usualUnit = (centimetres) => (usual = centimetres);

export function keepPreferences({ centimetres, ...chosen }) {
  if (chosen.classic !== now.classic) lookIsChosen();
  now = { ...chosen, unit: centimetres === usual ? null : centimetres ? "cm" : "in" };
  show();
  keep(KEPT, JSON.stringify(now));
}

/** Whether the user has ever chosen between the two looks. */
export const isLookChosen = () => kept(CHOSEN) !== null;
export const lookIsChosen = () => keep(CHOSEN, "1");

function show() {
  showAppearance(now.classic);
  // The pointer over the text (style.css).
  document.documentElement.classList.toggle("thick-pointer", now.thick);
}
readPreferences();

/** Tells a document's session. */
export function applyPreferences(session) {
  session.call("set_preferences", +now.straight, +preferences().centimetres, +now.drop);
  session.call("set_habits", +!now.classic);
}
