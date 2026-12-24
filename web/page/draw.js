// Draws what the core says a view shows (wt_view_json), in points; one point is one CSS pixel.

import { look } from "./appearance.js";
import { extraWidth, joins, textFont, widthOf } from "./core.js";

const UNDERLINE = 4, OUTLINE = 8, SHADOW = 16;

const rgb = ([r, g, b]) => `rgb(${r >> 8} ${g >> 8} ${b >> 8})`;

/** The size of everything the view holds, and the `band` that is after the last page as between two. */
export function viewSize(view) {
  let width = 0, height = 0;
  for (const p of view.pages) {
    width = Math.max(width, p.x + p.width);
    height = Math.max(height, p.y + p.height);
  }
  for (const b of view.bars) height = Math.max(height, b.rect.y + b.rect.height);
  return { width, height, band: view.bars.length ? 0 : 10 };
}

/** The pages that a window `height` tall shows, `top` down in the view, as a text to compare: the core gives
    what these have. */
export const pagesShown = (view, top, height) =>
  view.pages.flatMap((p, k) => (p.y < top + height && p.y + p.height > top ? [k] : [])).join();

/** Draws the part of the view from `top`, `height` tall, into the canvas. `pictures` gives a
    picture (Session.picture) by its number, or null while pictures are hidden. */
export function drawView(canvas, view, top, width, height, caretOn, pictures) {
  const scale = window.devicePixelRatio || 1;
  const [w, h] = [Math.round(width * scale), Math.round(height * scale)];
  if (canvas.width !== w || canvas.height !== h) {
    [canvas.width, canvas.height] = [w, h];
    canvas.style.width = `${width}px`;
    canvas.style.height = `${height}px`;
  }
  const c = canvas.getContext("2d");
  c.setTransform(scale, 0, 0, scale, 0, 0);
  c.clearRect(0, 0, width, height);
  c.translate(0, -top);
  c.fontKerning = "none";
  c.textRendering = "optimizeSpeed";
  // Nothing is above the first page; WriteNow has a line there, behind the ruler.
  const shown = { top: Math.max(top, 0), bottom: top + height };
  const visible = (r) => r.y < shown.bottom && r.y + r.height > shown.top;
  const fill = (r) => visible(r) && c.fillRect(r.x, r.y, r.width, r.height);

  const { edge, selection, pictures: shade } = look();
  if (edge) {
    c.fillStyle = edge;
    for (const p of view.pages) fill({ x: p.x - 1, y: p.y - 1, width: p.width + 2, height: p.height + 2 });
  }
  c.fillStyle = "#fff";
  view.pages.forEach(fill);
  for (const { rect, color } of view.fills) {
    c.fillStyle = rgb(color);
    fill(rect);
  }
  for (const bar of view.bars) drawBar(c, bar);
  c.fillStyle = selection;
  if (selection) view.highlight.forEach(fill);
  for (const line of [...view.lines, ...view.decorations]) {
    if (visible({ y: line.top - 8, height: line.height + 16 })) drawLine(c, line, pictures);
  }
  if (shade) shadeSelected(c, view, shade);
  c.fillStyle = "#000";
  view.rules.forEach(fill);
  for (const r of view.dotted) if (visible(r)) drawDotted(c, r);
  if (!selection) invert(c, view.highlight.filter(visible));
  if (view.chosen) drawChosen(c, view.chosen);
  if (view.caret && caretOn) fill(view.caret);
}

/** Where a picture shows: `rect` is its frame or the whole picture, from where it stands. */
const placed = ([top, left, bottom, right], x, y) => ({ x: x + left, y: y + top, width: right - left, height: bottom - top });

function drawPicture(c, p, y, pictures) {
  const frame = placed(p.graphic.frame, p.x, y);
  const image = pictures?.(p.graphic.id);
  if (!image) {
    c.fillStyle = "#c4c4c4";
    c.fillRect(frame.x, frame.y, frame.width, frame.height);
    return;
  }
  c.save();
  c.beginPath();
  c.rect(frame.x, frame.y, frame.width, frame.height);
  c.clip();
  paintPicture(c, image, placed(p.graphic.picture, p.x, y));
  c.restore();
}

