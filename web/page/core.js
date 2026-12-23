// The core as WebAssembly: strings in and out, and text measured with the browser's fonts.

const encoder = new TextEncoder();
const decoder = new TextDecoder();
const BOLD = 1, ITALIC = 2, OUTLINE = 8, SHADOW = 16, CONDENSE = 32, EXTEND = 64;

// The fonts of WriteNow's time, and what stands in for them where they are missing.
const FONTS = {
  Chicago: 'Chicago, "Chicago FLF", system-ui, sans-serif',
  Courier: 'Courier, "Courier New", "Liberation Mono", monospace',
  Geneva: 'Geneva, Verdana, "DejaVu Sans", sans-serif',
  Helvetica: 'Helvetica, Arial, "Liberation Sans", sans-serif',
  Monaco: 'Monaco, Menlo, Consolas, "DejaVu Sans Mono", monospace',
  "New York": '"New York", Georgia, "DejaVu Serif", serif',
  Palatino: 'Palatino, "Palatino Linotype", "Book Antiqua", "TeX Gyre Pagella", serif',
  Symbol: 'Symbol, "Standard Symbols PS", serif',
  Times: 'Times, "Times New Roman", "Liberation Serif", serif',
};

export function cssFont(font, size, style) {
  const family = FONTS[font] ?? `"${font.replaceAll('"', "")}", sans-serif`;
  return `${style & ITALIC ? "italic " : ""}${style & BOLD ? "bold " : ""}${size}px ${family}`;
}

/** Room each character gets beside the font's own width: QuickDraw's styles widen by a point. */
export function extraWidth(style) {
  return (style & OUTLINE ? 1 : 0) + (style & SHADOW ? 1 : 0) + (style & EXTEND ? 1 : 0) - (style & CONDENSE ? 1 : 0);
}

export async function loadCore(url) {
  const ruler = document.createElement("canvas").getContext("2d");
  const widths = new Map();
  let wasm;
  const text = (at, length) => decoder.decode(new Uint8Array(wasm.memory.buffer, at, length));
  const cached = (key, make) => {
    let value = widths.get(key);
    if (value === undefined) widths.set(key, (value = make()));
    return value;
  };
  const page = {
    measure(at, length, size, style, c) {
      const font = text(at, length);
      return cached(`${font}/${size}/${style}/${c}`, () => {
        ruler.font = cssFont(font, size, style);
        return ruler.measureText(String.fromCodePoint(c)).width + extraWidth(style);
      });
    },
    reach(at, length, size, style, below) {
      const font = text(at, length);
      return cached(`${font}/${size}/${style}/${below ? "below" : "above"}`, () => {
        ruler.font = cssFont(font, size, style);
        const m = ruler.measureText("x");
        return Math.round(below ? m.fontBoundingBoxDescent : m.fontBoundingBoxAscent);
      });
    },
  };
  const { instance } = await WebAssembly.instantiateStreaming(fetch(url), { page });
  wasm = instance.exports;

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

  class Session {
    constructor(at) {
      this.at = at;
    }
    static create() {
      return new Session(wasm.web_new());
    }
    /** null if the bytes are not a WriteNow 4 document. */
    static open(bytes) {
      const at = withBytes(bytes, (p, n) => wasm.web_open(p, n));
      return at ? new Session(at) : null;
    }
    close() {
      wasm.wt_session_free(this.at);
    }
    /** Calls one of the core's functions that take numbers. */
    call(name, ...args) {
      return wasm[`wt_${name}`](this.at, ...args);
    }
    /** Calls one that takes a string. */
    say(name, s) {
      return withString(s, (p) => wasm[`wt_${name}`](this.at, p));
    }
    text(name, ...args) {
      return take(wasm[`wt_${name}`](this.at, ...args));
    }
    json(name, ...args) {
      return JSON.parse(this.text(name, ...args));
    }
    borders(styles) {
      const at = wasm.web_alloc(24);
      new Int32Array(wasm.memory.buffer, at, 6).set(styles);
      wasm.wt_table_borders(this.at, at);
      wasm.web_free(at, 24);
    }
    save() {
      const size = wasm.web_alloc(4);
      const at = wasm.wt_save(this.at, size);
      const length = new DataView(wasm.memory.buffer).getUint32(size, true);
      const bytes = new Uint8Array(wasm.memory.buffer).slice(at, at + length);
      wasm.wt_bytes_free(at, length);
      wasm.web_free(size, 4);
      return bytes;
    }
  }
  return Session;
}
