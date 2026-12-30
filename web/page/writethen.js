// WriteThen in a web page: menus, keys, mouse and dialogs round the core.

import { FIREFOX, IOS, base64, bytesOf, loadCore } from "./core.js";
import { ZOOMS, buildDesk } from "./desk.js";
import { drawView, handlesOf } from "./draw.js";
import {
  DOCX, WORD, aboutDialog, alertBox, bordersDialog, caseDialog, colourDialog, countDialog, dateDialog, dateFormDialog, dismiss,
  fileName, focusText, focusTextAgain, lineDialog, linesDialog, lookDialog, pageDialog, pageSetupDialog,
  meant, paragraphSpaceDialog, pickFile, preferencesDialog, saveDialog, sizeDialog, tableDialog, typeFor, windowsDialog, withExtension,
} from "./dialogs.js";
import { buildClipboard } from "./clipboard.js";
import { dateForms, insertDate, setClock } from "./dates.js";
import { newDocument, saveAsDefault, textDocument } from "./default.js";
import { fileOf, ownFile, pickOpen, pickPlace, writeFile, writes } from "./disk.js";
import { buildFind } from "./find.js";
import { findOthers } from "./fonts.js";
import { Unreadable, contents, host } from "./host.js";
import { MAC, MOVED, OF_STYLES, keyOf, moveOf, signOf } from "./keys.js";
import { TOOLS, buildMenus, leaveKeyboard } from "./menus.js";
import { buildMerging } from "./merge.js";
import { givePngs, pngOf } from "./png.js";
import { applyPreferences, isLookChosen, keepPreferences, lookIsChosen, preferences, readPreferences, usualUnit } from "./preferences.js";
import { closeDocument, preview, printDocument, showPages } from "./print.js";
import { buildReader, buildVoice } from "./reader.js";
import { OF_WORD, buildRecovery, isKnown, onUser } from "./recover.js";
import { buildRuler } from "./ruler.js";
import { buildSpelling } from "./spelling.js";
import { buildStyleBar, buildStyles, isStyleKey } from "./styles.js";
import { buildPanels, buildWindow } from "./window.js";
import { clock, date, element, keepLanguage, readWords, say, speak } from "./words.js";

const $ = (id) => document.getElementById(id);
const [desk, space, canvas, keys, palette, wayBack] = ["desk", "space", "view", "keys", "palette", "way-back"].map($);
let blink;
let recovery; // what keeps a copy of the document, once the page is there
let over = false; // whether the core has stopped
let givenUp = false; // the question about changes was answered for Quit, and nothing was done since
let ending; // what is said then
const Session = await loadCore("writethen_web.wasm", stopped);
readWords(Session, MAC);
ending = lastWords();

let session = newDocument(Session);
usualUnit(Session.centimetres());
let listened = !!host?.read; // whether something reads the screen aloud, as far as the program round the page knows
/** What a document does not know: the preferences, and how much of the text the field is to have (reader.js). */
function prepare(session) {
  applyPreferences(session);
  session.call("set_reads", +listened, 0);
}
prepare(session);
/** What a document is called that has no name yet. */
let untitled = say(host?.untitled ?? "Untitled");
let name = untitled;
let named = false; // whether Save knows what to call it
let word = false; // whether its own file is a .docx (docs/docx.md)
let onDisk = null; // that file, in a browser that lets the page write in it (disk.js)
let unsaved = false; // whether it is one that was made elsewhere and has never been saved
let fresh = true; // whether it is still the one that the page began with
let toldChanged = false; // whether the program round the page knows of changes that are not saved
let view;
let format;
let caretOn = true;
let landing = null; // where a picture that is being dragged would go
const pages = buildDesk(desk, space, () => session);
wayBack.append(element("button", { textContent: "Back to the Text", onclick: goBack }));
/** Whoever asks the computer for less motion has an insertion point that does not blink. */
const still = matchMedia("(prefers-reduced-motion: reduce)");
still.addEventListener("change", () => refresh());

/** Asks the core what to show and shows it. The core scrolls to follow the insertion point
    and a drag. */
function refresh() {
  // A core that has stopped has nothing to show any more, also where the window becomes another size meanwhile.
  if (over) return;
  setClock(session);
  view = pages.show();
  // It takes its room from the pages.
  if (showWayBack()) view = pages.show();
  format = session.json("format_json");
  dressField();
  palette.hidden = !view.palette;
  if (view.palette) palette.querySelector("[data-tool='7']").disabled = !session.call("can_join");
  caretOn = true;
  clearInterval(blink);
  if (!still.matches) blink = setInterval(() => ((caretOn = !caretOn), draw()), 530);
  draw();
  reader.show();
  showCaret();
  followCaret();
  ruler();
  showStyles();
  showStyleBar();
  wayBack.firstChild.disabled = !$("styles").hidden;
  spelling.followText(session);
  recovery.touched();
  // In Modern Return does not delete what somebody may not know of.
  const answers = !view.alert?.includes("delete") ? ["OK"] : preferences().classic ? ["OK", "Cancel"] : ["Cancel", "Delete"];
  // Asked again while it is there, as when the window becomes another size, its button would lose the keyboard.
  if (!view.alert || (view.alert === question.alert && question.form.isConnected && $("dialog").open)) return;
  alertBox(view.alert, answers).then((answer) => {
    session.say("key", answer === "Cancel" ? "alt+period" : "Return");
    refresh();
  });
  question = { alert: view.alert, form: $("dialog").firstChild };
}
/** The field looks as the letters at the insertion point do, for a reader that is asked for it: nobody sees it. */
function dressField() {
  const { font, size, style, underline, strike, ruler } = format;
  Object.assign(keys.style, {
    fontFamily: JSON.stringify(font), fontSize: `${size}pt`, fontWeight: style & 1 ? "bold" : "normal",
    fontStyle: style & 2 ? "italic" : "normal", textAlign: ["left", "justify", "center", "right"][ruler.alignment],
    textDecoration: [underline && "underline", strike && "line-through"].filter(Boolean).join(" ") || "none",
  });
}
let question = {}; // what the core asked last, and its form in the window for dialogs

/** In Modern the headers and footers, and the notes, have the first command of View above them: they stand alone in the
    window, and where the text has gone to is not to be guessed. Says whether it came or went. */
function showWayBack() {
  const hidden = view.view === "document" || preferences().classic;
  if (wayBack.hidden === hidden) return false;
  wayBack.hidden = hidden;
  return true;
}
function goBack() {
  act((s) => s.call("show_view", 0));
  focusText();
}

/** The field that has the keyboard goes to the insertion point: a screen magnifier shows where that is, and an
    input method opens its window there. */
function followCaret() {
  const { left, top, right, bottom } = desk.getBoundingClientRect();
  const at = view.caret ?? view.highlight.at(-1) ?? view.chosen?.frame;
  if (!at) return;
  const [x, y] = pages.toScreen(at.x, at.y);
  const within = (n, from, to) => Math.min(Math.max(n, from), to);
  keys.style.left = `${within(x, left, right - 1)}px`;
  keys.style.top = `${within(y, top, bottom - 1)}px`;
  // As high as the line: a telephone keeps no more than this field in sight above the keyboard on its screen.
  if (!host) keys.style.height = `${within(at.height * pages.zoom, 1, Math.max(bottom - y, 1))}px`;
}

/** Where the insertion point is, or the end of the selection that moves. */
function active() {
  const { caret, highlight } = view;
  if (caret || !highlight.length) return caret;
  return reader.backward ? highlight[0] : { ...highlight.at(-1), x: highlight.at(-1).x + highlight.at(-1).width };
}
/** The core scrolls up and down to follow the insertion point. Where the page is wider than the window, this goes
    along to its sides, once it has moved: no further to the right than it must, so that the line's start is in sight
    where there is room for both. Within a line the page stays where it is for as long as the insertion point shows. */
function showCaret() {
  const at = active();
  if (!at || (at.x === went.x && at.y === went.y)) return;
  const middle = at.y + at.height / 2;
  const line = view.lines.findLast(({ top, height, pieces }) => top <= middle && middle < top + height && !(pieces[0]?.x > at.x));
  const isSame = line?.top === went.line;
  went = { x: at.x, y: at.y, line: line?.top };
  if (dragging) return; // That scrolls by itself.
  const { left, top, bottom } = desk.getBoundingClientRect();
  if (document.activeElement !== keys) {
    // The keyboard on a screen covers a part of the window, and the browser shows the field of the panel that has it:
    // what was found is to show in what is left.
    const { offsetTop, height } = visualViewport;
    const [from, to] = [at.y, at.y + at.height].map((y) => pages.toScreen(at.x, y)[1]);
    if (from >= top && from < offsetTop) desk.scrollTop -= offsetTop - from;
    else if (to <= bottom && to > offsetTop + height) desk.scrollTop += to - offsetTop - height;
  }
  const [start, x] = [line?.pieces[0]?.x ?? at.x, at.x].map((x) => pages.toScreen(x, at.y)[0] - left);
  const shows = (x) => x >= 0 && x + 2 <= desk.clientWidth;
  if (shows(x) && (isSame || shows(start) || x + AHEAD - start > desk.clientWidth)) return;
  desk.scrollLeft += x + AHEAD - desk.clientWidth;
}
/** So many pixels show behind the insertion point. */
const AHEAD = 12;
let went = {}; // where it was then

function ruler() {
  tellChanges();
  showRuler(format, space.getBoundingClientRect(), pages.zoom);
}

function draw() {
  if (over) return;
  const pictures = session.call("graphics_hidden", 1) ? null : (id) => session.picture(id);
  const focused = caretOn && !!document.activeElement?.closest("#keys, #context");
  const { composed } = reader;
  if (landing) drawView(canvas, { ...view, caret: landing }, pages.shown, true, pictures);
  else drawView(canvas, composed ? { ...view, composed: { ...format, text: composed } } : view, pages.shown, focused, pictures);
}

/** Runs one of the core's commands and shows the result. */
function act(f) {
  givenUp = false;
  f(session);
  refresh();
  if ($("styles").hidden) focusText();
}

/** The same for a command that may change how letters look, which nobody hears without being told. */
function command(f) {
  const before = format;
  act(f);
  reader.tell(before, format);
}