/** Draws a picture (Session.picture) so that all of it fills `whole`. */
export function paintPicture(c, image, whole) {
  const [across, down] = [whole.width / image.width, whole.height / image.height];
  if (!Number.isFinite(across * down)) return;
  c.save();
  c.translate(whole.x, whole.y);
  c.scale(across, down);
  c.imageSmoothingQuality = "high";
  for (const layer of image.layers) {
    if (layer.text) drawPictureText(c, layer.text);
    else {
      const place = layer.invert ?? layer.paint;
      // Pixels of a point each stay as they are; a photograph's are more than that.
      c.imageSmoothingEnabled = across !== 1 || down !== 1 || layer.canvas.width !== place[2] || layer.canvas.height !== place[3];
      c.globalCompositeOperation = layer.invert ? "difference" : "source-over";
      c.drawImage(layer.canvas, ...place);
      c.globalCompositeOperation = "source-over";
    }
  }
  c.restore();
}

function drawPictureText(c, text) {
  c.save();
  if (text.clip) {
    const [top, left, bottom, right] = text.clip;
    c.beginPath();
    c.rect(left, top, right - left, bottom - top);
    c.clip();
  }
  if (text.inverts) c.globalCompositeOperation = "difference";
  c.translate(text.x, text.y);
  c.scale(text.across, text.down);
  for (const p of text.pieces) drawPiece(c, p, 0);
  c.restore();
}

/** Selected pictures hide the highlight behind them: they get it over them, half through. */
function shadeSelected(c, view, colour) {
  c.fillStyle = colour;
  for (const line of view.lines) {
    for (const p of line.pieces) {
      if (!p.graphic) continue;
      const r = placed(p.graphic.frame, p.x, line.top + line.baseline - p.vertical);
      const selected = view.highlight.some((h) =>
        h.x <= r.x && h.x + h.width >= r.x + r.width && h.y < r.y + r.height && h.y + h.height > r.y);
      if (selected) c.fillRect(r.x, r.y, r.width, r.height);
    }
  }
}

/** White becomes black and black white, once where the rectangles overlap. */
function invert(c, rects) {
  c.save();
  c.globalCompositeOperation = "difference";
  c.fillStyle = "#fff";
  c.beginPath();
  for (const r of rects) c.rect(r.x, r.y, r.width, r.height);
  c.fill();
  c.restore();
}

/** A chosen picture's dotted frame and handles. */
function drawChosen(c, { frame, handles }) {
  c.fillStyle = "#000";
  const { x, y, width, height } = frame;
  for (const top of [y, y + height - 1]) drawDotted(c, { x, y: top, width, height: 1 });
  for (const left of [x, x + width - 1]) drawDotted(c, { x: left, y, width: 1, height });
  for (const { kind, rect: r } of handles) {
    c.fillStyle = "#000";
    c.fillRect(r.x, r.y, r.width, r.height);
    if (kind === "corner") continue;
    c.fillStyle = "#fff";
    c.fillRect(r.x + 1, r.y + 1, r.width - 2, r.height - 2);
    // An arrow the way the handle goes.
    c.fillStyle = "#000";
    const [mx, my] = [r.x + r.width / 2, r.y + r.height / 2];
    c.beginPath();
    if (kind === "right") [[-2, -2.5], [2.5, 0], [-2, 2.5]].forEach(([a, b]) => c.lineTo(mx + a, my + b));
    else [[-2.5, -2], [0, 2.5], [2.5, -2]].forEach(([a, b]) => c.lineTo(mx + a, my + b));
    c.fill();
  }
}

