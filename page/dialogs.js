// The dialogs. Each function shows one and resolves to what was chosen, or null for Cancel.

import { IOS } from "./core.js";
import { host } from "./host.js";
import { LOOKS } from "./looks.js";
import { numberField } from "./numbers.js";
import { chosenLanguage, date, dress, element, languages, number as shownNumber, say } from "./words.js";
import { VERSION } from "./version.js"; // Written by build.sh.

const box = document.getElementById("dialog");
const keys = document.getElementById("keys");

/** The text gets the keyboard. Without the selection Chromium types nothing after a dialog. */
export function focusText() {
  keys.focus({ preventScroll: true });
  keys.setSelectionRange(keys.selectionStart, keys.selectionEnd, keys.selectionDirection);
}
/** The same after what took a while, unless the user has gone on to something else. */
export function focusTextAgain() {
  if ([keys, document.body].includes(document.activeElement)) focusText();
}

/** Leaves the open dialog as its Cancel button does. */
export let dismiss = () => {};

/** `name` is what a screen reader calls it; without one it is a message, which is read out. */
function show(name, content, buttons = ["Cancel", "OK"]) {
  // Who waits for the one that is open would wait for ever.
  dismiss();
  return new Promise((resolve) => {
    // By itself a screen reader reads no table when a dialog opens.
    const table = content.find((part) => part.tagName === "TABLE");
    if (!name || table) content[0].id = "message";
    const more = table ?? content.find((part) => part.className === "more");
    if (more) {
      more.id = "more";
      box.setAttribute("aria-describedby", table ? "message more" : "more");
    } else box.removeAttribute("aria-describedby");
    box.role = name ? null : "alertdialog";
    dress(box, { ariaLabel: name });
    if (name) box.removeAttribute("aria-labelledby");
    else box.setAttribute("aria-labelledby", "message");
    const form = document.createElement("form");
    form.method = "dialog";
    form.append(...content);
    const row = element("div", { className: "buttons" });
    for (const label of buttons) {
      // Cancel leaves it whatever is in the fields.
      const button = element("button", { textContent: label, value: label, formNoValidate: label === "Cancel" });
      if (label === buttons.at(-1)) {
        button.className = "default";
        // Return presses it: with nothing to fill in, the first button would have the keyboard.
        button.autofocus = !form.querySelector("input, select");
      }
      row.append(button);
    }
    // Return presses the first submit button in the form: the default one goes first there.
    const hidden = Object.assign(document.createElement("button"), { value: buttons.at(-1), hidden: true });
    form.prepend(hidden);
    form.append(row);
    box.replaceChildren(form);
    const answer = (value) => {
      box.onclose = null;
      dismiss = () => {};
      if (box.open) box.close();
      focusText();
      resolve(value);
    };
    form.addEventListener("submit", (e) => {
      e.preventDefault();
      answer(e.submitter.value);
    });
    // Escape, which answers at once: what is typed next comes after it. A field for a file has such an event too.
    box.oncancel = (e) => {
      if (e.target !== box) return;
      e.preventDefault();
      answer("Cancel");
    };
    // The last dialog's close event may come when this one is already open.
    box.onclose = () => box.open || answer("Cancel");
    dismiss = () => answer("Cancel");
    // There a pop-up that gets the keyboard opens at once, over the dialog.
    if (IOS && !form.querySelector("[autofocus]") && form.querySelector("input, select")?.matches("select")) {
      form.tabIndex = -1;
      form.setAttribute("autofocus", "");
    }
    box.showModal();
    if (document.activeElement === form) box.scrollTop = 0; // It begins below the edge.
    // What the first field has in it goes by typing something else, as in WriteNow (spec/dialogs.md).
    if (document.activeElement.matches("input")) document.activeElement.select();
    form.tabIndex = -1; // Not before: it is the first there that can have the keyboard.
    form.addEventListener("keydown", (e) => {
      if (e.target !== form || e.key !== "Enter") return;
      e.preventDefault();
      form.requestSubmit(hidden);
    });
  });
}

