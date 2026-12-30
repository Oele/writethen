# WriteThen

WriteThen is an open-source word processor that aims to behave like **WriteNow**, the fast, compact word processor for the classic Macintosh (T/Maker, 1980s–1990s). The goal is a faithful re-creation of how WriteNow worked: editing, selection, the ruler, styles, pagination, footnotes, headers and footers, and its file format. It runs on modern systems: macOS, Linux, Windows and the web.

**<https://writethen.org>** shows it with pictures.

**Status:** applications for macOS, Linux and Windows and a web page that can be tried, all unfinished: [docs/features.md](docs/features.md) lists what each has. What exists:

- a specification of WriteNow's behaviour in [`spec/`](spec/): menus, dialogs, the file format, line breaking, keyboard and mouse, editing and undo, find and replace, printing, each backed by experiments;
- a Rust core in [`core/`](core/) that reads and writes documents of WriteNow 4 and of WriteNow 2.2 and older (WriteNow opens what it writes, and so does libmwaw), reads and writes RTF, MacWrite and Word documents (.docx), breaks lines as WriteNow does, and replays the lab's recorded keyboard, mouse and editing sessions with WriteNow's results;
- a C interface for the native application shells in [`ffi/`](ffi/);
- a web page in [`web/`](web/) with the core as WebAssembly: writing, styles, tables, pictures, the ruler, notes, headers and footers, find and replace, spelling, page setup, print preview and printing, opening and saving documents of WriteNow and Word, RTF and text;
- the macOS application in [`mac/`](mac/), in Swift with AppKit;
- the applications for Linux and Windows in [`desktop/`](desktop/): the web page in windows of its own, with files, fonts, the clipboard and printers as a program has them, on Linux with GTK and WebKitGTK, on Windows with WebView2;
- all of them in English and in Dutch, from one table for each language in [`i18n/`](i18n/).

## Try it