// The keys, with the names the core gives them: alt is Command, super Option.
const NAMES = {
  ArrowLeft: "Left", ArrowRight: "Right", ArrowUp: "Up", ArrowDown: "Down", Enter: "Return", Tab: "Tab",
  Backspace: "BackSpace", Delete: "Delete", Home: "Home", End: "End", PageUp: "Page_Up", PageDown: "Page_Down",
  ";": "semicolon", ".": "period", "-": "minus",
};
/** With Shift the keys with a point and a comma give other signs, which are not the same on every keyboard. */
const SIGNS = { ".": "period", ">": "period", ",": "comma", "<": "comma", Period: "period", Comma: "comma" };
const PASSED_ON = new Set(["Left", "Right", "Up", "Down", "Return", "Tab", "BackSpace", "Delete", "Home", "End",
  "Page_Up", "Page_Down"]);

/** The key's name. WebKitGTK does not know its own ⇧Tab. */
const nameOf = (e) => (e.key === "Unidentified" && e.code === "Tab" ? "Tab" : e.key);

/** Whether it is a function key that a style has: the others stay the browser's. */
const styleKey = (e) => /^F\d+$/.test(e.key) && !e.ctrlKey && !e.metaKey && isStyleKey(session, e.key);

/** Whether something of the document's styles has this key now: a style, or the dialog for one, which has WriteNow's
    for Cancel and for Superscript in both looks. */
function isOfStyles(shortcut) {
  if (OF_STYLES[shortcut]) return isStyleKey(session, OF_STYLES[shortcut]);
  if (!["alt+period", "alt+h"].includes(shortcut)) return false;
  const { dialog, list } = session.json("styles_json");
  return !!(dialog || list);
}

// With Control and Command a key is macOS's own: the emoji, the full screen, the dictionary.
if (MAC) window.addEventListener("keydown", (e) => e.ctrlKey && e.metaKey && e.stopImmediatePropagation(), true);
keys.addEventListener("keydown", (e) => {
  // Safari says that a composition is over before it gives the key that ended it, as number 229.
  if (e.isComposing || e.keyCode === 229) return;
  const isCommand = MAC ? e.metaKey : e.ctrlKey;
  const ofStyle = styleKey(e);
  const sign = isCommand && e.shiftKey && (SIGNS[e.key] ?? (/^\p{L}$/u.test(e.key) ? null : SIGNS[e.code]));
  const key = ofStyle ? e.key : (sign || NAMES[nameOf(e)]) ?? (e.key.length === 1 ? keyOf(e) : null);
  const modern = !preferences().classic;
  const move = modern && key && moveOf(e, key);
  if (move) {
    e.preventDefault();
    act((s) => s.say("key", move));
    return;
  }
  if (modern && e.key === "F7" && !ofStyle && !(e.ctrlKey || e.altKey || e.metaKey || e.shiftKey)) {
    e.preventDefault();
    if (over || !menus.isDimmed("alt+e")) commands.spelling();
    return;
  }
  if (modern && key === "Return" && !(isCommand || e.altKey || e.shiftKey) && !over && spelling.checksByReturn()) {
    e.preventDefault();
    return;
  }
  if (!key || !(isCommand || ofStyle || PASSED_ON.has(key))) return;
  if (isCommand && "cxv".includes(key) && !e.shiftKey && !host) return; // The clipboard's own events follow.
  const shortcut = (modern && isCommand && signOf(e)) || `${isCommand ? "alt+" : ""}${e.altKey ? "super+" : ""}${e.shiftKey ? "shift+" : ""}${key}`;
  if (modern && MAC && /^alt\+[hm]$/.test(shortcut)) return; // The system's Hide and Minimize.
  const run = isCommand && (((modern ? !isOfStyles(shortcut) && inModern : inClassic) || {})[shortcut] ?? commands[shortcut]);
  if (run) {
    e.preventDefault();
    // A core that has stopped says nothing of that any more, and the window can still be closed.
    if (over || !menus.isDimmed(shortcut)) run();
    return;
  }
  e.preventDefault();
  (isCommand ? command : act)((s) => {
    if (key === "Tab" && !e.repeat) {
      tabDown = e.timeStamp;
      s.call("hold_tab", 0);
    }
    s.say("key", shortcut);
    if (key === "Tab") s.call("hold_tab", 1);
  });
});
// A character typed before the Tab key is let go is that tab's leader (spec/keyboard.md), but not one
// that comes at once: that is somebody typing fast (docs/deviations.md). While Command is held a Mac
// does not tell that another key is let go.
let tabDown = 0;
const letTabGo = () => over || session.call("hold_tab", 0);
keys.addEventListener("keyup", (e) => nameOf(e) === "Tab" && letTabGo());
keys.addEventListener("keydown", (e) => {
  if (e.key === "Meta" || (e.key.length === 1 && e.timeStamp - tabDown < 200)) letTabGo();
});
keys.addEventListener("blur", () => {
  if (over) return;
  letTabGo();
  // To a dialog or a panel, not to another program: what is typed next is another step for Undo
  // (spec/editing.md).
  if (document.hasFocus()) session.call("end_typing");
});
// What is typed comes in through the field that a screen reader reads.
const reader = buildReader(keys, $("said"), () => session, act, { historyUndo: undo, historyRedo: () => commands.redo() }, host?.mute);
window.addEventListener("pointerdown", reader.settle, true);
keys.addEventListener("input", (e) => e.isComposing && draw());
keys.addEventListener("compositionend", draw);
if (host?.mute) buildVoice(host.say);
// To NVDA a page is a text to go through with keys of NVDA's own, and Escape goes back to that. This one is a program,
// and has a use for Escape, the arrows and the letters itself.
if (host && !host.mute) document.body.role = "application";
// The clipboard: this document keeps what it copied itself, and gives the system's clipboard
// text, RTF and, for other documents of WriteThen, everything.
const CLIP = "application/x-writethen";
let copied = {}; // what this document put on the system's clipboard
let latest = {}; // what a document in any of WriteThen's tabs put there last
let away = false; // whether something may have been copied elsewhere since
window.addEventListener("blur", () => (away = true));
// Firefox has none for a page that it may keep nothing for: then the tabs do not know of each other.
let tabs = { postMessage() {} };
try { tabs = new BroadcastChannel("writethen"); } catch { /* the system's clipboard has the text */ }
tabs.onmessage = ({ data }) => (data === "latest?" ? latest.all && tabs.postMessage(latest) : isLatest(data));
/** Now this is on the system's clipboard. */
function isLatest(put) {
  latest = put;
  clipboard.refresh(put);
}
tabs.postMessage("latest?");
function copy(key) {
  const some = view.selected;
  act((s) => s.say("key", key));
  return some ? share(ownClip()) : null;
}
/** What this document's own clipboard holds; `image` is the picture that is alone there, as a PNG file. */
function ownClip() {
  const bytes = session.bytes("clipboard");
  if (!bytes) return { text: "" };
  const alone = givePngs(session, false);
  const picture = alone && session.picture(alone.id);
  const image = picture ? pngOf(picture, alone) : null;
  const size = image && [alone.frame[3] - alone.frame[1], alone.frame[2] - alone.frame[0]];
  return { all: base64(bytes), text: session.text("clipboard_text", 0), image, size };
}
/** A clip's picture as a web page, which says how large it is: the clipboard's PNG files do not. */
const pictureHtml = ({ image, size }) =>
  `<img src="data:image/png;base64,${image}" width="${size[0] * 96 / 72}" height="${size[1] * 96 / 72}">`;
/** Puts what a page may put there by itself on the system's clipboard: a picture alone, or text. */
function write(clip) {
  if (!clip.image || !navigator.clipboard?.write) return navigator.clipboard?.writeText(clip.text) ?? Promise.resolve();
  const kinds = { "image/png": bytesOf(clip.image), "text/html": pictureHtml(clip) };
  const items = Object.entries(kinds).map(([type, data]) => [type, new Blob([data], { type })]);
  return navigator.clipboard.write([new ClipboardItem(Object.fromEntries(items))]);
}
/** Whether an image from the clipboard is the picture that was copied last in WriteThen: browsers write PNG
    files anew. */
async function isOurs(image) {
  if (!latest.image) return false;
  const [theirs, ours] = await Promise.all([image, new Blob([bytesOf(latest.image)])].map(pixels));
  return theirs?.width === ours?.width && theirs?.height === ours?.height && !!ours
    && theirs.data.every((n, i) => n === ours.data[i]);
}
/** This document has put `clip` on the system's clipboard. */
function share(clip) {
  [copied, away] = [clip, false];
  isLatest(clip);
  tabs.postMessage(clip);
  return clip;
}
/** ⌘Z. In WriteNow's habits, undone, Copy and Cut give back what was on the clipboard before (spec/editing.md), to other
    programs too, unless something was copied there in the meantime. */
function undo() {
  if (!preferences().classic) return act((s) => s.call("undo"));
  const copies = / (Copy|Cut)$/.test(session.text("undo_item"));
  act((s) => s.say("key", "alt+z"));
  // The program round the page can look; what copied nothing leaves nothing to know it by.
  if (!copies || (host && copied.all ? host.clipboard().all !== copied.all : away)) return;
  const clip = ownClip();
  if (host) {
    give(clip);
    share(clip);
  } else write(clip).then(() => share(clip), () => {});
}
function paste(all, text) {
  // An empty clipboard, or one with something that is not for a text: what was there before is not wanted.
  if (!all && !text) return;
  if (all && all !== copied.all && session.setClipboard(bytesOf(all))) copied = {};
  else if (!all && text && text !== copied.text) {
    session.say("set_clipboard_text", text);
    copied = {};
  }
  act((s) => s.say("key", "alt+v"));
}
/** Pastes another program's text with its formats, from the bytes of its RTF. */
async function pasteRtf(rtf, text) {
  // A picture has no text to know it by.
  const done = (!text || text !== copied.text) && (await Session.richText(rtf, pixels, (r) => r.give(session, text)));
  if (done) {
    copied = {};
    act((s) => s.say("key", "alt+v"));
  } else paste("", text);
}
/** Pastes a picture of another program, which has no text beside it. */
async function pasteImage(image) {
  if (await isOurs(image)) return paste(latest.all, "");
  const done = await insertImage(session, image);
  refresh();
  if (!done) alertBox("WriteThen cannot read the picture on the clipboard.", ["OK"]);
}
/** What is on the system's clipboard, for `paste`, a picture for `pasteImage`, RTF for `pasteRtf`, or files with pictures,
    beside which there is a text with their names. A page
    may read text and pictures only; the formats come from the tab that copied it. Where the browser refuses, `guess`
    takes what that copied last. */
