import assert from "node:assert/strict";
import { crc32, deflateSync } from "node:zlib";
import { becomes, pageTest } from "./page.mjs";

/** A black rectangle as a QuickDraw picture, version 1. */
function pict(width, height) {
  const frame = [0, 0, height, width];
  const words = (list) => list.flatMap((n) => [n >> 8, n & 255]);
  // Version, paintRect, the end.
  const picture = [...words(frame), 0x11, 1, 0x31, ...words(frame), 0xff];
  return Buffer.from([...new Array(512).fill(0), ...words([picture.length + 2]), ...picture]);
}
/** A red image as a PNG file. */
function png(width, height) {
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const [length, check] = [data.length, crc32(body)].map((n) => { const b = Buffer.alloc(4); b.writeUInt32BE(n >>> 0); return b; });
    return Buffer.concat([length, body, check]);
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(width, 0);
  head.writeUInt32BE(height, 4);
  head.set([8, 2], 8);
  const row = Buffer.concat([Buffer.from([0]), Buffer.concat(Array(width).fill(Buffer.from([255, 0, 0])))]);
  const rows = deflateSync(Buffer.concat(Array(height).fill(row)));
  return Buffer.concat([Buffer.from("\x89PNG\r\n\x1a\n", "latin1"), chunk("IHDR", head), chunk("IDAT", rows), chunk("IEND", Buffer.alloc(0))]);
}

/** The pictures in the window: where their frames lie in the document. */
const pictures = async (tab) => (await tab.view()).lines.flatMap((line) => line.pieces.filter((p) => p.graphic).map((p) => {
  const [top, left, bottom, right] = p.graphic.frame;
  return { x: p.x + left, y: line.top + line.baseline + top, width: right - left, height: bottom - top };
}));
const sizes = async (tab) => (await pictures(tab)).map((p) => [p.width, p.height]);
/** A place in the document as one in the window. */
const place = (tab, x, y) => tab.page.evaluate(([x, y]) => {
  const { left, top } = document.getElementById("view").getBoundingClientRect();
  return [left + x, top + y - document.getElementById("desk").scrollTop];
}, [x, y]);
/** The colour drawn at a place in the document. */
const colour = (tab, x, y) => tab.page.evaluate(([x, y]) => {
  const scale = window.devicePixelRatio || 1;
  const at = [x, y - document.getElementById("desk").scrollTop].map((n) => n * scale);
  return [...document.getElementById("view").getContext("2d").getImageData(...at, 1, 1).data].slice(0, 3).join();
}, [x, y]);

pageTest("a picture is put in, chosen, scaled and hidden", async (tab) => {
  await tab.type("Alpha ");
  await tab.choose("#insert-file", "box", pict(100, 60));
  await becomes("its size", () => sizes(tab), [[100, 60]]);
  assert.equal(await tab.undoes(), "Undo Insert");
  await tab.type(" bravo");
  const [at] = await pictures(tab);
  await becomes("it is drawn", () => colour(tab, at.x + 50, at.y + 30), "0,0,0");

  await tab.page.mouse.dblclick(...await place(tab, at.x + 50, at.y + 30));
  const chosen = async () => (await tab.view()).chosen;
  await becomes("its handles", async () => (await chosen())?.handles.map((h) => h.kind), ["corner", "right", "bottom"]);
  const corner = await place(tab, at.x + 96, at.y + 56);
  await tab.page.mouse.move(...corner);
  await becomes("the pointer", () => tab.page.locator("#view").evaluate((view) => view.style.cursor), "nwse-resize");
  // The smaller of the two factors counts (G3): 60 + 40 would be 1.67 times as high, 100 + 50 is 1.5.
  await tab.drag(corner, [corner[0] + 50, corner[1] + 40]);
  await becomes("its new size", () => sizes(tab), [[150, 90]]);
  assert.equal(await tab.undoes(), "Undo Scaling");
  await tab.press("⌘z");
  await becomes("Undo", () => sizes(tab), [[100, 60]]);

  await tab.press("⌘a", "ArrowRight");
  await tab.menu("View", "Hide Graphics");
  const [hidden] = await pictures(tab);
  await becomes("a grey box", async () => {
    const [red, green, blue] = (await colour(tab, hidden.x + 50, hidden.y + 30)).split(",");
    return red === green && green === blue && red > 100 && red < 250;
  }, true);
  await tab.menu("View", "Show Graphics");
  await becomes("the picture again", () => colour(tab, hidden.x + 50, hidden.y + 30), "0,0,0");
});

pageTest("an image goes in as large as it is, or as wide as the text", async (tab) => {
  await tab.choose("#insert-file", "photo.png", png(240, 160));
  await becomes("its size", () => sizes(tab), [[240, 160]]);
  const [at] = await pictures(tab);
  await becomes("it is drawn", () => colour(tab, at.x + 100, at.y + 100), "255,0,0");
  await tab.press("Enter");
  await tab.choose("#insert-file", "wide.png", png(936, 100));
  await becomes("the wide one", () => sizes(tab), [[240, 160], [468, 50]]);
  await tab.press("Backspace");
  await becomes("Backspace", () => sizes(tab), [[240, 160]]);
});

pageTest("a picture of another program is pasted; text beside it goes first", async (tab) => {
  const copy = (types) => tab.page.evaluate((types) => navigator.clipboard.write([new ClipboardItem(Object.fromEntries(
    types.map(([type, bytes]) => [type, new Blob([new Uint8Array(bytes)], { type })])))]), types.map(([type, data]) => [type, [...Buffer.from(data)]]));
  const image = ["image/png", png(240, 160)];
  await copy([image, ["text/html", "<img src='photo.png'>"]]);
  await tab.type("Alpha");
  await tab.press("⌘a", "⌘v");
  await becomes("its size", () => sizes(tab), [[240, 160]]);
  assert.equal(await tab.undoes(), "Undo Insert");
  const [at] = await pictures(tab);
  await becomes("it is drawn", () => colour(tab, at.x + 100, at.y + 100), "255,0,0");
  await tab.press("Enter");
  await tab.menu("Edit", "Paste");
  await becomes("the second from the menu", () => sizes(tab), [[240, 160], [240, 160]]);
  await tab.menu("Edit", "Show Clipboard");
  const shown = () => tab.page.evaluate(() => (window.writethen.clipboard.view?.lines ?? []).flatMap((l) => l.pieces).filter((p) => p.graphic).length);
  await becomes("the Clipboard window", shown, 1);
  await copy([image, ["text/plain", "A caption"]]);
  await tab.press("⌘a", "⌘v");
  await tab.shows("A caption");
  await tab.press("⌘a");
  await tab.menu("Edit", "Paste");
  await tab.shows("A caption");
});

pageTest("Insert Horizontal Line…", async (tab) => {
  await tab.type("above");
  await tab.menu("Format", "Insert Horizontal Line…");
  await tab.dialog.getByLabel("line 21", { exact: true }).click();
  await tab.dialog.getByLabel("fill 6", { exact: true }).click();
  await tab.answer("OK");
  await becomes("a line as wide as the text", async () => (await sizes(tab)).map(([width]) => width), [468]);
  assert.equal(await tab.undoes(), "Undo Insert");
  await tab.type("below");
  const lines = await tab.lines();
  assert.deepEqual([lines[0], lines.at(-1), lines.length], ["above", "below", 3]);
});
