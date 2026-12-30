// The keys of today's programs, which Modern has where WriteNow's are others (docs/deviations.md, "The habits of today").

export const MAC = /Mac|iPhone|iPad/.test(navigator.platform);

/** What a key is for a command. The keys of the commands are Latin letters and digits: a Greek, a Russian or a Hebrew
    keyboard has the letters in the same places, and a French one gives the digits only with Shift. The signs that a
    command has stay what they are, wherever a keyboard has them. */
export function keyOf(e) {
  const [, letter, digit] = /^(?:Key([A-Z])|Digit(\d))$/.exec(e.code) ?? [];
  if (letter && /^\p{L}$/u.test(e.key) && !/^\p{Script=Latin}$/u.test(e.key)) return letter.toLowerCase();
  if (digit && !e.shiftKey && e.key.length === 1 && !/[-+=_.,;]/.test(e.key)) return digit;
  // Beside the Turkish i, which has a key of its own.
  return e.key === "ı" ? "i" : e.key.toLowerCase();
}

/** What moves the insertion point and what deletes, by the core's names (ffi/include/writethen.h, wt_key): "alt+Left"
    and "alt+Right" are the ends of the line. With Shift the first ones select. */
const MOVES = MAC ? {
  "opt+Left": "word-left", "opt+Right": "word-right", "opt+Up": "paragraph-start", "opt+Down": "paragraph-end",
  "cmd+Left": "alt+Left", "cmd+Right": "alt+Right", "cmd+Up": "document-start", "cmd+Down": "document-end",
  "ctrl+Left": "alt+Left", "ctrl+Right": "alt+Right", "ctrl+a": "this-paragraph-start", "ctrl+e": "this-paragraph-end",
  "opt+Page_Up": "page-up", "opt+Page_Down": "page-down",
  // Without Shift these only scroll, as in WriteNow.
  "shift+Home": "shift+document-start", "shift+End": "shift+document-end",
  "shift+Page_Up": "shift+page-up", "shift+Page_Down": "shift+page-down",
  "opt+BackSpace": "delete-word-left", "opt+Delete": "delete-word-right",
  "cmd+BackSpace": "delete-line-start", "ctrl+k": "delete-paragraph-end",
} : {
  Home: "alt+Left", End: "alt+Right", "ctrl+Home": "document-start", "ctrl+End": "document-end",
  Page_Up: "page-up", Page_Down: "page-down",
  "ctrl+Left": "word-left", "ctrl+Right": "word-next", "ctrl+Up": "paragraph-start", "ctrl+Down": "paragraph-next",
  "ctrl+BackSpace": "delete-word-left", "ctrl+Delete": "delete-word-next",
};
export function moveOf(e, key) {
  const pressed = `${e.ctrlKey ? "ctrl+" : ""}${e.altKey ? "opt+" : ""}${e.metaKey ? "cmd+" : ""}${key}`;
  if (!e.shiftKey) return MOVES[pressed];
  const move = MOVES[pressed];
  return MOVES[`shift+${pressed}`] ?? (move && !move.startsWith("delete") ? `shift+${move}` : undefined);
}

/** Commands of WriteNow's whose keys do something else now, or that have a second one: the new key, and the old
    one, which is still the core's name for it. */
export const MOVED = {
  "alt+shift+minus": "alt+minus", // Insert Soft Hyphen
  "alt+shift+d": "alt+y", // Show Markers
  "alt+shift+x": "alt+shift+z", // Add to Style
  "alt+period": "alt+h", // Superscript
  "alt+Return": "alt+shift+b", // Page Break
};

/** The keys of commands that WriteNow has without one, or not at all, by their signs: some keyboards have those with
    Shift. A Mac leaves Shift out of the sign when ⌘ is held. */
const SIGNS = { "+": "alt+plus", "=": "alt+plus", "-": "alt+minus", 0: "alt+0", _: "alt+shift+minus" };
export const signOf = (e) => (e.altKey ? undefined : SIGNS[MAC && e.shiftKey && e.key === "-" ? "_" : e.key]);

/** Those that a style of the document can have, which then keeps it: as the core shows them. */
export const OF_STYLES = { "alt+0": "⌘0", "alt+shift+s": "⇧⌘S" };