/** Whether a text beside a copied picture is only where that comes from, as Safari has it, which may write some of its
    signs in another way there. */
function isAddress(text, address) {
  const scheme = address?.match(/^[a-z][a-z\d+.-]*:/i)?.[0];
  return !!scheme && !!text?.startsWith(scheme) && !/[\r\n]/.test(text.trim());
}
async function onClipboard(guess = true) {
  if (host) {
    const { all, text, image, rtf, files } = host.clipboard();
    return [all, text ?? "", image && new Blob([bytesOf(image)], { type: "image/png" }), rtf && bytesOf(rtf), files];
  }
  const items = await navigator.clipboard?.read?.().catch(() => null);
  if (!items && !(guess && latest.all)) return [];
  const [item] = items ?? [];
  const read = async (type) => (item?.types.includes(type) ? item.getType(type) : null);
  const own = await (await read("text/plain"))?.text();
  const text = isAddress(own, await (await read("text/uri-list"))?.text()) && item.types.includes("image/png") ? "" : own;
  const image = text ? null : await read("image/png");
  if (image && (await isOurs(image))) return [latest.all, ""];
  // Windows has other line ends. What is there without a text was copied elsewhere, unless ours had none either.
  const isSame = !items || (!image && (text ?? "").replaceAll("\r\n", "\n") === latest.text);
  return [isSame ? latest.all ?? null : null, text, image];
}
const clipboard = buildClipboard($("clipboard"), async (known) => {
  const [all, text, found, rtf, files] = known ? [known.all] : await onClipboard();
  const image = files?.length ? new Blob([await contents(files[0])]) : found;
  const holder = Session.create();
  if (all) holder.setClipboard(bytesOf(all));
  else if (rtf && (await Session.richText(rtf, pixels, (r) => r.give(holder, text)))) { /* with its formats */ }
  else if (text && !files?.length) holder.say("set_clipboard_text", text);
  else if (image && (await insertImage(holder, image))) ["alt+a", "alt+c"].forEach((key) => holder.say("key", key));
  const clip = holder.clip();
  holder.close();
  return clip;
}, focusText);
// Something may have been copied in another program; looking must not make the browser ask.
window.addEventListener("focus", async () => {
  // It may have been started since.
  const now = await host?.isRead();
  if (over || now === undefined || now === listened) return;
  listened = now;
  prepare(session);
  refresh();
});
window.addEventListener("focus", async () => {
  if ($("clipboard").hidden) return;
  const allowed = await navigator.permissions?.query({ name: "clipboard-read" }).catch(() => null);
  if (allowed?.state === "granted") clipboard.refresh();
});
/** Puts `put` on the clipboard by the program round the page, which gives other programs the RTF too. */
const give = (put) => host.copy({ ...put, rtf: session.text("clipboard_text", 1) });
/** Copy and Cut from the menu: the browser sends the event the keys send. */
function clip(event, key) {
  focusText();
  if (host) {
    const put = copy(key);
    if (put) give(put);
    return;
  }
  if (document.execCommand(event)) return;
  const put = copy(key);
  if (put) write(put).catch(() => {});
}
// Firefox gives other programs two bytes for each sign of RTF, and LibreOffice puts all its codes in the text then: they
// get the text alone there.
for (const [event, key] of [["copy", "alt+c"], ["cut", "alt+x"]]) {
  // Chromium and Safari: the command works though nothing is selected in the text field.
  keys.addEventListener(`before${event}`, (e) => e.preventDefault());
  keys.addEventListener(event, (e) => {
    e.preventDefault();
    const put = copy(key);
    if (!put) return;
    e.clipboardData.setData("text/plain", put.text);
    if (!FIREFOX) e.clipboardData.setData("text/rtf", session.text("clipboard_text", 1));
    e.clipboardData.setData(CLIP, put.all);
    if (put.image) {
      e.clipboardData.setData("text/html", pictureHtml(put));
      // An event has room for texts only. This takes its place, where the browser lets it: Safari not before
      // the event is over.
      setTimeout(() => write(put).catch(() => {}));
    }
  });
}
keys.addEventListener("paste", (e) => {
  e.preventDefault();
  const [all, text, rtf] = [CLIP, "text/plain", "text/rtf"].map((type) => e.clipboardData.getData(type));
  const files = [...e.clipboardData.files];
  // The Finder puts the name of a file beside it.
  const isName = (line) => files.some((file) => file.name.normalize() === line.split("/").pop().normalize());
  const isBeside = !text || isAddress(text, e.clipboardData.getData("text/uri-list")) || text.split(/[\r\n]+/).every(isName);
  const image = !all && isBeside && files.find((file) => file.type.startsWith("image/"));
  if (image) pasteImage(image);
  else if (rtf && !all) pasteRtf(new TextEncoder().encode(rtf), text);
  else paste(all, text);
});

// The mouse.
const place = (e) => pages.fromScreen(e.clientX, e.clientY);
const isIn = (r, x, y) => x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height;
/** The handle of the chosen picture that is at a place, as it shows. */
const handleAt = (x, y) => view.chosen && handlesOf(view.chosen, pages.zoom).find((h) => isIn(h.rect, x, y));
/** Where a handle was taken, from its place for the core: as large as it shows it may stick out of that. */
let grip = [0, 0];
const held = (e) => place(e).map((n, k) => n - grip[k]);
let dragging = false;
let first = 0; // the pointer that does so
canvas.addEventListener("pointerdown", (e) => {
  // With Control a Mac's one button is the right one.
  if (e.button !== 0 || (MAC && e.ctrlKey && !preferences().classic)) return;
  e.preventDefault();
  if (!$("styles").hidden) return;
  // Two fingers are no press, and choose no text: the first is let go when another comes down.
  if (!e.isPrimary) {
    for (const id of [first, e.pointerId]) if (canvas.hasPointerCapture(id)) canvas.releasePointerCapture(id);
    if (dragging && !finger) act((s) => s.call("release"));
    return letGo();
  }
  canvas.setPointerCapture(e.pointerId);
  first = e.pointerId;
  dragging = true;
  if (e.pointerType === "touch" && !handleAt(...place(e))) finger = e;
  else press(e);
});
/** The press of a finger, for as long as that may be about to scroll: what is typed next comes where it was to come, and
    not in the place of what the finger went over. */
let finger = null;
/** So many pixels a finger moves that is only put down. */
const LOOSE = 10;
function press(e) {
  finger = null;
  const at = place(e);
  const { core } = handleAt(...at) ?? {};
  grip = core && !isIn(core, ...at) ? [at[0] - core.x - core.width / 2, at[1] - core.y - core.height / 2] : [0, 0];
  const [x, y] = held(e);
  clicks = e.timeStamp - last.time < 400 && moved(e) < 5 ? clicks + 1 : 1;
  last = { x: e.clientX, y: e.clientY, time: e.timeStamp };
  act((s) => (e.shiftKey ? s.call("extend", x, y) : s.call("click", x, y, Math.min(clicks, 3))));
}
/** How far from the last press: on the screen, as a click may scroll the text under it. */
const moved = (e) => Math.hypot(e.clientX - last.x, e.clientY - last.y);
let clicks = 0;
let last = { x: 0, y: 0, time: -1000 };
const CURSORS = { right: "ew-resize", bottom: "ns-resize", corner: "nwse-resize", inside: "move" };
canvas.addEventListener("pointermove", (e) => {
  if (!canvas.hasPointerCapture(e.pointerId)) {
    const at = place(e);
    const handle = handleAt(...at)?.kind ?? (view.chosen && isIn(view.chosen.frame, ...at) && "inside");
    canvas.style.cursor = CURSORS[handle] ?? (view.columns.some((line) => isIn(line, ...at)) ? "col-resize" : "");
    return;
  }
  if (finger) {
    const [across, down] = [e.clientX - finger.clientX, e.clientY - finger.clientY].map(Math.abs);
    if (Math.max(across, down) < LOOSE) return;
    // Up and down is the browser's (style.css), which does not tell so at once, and not where there is nothing to scroll.
    if (down >= across) return canvas.releasePointerCapture(e.pointerId);
    press(finger);
  }
  if (moved(e) < 2) return;
  clearInterval(following);
  const { left, top, bottom } = desk.getBoundingClientRect();
  const right = left + desk.clientWidth;
  const go = () => {
    // The core scrolls up and down.
    if (e.clientX < left || e.clientX >= right) desk.scrollLeft += e.clientX < left ? -ASIDE : ASIDE;
    act((s) => s.call("extend", ...held(e)));
  };
  go();
  // Held still beside the window, it goes on scrolling (spec/mouse.md).
  if (e.clientY < top || e.clientY >= bottom || e.clientX < left || e.clientX >= right) following = setInterval(go, 50);
});
/** So many pixels at a time. */
const ASIDE = 36;
let following = 0;
function letGo() {
  dragging = false;
  finger = null;
  clearInterval(following);
}
canvas.addEventListener("lostpointercapture", letGo);
canvas.addEventListener("pointerup", () => {
  if (finger) press(finger);
  if (dragging) act((s) => s.call("release"));
});

// The menu of a right click, in Modern: WriteNow's mouse had one button. The browser's own has nothing for the text.
const hasContext = () => !over && !dragging && !preferences().classic && $("styles").hidden;
canvas.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  if (!hasContext()) return;
  const [x, y] = place(e);
  let on;
  act((s) => (on = [null, "Header", "Footer", "Footnote"][s.call("point_at", x, y)]));
  const edit = () => act((s) => {
    s.call("click", x, y, 2);
    s.call("release");
  });
  openContext(e.clientX, e.clientY, e.clientY, { on, edit });
});
/** The same with the keyboard, under the insertion point's line, or a selection's last. */
function contextByKey() {
  const { left, top } = keys.getBoundingClientRect();
  openContext(left, top, top + (active()?.height ?? 0) * pages.zoom, {}, true);
}
function openContext(x, top, bottom, about, byKey) {
  // It has the guesses for a wrong word if the words are there; it does not wait for them.
  spelling.fetchWords();
  menus.openContext(x, top, bottom, { ...about, picture: !!view.chosen }, byKey);
  draw();
}
keys.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  if (hasContext()) contextByKey();
});

