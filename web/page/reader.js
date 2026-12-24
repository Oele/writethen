// What a screen reader finds of the text, which is drawn on a canvas and so is nothing to it. The field that
// gets the keys has the lines round the insertion point in it, with the same selected (wt_reading_json): the
// reader says them as those of any other field. It works the other way round too: what the reader, a voice
// or a keyboard that corrects words does to the field is done to the document.

/** The styles by their bits in wt_format_json. */
const STYLES = [["Bold", 1], ["Italic", 2], ["Outline", 8], ["Shadow", 16], ["Condense", 32], ["Extend", 64]];

/** `keys` is the field, `said` an element whose text is spoken when it changes. `session` gives the session,
    and `act` does something with it and shows the result. */
export function buildReader(keys, said, session, act) {
  let told = { text: "", start: 0, end: 0 }; // what the field was given last
  let composing = false;
  let moved = false; // whether it has just been said where the insertion point is

  /** The field gets what is round the insertion point now, and where that has come to is said. */
  function show() {
    if (composing) return;
    const before = told;
    told = session().json("reading_json");
    if (keys.value !== told.text) keys.value = told.text;
    select();
    moved = told.place !== before.place;
    if (moved) said.textContent = before.place ? told.place : "";
  }
  function select() {
    keys.setSelectionRange(told.start, told.end, told.backward ? "backward" : "forward");
  }

  /** What has happened to the field's text: from where to where something else has come. */
  function changed() {
    const { value } = keys;
    const { text, start, end } = told;
    // Typed in the place of what was selected, or something else, that the words round it tell.
    const length = value.length - text.length + end - start;
    if (length >= 0 && value.startsWith(text.slice(0, start)) && value.endsWith(text.slice(end))) {
      return { start, end, typed: value.slice(start, start + length) };
    }
    const most = Math.min(value.length, text.length);
    let [from, after] = [0, 0];
    while (from < most && value[from] === text[from]) from++;
    while (after < most - from && value.at(-1 - after) === text.at(-1 - after)) after++;
    // Not between the two halves of a character.
    if (/[\ud800-\udbff]/.test(text[from - 1] ?? "")) from--;
    if (/[\udc00-\udfff]/.test(text[text.length - after] ?? "")) after--;
    return { start: from, end: text.length - after, typed: value.slice(from, value.length - after) };
  }
  function take() {
    if (keys.value === told.text) return;
    const { start, end, typed } = changed();
    act((s) => {
      if (start !== told.start || end !== told.end) s.call("read_at", start, end, 0);
      if (typed) s.say("type", typed.replaceAll("\n", "\r"));
      else s.say("key", "BackSpace");
    });
  }
  keys.addEventListener("compositionstart", () => (composing = true));
  keys.addEventListener("compositionend", () => {
    composing = false;
    take();
  });
  keys.addEventListener("input", (e) => e.isComposing || take());

  // After a dialog Chromium has forgotten where it was.
  keys.addEventListener("focus", () => composing || select());
  // How to go somewhere else is said once, and not each time that one comes back.
  keys.addEventListener("blur", () => keys.removeAttribute("aria-describedby"), { once: true });

  // The keys that move are the core's; this is somebody else, such as the reader or a braille display.
  document.addEventListener("selectionchange", () => {
    if (composing || document.activeElement !== keys || keys.value !== told.text) return;
    const [start, end] = [keys.selectionStart, keys.selectionEnd];
    if (start === told.start && end === told.end) return;
    const all = end > start && start === 0 && end === told.text.length;
    act((s) => (all ? s.say("key", "alt+a") : s.call("read_at", start, end, keys.selectionDirection === "backward" ? 1 : 0)));
  });

  /** Says how letters look now, if that is not as before, where the insertion point has stayed. */
  function tell(before, now) {
    if (moved) return;
    const looks = STYLES.filter(([, bit]) => (before.style ^ now.style) & bit).map(([name, bit]) => `${name} ${now.style & bit ? "on" : "off"}`);
    if (before.strike !== now.strike) looks.push(`Strike Thru ${now.strike ? "on" : "off"}`);
    if (before.underline !== now.underline) looks.push(now.underline ? "Underline on" : "Underline off");
    if (before.vertical !== now.vertical) looks.push(now.vertical > 0 ? "Superscript" : now.vertical ? "Subscript" : "No superscript or subscript");
    if (before.font !== now.font) looks.push(now.font);
    if (before.size !== now.size) looks.push(`${now.size} point`);
    if (looks.length) said.textContent = looks.join(", ");
  }

  /** `backward`: whether what is selected ends at its start. */
  return { show, tell, get backward() { return !!told.backward; } };
}
