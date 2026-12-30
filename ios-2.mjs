// Dialogs, files, tabs that go and come back, and the panels, by finger.
import { begin } from "./phone-hands.mjs";
import { serve } from "./server.mjs";
import { mkdirSync, writeFileSync } from "node:fs";

const [device = "iPhone 17", system, language] = process.argv.slice(2);
const { site, there, hands, picture, step, text, tap, drag, press, menu, keysOf, keyboard, word, fill, ready, open, scrollTo, finish, becomes, pause, go, clip, clipped, find, agree, hide, touch } = await begin(device, { system, language });
mkdirSync("other", { recursive: true });
writeFileSync("other/index.html", "<!doctype html><title>Elsewhere</title><p>Elsewhere");
const other = await serve("other", { silent: true });
const labels = async (kind = "button") => (await hands("find", { label: "", like: true, kind })).map((e) => e.label);
const tree = async () => (await hands("tree")).split("\n").filter((line) => /Button|StaticText|Alert|Sheet|TextField/.test(line)).map((line) => line.trim().replace(/0x[0-9a-f]+, /, "").replace(/\{\{([^}]*)\}, \{([^}]*)\}\}/, "($1 $2)")).slice(0, 60).join("\n     ");

await step("the page", open);
await step("Page Setup by finger, a number typed", async () => {
  await menu("File", "Page Setup…");
  await pause(700);
  picture("page setup");
  await press("#dialog input.number");
  await pause(1500);
  return { keyboard: await keyboard(), dialog: await there(() => { const { left, top, right, bottom } = document.getElementById("dialog").getBoundingClientRect(); return [left, top, right, bottom].map(Math.round); }), field: await there(() => [document.activeElement.className, document.activeElement.value]) };
});
await step("a field low in it, and the dialog scrolled by finger", async () => {
  await press("#dialog .buttons button", "Cancel").catch(() => {});
  await menu("File", "Page Setup…");
  await pause(700);
  const box = () => there(() => { const d = document.getElementById("dialog"); const { top, bottom } = d.getBoundingClientRect(); const f = document.activeElement.getBoundingClientRect(); return { top, bottom, scrolled: d.scrollTop, of: d.scrollHeight, field: [document.activeElement.localName, f.top, f.bottom], seen: [visualViewport.offsetTop, visualViewport.height, scrollY] }; });
  const first = await box();
  await drag([200, 500], [200, 200]);
  await pause(1500);
  const scrolled = await box();
  picture("dialog scrolled");
  const low = await there(() => { const all = [...document.querySelectorAll("#dialog input.number:enabled")]; const { x, y, width, height } = all.at(-1).getBoundingClientRect(); return [x + width / 2, y + height / 2]; });
  await tap(...low);
  await pause(2000);
  picture("low field");
  return { first, scrolled, typing: await box() };
});
await step("Cancel", async () => { await press("#dialog .buttons button", "Cancel"); await pause(1000); return keyboard(); });
await step("Space Between Paragraphs", async () => { await menu("Format", "Space Between Paragraphs…"); await pause(700); picture("space"); await press("#dialog .buttons button", "Cancel"); await pause(500); });
await step("Color", async () => { await menu("Style", "Color…"); await pause(700); picture("colour"); await press("#dialog .swatches button:nth-child(10)"); await pause(500); });
await step("Preferences", async () => { await menu("File", "WriteThen Preferences…"); await pause(700); picture("preferences"); await press("#dialog .buttons button", "Cancel"); await pause(500); });
await step("the Font menu, scrolled with a finger", async () => {
  await press("#menus .menu > button", "Font");
  await pause(700);
  const box = () => there(() => { const l = document.querySelector("#menus .open .items"); if (!l) return null; const { left, top, right, bottom } = l.getBoundingClientRect(); return { left, top, right, bottom, scrolled: l.scrollTop, of: l.scrollHeight }; });
  const b = await box();
  const c = b.of > b.bottom - b.top ? (await drag([b.left + 60, b.bottom - 60], [b.left + 60, b.top + 60]), await pause(1200), await box()) : null;
  return { b, c };
});
await step("the Style menu, the same", async () => {
  if (await there(() => !!document.querySelector("#menus .open"))) await press("#menus .menu.open > button");
  await press("#menus .menu > button", "Style");
  await pause(700);
  const box = () => there(() => { const l = document.querySelector("#menus .open .items"); if (!l) return null; const { left, top, right, bottom } = l.getBoundingClientRect(); return { left, top, right, bottom, scrolled: l.scrollTop, of: l.scrollHeight }; });
  const b = await box();
  await drag([b.left + 60, b.bottom - 80], [b.left + 60, b.top + 80]);
  await pause(1200);
  const c = await box();
  picture("style scrolled");
  return { b, c };
});
await step("a press beside the menu shuts it", async () => {
  await there(() => (window.before = window.writethen.session.text("export", 0).length));
  const at = await there(() => { const { left, right, bottom } = document.getElementById("desk").getBoundingClientRect(); const o = document.querySelector("#menus .open .items").getBoundingClientRect(); return o.right + 40 < right ? [o.right + 20, bottom - 200] : [o.left > 30 ? o.left - 15 : right - 5, bottom - 200]; });
  await tap(...at);
  await pause(500);
  return there(() => !document.querySelector("#menus .open"));
});
await step("the ruler's pop-up for spacing", async () => {
  await press("#ruler select");
  await pause(1500);
  picture("pop-up");
  const seen = await hands("find", { label: "Fixed" });
  if (seen.length) { const [x, y, wide, high] = seen.at(-1).at; await hands("tap", { x: x + wide / 2, y: y + high / 2 }); }
  await pause(1000);
  return { seen, now: await there(() => window.writethen.session.json("format_json").ruler.fixed) };
});
await step("a margin dragged with a finger", async () => {
  const at = await there(() => { const { x, y, width, height } = document.querySelectorAll("#ruler .handle")[0].getBoundingClientRect(); return [x + width / 2, y + height / 2]; });
  await drag(at, [at[0] + 60, at[1]], { for: 0.1, speed: 150 });
  await pause(700);
  return there(() => { const { left, first, right } = window.writethen.session.json("format_json").ruler; return { left, first, right, handles: [...document.querySelectorAll("#ruler .handle")].map((h) => h.getAttribute("aria-label")) }; });
});
await step("a tab from its well", async () => {
  const [from, to] = await there(() => { const a = document.querySelector("#ruler .well").getBoundingClientRect(); const b = document.querySelector("#ruler .scale").getBoundingClientRect(); return [[a.x + a.width / 2, a.y + a.height / 2], [b.x + 230, b.y + 12]]; });
  await drag(from, to, { for: 0.1, speed: 200 });
  await pause(700);
  return there(() => window.writethen.session.json("format_json").ruler.tabs);
});
await step("Find", async () => {
  await fill(60);
  await scrollTo(0);
  await menu("Edit", "Find/Replace…");
  await pause(1500);
  picture("find");
  await press("#find input");
  await pause(1200);
  await keysOf("ine");
  picture("typed");
  const field = await there(() => document.activeElement.value);
  const [key] = await hands("find", { kind: "key", label: "Return" });
  await hands("tap", { x: key.at[0] + key.at[2] / 2, y: key.at[1] + key.at[3] / 2 });
  await pause(1500);
  picture("found");
  const said = await agree();
  return { field, keyboard: await keyboard(), said, found: await there(() => [document.querySelector("#find input").value, document.getElementById("keys").selectionStart, document.getElementById("keys").selectionEnd]) };
});
await step("Find shut", async () => { await press("#find .close"); await pause(700); });
await step("Print Preview", async () => {
  await agree();
  await menu("File", "Print Preview");
  await pause(1500);
  picture("preview");
  const at = await there(() => { const { x, y, width, height } = document.querySelector("#preview canvas").getBoundingClientRect(); return [x + width / 2, y + height / 3]; });
  await tap(...at);
  await pause(1000);
  picture("preview larger");
  await press("#preview button", "Done");
  await pause(700);
});
await step("Print", async () => {
  await agree();
  await menu("File", "Print…");
  await pause(6000);
  picture("print");
  const said = await tree();
  await touch("Cancel", { kind: "button" });
  await pause(1500);
  picture("print shut");
  return said;
});
await step("Save As", async () => {
  await agree();
  await menu("File", "Save As…");
  await pause(1500);
  picture("save as");
  await press("#dialog input:not([type=radio])");
  await pause(1500);
  picture("save as, a name typed");
  await press("#dialog .buttons button", "Save");
  await pause(3000);
  picture("saving");
  const said = await tree();
  const done = await touch("Download", { kind: "button" });
  await pause(3000);
  picture("saved");
  return { said, done, title: await there(() => document.title) };
});
await step("Open…, from the files", async () => {
  await agree();
  await menu("File", "Open…");
  await pause(2500);
  picture("open");
  const said = await tree();
  const chosen = await touch("Choose File", { like: true });
  await pause(4000);
  picture("files");
  return { said, chosen, files: await tree() };
});
await step("the file there", async () => {
  const said = [];
  for (const label of ["Untitled", "Downloads", "Untitled"]) {
    said.push([label, await touch(label, { like: true })]);
    await pause(2000);
    picture(`file ${label}`);
    if (await there(() => document.title).then((t) => !t.startsWith("•") && t.includes("Untitled.wn")).catch(() => false)) break;
  }
  await touch("Open", { kind: "button" });
  await pause(2000);
  return { said, title: await there(() => document.title).catch((e) => e.message), tree: await tree() };
});
await step("another tab, and back, with what is not saved", async () => {
  await hands("end app");
  await open();
  await tap(150, 300);
  await pause(1000);
  await keysOf("kept");
  await pause(4500);
  go(other.address);
  await pause(3000);
  picture("elsewhere");
  go(site.address);
  await pause(4000);
  await ready();
  picture("again");
  return { dialog: await there(() => document.querySelector("#dialog[open]")?.textContent), text: await text() };
});
await step("Safari is ended while something was typed just now", async () => {
  if (await there(() => document.getElementById("dialog").open)) await press("#dialog .buttons button", "OK");
  await pause(500);
  await tap(150, 300);
  await pause(1000);
  await keysOf("soon");
  await hands("home");
  await pause(1500);
  await hands("end app");
  await pause(1000);
  await hands("open");
  await pause(5000);
  await ready(30_000);
  await pause(1500);
  return { dialog: await there(() => document.querySelector("#dialog[open]")?.textContent), text: await text() };
});
await step("Classic", async () => {
  if (await there(() => document.getElementById("dialog").open)) await press("#dialog .buttons button", "OK");
  await press("#pop-ups .menu:last-child > button");
  await pause(500);
  picture("pop-up of the looks");
  await press("#pop-ups .open .items button", "Classic");
  await pause(1500);
  await tap(200, 400);
  await pause(1500);
});
await step("the guide", async () => {
  await menu("Help", "WriteThen Guide");
  await pause(4000);
  picture("guide");
});
await finish();