/** Its name is told to the field too: a label's holds what is in the field, and Orca does not always get it. */
const field = (label, input) => {
  if (label) dress(input, { ariaLabel: label });
  return element("label", {}, element("span", { textContent: label }), input);
};
/** Fields one below the other, each group in line. */
const fields = (...rows) => element("div", { className: "fields" }, ...rows);
/** What a dialog is, above what does not say so itself. */
const title = (textContent) => element("p", { className: "heading", textContent });
const option = (name, label, checked) =>
  element("label", {}, element("input", { type: "radio", name, checked }), element("span", { textContent: label }));

/** Some options of which one is chosen. */
const choice = (ariaLabel, ...options) => element("div", { role: "radiogroup", ariaLabel }, ...options);
/** Buttons of which one is chosen are one stop for the Tab key: the arrows go from one to the next. */
function arrows(place) {
  const all = [...place.children];
  const now = all.find((b) => b.ariaPressed === "true" || b.hasAttribute("aria-current")) ?? all[0];
  all.forEach((b) => (b.tabIndex = b === now ? 0 : -1));
  place.addEventListener("keydown", (e) => {
    const at = all.indexOf(e.target);
    const across = all.filter((b) => b.offsetTop === all[0].offsetTop).length;
    const by = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -across, ArrowDown: across }[e.key];
    if (!by || at < 0) return;
    e.preventDefault();
    const next = all[at + by];
    if (!next) return;
    [e.target.tabIndex, next.tabIndex] = [-1, 0];
    next.focus();
  });
  return place;
}

/** `more` is said below it, smaller. */
export async function alertBox(message, buttons, more) {
  const below = more ? [element("p", { className: "more", textContent: more })] : [];
  return show(null, [element("p", { textContent: message }), ...below], [...buttons].reverse());
}

/** Where the paragraphs of a text file end: with a few lines of it as paragraphs, when each line is one and when only an
    empty line parts them. Whether the lines were broken by hand, or null for Cancel. */
export async function linesDialog(name, samples, byHand) {
  const names = ["At the end of every line", "Only at an empty line, and the other lines go on"];
  const options = names.map((label, n) => {
    const one = option("lines", label, (n === 1) === byHand);
    dress(one.firstChild, { ariaLabel: label });
    one.className = "sample";
    one.append(element("div", {}, ...samples[n].map((text) => element("p", {}, text))));
    return one;
  });
  const question = `Where does a paragraph of “${name}” end?`;
  const answer = await show(question, [title(question), choice(question, ...options)]);
  return answer === "OK" ? options[1].firstChild.checked : null;
}

/** About WriteThen… */
export async function aboutDialog() {
  const made = date(new Date(VERSION.date), { dateStyle: "long", timeZone: "UTC" });
  const home = "https://github.com/Oele/writethen";
  const link = (textContent, href) => element("a", { textContent, href, target: "_blank", rel: "noopener" });
  await show("About WriteThen", [element("div", { className: "about" }, element("img", { src: "icon.svg", alt: "" }), element("div", {},
    element("h2", { textContent: "WriteThen" }),
    element("p", { textContent: `Version of ${made}${VERSION.commit && ` (${VERSION.commit})`}` }),
    element("p", { textContent: "A word processor that aims to behave like WriteNow, the word processor for the Macintosh." }),
    element("p", {}, link("Source code", home), " · ", link("License: Apache 2.0", `${home}/blob/main/LICENSE`),
      " · ", link("Word lists for spelling: SCOWL, OpenTaal", `${home}/blob/main/words/COPYRIGHT`)),
    element("p", { textContent: "WriteThen is an independent project. It is not affiliated with or endorsed by the original developers, publishers or rights holders of WriteNow." }),
  ))], ["OK"]);
}

/** Merge…: the records, as numbers from 1 or -1 where none is given, and whether the letters go to
    the printer. */
export async function mergeDialog() {
  const [from, to] = [1, 2].map(() => numberField(null, 1, 65535, { optional: true }));
  const [all, some] = [option("records", "All", true), option("records", "From", false)];
  from.oninput = to.oninput = () => (some.querySelector("input").checked = true);
  some.append(from, element("span", { textContent: "To" }), to);
  const answer = await show("Merge", [
    element("p", { textContent: "Range of records to merge:" }), choice("Range of records to merge", all, some),
    element("p", { textContent: "Send merged documents to:" }),
  ], ["Cancel", "New Document", "Printer"]);
  if (answer === "Cancel") return null;
  const given = (input) => ((some.querySelector("input").checked && input.number) || -1);
  return { from: given(from), to: given(to), printer: answer === "Printer" };
}

