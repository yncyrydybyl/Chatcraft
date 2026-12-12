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

## Run it

```sh
cargo run --release              # log in to any Matrix homeserver
cargo run --release -- --demo    # offline demo community, no account needed
```

You can also click **Try the offline demo** on the login screen. On Linux, the
build needs the usual winit runtime libraries (X11 or Wayland, plus `libxkbcommon`).

### Web build (demo backend)

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk
cd crates/chatcraft-app && trunk serve
```

In the browser, the app runs the offline demo backend. The Matrix backend is
native-only for now (see the roadmap).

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

- Voice and video: voice channels appear and can be created, but calling (MatrixRTC / Element Call) is not implemented yet
- Device verification and key backup UI (E2EE works, but cross-signing has to be done from another client for now)
- SSO / OIDC login, sliding sync, push notifications
- Server-side search, custom emoji and stickers, link previews, GIF picker
- Matrix backend in the browser (matrix-sdk with IndexedDB)

## License

MIT OR Apache-2.0
