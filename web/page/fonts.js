// The fonts of the Font menu: those of WriteNow's time, and the computer's others once the user has
// asked for them, where the browser can name them.

export const CLASSIC = ["Chicago", "Courier", "Geneva", "Helvetica", "Monaco", "New York", "Palatino", "Symbol", "Times"];

let found = [];
/** The computer's others, as far as they are known. */
export const others = () => found;
/** Whether the browser may tell of more. */
export const more = () => !found.length && "queryLocalFonts" in window;

/** Asks the browser, which asks the user the first time: whether it named any. */
export async function findOthers() {
  const fonts = await window.queryLocalFonts().catch(() => []);
  const names = new Set(fonts.map((font) => font.family).filter((name) => !CLASSIC.includes(name) && !name.startsWith(".")));
  found = [...names].sort((a, b) => a.localeCompare(b));
  return found.length > 0;
}

// Who allowed it on an earlier visit need not ask again.
if (more()) navigator.permissions?.query({ name: "local-fonts" }).then(({ state }) => state === "granted" && findOthers(), () => {});