- **In the browser:** <https://oele.github.io/writethen/>. The page works in the browser alone: documents are opened from and saved to your computer, and nothing is sent anywhere. It also works without a network once it has been open. Every change is tried out in Chrome and in Safari (27.2, on macOS 15).
- **On Linux** (Ubuntu 22.04, Debian 12 and later, and what is made from them): `WriteThen-amd64.deb` from [the preview release](https://github.com/Oele/writethen/releases/tag/preview). Open it with the software centre, or install it with `sudo apt install ./WriteThen-amd64.deb`. It asks for no network. [New versions](#new-versions) come with the system's updates.
- **On another Linux** that has Flatpak: open [WriteThen.flatpakref](https://oele.github.io/writethen/linux/WriteThen.flatpakref) with the software centre, or type `flatpak install https://oele.github.io/writethen/linux/WriteThen.flatpakref`. That gets GNOME's libraries from Flathub if they are not there yet, and [new versions](#new-versions) come with the updates. It has no network either, and sees no files but those you choose, open or drop. `WriteThen.flatpak` from the preview release is the same program as a file, for who wants the newest build; that one gets no updates.
- **On Windows** (10 or 11, 64-bit Intel or AMD): [WriteThen Installer.exe](https://get.microsoft.com/installer/download/9P1SCS33Z9HW), which Microsoft makes and signs. It installs WriteThen from the [Microsoft Store](https://apps.microsoft.com/detail/9P1SCS33Z9HW) without warnings, and the Store keeps it up to date with the official releases. Or `WriteThen-windows-x64-setup.exe` from the same release as above, which needs no administrator, or `WriteThen-windows-x64.zip`, whose program runs without being installed. They are not signed, so Edge and Windows warn. In Edge's list of downloads: the three dots, Keep, the arrow at Delete, Keep anyway, Open file. In the blue window that may follow: More info, Run anyway. WriteThen is tested automatically on Windows Server 2025, and was tried by hand on Windows 11 on a computer with an ARM processor, not yet on an ordinary PC with Windows 10 or 11.
- **On a Chromebook:** open the page in Chrome and install it with the button in the address bar. It then has a window of its own and opens `.wn`, `.docx`, `.rtf` and text files.
- **On a Mac** (macOS 13 or later): [WriteThen.zip](https://github.com/Oele/writethen/releases/download/preview/WriteThen.zip), from the same release. It is signed, and Apple looks each build over, so macOS only asks once whether to open a program from the internet. It tells you when there is a [new version](#new-versions).

**Help ▸ WriteThen Guide** explains how it is used, in all of them and [on the web](https://oele.github.io/writethen/guide/).

The preview release and the web page follow every change that passes the tests. They are early versions: keep copies of documents you care about.

### New versions

About once a week at most a build is [released](docs/releasing.md) on purpose, and offered to whoever has an older one. Your documents and settings stay as they are.

**On a Mac** WriteThen asks this project's page at GitHub once a day whether there is one, and sends nothing about you or your documents with that. If there is, it says what is new, and installs it when you agree. For that it has to be in your Applications folder. It does not look any more when you take away the check mark at *Look for a new version once a day* in its settings.

**On Linux** a new version comes with the ordinary updates of the system, among those of the other programs. A WriteThen that is open goes on as it was until you close it. If WebKitGTK was among the updates it opens no new window until then, and says so.

- **The package** tells the system once where new versions are, in `/etc/apt/sources.list.d/writethen.sources`, as the packages of other makers do. Whoever has an older package, which does not do that, downloads it once more. Ubuntu's Software Updater, Linux Mint's Update Manager and GNOME Software on Debian then show WriteThen with their updates, and install it when you agree; in a terminal it is `sudo apt update && sudo apt upgrade`. What Ubuntu and Debian install without asking (`unattended-upgrades`) is only their own: WriteThen is not in it. An upgrade of Ubuntu itself to its next version switches off all sources that are not Ubuntu's, this one too. Switch it on again in Software & Updates, where it is called *New versions of WriteThen* under Other Software.
- **The Flatpak** from `WriteThen.flatpakref` is updated with your other Flatpaks: GNOME Software does that by itself unless you told it not to, Linux Mint's Update Manager shows it, and in a terminal it is `flatpak update`. `WriteThen.flatpak` from the preview release knows no address. To go over to the other, remove it first, which leaves your settings: `flatpak uninstall org.writethen.WriteThen`, and then the line above.

**No updates on Linux?** Remove `/etc/apt/sources.list.d/writethen.sources`, or write `Enabled: no` in it. No later version puts it back. It also goes when you remove WriteThen. For the Flatpak it is `flatpak mask org.writethen.WriteThen`, and after removing it `flatpak remote-delete writethen` takes the address away.

The source is signed with the key `137B AD79 FBB0 2F83 FD94  74EF A7C5 B472 EDB3 3E20`, which the package has in `/usr/share/keyrings/writethen-archive-keyring.pgp`, and the Flatpak's file in itself.

To build the page yourself, with Rust and its `wasm32-unknown-unknown` target installed:

```
web/build.sh
python3 -m http.server -d target/web
```

Then open <http://localhost:8000>. The macOS application is built on a Mac with `mac/build.sh`, and the package for Linux with `desktop/build.sh`, which needs `libwebkit2gtk-4.1-dev`.

`cargo test` tests the core, and `web/test.sh` the page, in a browser. That one needs Node 22 or later, Chrome and `playwright-core`, which can be installed outside the repository:

```
npm install --prefix ~/playwright playwright-core@1.65.1
WRITETHEN_PLAYWRIGHT=~/playwright/node_modules/playwright-core web/test.sh
```

The same tests run in Playwright's WebKit, which is close to Safari, and in its Firefox (`web/test.sh` says how), and on a Mac `web/tests/safari.mjs` tries the page out in Safari itself, which it quits and starts anew.

`desktop/test.sh` types and clicks through the Linux application on a screen that nobody sees; its first lines say what it needs. `desktop/flatpak.sh` makes the Flatpak of the package, and `desktop/flatpak-test.sh` tries that out. `desktop/source.sh` makes the source for updates of both, and `desktop/source-test.sh` has apt and Flatpak go from one version to the next with it. On Windows, `desktop/windows/build.sh` makes the program, a zip with it, an installer and a package for Microsoft's Store, where WriteThen is not yet ([docs/store.md](docs/store.md)); its first lines say what it needs. `target/release/writethen.exe --selftest FOLDER` tries the program out, for which it takes over the keyboard, the mouse and the screen for some minutes, and `desktop/windows/test-setup.ps1` the installer.

GitHub runs all of them for every change, and publishes only what passes.

The guide is in [`docs/guide/`](docs/guide/), and each program takes it from there. `docs/guide/pictures.sh` makes its pictures and its table of keys from the page, with the same Node and Chrome; `web/tests/guide.test.mjs` fails when a command of the menus is missing in it. The Dutch pages are in `docs/guide/nl/`, and `docs/guide/behind.sh` says which of them are behind the English ones ([i18n/README.md](i18n/README.md) has more).

## How it works

1. **Observe.** The original WriteNow 4.0.2 runs in an emulated Macintosh (Basilisk II, System 7.5.5). Scripts drive it with mouse and keyboard, take screenshots and collect the files it saves. See [`harness/`](harness/).
2. **Record.** Every claim about WriteNow's behaviour in [`spec/`](spec/) points to an experiment in [`experiments/`](experiments/) that anyone with the lab set up can run again.
3. **Re-create.** The same scenarios will run against WriteThen, and every difference is work to do. See [`docs/plan.md`](docs/plan.md).

We observe behaviour only. We never disassemble or decompile WriteNow, and this repository contains no code, artwork, fonts, manuals or screenshots from the original product. See [`docs/ground-rules.md`](docs/ground-rules.md).

## Not affiliated

WriteThen is an independent project, inspired by WriteNow. It is not affiliated with or endorsed by the original developers, publishers or rights holders of WriteNow. "WriteNow" is used here only to name the program whose behaviour we study.

## License

Apache License 2.0, see [LICENSE](LICENSE). The letters of the Classic look, in [`font/`](font/), were drawn for WriteThen and come under it too. The word lists in [`words/`](words/) come from SCOWL (English) and OpenTaal (Dutch) and have their own, similarly free terms: see [words/COPYRIGHT](words/COPYRIGHT). What the core knows of Unicode's characters comes from two Rust crates, unicode-segmentation and unicode-normalization (MIT or Apache 2.0), and in them from Unicode's data files: see [core/LICENSE-UNICODE](core/LICENSE-UNICODE). Word documents are packed and unpacked by a third, miniz_oxide (MIT, Zlib or Apache 2.0). The Mac application has [Sparkle](https://sparkle-project.org) in it, which installs new versions (MIT, and similar terms for parts of it): see [mac/LICENSE-SPARKLE](mac/LICENSE-SPARKLE).
