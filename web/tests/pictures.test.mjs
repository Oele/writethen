import assert from "node:assert/strict";
import { WEBKIT, becomes, drop, pageTest, png } from "./page.mjs";

const words = (...list) => list.flatMap((n) => [(n >> 8) & 255, n & 255]);
const file = (picture) => Buffer.from([...new Array(512).fill(0), ...words(picture.length + 2), ...picture]);
/** A QuickDraw picture, version 1, with these operations; without any a black rectangle. */
function pict(width, height, ...operations) {
  const frame = words(0, 0, height, width);
  const drawn = operations.length ? operations.flat() : [0x31, ...frame];
  return file([...frame, 0x11, 1, ...drawn, 0xff]);
}
/** The operation LongText. */
const says = (y, x, text) => [0x28, ...words(y, x), text.length, ...Buffer.from(text)];
/** One of version 2 with an image of QuickTime's in the 80 by 60 points of its top left corner, and after it the
    words for a program that cannot draw it. */
function quicktime(codec, data) {
  const long = (n) => words(n >>> 16, n & 0xffff);
  const even = (bytes) => (bytes.length % 2 ? [...bytes, 0] : bytes);
  const matrix = [1, 0, 0, 0, 1, 0, 0, 0, 0x4000].flatMap((n) => words(n, 0));
  const image = [...long(86), ...Buffer.from(codec), ...new Array(24).fill(0), ...words(80, 60), ...new Array(50).fill(0)];
  const body = [...words(0), ...matrix, ...long(0), ...words(0, 0, 0, 0, 0, 0, 0, 60, 80), ...long(0), ...long(0), ...image, ...data];
  const instead = [...words(0x0d, 24), ...even([...words(0x28, 40, 5), 4, ...Buffer.from("HHHH")])];
  return file([...words(0, 0, 100, 120), ...words(0x11, 0x2ff, 0xc00), ...new Array(24).fill(0),
    ...words(0x8200), ...long(body.length), ...even(body), ...words(7, 174, instead.length), ...instead, ...words(0xff)]);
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
  return [left + x, top + y - window.writethen.pages.top];
}, [x, y]);
/** The colour drawn at a place in the document. */
const colour = (tab, x, y) => tab.page.evaluate(([x, y]) => {
  const scale = window.devicePixelRatio || 1;
  const at = [x, y - window.writethen.pages.top].map((n) => n * scale);
  return [...document.getElementById("view").getContext("2d").getImageData(...at, 1, 1).data].slice(0, 3).join();
}, [x, y]);

/** How much of a rectangle of the document is dark, from 0 to 1. */
const ink = (tab, x, y, width, height) => tab.page.evaluate(([x, y, width, height]) => {
  const scale = window.devicePixelRatio || 1;
  const at = [x, y - window.writethen.pages.top, width, height].map((n) => n * scale);
  const { data } = document.getElementById("view").getContext("2d").getImageData(...at);
  return data.filter((_, i) => i % 4 === 1 && data[i] < 128).length / (data.length / 4);
}, [x, y, width, height]);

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

pageTest("a photograph that a telephone took on its side stands upright", async (tab) => {
  // Red over blue, and to be turned to the right: the red is at the right then.
  const lying = Buffer.from(await tab.page.evaluate(async () => {
    const canvas = Object.assign(document.createElement("canvas"), { width: 60, height: 40 });
    const c = canvas.getContext("2d");
    ["#f00", "#00f"].forEach((colour, k) => {
      c.fillStyle = colour;
      c.fillRect(0, 20 * k, 60, 20);
    });
    const blob = await new Promise((done) => canvas.toBlob(done, "image/jpeg", 1));
    return [...new Uint8Array(await blob.arrayBuffer())];
  }));
  const turned = [0x4d, 0x4d, 0, 42, 0, 0, 0, 8, ...words(1, 0x112, 3, 0, 1, 6, 0), 0, 0, 0, 0];
  const exif = [...Buffer.from("Exif\0\0"), ...turned];
  const photo = Buffer.from([...lying.subarray(0, 2), 0xff, 0xe1, ...words(exif.length + 2), ...exif, ...lying.subarray(2)]);
  await tab.choose("#insert-file", "photo.jpg", photo);
  await becomes("its size", () => sizes(tab), [[40, 60]]);
  const [at] = await pictures(tab);
  const red = async (x) => Number((await colour(tab, at.x + x, at.y + 30)).split(",")[0]);
  await becomes("its colours", async () => [await red(10) < 60, await red(30) > 200], [true, true]);
});

