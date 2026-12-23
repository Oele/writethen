# WriteThen

WriteThen is an open-source word processor that aims to behave like **WriteNow**, the fast, compact word processor for the classic Macintosh (T/Maker, 1980s–1990s). The goal is a faithful re-creation of how WriteNow worked: editing, selection, the ruler, styles, pagination, footnotes, headers and footers, and its file format. It runs on modern systems, macOS first, with Linux, Windows and the web to follow.

**Status:** a core and a web page to try it in; the macOS application is being built. What exists:

- a specification of WriteNow's behaviour in [`spec/`](spec/): menus, dialogs, the file format, line breaking, keyboard and mouse, editing and undo, find and replace, printing, each backed by experiments;
- a Rust core in [`core/`](core/) that reads and writes WriteNow 4 documents (WriteNow opens what it writes, and so does libmwaw), breaks lines as WriteNow does, and replays the lab's recorded keyboard, mouse and editing sessions with WriteNow's results;
- a C interface for the native application shells in [`ffi/`](ffi/);
- a web page in [`web/`](web/) with the core as WebAssembly: writing, styles, tables, pictures, the ruler, notes, headers and footers, find and replace, spelling, page setup, print preview and printing, opening and saving WriteNow 4 documents;
- the beginnings of the macOS application in [`mac/`](mac/), in Swift with AppKit.

## Try it

With Rust and its `wasm32-unknown-unknown` target installed:

```
web/build.sh
python3 -m http.server -d target/web
```

Then open <http://localhost:8000>. The page works in the browser alone: documents are opened from and saved to your computer, and nothing is sent anywhere.

## How it works

1. **Observe.** The original WriteNow 4.0.2 runs in an emulated Macintosh (Basilisk II, System 7.5.5). Scripts drive it with mouse and keyboard, take screenshots and collect the files it saves. See [`harness/`](harness/).
2. **Record.** Every claim about WriteNow's behaviour in [`spec/`](spec/) points to an experiment in [`experiments/`](experiments/) that anyone with the lab set up can run again.
3. **Re-create.** The same scenarios will run against WriteThen, and every difference is work to do. See [`docs/plan.md`](docs/plan.md).

We observe behaviour only. We never disassemble or decompile WriteNow, and this repository contains no code, artwork, fonts, manuals or screenshots from the original product. See [`docs/ground-rules.md`](docs/ground-rules.md).

## Not affiliated

WriteThen is an independent project, inspired by WriteNow. It is not affiliated with or endorsed by the original developers, publishers or rights holders of WriteNow. "WriteNow" is used here only to name the program whose behaviour we study.

## License

Apache License 2.0, see [LICENSE](LICENSE). The word list in [`words/`](words/) comes from SCOWL and has its own, similarly free terms: see [words/COPYRIGHT](words/COPYRIGHT).
