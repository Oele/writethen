// The page as an app on the Home Screen: put there by Safari, typed in, saved, opened again, left and come back to. And how
// long a letter takes in a long document.
import { begin } from "./phone-hands.mjs";

const [device = "iPhone 17", system] = process.argv.slice(2);
const { site, there, hands, picture, step, text, tap, press, menu, keysOf, open, finish, becomes, pause, ready, fill, on, go } = await begin(device, { system });
const BOARD = "com.apple.springboard", APP = "com.apple.webapp";
const lines = (tree) => tree.split("\n").filter((line) => /Button|StaticText|Alert|Sheet|TextField|Cell|Icon/.test(line) && !/label: ''/.test(line)).map((line) => line.trim().replace(/0x[0-9a-f]+, /, "").replace(/\{\{([^}]*)\}, \{([^}]*)\}\}/, "($1 $2)")).slice(0, 50).join("\n     ");
const tree = async (app) => lines(await hands("tree", app ? { app } : {}));
/** Touches what has a label, by its place. */
const at = async (label, more = {}) => {
  const [one] = await hands("find", { label, ...more });
  if (!one) return `no ${label}`;
  const [x, y, wide, high] = one.at;
  await hands("tap", { x: x + wide / 2, y: y + high / 2, ...(more.app ? { app: more.app } : {}) });
  return one;
};
const shown = async () => ({ focus: await there(() => document.activeElement.id || document.activeElement.localName), mode: await there(() => [matchMedia("(display-mode: standalone)").matches, navigator.standalone]), window: await there(() => [innerWidth, innerHeight, visualViewport.height]) });

/** Touches WriteThen's icon, on whichever of the screens it is. */
const icons = async () => {
  for (let n = 0; n < 4; n++) {
    const [one] = await hands("find", { label: "WriteThen", app: BOARD });
    if (one && one.at[0] >= 0 && one.at[0] < 390) return at("WriteThen", { app: BOARD });
    await hands("drag", { x: 340, y: 500, toX: 60, toY: 500, for: 0.02, speed: 900, app: BOARD });
    await pause(1200);
  }
  return "no icon";
};
await step("the page", open);
await step("a long document: from a letter to the next picture", async () => {
  await tap(200, 300);
  await pause(1200);
  await fill(1200);
  await there(() => {
    window.took = [];
    document.getElementById("keys").addEventListener("beforeinput", () => { const from = performance.now(); requestAnimationFrame(() => setTimeout(() => took.push(Math.round((performance.now() - from) * 10) / 10))); }, true);
  });
  await keysOf("some words here");
  await pause(500);
  return there(() => ({ pages: window.writethen.view.page_count ?? window.writethen.view.pages?.length, took: window.took }));
});
const first = async (labels, more = {}) => { for (const label of labels) { const one = await at(label, more); if (typeof one !== "string") return [label, one]; } return `none of ${labels}`; };
await step("Share", async () => {
  const said = [await first(["Hide keyboard", "done", "Done"])];
  await pause(1500);
  said.push(await first(["Page Menu", "PageFormatMenuButton", "MoreMenuButton", "More"]));
  await pause(2000);
  picture("the page's menu");
  const there = await tree();
  said.push(await first(["Share", "Share…"]));
  await pause(2500);
  picture("share");
  return { said, there, tree: await tree() };
});
await step("Add to Home Screen", async () => {
  const said = [];
  for (let n = 0; n < 4; n++) {
    said.push(await first(["Add to Home Screen"]));
    if (typeof said.at(-1) !== "string") break;
    said.push(await first(["View More", "More", "Edit Actions…"]));
    if (typeof said.at(-1) === "string") await hands("drag", { x: 200, y: 700, toX: 200, toY: 300, for: 0.05, speed: 500 });
    await pause(1500);
    picture(`share further ${n}`);
  }
  await pause(2500);
  picture("add");
  const asked = await tree();
  const added = await first(["Add"], { kind: "button" });
  await pause(3000);
  picture("added");
  return { said, asked, added };
});
await step("opened from there", async () => {
  picture("home"); // Safari has gone there itself.
  const icon = await icons();
  await pause(6000);
  picture("app");
  await ready(90_000);
  await pause(1500);
  return { icon, ...(await shown()) };
});
// iOS 27 blurs what is under the clock's edge of a page on the Home Screen, here the menus: what keeps it from that.
const WAYS = {
  "as it is": "", "the header is sticky": "header { position: sticky; top: 0; z-index: 6 }",
  "something fixed behind it": "body::before { content: ''; position: fixed; inset: 0 0 auto; height: 33px; z-index: -1; background: #f4f4f2 }",
  "something fixed before it": "body::before { content: ''; position: fixed; inset: 0 0 auto; height: 4px; z-index: 9; background: #f4f4f2 }",
  "no scrolling of the root": "html, body { overflow: hidden }", "the root has its colour": "html { background: #f4f4f2 }",
  "the root contains": "html { overscroll-behavior: contain }", "as it is once more": "",
};
for (const [name, way] of Object.entries(WAYS)) await step(`the edge: ${name}`, async () => {
  await there((way) => { document.getElementById("way")?.remove(); document.head.append(Object.assign(document.createElement("style"), { id: "way", textContent: way })); }, way);
  await pause(1800);
});
await there(() => document.getElementById("way").remove()).catch(() => {});
await step("typed there", async () => {
  const [x, y] = await there(() => { const { left, right, top } = document.getElementById("desk").getBoundingClientRect(); return [(left + right) / 2, top + 130]; });
  await hands("tap", { x, y: y + 62, app: APP });
  await pause(1500);
  for (const key of "home") await hands("touch", { kind: "key", label: key, app: APP });
  await pause(500);
  return { text: await text(), ...(await shown()) };
});
await step("typed, left at once and ended, and opened again", async () => {
  const [x, y] = await there(() => { const { left, right, top } = document.getElementById("desk").getBoundingClientRect(); return [(left + right) / 2, top + 130]; });
  await hands("tap", { x, y: y + 62, app: APP });
  await pause(1200);
  for (const key of "last") await hands("touch", { kind: "key", label: key, app: APP });
  await hands("home");
  await pause(2500);
  await hands("end app", { app: APP });
  await pause(1500);
  await icons();
  await pause(6000);
  await ready(90_000);
  await pause(1500);
  return { dialog: await there(() => document.querySelector("#dialog[open]")?.textContent), text: await text() };
});
await step("saved there", async () => {
  const button = (label, all) => there((label, all) => { const e = [...document.querySelectorAll(all)].find((e) => (e.querySelector("span") ?? e).textContent.trim() === label); const { x, y, width, height } = e.getBoundingClientRect(); return [x + width / 2, y + height / 2]; }, label, all);
  const [, web] = await hands("web", { app: APP });
  const touch = async (label, all) => { const [x, y] = await button(label, all); await hands("tap", { x, y: y + (web || 62), app: APP }); await pause(900); };
  await touch("File", "#menus .menu > button");
  await touch("Save As…", "#menus .open .items button");
  picture("save as");
  await touch("Save", "#dialog .buttons button");
  await pause(3000);
  picture("saved");
  return { tree: await tree(APP), title: await there(() => document.title).catch((e) => e.message) };
});
await step("and back in it", async () => {
  const said = [];
  for (const label of ["Done", "Close", "Cancel", "Back"]) { const one = await at(label, { app: APP }); if (typeof one !== "string") { said.push(one); break; } }
  await pause(2000);
  picture("back");
  return { said, text: await text().catch((e) => e.message) };
});
await finish();
