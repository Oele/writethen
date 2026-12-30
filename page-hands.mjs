// What a hand on a Mac does with the page: places on the page as places on the screen.
import { becomes, pause, serve, state, wordAt } from "./server.mjs";
import { mac, run, script } from "./mac.mjs";
import { stepper } from "./steps.mjs";
import { mkdirSync } from "node:fs";

export async function begin(options = {}) {
  mkdirSync("out", { recursive: true });
  const site = await serve("web", { chosen: true, ...options });
  const hand = await mac("out");
  const { there } = site;
  const { mouse, keys, picture } = hand;
  const { step, ended } = stepper({ there, state, picture });
  const toScreen = ([x, y]) => there((x, y) => [Math.round(screenX + x), Math.round(screenY + outerHeight - innerHeight + y)], x, y);
  const middle = (selector, label) => there((selector, label) => {
    const e = [...document.querySelectorAll(selector)].find((e) => !label || (e.querySelector("span") ?? e).textContent.trim() === label);
    if (!e) return null;
    const { x, y, width, height } = e.getBoundingClientRect();
    return width ? [x + width / 2, y + height / 2] : null;
  }, selector, label);
  const click = async (x, y, count = 1) => {
    const [a, b] = await toScreen([x, y]);
    await mouse(`move ${a} ${b}`);
    // As a hand does it: with nothing between them Safari takes the end of one press and the start of the next for none.
    for (let k = 1; k <= count; k++) await mouse(`down ${k}`, "wait 60", `up ${k}`, "wait 70");
    await pause(150);
  };
  const press = async (selector, label) => click(...(await becomes(label ?? selector, () => middle(selector, label), (at) => at !== null)));
  const menu = async (title, item) => {
    await press("#menus .menu > button", title);
    await pause(250);
    const [x, y] = await becomes(item, () => middle("#menus .open .items button", item), (at) => at !== null);
    // Down first: another menu opens where the mouse goes over its title.
    const [across] = await middle("#menus .open > button");
    const [a, b] = await toScreen([across, y]);
    await mouse(`move ${a} ${b}`);
    await click(x, y);
  };
  const drag = async (from, to, { steps = 14, hold = 0 } = {}) => {
    const [[a, b], [c, d]] = [await toScreen(from), await toScreen(to)];
    await mouse(`move ${a} ${b}`, "down", `drag ${c} ${d} ${steps}`);
    if (hold) await pause(hold);
    await mouse("up");
    await pause(200);
  };
  const text = () => there(() => window.writethen.session.text("export", 0));
  const word = (wanted) => there(wordAt, wanted);
  const ready = (patience = 60_000) => becomes("the page", () => there(() => !!window.writethen).catch(() => false), true, patience);
  const open = async (address = site.address) => {
    run("open", ["-a", "Safari", address]);
    await pause(3000);
    await ready();
    try { script('tell application "Safari" to activate'); } catch (error) { console.log(error.message.slice(0, 300)); }
    await pause(1500);
  };
  const anew = async (lines = 0) => {
    await there((lines) => window.writethen.act((s) => {
      s.say("key", "alt+a");
      s.say("key", "BackSpace");
      for (let n = 1; n <= lines; n++) s.say("type", `Line ${n} of the letter that goes on\r`);
    }), lines);
    await pause(300);
  };
  const selected = () => there(() => { const { session } = window.writethen; const c = session.json("count_json"); return c; });
  const finish = async () => {
    console.log(site.told.join("\n"));
    ended();
    await hand.quit();
    hand.end();
    process.exit(0);
  };
  return { site, there, ...hand, step, toScreen, middle, click, press, menu, drag, text, word, ready, open, anew, selected, finish, becomes, pause, script, run };
}
