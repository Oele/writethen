// The clipboard between Safari and other programs: what each of them gets. And the accents of a key that is held.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { serve } from "./server.mjs";
import { begin } from "./page-hands.mjs";

const { site, there, mouse, keys, picture, step, click, press, menu, text, open, anew, finish, pause, script, run, quit } = await begin();
run("defaults", ["write", "-g", "ApplePressAndHoldEnabled", "-bool", "true"]);
const info = () => { try { return script("clipboard info"); } catch (error) { return error.message; } };
const pieces = () => there(() => window.writethen.view.lines.flatMap((l) => l.pieces.map((p) => [p.text ?? "picture", p.font, p.size, p.style, p.color])));
const front = async (program) => { run("open", ["-a", program]); await pause(1500); };
/** Pastes in TextEdit, in a new document with formats, and gives what is there then. */
const inTextEdit = async (keysThen = ["cmd+v"]) => {
  rmSync("/tmp/paper.rtf", { force: true });
  run("textutil", ["-convert", "rtf", "-stdin", "-output", "/tmp/paper.rtf"], { input: "." });
  run("open", ["-a", "TextEdit", "/tmp/paper.rtf"]);
  await pause(3000);
  await keys("cmd+a", ...keysThen);
  await pause(1500);
  await keys("cmd+s");
  await pause(1500);
  picture("textedit");
  await keys("cmd+w");
  await pause(700);
  return run("textutil", ["-convert", "html", "-stdout", "/tmp/paper.rtf"]).replace(/[\s\S]*<body>/, "").replace(/\s+/g, " ").slice(0, 1200);
};
await quit();
await step("the page", () => open());
await step("accents: e is held, then 2", async () => {
  await mouse("hold 14 1200");
  await pause(400);
  picture("accents");
  await keys("2");
  await pause(500);
  return text();
});
await step("accents: a is held, then the third with the arrows", async () => {
  await mouse("text x", "hold 0 1200");
  await pause(400);
  await keys("Right", "Right", "Right", "Return");
  await pause(500);
  return text();
});
await step("accents: o is held, then Escape, and typed on", async () => {
  await mouse("hold 31 1200");
  await pause(400);
  await keys("Escape");
  await mouse("text z");
  await pause(500);
  return text();
});
await step("accents, chosen in place of what was selected", async () => {
  await keys("cmd+a");
  await mouse("hold 14 1200");
  await pause(400);
  await keys("3");
  await pause(500);
  return text();
});
await step("Undo then", async () => { await keys("cmd+z"); await pause(400); return text(); });
await step("⌘C, to TextEdit", async () => {
  await anew(0);
  await mouse("text Plain ");
  await keys("cmd+b");
  await mouse("text bold é € ");
  await keys("cmd+b", "cmd+i");
  await mouse("text italic");
  await keys("cmd+i", "Return");
  await mouse("text Second line");
  await keys("cmd+a", "cmd+c");
  await pause(700);
  return { info: info(), there: await inTextEdit() };
});
await step("the same, where the page gives HTML too", async () => {
  await front("Safari");
  await there(() => document.getElementById("keys").addEventListener("copy", (e) => e.clipboardData.setData("text/html", '<p style="font: 14pt Geneva">Plain <b>bold é €</b> <i>italic</i></p><p>Second line</p>')));
  await keys("cmd+a", "cmd+c");
  await pause(700);
  return { info: info(), html: run("pbpaste", ["-Prefer", "html"]).slice(0, 600), there: await inTextEdit() };
});
writeFileSync("/tmp/letter.rtf", String.raw`{\rtf1\ansi\ansicpg1252{\fonttbl\f0\fswiss Helvetica;\f1\froman Times-Roman;}\pard\f0\fs28 From \b heavy\b0  and \i slanted\i0 , \f1\fs48 large\f0\fs28 \par Second\par}`);
await step("from TextEdit, by ⌘V", async () => {
  run("open", ["-a", "TextEdit", "/tmp/letter.rtf"]);
  await pause(3000);
  await keys("cmd+a", "cmd+c", "cmd+w");
  await pause(500);
  const had = info();
  await front("Safari");
  await anew(0);
  await keys("cmd+v");
  await pause(1500);
  return { had, given: await there(() => window.pasted), pieces: await pieces() };
});
await step("the same by the menu", async () => {
  await anew(0);
  await menu("Edit", "Paste");
  await pause(1500);
  picture("asks");
  await press("body", undefined).catch(() => {});
  await pause(500);
  return { pieces: await pieces() };
});
await step("the menu, and Safari's own Paste pressed", async () => {
  await front("Safari");
  await anew(0);
  await menu("Edit", "Paste");
  await pause(1200);
  await mouse("move 700 400", "wait 200");
  picture("asks again");
  const at = await there(() => heard.filter(([, type]) => type === "pointerdown").at(-1));
  await click(at[3] + 25, at[4] + 12);
  await pause(1500);
  return { pieces: await pieces() };
});
mkdirSync("other", { recursive: true });
writeFileSync("other/index.html", '<!doctype html><meta charset="utf-8"><title>Elsewhere</title><h1>A heading</h1><p>Text with <b>bold</b>, a <a href="https://example.org/">link</a> and é</p><table><tr><td>a<td>b</table>');
const other = await serve("other", { silent: true });
await step("from another page in Safari", async () => {
  await keys("cmd+t");
  await pause(700);
  await keys("cmd+l");
  await mouse(`text ${other.address}`);
  await keys("Return");
  await pause(2000);
  await click(600, 600).catch(() => {});
  await keys("cmd+a", "cmd+c");
  await pause(500);
  const had = info();
  await keys("cmd+w");
  await pause(1000);
  await anew(0);
  await keys("cmd+v");
  await pause(1500);
  return { had, given: await there(() => window.pasted), pieces: await pieces() };
});
await step("a picture and text from TextEdit (RTFD)", async () => {
  run("bash", ["-c", "rm -rf /tmp/pic.rtfd && mkdir /tmp/pic.rtfd && screencapture -x -R 0,0,60,40 /tmp/pic.rtfd/shot.png && printf '%s' '{\\rtf1\\ansi{\\fonttbl\\f0\\fswiss Helvetica;}\\f0\\fs28 Before {{\\NeXTGraphic shot.png \\width1200 \\height800 }\\u-4 \\u172 ?} after}' > /tmp/pic.rtfd/TXT.rtf"]);
  run("open", ["-a", "TextEdit", "/tmp/pic.rtfd"]);
  await pause(3000);
  picture("rtfd");
  await keys("cmd+a", "cmd+c", "cmd+w");
  await pause(500);
  const had = info();
  await front("Safari");
  await anew(0);
  await keys("cmd+v");
  await pause(1500);
  return { had, given: await there(() => window.pasted), pieces: await pieces() };
});
await step("files copied in the Finder", async () => {
  run("bash", ["-c", "screencapture -x -R 0,0,60,40 /tmp/shot1.png"]);
  script('set the clipboard to (POSIX file "/tmp/shot1.png")');
  await anew(0);
  await keys("cmd+v");
  await pause(1500);
  return { had: info(), given: await there(() => window.pasted), pieces: await pieces() };
});
await step("a picture alone, copied from the page", async () => {
  await keys("cmd+a", "cmd+c");
  await pause(1200);
  return { info: info(), there: await inTextEdit() };
});
await step("text and a picture, to TextEdit", async () => {
  await front("Safari");
  await keys("Right");
  await mouse("text beside it");
  await keys("cmd+a", "cmd+c");
  await pause(1200);
  return { info: info(), there: await inTextEdit() };
});
await step("Copy by the menu, to TextEdit", async () => {
  await front("Safari");
  await anew(0);
  await keys("cmd+b");
  await mouse("text heavy");
  await keys("cmd+b", "cmd+a");
  run("pbcopy", [], { input: "nothing" });
  await menu("Edit", "Copy");
  await pause(700);
  return { info: info(), there: await inTextEdit() };
});
await finish();
