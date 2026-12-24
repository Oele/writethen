// WriteThen Preferences…: the settings of WriteNow's that still have a use, kept for every document.

import { showAppearance } from "./appearance.js";
import { keep, kept } from "./host.js";

const KEPT = "writethen.preferences";
let now = { straight: false, centimetres: false, classic: false, thick: false, drop: false, plainFonts: false };

/** Those that were kept: at first, and when another window has changed them. */
export function readPreferences() {
  try { now = { ...now, ...JSON.parse(kept(KEPT)) }; } catch { /* not ours */ }
  show();
}
export const preferences = () => now;

export function keepPreferences(chosen) {
  now = chosen;
  show();
  keep(KEPT, JSON.stringify(now));
}

function show() {
  showAppearance(now.classic);
  // The pointer over the text (style.css).
  document.documentElement.classList.toggle("thick-pointer", now.thick);
}
readPreferences();

/** Tells a document's session. */
export const applyPreferences = (session) => session.call("set_preferences", +now.straight, +now.centimetres, +now.drop);