pageTest("a picture that is dragged shows its place in the text, and goes there", async (tab) => {
  await tab.type("Alpha\nbravo\ncharlie");
  const inserted = async () => (await tab.view()).caret;
  const last = await inserted();
  // Where a click beside the second line puts the insertion point, one dropped there goes too.
  const beside = await place(tab, 400, (await tab.view()).lines[1].top + 5);
  await tab.page.mouse.click(...beside);
  const there = await inserted();
  await tab.press("⌘a", "ArrowRight", "⇧ArrowLeft");
  const selected = await tab.selected();
  assert.deepEqual([selected, there.y < last.y], ["e", true]);
  const marked = () => colour(tab, Math.round(there.x), there.y + 6);
  assert.equal(await marked(), "255,255,255");
  const photo = ["photo.png", "image/png", png(40, 20)];
  const move = (...file) => drop(tab, ...file, beside, ["dragover"]);
  await move(...photo);
  assert.equal(await marked(), "0,0,0");
  assert.equal(await tab.selected(), "e", "the selection stays");
  // It is gone with the picture, and a document that will open has none.
  await drop(tab, ...photo, beside, ["dragleave"]);
  assert.equal(await marked(), "255,255,255");
  await move("letter.rtf", "application/rtf", "{\\rtf1 letter}");
  assert.equal(await marked(), "255,255,255");
  await move(...photo);
  await drop(tab, ...photo, beside, ["drop"]);
  await becomes("its size", () => sizes(tab), [[40, 20]]);
  const [at] = await pictures(tab);
  assert.deepEqual([at.x, (await tab.text()).split("\n").length], [Math.round(there.x), 3]);
  await tab.type("!");
  const lines = (await tab.view()).lines.map((line) => line.pieces.map((p) => (p.graphic ? "[]" : p.text)).join(""));
  assert.deepEqual(lines, ["Alpha", "bravo[]!", "charlie"]);
});

pageTest("pictures that are dropped together all go in, and of documents the first opens", async (tab) => {
  await tab.type("Alpha");
  const together = (...files) => tab.page.evaluate((files) => {
    const dataTransfer = new DataTransfer();
    for (const [name, type, bytes] of files) dataTransfer.items.add(new File([new Uint8Array(bytes)], name, { type }));
    document.getElementById("view").dispatchEvent(new DragEvent("drop", { dataTransfer, bubbles: true, cancelable: true }));
  }, files);
  const letter = (name) => [`${name}.rtf`, "application/rtf", [...Buffer.from(`{\\rtf1 ${name}}`)]];
  const photo = (width) => ["photo.png", "image/png", [...png(width, 20)]];
  await together(photo(40), letter("one"), photo(50), photo(60));
  await becomes("their sizes", () => sizes(tab), [[40, 20], [50, 20], [60, 20]]);
  await tab.press("⌘a", "Backspace");
  await together(letter("one"), photo(40), letter("two"));
  await tab.answer("Don’t Save");
  await tab.shows("one");
  assert.deepEqual([await tab.title(), await sizes(tab)], ["one – WriteThen", []]);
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
  // Playwright's WebKit for Linux has text only for a page that asks, as the menu does.
  const types = () => tab.page.evaluate(async () => (await navigator.clipboard.read())[0].types);
  if (WEBKIT && !(await types()).includes("image/png")) return;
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

pageTest("a picture's file is pasted, and not the name that the Finder puts beside it", async (tab) => {
  const paste = (text, name) => tab.page.evaluate(([text, name, bytes]) => {
    const data = new DataTransfer();
    data.setData("text/plain", text);
    data.items.add(new File([new Uint8Array(bytes)], name, { type: "image/png" }));
    document.activeElement.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }));
  }, [text, name, [...png(40, 20)]]);
  await paste("Caf\u00e9.png", "Cafe\u0301.png");
  await becomes("the picture", () => sizes(tab), [[40, 20]]);
  assert.equal((await tab.text()).includes("png"), false);
  // Word has a picture of the text beside it.
  await paste("A caption", "image.png");
  await tab.shows("A caption");
  assert.deepEqual(await sizes(tab), [[40, 20]]);
});