desk.addEventListener("scroll", () => {
  view = pages.scroll();
  draw();
  followCaret();
  ruler();
});
// How large the pages show (desk.js): from the menu, and with the wheel or two fingers on a trackpad.
/** The place on the screen `x`, `y` keeps what it shows, or the insertion point does. */
function zoomTo(size, x, y, at) {
  if (x === undefined) {
    const { left, top, bottom } = desk.getBoundingClientRect();
    const isAtTop = desk.scrollTop === 0;
    at = active();
    [x, y] = at ? pages.toScreen(at.x, at.y) : [left, top];
    const isAway = x < left || x > left + desk.clientWidth || y < top || y > bottom;
    if (isAway) [x, y] = [left + desk.clientWidth / 2, (top + bottom) / 2];
    view = pages.zoomTo(size, x, y);
    if (at && !isAway) {
      // As after typing: with the line's start in sight, where there is room.
      went = {};
      showCaret();
    }
    // From the document's start it still shows that, if the insertion point does too.
    if (isAtTop && (!at || (at.y + at.height - pages.start) * pages.zoom < bottom - top)) desk.scrollTop = 0;
  } else view = pages.zoomTo(size, x, y, at);
  draw();
  followCaret();
  ruler();
  clearTimeout(keeping);
  keeping = setTimeout(pages.keepZoom, 300);
}
let keeping;
/** The next one of the menu's, up or down. */
function zoomBy(up) {
  const now = Math.round(pages.zoom * 100);
  const next = up ? ZOOMS.find((n) => n > now) : ZOOMS.findLast((n) => n < now);
  if (next) commands.zoom(next);
}
/** By a wheel or two fingers: `times` larger, under the pointer. What is less than a hundredth counts too. */
function zoomAt(e, times) {
  e.preventDefault();
  if (dragging || over) return;
  const now = Math.round(pages.zoom * 100);
  if (Math.round(exact) !== now) exact = now;
  exact = Math.min(Math.max(exact * times, ZOOMS[0]), ZOOMS.at(-1));
  if (Math.round(exact) === now) return;
  // The same place all along: from step to step it would shift, as the desk goes by whole pixels.
  const { clientX: x, clientY: y } = e;
  const isHeld = JSON.stringify([x, y, desk.scrollLeft, desk.scrollTop]) === fixed.where;
  if (!isHeld) fixed.at = pages.fromScreen(x, y);
  zoomTo(Math.round(exact), x, y, fixed.at);
  fixed.where = JSON.stringify([x, y, desk.scrollLeft, desk.scrollTop]);
}
let exact = 100;
const fixed = {};
// A trackpad's two fingers come as a wheel with Control, and 100 of it as 2.7 times larger. A real wheel's notch
// is about 100 too, which is a lot at once.
desk.addEventListener("wheel", (e) => {
  if (!e.ctrlKey && !(MAC && e.metaKey)) return;
  const by = e.deltaY * (e.deltaMode === 1 ? 16 : 1);
  zoomAt(e, Math.exp(-Math.min(Math.max(by, -12), 12) / 100));
}, { passive: false });
// Safari tells of the fingers themselves. Beside the text, as on a dialog, they make the whole page larger on an iPhone and
// an iPad. On the text they make that undone first, for which Safari must be let.
if (IOS) canvas.style.touchAction = "pan-y pinch-zoom";
let fingers = 1;
desk.addEventListener("gesturestart", (e) => {
  fingers = visualViewport.scale > 1.01 ? 0 : 1;
  if (fingers) e.preventDefault();
});
desk.addEventListener("gesturechange", (e) => {
  if (!fingers) return;
  zoomAt(e, e.scale / fingers);
  fingers = e.scale;
});
desk.addEventListener("gestureend", (e) => fingers && e.preventDefault());

// After the menus and the ruler are there. Windows gives a minimized window no size: what shows then stays as it is.
const resized = new ResizeObserver(() => desk.clientWidth && refresh());
document.fonts.addEventListener("loadingdone", draw);
// The keyboard on the screen of a telephone or a tablet lies over the page, and the browser may leave the window as high
// as it was: the page and a dialog end above it (style.css), and the line or the field that is typed in shows.
let covered = 0;
if (!host) visualViewport.addEventListener("resize", () => {
  const { height, scale } = visualViewport;
  const above = height * scale; // which is less too when the browser shows the page larger
  const inDialog = $("dialog").open;
  // Not innerHeight: Safari makes that less while it has scrolled the page up for a field.
  covered = inDialog && above < TIGHT ? 0 : Math.max(Math.round(document.documentElement.clientHeight - above), 0);
  const isTyping = covered > 0 && document.activeElement === keys;
  const { style, classList } = document.documentElement;
  style.setProperty("--covered", `${covered}px`);
  classList.toggle("tight", isTyping && above < TIGHT);
  if (covered && inDialog) document.activeElement.scrollIntoView({ block: "nearest" });
  if (!isTyping) return;
  refresh();
  const at = active();
  if (!at) return;
  const [from, to] = [at.y, at.y + at.height].map((y) => pages.toScreen(at.x, y)[1]);
  const { top, bottom } = desk.getBoundingClientRect();
  desk.scrollTop += from < top ? from - top : Math.max(Math.ceil(to - bottom), 0);
});
/** With less room than this above the keyboard, in pixels, the menus and the ruler give theirs to the text. A dialog has too
    little there, and the browser scrolls to its field. */
const TIGHT = 200;
// All of it is above the keyboard, but Safari has scrolled it up for the field before it was, or a finger does.
let settling;
document.addEventListener("scroll", () => {
  clearTimeout(settling);
  settling = setTimeout(() => ($("dialog").open && !covered) || scrollTo(0, 0), 200);
});
keys.addEventListener("focus", draw);
keys.addEventListener("blur", draw);

// Documents.
/** Another document in the place of this one, whose file is `own`, a .docx if `isWord`; without one Save asks for a
    name. `given` is whether the user let go of this one's changes already. Whether it came to that. */
async function use(next, title, own, isWord, given = false) {
  if (!given && !(await leave())) {
    next.close();
    return false;
  }
  recovery.forget();
  put(next, title, own, isWord);
  return true;
}
function put(next, title, own, isWord = false) {
  closeDocument(session);
  [session, name, named, word, unsaved, fresh, copied] = [next, title, !!own, isWord, false, false, {}];
  onDisk = own?.handle ? own : null;
  host?.adopt(own);
  spelling.ready(session);
  merging.ready();
  prepare(session);
  pages.reset();
  refresh();
  focusText();
}
const changed = () => unsaved || session.call("changed") === 1;
/** Shows the document's name, in Modern with whether it has such changes, and lets the program round the page
    know when that turns. */
function tellChanges() {
  const now = changed();
  const edited = now && !preferences().classic;
  $("name").textContent = name; // Classic's
  menus.tell(name, edited);
  document.title = `${edited ? "• " : ""}${name} – WriteThen`;
  if (host && now !== toldChanged) host.changed((toldChanged = now));
}
/** Whether another document can come in the place of this one, which is new and empty. */
const untouched = () => fresh && !named && !changed();
/** WriteNow's question before a changed document goes; false for Cancel. */
async function leave() {
  if (saving) await saving;
  if (!changed()) return true;
  const ask = preferences().classic ? [`Save changes to the WriteNow document “${name}” before closing?`]
    : [`Do you want to save the changes to “${name}”?`, named ? "If you do not, what you changed since you last saved it is lost." : "If you do not, all that you wrote in it is lost."];
  const answer = await alertBox(ask[0], ["Save", "Don’t Save", "Cancel"], ask[1]);
  // The file may take a while, and what is typed meanwhile is not in it.
  return answer === "Save" ? (await save()) && leave() : answer === "Don’t Save";
}
/** In a program: an empty window takes a file, else it gets one of its own. */
const inWindow = (file) => (untouched() ? open(file) : host.show(file));
async function openFile() {
  if (host) {
    const file = await host.open();
    return file && inWindow(file);
  }
  if (writes()) {
    const picked = await pickOpen();
    if (picked) return open(await fileOf(picked), picked);
    if (picked === null) return;
  }
  $("file").value = "";
  $("file").click();
}
$("file").addEventListener("change", (e) => e.target.files[0] && open(e.target.files[0]));
/** Whether a file is what Save writes for a Word document: with another name it is a template, or one with macros. */
const isDocx = (file, bytes) => /\.docx$/i.test(file.name ?? "") && bytes[0] === 0x50 && bytes[1] === 0x4b;
/** What a document is called that is made of a file of another kind: an older one, MacWrite, RTF, in Classic Word. The
    file stays as it is, so Save asks for a name. WriteNow puts its version behind it (spec/file-format-2.md, spec/import.md). */
const nameMade = (file) => file.name.replace(/\.(wn|mw|rtf|do[ct][xm]?)$/i, "") + (preferences().classic ? " (WN4)" : "");
/** Shows a file's document in the place of this one: whether it does. With its `handle` Save can write in it (disk.js). */
async function open(file, handle) {
  // It may be the file of this document: then it is read once that has been saved.
  let given = false;
  if (handle && onDisk && (await handle.isSameEntry(onDisk.handle))) {
    if (!(await leave())) return false;
    given = changed();
    file = await fileOf(handle);
  }
  const bytes = await contents(file);
  const own = handle ? await ownFile(handle, bytes) : file;
  const next = Session.open(bytes);
  if (next && Session.older(bytes)) return use(next, nameMade(file), null, false, given);
  if (next) {
    const done = await use(next, file.name ?? untitled, file.name === null ? null : own, false, given);
    unsaved = done && file.name === null;
    tellChanges();
    recovery.touched();
    return done;
  }
  let [shown, said] = [false, null];
  const isOwn = !preferences().classic && isDocx(file, bytes);
  const isRich = await Session.richText(bytes, pixels, async (rich) => {
    shown = await use(rich.open(isOwn), isOwn ? file.name : nameMade(file), isOwn ? own : null, isOwn, given);
    said = shown && rich.said();
  });
  if (said) await alertBox(said, ["OK"]);
  if (isRich) return shown;
  const text = await textIn(file, bytes, 0);
  if (text === null) return false;
  const breaks = await askLineBreaks(file.name, text);
  return breaks !== null && use(textDocument(Session, text, breaks), file.name.replace(/\.te?xt$/i, ""), null, false, given);
}
/** The day, if it is not today, and the time of a moment. */
function moment(time) {
  const when = new Date(time);
  return [when.toDateString() === new Date().toDateString() ? "" : date(when), clock(when)];
}