function drawLine(c, line, pictures) {
  for (const p of line.pieces) {
    const y = line.top + line.baseline - p.vertical;
    if (p.graphic) drawPicture(c, p, y, pictures);
    else drawPiece(c, p, y);
  }
  c.strokeStyle = c.fillStyle = "#8a8a8a";
  c.lineWidth = 1;
  for (const sign of line.invisibles ?? []) {
    const i = { ...sign, y: line.top + sign.y };
    if (i.kind === "space") c.fillRect(i.x, i.y, 1, 1);
    else if (i.kind === "tab") {
      c.beginPath();
      c.moveTo(i.x + 0.5, i.y);
      c.lineTo(i.x + 0.5, i.y + i.height - 0.5);
      c.lineTo(i.x + i.width - 0.5, i.y + i.height - 0.5);
      c.lineTo(i.x + i.width - 0.5, i.y);
      c.stroke();
    } else drawReturn(c, i);
  }
  for (const i of line.icons ?? []) drawIcon(c, i.marker, i.x, line.top + i.y);
}

/** Draws a printed page (wt_print_json) from the paper's corner. */
export function drawPrinted(c, page, pictures) {
  c.fontKerning = "none";
  c.textRendering = "optimizeSpeed";
  const fill = (r) => c.fillRect(r.x, r.y, r.width, r.height);
  for (const box of page.boxes) {
    c.fillStyle = rgb(box.fill);
    fill(box);
    c.fillStyle = "#000";
    box.rules.forEach(fill);
    for (const r of box.dotted) drawDotted(c, r);
  }
  for (const line of page.lines) drawLine(c, line, pictures);
  c.fillStyle = "#000";
  page.rules.forEach(fill);
}

/** Puts a piece's text on the canvas, with `how` one of its two ways to, a word at a time where the core says
    how far apart its letters stand and how much wider they are: as wide as the core laid it out. */
function putText(c, how, p, x, y) {
  for (const word of wordsOf(p)) {
    c.letterSpacing = spacing(word);
    if (word.wide === 1) {
      putWord(c, how, word, x + word.x, y);
      continue;
    }
    c.save();
    c.translate(x + word.x, 0);
    c.scale(word.wide, 1);
    putWord(c, how, word, 0, y);
    c.restore();
  }
}
/** The words of a piece, `spread` in points of the letters before they are widened. */
const wordsOf = (p) => p.words
  ? p.words.map(([from, x, spread, wide = 1], n) =>
    ({ ...p, x, wide, spread: spread / wide, text: p.text.slice(from, p.words[n + 1]?.[0]) }))
  : [{ ...p, x: 0, wide: 1, spread: 0 }];
const spacing = (word) => `${extraWidth(word.style) + word.spread}px`;
function putWord(c, how, p, x, y) {
  if (!joins(p.font, p.style)) return c[how](p.text, x, y);
  for (const letter of letters(p.text)) {
    if (letter !== " ") c[how](letter, x, y);
    x += widthOf(p.font, p.size, p.style, letter) + p.spread;
  }
}
/** How wide a piece is drawn. */
function pieceWidth(c, p) {
  const last = wordsOf(p).at(-1);
  c.letterSpacing = spacing(last);
  const width = joins(p.font, p.style)
    ? letters(last.text).reduce((sum, one) => sum + widthOf(p.font, p.size, p.style, one) + last.spread, 0)
    : c.measureText(last.text).width;
  return last.x + width * last.wide;
}
/** What a reader sees as characters: a letter with its accents, a flag, a family. */
const graphemes = new Intl.Segmenter(undefined, { granularity: "grapheme" });
const letters = (text) => Array.from(graphemes.segment(text), (s) => s.segment);

