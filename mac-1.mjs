// The mouse and the keys: scroll bars, choosing, the right button, accents, and the clipboard with other programs.
import { begin } from "./page-hands.mjs";

const look = process.argv[2] ?? "Always";
import { execFileSync } from "node:child_process";
execFileSync("defaults", ["write", "-g", "AppleShowScrollBars", "-string", look]);
execFileSync("defaults", ["write", "-g", "ApplePressAndHoldEnabled", "-bool", "true"]);
const { site, there, mouse, keys, picture, step, toScreen, click, press, menu, drag, text, word, open, anew, selected, finish, becomes, pause, script, run, windows, quit } = await begin({ chosen: false });

await quit();
await step("first visit", async () => {
  await open();
  return there(() => `${navigator.userAgent} dpr ${devicePixelRatio} screen ${screen.width} ${screen.height}, window ${screenX} ${screenY} ${outerWidth} ${outerHeight}`);
});
console.log(windows());
await step("the look is chosen", async () => { await press("#dialog .buttons button.default"); await pause(500); });
await step("typing", async () => {
  await mouse("text Dear Ann, it’s €5 – “quoted” ");
  await keys("Return");
  await pause(300);
  return text();
});
await step("the dead key ⌥e e", async () => { await keys("opt+e", "e", "opt+n", "n", "opt+u", "opt+u", "Space"); await pause(300); return text(); });
await step("a long press on e, and 2", async () => {
  await mouse("hold 14 1500");
  picture("accents");
  await keys("2");
  await pause(500);
  return text();
});
await step("a long press on e, and a click on the third", async () => {
  await mouse("hold 14 1500");
  await pause(300);
  await keys("Right", "Right", "Return");
  await pause(500);
  return text();
});
const bar = () => there(() => { const d = document.getElementById("desk"); const { right, top, bottom } = d.getBoundingClientRect(); return { width: d.offsetWidth - d.clientWidth, high: d.offsetHeight - d.clientHeight, right, top, bottom, scrolled: d.scrollTop, of: d.scrollHeight }; });
await step("scroll bar by the mouse", async () => {
  await anew(150);
  await there(() => (document.getElementById("desk").scrollTop = 0));
  await pause(500);
  const b = await bar();
  await drag([b.right - Math.max(b.width, 8) / 2, b.top + 20], [b.right - Math.max(b.width, 8) / 2, b.top + 220], { hold: 200 });
  const after = await bar();
  return { before: b, after: after.scrolled, focus: await there(() => document.activeElement.id) };
});
await step("and typing goes on after it", async () => { await mouse("text Q"); await pause(400); return (await text()).slice(-60); });
await step("a click in the scroll bar's track", async () => {
  await there(() => (document.getElementById("desk").scrollTop = 0));
  await pause(300);
  const b = await bar();
  await click(b.right - Math.max(b.width, 8) / 2, b.bottom - 40);
  await pause(600);
  return (await bar()).scrolled;
});
await step("the wheel", async () => {
  const b = await bar();
  await mouse(`move ${(await toScreen([400, b.top + 200])).join(" ")}`, "wheel -5", "wheel -5");
  await pause(500);
  const wheel = (await bar()).scrolled;
  await mouse("swipe -300 15");
  await pause(800);
  return { from: b.scrolled, wheel, swiped: (await bar()).scrolled };
});
await step("⌘ and the wheel zooms", async () => { await mouse("flags cmd", "wheel 1", "wheel 1", "wheel 1", "flags"); await pause(700); return there(() => window.writethen.pages.zoom); });
await step("⌘0", async () => { await keys("cmd+0"); await pause(300); return there(() => window.writethen.pages.zoom); });
await step("choosing with the mouse, across lines", async () => {
  await there(() => (document.getElementById("desk").scrollTop = 0));
  await pause(300);
  await drag(await word("Line 3 "), await word("Line 6 "));
  return selected();
});
await step("choosing to below the window, held there", async () => {
  const b = await bar();
  await there(() => (document.getElementById("desk").scrollTop = 0));
  await pause(300);
  const [x, y] = await word("Line 3 ");
  await drag([x, y], [x + 60, b.bottom + 3], { hold: 1500 });
  return { ...(await selected()), scrolled: (await bar()).scrolled };
});
await step("choosing to outside of Safari's window, let go there", async () => {
  await there(() => (document.getElementById("desk").scrollTop = 0));
  await pause(300);
  const [a, b] = await toScreen(await word("Line 3 "));
  const [left, wide] = await there(() => [screenX, outerWidth]);
  const out = left > 60 ? left - 40 : left + wide + 30;
  await mouse(`move ${a} ${b}`, "down", `drag ${out} ${b + 60} 14`);
  await pause(500);
  await mouse("up");
  await mouse(`move ${a} ${b + 90}`, `move ${a + 30} ${b + 120}`);
  await pause(300);
  return selected();
});
await step("a double click, and a triple one", async () => {
  await click(...(await word("letter")), 2);
  const two = await selected();
  await pause(700);
  await click(...(await word("letter")), 3);
  return { two, three: await selected() };
});
await step("the right button on a chosen word", async () => {
  await click(...(await word("letter")), 2);
  await mouse(`right ${(await toScreen(await word("letter"))).join(" ")}`);
  await pause(700);
  picture("context");
  return there(() => ({ context: !document.getElementById("context").hidden, items: [...document.querySelectorAll("#context button")].map((b) => b.textContent) }));
});
const info = () => { try { return script("clipboard info"); } catch (error) { return error.message; } };
await step("Copy from it", async () => {
  run("pbcopy", [], { input: "nothing" });
  await press("#context button", "Copy");
  await pause(700);
  picture("copied");
  return { text: run("pbpaste", []), info: info() };
});
await step("⌘C with formats", async () => {
  await anew(0);
  await mouse("text Plain ");
  await keys("cmd+b");
  await mouse("text bold é € ");
  await keys("cmd+b", "cmd+i");
  await mouse("text italic");
  await keys("cmd+i", "cmd+a", "cmd+c");
  await pause(700);
  return { info: info(), rtf: run("pbpaste", ["-Prefer", "rtf"]).slice(0, 900) };
});
await step("pasted in TextEdit", async () => {
  run("open", ["-a", "TextEdit"]);
  await pause(4000);
  script('tell application "TextEdit" to make new document');
  await pause(1500);
  script('tell application "TextEdit" to activate');
  await pause(500);
  await keys("cmd+v");
  await pause(1500);
  picture("textedit");
  return script('tell application "TextEdit" to get {font, size, characters} of every attribute run of text of front document');
});
await step("a text with formats from TextEdit", async () => {
  await keys("cmd+a", "Delete");
  await mouse("text From elsewhere ");
  await keys("cmd+b");
  await mouse("text heavy");
  await keys("cmd+b", "cmd+a", "cmd+c");
  await pause(700);
  script('tell application "Safari" to activate');
  await pause(1200);
  await anew(0);
  await keys("cmd+v");
  await pause(1200);
  return { info: info(), pieces: await there(() => window.writethen.view.lines.flatMap((l) => l.pieces.map((p) => [p.text, p.font, p.size, p.style]))) };
});
await step("the same by the menu", async () => {
  await menu("Edit", "Paste");
  await pause(1500);
  picture("paste asks");
  await keys("Escape");
  await pause(500);
  return text();
});
await step("a picture of the screen, pasted", async () => {
  run("screencapture", ["-x", "-c", "-R", "0,0,200,100"]);
  await pause(500);
  await keys("cmd+a", "cmd+v");
  await pause(1500);
  return { info: info(), pictures: await there(() => window.writethen.view.lines.flatMap((l) => l.pieces).filter((p) => p.graphic).length) };
});
await step("Find with ⌘F, and typing in its field", async () => {
  await anew(30);
  await keys("cmd+f");
  await pause(500);
  await mouse("text Line 20");
  await keys("Return");
  await pause(600);
  return { ...(await selected()), focus: await there(() => document.activeElement.id || document.activeElement.name || document.activeElement.localName) };
});
await finish();
