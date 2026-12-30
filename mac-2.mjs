// Files, tabs that go and come back, a private window, printing, and Dutch.
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { serve } from "./server.mjs";
import { begin } from "./page-hands.mjs";

const { site, there, mouse, keys, picture, step, toScreen, click, press, menu, drag, text, word, ready, open, anew, selected, finish, becomes, pause, script, run, windows, quit } = await begin();
const DOWNLOADS = `${homedir()}/Downloads`;
const safe = (f) => { try { return f(); } catch (error) { return `(${error.message.replace(/\s+/g, " ").slice(-300)})`; } };
/** Presses a button that Safari or another program shows, anywhere in its windows. */
const button = (name, program = "Safari") => safe(() => script(`with timeout of 40 seconds
  tell application "System Events" to tell process "${program}"
    repeat with one in windows
      set parts to entire contents of (contents of one)
      repeat with part in parts
        try
          if role of part is "AXButton" and name of part is "${name}" then
            click part
            return "pressed ${name}"
          end if
        end try
      end repeat
    end repeat
    return "no ${name}"
  end tell
end timeout`));
const address = async (to) => { await keys("cmd+l"); await pause(300); await mouse(`text ${to}`); await keys("Return"); };
const other = await serve("other", { silent: true });
const quiet = await serve("web", { chosen: true, silent: true });
// A page elsewhere.
mkdirSync("other", { recursive: true });
run("bash", ["-c", "echo '<!doctype html><title>Elsewhere</title><p>Elsewhere' > other/index.html"]);

