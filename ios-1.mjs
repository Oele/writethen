// First look: the first visit, typing with the keys on the screen, tapping, scrolling, choosing, pinching, turning.
import { mkdirSync } from "node:fs";
import { becomes, pause, serve, state, wordAt } from "./server.mjs";
import { phone } from "./sim.mjs";
import { stepper } from "./steps.mjs";

const [device = "iPhone 17", system] = process.argv.slice(2);
const OUT = "out";
mkdirSync(OUT, { recursive: true });
const site = await serve("web", { chosen: false });
const sim = await phone(device, OUT, { system });
const { hands, picture } = sim;
const { there } = site;
const { step, ended } = stepper({ there, state, picture });
const text = () => there(() => window.writethen.session.text("export", 0));

await hands("open");
sim.go(site.address);
let web;
await step("first visit", async () => {
  await becomes("the page", () => there(() => !!window.writethen).catch(() => false), true, 60_000);
  await pause(2000);
  web = await hands("web");
  console.log(`   web view ${web}, ${await there(() => `${navigator.userAgent} ${navigator.platform} dpr ${devicePixelRatio}`)}`);
});
console.log(await hands("tree"));

/** Where the page's 0, 0 is on the screen: a touch says so. */
let zero = [0, 0];
const find = async () => {
  await there(() => heard.splice(0));
  const at = [web[0] + web[2] / 2, web[1] + web[3] * 0.45];
  await hands("tap", { x: at[0], y: at[1] });
  const down = await there(() => heard.find(([, type]) => type === "pointerdown"));
  if (!down) throw new Error("no touch was heard");
  zero = [at[0] - down[3], at[1] - down[4]];
  return zero;
};
const on = (x, y) => ({ x: x + zero[0], y: y + zero[1] });
const tap = (x, y, more = {}) => hands("tap", { ...on(x, y), ...more });
const middle = (selector, label) => there((selector, label) => {
  const e = [...document.querySelectorAll(selector)].find((e) => !label || (e.querySelector("span") ?? e).textContent.trim() === label);
  if (!e) return null;
  const { x, y, width, height } = e.getBoundingClientRect();
  return [x + width / 2, y + height / 2];
}, selector, label);
const press = async (selector, label) => {
  const at = await becomes(label ?? selector, () => middle(selector, label), (at) => at !== null);
  await tap(...at);
};
const menu = async (title, item) => {
  await press("#menus .menu > button", title);
  await pause(500);
  picture(`menu ${title}`);
  await press("#menus .open .items button", item);
};
const keysOf = async (word) => { for (const key of word) await hands("touch", { kind: "key", label: key === " " ? "space" : key }); };
/** Where a word of the text is on the page. */
const word = (wanted) => there(wordAt, wanted);

