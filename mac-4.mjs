// Where the insertion point is after a document was saved, and whether that is Safari's doing: the page, and a page with a
// field and a download alone. And one triple click.
import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { serve } from "./server.mjs";
import { begin } from "./page-hands.mjs";

const { there, mouse, keys, picture, step, click, menu, word, text, open, anew, finish, pause, script, quit, run } = await begin();
const field = () => there(() => { const k = document.getElementById("keys"); return [k.selectionStart, k.selectionEnd, k.value.length]; });
const safe = (f) => { try { return f(); } catch (error) { return `(${error.message.replace(/\s+/g, " ").slice(-300)})`; } };
/** Presses a button that Safari or another program shows, anywhere in its windows. */
const button = (name, program = "Safari") => safe(() => script(`with timeout of 40 seconds
  tell application "System Events" to tell process "${program}"
    repeat with one in windows
      set parts to entire contents of (contents of one)
      repeat with part in parts
        try
          if role of part is "AXButton" and name of part is "${name}" then
            click part
            return "pressed ${name}"
          end if
        end try
      end repeat
    end repeat
    return "no ${name}"
  end tell
end timeout`));
await quit();
await step("the page", () => open());
const save = async () => {
  const before = await field();
  await keys("cmd+s");
  await pause(700);
  if (await there(() => document.getElementById("dialog").open)) { await keys("Return"); }
  const said = [["before", before]];
  for (const wait of [50, 200, 500, 1500]) { await pause(wait); said.push([wait, await field(), await there(() => document.hasFocus())]); }
  return said;
};
await step("saved the first time, which Safari asks about", async () => { await mouse("text Some words here"); const said = await save(); picture("asks"); return [...said, button("Allow"), await field()]; });
await pause(3000);
for (const n of [2, 3, 4]) await step(`saved again, ${n}`, async () => { await keys("cmd+Down"); await mouse("text x"); await pause(500); return save(); });
await step("typed on after it", async () => { await mouse("text END"); await pause(500); return text(); });
await step("Save As… by the mouse", async () => {
  await keys("cmd+Down");
  await mouse("text y");
  const before = await field();
  await menu("File", "Save As…");
  await pause(500);
  await keys("Return");
  await pause(2000);
  return [before, await field()];
});
await step("a word pressed three times fast", async () => {
  await anew(6);
  await pause(300);
  const at = await word("letter");
  await click(...at, 3);
  await pause(400);
  return there(() => window.writethen.session.text("reading_json") ?? 0).catch(() => field());
});
await step("what was chosen", async () => { await keys("cmd+c"); await pause(500); return run("pbpaste", []); });
mkdirSync("other", { recursive: true });
writeFileSync("other/index.html", `<!doctype html><meta charset="utf-8"><title>A field</title><textarea id="keys" rows="6" cols="40">Some words here</textarea><button id="b">Save</button><div id="desk"></div>
<script>
const keys = document.getElementById("keys");
const get = () => { const a = document.createElement("a"); a.href = URL.createObjectURL(new Blob(["words"], { type: "application/octet-stream" })); a.download = "field.bin"; a.click(); };
document.getElementById("b").onclick = () => { keys.focus(); keys.setSelectionRange(15, 15); if (window.how !== "none") get(); };
</script>`);
const other = await serve("other", {});
await step("a field alone, and a download", async () => {
  await keys("cmd+t");
  await pause(700);
  await keys("cmd+l");
  await mouse(`text ${other.address}`);
  await keys("Return");
  await pause(3000);
  const at = await other.there(() => { const { x, y, width, height } = document.getElementById("b").getBoundingClientRect(); return [screenX + x + width / 2, screenY + outerHeight - innerHeight + y + height / 2].map(Math.round); });
  const said = [];
  for (const how of ["none", "get", "get", "get"]) {
    await other.there((how) => { window.how = how; heard.splice(0); }, how);
    await mouse(`move ${at[0]} ${at[1]}`, "down", "up");
    await pause(1500);
    picture(`field ${how}`);
    if (how === "get") button("Allow");
    await pause(1500);
    said.push([how, await other.there(() => [document.getElementById("keys").selectionStart, document.activeElement.id, heard.splice(0).filter(([, type]) => /select|focus|blur|click/.test(type)).map((h) => h.join(" "))])]);
  }
  return said;
});
await step("files", () => readdirSync(`${process.env.HOME}/Downloads`));
await finish();