/** What is to be said when the core has stopped, which can look nothing up then: in the language. */
function lastWords() {
  return {
    stopped: say("Something went wrong in WriteThen, and it cannot go on."),
    today: say("The document opens again as it was at {1}."),
    before: say("The document opens again as it was on {1} at {2}."),
    lost: say("What was changed since the document was last saved is lost."),
  };
}
/** The core has stopped, and the page with it. The document comes back from its copy, in a new page. */
async function stopped() {
  over = true;
  clearInterval(blink);
  ending ??= lastWords();
  const made = recovery?.stop();
  if (host) return host.stopped();
  dismiss();
  const [day, time] = made ? moment(made) : [];
  const lost = !made ? ending.lost : day ? ending.before.replace("{1}", day).replace("{2}", time) : ending.today.replace("{1}", time);
  await alertBox(`${ending.stopped} ${lost}`, ["OK"]);
  location.reload();
}

/** Shows a document from the copy that was kept of it; see buildRecovery. */
async function bringBack(copy, trying) {
  copy.name ??= untitled;
  if (copy.tried) {
    const question = `WriteThen stopped when it brought back “${copy.name}”. Try once more?`;
    const answer = await alertBox(question, ["Try Again", "Discard", "Cancel"]);
    if (answer !== "Try Again") return answer === "Discard" ? false : null;
  }
  await trying(true);
  const next = isKnown(copy.format) ? Session.open(copy.bytes) : null;
  if (!next) {
    await trying(false);
    const message = `A copy of “${copy.name}” was kept by another version of WriteThen, and this one cannot read it.`;
    return (await alertBox(message, ["OK", "Discard"])) === "Discard" ? false : null;
  }
  const isWord = copy.format === OF_WORD;
  if (!isWord || !copy.saved) next.broughtBack(copy.saved);
  else await Session.richText(copy.saved, pixels, (rich) => rich.broughtBack(next));
  put(next, copy.name, copy.own, isWord);
  named = copy.named;
  await trying(false);
  const [day, time] = moment(copy.when);
  const brought = day ? `“${name}” was brought back as it was on ${day} at ${time}, before it could be saved.`
    : `“${name}” was brought back as it was at ${time}, before it could be saved.`;
  const moved = copy.moved ? ` ${say("Its file is not what it was: Save asks for a name.")}` : "";
  // Who does not want it closes it, and is asked then: nothing goes by one wrong button.
  await alertBox(say(brought) + moved, ["OK"]);
  return true;
}
// A file dropped on the window: a picture goes in the text, another file opens.
// WebKitGTK shows a page the files' addresses only, and says nothing of which files they are.
const holdsFiles = (e) => e.dataTransfer.types.includes("Files") || (!!host && e.dataTransfer.types.includes("text/uri-list"));
const isPicture = (file) => file.type.startsWith("image/");
/** Whether there may be a picture among them: not every browser tells before they are dropped. */
function holdsPicture(e) {
  const files = [...e.dataTransfer.items].filter((item) => item.kind === "file");
  return !files.length || files.some(isPicture);
}
/** Shows where in the text a picture that is dragged there goes. */
function showLanding(at) {
  if (JSON.stringify(at) === JSON.stringify(landing)) return;
  landing = at;
  draw();
}
const isOnDesk = (e) => desk.contains(e.target) && !$("dialog").open && $("styles").hidden; // As for a click.
window.addEventListener("dragover", (e) => {
  const holds = holdsFiles(e);
  if (holds) e.preventDefault();
  showLanding(holds && isOnDesk(e) && holdsPicture(e) ? session.json("insertion_json", ...place(e)) : null);
});
// It leaves the window, or the drag was given up.
window.addEventListener("dragleave", (e) => e.relatedTarget || showLanding(null));
window.addEventListener("drop", async (e) => {
  showLanding(null);
  if (!holdsFiles(e)) return;
  e.preventDefault();
  // The preview shows the document that would make way.
  if ($("dialog").open || !$("preview").hidden) return;
  let at = isOnDesk(e) && place(e);
  // The first one's, for Save: the browser gives it at once or not at all.
  const item = writes() && [...e.dataTransfer.items].find(({ kind }) => kind === "file");
  const handle = item && item.getAsFileSystemHandle?.().catch(() => null);
  // Of documents a tab opens the first; of pictures all go in.
  const inTab = (file, k, [first]) => !k || (isPicture(first) && isPicture(file));
  for (const dropped of host ? await host.dropped(e.dataTransfer.files) : [...e.dataTransfer.files].filter(inTab)) {
    if (!isPicture(dropped)) {
      await (host ? inWindow(dropped) : open(dropped, await handle));
      continue;
    }
    // The next one goes behind it.
    if (at) session.call("drop_at", ...at);
    at = null;
    await insertFile(dropped);
  }
});
// A file that the computer opens with WriteThen, where it is installed as an application.
let launched = false;
let looking; // for what was left behind, until the user has answered
window.launchQueue?.setConsumer(async ({ files }) => {
  if (!files.length) return;
  launched = true;
  await looking;
  open(await fileOf(files[0]), files[0]);
});

/** The text of a file that was to be read; for another kind it says what that is, and what to do (core/src/foreign.rs). */
async function textIn(file, bytes, to) {
  const told = Session.toldOf(file.name, bytes, to);
  if (told) await alertBox(told[0], ["OK"], told[1]);
  return told ? null : Session.textOf(bytes);
}

/** Whether a text file's lines were broken by hand: true, false, or null for Cancel. WriteNow asks it of every text; in
    Modern only of one that does not show it (core/src/line_breaks.rs). */
async function askLineBreaks(name, text) {
  if (!preferences().classic) {
    const { byHand, likely, samples } = Session.lineBreaks(text);
    return byHand ?? linesDialog(name, samples, likely);
  }
  const answer = await alertBox(`Does the text file “${name}” have line breaks inserted?`, ["No", "Yes", "Cancel"]);
  return answer === "No" ? false : answer === "Yes" ? true : null;
}

/** An image as pixels, 2000 at most either way. */
function drawn(image) {
  const kept = Math.min(1, 2000 / Math.max(image.width, image.height));
  const [width, height] = [image.width, image.height].map((n) => Math.max(1, Math.round(n * kept)));
  const c = Object.assign(document.createElement("canvas"), { width, height }).getContext("2d");
  c.drawImage(image, 0, 0, width, height);
  return c.getImageData(0, 0, width, height);
}
/** The same of an image file's bytes; null if the browser cannot read it. */
const pixels = (bytes) => createImageBitmap(new Blob([bytes])).then(drawn, () => null);

/** Puts an image into a document, as large as it is, or as wide as an empty page's text if it is
 *  wider: whether the browser can read it. */
async function insertImage(into, file) {
  const image = await createImageBitmap(file).catch(() => null);
  if (!image) return false;
  const points = Math.min(1, 468 / image.width);
  const [across, down] = [image.width, image.height].map((n) => Math.max(1, Math.round(n * points)));
  return into.insertImage(drawn(image), across, down);
}

/** A document, a picture or a text file. */
async function insertFile(file) {
  const bytes = await contents(file);
  let said = null;
  const insert = (rich) => {
    rich.insert(session);
    said = rich.said();
  };
  const done = session.insertDocument(bytes) || (await Session.richText(bytes, pixels, insert))
    || session.insertPict(bytes) || (await insertImage(session, new Blob([bytes])));
  const text = done ? null : await textIn(file, bytes, 1);
  if (text !== null) {
    const breaks = await askLineBreaks(file.name, text);
    if (breaks !== null) session.insertText(text, breaks);
  }
  refresh();
  if (said) await alertBox(said, ["OK"]);
}
$("insert-file").addEventListener("change", (e) => e.target.files[0] && insertFile(e.target.files[0]));

async function importStyles(file) {
  const bytes = await contents(file);
  const done = session.importStyles(bytes);
  refresh();
  if (!done && (await textIn(file, bytes, 2)) !== null) alertBox(`“${file.name}” has text alone, and no styles.`, ["OK"]);
}
$("styles-file").addEventListener("change", (e) => e.target.files[0] && importStyles(e.target.files[0]));

function download(content, title, type) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([content], { type }));
  link.download = title;
  link.click();
  reader.stay();
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}
/** Now what the document has is in its file, with what `agree` of `forWord` is about. */
function markSaved(agree) {
  agree?.();
  session.call(word ? "saved_docx" : "saved");
  unsaved = false;
  tellChanges();
  recovery.touched();
  return true;
}
/** What the program says when it could not save: the document stays as changed as it was. */
const failed = ({ message }) => alertBox(message, ["OK"]).then(() => false);

/** What asks something while the user went on waits until no other dialog is open. */
async function noDialog() {
  const dialog = $("dialog");
  while (dialog.open) await new Promise((closed) => dialog.addEventListener("close", () => setTimeout(closed), { once: true }));
}

let saving = null; // a Save that has not ended: whether it saved
/** In a browser one Save goes after the other. One that waited for another has nothing more to do if that went wrong, or
    if nothing was changed since. */
async function inTurn(job, isSave) {
  if (host) return job();
  while (saving) {
    const done = await saving;
    if (isSave && !(done && changed())) return done;
  }
  const work = job();
  saving = work.catch(() => false).then((done) => {
    saving = null;
    if (!over) session.call("saving", 0);
    return done;
  });
  await saving;
  return work;
}
/** Returns whether the document has been saved, as saveAs does. */
const save = () => inTurn(saveNow, true);
const saveAs = () => inTurn(saveAsNow, false);

/** What is to be in the document's file, as `forWord` gives it. Where somebody may type on while that is written, it is
    the document as it is now that will have been saved. */
async function make(isWord, name, replaces, sure) {
  const made = isWord ? await forWord(name, replaces, sure) : { bytes: session.save() };
  if (!host) session.call("saving", 1);
  return made;
}

async function saveNow() {
  // A document without a file: the browser asks for that, or WriteThen for a name.
  const asks = !onDisk && writes();
  if ((!named && !asks) || (named && host?.lent())) return saveAsNow();
  const proposed = word ? name : named ? fileName(name) : withExtension(name, 0);
  const { bytes, copy, agree } = await make(word, name, true);
  if (copy) return saveAsNow(true);
  if (!bytes) return false;
  if (asks) return (await goOn(bytes, proposed, word, agree)) ?? saveNow();
  if (onDisk) return saveOnDisk(bytes, agree);
  if (!host) {
    name = proposed;
    download(bytes, name, word ? DOCX : "application/octet-stream");
    refresh();
    return markSaved(agree);
  }
  let wrong = host.save(bytes, false);
  if (wrong?.changed) {
    if (!(await replacesOthers())) return false;
    wrong = host.save(bytes, true);
  }
  return wrong ? failed(wrong) : markSaved();
}
/** Whether the file is to be replaced though another program has changed it. */
const replacesOthers = async () => (await alertBox(
  `Another program has changed “${name}” since it was opened or saved here. Replace it all the same?`, ["Cancel", "Replace"])) === "Replace";

