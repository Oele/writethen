// An iPhone or iPad of the simulator with Safari in it, and a hand (hand/) that touches it.
import { execFile, execFileSync, spawn } from "node:child_process";
import { promisify } from "node:util";
import { createWriteStream, existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { pause } from "./server.mjs";

const HAND = "/tmp/hand";
const run = (program, args, options = {}) => execFileSync(program, args, { encoding: "utf8", timeout: 240_000, maxBuffer: 1 << 28, ...options });
export const simctl = (...args) => run("xcrun", ["simctl", ...args]);

/** Starts one whose name is `name`, on the newest system there is, or that of `system` such as "26.5". */
export async function phone(name, out, { system, language } = {}) {
  const all = JSON.parse(simctl("list", "devices", "available", "-j")).devices;
  const versions = Object.keys(all).filter((v) => v.includes("iOS") && (!system || v.endsWith(system.replace(".", "-"))) && all[v].some((d) => d.name === name))
    .sort((a, b) => a.localeCompare(b, "en", { numeric: true }));
  const version = versions.at(-1);
  if (!version) throw new Error(`no ${name}: ${Object.entries(all).map(([v, d]) => `${v}: ${d.map((e) => e.name)}`)}`);
  const { udid } = all[version].find((d) => d.name === name);
  console.log(`${name}, ${version.split(".").at(-1)}`);
  if (language) {
    const file = `${process.env.HOME}/Library/Developer/CoreSimulator/Devices/${udid}/data/Library/Preferences/.GlobalPreferences.plist`;
    mkdirSync(file.replace(/\/[^/]+$/, ""), { recursive: true });
    run("defaults", ["write", file, "AppleLanguages", "-array", language, "en-US"]);
    run("defaults", ["write", file, "AppleLocale", "-string", language.replace("-", "_")]);
  }
  run("defaults", ["write", "com.apple.iphonesimulator", "ConnectHardwareKeyboard", "-bool", "false"]);
  const start = Date.now();
  // The hand is built while the device starts, which takes minutes both.
  const here = new URL("./hand/", import.meta.url).pathname;
  if (!existsSync(`${here}Hand.xcodeproj`)) run("xcodegen", ["generate", "--quiet"], { cwd: here });
  const project = ["-project", "Hand.xcodeproj", "-scheme", "Hand", "-derivedDataPath", "/tmp/derived"];
  const building = new Promise((resolve, reject) => {
    let said = "";
    const build = spawn("xcodebuild", ["build-for-testing", "-quiet", ...project, "-destination", "generic/platform=iOS Simulator", `ARCHS=${process.arch === "arm64" ? "arm64" : "x86_64"}`], { cwd: here });
    for (const from of [build.stdout, build.stderr]) from.on("data", (text) => (said += text));
    build.on("exit", (code) => (code ? reject(new Error(said.slice(-3000))) : resolve()));
  });
  if (all[version].find((d) => d.udid === udid).state !== "Booted") simctl("boot", udid); // or the last scenario has left it
  await promisify(execFile)("xcrun", ["simctl", "bootstatus", udid, "-b"], { timeout: 600_000, maxBuffer: 1 << 26 });
  console.log(`booted in ${Math.round((Date.now() - start) / 1000)} s`);
  // The keyboard explains itself the first time, over the keys.
  for (const key of ["DidShowContinuousPathIntroduction", "DidShowGestureKeyboardIntroduction"])
    simctl("spawn", udid, "defaults", "write", "com.apple.keyboard.preferences", key, "-bool", "true");

  rmSync(HAND, { recursive: true, force: true });
  mkdirSync(HAND, { recursive: true });
  const to = [...project, "-destination", `platform=iOS Simulator,id=${udid}`];
  await building;
  console.log(`the hand is built, ${Math.round((Date.now() - start) / 1000)} s`);
  let hand;
  let n = 0;
  const begin = async () => {
    rmSync(HAND, { recursive: true, force: true });
    mkdirSync(HAND, { recursive: true });
    n = 0;
    const log = createWriteStream(`${out}/hand.log`, { flags: "a" });
    hand = spawn("xcodebuild", ["test-without-building", ...to], { cwd: here });
    hand.stdout.pipe(log);
    hand.stderr.pipe(log);
    for (let tries = 0; !existsSync(`${HAND}/ready`); tries++) {
      if (tries > 1800) throw new Error("the hand does not start");
      await pause(100);
    }
  };
  await begin();
  console.log(`the hand is there, ${Math.round((Date.now() - start) / 1000)} s`);
  /** Has the hand do something. */
  const hands = async (what, more = {}, patience = 90_000) => {
    const k = ++n;
    writeFileSync(`${HAND}/ask-${k}.new`, JSON.stringify({ do: what, ...more }));
    renameSync(`${HAND}/ask-${k}.new`, `${HAND}/ask-${k}.json`);
    for (const end = Date.now() + patience; !existsSync(`${HAND}/said-${k}.json`);) {
      if (Date.now() > end || hand.exitCode !== null) {
        console.log(`the hand is stuck at ${what} ${JSON.stringify(more)}`);
        hand.kill("SIGKILL");
        await begin();
        throw new Error("the hand was stuck");
      }
      await pause(20);
    }
    return JSON.parse(readFileSync(`${HAND}/said-${k}.json`, "utf8")).said;
  };
  let pictures = 0;
  const picture = (what) => {
    try { simctl("io", udid, "screenshot", "--type=png", `${out}/${String(++pictures).padStart(2, "0")}-${what.replace(/\W+/g, "-").slice(0, 60)}.png`); } catch (error) { console.log(`no picture: ${error.message}`); }
  };
  return {
    udid, hands, picture, version,
    go: (address) => simctl("openurl", udid, address),
    clip: (text) => run("xcrun", ["simctl", "pbcopy", udid], { input: text }),
    clipped: () => simctl("pbpaste", udid),
    log: () => simctl("spawn", udid, "log", "show", "--last", "60s", "--style", "compact", "--predicate",
      '(process CONTAINS "Safari" OR process CONTAINS "WebKit") AND (eventMessage CONTAINS[c] "reload" OR eventMessage CONTAINS[c] "terminat" OR eventMessage CONTAINS[c] "unresponsive" OR eventMessage CONTAINS[c] "crash" OR eventMessage CONTAINS[c] "memory limit")')
      .split("\n").slice(-40).join("\n     ").slice(0, 8000),
    end: async () => {
      writeFileSync(`${HAND}/ask-${n + 1}.json`, '{"do": "end"}');
      await pause(3000);
      hand.kill("SIGKILL");
      if (process.env.KEEP) return; // for the next scenario
      try { simctl("shutdown", udid); } catch { /* it is gone */ }
    },
  };
}
