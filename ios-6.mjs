// Pulling the page down from its top, which Safari takes for "reload", with ways to keep it from that; and the browser's own
// larger page, by two fingers on a dialog, back to what it was with two fingers on the text.
import { begin } from "./phone-hands.mjs";

const [device = "iPhone 17", system] = process.argv.slice(2);
const { there, hands, picture, step, press, menu, drag, ready, open, fill, finish, pause, agree, hide } = await begin(device, { system });
await step("the page", open);
const WAYS = {
  "as it is": "",
  "none on the root": "html { overscroll-behavior: none }",
  "none on the root and the body": "html, body { overscroll-behavior: none }",
  "none on the desk": "#desk { overscroll-behavior: none }",
  "none on all of them": "html, body, #desk { overscroll-behavior: none }",
  "the root is fixed": "html, body { position: fixed; inset: 0; width: 100% }",
  "by the event": "",
};
const pull = (name, way) => step(`pulled down from the top, ${name}`, async () => {
  await there((way, name) => {
    window.stays = true;
    document.head.append(Object.assign(document.createElement("style"), { textContent: way }));
    if (name !== "by the event") return;
    let from;
    const desk = document.getElementById("desk");
    desk.addEventListener("touchstart", (e) => (from = e.touches[0].clientY), { passive: true });
    desk.addEventListener("touchmove", (e) => desk.scrollTop <= 0 && e.touches[0].clientY > from && e.cancelable && e.preventDefault(), { passive: false });
  }, way, name);
  await hide();
  const [x, y, high] = await there(() => { const { left, right, top, bottom } = document.getElementById("desk").getBoundingClientRect(); return [Math.round((left + right) / 2), Math.round(top + 40), Math.round(bottom - top)]; });
  await drag([x, y], [x, y + high * 0.75], { speed: 700, hold: 0.3 });
  picture(`pulled, ${name}`);
  await pause(3500);
  await ready();
  const stayed = await there(() => !!window.stays);
  return { stayed, said: await agree(), heard: "" };
});
for (const [name, way] of Object.entries(WAYS)) {
  await pull(name, way);
  await pull(`${name}, again`, way);
  // The next way begins with a page that has none.
  await there(() => location.reload()).catch(() => {});
  await pause(3000);
  await ready();
  await agree();
}
await fill(100);
await step("scrolling with none on all of them", async () => {
  await there((way) => document.head.append(Object.assign(document.createElement("style"), { textContent: way })), WAYS["none on all of them"]);
  const [x, y] = await there(() => { const { left, right, top } = document.getElementById("desk").getBoundingClientRect(); return [Math.round((left + right) / 2), Math.round(top + 300)]; });
  await drag([x, y], [x, y - 200]);
  await pause(1500);
  return there(() => document.getElementById("desk").scrollTop);
});
const sizes = () => there(() => [window.writethen.pages.zoom, visualViewport.scale, visualViewport.pageLeft, visualViewport.pageTop]);
const on = { label: "letter that goes on", like: true }; // the text, and not what Safari has beside the page
const together = (name) => step(name, async () => { const said = await hands("pinch", { ...on, scale: 0.5, speed: -1.2 }); await pause(1200); return [said, await sizes()]; });
await step("two fingers apart on a dialog", async () => {
  await menu("File", "About WriteThen…");
  await pause(800);
  await hands("pinch", { scale: 1.8, speed: 1.2 });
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
