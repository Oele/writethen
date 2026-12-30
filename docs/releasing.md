# Releases

Every change that passes its tests on `main` is published: the web page at once, the applications in the release [preview](https://github.com/Oele/writethen/releases/tag/preview), where each build takes the place of the one before it. Nobody who has WriteThen is told of that. A *release* is one of those builds, chosen on purpose, about once a week: the applications tell their users of it, and it stays where it is.

A build is known by its number, the number of commits up to it: `git rev-list --count HEAD`.

## Making one

1. Write in [new.md](new.md) what is new for a user since the last release, in English and in Dutch, and have that on `main`.
2. Try the build that is in [preview](https://github.com/Oele/writethen/releases/tag/preview) since then.
3. Put the tag on that commit, and push only that:

   ```
   git fetch origin
   build=$(git rev-list --count origin/main)
   git tag release-$build origin/main
   git push origin release-$build
   ```

`release.yml` does the rest, in some minutes. It builds nothing: it takes the five files from `preview`, and waits for those that `main` is still making. It signs the application for the Mac with the key of the updates, makes the lists from which the applications know of the new version, takes the Flatpak that knows where newer ones are (the one in `preview` does not), puts everything in a draft of the release, and publishes that when it is whole. Then it has the site published with the lists beside the page (`site.yml`), and ends when they are there. From then on a Mac finds the new version within a day, and Linux when it next looks for updates.

It refuses a tag that is not on `main` or has another number than its commit, a build that is no longer in `preview`, one that Apple has not approved, one that is older than a release that is there, and a `new.md` that says the same as the last time. Then nothing has happened yet: `git push --delete origin release-N` takes the tag away.

**Microsoft's Store** gets the new version by hand, from the owner: [store.md](store.md#a-next-version). The package is kept for five days.

**The first release** has to follow the commit at once. From that commit on the package for Linux tells apt where new versions are, and as long as nothing is there apt says so as an error. So push both together, when a branch `try/…` has tried that very commit:

```
git tag release-$(git rev-list --count HEAD) HEAD
git push --atomic origin HEAD:main release-$(git rev-list --count HEAD)
```

**When it goes wrong half-way**, as when GitHub does not answer, start its failed job again (*Re-run failed jobs*). It begins anew, and leaves what is there already as it is. Until the release is published nobody sees any of it. If only the site has not come through, *Run workflow* at [site](https://github.com/Oele/writethen/actions/workflows/site.yml) does that once more.

Two releases right after each other wait for each other. If `preview` has gone on to the second build by the time the first one is made, the first one stops, and the second one is enough.

## Withdrawing one

**A bad version is withdrawn by a newer one, never by a lower number.** Sparkle, apt and Flatpak only go on, so whoever has it can only be helped by a build with a higher number: undo the change on `main` (`git revert`), say so in `new.md`, and release the build that comes of that. That takes about as long as the tests do.

If nobody else should get it until then, make it a draft again, and publish the site anew:

```
gh release edit release-N --draft
gh workflow run site.yml
```

The site then has the lists of the release before it, and the files of the bad one cannot be downloaded any more. Whoever has it keeps it until the newer one comes. With the very first release this cannot be done: the site has to have lists from then on, or apt says on every computer with the package that something is wrong. `site.yml` refuses it, and so does `main` when it publishes the page.

Do not delete a release, as long as somebody may want to know what was in it. Never use its number again.

## What the applications look at

| On the site | For | Made by |
|---|---|---|
| `updates/appcast.xml` | the Mac: Sparkle in the application looks there once a day | [mac/appcast.mjs](../mac/appcast.mjs) |
| `linux/` | apt and Flatpak, when they look for updates | [desktop/source.sh](../desktop/source.sh) |

They are kept in the release, in `site.tar.gz`. Whenever `main` publishes the page it puts those of the newest release beside it ([site.sh](../.github/site.sh)), and needs no key for that. When GitHub does not give them it stops, and the site stays as it is.

## The keys

- `UPDATE_KEY`, a secret of the repository: 32 bytes of Ed25519 in base64. The other half is `SUPublicEDKey` in [mac/Info.plist](../mac/Info.plist). An application takes a new version only if this key has signed it. There has to be a copy of it outside GitHub: getting the Macs that have WriteThen to take another key is a long way round ([Sparkle on that](https://sparkle-project.org/documentation/#rotating-signing-keys)).
- `SOURCE_KEY`, a secret of the repository too: an OpenPGP key without a passphrase. The other half is in the package for Linux and in the Flatpak's file. It is as important there, and needs a copy outside GitHub as well.
- The application is also signed with the maker's certificate, and approved by Apple, before it comes in `preview` ([mac/sign.sh](../mac/sign.sh)). A release does not touch that.

[mac/update-test.sh](../mac/update-test.sh) tries out on a Mac, for every change, how an old version becomes a new one, with keys and a list of its own; [desktop/source-test.sh](../desktop/source-test.sh) does that on Linux.
