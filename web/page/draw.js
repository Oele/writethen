// Draws what the core says a view shows (wt_view_json), in points; at 100% one point is one CSS pixel.

import { look } from "./appearance.js";
import { extraWidth, joins, textFont, widthOf } from "./core.js";
import { say } from "./words.js";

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

/** What straight lines and boxes are put on so that their edges are sharp: the screen's dots, while a view is
    drawn, which has them at any zoom. A printed page has them as they are. */
const asIs = (r) => r;
let sharp = asIs;
/** How large the dots of a dotted line are, and how far apart. */
let dot = 1;
/** Whether a picture's own pixels are smaller than those dots: some would go, and a line with them. */
let smooth = false;

/** Draws the part of the view from `left`, `top`, `width` by `height` CSS pixels, into the canvas, `zoom` pixels to
    the point. `pictures` gives a picture (Session.picture) by its number, or null while pictures are hidden. */
export function drawView(canvas, view, { left = 0, top, width, height, zoom = 1 }, caretOn, pictures) {
  const dots = window.devicePixelRatio || 1;
  // Whole dots, or it would be stretched by a part of one.
  const [w, h] = [width, height].map((n) => Math.ceil(n * dots - 0.01));
  if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
  [canvas.style.width, canvas.style.height] = [`${w / dots}px`, `${h / dots}px`];
  const c = canvas.getContext("2d");
  c.setTransform(1, 0, 0, 1, 0, 0);
  c.clearRect(0, 0, w, h);
  const scale = dots * zoom;
  c.setTransform(scale, 0, 0, scale, Math.round(-left * scale), Math.round(-top * scale));
  const whole = (n) => Math.round(n * scale) / scale;
  const least = 1 / scale;
  sharp = ({ x, y, width, height }) => {
    const [left, top] = [whole(x), whole(y)];
    return {
      x: left, y: top,
      width: width > 0 ? Math.max(whole(x + width) - left, least) : 0,
      height: height > 0 ? Math.max(whole(y + height) - top, least) : 0,
    };
  };
  dot = Math.max(Math.round(scale), 1) / scale;
  smooth = scale < 1;
  c.fontKerning = "none";
  c.textRendering = "optimizeSpeed";
  // Nothing is above the first page; WriteNow has a line there, behind the ruler.
  const shown = { top: Math.max(top, 0), bottom: top + height / zoom };
  const visible = (r) => r.y < shown.bottom && r.y + r.height > shown.top;
  const fill = (r) => visible(r) && box(c, sharp(r));

  const { edge, selection, pictures: shade } = look();
  if (edge) {
    // A dot wide at every zoom.
    c.fillStyle = edge;
    const by = Math.max(Math.round(dots), 1) / scale;
    for (const p of view.pages.map(sharp)) fill({ x: p.x - by, y: p.y - by, width: p.width + 2 * by, height: p.height + 2 * by });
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
  c.fillStyle = SIGNS;
  for (const guide of view.guides) if (visible(guide.rect)) drawGuide(c, guide);
  for (const line of [...view.lines, ...view.decorations]) {
    // Letters can reach beyond their line, as those of a font that stands in for another do.
    const beyond = 8 + line.height / 2;
    if (visible({ y: line.top - beyond, height: line.height + 2 * beyond })) drawLine(c, line, pictures);
  }
  if (shade) shadeSelected(c, view, shade);
  c.fillStyle = "#000";
  view.rules.forEach(fill);
  for (const r of view.dotted) if (visible(r)) drawDotted(c, r);
  if (!selection) invert(c, view.highlight.filter(visible));
  if (view.chosen) drawChosen(c, view.chosen, zoom);
  if (view.caret && caretOn) fill(view.caret);
  // What is typed takes the place of what is selected.
  const at = view.caret ?? view.highlight[0];
  if (view.composed && at) drawComposed(c, view.composed, at, view.lines.find((l) => near(l.top, at.y) && near(l.height, at.height)));
}
const near = (a, b) => Math.abs(a - b) < 0.5;
const box = (c, r) => c.fillRect(r.x, r.y, r.width, r.height);

/** What is being composed with an input method or a dead key, over the text from the insertion point on, underlined and
    on the baseline of its line. */
function drawComposed(c, { text, font, size, style }, { x, y, height }, line) {
  c.font = textFont(font, size, style & 3);
  c.letterSpacing = "0px";
  const { width, fontBoundingBoxAscent } = c.measureText(text);
  const above = line?.baseline ?? fontBoundingBoxAscent;
  c.fillStyle = "#fff";
  box(c, sharp({ x, y, width: width + 1, height }));
  c.fillStyle = "#000";
  c.fillText(text, x, y + above);
  box(c, sharp({ x, y: y + above + 2, width, height: 1 }));
}

/** Where a picture shows: `rect` is its frame or the whole picture, from where it stands. */
const placed = ([top, left, bottom, right], x, y) => ({ x: x + left, y: y + top, width: right - left, height: bottom - top });

function drawPicture(c, p, y, pictures) {
  const frame = sharp(placed(p.graphic.frame, p.x, y));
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
  paintPicture(c, image, sharp(placed(p.graphic.picture, p.x, y)), smooth);
  c.restore();
}

/** Draws a picture (Session.picture) so that all of it fills `whole`. */
export function paintPicture(c, image, whole, smooth = false) {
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
      c.imageSmoothingEnabled = smooth || [across, down].some((n) => Math.abs(n - 1) > 1e-6) || layer.canvas.width !== place[2] || layer.canvas.height !== place[3];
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
  // On no dots but its own.
  const before = sharp;
  sharp = asIs;
  for (const p of text.pieces) drawPiece(c, p, 0);
  sharp = before;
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
      if (selected) box(c, sharp(r));
    }
  }
}

