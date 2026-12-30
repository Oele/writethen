// The keyboard on the screen and the finger: whether a tap in the text leaves the keyboard there, whether scrolling brings it,
// whether the line that is typed is in sight, and what the keyboard does by itself.
import { begin } from "./phone-hands.mjs";

const [device = "iPhone 17", system, mend = "try"] = process.argv.slice(2);
const { site, there, hands, picture, step, text, tap, drag, on, press, menu, keysOf, keyboard, word, fill, ready, open, scrollTo, finish, becomes, pause, find, agree } = await begin(device, { system });
const inText = () => there(() => { const { left, right, top } = document.getElementById("desk").getBoundingClientRect(); return [Math.round((left + right) / 2), Math.round(top + 130)]; });
const shown = async () => ({ keyboard: (await keyboard()).length > 0, focus: await there(() => document.activeElement.id || document.activeElement.localName) });
/** The key on the keyboard that takes it away, by its place: the hand gets stuck in looking for it. */
const hide = async () => {
  if (!(await keyboard()).length) return shown();
  for (const label of ["Hide keyboard", "done", "Done"]) {
    const [one] = await hands("find", { label });
    if (!one) continue;
    const [x, y, wide, high] = one.at;
    await hands("tap", { x: x + wide / 2, y: y + high / 2 });
    await pause(1500);
    return { by: label, ...(await shown()) };
  }
  return "no key to hide it";
};
/** Whether the insertion point's line is in what is seen of the page. */
const inSight = () => there(() => {
  const { view, pages } = window.writethen;
  if (!view.caret) return "nothing there";
  const [, top] = pages.toScreen(view.caret.x, view.caret.y);
  const bottom = top + view.caret.height * pages.zoom;
  const { offsetTop, height } = visualViewport;
  return { line: [top, bottom].map(Math.round), seen: [offsetTop, offsetTop + height].map(Math.round), is: top >= offsetTop && bottom <= offsetTop + height };
});

