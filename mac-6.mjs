// The scroll bars by a real mouse, always shown or (WhenScrolling) not, with the page as it is and as it was before
// leaveKeyboard (menus.js) prevented the press of the mouse too: `deaf`, in server.mjs.
import { execFileSync } from "node:child_process";
import { begin } from "./page-hands.mjs";

execFileSync("defaults", ["write", "-g", "AppleShowScrollBars", "-string", process.argv[2] ?? "Always"]);
const { there, mouse, picture, step, toScreen, click, menu, drag, text, open, anew, finish, pause, quit } = await begin();
await quit();
const bar = () => there(() => { const d = document.getElementById("desk"); const { left, right, top, bottom } = d.getBoundingClientRect(); return { width: d.offsetWidth - d.clientWidth, high: d.offsetHeight - d.clientHeight, left, right, top, bottom, x: d.scrollLeft, y: d.scrollTop, of: d.scrollHeight, wide: d.scrollWidth }; });
const to = (x, y) => there((x, y) => Object.assign(document.getElementById("desk"), { scrollLeft: x, scrollTop: y }) && undefined, x, y);
const presses = () => there(() => heard.filter(([, type]) => /^(pointerdown|mousedown|mouseup|focusin|focusout)$/.test(type)).map((h) => h.slice(1).join(" ")));
const has = () => there(() => document.activeElement.id || document.activeElement.localName);

/** A bar that lies over the text is only there while that scrolls, and as long as the mouse is on it. */
const shown = async (b) => {
  if (b.width) return;
  await mouse(`move ${(await toScreen([b.right - 300, b.top + 200])).join(" ")}`, "wheel -1", "wheel -1", "wait 150");
  await mouse(`move ${(await toScreen([b.right - 5, b.top + 30])).join(" ")}`, "wait 150");
};
await step("the page", open);
await anew(150);
for (const [name, deaf] of [["as it is", false], ["as it is, again", false], ["as it was", true]]) {
  await there((deaf) => { window.deaf = deaf; }, deaf);
  await step(`the thumb dragged down, ${name}`, async () => {
    await to(0, 0);
    await pause(400);
    await shown(await bar());
    const b = await bar();
    const x = b.right - Math.max(b.width, 8) / 2;
    if (!b.width) picture("a bar over the text");
    await there(() => heard.splice(0));
    await drag([x, b.top + 40], [x, b.top + 240], { hold: 200 });
    await pause(400);
    return { bar: [b.width, b.high], from: b.y, to: (await bar()).y, has: await has(), presses: await presses() };
  });
  await step(`and up again, ${name}`, async () => {
    await shown(await bar());
    const b = await bar();
    const x = b.right - Math.max(b.width, 8) / 2;
    const thumb = b.top + ((b.y + (b.bottom - b.top) / 2) / b.of) * (b.bottom - b.top);
    await drag([x, thumb], [x, thumb - 100], { hold: 200 });
    await pause(400);
    return [b.y, (await bar()).y];
  });
  await step(`a press in the track, ${name}`, async () => {
    await to(0, 0);
    await pause(400);
    const b = await bar();
    const x = b.right - Math.max(b.width, 8) / 2;
    const at = [];
    for (let k = 0; k < 2; k++) { await shown(b); await click(x, b.bottom - 40); await pause(700); at.push((await bar()).y); }
    await click(x, b.top + 6);
    await pause(700);
    at.push((await bar()).y);
    return { at, has: await has() };
  });
  await step(`a press held in the track, ${name}`, async () => {
    await to(0, 0);
    await pause(400);
    const b = await bar();
    const at = await toScreen([b.right - Math.max(b.width, 8) / 2, b.bottom - 60]);
    await mouse(`move ${at.join(" ")}`, "down");
    await pause(1500);
    await mouse("up");
    await pause(500);
    return (await bar()).y;
  });
}
await there(() => { window.deaf = false; });
await step("and typing goes on where it was", async () => { const before = (await text()).length; await mouse("text Q"); await pause(400); return [before, (await text()).length, await has()]; });
await step("the thumb below, at 200 %", async () => {
  for (let k = 0; k < 4; k++) await menu("View", "Zoom In");
  await pause(500);
  await there(() => (window.innerWidth, undefined));
  await to(0, 0);
  const b = await bar();
  picture("larger");
  if (!b.high && b.wide <= b.right - b.left) return { zoom: await there(() => window.writethen.pages.zoom), said: "nothing to scroll to the side", b };
  const y = b.bottom - Math.max(b.high, 8) / 2;
  await drag([b.left + 60, y], [b.left + 260, y], { hold: 200 });
  await pause(400);
  return { bars: [b.width, b.high], x: (await bar()).x, wide: b.wide };
});
await finish();