/** Why the browser did not write a file (disk.js). */
const WHY = {
  refused: "The browser lets WriteThen change the file only if you agree to that. Try again, or save the document in another file.",
  gone: "The file is no longer where it was. It may have been moved or deleted, or its disk is not connected.",
  failed: "The disk may be full, or the file may be protected or in use by another program.",
};
/** Says that a file was not written, and asks what now: "Try Again", "Save As…" or "Cancel". */
async function notSaved(name, why) {
  await noDialog();
  const [again, elsewhere] = ["Try Again", "Save As…"];
  return alertBox(`“${name}” is not saved.`, [...(why === "refused" ? [again, elsewhere] : [elsewhere, again]), "Cancel"], WHY[why]);
}
/** Save in the document's own file, by the browser. */
async function saveOnDisk(bytes, agree) {
  for (let anyhow = false; ;) {
    const wrong = await writeFile(onDisk, bytes, anyhow);
    if (!wrong) break;
    if (wrong === "changed") {
      await noDialog();
      if (!(await replacesOthers())) return false;
      anyhow = true;
      continue;
    }
    const answer = await notSaved(name, wrong);
    if (answer === "Save As…") return (await goOn(bytes, name, word, agree)) ?? saveAsNow();
    if (answer !== "Try Again") return false;
  }
  refresh();
  return markSaved(agree);
}
/** The document goes on in a file that the browser's dialog asks for: whether it does, or undefined if the browser has
    no such dialog after all. */
async function goOn(bytes, proposed, isWord, agree, handle) {
  const chosen = await putWhere(bytes, proposed, isWord ? WORD : 0, true, handle);
  if (!chosen) return chosen === null ? false : undefined;
  if (chosen === onDisk) return saveNow();
  if (chosen.type !== undefined) return saveAsNow(false, chosen);
  [name, named, word, onDisk] = [chosen.handle.name, true, isWord, chosen];
  refresh();
  return markSaved(agree);
}
/** Asks with the browser's dialog where a file goes, of a type of `saveDialog`, and puts it there: the file (disk.js),
    null if it did not come to that, or undefined if the browser refuses the dialog. All other questions come before, as
    that dialog empties a file that is there. `goesOn` is whether the document goes on in it: then the answer can be
    its present file too, `onDisk`, in which nothing was written. A file whose name means another type has nothing in
    it yet either: it comes with its `name` and `type`, for `saveAsNow` to go on with, and then it is the `ready` one. */
async function putWhere(content, proposed, type, goesOn, ready) {
  const bytes = typeof content === "string" ? new TextEncoder().encode(content) : content;
  if (!goesOn && proposed === onDisk?.handle.name) {
    const [, stem, extension] = /^(.*?)(\.\w+)?$/s.exec(proposed);
    proposed = say(`${stem} copy`) + (extension ?? "");
  }
  const before = onDisk && (await fileOf(onDisk.handle).then(contents).catch(() => null));
  for (;;) {
    // The browser shows it only if something was clicked or typed in the last seconds.
    if (!ready && navigator.userActivation?.isActive === false
      && (await alertBox(`Do you want to save the changes to “${name}”?`, ["Save", "Cancel"])) !== "Save") return null;
    const { classic } = preferences();
    const handle = ready ?? (await pickPlace(proposed, typeFor(type, classic), onDisk?.handle));
    if (!handle) return handle;
    ready = null;
    const [file, means] = [{ handle }, meant(handle.name, type, classic)];
    if (onDisk && (await handle.isSameEntry(onDisk.handle))) {
      if (before && !(await writeFile(file, before, true))) {
        if (goesOn && (means === WORD) === word) return onDisk;
        await alertBox("That document is currently in use. Save with a different name.", ["OK"]);
        continue;
      }
      // It is empty now, and nobody can put back what was in it.
      unsaved = true;
      tellChanges();
      recovery.touched();
    }
    if (means !== type) return { handle, name: handle.name, type: means };
    let answer;
    do {
      const wrong = await writeFile(file, bytes, true);
      if (!wrong) return file;
      answer = await notSaved(handle.name, wrong);
    } while (answer === "Try Again");
    if (answer !== "Save As…") return null;
  }
}

/** The bytes of the .docx that is to be the document's file. Where something would be lost that the user does not know
    of it asks first, unless they are `sure`: `copy` is whether the document is to stay as it is, and its file too, and
    without either it was Cancel. `replaces` is whether it comes in the place of the file that the document was opened
    from. `agree` is for when it is written, which the browser may still ask about: then the same is not asked again. */
async function forWord(name, replaces, sure) {
  givePngs(session, true);
  const { copy: bytes } = session.copy("docx");
  const lost = session.docxLost(replaces);
  if (!lost) return { bytes };
  const agree = () => session.call("docx_agreed", replaces ? 1 : 0);
  if (sure) return { bytes, agree };
  const [question, more] = replaces
    ? [`WriteThen cannot save everything that is in “${name}”.`, `This would be lost or changed: ${lost}. Save a copy to keep the file as it is.`]
    : [`“${name}” cannot hold everything that is in this document.`, `This would be lost or changed: ${lost}. Save a copy to go on in the document as it is.`];
  const yes = replaces && (host || onDisk) ? "Replace" : "Save Anyway";
  const answer = await alertBox(question, ["Save a Copy", yes, "Cancel"], more);
  if (answer !== yes) return { copy: answer === "Save a Copy" && bytes };
  if (!host) return { bytes, agree };
  agree();
  return { bytes };
}

/** Puts a copy where Save As… was told to: whether that worked, or undefined as `goOn`, or a file as `putWhere`. */
async function putCopy(chosen, copy, type) {
  if (writes()) {
    const put = await putWhere(copy, chosen.name, chosen.type, false, chosen.handle);
    return put?.type === undefined ? put && true : put;
  }
  const wrong = host?.write(chosen, copy, false);
  if (wrong) return failed(wrong);
  if (!host) download(copy, chosen.name, type);
  return true;
}
/** In a format that a document cannot go on in it saves a copy: the document keeps its name and its changes
    (spec/export.md). In Modern an RTF copy that has all of a document without a file will do for its file, and a
    document goes on in a .docx. `another` is to be made of its own .docx, for it to go on in, also in Classic. `given`
    is what was chosen already. */
async function saveAsNow(another = false, given = null) {
  const { classic } = preferences();
  const inWord = another || !classic;
  const proposed = another ? say(`${name.replace(/\.docx$/i, "")} copy`) : name;
  // The browser's dialog asks for the name, and does not tell which of two types with the same extension was chosen.
  const asks = writes();
  const chosen = given ?? (asks && another ? { name: withExtension(proposed, WORD), type: WORD }
    : await saveDialog(proposed, classic, word && inWord ? WORD : 0, !word ? 0 : inWord ? WORD : null, !asks));
  if (!chosen) return false;
  const isWord = chosen.type === WORD;
  if (chosen.type === 0 || (isWord && inWord)) {
    // What was asked about just now is not asked about again.
    if (another && host) session.call("docx_agreed", 0);
    const made = await make(isWord, chosen.name, !!chosen.own, another && !host);
    if (made.copy && chosen.own) return saveAsNow(true);
    if (made.copy) {
      const put = await putCopy(chosen, made.copy, DOCX);
      if (put === undefined) return saveAsNow(another);
      if (put?.handle) return saveAsNow(false, put);
    }
    if (!made.bytes) return false;
    if (asks) return (await goOn(made.bytes, chosen.name, isWord, made.agree, chosen.handle)) ?? saveAsNow(another);
    const wrong = host?.write(chosen, made.bytes, true);
    if (wrong) return failed(wrong);
    [name, named, word, onDisk] = [chosen.name, true, isWord, null];
    if (!host) download(made.bytes, name, isWord ? DOCX : "application/octet-stream");
    refresh();
    return markSaved(made.agree);
  }
  const text = (kind) => ({ copy: session.text("export", kind) });
  if (chosen.type === 5 || isWord) givePngs(session, true);
  const [type, made] = [
    ["text/plain;charset=utf-8", () => text(0)],
    ["text/plain;charset=utf-8", () => text(1)],
    ["application/octet-stream", () => session.copy("macwrite")],
    ["application/octet-stream", () => session.copy("older")],
    ["application/rtf", () => text(2)],
    [DOCX, () => session.copy("docx")],
  ][chosen.type - 1];
  const { copy, said } = made();
  if (copy === null) return failed({ message: said });
  if (!host) session.call("saving", 1);
  const put = await putCopy(chosen, copy, type);
  if (put === undefined) return saveAsNow();
  if (put?.handle) return saveAsNow(false, put);
  if (!put) return false;
  if (said) await alertBox(said, ["OK"]);
  if (said || named || classic || chosen.type !== 5) return false;
  // Nothing to save, and still no empty window for the next file.
  fresh = false;
  return markSaved();
}

/** Asks for the settings until the core takes them or it is cancelled. */
async function pageSetup() {
  const now = session.pageSetup();
  const chosen = await pageSetupDialog(now, format.ruler.number, preferences().centimetres);
  if (!chosen) return;
  if (chosen.wrap !== now.wrap) {
    const sure = await alertBox("Are you sure you want to change the page wrap factor?", ["OK", "Cancel"]);
    if (sure !== "OK") return;
  }
  const taken = session.setPageSetup(chosen);
  refresh();
  if (!taken) alertBox("The page cannot be set up that way.", ["OK"]);
}

const showFind = buildFind($("find"), (...args) => {
  session.find(...args);
  refresh();
  if (!view.alert) reader.tellSelected();
}, focusText, MAC);

const spelling = buildSpelling($("spelling"), Session, () => (over ? null : session), act, focusText, MAC);
spelling.ready(session);