await step("the page, as one who has been there", async () => { const at = await open(); return { at, ...(await shown()) }; });
await step("a first tap in the text", async () => { await tap(...(await inText())); await pause(1500); return shown(); });
await step("the introduction of the keyboard", async () => {
  picture("introduction");
  const there = await hands("find", { label: "Continue", kind: "button" });
  if (there.length) { await hands("touch", { label: "Continue", kind: "button" }); await pause(1500); }
  return { there: there.length, ...(await shown()) };
});
await step("a second tap", async () => { await tap(...(await inText())); await pause(1500); return shown(); });
await step("a third", async () => { await tap(...(await inText())); await pause(1500); return shown(); });
const lets = async () => {
  await tap(...(await inText())); await pause(1200); const a = await shown();
  await tap(...(await inText())); await pause(1200); const b = await shown();
  return { a, b, good: a.keyboard && b.keyboard };
};
if (mend === "try") {
  let good = false;
  await step("mend 1: the mouse's press that comes after is prevented", async () => {
    await there(() => { window.mend = new AbortController(); addEventListener("mousedown", (e) => e.target.closest("#desk") && e.preventDefault(), { signal: window.mend.signal }); });
    const said = await lets();
    ({ good } = said);
    return said;
  });
  if (!good) await step("mend 2: the end of the touch is prevented", async () => {
    await there(() => { window.mend.abort(); window.mend = new AbortController(); document.getElementById("view").addEventListener("touchend", (e) => e.cancelable && e.preventDefault(), { passive: false, signal: window.mend.signal }); });
    const said = await lets();
    ({ good } = said);
    return said;
  });
  if (!good) await step("mend 3: the start of the touch", async () => {
    await there(() => { window.mend.abort(); window.mend = new AbortController(); document.getElementById("view").addEventListener("touchstart", (e) => e.cancelable && e.preventDefault(), { passive: false, signal: window.mend.signal }); });
    return lets();
  });
}
await step("typing", async () => {
  if (!(await keyboard()).length) await tap(...(await inText()));
  await pause(700);
  await keysOf("hello world");
  await pause(500);
  return text();
});
await step("two spaces, and on", async () => { await keysOf("  ok"); await pause(500); return text(); });
await step("delete, held", async () => { await hands("touch", { kind: "key", label: "delete", for: 1.2 }); await pause(700); return text(); });
await step("an accent: e held, and slid to one of them", async () => {
  await keysOf("caf");
  await hands("slide", { kind: "key", label: "e", for: 1.1, byX: 40, byY: -55 });
  await pause(700);
  return text();
});
await step("Return and letters until the line would be behind the keyboard", async () => {
  const said = [];
  for (let k = 0; k < 26; k++) {
    await hands("touch", { kind: "key", label: "Return" });
    if (k % 5 === 4) { await keysOf("a"); await pause(500); said.push(await inSight()); }
  }
  return said;
});
await step("and deleted there", async () => { await hands("touch", { kind: "key", label: "delete" }); await pause(700); return inSight(); });
await step("the keyboard's own Undo", async () => {
  const before = await text();
  await keysOf("undone");
  const had = await hands("find", { label: "undo", kind: "button" });
  if (had.length) await hands("touch", { label: "undo", kind: "button" });
  await pause(700);
  return { had: had.length, before: before.slice(-20), after: (await text()).slice(-20) };
});
await step("a long press on the space bar, and to the left", async () => {
  await fill(4);
  await pause(500);
  const before = await there(() => window.writethen.view.caret);
  await hands("slide", { kind: "key", label: "space", for: 1.2, byX: -60, byY: -40 });
  await pause(800);
  return { before, after: await there(() => window.writethen.view.caret) };
});
await step("the keyboard is hidden", async () => { await fill(140); await pause(500); return hide(); });
await step("scrolling then", async () => {
  await scrollTo(300);
  const [x, y] = await inText();
  await drag([x, y + 200], [x, y + 20]);
  await pause(1800);
  return { ...(await shown()), scrolled: await there(() => document.getElementById("desk").scrollTop) };
});
await step("and a tap brings it", async () => { await tap(...(await inText())); await pause(1500); return { ...(await shown()), sight: await inSight() }; });
await step("a tap low in the window, with the keyboard away", async () => {
  await hide();
  const at = await there(() => { const { left, right, bottom } = document.getElementById("desk").getBoundingClientRect(); return [Math.round((left + right) / 2), Math.round(bottom - 90)]; });
  await tap(...at);
  await pause(1800);
  return { ...(await shown()), sight: await inSight(), desk: await there(() => document.getElementById("desk").clientHeight) };
});
await step("a word pressed twice", async () => { await scrollTo(0); const at = await word("letter"); await tap(...at, { count: 2 }); await pause(1200); return { ...(await shown()), selected: await there(() => [document.getElementById("keys").selectionStart, document.getElementById("keys").selectionEnd]) }; });
await step("pressed long", async () => { const at = await word("letter"); await hands("press", { ...(await on(...at)), for: 1.2 }); await pause(1200); return shown(); });
await step("pulled down from the top", async () => {
  await hide();
  await scrollTo(0);
  await there(() => (window.stays = true));
  const [x, y] = await inText();
  await drag([x, y - 60], [x, y + 330], { speed: 700, hold: 0.3 });
  picture("pulled");
  await pause(3500);
  await ready();
  const stayed = await there(() => !!window.stays);
  return { stayed, said: await agree(), ...(await shown()) };
});
await step("two fingers apart", async () => {
  await hide();
  await scrollTo(200);
  await hands("pinch", { label: "Document", scale: 1.8, speed: 1.2 });
  await pause(1000);
  return there(() => [window.writethen.pages.zoom, visualViewport.scale]);
});
await step("two fingers together", async () => {
  await hands("pinch", { label: "Document", scale: 0.5, speed: -1.2 });
  await pause(1000);
  return there(() => [window.writethen.pages.zoom, visualViewport.scale]);
});
await step("two fingers on the menus and the ruler", async () => {
  await find().catch(() => {});
  return there(() => [visualViewport.scale, scrollX, scrollY]);
});
await step("turned, with the keyboard", async () => {
  await tap(...(await inText()));
  await pause(1000);
  await there(() => window.writethen.pages.zoomTo(100));
  await hands("turn", { label: "left" });
  await pause(3000);
  picture("turned");
  return { ...(await shown()), sight: await inSight() };
});
await step("typed there", async () => { await keysOf("turned"); await pause(700); return { sight: await inSight(), tight: await there(() => document.documentElement.className) }; });
await step("a menu there", async () => { await hide(); await press("#menus .menu > button", "File"); await pause(1000); picture("menu on its side"); await press("#menus .open > button"); await pause(500); return shown(); });
await step("and back", async () => { await hands("turn", { label: "portrait" }); await pause(3000); return { ...(await shown()), sight: await inSight() }; });
await step("the ruler's button for the middle", async () => { await press("#ruler .buttons button:nth-child(3)"); await pause(1500); return { ...(await shown()), is: await there(() => window.writethen.session.json("format_json").ruler.alignment) }; });
await step("a menu and a command", async () => {
  await press("#menus .menu > button", "Edit");
  await pause(1200);
  picture("menu");
  const open = await shown();
  await press("#menus .open .items button", "Select All");
  await pause(1500);
  return { open, then: await shown() };
});
await step("typing in its place", async () => { await keysOf("new"); await pause(500); return (await text()).slice(0, 60); });
await step("the menu that is longest, with the keyboard", async () => {
  await tap(...(await inText()));
  await pause(1000);
  await press("#menus .menu > button", "Style");
  await pause(1000);
  const box = () => there(() => { const l = document.querySelector("#menus .open .items"); const { top, bottom } = l.getBoundingClientRect(); return { top, bottom, scrolled: l.scrollTop, of: l.scrollHeight, seen: visualViewport.height }; });
  const before = await box();
  picture("Style");
  if (before.of > before.bottom - before.top + 2) await drag([200, before.bottom - 30], [200, before.top + 40]);
  await pause(1200);
  const after = await box();
  await press("#menus .open > button");
  return { before, after, ...(await shown()) };
});
await step("reloaded by Safari's button, a second after the last key", async () => {
  const before = await shown();
  await tap(...(await inText()));
  await pause(1500);
  const tapped = [before, await shown(), await there(() => heard.filter(([, type]) => !/move/.test(type)).map((e) => e.join(" ")))];
  picture("tapped, for the last words");
  await fill(3);
  await pause(4000);
  await keysOf("last words");
  const typed = await text();
  const [one] = await hands("find", { label: "reload", like: true, kind: "button" });
  if (!one) return "no button to reload";
  const [x, y, wide, high] = one.at;
  await hands("tap", { x: x + wide / 2, y: y + high / 2 });
  await pause(5000);
  await ready();
  await pause(1500);
  return { tapped, typed, dialog: await there(() => document.querySelector("#dialog[open]")?.textContent), text: await text() };
});
await finish();
