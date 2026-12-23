// The dialogs. Each function shows one and resolves to what was chosen, or null for Cancel.

const box = document.getElementById("dialog");
const keys = document.getElementById("keys");

/** The text gets the keyboard. Without the selection Chromium types nothing after a dialog. */
export function focusText() {
  keys.focus({ preventScroll: true });
  keys.setSelectionRange(0, 0);
}

function show(content, buttons = ["Cancel", "OK"]) {
  return new Promise((resolve) => {
    const form = document.createElement("form");
    form.method = "dialog";
    form.append(...content);
    const row = Object.assign(document.createElement("div"), { className: "buttons" });
    for (const label of buttons) {
      const button = Object.assign(document.createElement("button"), { textContent: label, value: label });
      if (label === buttons.at(-1)) button.className = "default";
      row.append(button);
    }
    // Return presses the first submit button in the form: the default one goes first there.
    const hidden = Object.assign(document.createElement("button"), { value: buttons.at(-1), hidden: true });
    form.prepend(hidden);
    form.append(row);
    box.replaceChildren(form);
    const answer = (value) => {
      box.onclose = null;
      if (box.open) box.close();
      focusText();
      resolve(value);
    };
    form.addEventListener("submit", (e) => {
      e.preventDefault();
      answer(e.submitter.value);
    });
    box.onclose = () => answer("Cancel"); // Escape
    box.showModal();
  });
}

const element = (tag, props = {}, ...children) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...children);
  return e;
};
const field = (label, input) => element("label", {}, element("span", { textContent: label }), input);
const number = (value, min, max) => element("input", { type: "number", value, min, max, required: true });
const option = (name, label, checked) =>
  element("label", {}, element("input", { type: "radio", name, checked }), element("span", { textContent: label }));

export async function alertBox(message, buttons) {
  return show([element("p", { textContent: message })], [...buttons].reverse());
}

/** Insert Table: the eight formats as small pictures of a 3 by 3 table; Text to Table (`text`) has them alone. */
export async function tableDialog(text = false) {
  let format = 1;
  const picture = (f) => {
    const [heading, first] = [f >= 5, f >= 7];
    const dark = f === 6 || f === 8;
    let s = "";
    for (let row = 0; row < 3; row++) {
      for (let column = 0; column < 3; column++) {
        if (heading && row === 0 && column > 0) continue;
        const width = heading && row === 0 ? 60 : 20;
        const black = dark && (row === 0 || (first && column === 0));
        const lines = f === 1 || f >= 5;
        s += `<rect x="${2 + 20 * column}" y="${2 + 13 * row}" width="${width}" height="13"
          fill="${black ? "#222" : "#fff"}" stroke="${lines ? "#222" : "#bbb"}" stroke-dasharray="${lines ? "" : "1 2"}"/>`;
        if (f === 2 && column === 0) s += `<path d="M2 ${2 + 13 * row}h60M2 ${15 + 13 * row}h60" stroke="#222"/>`;
        if (f === 3 && row === 0) s += `<path d="M${2 + 20 * column} 2v39M${22 + 20 * column} 2v39" stroke="#222"/>`;
      }
    }
    return `<svg viewBox="0 0 64 44">${s}</svg>`;
  };
  const formats = element("div", { className: "formats" });
  for (let f = 1; f <= 8; f++) {
    const button = element("button", { type: "button", innerHTML: picture(f), ariaLabel: `Format ${f}` });
    button.ariaPressed = f === format;
    button.onclick = () => {
      format = f;
      [...formats.children].forEach((b, k) => (b.ariaPressed = k + 1 === f));
    };
    formats.append(button);
  }
  const [columns, rows] = [number(5, 1, 40), number(3, 1, 60)];
  const size = text ? [] : [field("Columns", columns), field("Rows", rows)];
  const answer = await show([formats, ...size]);
  return answer === "OK" ? { format, columns: +columns.value, rows: +rows.value } : null;
}

/** Count…: what the core counted. */
export async function countDialog(count) {
  const rows = [
    ["Words", count.words], ["Characters", count.characters], ["Paragraphs", count.paragraphs],
    ["Characters per word", count.characters_per_word], ["Words per paragraph", count.words_per_paragraph],
  ];
  const table = element("table", {}, ...rows.map(([label, n]) =>
    element("tr", {}, element("th", { scope: "row", textContent: `${label}:` }), element("td", { textContent: n }))));
  const title = `Counting words in ${count.entire ? "entire document" : "selected text"}…`;
  await show([element("p", { textContent: title }), table], ["OK"]);
}