/** A question an ASK or SET command puts while a letter is merged, with the answer before; null for
    Stop Merge. */
export async function askDialog(message, before) {
  const answer = element("input", { type: "text", value: before, autocomplete: "off" });
  // The letter's own words.
  answer.ariaLabel = message;
  const content = [element("p", {}, message), field("", answer)];
  return (await show("Merge", content, ["Stop Merge", "Continue"])) === "Continue" ? answer.value : null;
}

/** Asks for a file for `use`: with the browser's dialog, through an input whose change event calls it,
    or with the computer's own. */
export async function pickFile(input, title, use) {
  if (host) {
    const file = await host.choose(say(title));
    return file && use(file);
  }
  input.value = "";
  input.click();
}

/** Asks for a file with a button that opens the browser's own dialog: a page may do that only when
    something is clicked. */
export async function chooseDialog(heading, message) {
  if (host) return host.choose([heading, message ?? ""].map((text) => say(text)).join(" ").trim());
  const file = element("input", { type: "file" });
  dress(file, { ariaLabel: heading });
  const answer = await show("Open", [
    element("p", { textContent: heading }), ...(message ? [element("p", { textContent: message })] : []), file,
  ], ["Cancel", "Open"]);
  return answer === "Open" ? file.files[0] ?? null : null;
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
  const [columns, rows] = [numberField(5, 1, 40), numberField(3, 1, 60)];
  columns.autofocus = true; // It has the keyboard, and not the formats before it (spec/tables.md).
  const size = text ? [] : [fields(field("Columns", columns), field("Rows", rows))];
  const name = text ? "Text to Table" : "Insert Table";
  arrows(formats);
  // Return takes the one that has the keyboard, and the dialog's OK.
  formats.addEventListener("keydown", (e) => {
    if (e.key !== "Enter") return;
    e.preventDefault();
    e.target.click();
    e.target.form.requestSubmit(e.target.form.elements[0]);
  });
  const answer = await show(name, [title(name), formats, ...size]);
  return answer === "OK" ? { format, columns: columns.number, rows: rows.number } : null;
}

// Paper, width and height in points.
const PAPERS = [["US Letter", 612, 792], ["US Legal", 612, 1008], ["A4", 595, 842], ["B5", 499, 708]];

/** Page Setup…: the settings as chosen, from those in `now` (Session.pageSetup). Lengths are in the
    ruler's unit, `unit` points long, which Ruler Reduction makes longer or shorter (spec/dialogs.md). */
