// Safari on the Mac as a user has it: windows by `open`, a real mouse and real keys (mouse.swift), and pictures of the screen.
import { execFileSync, spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { pause } from "./server.mjs";

export const run = (program, args, options = {}) => execFileSync(program, args, { encoding: "utf8", timeout: 60_000, maxBuffer: 1 << 28, ...options });
export const script = (...lines) => run("osascript", lines.flatMap((line) => ["-e", line])).trim();
export const CODES = { Return: 36, Tab: 48, Space: 49, Delete: 51, Escape: 53, Left: 123, Right: 124, Down: 125, Up: 126, Home: 115, End: 119, PageUp: 116, PageDown: 121, F6: 97, F10: 109,
  a: 0, s: 1, d: 2, f: 3, h: 4, g: 5, z: 6, x: 7, c: 8, v: 9, b: 11, q: 12, w: 13, e: 14, r: 15, y: 16, t: 17, 1: 18, 2: 19, 3: 20, 4: 21, 6: 22, 5: 23, "=": 24, 9: 25, 7: 26, "-": 27, 8: 28, 0: 29, o: 31, u: 32, i: 34, p: 35, l: 37, j: 38, k: 40, n: 45, m: 46, ",": 43, ".": 47, "[": 33, "`": 50 };

export async function mac(out) {
  run("swiftc", ["-O", "mouse.swift", "-o", "mouse"], { timeout: 240_000 });
  const child = spawn("./mouse", { stdio: ["pipe", "pipe", "inherit"] });
  const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  console.log((await lines.next()).value);
  const mouse = async (...commands) => {
    for (const command of commands) {
      child.stdin.write(`${command}\n`);
      const { value } = await lines.next();
      if (value !== "ok") console.log(`mouse: ${command}: ${value}`);
    }
  };
  /** Keys such as "cmd+shift+z" and "Return". */
  const keys = async (...all) => {
    for (const one of all) {
      const parts = one === "+" ? ["="] : one.split("+");
      const code = CODES[parts.at(-1)];
      if (code === undefined) throw new Error(`no key ${one}`);
      await mouse(`key ${code} ${parts.slice(0, -1).join(",")}`);
      await pause(40);
    }
  };
  let pictures = 0;
  const picture = (what) => {
    try { run("screencapture", ["-x", "-C", `${out}/${String(++pictures).padStart(2, "0")}-${what.replace(/\W+/g, "-").slice(0, 60)}.png`]); } catch (error) { console.log(`no picture: ${error.message}`); }
  };
  const quit = async () => {
    try { script('if application "Safari" is running then tell application "Safari" to quit'); } catch (error) { console.log(error.message.slice(0, 200)); }
    for (let tries = 0; tries < 20; tries++) {
      try { run("pgrep", ["-x", "Safari"]); } catch { return; }
      await pause(500);
    }
    try { run("killall", ["-9", "Safari"]); } catch { /* gone */ }
    await pause(1000);
  };
  /** The windows' names and buttons of a program, for what it asks. */
  const windows = (program = "Safari") => script(`with timeout of 25 seconds
    tell application "System Events" to tell process "${program}"
      set said to ""
      repeat with one in windows
        set said to said & "[" & (name of one) & " " & (subrole of one) & "] "
        repeat with part in (sheets of one)
          repeat with p in (entire contents of part)
            try
              if role of p is in {"AXStaticText", "AXButton"} then set said to said & "{" & (role of p) & " " & (name of p) & " " & (value of p) & "} "
            end try
          end repeat
        end repeat
      end repeat
      return said
    end tell
  end timeout`);
  return { mouse, keys, picture, quit, windows, end: () => child.kill() };
}
