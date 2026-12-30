// What a finger does with the page on an iPhone or iPad: places on the page as places on the screen.
import { mkdirSync } from "node:fs";
import { becomes, pause, serve, state, wordAt } from "./server.mjs";
import { phone } from "./sim.mjs";
import { stepper } from "./steps.mjs";

export async function begin(device, options = {}) {
  const out = process.env.OUT ?? "out";
  mkdirSync(out, { recursive: true });
  const site = await serve("web", { chosen: true, ...options });
  const sim = await phone(device, out, options);
  const { hands, picture } = sim;
  const { there } = site;
  // A page that does not answer: what Safari says of it. Twice one went by itself, with no touch before it.
  const why = async (f, ...args) => {
    try { return await there(f, ...args); } catch (error) {
      if (f === state && !options.silent) try { console.log(`   Safari's log: ${sim.log()}`); } catch { /* there is none */ }
      throw error;
    }
  };
  const { step, ended } = stepper({ there: why, state, picture });
  const text = () => there(() => window.writethen.session.text("export", 0));
  const zero = [0, 0];
  // The keyboard moves what is seen of the page, and two fingers make it larger. Where a page is scrolled up for the keyboard, the places of its elements know of that, and offsetTop says it once more.
  const seen = () => there(() => [visualViewport.pageLeft - scrollX, visualViewport.pageTop - scrollY, visualViewport.scale]);
  const on = async (x, y) => { const [left, top, scale] = await seen(); return { x: (x - left) * scale + zero[0], y: (y - top) * scale + zero[1] }; };
  const tap = async (x, y, more = {}) => hands("tap", { ...(await on(x, y)), ...more });
  const drag = async (from, to, more = {}) => {
    const [a, b] = [await on(...from), await on(...to)];
    return hands("drag", { ...a, toX: b.x, toY: b.y, for: 0.02, speed: 400, ...more });
  };
  const middle = (selector, label) => there((selector, label) => {
    const e = [...document.querySelectorAll(selector)].find((e) => !label || (e.querySelector("span") ?? e).textContent.trim() === label);
    if (!e) return null;
    const list = e.closest(".items"); // a menu that is longer than its room
    if (list) {
      const [a, b] = [e, list].map((x) => x.getBoundingClientRect());
      if (a.bottom > b.bottom || a.top < b.top) list.scrollTop += (a.top + a.bottom - b.top - b.bottom) / 2;
    }
    if (e.closest("#dialog")) e.scrollIntoView({ block: "nearest" });
    const { x, y, width, height } = e.getBoundingClientRect();
    return width ? [x + width / 2, y + height / 2] : null;
  }, selector, label);
  /** Where the page's 0, 0 is on the screen: a touch in the ruler's grey says so. */
  const find = async () => {
    const [left, top, wide, high] = await hands("web");
    const at = [left + wide / 2, top + high * 0.45];
    await there(() => heard.splice(0));
    await hands("tap", { x: at[0], y: at[1] });
    const down = await there(() => heard.find(([, type]) => type === "pointerdown"));
    if (!down) throw new Error("no touch was heard");
    const [x, y, scale] = await seen();
    [zero[0], zero[1]] = [at[0] - (down[3] - x) * scale, at[1] - (down[4] - y) * scale];
    return { web: [left, top, wide, high], zero };
  };
  const press = async (selector, label) => tap(...(await becomes(label ?? selector, () => middle(selector, label), (at) => at !== null)));
  const menu = async (title, item) => {
    await press("#menus .menu > button", title);
    await pause(500);
    if (!item) return;
    await press("#menus .open .items button", item);
    await pause(500);
  };
  const NAMES = { " ": "space", ".": "." };
  const keysOf = async (word) => { for (const key of word) await hands("touch", { kind: "key", label: NAMES[key] ?? key }); };
  const keyboard = () => hands("keyboard");
  const word = (wanted) => there(wordAt, wanted);
  const fill = async (lines) => {
    await there((lines) => window.writethen.act((s) => {
      s.say("key", "alt+a");
      s.say("key", "BackSpace");
      for (let n = 1; n <= lines; n++) s.say("type", `Line ${n} of the letter that goes on\r`);
    }), lines);
    await pause(300);
  };
  const ready = (patience = 60_000) => becomes("the page", () => there(() => !!window.writethen).catch(() => false), true, patience);
  /** Touches what has a label by its place, as the hand can get stuck in touching an element; null if there is nothing. */
  const touch = async (label, { wait = 2, ...more } = {}) => {
    for (const end = Date.now() + wait * 1000; ;) {
      const [one] = await hands("find", { label, ...more });
      if (one) {
        const [x, y, wide, high] = one.at;
        await hands("tap", { x: x + wide / 2, y: y + high / 2 });
        return one;
      }
      if (Date.now() > end) return null;
      await pause(300);
    }
  };
  /** The key that takes the keyboard away, by its place: the hand gets stuck in looking for it. */
  const hide = async () => {
    if (!(await keyboard()).length) return "it was away";
    for (const label of ["Hide keyboard", "done", "Done"]) {
      const [one] = await hands("find", { label });
      if (!one) continue;
      const [x, y, wide, high] = one.at;
      await hands("tap", { x: x + wide / 2, y: y + high / 2 });
      await pause(1500);
      return label;
    }
    return "no key to hide it";
  };
  /** The dialog that is there says OK, such as the one about what was brought back. */
  const agree = async () => {
    if (!(await there(() => document.getElementById("dialog").open))) return "";
    const said = await there(() => document.getElementById("dialog").textContent);
    await press("#dialog .buttons button.default");
    await pause(700);
    return said;
  };
  const open = async (address = site.address) => {
    await hands("open");
    sim.go(address);
    await ready();
    await pause(2000);
    // What Safari says of itself the first time.
    for (const label of ["Continue", "Not Now"]) if ((await hands("find", { label, kind: "button" })).length) await hands("touch", { label, kind: "button" });
    return find();
  };
  const scrollTo = async (top) => { await there((top) => (document.getElementById("desk").scrollTop = top), top); await pause(500); };
  const finish = async () => {
    console.log(site.told.slice(-60).join("\n"));
    ended();
    await sim.end();
    process.exit(0);
  };
  return { site, there, ...sim, step, text, on, tap, drag, middle, find, press, menu, keysOf, keyboard, word, fill, ready, open, scrollTo, agree, hide, touch, finish, zero, becomes, pause };
}