export async function sizeDialog() {
  const size = number(12, 1, 500);
  return (await show([field("Size in points", size)])) === "OK" ? +size.value : null;
}

export async function dateDialog() {
  const content = [
    option("what", "Date", true), option("what", "Time", false), element("hr"),
    option("how", "Fixed text", true), option("how", "Marker that keeps itself up to date", false),
  ];
  const [, time] = content.slice(0, 2).map((l) => l.firstChild);
  const marker = content[4].firstChild;
  return (await show(content)) === "OK" ? { time: time.checked, marker: marker.checked } : null;
}

/** Insert Horizontal Line…: `picture(line, fill, across)` draws one; `now` is the last choice. */
export async function lineDialog(picture, now) {
  const chosen = { ...now };
  const preview = element("div", { className: "preview" });
  const list = (what, count, make) => {
    const buttons = Array.from({ length: count }, (_, n) => {
      const button = element("button", { type: "button", ariaLabel: `${what} ${n + 1}`, ariaPressed: n === chosen[what] }, make(n));
      button.onclick = () => {
        chosen[what] = n;
        buttons.forEach((b, k) => (b.ariaPressed = k === n));
        preview.replaceChildren(picture(chosen.line, chosen.fill, 260));
      };
      return button;
    });
    return element("div", { className: "lines" }, ...buttons);
  };
  const lists = element("div", { className: "columns" },
    list("line", 24, (n) => picture(n, 0, 110)), list("fill", 21, (n) => picture(8, n, 110)));
  preview.append(picture(chosen.line, chosen.fill, 260));
  const shown = show([lists, preview]);
  for (const b of lists.querySelectorAll("[aria-pressed=true]")) b.scrollIntoView({ block: "center" });
  return (await shown) === "OK" ? chosen : null;
}

// WriteNow's Color palette, row by row (spec/menus.md).
const COLOURS = `000000 ffffff 222222 555555 888888 bbbbbb dddddd eeeeee
440000 770000 aa0000 ff0000 ff3333 ff6666 ff9999 ffcccc 663300 993300 cc3300 ff3300 ff6600 ff6633 ff9966 ffcc99
996600 cc9900 ffcc00 ffff00 ffff33 ffff66 ffff99 ffffcc 004400 006600 00bb00 00ff00 66ff66 99ff66 99ff99 ccffcc
003333 336666 006666 009999 00cccc 66cccc 66ffcc 99ffcc 0033ff 0066ff 00ccff 00ffff 33ffff 66ffff 99ffff ccffff
000055 000077 0000aa 0000ff 3366ff 3399ff 66ccff 99ccff 330066 660099 663399 9900cc 9933ff 9966ff 9999ff ccccff
660066 990066 cc0099 ff00ff ff33cc ff66ff ff99ff ffccff 550000 990000 663333 666633 996633 cc9933 ff9900 cc9966`.split(/\s+/);

/** A colour as the core takes it: 16 bits a component. */
export function colourDialog() {
  return new Promise((resolve) => {
    let chosen = null;
    const grid = element("div", { className: "swatches" });
    for (const hex of COLOURS) {
      const button = element("button", { type: "button", title: `#${hex}`, ariaLabel: `#${hex}` });
      button.style.background = `#${hex}`;
      button.onclick = () => {
        chosen = [0, 2, 4].map((k) => parseInt(hex.slice(k, k + 2), 16) * 257);
        box.close();
      };
      grid.append(button);
    }
    show([grid], ["Cancel"]).then(() => resolve(chosen));
  });
}

/** Six styles, for the top, right, bottom, left, level and upright lines; -1 leaves one. */
export async function bordersDialog(several) {
  const styles = [["Leave as it is", -1], ["None", 0], ["Hairline", 225], ["Line", 1], ["Thick", 3], ["Double", 5], ["Dotted", 17]];
  const lines = ["Top", "Right", "Bottom", "Left", ...(several ? ["Level lines inside", "Upright lines inside"] : [])];
  const choices = lines.map(() => element("select", {}, ...styles.map(([textContent, value]) => element("option", { textContent, value }))));
  const answer = await show(lines.map((l, k) => field(l, choices[k])));
  return answer === "OK" ? Array.from({ length: 6 }, (_, k) => +(choices[k]?.value ?? -1)) : null;
}
