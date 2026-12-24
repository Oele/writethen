// The fonts of the Font menu: those of WriteNow's time, and the computer's others once the user has
// asked for them, where the browser can name them. The program round the page names them unasked.

import { host } from "./host.js";

export const CLASSIC = ["Chicago", "Courier", "Geneva", "Helvetica", "Monaco", "New York", "Palatino", "Symbol", "Times"];

let found = [];
/** The computer's others, as far as they are known. */
export const others = () => found;
/** Whether the browser may tell of more. */
export const more = () => !host && !found.length && "queryLocalFonts" in window;

/** Asks the browser, which asks the user the first time: whether it named any. */
export async function findOthers() {
  const families = host ? await host.fonts() : (await window.queryLocalFonts().catch(() => [])).map((font) => font.family);
  const names = new Set(families.filter((name) => !CLASSIC.includes(name) && !name.startsWith(".")));
  found = [...names].sort((a, b) => a.localeCompare(b));
  return found.length > 0;
}

// Who allowed it on an earlier visit need not ask again.
if (host) findOthers();
else if (more()) navigator.permissions?.query({ name: "local-fonts" }).then(({ state }) => state === "granted" && findOthers(), () => {});