pageTest("a picture copied in Safari is pasted, and not where it comes from", async (tab) => {
  const paste = (text, address) => tab.page.evaluate(([text, address, bytes]) => {
    const data = new DataTransfer();
    data.setData("text/plain", text);
    data.setData("text/uri-list", address);
    data.items.add(new File([new Uint8Array(bytes)], "image.png", { type: "image/png" }));
    document.activeElement.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }));
  }, [text, address, [...png(40, 20)]]);
  await paste("https://example.org/a tulip.png", "https://example.org/a%20tulip.png");
  await becomes("the picture", () => sizes(tab), [[40, 20]]);
  assert.equal((await tab.text()).includes("example"), false);
  await paste("A tulip", "https://example.org/a%20tulip.png");
  await tab.shows("A tulip");
  assert.deepEqual(await sizes(tab), [[40, 20]]);
});

/** The PNG files in RTF, each with its width and height and the pixels to the metre. */
const pngsIn = (rtf) => [...rtf.matchAll(/\\shppict\{\\pict\\pngblip[^\n]*\n([0-9a-f\n]+)\}\}\{\\nonshppict\{\\pict\\macpict/g)].map(([, hex]) => {
  const bytes = Buffer.from(hex.replaceAll("\n", ""), "hex");
  assert.equal(bytes.toString("latin1", 37, 41), "pHYs");
  return [16, 20, 41, 45].map((at) => bytes.readUInt32BE(at));
});

pageTest("a picture copied alone is one for other programs", async (tab, open) => {
  const ids = async (t) => (await t.view()).lines.flatMap((line) => line.pieces).filter((p) => p.graphic).map((p) => p.graphic.id);
  // The page puts the picture there right after the text: read between the two, the clipboard "has changed".
  const system = () => tab.page.evaluate(async () => {
    const [item] = await navigator.clipboard.read();
    const image = item.types.includes("image/png") ? await createImageBitmap(await item.getType("image/png")) : null;
    const html = item.types.includes("text/html") ? await (await item.getType("text/html")).text() : "";
    return [image?.width, image?.height, html.match(/<img[^>]* width="[^"]*" height="[^"]*"/)?.[0].replace(/src="[^"]*"/, "src")];
  }).catch((error) => {
    if (!`${error}`.includes("Clipboard data has changed")) throw error;
  });
  // Playwright's WebKit for Linux tells a page of no picture there.
  const there = [...(WEBKIT && process.platform === "linux" ? [undefined, undefined] : [936, 100]), '<img src width="624" height="66.66666666666667"'];
  await tab.page.evaluate(() => {
    const { write } = navigator.clipboard;
    navigator.clipboard.write = (items) => (window.put = write.call(navigator.clipboard, items).then(() => items[0].types, String));
  });
  // Twice as many pixels as points, of which it loses none.
  await tab.choose("#insert-file", "wide.png", png(936, 100));
  await becomes("its size", () => sizes(tab), [[468, 50]]);
  await tab.press("⌘a", "⌘c");
  await becomes("the browser takes it", () => tab.page.evaluate(() => window.put), ["image/png", "text/html"]);
  await becomes("the clipboard", system, there);
  const rtf = await tab.page.evaluate(() => writethen.session.text("clipboard_text", 1));
  assert.deepEqual(pngsIn(rtf), [[936, 100, 5669, 5669]], "144 pixels an inch");

  await tab.press("ArrowRight", "Enter", "⌘v");
  await becomes("pasted it is the same picture", () => ids(tab), [1, 1]);
  await tab.press("Enter");
  await tab.menu("Edit", "Paste");
  await becomes("and from the menu", () => ids(tab), [1, 1, 1]);
  const other = await open();
  await other.press("⌘v");
  await becomes("in another tab", () => sizes(other), [[468, 50]]);

  // With text it is in the RTF only; Undo Copy, in Classic, gives the picture back.
  await tab.page.bringToFront();
  await tab.look("Classic");
  await tab.press("⌘a", "⌘c");
  await becomes("text beside it", () => tab.page.evaluate(() => navigator.clipboard.readText()), "\n\n");
  await tab.menu("Edit", "Undo Copy");
  await becomes("the picture again", system, there);
});

pageTest("Insert Horizontal Line…", async (tab) => {
  await tab.type("above");
  await tab.menu("Format", "Insert Horizontal Line…");
  await tab.dialog.getByLabel("Line 21", { exact: true }).click();
  await tab.dialog.getByLabel("Fill 6", { exact: true }).click();
  await tab.answer("OK");
  await becomes("a line as wide as the text", async () => (await sizes(tab)).map(([width]) => width), [468]);
  assert.equal(await tab.undoes(), "Undo Insert");
  await tab.type("below");
  const lines = await tab.lines();
  assert.deepEqual([lines[0], lines.at(-1), lines.length], ["above", "below", 3]);
});

pageTest("RTF has pictures as PNG files, those with text sharper than the screen", async (tab) => {
  await tab.choose("#insert-file", "words", pict(160, 80, [0x0d, ...words(24)], says(30, 10, "HHHHHH")));
  await becomes("its size", () => sizes(tab), [[160, 80]]);
  await tab.type("a caption");
  await tab.menu("File", "Save As…");
  await tab.dialog.getByRole("radio", { name: "RTF", exact: true }).check();
  const { content } = await tab.saved(() => tab.answer("Save"));
  assert.deepEqual(pngsIn(content.toString("latin1")), [[640, 320, 11339, 11339]]);
});

pageTest("the text of a picture is drawn, between what is under and over it", async (tab) => {
  // Two texts of 24 points; the first half erased behind its first letter, the second on black, turned.
  const operations = [0x0d, ...words(24), ...says(30, 10, "HHHHHH"), 0x32, ...words(8, 30, 34, 160),
    ...says(70, 10, "HHHHHH"), 0x33, ...words(48, 0, 76, 160)];
  await tab.choose("#insert-file", "words", pict(160, 80, operations));
  await becomes("its size", () => sizes(tab), [[160, 80]]);
  const [at] = await pictures(tab);
  const parts = async () => {
    const of = [[8, 10, 20, 24], [32, 10, 100, 24], [135, 50, 20, 20], [10, 52, 60, 18]];
    const inks = await Promise.all(of.map(([x, y, width, height]) => ink(tab, at.x + x, at.y + y, width, height)));
    return inks.map((n) => (n === 0 ? "white" : n === 1 ? "black" : "text"));
  };
  await becomes("what is drawn", parts, ["text", "white", "black", "text"]);
  assert(await ink(tab, at.x + 10, at.y + 52, 60, 18) > 0.4, "white letters on black");
  // As large as the picture is made.
  await tab.page.mouse.dblclick(...await place(tab, at.x + 140, at.y + 40));
  await becomes("it is chosen", async () => (await tab.view()).chosen?.handles.length, 3);
  const corner = await place(tab, at.x + 156, at.y + 76);
  await tab.drag(corner, [corner[0] + 160, corner[1] + 80]);
  await becomes("its new size", () => sizes(tab), [[320, 160]]);
  const [large] = await pictures(tab);
  await becomes("the letter erased, and the one that is left", async () => [await ink(tab, large.x + 64, large.y + 20, 200, 48),
    await ink(tab, large.x + 16, large.y + 20, 40, 44) > 0.1], [0, true]);
});

pageTest("a photograph of QuickTime's in a picture", async (tab) => {
  const jpeg = await tab.page.evaluate(async () => {
    const canvas = Object.assign(document.createElement("canvas"), { width: 80, height: 60 });
    const c = canvas.getContext("2d");
    c.fillStyle = "#f00";
    c.fillRect(0, 0, 80, 60);
    c.fillStyle = "#fff";
    c.fillRect(40, 0, 40, 60);
    const blob = await new Promise((resolve) => canvas.toBlob(resolve, "image/jpeg", 0.95));
    return [...new Uint8Array(await blob.arrayBuffer())];
  });
  await tab.choose("#insert-file", "photo", quicktime("jpeg", jpeg));
  await becomes("its size", () => sizes(tab), [[120, 100]]);
  const [at] = await pictures(tab);
  const near = async (x, y, wanted) => (await colour(tab, at.x + x, at.y + y)).split(",").every((n, i) => Math.abs(n - wanted[i]) < 12);
  await becomes("its left half", () => near(10, 50, [255, 0, 0]), true);
  assert(await near(70, 30, [255, 255, 255]) && await near(70, 50, [255, 255, 255]), "its right half, without the words");
  // Of another codec: the words.
  await tab.press("⌘a");
  await tab.choose("#insert-file", "photo", quicktime("smc ", [0]));
  await becomes("the words", async () => (await ink(tab, at.x + 5, at.y + 20, 60, 22)) > 0.1, true);
  assert(!await near(10, 50, [255, 0, 0]));
});