/** White becomes black and black white, once where the rectangles overlap. */
function invert(c, rects) {
  c.save();
  c.globalCompositeOperation = "difference";
  c.fillStyle = "#fff";
  c.beginPath();
  for (const r of rects.map(sharp)) c.rect(r.x, r.y, r.width, r.height);
  c.fill();
  c.restore();
}

/** A chosen picture's handles as they show: where the page is smaller than on paper they are as large as at 100%,
    for the hand, and stay at the frame's edge. */
export const handlesOf = ({ handles }, zoom) => handles.map(({ kind, rect }) => {
  const grown = Math.max(1 / zoom, 1);
  const [width, height] = [rect.width * grown, rect.height * grown];
  const [x, y] = [rect.x + (rect.width - width) / (kind === "bottom" ? 2 : 1), rect.y + (rect.height - height) / (kind === "right" ? 2 : 1)];
  return { kind, rect: { x, y, width, height }, grown, core: rect };
});

/** A chosen picture's dotted frame and handles. */
function drawChosen(c, chosen, zoom) {
  const { frame } = chosen;
  c.fillStyle = "#000";
  const { x, y, width, height } = frame;
  for (const top of [y, y + height - 1]) drawDotted(c, { x, y: top, width, height: 1 });
  for (const left of [x, x + width - 1]) drawDotted(c, { x: left, y, width: 1, height });
  for (const { kind, rect, grown } of handlesOf(chosen, zoom)) {
    const r = sharp(rect);
    c.fillStyle = "#000";
    box(c, r);
    if (kind === "corner") continue;
    c.fillStyle = "#fff";
    const rim = Math.max(dot, grown);
    box(c, sharp({ x: r.x + rim, y: r.y + rim, width: r.width - 2 * rim, height: r.height - 2 * rim }));
    // An arrow the way the handle goes.
    c.fillStyle = "#000";
    const [mx, my] = [r.x + r.width / 2, r.y + r.height / 2];
    c.beginPath();
    const points = kind === "right" ? [[-2, -2.5], [2.5, 0], [-2, 2.5]] : [[-2.5, -2], [0, 2.5], [2.5, -2]];
    for (const [a, b] of points) c.lineTo(mx + a * grown, my + b * grown);
    c.fill();
  }
}

/** The colour of what Show Invisibles shows. */
const SIGNS = "#8a8a8a";

/** What it shows round the printed part of a page, the header and the footer (dotted lines) and what is kept on one
    page (points down along its first two rows, or up along its last two). */
function drawGuide(c, { kind, rect }) {
  if (kind === "edge") return drawDotted(c, rect);
  const [end, point] = [rect.x + rect.width, (x, y) => box(c, sharp({ x, y, width: 1, height: 1 }))];
  if (kind === "band") for (let x = rect.x; x < end; x += 4) point(x, rect.y);
  else {
    // By the place on the paper, wherever it begins.
    const [wide, tip] = kind === "from" ? [rect.y, rect.y + 1] : [rect.y + 1, rect.y];
    for (let x = Math.floor(rect.x / 8) * 8; x < end; x += 8) {
      for (const [at, y] of [[x + 3, wide], [x + 4, tip], [x + 5, wide]]) if (at >= rect.x && at < end) point(at, y);
    }
  }
}

