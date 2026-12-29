# Microsoft's Store

Who installs WriteThen from Microsoft's Store gets no warning, and gets new versions by itself. **It is [there](https://apps.microsoft.com/detail/9P1SCS33Z9HW) since 28 December 2026**, a day after it was handed in. The package is made and tried out with every change; that of a release has to be handed in by hand ([a next version](#a-next-version)).

What is said here of Microsoft's rules and screens was read at Microsoft on 26 December 2026; the page is behind each, with the day that it was last changed. Read it again before you rely on it.

## The package

`desktop/windows/store/pack.ps1`, the last step of `desktop/windows/build.sh`, puts the very program of the zip and the installer in `target/desktop/WriteThen-windows-x64.msix`. In `desktop/windows/store/` are:

- `identity.txt`: who WriteThen is in the Store. The Store refuses a package that has it otherwise.
- `AppxManifest.xml`: what Windows is to know. WriteThen is an ordinary program there, with the rights of its user (`runFullTrust`), for Windows 10 version 2004 and later. It opens `.wn`, `.mw`, `.rtf` and `.docx`, as the installer has it. It takes no type from another program; Windows 11 may ask once which of the two is to open a `.docx` or `.rtf`, as after the installer.
- `strings/`: what Windows shows of it, in English and Dutch.

The pictures are made from `writethen.ico`, so in the end from `mac/icon.svg`. The package is not signed: the Store does that ([package requirements](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/app-package-requirements), 2026-08-24). Windows installs no package without a signature, so this file is of use to the Store only and is not offered as a download.

**Its version is 1.0.BUILD.0**, with the number of commits for BUILD, as in *About* and in the installer. The Store wants four numbers of which the first is not 0 and the last is, and gives people the highest (the same page). So 0.1.BUILD, as elsewhere, cannot be; BUILD is what rises, and the 1.0 before it says nothing and stays until WriteThen itself has a version above it. No number may be above 65,535.

**ARM.** The package is for 64-bit Intel and AMD. Windows 11 on ARM runs it too, which is tried on GitHub's `windows-11-arm`, only not as fast as it could be. One for ARM takes a second program (`aarch64-pc-windows-msvc`), the same package with `ProcessorArchitecture="arm64"`, and both in one `.msixbundle`. It can come later, and nobody would notice but by the speed.

## What is different in such a package

| | |
|---|---|
| Preferences, places of windows | Windows gives a package its own private `AppData`, in `%LOCALAPPDATA%\Packages\…\LocalCache`, and removes that with the package. Where the installer's version has been, its folders are there already: then both use those, and nothing is removed ([how it works](https://learn.microsoft.com/en-us/windows/msix/desktop/desktop-to-uwp-behind-the-scenes), 2026-10-12, does not say that of new files; it was measured on Windows Server 2022, 2025 and Windows 11). |
| What the user wrote: documents that were not saved, the default document, learned words | In `%USERPROFILE%\.writethen`, which no version removes. The first time, what the installer's version kept comes along. From then on the installer's version uses this folder too. |
| WebView2 | Part of Windows 11, and on nearly every Windows 10 ([distribution](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution), 2026-10-02). The Store does not install it: a package can ask for it only outside the Store. Where it is missing WriteThen says so, and offers Microsoft's download, as always. |
| The installer's version beside it | They are one program to the user: the second one started hands its files to the first. There are two entries in the Start menu, until one is removed. Nothing is lost by that, whichever it is. |
| A newer version | Comes from the Store, when WriteThen is not running. |

`desktop/windows/test-store.ps1` tries out all of this (job `windows`): it signs the package with a certificate that is made for the occasion, starts WriteThen from the Start menu, runs the self-test within the package, puts a newer version over it, and removes it. It also lets Microsoft's [App Certification Kit](https://learn.microsoft.com/en-us/windows/uwp/debug-test-perf/windows-desktop-bridge-app-tests) (2025-07-17) look at the package, as whoever admits it to the Store does. That passes it, with one remark on a test that is optional: the program could start others. That matters in Windows' S mode only, and WriteThen does not.

## The first time

The owner does this, once. An AI agent must not make the account ([opening an account](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account), 2026-10-29).