/** A file as a document to merge; an alert, and null, if it is none. */
async function readToMerge(file) {
  const bytes = await contents(file);
  const known = Session.open(bytes);
  known?.close();
  if (known || (await Session.richText(bytes, () => null, () => {}))) return { bytes };
  const text = await textIn(file, bytes, 2);
  if (text === null) return null;
  // Each line of a list is a record: only WriteNow asks.
  const breaks = preferences().classic ? await askLineBreaks(file.name, text) : false;
  return breaks === null ? null : { text, breaks };
}
const merging = buildMerging($("merge"), { Session, session: () => session, act, read: readToMerge, focusText });

const print = () => printDocument(session).then(focusTextAgain);
window.addEventListener("beforeprint", () => {
  // A browser puts the title on the paper and in the name of a PDF file, where it is only the name.
  document.title = `${name} – WriteThen`;
  if (!host && !over) showPages(session);
});
window.addEventListener("afterprint", tellChanges);
/** The language that the guide was opened in from here; none yet. */
let guideIn = null;
/** The guide has a tab of its own, always the same one, and stays open there at the page it is at, unless WriteThen
    speaks another language by now. */
function openGuide() {
  const tab = window.open("", "writethen-guide");
  if (!tab) return;
  let there = false;
  try {
    there = tab.location.pathname.includes("/guide/");
  } catch {
    // A link of the guide has led to another site.
  }
  const { lang } = document.documentElement;
  if (!there || (guideIn ?? lang) !== lang) {
    tab.location = new URL(`guide/${lang === "en" ? "" : `${lang}/`}index.html`, location.href).href;
  }
  guideIn = lang;
  tab.focus();
}

/** Has a screen reader say something. */
const tell = (textContent) => ($("said").textContent = say(textContent));
/** Another language, at once and for the next time: what is there says its texts again. */
function inLanguage() {
  if (over || !speak()) return;
  const before = untitled;
  untitled = say(host?.untitled ?? "Untitled");
  if (!named && name === before) name = untitled;
  ending = lastWords();
}
/** Look & Feel: Classic or Modern, at once and for the next time. */
function lookLike(classic) {
  if (over) return;
  keepPreferences({ ...preferences(), classic });
  act(applyPreferences);
  tell(classic ? "Classic" : "Modern");
}
/** Shows them beside each other. Who closes the window instead has not chosen. */
async function chooseLook() {
  const classic = await lookDialog(preferences().classic);
  if (closing) return;
  lookIsChosen();
  if (classic !== preferences().classic) lookLike(classic);
}
/** Once for everyone, after the document is there and all that was asked about it, and in one window. */
async function firstLook() {
  if (isLookChosen()) return;
  await noDialog();
  if (host) return (await host.asksLook()) && chooseLook();
  if (!navigator.locks) return chooseLook();
  try {
    return await navigator.locks.request("writethen-look", { ifAvailable: true }, (lock) => lock && !isLookChosen() && chooseLook());
  } catch (error) {
    // As with the other tabs, above.
    if (!(error instanceof DOMException)) throw error;
    return chooseLook();
  }
}

/** Does what opens or closes a panel. The text keeps the keyboard, so a screen reader is told that one came. */
async function openly(id, toggle) {
  const panel = $(id);
  const was = panel.hidden;
  await toggle();
  if (was && !panel.hidden) tell(panel.ariaLabel);
}

const commands = {
  pageSetup,
  "alt+shift+u": pageSetup,
  print,
  "alt+p": print,
  preview: () => preview(session).then((next) => {
    if (next === "Print") return print();
    if (typeof next === "number") act((s) => s.call("show_page", next));
    focusText();
  }),
  "alt+shift+p": () => commands.preview(),
  merge: () => merging.merge((merged) => {
    if (!host) return use(merged, untitled, null);
    host.letters(merged.save());
    merged.close();
  }, printDocument),
  mergeHelper: () => openly("merge", merging.helper),
  "alt+m": () => commands.mergeHelper(),
  find: () => showFind(session.json("find_json")),
  "alt+f": () => commands.find(),
  replace: () => menus.isDimmed("alt+f") || showFind(session.json("find_json"), true),
  // With nothing looked for yet it opens the panel, as WriteNow does.
  findAgain: () => (session.json("find_json").find ? act((s) => s.find(undefined, undefined, -1, 1)) : commands.find()),
  "alt+g": () => commands.findAgain(),
  spelling: () => openly("spelling", async () =>
    (await spelling.open()) === false && alertBox("The word list could not be loaded.", ["OK"])),
  "alt+e": () => commands.spelling(),
  changeCase: () => caseDialog().then((c) => c !== null && act((s) => s.call("change_case", c))),
  "alt+shift+w": () => commands.changeCase(),
  zoom: (size) => {
    if (over) return;
    zoomTo(size);
    tell(size === "fit" ? "Fit Width" : `${size}%`);
    focusText();
  },
  zoomIn: () => zoomBy(true),
  zoomOut: () => zoomBy(false),
  // The pages can begin with 0, which for go_to_page is the question before it.
  goToPage: () => pageDialog(session.call("go_to_page", 0))
    .then((n) => n !== null && act((s) => (n ? s.call("go_to_page", n) : s.call("show_page", 0)))),
  "alt+shift+g": () => commands.goToPage(),
  new: () => (host ? host.show() : use(newDocument(Session), untitled, null)),
  saveAsDefault: () => saveAsDefault(session, name, preferences().classic),
  open: openFile,
  save,
  saveAs,
  "alt+o": openFile,
  "alt+s": save,
  undo,
  "alt+z": undo,
  redo: () => act((s) => s.call("redo")),
  cut: () => clip("cut", "alt+x"),
  copy: () => clip("copy", "alt+c"),
  paste: async () => {
    const [all, text, image, rtf, files] = await onClipboard(!away);
    if (files?.length) for (const file of files) await insertFile(file);
    else if (image) pasteImage(image);
    else if (rtf) pasteRtf(rtf, text);
    else if (all === undefined) alertBox(`The browser does not let WriteThen see the clipboard here. ${MAC ? "⌘V" : "Ctrl+V"} pastes what is on it.`, ["OK"]);
    else paste(all, text);
  },
  guess: (word) => act((s) => s.say("put_guess", word)),
  clipboard: () => openly("clipboard", () => {
    session.call("end_typing");
    // The browser may ask first whether the page may see what is copied, and the panel is there already.
    clipboard.toggle();
  }),
  key: (k) => command((s) => s.say("key", k)),
  call: (f, ...args) => command((s) => s.call(f, ...args)),
  font: (f) => command((s) => s.say("font", f)),
  findFonts: async () => {
    const some = await findOthers();
    if (!some) alertBox("The browser does not let WriteThen see this computer’s fonts. Its settings for this page say whether it may.", ["OK"]);
    return some;
  },
  table: () => {
    const item = session.call("table_item");
    if (item === 1) {
      tableDialog().then((t) => t && act((s) => s.call("insert_table", t.format, t.columns, t.rows)));
    } else if (item === 2) {
      tableDialog(true).then((t) => t && act((s) => s.call("text_to_table", t.format)));
    }
  },
  "alt+shift+t": () => commands.table(),
  /** One of TOOLS, for the cells that are chosen in a table. */
  tool: async (n) => {
    if (n < 8) return act((s) => s.call("table_tool", n));
    if (n === 8) {
      const c = await colourDialog(session.json("palette_json", true), "Fill");
      if (c) act((s) => s.call("table_fill", ...c));
      return;
    }
    const now = preferences().classic ? null : Array.from({ length: 6 }, (_, line) => session.call("table_border", line));
    const styles = await bordersDialog(session.call("chosen_cells") > 1, now);
    if (styles) act((s) => s.borders(styles));
  },
  preferences: () => preferencesDialog(preferences()).then((chosen) => {
    if (!chosen) return;
    const { language, ...others } = chosen;
    keepPreferences(others);
    keepLanguage(language);
    inLanguage();
    act(applyPreferences);
    spelling.follow();
  }),
  look: lookLike,
  about: aboutDialog,
  guide: () => (host ? host.guide() : openGuide()),
  count: () => countDialog(session.json("count_json")),
  importStyles: () => pickFile($("styles-file"), "Import Styles", importStyles),
  insertFile: () => pickFile($("insert-file"), "Insert Document/Graphic", insertFile),
  line: () => {
    const now = session.call("insert_line", -1, 0);
    lineDialog(Session.line, { line: now & 255, fill: now >> 8 }).then((l) => l && act((s) => s.call("insert_line", l.line, l.fill)));
  },
  paragraphSpace: () => paragraphSpaceDialog(session.json("paragraph_space_json"))
    .then((space) => space && act((s) => s.call("set_paragraph_space", ...space))),
  size: () => sizeDialog().then((n) => n && command((s) => s.call("size", n))),
  "alt+shift+o": () => commands.size(),
  colour: () => colourDialog(session.json("palette_json", false)).then((c) => c && act((s) => s.call("color", ...c))),
  date: () => (preferences().classic
    ? dateDialog().then((d) => d && act((s) => {
      s.call("insert", 4);
      s.call("date_time", d.time ? 2 : 1);
      s.call("date_time", d.marker ? 4 : 3);
      s.call("date_time", 5);
    }))
    : dateFormDialog(dateForms(session)).then((form) => form && act((s) => insertDate(s, form)))),
};
// In a window of its own the page has the keys that a browser keeps for itself.
if (host) Object.assign(commands, {
  "alt+x": commands.cut, "alt+c": commands.copy, "alt+v": commands.paste, "alt+n": commands.new,
  close, "alt+w": close, quit: host.quit, "alt+q": host.quit,
  raise: host.raise, sendBehind: host.sendBehind,
  cleanUp: () => windowsDialog(Session.arrangement).then((arrangement) => arrangement !== null && host.cleanUp(arrangement)),
});
/** The keys that only one of the looks has: WriteNow's in Classic, and those of today's programs in Modern (keys.js). */
const inClassic = {
  "alt+shift+period": commands.zoomIn, "alt+shift+comma": commands.zoomOut, "alt+=": commands.sendBehind,
};
const inModern = {
  "alt+plus": commands.zoomIn, "alt+minus": commands.zoomOut, "alt+0": () => commands.zoom(100),
  "alt+y": commands.redo, "alt+shift+z": commands.redo, "alt+h": commands.replace, "alt+shift+s": commands.saveAs,
};
for (const [key, then] of Object.entries(MOVED)) inModern[key] = () => command((s) => s.say("key", then));
// The guide's key works everywhere, also in a panel or a dialog. No style can have F1.
window.addEventListener("keydown", (e) => {
  if (!(MAC ? e.metaKey && e.key === "?" : e.key === "F1" && !e.ctrlKey && !e.altKey)) return;
  e.preventDefault();
  e.stopPropagation();
  commands.guide();
}, true);
const menus = buildMenus($("menus"), () => session, commands, pages, focusText, MAC);
const showRuler = buildRuler($("ruler"), act);
const showStyles = buildStyles($("styles"), () => session, (f) => {
  f(session);
  refresh();
}, focusText, MAC);
const showStyleBar = buildStyleBar($("style-bar"), () => session, act);