function drawLine(c, line, pictures) {
  for (const p of line.pieces) {
    const y = line.top + line.baseline - p.vertical;
    if (p.graphic) drawPicture(c, p, y, pictures);
    else drawPiece(c, p, y);
  }
  c.strokeStyle = c.fillStyle = SIGNS;
  c.lineWidth = 1;
  for (const sign of line.invisibles ?? []) {
    const i = { ...sign, y: line.top + sign.y };
    if (i.kind === "space") box(c, sharp({ ...i, width: 1, height: 1 }));
    else if (i.kind === "tab") {
      for (const x of [i.x, i.x + i.width - 1]) box(c, sharp({ x, y: i.y, width: 1, height: i.height }));
      box(c, sharp({ x: i.x, y: i.y + i.height - 1, width: i.width, height: 1 }));
    } else drawReturn(c, i);
  }
  for (const i of line.icons ?? []) drawIcon(c, i.marker, i.x, line.top + i.y);
}

/** Draws a printed page (wt_print_json) from the paper's corner. */
export function drawPrinted(c, page, pictures) {
  [sharp, dot, smooth] = [asIs, 1, false];
  c.fontKerning = "none";
  c.textRendering = "optimizeSpeed";
  const fill = (r) => c.fillRect(r.x, r.y, r.width, r.height);
  // A cell covers the edge of the one above it, whose line is there.
  for (const box of page.boxes) {
    c.fillStyle = rgb(box.fill);
    fill(box);
  }
  c.fillStyle = "#000";
  for (const box of page.boxes) {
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
  if (c.apart || !joins(p.font, p.style)) return c[how](p.text, x, y);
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
  if (p.strike) box(c, sharp({ x: p.x, y: Math.round(y - p.size * 0.3), width, height: 1 }));
  if (p.style & UNDERLINE) drawUnderline(c, p, y, width);
}

/** The Underline submenu: single, double, thick, gray, charcoal, dashed, dotted. */
function drawUnderline(c, p, y, width) {
  const at = Math.round(y) + 1;
  // `dash`: how long each is, and how far from one to the next.
  const [dash, thick, alpha] = {
    3: [null, 2, 1], 4: [null, 1, 0.5], 5: [null, 1, 0.75], 6: [[4, 6], 1, 1], 7: [[1, 2], 1, 1],
  }[p.underline] ?? [null, 1, 1];
  c.save();
  c.globalAlpha = alpha;
  for (const top of p.underline === 2 ? [at, at + 2] : [at]) {
    const r = sharp({ x: p.x, y: top, width, height: thick });
    if (dash) for (let x = 0; x < r.width; x += dash[1] * dot) box(c, { ...r, x: r.x + x, width: Math.min(dash[0] * dot, r.width - x) });
    else box(c, r);
  }
  c.restore();
}

function drawDotted(c, line) {
  const r = sharp(line);
  if (r.width > r.height) for (let x = 0; x < r.width; x += 2 * dot) c.fillRect(r.x + x, r.y, dot, r.height);
  else for (let y = 0; y < r.height; y += 2 * dot) c.fillRect(r.x, r.y + y, r.width, dot);
}

function drawReturn(c, r) {
  const [left, right, y] = [r.x + 0.5, r.x + r.width - 0.5, r.y + r.height - 2.5];
  box(c, sharp({ x: right - 0.5, y: r.y, width: 1, height: y - r.y }));
  box(c, sharp({ x: left, y: y - 0.5, width: right + 0.5 - left, height: 1 }));
  c.beginPath();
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
  box(c, sharp({ x, y, width: 9, height: 9 }));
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
  box(c, sharp(r));
  c.fillStyle = ink;
  c.letterSpacing = "0px";
  c.font = font;
  const y = r.y + r.height / 2 + 4;
  c.fillText(say(bar.footer ? "Footer" : "Header"), r.x + 8, y);
  // The check boxes stand where the core takes their clicks (V6).
  for (const [x, name, checked] of [[113, "Even", bar.even], [171, "Odd", bar.odd]]) {
    const top = r.y + 3;
    c.strokeStyle = c.fillStyle = ink;
    box(c, sharp({ x, y: top, width: 12, height: 12 }));
    c.fillStyle = "#fff";
    box(c, sharp({ x: x + 1, y: top + 1, width: 10, height: 10 }));
    c.fillStyle = ink;
    c.lineWidth = 1;
    c.beginPath();
    if (checked) {
      c.moveTo(x, top);
      c.lineTo(x + 12, top + 12);
      c.moveTo(x + 12, top);
      c.lineTo(x, top + 12);
    }
    c.stroke();
    c.fillText(say(name), x + 17, y);
  }
}