export async function pageSetupDialog(now, unit, centimetres) {
  const upright = [now.paperWidth, now.paperHeight].sort((a, b) => a - b);
  const papers = [...PAPERS];
  const [name, whole] = centimetres ? ["cm", 72 / 2.54] : ["in.", 72];
  const shown = (points) => +(points / unit).toFixed(2);
  if (!papers.some(([, w, h]) => w === upright[0] && h === upright[1])) {
    const [w, h] = upright.map((n) => +(n / whole).toFixed(2));
    papers.push([`${w} × ${h} ${name}`, ...upright]);
  }
  const check = (label, checked) => {
    const input = element("input", { type: "checkbox", checked: !!checked });
    return { input, row: element("label", {}, input, element("span", { textContent: label })) };
  };
  const length = (points) => numberField(shown(points), 0, 50, { decimals: true });
  const paper = element("select", {}, ...papers.map(([textContent, w, h], value) =>
    element("option", { textContent, context: "paper", value, selected: w === upright[0] && h === upright[1] })));
  const across = check("Landscape", now.paperWidth > now.paperHeight);
  const scale = numberField(now.scale, 25, 400);
  const firstPage = numberField(now.firstPage, 0, 65535);
  const autoNotes = check("Auto-Number Footnotes", now.autoNotes);
  const firstNote = numberField(now.firstNote, 1, 65535);
  const bands = check("Set Header/Footer Height", now.fixedBands);
  const [header, footer, left, right] = [now.header, now.footer, now.bindingLeft, now.bindingRight].map(length);
  const columns = numberField(now.columns, 1, 10);
  const alternate = check("Alternate", now.alternate);
  const fractional = check("Fractional Widths", now.fractional);
  const wrap = numberField(now.wrap, 6, 64);
  const ruler = numberField(now.ruler, 25, 400);
  const dim = () => {
    header.disabled = footer.disabled = !bands.input.checked;
    firstNote.disabled = !autoNotes.input.checked;
  };
  bands.input.onchange = autoNotes.input.onchange = dim;
  dim();
  const group = (...rows) => element("fieldset", {}, ...rows);
  const answer = await show("Page Setup", [title("Page Setup"), element("div", { className: "setup" },
    group(field("Paper", paper), across.row, field("Reduce or enlarge, %", scale)),
    group(field("Number of columns", columns), field("Page wrap factor, pts.", wrap), fractional.row, field("Ruler reduction, %", ruler)),
    group(field("Starting page number", firstPage), autoNotes.row, field("Starting number", firstNote)),
    group(field(`Binding margin left, ${name}`, left), field(`Right, ${name}`, right), alternate.row),
    group(bands.row, field(`Header, ${name}`, header), field(`Footer, ${name}`, footer)))]);
  if (answer !== "OK") return null;
  // A length left as it was stays exact.
  const points = (input, before) => (input.number === shown(before) ? before : Math.round(input.number * unit));
  const [, w, h] = papers[+paper.value];
  return {
    paperWidth: across.input.checked ? h : w,
    paperHeight: across.input.checked ? w : h,
    header: points(header, now.header),
    footer: points(footer, now.footer),
    bindingLeft: points(left, now.bindingLeft),
    bindingRight: points(right, now.bindingRight),
    wrap: wrap.number,
    scale: scale.number,
    columns: columns.number,
    firstPage: firstPage.number,
    firstNote: firstNote.number,
    autoNotes: +autoNotes.input.checked,
    fixedBands: +bands.input.checked,
    alternate: +alternate.input.checked,
    fractional: +fractional.input.checked,
    ruler: ruler.number,
  };
}

/** WriteThen Preferences…: the settings as chosen, from those in `now`. The language of the interface can be "", the
    computer's. */
export async function preferencesDialog(now) {
  const all = languages();
  const chosen = all.findIndex(({ code }) => code === chosenLanguage());
  const language = element("select", {}, element("option", { textContent: "As the computer has it", value: "" }),
    ...all.map(({ code, name }, k) => element("option", { value: code, selected: k === chosen }, name)));
  const popup = (names, second) =>
    element("select", {}, ...names.map((textContent, k) => element("option", { textContent, value: k, selected: second === !!k })));
  const marks = popup(["Curly: “ ”", 'Straight: " "'], now.straight);
  const increments = popup(["Inches", "Centimeters"], now.centimetres);
  const looks = popup(["Modern", "Classic"], now.classic);
  const pointer = popup(["Thin", "Thick"], now.thick);
  const keep = element("input", { type: "checkbox", checked: !now.drop });
  const fonts = element("input", { type: "checkbox", checked: !now.plainFonts });
  const answer = await show("WriteThen Preferences", [title("WriteThen Preferences"),
    fields(field("Language", language), field("Quotation marks", marks), field("Ruler increments", increments), field("Look & Feel", looks), field("Text pointer", pointer)),
    element("label", {}, keep, element("span", { textContent: "Keep changes by hand when a style is edited" })),
    element("label", {}, fonts, element("span", { textContent: "Actual fonts in the Font menu" }))]);
  const [straight, centimetres, classic, thick] = [marks, increments, looks, pointer].map((select) => select.value === "1");
  if (answer !== "OK") return null;
  return { language: language.value, straight, centimetres, classic, thick, drop: !keep.checked, plainFonts: !fonts.checked };
}

