// A printed page as SVG: so a printer, or a PDF file, gets letters and lines and not a picture of them.

const SVG = "http://www.w3.org/2000/svg";
/** Pictures as addresses of PNG files, each made once, however many pages show it. */
const files = new WeakMap();
const ruler = document.createElement("canvas").getContext("2d");
let clips = 0;
/** What has been measured. */
const measured = new Map();
function kept(key, measure) {
  if (!measured.has(key)) measured.set(key, measure());
  return measured.get(key);
}
/** Texts of which each character is a letter that stands by itself, after the one before it. */
const ONE_BY_ONE = /^[ -\u{2ff}\u{370}-\u{482}\u{48a}-\u{58f}\u{1e00}-\u{200a}\u{2010}-\u{2027}\u{2030}-\u{205e}\u{2070}-\u{20cf}\u{2100}-\u{3029}\u{3030}-\u{3098}\u{309b}-\u{9fff}\u{ac00}-\u{d7a3}\u{f900}-\u{fb06}\u{ff01}-\u{ff9d}]*$/u;

/** Stands in for a canvas's context where draw.js draws a printed page; `sheet` is what it makes. What SVG might show
    otherwise than a canvas is an error: a property or a method that is not here, and drawing that inverts what is there. */
export class Paper {
  fillStyle = "#000";
  strokeStyle = "#000";
  lineWidth = 1;
  lineJoin = "miter";
  globalAlpha = 1;
  font = "10px sans-serif";
  letterSpacing = "0px";
  fontKerning = "none";
  textRendering = "auto";
  imageSmoothingEnabled = true;
  imageSmoothingQuality = "low";
  /** No letters are joined or moved together here, whatever the font (`joins` in core.js). */
  apart = true;
  sheet = document.createElementNS(SVG, "svg");
  /** One promise for each picture, which ends when that is there. */
  pictures = [];
  #group = this.sheet;
  #dash = [];
  #path = "";
  #kept = [];

  constructor(width, height) {
    this.sheet.setAttribute("viewBox", `0 0 ${width} ${height}`);
    // As wide as there is room for, whether all of its height fits or not.
    this.sheet.setAttribute("preserveAspectRatio", "xMinYMin slice");
    Object.preventExtensions(this);
  }
  set globalCompositeOperation(how) {
    if (how !== "source-over") throw new TypeError(`${how} is for a canvas`);
  }

  #add(name, attributes) {
    const made = document.createElementNS(SVG, name);
    for (const [key, value] of Object.entries(attributes)) made.setAttribute(key, value);
    if (this.globalAlpha !== 1 && name !== "g") made.setAttribute("opacity", this.globalAlpha);
    this.#group.append(made);
    return made;
  }
  save() {
    this.#kept.push([{ ...this }, this.#group, this.#dash]);
  }
  restore() {
    const [state, group, dash] = this.#kept.pop();
    Object.assign(this, state);
    [this.#group, this.#dash] = [group, dash];
  }
  translate(x, y) {
    this.#group = this.#add("g", { transform: `translate(${x} ${y})` });
  }
  scale(x, y) {
    this.#group = this.#add("g", { transform: `scale(${x} ${y})` });
  }

  beginPath() {
    this.#path = "";
  }
  moveTo(x, y) {
    this.#path += `M${x} ${y}`;
  }
  lineTo(x, y) {
    this.#path += `L${x} ${y}`;
  }
  rect(x, y, width, height) {
    this.#path += `M${x} ${y}h${width}v${height}h${-width}z`;
  }
  clip() {
    const id = `clip-${++clips}`;
    this.#add("clipPath", { id }).append(this.#add("path", { d: this.#path }));
    this.#group = this.#add("g", { "clip-path": `url(#${id})` });
  }
  setLineDash(dash) {
    this.#dash = dash;
  }
  stroke() {
    this.#add("path", {
      d: this.#path, fill: "none", stroke: this.strokeStyle, "stroke-width": this.lineWidth, "stroke-dasharray": this.#dash.join(" ") || "none",
    });
  }
  fillRect(x, y, width, height) {
    this.#add("rect", { x, y, width, height, fill: this.fillStyle });
  }

  /** Puts down a word at a time, each with the spaces after it: a browser rounds how wide letters are a little, and
      on paper otherwise than on a canvas, which makes a point in a line. */
  #text(all, x, y, look) {
    const { font, letterSpacing, fontKerning } = this;
    const [words, apart] = ONE_BY_ONE.test(all) ? [all.match(/ *[^ ]+ *| +/g) ?? [], this.#rounds()] : [[all]];
    for (const textContent of words) {
      const places = [];
      for (const letter of textContent) {
        places.push(+x.toFixed(3));
        x += this.#width(letter);
      }
      const text = Object.assign(this.#add("text", { x: apart ? places.join(" ") : places[0], y, ...look }), { textContent });
      Object.assign(text.style, { font, letterSpacing, fontKerning, fontVariantLigatures: "none", whiteSpace: "pre" });
    }
  }
  /** How wide a letter is, with its spacing not rounded as Firefox does. */
  #width(letter) {
    const wide = kept(`${this.font}/${letter}`, () => {
      ruler.letterSpacing = "0px";
      return Object.assign(ruler, { font: this.font, textRendering: this.textRendering }).measureText(letter).width;
    });
    return wide + parseFloat(this.letterSpacing);
  }
  /** Whether the browser rounds how wide the font's letters are to whole pixels, as it may on a screen of few: it does
      so on paper too, but otherwise, and in a long word that shows. Then each letter is told its place. */
  #rounds() {
    const sized = (size) => this.font.replace(/[\d.]+(?=px)/, size);
    return kept(sized(""), () => {
      Object.assign(ruler, { letterSpacing: "0px", textRendering: this.textRendering });
      const width = (letter, size) => Object.assign(ruler, { font: sized(size) }).measureText(letter).width;
      return [..."iamW0"].some((letter) =>
        [8, 9, 10, 11, 12, 13].some((size) => Math.abs(width(letter, size) - width(letter, 1000) * size / 1000) > 0.05));
    });
  }
  fillText(text, x, y) {
    this.#text(text, x, y, { fill: this.fillStyle });
  }
  strokeText(text, x, y) {
    this.#text(text, x, y, { fill: "none", stroke: this.strokeStyle, "stroke-width": this.lineWidth, "stroke-linejoin": this.lineJoin });
  }
  measureText(text) {
    const { font, letterSpacing, fontKerning, textRendering } = this;
    return Object.assign(ruler, { font, letterSpacing, fontKerning, textRendering }).measureText(text);
  }

  drawImage(canvas, x, y, width, height) {
    if (!files.has(canvas)) files.set(canvas, canvas.toDataURL());
    const image = this.#add("image", { x, y, width, height, preserveAspectRatio: "none" });
    if (!this.imageSmoothingEnabled) image.style.imageRendering = "pixelated";
    image.setAttribute("href", files.get(canvas));
    this.pictures.push(image.decode());
  }
}
