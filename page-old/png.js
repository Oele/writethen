// Pictures as PNG files, for other programs: those of today do not know QuickDraw's.
import { bytesOf } from "./core.js";
import { paintPicture } from "./draw.js";

/** The bytes of a PNG file's part, with its length before it and its checksum after it. */
function part(name, bytes) {
  const all = new Uint8Array(12 + bytes.length);
  const view = new DataView(all.buffer);
  view.setUint32(0, bytes.length);
  all.set([...name].map((c) => c.charCodeAt(0)), 4);
  all.set(bytes, 8);
  let sum = -1;
  for (const byte of all.subarray(4, 8 + bytes.length)) {
    sum ^= byte;
    for (let bit = 0; bit < 8; bit++) sum = (sum >>> 1) ^ (sum & 1 ? 0xedb88320 : 0);
  }
  view.setUint32(8 + bytes.length, ~sum);
  return all;
}

let latest = {}; // the PNG file made last, which is often asked for twice: for RTF and by itself

/** A picture (`Session.picture`) as a PNG file in base 64, as sharp as the picture is. `graphic`, as a piece of
    a line has it, says how large it shows and how much of it; without it the file has the whole picture, as
    large as it was made. */
export function pngOf(picture, graphic) {
  const made = [0, 0, picture.height, picture.width];
  const { frame, picture: whole } = graphic ?? { frame: made, picture: made };
  const size = ([top, left, bottom, right]) => [right - left, bottom - top];
  const [[across, down], shown] = [size(whole), size(frame)];
  if (!(across > 0 && down > 0 && shown[0] > 0 && shown[1] > 0)) return null;
  const pixels = Math.max((picture.density * picture.width) / across, (picture.density * picture.height) / down);
  // What the core allows for a picture as it was made, stretched it may not be.
  const density = Math.min(pixels, 8192 / Math.max(...shown), Math.sqrt(2 ** 24 / (shown[0] * shown[1])));
  const [width, height] = shown.map((n) => Math.max(1, Math.round(n * density)));
  const place = [whole[1] - frame[1], whole[0] - frame[0], across, down].map((n) => n * density);
  const key = [width, height, ...place].map((n) => n.toFixed(2)).join();
  if (latest.picture !== picture || latest.key !== key) {
    const canvas = Object.assign(document.createElement("canvas"), { width, height });
    const c = canvas.getContext("2d");
    c.scale(width / shown[0], height / shown[1]);
    paintPicture(c, picture, { x: whole[1] - frame[1], y: whole[0] - frame[0], width: across, height: down });
    latest = { picture, key, data: canvas.toDataURL("image/png").split(",")[1] };
  }
  const { data } = latest;
  // How many pixels a metre has goes after the 33 bytes that every such file starts with.
  const about = new DataView(new ArrayBuffer(9));
  [0, 4].forEach((at) => about.setUint32(at, Math.round((density * 72) / 0.0254)));
  about.setUint8(8, 1);
  return data.slice(0, 44) + btoa(String.fromCharCode(...part("pHYs", new Uint8Array(about.buffer)))) + data.slice(44);
}

/** Gives the core PNG files of the pictures that the RTF of its clipboard or, with `whole`, a copy of the document is
    to have; returns the one that is alone on the clipboard, if one is, as a piece's `graphic`. */
export function givePngs(session, whole) {
  const { ids, alone } = session.picturesOf(whole);
  for (const id of ids.filter((id) => !session.pngs.has(id))) {
    const picture = session.picture(id);
    const png = picture && pngOf(picture);
    if (png) session.setPng(id, bytesOf(png));
  }
  return alone;
}