/** Modern or Classic, side by side: whether it is to be Classic, as it is now where the user leaves it so. */
export async function lookDialog(classic) {
  const { lang } = document.documentElement;
  const cards = LOOKS.map(({ name, picture, lines }, k) => {
    const [named, told] = [`look-${k}`, `look-${k}-lines`];
    const input = element("input", { type: "radio", name: "look", checked: classic === !!k, autofocus: classic === !!k });
    input.setAttribute("aria-labelledby", named);
    input.setAttribute("aria-describedby", told);
    return element("label", {}, element("img", { src: lang === "en" ? picture : picture.replace(".", `-${lang}.`), alt: "", width: 336, height: 252 }),
      element("span", {}, input, element("b", { id: named, textContent: name })),
      element("ul", { id: told }, ...lines.map((textContent) => element("li", { textContent }))));
  });
  const row = choice("Look & Feel", ...cards);
  row.className = "looks";
  // With its pictures, unless they take long: without a network one can choose too.
  const pictures = Promise.allSettled(cards.map((card) => card.querySelector("img").decode()));
  await Promise.race([pictures, new Promise((enough) => setTimeout(enough, 1000))]);
  const answer = await show("Look & Feel", [element("h2", { textContent: "Modern or Classic?" }),
    element("p", { textContent: "Your documents are the same in both." }), row,
    element("p", { textContent: "You can choose again at any time, at the top right of the window." })], ["OK"]);
  return answer === "OK" ? cards[1].querySelector("input").checked : classic;
}

/** Clean Up Windows…: one of the five arrangements, by its number. `frames` gives the places of windows in one
    (Session.arrangement), here of a few small ones; the front one is drawn last. */
export async function windowsDialog(frames) {
  const arrangements = [["Each title above the next", 4], ["On one place", 1], ["Above each other", 2], ["Beside each other", 2], ["Small, in rows", 4]];
  const picture = (n, count) => {
    const windows = frames(n, Array(count).fill(45), { width: 45, height: 36, smallestWidth: 18, smallestHeight: 18, title: 5 });
    const drawn = windows.reverse().map(({ x, y, width, height }) =>
      `<path d="M${x + 0.5} ${y + 0.5}h${width - 2}v${height - 2}h${2 - width}zm0 4h${width - 2}"/>`);
    return `<svg viewBox="0 0 45 36">${drawn.join("")}</svg>`;
  };
  const row = element("div", { className: "arrangements" }, ...arrangements.map(([title, count], value) =>
    element("button", { value, title, ariaLabel: title, innerHTML: picture(value, count) })));
  const answer = await show("Clean Up Windows", [title("Clean Up Windows"), arrows(row)], ["Cancel"]);
  return answer === "Cancel" ? null : +answer;
}

/** Change Case…: 0 Capitalize Words, 1 Lowercase, 2 Uppercase. */
export async function caseDialog() {
  const cases = ["Capitalize Words", "Lowercase", "Uppercase"];
  const chosen = cases.indexOf(await show("Change Case", [element("p", { textContent: "Change case of selected text to:" })], ["Cancel", ...cases]));
  return chosen < 0 ? null : chosen;
}

/** Count…: what the core counted. */
export async function countDialog(count) {
  const rows = [
    ["Words", count.words], ["Characters", count.characters], ["Paragraphs", count.paragraphs],
    ["Characters per word", count.characters_per_word], ["Words per paragraph", count.words_per_paragraph],
  ];
  const table = element("table", {}, ...rows.map(([label, n]) =>
    element("tr", {}, element("th", { scope: "row", textContent: `${label}:` }), element("td", {}, shownNumber(n)))));
  const what = {
    document: "In the entire document", headers: "In headers and footers", footnotes: "In footnotes", selection: "In the selected text",
  };
  await show("Count", [element("p", { textContent: what[count.of] }), table], ["OK"]);
}

/** Space Between Paragraphs…: `now` is what the selected paragraphs have in common (wt_paragraph_space_json). What they
    do not is empty here. What is left as it was, or empty, is negative in the answer: it stays with each of them. So does
    that there is none between those of one style, which a file can bring along. */
