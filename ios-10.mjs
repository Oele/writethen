// Saving by Safari into the Files of an iPhone or iPad and opening from there, and what is not saved coming back. The words are
// typed by the driver and not by touching keys: an iPad may show no more than a small bar for a keyboard.
import { begin } from "./phone-hands.mjs";

const [device = "iPad (A16)"] = process.argv.slice(2);
const { there, hands, picture, step, tap, menu, press, fill, open, finish, pause, agree, touch, text, ready } = await begin(device, {});
const labels = async () => [...(await hands("tree")).matchAll(/^\s*(\w+), \(([^)]*)\).*?label: '([^']*)'/gm)].map(([, kind, , label]) => `${kind} ${label}`).filter((l) => !/^StaticText (Line|\d)/.test(l)).slice(0, 70);
const state = () => there(() => ({ title: document.title, dialog: document.querySelector("#dialog[open]")?.textContent, text: window.writethen.session.text("export", 0) }));

await step("the page", open);
await step("a letter", async () => { await agree(); await fill(3); return text(); });
for (const type of ["WriteThen", "Word", "RTF"]) {
  await step(`Save As, ${type}`, async () => {
    await agree();
    await menu("File", "Save As…");
    await pause(1200);
    await there((type) => [...document.querySelectorAll("#dialog label")].find((l) => l.textContent.trim().startsWith(type)).click(), type);
    await pause(400);
    const name = await there(() => document.querySelector("#dialog input:not([type=radio])").value);
    await press("#dialog .buttons button", "Save");
    await pause(3500);
    picture(`asked ${type}`);
    const asked = await labels();
    const done = !!(await touch("Download", { kind: "button" }));
    await pause(3500);
    picture(`saved ${type}`);
    return { name, done, title: await there(() => document.title).catch((e) => e.message), asked: done ? undefined : asked };
  });
}
for (const name of ["Untitled.docx", "Untitled.wn", "Untitled.rtf"]) {
  await step(`Open… ${name}`, async () => {
    await agree();
    await there(() => window.writethen.act((s) => s.say("type", "not of the file")));
    await menu("File", "Open…");
    await pause(2500);
    const said = { dialog: await there(() => document.querySelector("#dialog[open]")?.textContent) };
    if (said.dialog) { picture(`open asks ${name}`); await press("#dialog .buttons button", "Don’t Save").catch((e) => (said.press = e.message)); await pause(2000); }
    for (const label of ["Choose File", "Choose Files"]) if (await touch(label, { like: true, wait: 0 })) { said.choose = label; break; }
    await pause(4000);
    picture(`files ${name}`);
    for (const label of ["Browse", "On My iPad", "On My iPhone", "Downloads"]) if (await touch(label, { wait: 1 })) { (said.way ??= []).push(label); await pause(2000); }
    picture(`downloads ${name}`);
    said.there = await labels();
    // Files may say a name without its end; the tabs of Safari have it too.
    const files = (await hands("find", { label: "Untitled", like: true })).filter((e) => !/WriteThen/.test(e.label + e.id));
    said.files = files.map((e) => [e.label, e.id, e.kind]);
    const end = name.split(".")[1];
    const one = files.find((e) => new RegExp(`\\b${end}\\b`).test(e.label + " " + e.id));
    if (one) await hands("tap", { x: one.at[0] + one.at[2] / 2, y: one.at[1] + one.at[3] / 2 });
    await pause(1500);
    said.open = !!(await touch("Open", { kind: "button", wait: 1 }));
    await pause(3000);
    picture(`opened ${name}`);
    return { ...said, now: await state().catch((e) => e.message) };
  });
}
await step("typed, and Safari is ended", async () => {
  await tap(150, 300);
  await pause(1200);
  await hands("type", { text: "kept " });
  await pause(500);
  const typed = await text();
  await pause(4500);
  await hands("home");
  await pause(1500);
  await hands("end app");
  await pause(1000);
  await hands("open");
  await pause(6000);
  await ready(40_000);
  await pause(2000);
  return { typed, after: await state() };
});
await finish();