await step("where the page is", find);
await step("the look is chosen", async () => {
  await press("#dialog .buttons button.default");
  await pause(1500);
  return { keyboard: await hands("keyboard") };
});
await step("a tap in the text brings the keyboard", async () => {
  const [x, y] = await there(() => { const { left, top } = document.getElementById("desk").getBoundingClientRect(); return [left + 150, top + 150]; });
  await tap(x, y);
  await pause(2000);
  return { keyboard: await hands("keyboard") };
});
await step("typing with the keys on the screen", async () => {
  await keysOf("hello world");
  await pause(500);
  return text();
});
console.log(await hands("tree"));
await step("delete and return", async () => {
  for (const key of ["delete", "delete", "Return", "a", "b"]) await hands("touch", { kind: "key", label: key });
  await pause(500);
  return text();
});
await step("an accent by a long press", async () => {
  await hands("touch", { kind: "key", label: "e", for: 1.2 });
  picture("accents");
  await pause(500);
  return text();
});
await step("many lines, typed to below the keyboard", async () => {
  await there(() => window.writethen.act((s) => { for (let n = 1; n <= 12; n++) s.say("type", `Line ${n} of the letter that goes on\r`); }));
  await pause(1000);
  await keysOf("xy");
  await pause(1000);
  return text();
});
await step("many more lines", async () => {
  await there(() => window.writethen.act((s) => { for (let n = 13; n <= 120; n++) s.say("type", `Line ${n} of the letter that goes on\r`); }));
  await pause(1000);
  await keysOf("z");
  await pause(1000);
});
await step("scrolling up with a finger, slowly", async () => {
  const [x, y] = await there(() => { const { left, top } = document.getElementById("desk").getBoundingClientRect(); return [left + 150, top + 80]; });
  await hands("drag", { ...on(x, y), toX: x + zero[0], toY: y + zero[1] + 250, for: 0.02, speed: 500 });
  await pause(1500);
});
await step("to the top, and pulled further", async () => {
  await there(() => (document.getElementById("desk").scrollTop = 0, window.stays = true));
  const [x, y] = await there(() => { const { left, top } = document.getElementById("desk").getBoundingClientRect(); return [left + 150, top + 60]; });
  await hands("drag", { ...on(x, y), toX: x + zero[0], toY: y + zero[1] + 420, for: 0.02, speed: 700 });
  picture("pulled");
  await pause(4000);
  await becomes("the page", () => there(() => !!window.writethen).catch(() => false), true, 30_000);
  return `the page ${(await there(() => !!window.stays)) ? "stayed" : "was LOADED ANEW"}`;
});
await step("a tap on a word", async () => {
  const at = await word("letter");
  await tap(...at);
  await pause(1000);
  return at;
});
await step("a double tap on a word", async () => {
  await tap(...(await word("letter")), { count: 2 });
  await pause(1000);
  return there(() => window.writethen.session.json("count_json"));
});
await step("a long press on a word", async () => {
  const [x, y] = await word("goes");
  await hands("press", { ...on(x, y), for: 1.2 });
  await pause(1000);
});
await step("choosing with a finger across", async () => {
  const [x, y] = await word("letter");
  await hands("drag", { ...on(x, y), toX: x + zero[0] + 100, toY: y + zero[1] + 2, for: 0.02, speed: 200 });
  await pause(1000);
  return there(() => window.writethen.session.json("count_json"));
});
await step("the menu Style, Bold", async () => {
  await menu("Style", "Bold");
  await pause(700);
});
await step("copy by the menu", async () => {
  sim.clip("nothing");
  await menu("Edit", "Copy");
  await pause(1500);
  return sim.clipped();
});
await step("paste by the menu", async () => {
  await tap(...(await word("Line 3")));
  await menu("Edit", "Paste");
  await pause(1500);
  picture("asks");
  const asked = await hands("touch", { label: "Paste", kind: "button", wait: 2 });
  await pause(1500);
  return { asked, text: (await text()).slice(0, 160) };
});
await step("pinch", async () => {
  await hands("pinch", { scale: 2, speed: 1.5 });
  await pause(1000);
});
await step("pinch back", async () => {
  await hands("pinch", { scale: 0.4, speed: -1.5 });
  await pause(1000);
});
await step("turned", async () => {
  await hands("turn", { label: "left" });
  await pause(3000);
  web = await hands("web");
  return web;
});
await step("turned back", async () => {
  await hands("turn", { label: "portrait" });
  await pause(3000);
});
await step("reload with what is not saved", async () => {
  await there(() => window.writethen.act((s) => s.say("type", "FRESH")));
  await pause(300);
  await there(() => void setTimeout(() => location.reload(), 50));
  await pause(3000);
  picture("reloading");
  await becomes("the page", () => there(() => !!window.writethen).catch(() => false), true, 30_000);
  await pause(1500);
  return `FRESH ${(await text()).includes("FRESH") ? "is there" : "is LOST"}`;
});
console.log(site.told.join("\n"));
ended();
await sim.end();
await site.close();
process.exit(0);
