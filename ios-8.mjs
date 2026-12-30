// How many sheets of paper iOS makes of a document of three pages, and what decides that; whether two fingers make Safari's
// own larger page small again; and a field low in a dialog.
import { begin } from "./phone-hands.mjs";

const [device = "iPhone 17", system] = process.argv.slice(2);
const { there, hands, picture, step, tap, menu, press, fill, open, finish, pause, agree, touch, hide } = await begin(device, { system });
const sheets = async () => (await hands("find", { label: "Page 1 of", like: true })).concat(await hands("find", { label: "Pages 1", like: true })).map((e) => e.label);
const style = (text) => there((text) => { document.getElementById("way")?.remove(); document.head.append(Object.assign(document.createElement("style"), { id: "way", textContent: text })); }, text);
/** The button at the left of the sheet's head, which goes back or shuts it: it has no label that the page has not. */
const shut = async () => { for (let k = 0; k < 3; k++) { if (!(await sheets()).length && !(await hands("find", { label: "Paper Size" })).length) return k; await hands("tap", { x: 38, y: 100 }); await pause(2500); } return "still there"; };

await step("the page", open);
await step("a field low in Page Setup", async () => {
  await menu("File", "Page Setup…");
  await pause(900);
  const low = await there(() => { const e = [...document.querySelectorAll("#dialog input.number:enabled")].at(-1); e.scrollIntoView({ block: "center" }); const { x, y, width, height } = e.getBoundingClientRect(); return [x + width / 2, y + height / 2]; });
  await pause(500);
  await tap(...low);
  await pause(2500);
  picture("low field");
  return there(() => { const [d, f] = [document.getElementById("dialog"), document.activeElement].map((e) => e.getBoundingClientRect()); return { dialog: [d.top, d.bottom], field: [document.activeElement.localName, f.top, f.bottom], seen: visualViewport.height, scroll: scrollY }; });
});
await step("its Cancel", async () => { await press("#dialog .buttons button", "Cancel"); await pause(1200); return there(() => document.getElementById("dialog").open); });

const sizes = () => there(() => [window.writethen.pages.zoom, visualViewport.scale, visualViewport.pageLeft, visualViewport.pageTop]);
const fingers = async (from, to, y = 565) => { const said = await hands("fingers", { x: 190, y, from, to }); await pause(1500); return [said, await sizes()]; };
const larger = async () => {
  await menu("File", "About WriteThen…");
  await pause(800);
  await hands("pinch", { label: "About WriteThen", like: true, scale: 1.8, speed: 1.2 });
  await pause(1000);
  await there(() => document.querySelector("#dialog .buttons button.default").click());
  await pause(1000);
  await hide();
  return sizes();
};
await fill(100);
await step("two fingers on the text, the page as large as it is", async () => { await hide(); return [await fingers(60, 110), await fingers(110, 60)]; });
await step("the page made larger on a dialog", larger);
await step("two fingers together on the text", () => fingers(165, 40));
await step("once more", () => fingers(165, 40));
await step("and apart then: WriteThen's zoom again", () => fingers(60, 110));
await step("and back", () => fingers(110, 60));

await step("Print", async () => {
  await agree();
  await menu("File", "Print…");
  const start = Date.now();
  while (!(await sheets()).length && Date.now() - start < 70_000) await pause(500);
  await pause(3000);
  picture("sheet");
  return [Date.now() - start, await sheets()];
});
const again = async () => { // The sheet asks the page once more when the paper is turned.
  for (const way of ["Landscape", "Portrait"]) { await touch(way, { kind: "button" }); await pause(4500); }
  return sheets();
};
for (const less of [2, 12, 24, 36, 48, 72]) await step(`each page ${less} px less high than the paper`, async () => {
  await style(`@media print { #print > :not(style) { height: calc(792pt - ${less}px) !important } }`);
  const said = await again();
  picture(`less ${less}`);
  return said;
});
await step("each page as wide as there is room for", async () => {
  await style("@media print { #print > :not(style) { width: 100% !important; height: auto !important; max-height: 100vh } }");
  const said = await again();
  picture("wide");
  return said;
});
await step("as it is again", async () => { await style(""); return again(); });
await step("the sheet is shut", shut);
await finish();
