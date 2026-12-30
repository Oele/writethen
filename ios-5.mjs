// A plain page beside WriteThen: what the system's keyboard does by itself after its key has put it away, in a field, and for a
// drawing whose field is elsewhere, as WriteThen's.
import { mkdirSync, writeFileSync } from "node:fs";
import { serve } from "./server.mjs";
import { begin } from "./phone-hands.mjs";

const [device = "iPad (A16)", system] = process.argv.slice(2);
const { hands, picture, finish, pause, go, there, open, step } = await begin(device, { system });
mkdirSync("plain", { recursive: true });
writeFileSync("plain/index.html", `<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1"><title>A field</title>
<body style="margin:0"><textarea id="t" style="display:block;width:100%;height:100px;font-size:20px">words</textarea><div id="c" style="height:140px;background:#cdf">drawing</div><textarea id="keys" style="position:fixed;top:120px;left:0;width:1px;height:20px;opacity:.01"></textarea>
<script>
const c = document.getElementById("c"), keys = document.getElementById("keys");
c.addEventListener("pointerdown", (e) => e.preventDefault());
c.addEventListener("mousedown", (e) => e.preventDefault());
c.addEventListener("pointerup", () => { if (window.how === "again" && document.activeElement === keys) keys.blur(); if (window.when !== "click") keys.focus({ preventScroll: true }); });
c.addEventListener("click", () => { if (window.how === "again" && window.when === "click" && document.activeElement === keys) keys.blur(); if (window.when === "click") keys.focus({ preventScroll: true }); });
</script>`);
const plain = await serve("plain", {});
const say = async (name, f) => { try { console.log(`== ${name}: ${JSON.stringify(await f())}`); } catch (error) { console.log(`WRONG ${name}: ${error.message}`); } picture(name); };
const shown = async () => [(await hands("keyboard")).length > 0, await plain.there(() => [document.activeElement.id, innerHeight - visualViewport.height])];
const tapOn = async (id) => { const [x, y] = await plain.there((id) => { const { x, y, width, height } = document.getElementById(id).getBoundingClientRect(); return [x + width / 2, y + height / 2]; }, id); await hands("tap", { x, y: y + top }); await pause(1500); return shown(); };
const hide = async () => {
  for (const label of ["Hide keyboard", "done", "Done"]) {
    const [one] = await hands("find", { label });
    if (!one) continue;
    const [x, y, wide, high] = one.at;
    await hands("tap", { x: x + wide / 2, y: y + high / 2 });
    await pause(1500);
    return [label, ...(await shown())];
  }
  return "nothing to hide it";
};
let top = 0;
await step("WriteThen", async () => { const at = await open(); top = at.zero[1]; return at; });
go(plain.address);
await pause(5000);
await say("the field is tapped", () => tapOn("t"));
await say("put away", hide);
await say("and tapped again", () => tapOn("t"));
await say("and again", () => tapOn("t"));
for (const [how, when] of [["", ""], ["again", ""], ["", "click"], ["again", "click"]]) {
  await plain.there((how, when) => { window.how = how; window.when = when; document.activeElement.blur(); }, how, when);
  await pause(1000);
  await say(`the drawing, ${how || "focus alone"} ${when || "pointerup"}: tapped`, () => tapOn("c"));
  await say(`the drawing, ${how || "focus alone"} ${when || "pointerup"}: put away`, hide);
  await say(`the drawing, ${how || "focus alone"} ${when || "pointerup"}: tapped again`, () => tapOn("c"));
  await say(`the drawing, ${how || "focus alone"} ${when || "pointerup"}: and once more`, () => tapOn("c"));
}
await finish();
