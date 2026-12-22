# WriteThen

WriteThen is an open-source word processor that aims to behave like **WriteNow**, the fast, compact word processor for the classic Macintosh (T/Maker, 1980s–1990s). The goal is a faithful re-creation of how WriteNow worked: editing, selection, the ruler, styles, pagination, footnotes, headers and footers, and its file format. It runs on modern systems, macOS first, with Linux, Windows and the web to follow.

**Status:** research. Nothing usable yet. We are building the tools to observe the original program precisely, and writing down what it does, one verified behaviour at a time.

## How it works

1. **Observe.** The original WriteNow 4.0.2 runs in an emulated Macintosh (Basilisk II, System 7.5.5). Scripts drive it with mouse and keyboard, take screenshots and collect the files it saves. See [`harness/`](harness/).
2. **Record.** Every claim about WriteNow's behaviour in [`spec/`](spec/) points to an experiment in [`experiments/`](experiments/) that anyone with the lab set up can run again.
3. **Re-create.** The same scenarios will run against WriteThen, and every difference is work to do. See [`docs/plan.md`](docs/plan.md).

We observe behaviour only. We never disassemble or decompile WriteNow, and this repository contains no code, artwork, fonts, manuals or screenshots from the original product. See [`docs/ground-rules.md`](docs/ground-rules.md).

## Not affiliated

WriteThen is an independent project, inspired by WriteNow. It is not affiliated with or endorsed by the original developers, publishers or rights holders of WriteNow. "WriteNow" is used here only to name the program whose behaviour we study.

## License

Apache License 2.0, see [LICENSE](LICENSE).