// With the mouse: a press on what is no control, such as the desk, a scroll bar, the ruler's scale or a dimmed button,
// leaves the keyboard to the text or gives it back. Find and the panel of the styles have keys of their own.
let popUp = null; // the one that was opened so last
window.addEventListener("pointerdown", (e) => {
  if (over || e.button === 1 || $("dialog").open || !$("preview").hidden) return;
  const own = "#find, #styles";
  const control = e.target.closest("a, button:enabled, input, select, textarea, label");
  popUp = control?.matches("#ruler select, #style-bar select, #spelling select, #merge select") ? control : null;
  // The clipboard's corner makes it larger, and is the panel itself.
  if (control || e.target.closest(own) || e.target === $("clipboard")) return;
  leaveKeyboard(e);
  if (document.activeElement === keys || document.activeElement.closest(own)) return;
  if (e.pointerType === "touch") tapped = e.target;
  else focusText();
});
// A finger that scrolls does not want the keyboard, which then comes on the screen: it is known when it goes up.
let tapped = null;
window.addEventListener("click", (e) => {
  if (e.target === tapped) focusText();
  tapped = null;
});

// Without a mouse: F10 goes to the menus, as it does in other programs, and F6 to the next part of the window
// that is there. With Alt too where a style has the key.
const PARTS = ["keys", "ruler", "way-back", "palette", "style-bar", "find", "spelling", "merge", "styles", "clipboard", "pop-ups"].map($);
const entrance = (part) => (part === keys ? keys
  : [...part.querySelectorAll("button, input, select, [tabindex='0']")].find((e) => !e.disabled && e.offsetParent));
document.addEventListener("keydown", (e) => {
  if (over || e.isComposing || e.keyCode === 229 || e.defaultPrevented || $("dialog").open || !$("preview").hidden || !$("context").hidden) return;
  if (e.target !== popUp) popUp = null;
  else if (!(CSS.supports("selector(:open)") && popUp.matches(":open"))) {
    // It has shut without another choice: the key is for the text.
    focusText();
    if (!keys.dispatchEvent(new KeyboardEvent(e.type, e))) e.preventDefault();
    return e.stopPropagation();
  }
  const part = PARTS.findIndex((p) => p.contains(document.activeElement));
  // The panels that leave the keyboard to the text close from there too.
  const beside = ["clipboard", "merge", "spelling"].map($).find((p) => !p.hidden && [keys, p].includes(PARTS[part]));
  if (e.key === "Escape" && part >= 1 && part <= 4) focusText();
  else if (e.key === "Escape" && beside) beside.querySelector(".close").click();
  else if (e.key === "Escape" && part === 0 && !wayBack.hidden && !wayBack.firstChild.disabled && !dragging) goBack();
  else if ((e.key === "ContextMenu" || (e.key === "F10" && e.shiftKey)) && !e.ctrlKey && !e.altKey && part === 0) {
    if (hasContext()) contextByKey();
  }
  else if (!/^F(6|10)$/.test(e.key) || (!e.altKey && styleKey(e))) return;
  else if (e.key === "F10" && !e.shiftKey) menus.enter();
  else if (e.key === "F6") {
    const there = PARTS.map(entrance);
    const by = e.shiftKey ? -1 : 1;
    let next = Math.max(part, 0);
    do next = (next + by + PARTS.length) % PARTS.length; while (!there[next]);
    if (next === 0) focusText();
    else there[next].focus();
  } else return;
  e.preventDefault();
  e.stopPropagation();
}, true);

// On Windows Alt goes to the menus as well, and back, and with a letter to the menu that begins with it. Else Alt goes to
// the window's own menu, which only moves and closes it.
if (host && !host.mute && !MAC) {
  let alone = false; // whether Alt is held and nothing else was pressed since
  const free = () => !over && !$("dialog").open && $("preview").hidden && $("context").hidden;
  window.addEventListener("keydown", (e) => {
    alone = e.key === "Alt" && !e.ctrlKey && !e.shiftKey && !e.metaKey;
    if (alone) return e.preventDefault();
    if (!e.altKey || e.ctrlKey || e.metaKey || e.shiftKey || !/^\p{L}$/u.test(e.key) || !free()) return;
    if (!menus.enter(keyOf(e))) return;
    e.preventDefault();
    e.stopPropagation();
  }, true);
  window.addEventListener("keyup", (e) => {
    if (e.key !== "Alt" || !alone) return;
    alone = false;
    e.preventDefault();
    if (!free()) return;
    if ($("menus").contains(document.activeElement)) focusText();
    else menus.enter();
  }, true);
  for (const other of ["pointerdown", "wheel", "blur"]) window.addEventListener(other, () => (alone = false), true);
}

// The commands for the whole document and its window have their keys in the ruler and the panels too, and nowhere the
// browser's own, which would save or print the page itself. Under a dialog, a menu and the preview they do nothing.
// Undo and Redo are those of a field with text in it as long as that has the keyboard.
const EVERYWHERE = [..."sopfgz", ...(MAC ? "" : "y"), ...(host ? "nwq" : "")];
const isTyped = "input:not([type=checkbox], [type=radio], [type=range]), textarea";
window.addEventListener("keydown", (e) => {
  const key = keyOf(e);
  if (e.defaultPrevented || e.target === keys || e.altKey || !(MAC ? e.metaKey : e.ctrlKey)) return;
  if (!EVERYWHERE.includes(key) || (e.shiftKey && !"sz".includes(key))) return;
  if ("zy".includes(key) && e.target.matches?.(isTyped)) return;
  e.preventDefault();
  if ($("dialog").open || !$("preview").hidden || !$("context").hidden || document.querySelector(".menu.open")) return;
  // What was typed for the line spacing is saved too.
  if (e.target.closest?.("#ruler")) focusText();
  keys.dispatchEvent(new KeyboardEvent(e.type, e));
});

buildWindow($("window"), $("title"), $("zoom-box"), $("size-box"), $("menus"));
buildPanels(["find", "spelling", "merge"].map($), ["styles", "clipboard"].map($), $("menus"));

// The table palette.
[
  "M4 5v14h7V5zM4 10h7M4 14h7M17 9v6M14 12h6", "M5 4h14v7H5zM10 4v7M14 4v7M12 14v6M9 17h6",
  "M4 5v14h7V5zM4 10h7M4 14h7M14 12h6", "M5 4h14v7H5zM10 4v7M14 4v7M9 17h6",
  "M5 5h14v14H5zM2 12h20", "M5 5h14v14H5zM12 2v20", "M3 7h18v10H3zM8 12h8M10 9.5 7.5 12l2.5 2.5M14 9.5l2.5 2.5-2.5 2.5",
  "M5 5h14v14H5zM5 19 19 5M5 12l7-7M12 19l7-7", "M4 4h16v16H4zM12 4v16M4 12h16",
].forEach((path, k) => {
  const button = element("button", { title: TOOLS[k] });
  button.dataset.tool = k + 1;
  button.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${path}"/></svg>`;
  button.addEventListener("click", () => commands.tool(k + 1));
  palette.append(button);
});

let closing = false;
/** The window closes, after the question about what was changed; `quits` if that may have been answered. */
async function close(quits) {
  if (over) return host.stopped();
  closing = true;
  dismiss();
  if (!(quits === true && givenUp) && !(await leave())) return (closing = false);
  recovery.forget();
  host.close();
}
onUser(() => (givenUp = false));
/** Before any window closes for Quit: whether this one may. The document stays as it is, for another may say no. */
async function mayClose() {
  if (over || !changed()) return true;
  closing = true;
  dismiss();
  givenUp = await leave();
  closing = false;
  return givenUp;
}
/** Another window has kept something, or another tab: this one goes on with that, and does not put its own back there. */
function takeKept() {
  if (over) return;
  readPreferences();
  inLanguage();
  spelling.learned(session);
  applyPreferences(session);
  refresh();
  focusTextAgain();
}
if (host) {
  host.onclose(close);
  host.onquit(mayClose);
  host.onkept(takeKept);
  window.addEventListener("unhandledrejection", ({ reason }) => over || alertBox(reason.message, ["OK"]));
} else {
  window.addEventListener("unhandledrejection", (e) => {
    if (!(e.reason instanceof Unreadable)) return;
    e.preventDefault();
    alertBox(e.reason.message, ["OK"]);
  });
  window.addEventListener("storage", ({ key }) => /^writethen\.(preferences|language|learned|spelling-language)$/.test(key) && takeKept());
  // Safari on an iPhone makes the whole page larger when a field with letters as small as ours gets the keyboard, and
  // may leave it so. This is for that only: the user makes it larger all the same.
  if (navigator.platform === "iPhone") document.querySelector("meta[name=viewport]").content += ", maximum-scale=1";
  // Without it the page works as well, only not without a network.
  navigator.serviceWorker?.register("worker.js").catch(() => {});
  window.addEventListener("beforeunload", (e) => !over && (changed() || (saving && writes())) && e.preventDefault());
}
recovery = buildRecovery({
  changed, copy: () => session.unsavedCopy(), about: () => ({ name, named, word, own: onDisk }), show: bringBack,
  untouched: () => !launched && untouched(),
});
resized.observe(desk);
refresh();
focusText();
window.writethen = { get session() { return session; }, get view() { return view; }, get landing() { return landing; }, act, clipboard, pages };
const asked = await host?.opened();
if (asked?.back) await recovery.bring(asked.back);
// A window that was opened for a file is of no use without it, unless somebody wrote in it meanwhile.
else if (asked && !(await open(asked)) && untouched()) host.close();
if (!host) await (looking = recovery.look());
firstLook();
// For the guesses in the menu of a right click, which does not wait for them.
if (!preferences().classic) (window.requestIdleCallback ?? setTimeout)(() => spelling.fetchWords(true));
