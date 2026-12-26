// Makes the list of released versions in which the application looks for a new one (Sources/WriteThen/Updates.swift):
//   node mac/appcast.mjs WriteThen.zip ADDRESS NEWS [OLD] > appcast.xml
// ADDRESS is where that very zip can be downloaded, NEWS the file with what is new (docs/new.md), and OLD the list as it
// was, of which the versions below this one stay: who has skipped some is told what was new in those too. UPDATE_KEY has
// the secret key, the 32 bytes of Ed25519 as base64, which has to belong to the public one that the application has.
import { execFileSync } from "node:child_process";
import { createPrivateKey, createPublicKey, sign } from "node:crypto";
import { readFileSync } from "node:fs";

const [zip, address, newsFile, old] = process.argv.slice(2);
const { UPDATE_KEY = "" } = process.env;
const fail = (words) => {
  console.error(words);
  process.exit(1);
};
const text = (words) => words.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll('"', "&quot;");

/** The lines of each language in docs/new.md, by its code. A line can go on in the next one, further to the right. */
const news = Object.entries({ English: "en", Nederlands: "nl" }).map(([name, code]) => {
  const part = readFileSync(newsFile, "utf8").split(new RegExp(`^## ${name}$`, "m"))[1]?.split(/^## /m)[0] ?? "";
  const lines = part.trim().split(/\n(?! )/).map((line) => line.replace(/\s+/g, " ").trim());
  if (!lines.every((line) => /^- \S/.test(line))) fail(`${newsFile} needs lines that begin with "- " below "## ${name}"`);
  return { code, lines: lines.map((line) => line.slice(2)) };
});
if (news.some((one) => one.lines.length !== news[0].lines.length)) fail(`${newsFile} has more lines in one language than in the other`);

const plist = execFileSync("unzip", ["-p", zip, "WriteThen.app/Contents/Info.plist"], { encoding: "utf8" });
const about = (key) => plist.match(new RegExp(`<key>${key}</key>\\s*<string>([^<]*)</string>`))?.[1] ?? fail(`the application has no ${key}`);
const [build, version, system] = ["CFBundleVersion", "CFBundleShortVersionString", "LSMinimumSystemVersion"].map(about);

const seed = Buffer.from(UPDATE_KEY, "base64");
if (seed.length !== 32) fail("UPDATE_KEY is not 32 bytes in base64");
// The seed as Node takes a key: with what says that it is one of Ed25519 before it.
const key = createPrivateKey({ key: Buffer.concat([Buffer.from("302e020100300506032b657004220420", "hex"), seed]), format: "der", type: "pkcs8" });
const publicKey = Buffer.from(createPublicKey(key).export({ format: "jwk" }).x, "base64url").toString("base64");
if (publicKey !== about("SUPublicEDKey")) fail("UPDATE_KEY does not belong to the application's public key");
const file = readFileSync(zip);
const signature = sign(null, file, key).toString("base64");

const items = (old ? readFileSync(old, "utf8").match(/ {4}<item>[^]*?<\/item>\n/g) : null) ?? [];
const number = (item) => Number(item.match(/<sparkle:version>(\d+)</)[1]);
const before = items.filter((item) => number(item) < Number(build)).sort((one, other) => number(other) - number(one)).slice(0, 19);
const said = news.map(({ code, lines }) => `      <writethen:${code}>${text(lines.join("\n"))}</writethen:${code}>\n`).join("");
if (before[0]?.includes(said)) fail(`${newsFile} still says what was new in ${number(before[0])}`);
process.stdout.write(`<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:sparkle="http://www.andymatuschak.org/xml-namespaces/sparkle" xmlns:writethen="https://oele.github.io/writethen/">
  <channel>
    <title>WriteThen for the Mac</title>
    <link>https://oele.github.io/writethen/</link>
    <description>The released versions</description>
    <item>
      <title>WriteThen ${version} (build ${build})</title>
      <pubDate>${new Date().toUTCString()}</pubDate>
      <sparkle:version>${build}</sparkle:version>
      <sparkle:shortVersionString>${version}</sparkle:shortVersionString>
      <sparkle:minimumSystemVersion>${system}</sparkle:minimumSystemVersion>
${said}      <enclosure url="${text(address)}" length="${file.length}" type="application/octet-stream" sparkle:edSignature="${signature}"/>
    </item>
${before.join("")}  </channel>
</rss>
`);
