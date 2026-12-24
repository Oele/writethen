# WriteThen

WriteThen is an open-source word processor that aims to behave like **WriteNow**, the fast, compact word processor for the classic Macintosh (T/Maker, 1980s–1990s). The goal is a faithful re-creation of how WriteNow worked: editing, selection, the ruler, styles, pagination, footnotes, headers and footers, and its file format. It runs on modern systems, macOS first, with Linux, Windows and the web to follow.

**Status:** a macOS application and a web page that can be tried, both unfinished: [docs/features.md](docs/features.md) lists what each has. What exists:

- a specification of WriteNow's behaviour in [`spec/`](spec/): menus, dialogs, the file format, line breaking, keyboard and mouse, editing and undo, find and replace, printing, each backed by experiments;
- a Rust core in [`core/`](core/) that reads and writes documents of WriteNow 4 and of WriteNow 2.2 and older (WriteNow opens what it writes, and so does libmwaw), reads and writes RTF, breaks lines as WriteNow does, and replays the lab's recorded keyboard, mouse and editing sessions with WriteNow's results;
- a C interface for the native application shells in [`ffi/`](ffi/);
- a web page in [`web/`](web/) with the core as WebAssembly: writing, styles, tables, pictures, the ruler, notes, headers and footers, find and replace, spelling, page setup, print preview and printing, opening and saving WriteNow documents, RTF and text;
- the macOS application in [`mac/`](mac/), in Swift with AppKit.

## Try it

- **In the browser:** <https://oele.github.io/writethen/>. The page works in the browser alone: documents are opened from and saved to your computer, and nothing is sent anywhere. It also works without a network once it has been open.
- **On Linux, Windows or a Chromebook:** open that page in Chrome or Edge and install it with the button in the address bar. It then has a window of its own and opens `.wn`, `.rtf` and text files.
- **On a Mac** (macOS 13 or later): [the preview release](https://github.com/Oele/writethen/releases/tag/preview). It has no Apple developer signature yet, so open it once and then choose Open Anyway in System Settings, Privacy & Security.

All of them follow every change that passes the tests. They are early versions: keep copies of documents you care about.

To build the page yourself, with Rust and its `wasm32-unknown-unknown` target installed:

```
web/build.sh
python3 -m http.server -d target/web
```

Then open <http://localhost:8000>. The macOS application is built on a Mac with `mac/build.sh`.

`cargo test` tests the core, and `web/test.sh` the page, in a browser. That one needs Node 22 or later, Chrome and `playwright-core`, which can be installed outside the repository:

```
npm install --prefix ~/playwright playwright-core@1.59.1
WRITETHEN_PLAYWRIGHT=~/playwright/node_modules/playwright-core web/test.sh
```

GitHub runs both for every change, and publishes only what passes.

## How it works

1. **Observe.** The original WriteNow 4.0.2 runs in an emulated Macintosh (Basilisk II, System 7.5.5). Scripts drive it with mouse and keyboard, take screenshots and collect the files it saves. See [`harness/`](harness/).
2. **Record.** Every claim about WriteNow's behaviour in [`spec/`](spec/) points to an experiment in [`experiments/`](experiments/) that anyone with the lab set up can run again.
3. **Re-create.** The same scenarios will run against WriteThen, and every difference is work to do. See [`docs/plan.md`](docs/plan.md).

We observe behaviour only. We never disassemble or decompile WriteNow, and this repository contains no code, artwork, fonts, manuals or screenshots from the original product. See [`docs/ground-rules.md`](docs/ground-rules.md).

## Not affiliated

WriteThen is an independent project, inspired by WriteNow. It is not affiliated with or endorsed by the original developers, publishers or rights holders of WriteNow. "WriteNow" is used here only to name the program whose behaviour we study.

## License

Apache License 2.0, see [LICENSE](LICENSE). The letters of the Classic appearance, in [`font/`](font/), were drawn for WriteThen and come under it too. The word list in [`words/`](words/) comes from SCOWL and has its own, similarly free terms: see [words/COPYRIGHT](words/COPYRIGHT).
