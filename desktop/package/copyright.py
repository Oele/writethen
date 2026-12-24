#!/usr/bin/env python3
"""Prints the terms of everything that is in the program: WriteThen's own, the word list's, and those
of the crates that are linked into it, with the notices they want to be kept. With the word `windows` it is
for a computer that has none of the usual licences."""

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
RULE = "\n" + "-" * 78 + "\n"
WINDOWS = sys.argv[1:] == ["windows"]
sys.stdout.reconfigure(encoding="utf-8")


def cargo(*words):
    return subprocess.run(["cargo", *words], cwd=ROOT, check=True, capture_output=True, text=True).stdout


print("""WriteThen, https://github.com/Oele/writethen
Copyright WriteThen contributors

Licensed under the Apache License, Version 2.0.""", "Its full text is at the end." if WINDOWS else
      """On Debian and what is made from it the full text is in
/usr/share/common-licenses/Apache-2.0; elsewhere see https://www.apache.org/licenses/LICENSE-2.0.""")
print(RULE + "The English word list:\n")
print((ROOT / "words/COPYRIGHT").read_text(encoding="utf-8").strip())

# The core is in it as part of the web page.
used = {tuple(line.split()[:2]) for line in cargo(
    "tree", "--locked", "-p", "writethen-desktop", "-p", "writethen-web", "-e", "normal", "--prefix", "none", "--format", "{p}").splitlines()}
packages = json.loads(cargo("metadata", "--locked", "--format-version", "1"))["packages"]
crates = sorted((p for p in packages if (p["name"], "v" + p["version"]) in used and p["source"]), key=lambda p: p["name"])
assert crates, "no crates found"

print(RULE + "The program has these Rust crates in it, and Rust's standard library (MIT OR Apache-2.0,\n"
      "https://github.com/rust-lang/rust, copyright The Rust Project contributors):\n")
texts = {}
if WINDOWS:
    # What the packages of these crates do not have.
    own = ROOT / "desktop/windows/licenses"
    texts[(own / "webview2-com.txt").read_text(encoding="utf-8").strip()] = [
        "webview2-com, webview2-com-macros, webview2-com-sys"]
    texts[(own / "webview2-loader.txt").read_text(encoding="utf-8").strip()] = [
        "Microsoft's loader for Edge WebView2, which webview2-com-sys has in it"]
for crate in crates:
    name = f"{crate['name']} {crate['version']}"
    print(f"  {name}: {crate['license']}, {crate['repository'] or 'https://crates.io/crates/' + crate['name']}")
    folder = pathlib.Path(crate["manifest_path"]).parent
    for file in sorted(folder.iterdir()):
        if file.is_file() and file.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE")):
            text = file.read_text(encoding="utf-8", errors="replace").strip()
            # The Apache License itself is named above.
            if "TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION" not in text:
                texts.setdefault(text, []).append(name)
for text, names in texts.items():
    print(RULE + ", ".join(names) + ":\n\n" + text)
if WINDOWS:
    print(RULE + (ROOT / "LICENSE").read_text(encoding="utf-8").rstrip())
