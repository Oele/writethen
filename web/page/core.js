// The core as WebAssembly: strings in and out, and text measured with the browser's fonts.

import { region } from "./region.js";

const encoder = new TextEncoder();
const decoder = new TextDecoder();
const BOLD = 1, ITALIC = 2, OUTLINE = 8, SHADOW = 16, CONDENSE = 32, EXTEND = 64;

export const FIREFOX = /\bFirefox\//.test(navigator.userAgent);
/** Safari and the others on an iPhone or an iPad, which calls itself a Mac. */
export const IOS = /^Apple/.test(navigator.vendor) && navigator.maxTouchPoints > 0;

// WtPageSetup's fields: seven doubles, then nine 32-bit numbers.
const SETUP = ["paperWidth", "paperHeight", "header", "footer", "bindingLeft", "bindingRight", "wrap", "scale",
  "columns", "firstPage", "firstNote", "autoNotes", "fixedBands", "alternate", "fractional", "ruler"];

// The fonts of WriteNow's time, and what stands in for them where they are missing.
const FONTS = {
  Chicago: 'Chicago, "Chicago FLF", system-ui, sans-serif',
  Courier: 'Courier, "Courier New", "Liberation Mono", monospace',
  Geneva: 'Geneva, Verdana, "DejaVu Sans", sans-serif',
  Helvetica: 'Helvetica, Arial, "Liberation Sans", sans-serif',
  Monaco: 'Monaco, Menlo, Consolas, "DejaVu Sans Mono", monospace',
  "New York": '"New York", Georgia, "DejaVu Serif", serif',
  Palatino: 'Palatino, "Palatino Linotype", "Book Antiqua", "TeX Gyre Pagella", P052, serif',
  // Only Apple's Symbol has its signs under the characters they are; elsewhere ® would be an arrow.
  Symbol: `${/Mac|iPhone|iPad/.test(navigator.platform) ? "Symbol, " : ""}"STIX Two Text", "Times New Roman", "Liberation Serif", serif`,
  "Zapf Dingbats": '"Segoe UI Symbol", "Noto Sans Symbols 2", "DejaVu Sans", serif',
  Times: 'Times, "Times New Roman", "Liberation Serif", serif',
};
// For these names a Linux computer may give fonts whose lines are a third higher in Firefox than their size, and only
// there: the ones that Chrome takes come first.
if (FIREFOX && /Linux/.test(navigator.platform)) {
  for (const name of ["Courier", "Helvetica", "Times"]) FONTS[name] = FONTS[name].replace(/^(\w+), (.*), /, "$2, $1, ");
}

export function cssFont(font, size, style) {
  const family = FONTS[font] ?? `"${font.replaceAll('"', "")}", sans-serif`;
  return `${style & ITALIC ? "italic " : ""}${style & BOLD ? "bold " : ""}${size}px ${family}`;
}

/** The font of a document's text. What stands in for a font may have small or narrow letters for its size, as
    Georgia has for New York: then it is set larger, by a fifth at most, so that ordinary text is as wide as
    in the old font (spec/layout.md). */
export const textFont = (font, size, style) => cssFont(font, size * larger(font), style);
// How wide a character of ordinary text is in these, in parts of the size.
const WIDTHS = { Chicago: 0.55, Geneva: 0.48, Monaco: 0.6, "New York": 0.51, Palatino: 0.43 };
const ORDINARY = "The meeting is on Saturday the 17th, from 9:30 until noon. There are chairs for forty people.";
const larger = (font) => cached(`larger/${font}`, () => {
  if (!WIDTHS[font]) return 1;
  ruler.font = cssFont(font, 100, 0);
  return Math.min(Math.max(WIDTHS[font] * 100 * ORDINARY.length / ruler.measureText(ORDINARY).width, 1), 1.2);
});

/** Room each character gets beside the font's own width: QuickDraw's styles widen by a point. */
export function extraWidth(style) {
  return (style & OUTLINE ? 1 : 0) + (style & SHADOW ? 1 : 0) + (style & EXTEND ? 1 : 0) - (style & CONDENSE ? 1 : 0);
}

