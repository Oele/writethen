import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { pageTest } from "./page.mjs";

pageTest("About WriteThen… says which version it is and whose", async (tab) => {
  await tab.menu("File", "About WriteThen…");
  const commit = execFileSync("git", ["rev-parse", "HEAD"], { cwd: import.meta.dirname, encoding: "utf8" });
  const [, date, built] = (await tab.asks()).match(/^Version of (\d+ [A-Z][a-z]+ 20\d\d) \((\w+)(-dirty)?\)$/);
  assert.ok(commit.startsWith(built), `${built} is the commit`);
  assert.ok(Date.parse(date) > Date.parse("2026-12-01"));
  const text = await tab.dialog.innerText();
  assert.match(text, /not affiliated with or endorsed by the original developers, publishers or rights holders of WriteNow/);
  const links = await tab.dialog.locator("a").evaluateAll((all) => all.map((a) => [a.textContent, a.href]));
  assert.deepEqual(links.slice(0, 2), [
    ["Source code", "https://github.com/Oele/writethen"],
    ["License: Apache 2.0", "https://github.com/Oele/writethen/blob/main/LICENSE"],
  ]);
  await tab.press("Enter");
  await tab.type("Alpha");
  await tab.shows("Alpha");
});
