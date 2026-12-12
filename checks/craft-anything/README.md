# Feature check with Craft Anything

This folder measures ChatCraft against a feature list using
[Craft Anything](https://github.com/storytold/craft-anything) 0.7.0's own tools, rather than a
hand-made list. Every result cites an evidence record that Craft Anything produced and checked.

**Result (2026-12-12): 28 of 39 expectations backed by evidence, 11 gaps.**

## How it works

1. `features.tsv` lists the features expected of a modern community chat client. The list was
   written from public descriptions of such clients; no proprietary client's code, files, logos
   or text were examined.
2. `run.py` builds evidence on **ChatCraft only** (Deep mode is needed to look inside a target,
   and the target is our own build):
   - `native-rust-binary-show` and `app-folder-explain` on the release build: is it pure Rust,
     with no web runtime?
   - `core-feature-find` traces each feature's UI text to the code that uses it in the release
     binary. One feature (categories) has no UI text, so its Matrix mapping source is cited.
   - `core-text-read` on the `--bench 5000` report and the test results.
3. `app-rebuild-claim-check` marks each expectation satisfied only if it cites evidence that
   exists and is intact. Features with no evidence come out as gaps.
4. `core-report-write` writes `results/report.md`.

## Results

| | Feature | Evidence |
|---|---|---|
| ✅ | Pure Rust native program, no Electron/Chromium | rustc 1.97.0, 170 crates; only native code found in the build folder |
| ✅ | Phoenix-style performance | 5,008 messages: 129 MB RSS, 61 ms to first frame, 1.1 ms UI per frame (p95 1.5), 4 frames in 3 s idle |
| ✅ | Unit tests | 25 passed, 0 failed |
| ✅ | Servers, text channels, categories, direct messages | UI text traced in binary; categories from `rooms.rs` |
| ✅ | Threads, replies, reactions, emoji picker with recents, editing, pins | UI text traced in binary |
| ✅ | Search with jump-to, quick switcher, member list with roles, presence and status | UI text traced in binary |
| ✅ | Typing indicators, upload with drag and drop, markdown with spoilers, slash commands | UI text traced in binary |
| ✅ | Invites, unread and mark-as-read, multi-account switcher, themes, E2EE, shortcuts, performance panel | UI text traced in binary |
| ❌ | Voice channels: join and talk | none (voice channels can be created, but there's no calling) |
| ❌ | Video calls and screen sharing | none |
| ❌ | Device verification | none |
| ❌ | Per-channel notification settings and mute | none |
| ❌ | Desktop notifications | none |
| ❌ | Role and permission editor | none |
| ❌ | Forward a message | none |
| ❌ | Polls | none |
| ❌ | GIF and sticker picker | none |
| ❌ | Link previews | none |
| ❌ | Single sign-on login | none (matrix-sdk's `sso-login` feature is compiled in, but there's no UI) |

`results/` holds the raw output: `claim-check.json`, `features.json` (hits and evidence id per
feature), `spec.json`, `bench-5000.json`, `tests.log` and `report.md`.

## Limits

- A traced UI string shows the feature is in the build and wired to code, not that it works.
  For that, see [../ess](../ess/README.md): the Matrix backend passes a 23-step smoke test
  against ESS Community.
- Labels of 16 bytes or less are compiled into immediate stores and leave no searchable text,
  so those features are traced through a longer label of the same feature.
- Three gaps had text hits that aren't the feature: matrix-sdk/ruma type names for notifications
  and key forwarding, and ChatCraft's own "Verify this device to read history" notice. They are
  marked as known false positives in `features.tsv`.
- This is not Craft Anything's full Study → Build → Check loop. That loop compares a build with
  the running original, and this check has no original to run.

## Run it again

```sh
cargo build --release
CA_CLI=/path/to/craft-anything-cli DISPLAY=:99 python3 checks/craft-anything/run.py
```

`craft-anything-cli doctor` should report `"healthy": true` first.
