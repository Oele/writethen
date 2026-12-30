// Typing in a long document in Safari with real keys: from the key to the next picture. Then the trackpad's swipe from page to
// page in the history, a second window of the same page, and the page as an app in the Dock as far as the menus go.
import { spawn } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { begin } from "./page-hands.mjs";

const { there, mouse, keys, picture, step, menu, text, open, anew, finish, pause, script, quit, press, click, toScreen, run } = await begin();
await quit();
await step("the page", () => open());
for (const lines of [40, 4000]) await step(`${lines} lines: from a key to the next picture, in milliseconds`, async () => {
  await there((lines) => {
    const { session, act } = window.writethen;
    act((s) => { s.say("key", "alt+a"); s.say("key", "BackSpace"); s.say("set_clipboard_text", Array.from({ length: lines }, (_, k) => `Line ${k} of the letter that goes on for a while, so that it takes most of the width of the page`).join("\n")); s.say("key", "alt+v"); });
    window.took ??= (addEventListener("keydown", (e) => { const from = performance.now(); const late = from - e.timeStamp; requestAnimationFrame(() => { const drawn = performance.now(); setTimeout(() => took.push([late, drawn - from, performance.now() - from].map((n) => Math.round(n)))); }); }, true), []);
    took.splice(0);
  }, lines);
  await pause(3000);
  await keys("cmd+Up");
  await pause(1500);
  await there(() => took.splice(0));
  await mouse("text The quick brown fox jumps over the lazy dog and on");
  await pause(3000);
  const took = await there(() => took.splice(0));
  const of = (n) => took.map((t) => t[n]).sort((a, b) => a - b);
  return { keys: took.length, pages: await there(() => window.writethen.session.json("count_json")).catch(() => ""), late: [of(0)[took.length >> 1], of(0).at(-1)], frame: [of(1)[took.length >> 1], of(1).at(-1)], all: [of(2)[took.length >> 1], of(2).at(-1)] };
});
await step("Return in the middle", async () => { await keys("cmd+Up", "Down", "Down", "Return", "Return"); await pause(1500); return there(() => took.splice(0)); });
await step("Safari's own Edit menu: Undo", async () => {
  await anew(0);
  await mouse("text one");
  await pause(500);
  const said = script('tell application "System Events" to tell process "Safari" to click (first menu item of menu 1 of menu bar item "Edit" of menu bar 1 whose name begins with "Undo")');
  await pause(1000);
  return { said, text: await text() };
});
await step("and Redo", async () => {
  const said = script('tell application "System Events" to tell process "Safari" to get {name, enabled} of (first menu item of menu 1 of menu bar item "Edit" of menu bar 1 whose name begins with "Redo")');
  return said;
});
await step("Safari's own Edit menu: Select All, Cut and Paste", async () => {
  await anew(0);
  await mouse("text some words");
  const said = [];
  for (const name of ["Select All", "Cut", "Paste", "Paste"]) {
    script(`tell application "System Events" to tell process "Safari" to click menu item "${name}" of menu 1 of menu bar item "Edit" of menu bar 1`);
    await pause(900);
    said.push([name, await text()]);
  }
  return said;
});
await step("dictation, emoji and what else the Edit menu has", () => script('tell application "System Events" to tell process "Safari" to get name of every menu item of menu 1 of menu bar item "Edit" of menu bar 1'));
await step("⌘+ and ⌘- , and the browser's own size", async () => { await keys("cmd+=", "cmd+="); await pause(700); const said = await there(() => [window.writethen.pages.zoom, devicePixelRatio, innerWidth]); await keys("cmd+0"); return said; });
await step("files dropped from another program", async () => {
  await anew(0);
  await mouse("text From a ");
  await keys("cmd+b");
  await mouse("text file");
  rmSync("/tmp/drop", { recursive: true, force: true });
  mkdirSync("/tmp/drop");
  const bytes = (what) => there((what) => { let s = ""; const { session } = window.writethen; for (const b of what === "docx" ? session.copy("docx").copy : session.save()) s += String.fromCharCode(b); return btoa(s); }, what);
  for (const what of ["wn", "docx"]) writeFileSync(`/tmp/drop/dropped.${what}`, Buffer.from(await bytes(what), "base64"));
  run("screencapture", ["-x", "-R", "0,0,300,150", "/tmp/drop/shot.png"]);
  run("swiftc", ["-O", "dragged.swift", "-o", "/tmp/dragged"], { timeout: 240_000 });
  await anew(0);
  const names = ["shot.png", "dropped.wn", "dropped.docx"];
  const source = spawn("/tmp/dragged", ["1700", "200", ...names.map((name) => `/tmp/drop/${name}`)]);
  let ended = "";
  source.stdout.on("data", (text) => (ended += text));
  await pause(2500);
  const said = [];
  for (const [n, name] of names.entries()) {
    await anew(0); // with nothing to ask about
    const to = await toScreen([500, 300]);
    await mouse(`move 1740 ${240 + 90 * n}`, "wait 300", "down", "wait 200", `drag ${to[0] + 60} ${to[1] + 40} 25`, "wait 700", `drag ${to[0]} ${to[1]} 10`, "wait 500");
    picture(`over ${name}`);
    await mouse("up");
    await pause(2500);
    said.push([name, ended.trim(), await there(() => ({ title: document.title, dialog: document.querySelector("#dialog[open]")?.textContent, pieces: window.writethen.view.lines.flatMap((l) => l.pieces.map((p) => [p.text, p.style])) }))]);
    ended = "";
    picture(`dropped ${name}`);
    if (await there(() => document.getElementById("dialog").open)) {
      const names = await there(() => [...document.querySelectorAll("#dialog .buttons button")].map((b) => b.textContent.trim()));
      script('tell application "Safari" to activate'); // the first press would only do that
      await pause(500);
      await press("#dialog .buttons button", names.find((n) => /^Don/.test(n)) ?? "OK");
      await pause(1500);
      said.push([names, await there(() => [document.title, window.writethen.view.lines.flatMap((l) => l.pieces.map((p) => [p.text, p.style]))])]);
    }
    await pause(500);
  }
  source.kill();
  return said;
});
await step("the window made small", async () => {
  script('tell application "System Events" to tell process "Safari" to set size of window 1 to {600, 440}');
  await pause(1500);
  return there(() => [innerWidth, innerHeight, document.getElementById("desk").getBoundingClientRect().height]);
});
await finish();
