# Working on WriteThen

Read [docs/ground-rules.md](docs/ground-rules.md) first. In short: observe WriteNow's behaviour only, never disassemble it, and never commit anything that came from the original (screenshots, files it saved, manual text, art). This repository is public.

- Repository text, code and commits are in English.
- The private lab lives at `$WRITETHEN_LAB` (see [harness/README.md](harness/README.md)). Paths, host names and personal details stay out of the repository.
- A behaviour goes into `spec/` only after an experiment in `experiments/` has shown it; say how often it was run. Keep open questions in the spec file they belong to.
- Experiments start from a fresh boot (`harness/wn start`), so they never depend on each other.
- Before a commit: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`; after a change that the web page shows also `web/test.sh` (see README.md). A change to the page brings its test in `web/tests/`, which asserts what the spec says.
- A change to the Mac application goes to a branch `try/NAME` first: GitHub runs `WriteThen --selftest` there without publishing, and shows where a crash comes from. It brings its step in `SelfTest.swift`, or in `CrashTest.swift` if the application has to be ended and started again for it (`mac/crash-test.sh`).
- Main gets the very commit that a branch `try/NAME` has tried. If all jobs succeeded there (the run is green also when one did not), main tests nothing again and publishes what was built there.
- A change to `desktop/`, or to what the page does in it, is tried out with `desktop/build.sh` and `desktop/test.sh`, and brings its step in `desktop/src/selftest.rs`. Look at the pictures it leaves in `target/desktop/selftest`.
- Plans and progress live in [docs/plan.md](docs/plan.md).
