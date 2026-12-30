// Print on an iPhone or iPad: how soon the sheet comes, what it shows, and whether it still does so when something in it is
// changed, for which iOS asks the page for its pages again. And two fingers on the text, and a field low in a dialog.
import { begin } from "./phone-hands.mjs";

const [device = "iPhone 17", system, language] = process.argv.slice(2);
const { there, hands, picture, step, tap, menu, press, fill, open, finish, pause, agree, touch, hide, keyboard } = await begin(device, { system, language });
const tree = async () => (await hands("tree")).split("\n").filter((line) => /Button|StaticText|Cell|Switch|Image|Other.*label|Sheet|NavigationBar/.test(line) && /label|identifier/.test(line))
  .map((line) => line.trim().replace(/0x[0-9a-f]+, /, "").replace(/\{\{([^}]*)\}, \{([^}]*)\}\}/, "($1 $2)")).filter((line) => !/Line \d+ of/.test(line)).slice(0, 80).join("\n     ");
const asked = () => there(() => heard.filter(([, type]) => /print|on paper|visib/.test(type)).map((h) => h.slice(0, 4).join(" "))).catch((e) => e.message);
/** Waits until Safari shows its sheet, which has a button that the page has not. */
const sheet = async (patience = 70) => {
  const start = Date.now();
  while (Date.now() - start < patience * 1000) {
    const labels = (await hands("find", { label: "", like: true, kind: "button" })).map((e) => e.label);
    if (labels.some((label) => /^(Printer|Cancel|Close|Options|Paper Size|Copies|Increment|Decrement|Allow|Print)/.test(label) && !/^Print…/.test(label))) return [Date.now() - start, labels.filter((l) => !/^(File|Edit|Format|Custom|Font|Size|Style|View|Help)$/.test(l)).slice(0, 40)];
    await pause(700);
  }
  return "no sheet";
};
const shut = async () => { for (const label of ["Cancel", "Close", "Done"]) if (await touch(label, { kind: "button" })) return label; return null; };

await step("the page", open);
await fill(100);
await step("Print", async () => {
  await hide();
  await menu("File", "Print…");
  const came = await sheet();
  picture("sheet at once");
  await pause(6000);
  picture("sheet");
  return { came, asked: await asked(), tree: await tree() };
});
for (const label of ["Options", "Print Options", "Orientation", "Landscape", "Paper Size", "Layout"])
  await step(`in the sheet: ${label}`, async () => {
    const said = await touch(label, { like: true, wait: 1.5 });
    if (!said) return "nothing";
    await pause(5000);
    return { said, asked: await asked() };
  });
await step("a pull on the sheet", async () => {
  const [, , wide, high] = await hands("web");
  await hands("drag", { x: wide / 2, y: high * 0.8, toX: wide / 2, toY: high * 0.4, for: 0.05, speed: 500 });
  await pause(3000);
  return tree();
});
await step("the sheet is shut", async () => {
  const said = await shut();
  await pause(2500);
  return { said, asked: await asked() };
});
await step("Print once more", async () => {
  await agree();
  await menu("File", "Print…");
  const came = await sheet();
  await pause(4000);
  picture("sheet once more");
  const said = { came, shut: await shut() };
  await pause(2500);
  return { ...said, asked: await asked() };
});
await step("a field low in Page Setup", async () => {
  await agree();
  await menu("File", "Page Setup…");
  await pause(900);
  const low = await there(() => { const all = [...document.querySelectorAll("#dialog input.number:enabled")]; all.at(-1).scrollIntoView({ block: "center" }); const { x, y, width, height } = all.at(-1).getBoundingClientRect(); return [x + width / 2, y + height / 2]; });
  await pause(400);
  await tap(...low);
  await pause(2500);
  picture("low field");
  return there(() => { const [d, f] = [document.getElementById("dialog"), document.activeElement].map((e) => e.getBoundingClientRect()); return { dialog: [d.top, d.bottom], field: [document.activeElement.localName, f.top, f.bottom], seen: visualViewport.height, scroll: scrollY }; });
});
await step("its Cancel", async () => { await press("#dialog .buttons button", "Cancel"); await pause(1000); return there(() => document.getElementById("dialog").open); });
const sizes = () => there(() => [window.writethen.pages.zoom, visualViewport.scale, visualViewport.pageLeft, visualViewport.pageTop]);
const fingers = async (from, to) => { const said = await hands("fingers", { x: 190, y: 420, from, to }); await pause(1500); return [said, await sizes()]; };
await step("two fingers on the text", async () => { await hide(); return [await fingers(60, 110), await fingers(110, 60)]; });
await step("and apart on a dialog", async () => {
  await menu("File", "About WriteThen…");
  await pause(800);
  await hands("pinch", { label: "About WriteThen", like: true, scale: 1.8, speed: 1.2 });
  await pause(1000);
  await there(() => document.querySelector("#dialog .buttons button.default").click());
  await pause(1000);
  return [await hide(), await sizes()];
});
await there(() => { window.old = (e) => e.preventDefault(); window.addEventListener("gesturestart", window.old, true); });
await step("together on the text, as it was", () => fingers(180, 50));
await there(() => window.removeEventListener("gesturestart", window.old, true));
await step("together on the text, with the mend", () => fingers(180, 50));
await step("once more", () => fingers(180, 50));
await finish();
