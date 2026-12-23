// Draws what the core says a view shows (wt_view_json), in points; one point is one CSS pixel.

import { cssFont, extraWidth } from "./core.js";

const UNDERLINE = 4, OUTLINE = 8, SHADOW = 16;
const NOTHING_VISIBLE = { top: Infinity, bottom: -Infinity };

const rgb = ([r, g, b]) => `rgb(${r >> 8} ${g >> 8} ${b >> 8})`;

/** The bottom of everything the view holds: how far it can be scrolled. */
export function viewSize(view) {
  let width = 0, height = 0;
  for (const p of view.pages) {
    width = Math.max(width, p.x + p.width);
    height = Math.max(height, p.y + p.height);
  }
  for (const b of view.bars) height = Math.max(height, b.rect.y + b.rect.height);
  return { width, height };
}

/** Draws the part of the view from `top`, `height` tall, into the canvas. */
export function drawView(canvas, view, top, width, height, caretOn) {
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
  const shown = { top, bottom: top + height };
  const visible = (r) => r.y < shown.bottom && r.y + r.height > shown.top;
  const fill = (r) => visible(r) && c.fillRect(r.x, r.y, r.width, r.height);

  c.fillStyle = "#fff";
  view.pages.forEach(fill);
  for (const { rect, color } of view.fills) {
    c.fillStyle = rgb(color);
    fill(rect);
  }
  for (const bar of view.bars) drawBar(c, bar);
  c.fillStyle = "#b3d0f7";
  view.highlight.forEach(fill);
  for (const line of [...view.lines, ...view.decorations]) {
    if (visible({ y: line.top - 8, height: line.height + 16 })) drawLine(c, line);
  }
  c.fillStyle = "#000";
  view.rules.forEach(fill);
  for (const r of view.dotted) if (visible(r)) drawDotted(c, r);
  if (view.caret && caretOn) fill(view.caret);
}

function drawLine(c, line) {
  for (const p of line.pieces) drawPiece(c, p, line.top + line.baseline - 4 * p.vertical);
  c.strokeStyle = c.fillStyle = "#8a8a8a";
  c.lineWidth = 1;
  for (const i of line.invisibles) {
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
  for (const i of line.icons) drawIcon(c, i.marker, i.x, line.top + i.y);
}

function drawPiece(c, p, y) {
  c.font = cssFont(p.font, p.size, p.style);
  c.letterSpacing = `${extraWidth(p.style)}px`;
  c.fillStyle = c.strokeStyle = rgb(p.color);
  const width = c.measureText(p.text).width;
  if (p.style & (OUTLINE | SHADOW)) {
    if (p.style & SHADOW) c.fillText(p.text, p.x + 1.5, y + 1.5);
    c.lineWidth = 1.5;
    c.lineJoin = "round";
    c.strokeText(p.text, p.x, y);
    const color = c.fillStyle;
    c.fillStyle = "#fff";
    c.fillText(p.text, p.x, y);
    c.fillStyle = color;
  } else c.fillText(p.text, p.x, y);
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
  c.fillStyle = "#2456a6";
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
  c.fillStyle = "#dcdcd7";
  c.fillRect(r.x, r.y, r.width, r.height);
  c.fillStyle = "#1c1c1a";
  c.letterSpacing = "0px";
  c.font = "12px system-ui, sans-serif";
  const pages = bar.even && bar.odd ? "all pages" : bar.even ? "even pages" : bar.odd ? "odd pages" : "no pages";
  c.fillText(`${bar.footer ? "Footer" : "Header"}, ${pages}`, r.x + 8, r.y + r.height / 2 + 4);
}

/** Where the insertion point or the selection's end is, to keep it in the window. */
export function caretSpan(view) {
  const r = view.caret ?? view.highlight.at(-1);
  return r ? { top: r.y, bottom: r.y + r.height } : NOTHING_VISIBLE;
}
