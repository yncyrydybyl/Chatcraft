# ChatCraft

ChatCraft is a native community chat client written in pure Rust. It follows the
"Craft app" approach: built from scratch, **native egui, no Electron, no web view**,
and it can also compile to WebAssembly. It uses the decentralised **Matrix** protocol
through [`matrix-rust-sdk`](https://github.com/matrix-org/matrix-rust-sdk).

The layout is the familiar community-chat one: a server rail, a channel sidebar, a
message pane, and a member list. Underneath, everything is plain Matrix:

| ChatCraft      | Matrix                                       |
|----------------|----------------------------------------------|
| Server         | top-level space (`m.space`)                  |
| Category       | sub-space inside a server                    |
| Channel        | room listed as an `m.space.child`            |
| Home / DMs     | direct rooms and rooms that are in no space  |
| Voice channel  | room of type `org.matrix.msc3417.call`       |
| Thread         | `m.thread` relation                          |
| Reply          | `m.in_reply_to`                              |
| Reaction       | `m.reaction` annotation                      |
| Edit           | `m.replace` relation                         |
| Pin            | `m.room.pinned_events`                       |

![ChatCraft channel view](docs/channel.png)

![Threads](docs/thread.png)

## Performance (Phoenix-style goals)

Discord's "Phoenix" project rewrites its client in Rust to replace Electron and React Native. Its publicly
stated goals are faster performance and lower memory use. ChatCraft aims for the same targets: a native
client that stays small, starts fast, and does no work when nothing changes.

How it gets there:

- **Virtualized timeline.** Only the rows in view (plus 400 px of overscan) are laid out each frame.
  Off-screen rows use cached measured heights, so frame cost stays flat as history grows.
- **Event-driven repaint.** The UI redraws only on input, backend events or a scheduled wake-up. The
  backend says when it next needs to run instead of keeping the UI spinning.
- **Off-thread networking.** Matrix sync, crypto and storage run on a Tokio thread. The UI thread only
  drains a channel.
- **Lean release build.** Thin LTO, one codegen unit, stripped binary.

Measured with `chatcraft --bench 5000`: a release build under Xvfb with software OpenGL (llvmpipe), demo
backend, 5,000 messages loaded, jumping to a random message every frame:

| Metric                               | Result            |
|--------------------------------------|-------------------|
| Startup to first frame               | ~56–120 ms        |
| UI time per frame, 5,000 msgs (mean) | ~1.0 ms (p95 1.5) |
| Frames drawn while idle, 3 s         | 4                 |
| Resident memory (RSS)                | ~126–132 MB       |

A/B test with 500 messages: laying out every row costs **5.5 ms/frame**, the virtualized timeline
**0.57 ms/frame**. With 5,000 messages the non-virtualized path did not finish 180 frames within five
minutes. Reproduce it with `CHATCRAFT_NO_VIRTUALIZE=1 chatcraft --bench 500`. Live numbers are under
**Settings → Performance**.

These are demo-backend numbers on a headless test machine, not a like-for-like comparison with any other
client. A Matrix account's memory use grows with its state store and crypto store.

## Run it

```sh
cargo run --release              # log in to any Matrix homeserver
cargo run --release -- --demo    # offline demo community, no account needed
cargo run --release -- --bench 5000   # scripted performance report (JSON)
```

You can also click **Try the offline demo** on the login screen. On Linux, the
build needs the usual winit runtime libraries (X11 or Wayland, plus `libxkbcommon`).

### Inventory

Any channel can hold crates: what is in them, where they are, who has them, with photos. Press 📦 in the
channel header, or type `/inventory hdmi` or `/move 00A3 Hall 3`. Everything is end-to-end encrypted and
searched on your device. Members can move crates, moderators can change everything.
`cargo run --release -- --demo --inventory` shows 500 sample crates.
It also runs as a widget in Element and can be linked to a c-base crates site:
[integrations/django-crates](integrations/django-crates/README.md).
How it works: [docs/inventory/matrix-store](docs/inventory/matrix-store/README.md).

### Web build (demo backend)

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk
cd crates/chatcraft-app && trunk serve
```

In the browser, the app runs the offline demo backend. The Matrix backend is
native-only for now (see the roadmap).

### Android build (demo backend)

Like the web build, the Android app runs the offline **demo backend** only — the
Matrix stack (sqlite + aws-lc-rs) is not cross-compiled. It ships as a
NativeActivity (`cargo-apk`, `android-native-activity`), with `android_main` in
[`crates/chatcraft-app/src/lib.rs`](crates/chatcraft-app/src/lib.rs).

```sh
rustup target add aarch64-linux-android
cargo install cargo-apk
# Android SDK + NDK must be installed; point to them:
export ANDROID_HOME=/path/to/android-sdk
export ANDROID_NDK_ROOT="$ANDROID_HOME/ndk/26.3.11579264"

./scripts/build-apk.sh            # stripped, self-signed release APK
```

The script builds the release `.so`, packages it into an aligned APK and signs it
with a throwaway keystore it generates under `target/` (never committed). The
result is sideload-ready: `adb install target/chatcraft-release.apk`.

## Features

**Accounts and sync**
- Password login and registration (handles the dummy UIAA step); you can type a full `@user:server` id
- Session persistence and auto-restore, with a SQLite state store
- End-to-end encryption through the sqlite crypto store; encrypted rooms decrypt transparently
- Sync status indicator; automatic retry when the connection drops

**Servers and channels**
- Spaces become servers, sub-spaces become collapsible categories, and rooms become channels
- Unread markers, mention badges per channel and per server, and read receipts
- Create servers (spaces) and text, announcement or voice channels, wired up with `m.space.child` / `m.space.parent`
- Join by alias, room id or matrix.to link; accept or decline invites; leave
- Rename channels, set the topic, invite, kick, ban
- Direct messages: the Home inbox, sorted by recent activity, with presence and status

**Messages**
- Markdown: **bold**, *italic*, ~~strike~~, `code`, fenced code blocks with a copy button, quotes, ||spoilers||, links, @mentions
- Messages from the same sender are grouped, with day separators and hover timestamps
- Replies with a jump-to-original link; threads in a side panel with a thread composer
- Reactions: aggregated chips, toggle on click, a quick-react bar, and an emoji picker with search and recents
- Editing (also with ↑ in an empty composer), deleting, pinning, copying text, link or id
- Local echo with sending, failed, retry and discard states
- Attachments: image previews (authenticated and encrypted media), file, audio and video cards; upload by dialog or drag & drop
- Infinite scroll back through history
- Typing indicators, sent and shown
- System events (joins, leaves, renames, topic changes), which you can hide

**Composer**
- Enter sends, Shift+Enter adds a newline, Esc cancels a reply or edit
- Slash commands with autocomplete: `/me /shrug /tableflip /spoiler /join /leave /nick /topic /invite /kick /ban /dm /create /voice /status /help`
- Autocomplete for `@mention` and `:emoji:` (Tab), and `:shortcode:` expansion

**App**
- Multiple accounts: switch between signed-in Matrix accounts from the user panel, add another without logging out, and log out one account while keeping the rest
- Quick switcher (Ctrl/⌘+K), Alt+↑/↓ channel navigation
- Member list grouped by role (from power levels) and presence, with profile cards (message, mention, kick, ban)
- Search through loaded history, in this channel or everywhere
- Pinned messages panel
- Settings: display name, status and presence, themes (Slate / Midnight / Paper), zoom, compact mode, privacy toggles
- Preferences persist between runs

## Architecture

```
crates/
  chatcraft-core     backend-agnostic: model, Command/Event protocol, Store,
                     markdown parser, slash commands, emoji, offline demo backend
  chatcraft-matrix   matrix-sdk backend on a Tokio thread; JSON event conversion
  chatcraft-app      eframe/egui UI (native + wasm)
```

The UI never calls Matrix directly. It sends `Command`s and applies `Event`s to a
`Store`, so the UI stays single-threaded and the same code works against the Matrix
backend, the demo backend, and in tests. Event conversion works on raw JSON, so it
tolerates unknown fields and is unit-tested without a homeserver.

```sh
cargo test --workspace
```

## Roadmap / not yet implemented

Tested against a real homeserver, [ESS Community](checks/ess/README.md): 23 of 23 smoke steps pass (login through MAS, servers, invites, messages, threads, reactions, uploads, encrypted DMs, session restore).

A feature-by-feature comparison with Discord Phoenix, with a ChatCraft screenshot for every feature and sourced status for Phoenix, is in [docs/phoenix-vergleich](docs/phoenix-vergleich/index.html) (German).

Measured with [Craft Anything](https://github.com/storytold/craft-anything): 28 of 39 expected features are backed by evidence. See [checks/craft-anything](checks/craft-anything/README.md) for the gap list and how to re-run it.

- Voice and video: voice channels appear and can be created, but calling (MatrixRTC / Element Call) is not implemented yet
- Device verification and key backup UI (E2EE works, but cross-signing has to be done from another client for now)
- SSO / OIDC login (including MAS's next-gen auth; password login through MAS works), sliding sync, push notifications
- Server-side search, custom emoji and stickers, link previews, GIF picker
- Per-channel notification settings and desktop notifications, role editor, message forwarding, polls
- Matrix backend in the browser (matrix-sdk with IndexedDB)

## License

MIT OR Apache-2.0