function drawPiece(c, p, y) {
  c.font = textFont(p.font, p.size, p.style);
  c.fillStyle = c.strokeStyle = rgb(p.color);
  if (p.style & (OUTLINE | SHADOW)) {
    if (p.style & SHADOW) putText(c, "fillText", p, p.x + 1.5, y + 1.5);
    c.lineWidth = 1.5;
    c.lineJoin = "round";
    putText(c, "strokeText", p, p.x, y);
    const color = c.fillStyle;
    c.fillStyle = "#fff";
    putText(c, "fillText", p, p.x, y);
    c.fillStyle = color;
  } else putText(c, "fillText", p, p.x, y);
  if (!p.strike && !(p.style & UNDERLINE)) return;
  const width = p.width ?? pieceWidth(c, p);
  if (p.strike) c.fillRect(p.x, Math.round(y - p.size * 0.3), width, 1);
  if (p.style & UNDERLINE) drawUnderline(c, p, y, width);
}

/** The Underline submenu: single, double, thick, gray, charcoal, dashed, dotted. */
function drawUnderline(c, p, y, width) {
  const at = Math.round(y) + 1.5;
  const [dash, thick, alpha] = {
    3: [[], 2, 1], 4: [[], 1, 0.5], 5: [[], 1, 0.75], 6: [[4, 2], 1, 1], 7: [[1, 1], 1, 1],
  }[p.underline] ?? [[], 1, 1];
  c.save();
  c.globalAlpha = alpha;
  c.lineWidth = thick;
  c.setLineDash(dash);
  for (const line of p.underline === 2 ? [at, at + 2] : [at + (thick - 1) / 2]) {
    c.beginPath();
    c.moveTo(p.x, line);
    c.lineTo(p.x + width, line);
    c.stroke();
  }
  c.restore();
}

function drawDotted(c, r) {
  if (r.width > r.height) for (let x = 0; x < r.width; x += 2) c.fillRect(r.x + x, r.y, 1, r.height);
  else for (let y = 0; y < r.height; y += 2) c.fillRect(r.x, r.y + y, r.width, 1);
}

function drawReturn(c, r) {
  const [left, right, y] = [r.x + 0.5, r.x + r.width - 0.5, r.y + r.height - 2.5];
  c.beginPath();
  c.moveTo(right, r.y);
  c.lineTo(right, y);
  c.lineTo(left, y);
  c.moveTo(left + 2.5, y - 2.5);
  c.lineTo(left, y);
  c.lineTo(left + 2.5, y + 2.5);
  c.stroke();
}

/** A marker, 9 points square: a letter that says what it stands for. */
function drawIcon(c, marker, x, y) {
  const letter = { header: "H", footer: "F", footnote: "n", page: "#", date: "D", time: "T", hyphen: "-" }[marker];
  c.save();
  c.fillStyle = look().marker;
  c.fillRect(x, y, 9, 9);
  c.fillStyle = "#fff";
  c.letterSpacing = "0px";
  c.font = "bold 8px system-ui, sans-serif";
  c.textAlign = "center";
  c.fillText(letter ?? "?", x + 4.5, y + 7.5);
  c.restore();
}

function drawBar(c, bar) {
  const r = bar.rect;
  const { bar: ground, ink, font } = look();
  c.fillStyle = ground;
  c.fillRect(r.x, r.y, r.width, r.height);
  c.fillStyle = ink;
  c.letterSpacing = "0px";
  c.font = font;
  const y = r.y + r.height / 2 + 4;
  c.fillText(bar.footer ? "Footer" : "Header", r.x + 8, y);
  // The check boxes stand where the core takes their clicks (V6).
  for (const [x, name, checked] of [[113, "Even", bar.even], [171, "Odd", bar.odd]]) {
    const top = r.y + 3;
    c.fillStyle = "#fff";
    c.fillRect(x, top, 12, 12);
    c.strokeStyle = c.fillStyle = ink;
    c.lineWidth = 1;
    c.beginPath();
    c.rect(x + 0.5, top + 0.5, 11, 11);
    if (checked) {
      c.moveTo(x, top);
      c.lineTo(x + 12, top + 12);
      c.moveTo(x + 12, top);
      c.lineTo(x, top + 12);
    }
    c.stroke();
    c.fillText(name, x + 17, y);
  }
}