const ruler = document.createElement("canvas").getContext("2d");
// As the text is drawn.
[ruler.fontKerning, ruler.textRendering] = ["none", "optimizeSpeed"];
const measured = new Map();
const cached = (key, make) => {
  let value = measured.get(key);
  if (value === undefined) measured.set(key, (value = make()));
  return value;
};
/** How wide what a reader sees as one character is in a format, as the core lays it out. */
export const widthOf = (font, size, style, character) => cached(`${font}/${size}/${style}/${character}`, () => {
  ruler.font = textFont(font, size, style);
  return ruler.measureText(character).width + extraWidth(style);
});
/** How far letters stand below the middle of their line. */
const below = ({ fontBoundingBoxAscent: up, fontBoundingBoxDescent: down }) => (up - down) / 2;
/** Of texts in a font as CSS names it: how far they stand below the middle of a line, and how wide the widest is. */
export function sizesOf(texts, css) {
  ruler.font = css;
  return { below: below(ruler.measureText("x")), wide: texts.reduce((most, text) => Math.max(most, ruler.measureText(text).width), 0) };
}
/** How the name of a font is in its own letters: how far these stand below the middle of a line, and how wide it is, in
    parts of the size. The first time that takes some milliseconds, as the browser has to read the font. Null for a font
    of signs, by how high and how wide its letters are: it has signs in their places, as Webdings has, and nobody could
    read its name in them. */
export const inOwnLetters = (font) => cached(`letters/${font}`, () => {
  ruler.font = cssFont(font, 100, 0);
  const [x, p, H, l, i, m] = [..."xpHlim"].map((letter) => {
    const { actualBoundingBoxAscent: up, actualBoundingBoxDescent: down, actualBoundingBoxLeft: left, actualBoundingBoxRight: right } = ruler.measureText(letter);
    return { up, down, wide: left + right };
  });
  const isRead = x.up > 0 && H.up > x.up - 1 && l.up > x.up - 1 && p.down > x.down - 1 && i.wide <= m.wide
    // One of capitals only has no tail to its p.
    && (p.down > x.down + 5 || i.wide < 0.6 * m.wide);
  return isRead ? { below: below(ruler.measureText("x")) / 100, wide: ruler.measureText(font).width / 100 } : null;
});
/** Whether the browser kerns a font's text or joins its letters though a canvas is told not to, as
    WebKitGTK does: then a text is not as wide as its characters, and they have to be drawn one by one. */
export const joins = (font, style) => cached(`joins/${font}/${style & 3}`, () => {
  const text = "AVAToWaYeLTP. fi fl ffi r, y.";
  ruler.font = cssFont(font, 48, style & 3);
  const apart = [...text].reduce((sum, character) => sum + ruler.measureText(character).width, 0);
  return Math.abs(apart - ruler.measureText(text).width) > 0.5;
});

/** Bytes as text and back, for what the browser keeps or sends as text only. */
export function base64(bytes) {
  let plain = "";
  for (let i = 0; i < bytes.length; i += 8192) plain += String.fromCharCode(...bytes.subarray(i, i + 8192));
  return btoa(plain);
}
export function bytesOf(text) {
  const plain = atob(text);
  const bytes = new Uint8Array(plain.length);
  for (let i = 0; i < plain.length; i++) bytes[i] = plain.charCodeAt(i);
  return bytes;
}

/** `stopped` is called when the core throws: it has stopped in the middle of something, by a fault of its
    own or of the browser's engine. Nothing it says is to be believed after that, so it is asked nothing. */