export async function paragraphSpaceDialog(now) {
  const [above, below] = [now.above, now.below].map((points) => numberField(points, 0, 1584, { decimals: true, optional: true }));
  const name = "Space Between Paragraphs";
  const answer = await show(name, [title(name), fields(field("Above, in points", above), field("Below, in points", below))]);
  if (answer !== "OK") return null;
  const points = (input, before) => (input.number === null || input.number === before ? -1 : input.number);
  return [points(above, now.above), points(below, now.below), -1];
}

export async function sizeDialog() {
  const size = numberField(12, 1, 500);
  return (await show("Size", [field("Size in points", size)])) === "OK" ? size.number : null;
}

/** Go to Page…, with the number the core proposes. */
export async function pageDialog(next) {
  const page = numberField(next, 0, 99999);
  return (await show("Go to Page", [field("Go to page", page)])) === "OK" ? page.number : null;
}

/** The media type of a .docx. */
export const DOCX = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
/** What Save As… offers, in WriteNow's order with Word behind them, what the names of such files end with, and their
    media types as in app.webmanifest. Their places are the numbers that `saveDialog` gives. */
const TYPES = [["WriteNow", ".wn", "application/x-writenow"], ["Text", ".txt", "text/plain"], ["Text with line breaks", ".txt", "text/plain"], ["MacWrite", ".mw", "application/x-macwrite"], ["WriteNow 2.2", ".wn", "application/x-writenow"], ["RTF", ".rtf", "application/rtf"], ["Word (.docx)", ".docx", DOCX]]
  .map(([label, extension, mime], number) => ({ label, extension, mime, number, older: false }));
