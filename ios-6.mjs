// Pulling the page down from its top, which Safari takes for "reload", with ways to keep it from that; and the browser's own
// larger page, by two fingers on a dialog, back to what it was with two fingers on the text.
import { begin } from "./phone-hands.mjs";

const [device = "iPhone 17", system] = process.argv.slice(2);
const { there, hands, picture, step, press, menu, drag, ready, open, fill, finish, pause, agree, hide } = await begin(device, { system });
await step("the page", open);
// On 2026-12-30 (iPad, iOS 27.2, each twice) it loaded the page anew as it was, with "none" on the desk alone, and with a
// fixed root; not with "none" on the root, nor where the event is prevented.
const WAYS = { "as it is": "", "as it was": "html { overscroll-behavior: auto !important }" };
const pull = (name, way) => step(`pulled down from the top, ${name}`, async () => {
  await there((way) => {
    window.stays = true;
    document.head.append(Object.assign(document.createElement("style"), { textContent: way }));
  }, way);
  await hide();
  const [x, y, high] = await there(() => { const { left, right, top, bottom } = document.getElementById("desk").getBoundingClientRect(); return [Math.round((left + right) / 2), Math.round(top + 40), Math.round(bottom - top)]; });
  await drag([x, y], [x, y + high * 0.75], { speed: 700, hold: 0.3 });
  picture(`pulled, ${name}`);
  await pause(3500);
  await ready();
  const stayed = await there(() => !!window.stays);
  return { stayed, said: await agree() };
});
/** As one looks through a letter: with one swipe after the other to its end and back. */
const swipes = (name, way) => step(`swiped up and down, ${name}`, async () => {
  await fill(100);
  await there((way) => {
    window.stays = true;
    document.head.append(Object.assign(document.createElement("style"), { textContent: way }));
    document.getElementById("desk").scrollTop = 0;
  }, way);
  const [x, top, bottom] = await there(() => { const { left, right, top, bottom } = document.getElementById("desk").getBoundingClientRect(); return [(left + right) / 2, top + 30, bottom - 80].map(Math.round); });
  const seen = [];
  for (const up of [1, 1, 1, 0, 0, 0, 0, 0]) {
    await drag([x, up ? bottom : top], [x, up ? top : bottom], { speed: 1200 });
    await pause(1500);
    await ready();
    seen.push(await there(() => (window.stays ? document.getElementById("desk").scrollTop : "loaded anew")));
    await agree();
  }
  return seen;
});
for (const [name, way] of Object.entries(WAYS)) {
  await pull(name, way);
  await pull(`${name}, again`, way);
  await swipes(name, way);
  // The next way begins with a page that has none.
  await there(() => location.reload()).catch(() => {});
  await pause(3000);
  await ready();
  await agree();
}
await fill(100);
const sizes = () => there(() => [window.writethen.pages.zoom, visualViewport.scale, visualViewport.pageLeft, visualViewport.pageTop]);
const on = { label: "Document" }; // the desk, and not what Safari has beside the page
const together = (name) => step(name, async () => { const said = await hands("pinch", { ...on, scale: 0.5, speed: -1.2 }); await pause(1200); return [said, await sizes()]; });
await step("two fingers apart on a dialog", async () => {
  await menu("File", "About WriteThen…");
  await pause(800);
  await hands("pinch", { label: "About WriteThen", like: true, scale: 1.8, speed: 1.2 });
  await pause(1000);
  return sizes();
});
await step("the dialog is shut", async () => { await there(() => document.querySelector("#dialog .buttons button.default").click()); await pause(1200); return [await hide(), await sizes()]; });
await there(() => { window.old = (e) => e.preventDefault(); window.addEventListener("gesturestart", window.old, true); });
await together("two fingers together on the text, as it was");
await together("and again, as it was");
await there(() => window.removeEventListener("gesturestart", window.old, true));
await together("two fingers together on the text, with the mend");
await together("and once more");
await step("two fingers apart on the text then", async () => { await hands("pinch", { ...on, scale: 1.8, speed: 1.2 }); await pause(1200); return sizes(); });
await finish();