export async function loadCore(url, stopped) {
  let wasm;
  const text = (at, length) => decoder.decode(new Uint8Array(wasm.memory.buffer, at, length));
  const page = {
    measure: (at, length, size, style, c) => widthOf(text(at, length), size, style, String.fromCodePoint(c)),
    measure_text: (at, length, size, style, textAt, textLength) => widthOf(text(at, length), size, style, text(textAt, textLength)),
    reach(at, length, size, style, below) {
      const font = text(at, length);
      return cached(`${font}/${size}/${style}/${below ? "below" : "above"}`, () => {
        // Firefox rounds these up to whole pixels: the lines would be higher there, and the pages end elsewhere. Of large
        // letters that is nothing, and those of more than 2000 pixels it does not make.
        const large = FIREFOX ? 1000 : size;
        ruler.font = cssFont(font, large, style);
        const m = ruler.measureText("x");
        return Math.round((below ? m.fontBoundingBoxDescent : m.fontBoundingBoxAscent) * size / large);
      });
    },
  };
  const { instance } = await WebAssembly.instantiateStreaming(fetch(url), { page });
  let fault = null;
  const guarded = (f) => (...args) => {
    if (fault) throw fault;
    try {
      return f(...args);
    } catch (error) {
      fault = error;
      stopped();
      throw error;
    }
  };
  wasm = Object.fromEntries(Object.entries(instance.exports).map(([name, value]) =>
    [name, typeof value === "function" ? guarded(value) : value]));

  const withString = (s, f) => {
    const bytes = encoder.encode(s + "\0");
    return withBytes(bytes, f);
  };
  const withBytes = (bytes, f) => {
    const at = wasm.web_alloc(bytes.length);
    new Uint8Array(wasm.memory.buffer).set(bytes, at);
    try {
      return f(at, bytes.length);
    } finally {
      wasm.web_free(at, bytes.length);
    }
  };
  const take = (at) => {
    if (!at) return null;
    const memory = new Uint8Array(wasm.memory.buffer);
    const s = decoder.decode(memory.subarray(at, memory.indexOf(0, at)));
    wasm.wt_string_free(at);
    return s;
  };

  /** Pixels the core gives, as a canvas; `f` gets where to write their width and height. */
  const picture = (f) => {
    const size = wasm.web_alloc(8);
    const at = f(size, size + 4);
    const [width, height] = [0, 4].map((k) => new DataView(wasm.memory.buffer).getUint32(size + k, true));
    wasm.web_free(size, 8);
    if (!at) return null;
    const length = 4 * width * height;
    const pixels = new Uint8ClampedArray(new Uint8Array(wasm.memory.buffer, at, length));
    wasm.wt_bytes_free(at, length);
    const canvas = Object.assign(document.createElement("canvas"), { width, height });
    if (length) canvas.getContext("2d").putImageData(new ImageData(pixels, width, height), 0, 0);
    return canvas;
  };

  /** A merge under way; `finish` or `close` ends it. */
  class Merge {
    constructor(at) {
      this.at = at;
    }
    /** What it needs to go on: see wt_merge_step. */
    step() {
      return JSON.parse(take(wasm.wt_merge_step(this.at)));
    }
    /** The document a step asked for, as `Session.fieldNames` takes it; null if there is none. */
    provide(document) {
      if (document?.text !== undefined) withString(document.text, (p) => wasm.wt_merge_text(this.at, p, document.breaks ? 1 : 0));
      else if (document) withBytes(document.bytes, (p, n) => wasm.wt_merge_document(this.at, p, n));
      else wasm.wt_merge_document(this.at, 0, 0);
    }
    answer(text) {
      withString(text, (p) => wasm.wt_merge_answer(this.at, p));
    }
    /** The letters made so far, as a new document's session. */
    finish() {
      return new Session(wasm.wt_merge_finish(this.at));
    }
    close() {
      wasm.wt_merge_free(this.at);
    }
  }

  /** A text of another program with its formats, on its way into a document: RTF, a file or from the clipboard, or a
      .docx; `close` frees it. */
  class RichText {
    constructor(at) {
      this.at = at;
    }
    /** A new document with it, or with `own` the one whose file this .docx is. */
    open(own) {
      const session = new Session(wasm.web_rich_open(this.at));
      if (own) session.call("own_docx");
      return session;
    }
    /** `Session.broughtBack` with the .docx that the document was in. */
    broughtBack(session) {
      wasm.wt_rich_brought_back(this.at, session.at);
    }
    /** File ▸ Insert Document/Graphic… with it. */
    insert(session) {
      wasm.wt_rich_insert(this.at, session.at);
    }
    /** After either: what to tell the user of what is not there; null for nothing. */
    said() {
      return take(wasm.wt_rich_said(this.at));
    }
    /** What Paste is to put in, of RTF; `text` is the same without formats. */
    give(session, text) {
      withString(text, (p) => wasm.wt_rich_set_clipboard(this.at, session.at, p));
    }
    close() {
      wasm.wt_rich_free(this.at);
    }
  }

  class Session {
    pictures = new Map();
    pngs = new Set(); // the pictures whose PNG file the core has
    constructor(at) {
      this.at = at;
    }
    /** The picture with a piece's `graphic.id` as wt_picture_json has it, its layers of pixels with a `canvas`;
        null for one the core cannot draw. */
    picture(id) {
      let made = this.pictures.get(id);
      if (made === undefined) {
        made = JSON.parse(take(wasm.wt_picture_json(this.at, id)));
        made?.layers.forEach((layer, n) => {
          if (!layer.text) layer.canvas = picture((w, h) => wasm.wt_picture_pixels(this.at, id, n, w, h));
        });
        this.pictures.set(id, made);
      }
      return made;
    }
    /** The numbers of the pictures on its clipboard or, with `whole`, in the document, and the one that is alone
        on the clipboard, if one is, as a piece's `graphic`: `{ ids, alone }`. */
    picturesOf(whole) {
      return JSON.parse(take(wasm.wt_pictures_json(this.at, whole ? 1 : 0)));
    }
    /** Gives a picture as a PNG file, for `text("clipboard_text", 1)` and `text("export", 2)`. */
    setPng(id, bytes) {
      withBytes(bytes, (p, n) => wasm.wt_picture_png(this.at, id, p, n));
      this.pngs.add(id);
    }
    /** How a line of Insert Horizontal Line… looks, `across` points wide. */
    static line(line, fill, across) {
      return picture((w, h) => wasm.wt_line_image(line, fill, across, w, h));
    }
    /** Where an arrangement of Clean Up Windows… puts windows as wide as `widths`, the front one first (wt_arrangement_json). */
    static arrangement(number, widths, { width, height, smallestWidth, smallestHeight, title }) {
      const numbers = Float64Array.of(width, height, smallestWidth, smallestHeight, title, ...widths);
      return withBytes(new Uint8Array(numbers.buffer), (p) =>
        JSON.parse(take(wasm.wt_arrangement_json(number, p + 40, widths.length, p))));
    }
    /** File ▸ Insert Document/Graphic… with a PICT file's bytes: whether it was one. */
    insertPict(bytes) {
      return withBytes(bytes, (p, n) => wasm.wt_insert_pict(this.at, p, n)) === 0;
    }
    /** The same with a WriteNow or MacWrite document's bytes. */
    insertDocument(bytes) {
      return withBytes(bytes, (p, n) => wasm.wt_insert_document(this.at, p, n)) === 0;
    }
    /** The same with a text file; with `breaks` its lines were broken by hand. */
    insertText(text, breaks) {
      withString(text, (p) => wasm.wt_insert_text(this.at, p, breaks ? 1 : 0));
    }
    /** The same with an image's pixels (ImageData), to show at `across` by `down` points. */
    insertImage({ data, width, height }, across, down) {
      return withBytes(data, (p) => wasm.wt_insert_image(this.at, p, width, height, across, down)) === 0;
    }
    /** Custom ▸ Import Styles… from a document's bytes: whether they were one. */
    importStyles(bytes) {
      return !!withBytes(bytes, (p, n) => wasm.wt_import_styles(this.at, p, n));
    }
    /** The language of WriteThen's texts, by its code; `mac` has the words of a Mac where others have their own. */
    static speak(code, mac) {
      withString(code, (p) => wasm.wt_set_language(p, mac ? 1 : 0));
    }
    /** An English text in that language, null where it has no other (words.js). */
    static said(text, context) {
      return withString(text, (t) => withString(context, (c) => take(wasm.wt_say(t, c))));
    }
    /** What was typed in a field for a number, or null if it is none (numbers.js). */
    static typed(text) {
      const n = withString(text, (p) => wasm.wt_typed_number(p));
      return Number.isNaN(n) ? null : n;
    }
    /** Those there are, as {code, name}. */
    static languages() {
      return JSON.parse(take(wasm.wt_languages_json()));
    }
    /** A new, empty document, on the paper that people have here. */
    static create() {
      return new Session(withString(region(), (p) => wasm.web_new(p)));
    }
    /** Whether people here measure in centimetres. */
    static centimetres() {
      return !!withString(region(), (p) => wasm.wt_region_has_centimetres(p));
    }
    /** One for `setWords`, from a text with a word on each line. */
    static words(text) {
      return withString(text, (p) => wasm.wt_words_new(p));
    }
    /** Nobody needs it any more; a session that it was given to keeps it. */
    static freeWords(list) {
      wasm.wt_words_free(list);
    }
    /** How many words a text of the user's has as such a list; 0 if it is something else. */
    static countWords(text) {
      return withString(text, (p) => wasm.wt_words_count(p));
    }
    /** null if the bytes are not a document of WriteNow or MacWrite. */
    static open(bytes) {
      const at = withBytes(bytes, (p, n) => wasm.web_open(p, n));
      return at ? new Session(at) : null;
    }
    /** Whether the bytes are a document of WriteNow 2.2 or older or of MacWrite, which opens as a new
        one. */
    static older(bytes) {
      return withBytes(bytes, (p, n) => wasm.wt_is_older(p, n)) !== 0;
    }
    /** What to say of a file that is none of these: what it is, and what to do. Null if it has nothing but text in it.
        `to`: 0 it was to be opened, 1 to go into the text, 2 something else. */
    static toldOf(name, bytes, to) {
      return JSON.parse(withString(name, (s) => withBytes(bytes, (p, n) => take(wasm.wt_told_of_file(s, p, n, to)))));
    }
    /** The text of a text file, in whichever way its letters were written; null if it has anything else in it. */
    static textOf(bytes) {
      return withBytes(bytes, (p, n) => take(wasm.wt_text_of_file(p, n)));
    }
    /** A new document that starts with what another's `bytes("default_document")` was; null if it was
        not that. */
    static startingWith(bytes) {
      const at = withBytes(bytes, (p, n) => wasm.web_new_from(p, n));
      return at ? new Session(at) : null;
    }
    /** Calls `use` with the bytes as RTF or a .docx: whether they are either. `decode` makes ImageData of the bytes
        of a picture's file, such as PNG or JPEG, or null. */
    static async richText(bytes, decode, use) {
      const at = withBytes(bytes, (p, n) => wasm.wt_rich_new(p, n));
      if (!at) return false;
      for (let k = 0; ; k++) {
        const size = wasm.web_alloc(4);
        const from = wasm.wt_rich_image(at, k, size);
        const length = new DataView(wasm.memory.buffer).getUint32(size, true);
        wasm.web_free(size, 4);
        if (!from) break;
        const image = await decode(new Uint8Array(wasm.memory.buffer).slice(from, from + length));
        if (image) withBytes(image.data, (p) => wasm.wt_rich_set_image(at, k, p, image.width, image.height));
      }
      const text = new RichText(at);
      await use(text);
      text.close();
      return true;
    }
    static openText(text, breaks) {
      return new Session(withString(text, (p) => withString(region(), (r) => wasm.web_open_text(p, breaks ? 1 : 0, r))));
    }
    /** Whether a text file's lines were broken by hand: `byHand`, null where the text does not tell; then `likely`, and
        `samples` of a few lines as the paragraphs of either. */
    static lineBreaks(text) {
      return JSON.parse(withString(text, (p) => take(wasm.wt_line_breaks_json(p))));
    }
    /** The same as a new document after the default one, given its bytes; null if those cannot be read. */
    static openTextLike(like, text, breaks) {
      const at = withBytes(like, (d, n) => withString(text, (p) => wasm.web_open_text_like(d, n, p, breaks ? 1 : 0)));
      return at ? new Session(at) : null;
    }
    close() {
      wasm.wt_session_free(this.at);
    }
    /** File ▸ Merge…: the document as a letter, with the records `from` to `to` (-1: not given);
        null if the last comes before the first. */
    merge(from, to) {
      const at = wasm.web_merge(this.at, from, to);
      return at ? new Merge(at) : null;
    }
    /** The field names of a data document, a document's bytes or a text file's text and
        whether its lines were broken by hand; null if it cannot be read. */
    static fieldNames({ bytes, text, breaks }) {
      return JSON.parse(take(bytes ? withBytes(bytes, (p, n) => wasm.wt_field_names(p, n))
        : withString(text, (p) => wasm.wt_field_names_text(p, breaks ? 1 : 0))));
    }
    /** Calls one of the core's functions that take numbers. */
    call(name, ...args) {
      return wasm[`wt_${name}`](this.at, ...args);
    }
    /** Calls one that takes a string. */
    say(name, s) {
      return withString(s, (p) => wasm[`wt_${name}`](this.at, p));
    }
    /** The words Check Spelling knows: lists from `Session.words`, one for a language. */
    setWords([first, ...others]) {
      wasm.wt_set_words(this.at, first);
      for (const list of others) wasm.wt_add_words(this.at, list);
    }
    text(name, ...args) {
      return take(wasm[`wt_${name}`](this.at, ...args));
    }
    json(name, ...args) {
      return JSON.parse(this.text(name, ...args));
    }
    /** The Find/Replace window: 1 Find, 2 Replace, 3 Replace, then Find, 4 Replace All; without
        texts, with those it has. */
    find(find, replace, options, action) {
      if (find === undefined) return wasm.wt_find(this.at, 0, 0, -1, action);
      withString(find, (f) => withString(replace, (r) => wasm.wt_find(this.at, f, r, options, action)));
    }
    /** File ▸ Page Setup's settings, by the names in SETUP. */
    pageSetup() {
      const at = wasm.web_alloc(96);
      wasm.wt_page_setup(this.at, at);
      const data = new DataView(wasm.memory.buffer, at, 96);
      const setup = Object.fromEntries(SETUP.map((name, k) =>
        [name, k < 7 ? data.getFloat64(8 * k, true) : data.getUint32(28 + 4 * k, true)]));
      wasm.web_free(at, 96);
      return setup;
    }
    /** Whether the core took them. */
    setPageSetup(setup) {
      const at = wasm.web_alloc(96);
      const data = new DataView(wasm.memory.buffer, at, 96);
      SETUP.forEach((name, k) =>
        k < 7 ? data.setFloat64(8 * k, setup[name], true) : data.setUint32(28 + 4 * k, setup[name], true));
      const taken = wasm.wt_set_page_setup(this.at, at) === 0;
      wasm.web_free(at, 96);
      return taken;
    }
    borders(styles) {
      const at = wasm.web_alloc(24);
      new Int32Array(wasm.memory.buffer, at, 6).set(styles);
      wasm.wt_table_borders(this.at, at);
      wasm.web_free(at, 24);
    }
    save() {
      return this.bytes("save");
    }
    /** The same for the copy that is kept of a changed document; null while it is as the last time. */
    unsavedCopy() {
      return this.bytes("copy");
    }
    /** The document, just opened from such a copy, counts as changed; `file` is what the file has that it
        was saved in, if there is one. */
    broughtBack(file) {
      if (file) withBytes(file, (p, n) => wasm.wt_brought_back(this.at, p, n));
      else wasm.wt_brought_back(this.at, 0, 0);
    }
    /** A copy as WriteNow 2.2 ("older") or "macwrite", null if it is too long for that; and what to tell the
        user, if there is anything: why there is none, or what it lacks. */
    copy(format) {
      return { copy: this.bytes(`save_${format}`), said: this.text("copy_said") };
    }
    /** What would be lost with the .docx that `copy` made as the document's own file, in words; null for nothing that
        the user does not know of. With `replaces` it takes the place of the one that the document was opened from. */
    docxLost(replaces) {
      return this.text("docx_lost", replaces ? 1 : 0);
    }
    /** Calls one that gives bytes; null if it has none. */
    bytes(name) {
      const size = wasm.web_alloc(4);
      const at = wasm[`wt_${name}`](this.at, size);
      const length = new DataView(wasm.memory.buffer).getUint32(size, true);
      const bytes = at ? new Uint8Array(wasm.memory.buffer).slice(at, at + length) : null;
      wasm.wt_bytes_free(at, length);
      wasm.web_free(size, 4);
      return bytes;
    }
    /** What Paste would put in, as a document of its own; null if there is nothing. */
    clip() {
      const at = wasm.web_clipboard(this.at);
      return at ? new Session(at) : null;
    }
    /** What Paste is to put in, from another document's `bytes("clipboard")`: whether it was that. */
    setClipboard(bytes) {
      return !!withBytes(bytes, (p, n) => wasm.wt_set_clipboard(this.at, p, n));
    }
  }
  return Session;
}