/** The place in it of Word's. */
export const WORD = 6;
/** The same in Modern: the older kinds stand last, below a line. */
const MODERN = [0, 5, WORD, 1, 2, 3, 4].map((n) => ({ ...TYPES[n], older: n === 3 || n === 4 }));
MODERN[0].label = "WriteThen (.wn, opens in WriteNow 4 too)";
/** One of them for a dialog of the browser, which says itself what the names end with. */
export function typeFor(type, classic) {
  const { label, ...others } = (classic ? TYPES : MODERN).find(({ number }) => number === type);
  return { ...others, label: say(label).replace(/ \(.*/, "") };
}

// The names of files, by the same rule as the applications have (desktop/src/ask.rs).
/** A name with the extension of its type in the place of another type's. */
export function withExtension(name, type) {
  const has = TYPES.find(({ extension }) => name.length > extension.length && name.toLowerCase().endsWith(extension));
  return (has ? name.slice(0, -has.extension.length) : name) + TYPES[type].extension;
}
/** The type that is meant with a name, where `type` was chosen: a name that ends as those of another one do means that. */
export function meant(name, type, classic) {
  const ends = ({ extension }) => name.toLowerCase().endsWith(extension);
  return ends(TYPES[type]) ? type : ((classic ? TYPES : MODERN).find(ends)?.number ?? type);
}
/** The name of a file of that type: one that has some extension stays as it is. That of “Version 1.5” is none. */
export const fileName = (name, type = 0) => (/\.\w*[a-z]\w*$/i.test(name) ? name : withExtension(name, type));

/** Save As…: the name to save under and as what, a number in TYPES, of which `type` is proposed. `own` is what the
    document's own file is of, if it could be saved there. Without `asksName` a dialog of the browser asks for that. */
export async function saveDialog(name, classic, type, own, asksName = true) {
  const kinds = classic ? TYPES : MODERN;
  const proposed = kinds.findIndex(({ number }) => number === type);
  if (host) {
    const types = kinds.map(({ label, extension, older, number }) => ({ label: say(label), extension, older, own: number === own }));
    const place = await host.saveAs(name, types, proposed);
    return place && { ...place, type: kinds[place.type].number };
  }
  const input = element("input", { value: withExtension(name, type), required: true });
  const types = kinds.map(({ label }, n) => option("type", label, n === proposed));
  types.forEach((t, n) => (t.firstChild.onchange = () => (input.value = withExtension(input.value, kinds[n].number))));
  if (!asksName) types[proposed].firstChild.autofocus = true;
  const named = Object.assign(field("Save this document as", input), { className: "above" });
  const [old, below] = [kinds.findIndex(({ older }) => older), [...types]];
  if (old > 0) below.splice(old, 0, element("hr"));
  const content = [title("Save As"), ...(asksName ? [named] : []), element("p", { textContent: "Save as type" }), choice("Save as type", ...below)];
  const shown = show("Save As", content, ["Cancel", "Save"]);
  input.setSelectionRange(0, input.value.lastIndexOf(".")); // What is typed takes the place of the name alone.
  if ((await shown) !== "Save") return null;
  const [given, chosen] = [input.value.trim(), kinds[types.findIndex((t) => t.firstChild.checked)].number];
  const means = meant(given, chosen, classic);
  return given ? { name: fileName(given, means), type: means } : null;
}

/** Insert Date/Time… in Modern: one of the forms of dates.js, those as text or those of a marker. */
export async function dateFormDialog([forms, markers]) {
  const options = [...forms, ...markers].map(({ text, chosen }) => option("form", text, !!chosen));
  const group = (label, ...some) => [element("p", { textContent: `${label}:` }), choice(label, ...some)];
  const answer = await show("Insert Date/Time", [
    title("Insert Date/Time"), ...group("As text, which stays as it is", ...options.slice(0, forms.length)),
    ...group("As a marker, which always shows the present date or time", ...options.slice(forms.length)),
  ]);
  return answer === "OK" ? [...forms, ...markers][options.findIndex((o) => o.firstChild.checked)] : null;
}

/** The same in Classic, as WriteNow has it. */
export async function dateDialog() {
  const [date, time] = [option("what", "Date", true), option("what", "Time", false)];
  const [text, marker] = [option("how", "Fixed Text", true), option("how", "Updating Marker", false)];
  const content = [title("Insert Date/Time"), choice("What to insert", date, time), element("hr"), choice("As", text, marker)];
  return (await show("Insert Date/Time", content)) === "OK" ? { time: time.firstChild.checked, marker: marker.firstChild.checked } : null;
}

/** Insert Horizontal Line…: `picture(line, fill, across)` draws one; `now` is the last choice. */
export async function lineDialog(picture, now) {
  const chosen = { ...now };
  const preview = element("div", { className: "preview" });
  const list = (what, name, count, make) => {
    const buttons = Array.from({ length: count }, (_, n) => {
      const button = element("button", { type: "button", ariaLabel: `${say(name)} ${n + 1}`, ariaPressed: n === chosen[what] }, make(n));
      button.onclick = () => {
        chosen[what] = n;
        buttons.forEach((b, k) => (b.ariaPressed = k === n));
        preview.replaceChildren(picture(chosen.line, chosen.fill, 260));
      };
      return button;
    });
    return arrows(element("div", { className: "lines", role: "group", ariaLabel: name }, ...buttons));
  };
  const lists = element("div", { className: "columns" },
    list("line", "Line", 24, (n) => picture(n, 0, 110)), list("fill", "Fill", 21, (n) => picture(8, n, 110)));
  preview.append(picture(chosen.line, chosen.fill, 260));
  const shown = show("Insert Horizontal Line", [title("Insert Horizontal Line"), lists, preview]);
  for (const b of lists.querySelectorAll("[aria-pressed=true]")) b.scrollIntoView({ block: "center" });
  return (await shown) === "OK" ? chosen : null;
}

/** The Color palette, as wt_palette_json tells of it, for letters or to fill cells: the present colour is marked, and
    shows below with its name, or the one under the pointer does. Resolves to a colour as the core takes it. */
export async function colourDialog({ colors, now }, name = "Color") {
  const css = (c) => `rgb(${c.map((part) => part >> 8).join()})`;
  const [swatch, below] = [element("div"), element("div")];
  const tell = (entry) => ([swatch.style.background, below.textContent] = [css(entry.color), entry.name]);
  const grid = element("div", { className: "swatches" });
  for (const [k, entry] of colors.entries()) {
    const button = element("button", { value: k, ariaLabel: entry.name });
    button.style.background = css(entry.color);
    if (`${entry.color}` === `${now.color}`) button.setAttribute("aria-current", "true");
    button.onpointerenter = button.onfocus = () => tell(entry);
    grid.append(button);
  }
  grid.onpointerleave = () => tell(now);
  tell(now);
  arrows(grid);
  const answer = await show(name, [title(name), grid, element("div", { className: "now" }, swatch, below)], ["Cancel"]);
  return colors[answer]?.color ?? null;
}

const LINES = [["None", 0], ["Hairline", 225], ["Line", 1], ["Thick", 3], ["Double", 5], ["Dotted", 17]];

/** The chosen cells with these lines round and between them: one cell, or four for several. */
function cellsPicture(styles, several) {
  const [left, top, right, bottom, x, y] = [6, 6, 126, 82, 66, 44];
  const ends = [[left, top, right, top], [right, top, right, bottom], [left, bottom, right, bottom], [left, top, left, bottom],
    ...(several ? [[left, y, right, y], [x, top, x, bottom]] : [])];
  const line = ([x1, y1, x2, y2], width, more = "") => `<path d="M${x1} ${y1}L${x2} ${y2}" stroke-width="${width}" ${more}/>`;
  const aside = ([x1, y1, x2, y2], by) => (y1 === y2 ? [x1, y1 + by, x2, y2 + by] : [x1 + by, y1, x2 + by, y2]);
  const drawn = (place, style) => ({
    [-1]: () => line(place, 1.5, 'stroke="#aaa"'),
    0: () => "",
    225: () => line(place, 0.5),
    1: () => line(place, 1.5),
    3: () => line(place, 4),
    5: () => line(aside(place, -1.75), 1.25) + line(aside(place, 1.75), 1.25),
    17: () => line(place, 1.5, 'stroke-dasharray="1.5 1.5"'),
  })[style]();
  // Some words in each.
  const cells = several ? [[left, top], [x, top], [left, y], [x, y]] : [[left, top]];
  const words = cells.map(([a, b]) => [10, 18, 26].map((down, n) => line([a + 8, b + down, a + (n < 2 ? 50 : 34), b + down], 3, 'stroke="#ccc"')));
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 132 88");
  svg.innerHTML = `<path d="M${left} ${top}H${right}V${bottom}H${left}z" fill="#fff" stroke="none"/>${words.flat().join("")}${
    ends.map((place, n) => drawn(place, styles[n])).join("")}`;
  return svg;
}

/** Six styles, for the top, right, bottom, left, level and upright lines; -1 leaves one. With what they are `now`, -1
    where the cells differ, the dialog shows that, and a picture of the cells. */
export async function bordersDialog(several, now) {
  const lines = ["Top", "Right", "Bottom", "Left", ...(several ? ["Level lines inside", "Upright lines inside"] : [])];
  const list = (styles) => element("select", {}, ...styles.map(([textContent, value]) => element("option", { textContent, value })));
  if (!now) {
    const choices = lines.map(() => list([["Leave as it is", -1], ...LINES]));
    const answer = await show("Cell Borders", [title("Cell Borders"), fields(...lines.map((l, k) => field(l, choices[k])))]);
    return answer === "OK" ? Array.from({ length: 6 }, (_, k) => +(choices[k]?.value ?? -1)) : null;
  }
  const differ = () => element("option", { textContent: "Different", value: -1 });
  const choices = lines.map((_, k) => {
    const select = list(LINES);
    if (now[k] < 0) select.prepend(differ());
    select.value = now[k];
    return select;
  });
  const round = list(LINES);
  const picture = element("div", { className: "cells", ariaHidden: "true" });
  const tell = () => {
    const styles = choices.map((select) => +select.value);
    picture.replaceChildren(cellsPicture(styles, several));
    round.querySelector("[value='-1']")?.remove();
    const one = styles.slice(0, 4).every((style) => style === styles[0]);
    if (!one) round.prepend(differ());
    round.value = one ? styles[0] : -1;
  };
  round.onchange = () => {
    if (+round.value < 0) return;
    for (const select of choices.slice(0, 4)) select.value = round.value;
    tell();
  };
  for (const select of choices) select.onchange = tell;
  tell();
  const answer = await show("Borders", [title("Borders"), picture,
    fields(field("All round", round), ...lines.map((l, k) => field(l, choices[k])))]);
  return answer === "OK" ? now.map((style, k) => (choices[k] && +choices[k].value !== style ? +choices[k].value : -1)) : null;
}
