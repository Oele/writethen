// Fetches NNN.sh from the branch of steps, does each once, and gives its log and pictures as the artifact NNN.
const { execFileSync, spawnSync } = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");
const { pathToFileURL } = require("node:url");
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
(async () => {
  const file = path.join(process.env.GITHUB_WORKSPACE, "loop/node_modules/@actions/artifact/lib/artifact.js");
  const { DefaultArtifactClient } = await import(pathToFileURL(file)).then((m) => m.DefaultArtifactClient ? m : m.default);
  const client = new DefaultArtifactClient();
  const branch = process.env.INPUT_STEPS;
  const work = "C:\\look";
  fs.mkdirSync(work, { recursive: true });
  const git = (...args) => execFileSync("git", ["-C", work, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] });
  git("init", "-q");
  const env = Object.fromEntries(Object.entries(process.env).filter(([name]) => !/^(ACTIONS_|INPUT_)/.test(name)));
  env.PATH = env.PATH ?? env.Path;
  env.HAND = path.join(process.env.GITHUB_WORKSPACE, "hand.exe");
  env.LANG = "C.UTF-8";
  const done = new Set();
  let last = Date.now();
  while (Date.now() - last < 40 * 60e3) {
    let names = [];
    try {
      git("fetch", "-q", "--depth", "1", "https://github.com/Oele/writethen.git", branch);
      names = git("ls-tree", "--name-only", "FETCH_HEAD").split("\n").filter((name) => /^\d+\.sh$|^stop$/.test(name) && !done.has(name));
    } catch (error) { console.log(String(error.stderr ?? error).slice(0, 200)); }
    if (names.includes("stop")) break;
    for (const name of names.sort()) {
      done.add(name);
      const out = path.join(work, name.slice(0, -3));
      fs.mkdirSync(out, { recursive: true });
      git("-c", "core.autocrlf=false", "checkout", "-q", "FETCH_HEAD", "--", ".");
      const log = fs.openSync(path.join(out, "log.txt"), "w");
      const said = spawnSync("C:\\Program Files\\Git\\bin\\bash.exe", [path.join(work, name)], { cwd: out, env: { ...env, OUT: out, WORK: work }, stdio: ["ignore", log, log], timeout: 14 * 60e3 });
      fs.writeSync(log, `\nexit ${said.status ?? said.signal ?? said.error}\n`);
      fs.closeSync(log);
      const files = fs.readdirSync(out, { recursive: true, withFileTypes: true }).filter((one) => one.isFile()).map((one) => path.join(one.parentPath, one.name));
      for (let n = 0; n < 3; n++) {
        try { await client.uploadArtifact(name.slice(0, -3), files, out, { retentionDays: 5 }); break; } catch (error) { console.log(String(error)); await wait(3000); }
      }
      last = Date.now();
    }
    await wait(3000);
  }
})().catch((error) => console.log(error));
