// WriteThen Preferences…: the settings of WriteNow's that still have a use. The browser keeps them,
// for every document.

import { showAppearance } from "./appearance.js";

const KEPT = "writethen.preferences";
let kept = { straight: false, centimetres: false, classic: false, thick: false, drop: false, plainFonts: false };
try { kept = { ...kept, ...JSON.parse(localStorage.getItem(KEPT)) }; } catch { /* none, or not ours */ }

export const preferences = () => kept;

export function keepPreferences(chosen) {
  kept = chosen;
  showAppearance(kept.classic);
  showPointer();
  try { localStorage.setItem(KEPT, JSON.stringify(kept)); } catch { /* not kept */ }
}

/** The pointer over the text (style.css). */
const showPointer = () => document.documentElement.classList.toggle("thick-pointer", kept.thick);
showPointer();

/** Tells a document's session. */
export const applyPreferences = (session) => session.call("set_preferences", +kept.straight, +kept.centimetres, +kept.drop);