await quit();
await step("the page", async () => { await open(); });
const caret = () => there(() => { const k = document.getElementById("keys"); return [k.selectionStart, k.selectionEnd, k.value.length, document.activeElement.id]; });
await step("the insertion point after dialogs", async () => {
  await mouse("text Some words here");
  const said = [["typed", await caret()]];
  for (const [title, item, answer] of [["File", "Page Setup…", "Escape"], ["File", "Page Setup…", "Return"], ["Format", "Insert Table…", "Escape"], ["File", "Save As…", "Escape"], ["File", "WriteThen Preferences…", "Return"]]) {
    await menu(title, item);
    await pause(700);
    await keys(answer);
    await pause(700);
    said.push([item, answer, await caret()]);
  }
  await menu("File", "Save As…");
  await pause(500);
  await mouse("text nought");
  await keys("Escape");
  await pause(700);
  said.push(["typed in Save As, and Escape", await caret()]);
  await anew(0);
  return said;
});
const save = async (name, kind) => {
  await menu("File", "Save As…");
  await pause(400);
  if (kind) await press("#dialog label", kind);
  await pause(200);
  await there(() => document.querySelector("#dialog input:not([type=radio])").select());
  await mouse(`text ${name}`);
  await keys("Return");
  await pause(2500);
};
await step("saved as .wn: Safari asks", async () => {
  await mouse("text A letter with ");
  await keys("cmd+b");
  await mouse("text bold é");
  await save("one");
  picture("asks");
  const asked = safe(() => windows());
  const allowed = button("Allow");
  await pause(3000);
  return { asked, allowed, files: readdirSync(DOWNLOADS), title: await there(() => document.title) };
});
for (const [name, kind] of [["two", "Word (.docx)"], ["three", "RTF"], ["four", "Text"], ["five", "WriteNow 2.2"]]) await step(`saved as ${kind}`, async () => {
  await save(name, kind);
  return { files: readdirSync(DOWNLOADS), title: await there(() => document.title) };
});
await step("the kinds of the files", async () => readdirSync(DOWNLOADS).filter((n) => !n.startsWith(".")).map((n) => `${n} ${statSync(`${DOWNLOADS}/${n}`).size} ${safe(() => run("file", ["-b", `${DOWNLOADS}/${n}`]).trim())} ${safe(() => run("xattr", [`${DOWNLOADS}/${n}`]).trim().replace(/\n/g, " "))} ${safe(() => run("mdls", ["-raw", "-name", "kMDItemContentType", `${DOWNLOADS}/${n}`]))}`));
await step("Word's and RTF by another program", async () => ["two.docx", "three.rtf"].map((n) => safe(() => run("textutil", ["-convert", "html", "-stdout", `${DOWNLOADS}/${n}`]).replace(/\s+/g, " ").slice(-300))));
for (const name of ["one.wn", "two.docx", "three.rtf"]) await step(`opened by Safari's panel: ${name}`, async () => {
  await menu("File", "New");
  await pause(700);
  if (await there(() => document.getElementById("dialog").open)) await press("#dialog .buttons button", "Don’t Save");
  await pause(500);
  await menu("File", "Open…");
  await pause(3000);
  if (name === "one.wn") picture("panel");
  await keys("cmd+shift+g");
  await pause(1500);
  await mouse(`text ${DOWNLOADS}/${name}`);
  await pause(1000);
  await keys("Return");
  await pause(1500);
  await keys("Return");
  await pause(2000);
  return { title: await there(() => document.title), pieces: await there(() => window.writethen.view.lines.flatMap((l) => l.pieces.map((p) => [p.text, p.style]))) };
});
await step("a file dropped from the Finder", async () => {
  run("bash", ["-c", `rm -rf /tmp/drop && mkdir /tmp/drop && cp "${DOWNLOADS}/one.wn" /tmp/drop/dropped.wn && screencapture -x -R 0,0,300,150 /tmp/drop/shot.png`]);
  script('tell application "Safari" to set bounds of front window to {0, 40, 760, 760}');
  script('tell application "Finder"', "activate", 'set w to make new Finder window to (POSIX file "/tmp/drop" as alias)', "set bounds of w to {770, 60, 1020, 500}", "set current view of w to icon view", "set toolbar visible of w to false", "set arrangement of icon view options of w to not arranged", "end tell");
  await pause(2500);
  // The middle of an icon counts from the window's, below its title.
  const where = (name) => {
    const n = name === "shot.png" ? 0 : 1;
    return safe(() => script('tell application "Finder"', `set position of item "${name}" of front window to {${100}, ${90 + 140 * n}}`, "set b to bounds of front window", `return ((item 1 of b) + 100) & " " & ((item 2 of b) + ${90 + 140 * n + 28}) as text`, "end tell").trim());
  };
  const said = [];
  for (const name of ["shot.png", "dropped.wn"]) {
    script('tell application "Finder" to activate');
    await pause(700);
    const at = where(name).replaceAll(",", " ").replace(/\s+/g, " ");
    said.push(`${name} at ${at}`);
    await pause(700);
    picture(`finder ${name}`);
    if (!/^\d+ \d+$/.test(at)) continue;
    const to = await toScreen([300, 300]);
    await mouse(`move ${at}`, "wait 300", "down", "wait 500", `drag ${to[0] + 60} ${to[1] + 40} 25`, "wait 700", `drag ${to[0]} ${to[1]} 10`, "wait 500");
    picture(`over ${name}`);
    await mouse("up");
    await pause(2500);
    said.push(await there(() => ({ title: document.title, dialog: document.querySelector("#dialog[open]")?.textContent, text: window.writethen.session.text("export", 0).slice(0, 80), pictures: window.writethen.view.lines.flatMap((l) => l.pieces).filter((p) => p.graphic).length })));
    if (await there(() => document.getElementById("dialog").open)) await press("#dialog .buttons button", "Don’t Save");
    await pause(1000);
  }
  script('tell application "Safari" to activate');
  await pause(1000);
  return said;
});
await step("⌘R with what is not saved: Safari asks", async () => {
  await anew(0);
  await click(300, 400);
  await mouse("text Not saved 1");
  await pause(500);
  await keys("cmd+r");
  await pause(2000);
  picture("reload asks");
  return safe(() => windows());
});
await step("and the page is left", async () => {
  await keys("Return");
  await pause(3000);
  picture("after it");
  await ready();
  await pause(1500);
  return { dialog: await there(() => document.querySelector("#dialog[open]")?.textContent), text: await text() };
});
await step("to elsewhere and back, with what is not saved", async () => {
  if (await there(() => document.getElementById("dialog").open)) await keys("Return");
  await anew(0);
  await click(300, 400);
  await mouse("text Not saved 2");
  await pause(4500);
  await address(other.address);
  await pause(2000);
  picture("leaving asks");
  await keys("Return");
  await pause(2500);
  picture("elsewhere");
  await keys("cmd+[");
  await pause(3000);
  await ready();
  await pause(1500);
  picture("and back");
  return { dialog: await there(() => document.querySelector("#dialog[open]")?.textContent), text: await text() };
});
await step("typing goes on there", async () => {
  if (await there(() => document.getElementById("dialog").open)) await keys("Return");
  await mouse("text and on");
  await pause(500);
  return text();
});
await step("to elsewhere and back, with what was saved", async () => {
  await save("six");
  await address(other.address);
  await pause(2500);
  await keys("cmd+[");
  await pause(3000);
  await ready();
  await pause(1000);
  await mouse("text more");
  await pause(500);
  return { title: await there(() => document.title), text: await text() };
});
await step("a page that nothing asks: to elsewhere and back, with what was not saved and what was", async () => {
  await keys("cmd+t");
  await pause(1000);
  await address(quiet.address);
  await pause(4000);
  await mouse("text Quiet");
  await pause(4500);
  await address(other.address);
  await pause(1500);
  await keys("Return");
  await pause(2500);
  await keys("cmd+[");
  await pause(3000);
  picture("quiet back");
  await mouse("text and on");
  await pause(1000);
  picture("quiet typed on");
  await address(other.address);
  await pause(1500);
  await keys("Escape");
  await pause(1500);
  picture("quiet stays");
  await address(quiet.address + "guide/");
  await pause(1500);
  await keys("Return");
  await pause(3000);
  picture("quiet guide");
  await keys("cmd+[");
  await pause(3000);
  picture("quiet back from the guide");
  await keys("cmd+w");
  await pause(1000);
  await keys("Return");
  await pause(1000);
  return quiet.told;
});
await step("the tab is closed with what is not saved, and opened again", async () => {
  await pause(4000);
  await keys("cmd+t");
  await pause(1500);
  await keys("cmd+shift+[");
  await pause(1000);
  await keys("cmd+w");
  await pause(2000);
  picture("closing asks");
  const asked = safe(() => windows());
  await keys("Return");
  await pause(2000);
  await keys("cmd+shift+t");
  await pause(4000);
  picture("opened again");
  await ready();
  await pause(1500);
  return { asked, dialog: await there(() => document.querySelector("#dialog[open]")?.textContent), text: await text() };
});
await step("Safari is quit with what is not saved, and started", async () => {
  if (await there(() => document.getElementById("dialog").open)) await keys("Return");
  await mouse("text Not saved 3");
  await pause(4500);
  await keys("cmd+q");
  await pause(3000);
  picture("quitting");
  const asked = safe(() => windows());
  await keys("Return");
  await pause(3000);
  await quit();
  await open();
  await pause(1500);
  picture("started again");
  return { asked, dialog: await there(() => document.querySelector("#dialog[open]")?.textContent), text: await text() };
});
await step("Print by the menu", async () => {
  if (await there(() => document.getElementById("dialog").open)) await keys("Return");
  await anew(60);
  await menu("File", "Print…");
  await pause(6000);
  picture("print");
  await keys("Escape");
  await pause(1500);
  return there(() => document.getElementById("print").childElementCount);
});
await step("Print by ⌘P", async () => {
  await keys("cmd+p");
  await pause(6000);
  picture("print by key");
  const asked = safe(() => windows()).slice(0, 1500);
  await keys("Escape");
  await pause(1000);
  return asked;
});
await step("a private window", async () => {
  await keys("cmd+shift+n");
  await pause(3000);
  await address(site.address);
  await pause(4000);
  await ready();
  await mouse("text Private");
  await pause(4500);
  picture("private");
  return { text: await text(), locks: await there(async () => (await navigator.locks?.query())?.held.length ?? "none"), worker: await there(() => !!navigator.serviceWorker), database: await there(() => new Promise((r) => { try { const q = indexedDB.open("writethen", 1); q.onsuccess = () => { const all = q.result.transaction("copies").objectStore("copies").getAll(); all.onsuccess = () => r(all.result.length); all.onerror = () => r("error"); }; q.onerror = () => r(String(q.error)); } catch (e) { r(String(e)); } })) };
});
await step("private: reloaded", async () => {
  await keys("cmd+r");
  await pause(2000);
  await keys("Return");
  await pause(4000);
  await ready();
  await pause(1000);
  return { dialog: await there(() => document.querySelector("#dialog[open]")?.textContent), text: await text() };
});
await step("in Dutch", async () => {
  await quit();
  run("defaults", ["write", "com.apple.Safari", "AppleLanguages", "-array", "nl-NL", "en-US"]);
  await open();
  await pause(1500);
  const { languages, dialog } = await there(() => ({ languages: navigator.languages, dialog: document.querySelector("#dialog[open]")?.textContent }));
  if (dialog) await keys("Return");
  await press("#menus .menu > button");
  await pause(500);
  picture("Dutch");
  await keys("Escape");
  return { languages, dialog, lang: await there(() => document.documentElement.lang), menus: await there(() => [...document.querySelectorAll("#menus .menu > button")].map((b) => b.textContent)), told: safe(() => run("defaults", ["read", "com.apple.Safari", "AppleLanguages"])) };
});
await finish();