1. **An account** at <https://storedeveloper.microsoft.com>, as an individual developer. That is free if one begins there, takes a personal Microsoft account, and asks for an identity document and a photograph of one's face ([what is new](https://learn.microsoft.com/en-us/windows/apps/publish/whats-new-individual-developer), 2026-04-18). It is for people who do this beside their work; it cannot become a company's account later. For customers there is a *publisher display name*, which one chooses, and the address for support.
2. **The name**: *New product* ▸ *MSIX or PWA app* ▸ `WriteThen`. It stays reserved for three months without a package.
3. **The identity**: *Product management* ▸ *Product identity* shows the three lines that are in `desktop/windows/store/identity.txt`. They are public, as they are in every package.
4. **The submission**, with a page for each part:
   - *Pricing and availability*: all markets, free.
   - *Properties*: category *Productivity*. It does access personal information, as the Store counts every program with the rights of its user ([10.5.1](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies)); the policy is [privacy.md](privacy.md). Website and support: this repository and its issues.
   - *Age ratings*: a list of questions. WriteThen has none of what they ask for: no violence, no talk with others, no purchases, no place that is passed on.
   - *Packages*: `WriteThen-windows-x64.msix`, as below.
   - *Store listings*: English and Dutch, each with a description, at least one picture of 1366 × 768 or more, and at most seven search terms.
   - *Submission options*: why it needs `runFullTrust`, and a word for whoever tries it out.
5. *Submit to the Store*. It is looked at within three working days ([certification](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/app-certification-process)).

## Without opening the Store

Microsoft makes a small installer for every free application in its Store, signed by Microsoft: <https://get.microsoft.com/installer/download/9P1SCS33Z9HW> downloads `WriteThen Installer.exe` at once ([how it works](https://learn.microsoft.com/en-us/windows/apps/distribute-through-store/how-to-use-store-web-installer-for-distribution)). It gets the same package from the Store and opens WriteThen.

It was tried on 29 December 2026 on GitHub's `windows-11-arm`, with SmartScreen as Windows has it and the file marked as one from the internet. WriteThen was open 22 seconds after the installer was started, without a warning, a question or a Microsoft account. On the same computer our own `WriteThen-windows-x64-setup.exe` brought *Windows protected your PC*. Those computers of GitHub do not let the Store reach Windows Update, through which it installs. With that rule still there the installer only opened the Store. On Windows Server, which has no Store, it opened the page in Edge. Not tried: Windows 10, and the download in Edge itself.

Signing our own installer would not take the warning away at first. Windows shows it until enough people have used a file, or others with the same signature, without harm ([reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation), read on 29 December 2026).

## A next version

By hand, with a program that main has published:

1. On GitHub, *Actions* ▸ the run of `check` on main or on the branch that main got ▸ *Artifacts* ▸ `windows-package`. It is there for five days, and holds the `.msix`.
2. In Partner Center: WriteThen ▸ *Start update* ▸ *Packages* ▸ drop the file, remove the older one ▸ *Submit to the Store*. All else stays as it was.

A version cannot be taken back, only followed by one with a higher number ([packages](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/upload-app-packages)). Every version is looked at again, so a version a week is more sensible than one for every change.

**By itself** it can go too, since Microsoft has a command, `msstore`, for free products ([GitHub Actions](https://learn.microsoft.com/en-us/windows/apps/publish/msstore-dev-cli/github-actions)). That is a proposal, and nothing of it is built. It takes a Microsoft Entra directory, which Partner Center makes for nothing (*Account settings* ▸ *Tenants*); in it an application with the role *Manager*; and four secrets at GitHub: the directory's, the application's and the seller's number, and the application's key, which runs out and has to be made anew, after two years at most. The step itself is `msstore publish WriteThen-windows-x64.msix -id …` after a release was published. Whoever has that key can publish as the owner, so it belongs to an environment that only a release from main can use.

## Rules that touch WriteThen

From the [Store policies](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies), version 7.20 of 22 October 2026, and the [App Developer Agreement](https://go.microsoft.com/fwlink/?linkid=528905), version 8.11:

- **Open source, for free**: allowed. There is no rule of its own for it any more. Our licence is the program's, and `Licenses.txt` with those of others is in the package.
- **WriteNow's name**: the description may say what WriteThen re-creates, if it is plain that it is somebody else's program and that nobody of its makers has to do with this (10.1.1, 11.2). It may not be a search term, and neither may *Word* or *MacWrite*, *free* or a price: at most seven terms, and no names of other products (10.1.3).
- **Privacy**: a program like this must have a policy, also if it collects nothing (10.5.1).
- **Removing it** has to be clean and clear (10.2.7). What the user wrote stays, so the description says where.
- **A second language** of the page needs a description of its own (10.7).
- **Written with AI**: there is no rule about code. What is there (11.16) is about programs that make text or pictures with AI for their users, which WriteThen does not.
- **What others see**: the publisher display name and the address for support. Phone and home address are not on the page, and are optional for an individual ([support info](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/support-info)); the display name and the e-mail address go to IARC, which gives the age rating. A program of somebody who trades, or a name that looks like a company's, needs a company's account, which shows an address (10.14).
