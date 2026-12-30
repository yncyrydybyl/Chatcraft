# Games, virtual worlds, whiteboards and other real-time apps on Matrix

State as checked on 2026-12-30. "Source read" means the repository was cloned and the identifiers were seen in its code. "Last commit" means the newest commit on the default branch at that date. No app was run.

**Overview**

| Project | Kind | Last commit | Custom room type (`m.room.create` → `type`) | Durable state | Realtime path |
|---|---|---|---|---|---|
| Third Room | 3D worlds | 2023-07-11, team disbanded | `org.matrix.msc3815.world`, `org.matrix.msc3815.profile` | state events + `mxc://` media | WebRTC full mesh (MSC3401) |
| Buzzar (Third Room fork) | 3D worlds | 2026-12-23, active | `org.matrix.msc3815.world` | state events, account data, media | LiveKit (default) or mesh |
| Hacker Town | tile MMO, proof of concept | 2023-05-26, dormant | `de.chrpaul.city.character`, `de.chrpaul.city.lobby` | state event per character room | HTTP + websocket game server |
| NeoBoard (widget) | whiteboard | 2026-12-29, active | none | timeline snapshots/chunks + pointer state event | LiveKit/MatrixRTC, earlier WebRTC mesh |
| NeoBoard Standalone | whiteboard client | 2026-12-29, active | none | same as NeoBoard | same |
| TheBoard | whiteboard | 2026-11-17, active again | none; marker state event `com.github.TheBoard` | one timeline event per stroke | Matrix timeline itself |
| St. Petersburg widget | board game | 2022-03-05, dormant | none (widget) | one state event holding the whole game | Matrix state |
| Matrix-Chess | chess client | 2023-04-07, dormant | none | timeline events with relations | Matrix timeline |
| AlexGames (matrix-widget branch) | board games | branch 2024-10-10; main 2026-07-03 | none (widget) | custom timeline event | Matrix timeline |
| Matrix Activities | game launcher widget + bot | 2026-12-23, active | none (widget + bot) | SQLite on own server | own server |
| Godot MatrixRTC games/plugin | realtime games | 2026-02-17 / 2026-02-11 | none (widget) | none | MatrixRTC/LiveKit data |
| mxgame | hackathon library | 2016-10-15, abandoned | none | `m.room.game` timeline events from a bot | Matrix timeline |

## Third Room: which room types and state events does it use for worlds, and where does realtime traffic go?

### Takeaway
Third Room is the clearest real use of custom room types outside chat: the room is typed as a world, one state event points to a glTF scene in the media repository, and all movement and voice goes over WebRTC. It has been dead since mid-2023, but an actively developed fork, Buzzar, still uses the same room type in December 2026 and has moved to LiveKit.

### Cited Findings

**Status**
- Last commit on `main` is 2023-07-11 — [repo](https://github.com/matrix-org/thirdroom). The repository page showed no archive notice when fetched.
- The Matrix 2023 holiday update says funding did not come through "and the team has now disbanded" — [matrix.org](https://matrix.org/blog/2023/12/25/the-matrix-holiday-update-2023/).

**Room types (source read)**
- World rooms are recognised with `room.type === "org.matrix.msc3815.world"`. Untyped, non-DM rooms are listed as ordinary rooms — [useRoomsOfType.ts](https://github.com/matrix-org/thirdroom/blob/main/src/ui/hooks/useRoomsOfType.ts).
- A second type, `org.matrix.msc3815.profile`, marks a private per-user profile room — [matrixUtils.ts](https://github.com/matrix-org/thirdroom/blob/main/src/ui/utils/matrixUtils.ts), [useUserProfile.ts](https://github.com/matrix-org/thirdroom/blob/main/src/ui/hooks/useUserProfile.ts). The SDK maps `RoomType.World` and `RoomType.Profile` to exactly these two strings — [@thirdroom/hydrogen-view-sdk 0.1.2](https://registry.npmjs.org/@thirdroom/hydrogen-view-sdk/-/hydrogen-view-sdk-0.1.2.tgz).
- The proposed stable names are in MSC3815: room type `m.world`; state events `m.world`, `m.world.avatars`, `m.world.member`; account data `m.world.profile`. The MSC says unsupporting clients can still use the room as a normal Matrix room — [MSC3815 diff](https://github.com/matrix-org/matrix-spec-proposals/pull/3815/files).
- MSC3815 is an open, unmerged draft titled "[WIP]"; last pushes 2023-06-27 — [PR 3815](https://github.com/matrix-org/matrix-spec-proposals/pull/3815).

**Data model**
- Scene: state event `org.matrix.msc3815.world` with an empty state key, set through `initial_state` at creation. Fields include `scene_url`, `scene_preview_url`, `script_url` and an object cap — [useHomeWorld.ts](https://github.com/matrix-org/thirdroom/blob/main/src/ui/hooks/useHomeWorld.ts), [WorldSettings.tsx](https://github.com/matrix-org/thirdroom/blob/main/src/ui/views/session/world-settings/WorldSettings.tsx).
- Assets: glTF scenes, previews and scripts are uploaded media referenced as `mxc://` — [useWorldLoader.ts](https://github.com/matrix-org/thirdroom/blob/main/src/ui/hooks/useWorldLoader.ts).
- Avatars: `org.matrix.msc3815.world.profile` (state event in the profile room) is copied into `org.matrix.msc3815.world.member` in each world, keyed by user ID — [matrixUtils.ts](https://github.com/matrix-org/thirdroom/blob/main/src/ui/utils/matrixUtils.ts).
- Home world: account data `org.matrix.msc3815.world.home` holds a room ID and version — [useHomeWorld.ts](https://github.com/matrix-org/thirdroom/blob/main/src/ui/hooks/useHomeWorld.ts).
- Call: `org.matrix.msc3401.call` and `org.matrix.msc3401.call.member` state events, both allowed at power level 0. World rooms are created unencrypted (`isEncrypted: false`) — [CreateWorldForm.tsx](https://github.com/matrix-org/thirdroom/blob/main/src/ui/views/session/create-world/CreateWorldForm.tsx).

**Realtime traffic**
- Voice and game networking run over WebRTC connections set up via MSC3401 group calls; Matrix does signalling, identity and asset hosting — [README](https://github.com/matrix-org/thirdroom/blob/main/README.md).
- The network protocol elects a host among call members. A late joiner waits for a `HostSnapshot` holding all peers and entities. If the host leaves, a new one is elected and sends a fresh snapshot — [protocol docs](https://github.com/matrix-org/thirdroom/blob/main/docs/protocol/index.md).
- Docs specify unreliable, unordered `EntityUpdates`, but the shipped code has "TODO: add unreliable channels" and sends everything over the reliable channel — [network.main.ts](https://github.com/matrix-org/thirdroom/blob/main/src/engine/network/network.main.ts).
- The shipped host choice uses the oldest call-member event; power levels are a TODO — [createMatrixNetworkInterface.ts](https://github.com/matrix-org/thirdroom/blob/main/src/engine/network/createMatrixNetworkInterface.ts).

**Buzzar (living successor)**
- Self-described fork of Third Room that keeps existing MSC3815 worlds working and plans a successor MSC; last commit 2026-12-23 — [repo](https://github.com/Haven-Organization/buzzar).
- Still sets and filters on `org.matrix.msc3815.world`; no use of the profile room type was found in its source — [session.ts](https://github.com/Haven-Organization/buzzar/blob/develop/src/matrix/session.ts), [worldDirectory.ts](https://github.com/Haven-Organization/buzzar/blob/develop/src/ui/utils/worldDirectory.ts).
- Adds its own namespaced identifiers, including `software.haven.world.call` (recommended call type) and `software.haven.world.moderation` — [callMethod.ts](https://github.com/Haven-Organization/buzzar/blob/develop/src/matrix/callMethod.ts), [policyRules.ts](https://github.com/Haven-Organization/buzzar/blob/develop/src/matrix/policyRules.ts).
- Uses LiveKit by default since 2026-11-24, in the MatrixRTC slot `software.haven.world#main`. Several instances of one world are several slots in one room (`software.haven.world#<instance>`, default 40 players each) — [parity checklist](https://github.com/Haven-Organization/buzzar/blob/develop/docs/buzzar/parity-checklist.md).
- Its checklist claims the MSC3401 mesh "struggles at 10–20 users" while an SFU scales to 40–80+. This is a developer claim, not a published benchmark — [same](https://github.com/Haven-Organization/buzzar/blob/develop/docs/buzzar/parity-checklist.md).
- A Buzzar developer commented on MSC3815 on 2026-11-21 asking to contribute, noting that account-data avatars are invisible to other users and asking for world rules and script permissions — [PR 3815](https://github.com/matrix-org/matrix-spec-proposals/pull/3815).
- Another repo, multiverzum, has a commit from 2026-09-28 but its README is still Third Room's — [repo](https://github.com/XCDRorg/multiverzum). Not examined further.

**Adjacent**
- WorkAdventure (2D office world, last commit 2026-12-27) uses Matrix for chat. The only custom creation type found in its Matrix provider is the standard `m.space`, for a folder of area rooms — [MatrixProvider.ts](https://github.com/workadventure/workadventure/blob/master/play/src/pusher/services/MatrixProvider.ts).

### Inferences
- Third Room grants power level 0 to `org.matrix.msc3815.member.world` but writes `org.matrix.msc3815.world.member`. With `state_default: 50`, ordinary members probably could not store a per-world avatar. Read from code, not tested. Lesson: a per-user state event needs an explicit and correctly spelled power-level entry at creation.
- The type string stayed on the unstable MSC prefix for years. A project should expect its "temporary" room type to be permanent, since existing rooms keep the type they were created with.

### Gaps
- How many world rooms exist in the wild was not found.
- Buzzar's `software.haven.*` list was read from source by name only; the content schema of each was not checked.

## Games: which Matrix games exist and how do they model game state?

### Takeaway
There are few Matrix games, and most are dormant demos. Only one game with custom room types was found: Hacker Town. The others run inside ordinary rooms as widgets or custom timeline events, and the newest ones use MatrixRTC or their own server for play.

### Cited Findings

**Hacker Town (custom room types)**
- Proof-of-concept browser MMO by Christian Paul, FOSDEM 2022. Lobbies and characters are Matrix rooms so that players own their characters even if the game server closes; gameplay itself goes over HTTP and websockets — [FOSDEM 2022](https://archive.fosdem.org/2022/schedule/event/matrix_mmo_browser/).
- Room types: `de.chrpaul.city.character` and `de.chrpaul.city.lobby`, both set in `creation_content.type` — [matrix.ts](https://gitlab.com/jaller94/hacker-town/-/blob/main/src/matrix.ts).
- State events: `de.chrpaul.city.character` (position, money), `de.chrpaul.city.character.lock` (which server may write, with expiry), `de.chrpaul.city.lobby.server` (server address) — [matrix.ts](https://gitlab.com/jaller94/hacker-town/-/blob/main/src/matrix.ts), [schema](https://gitlab.com/jaller94/hacker-town/-/blob/main/docs/city.md).
- Timeline events carry request/response pairs: `de.chrpaul.city.character-request` / `-response` and `de.chrpaul.city.session-request` / `-response` — [matrix.ts](https://gitlab.com/jaller94/hacker-town/-/blob/main/src/matrix.ts).
- Anti-cheat by power level: the player gets level 50, while the character and lock events need 100, so only the game server can write them — [matrix.ts](https://gitlab.com/jaller94/hacker-town/-/blob/main/src/matrix.ts).
- Last commit 2023-05-26: dormant — [repo](https://gitlab.com/jaller94/hacker-town).

**Saint Petersburg widget (whole game in one state event)**
- Licensed board game as a widget, no server. State event `org.github.st-petersburg`, state key = widget ID, holds the game state — [App.js](https://github.com/toger5/st-petersburg-widget/blob/main/src/App.js), [main.js](https://github.com/toger5/st-petersburg-widget/blob/main/src/main.js).
- Every client validates each new state and posts a message if a move is illegal. Card draws use a random generator seeded with a hash of the previous state. The README admits players can therefore foresee the result of each possible move — [README](https://github.com/toger5/st-petersburg-widget#under-the-hood).
- Players need permission to send state events, so room permissions must be loosened by hand — [README](https://github.com/toger5/st-petersburg-widget#get-started).
- Last commit 2022-03-05: dormant — [repo](https://github.com/toger5/st-petersburg-widget).

**Matrix-Chess (timeline + relations)**
- Demo client for an Elm Matrix SDK; works in any room — [TWIM 2023-04-10](https://matrix.org/blog/2023/04/10/this-week-in-matrix-2023-04-10/). No room creation or room type in its source.
- Events: `me.noordstar.game.invite` (with game ID `me.noordstar.chess.1v1`), `me.noordstar.game.chess.accept`, `.reject`, `.move`. All later events relate to the invite. Each move carries the full game in PGN plus `last_move`, the previous valid move's event ID — [Chess.elm](https://github.com/BramvdnHeuvel/Matrix-Chess/blob/main/src/Chess.elm).
- Each client is expected to remember the state itself; per-room account data `me.noordstar.game.chess` is recommended — [Chess.elm](https://github.com/BramvdnHeuvel/Matrix-Chess/blob/main/src/Chess.elm).
- Last commit 2023-04-07: dormant — [repo](https://github.com/BramvdnHeuvel/Matrix-Chess).

**AlexGames (widget, timeline)**
- Lua/Rust WebAssembly board games. The Matrix version is a branch sending custom room events `net.alexbarry.alexgames.game_evt` through the widget API — [branch index.html](https://github.com/alexbarry/AlexGames/blob/matrix-widget/src/html/index.html), [TWIM 2024-09-27](https://matrix.org/blog/2024/09/27/this-week-in-matrix-2024-09-27/).
- Matrix branch last touched 2024-10-10 and never merged, though main was active until 2026-07-03 — [repo](https://github.com/alexbarry/AlexGames).

**Matrix Activities (Matrix as identity and lobby only)**
- Launcher widget for Element and Sable with ten built-in games (UNO, chess, connect four and others), several tables per room; last commit 2026-12-23 — [repo](https://github.com/Tonihj77-T/matrix-activities).
- A bot checks room membership and users log in with Matrix OpenID. Active tables sit in SQLite on the game server until two hours after the last action, not in the room — [SECURITY.md](https://github.com/Tonihj77-T/matrix-activities/blob/main/SECURITY.md).
- Room notices are optional, and the widget is installed through `im.vector.modular.widgets` — [README](https://github.com/Tonihj77-T/matrix-activities/blob/main/README.md).

**MatrixRTC games (2026)**
- Element's VoIP team showed two Godot demos at FOSDEM 2026, FlappyRoyal and Keyboard-Kart — [Element blog, 2026-02-19](https://element.io/blog/exploring-matrixrtc-real-time-communication-in-rooms/), [FOSDEM](https://fosdem.org/2026/schedule/event/UW9GKA-matrixrtc-godot-battle-royale/).
- `godot-matrix-rtc` turns that into a reusable plugin: call `update_own_data(...)`, receive a `data_change` signal — [TWIM 2026-02-20](https://matrix.org/blog/2026/02/20/this-week-in-matrix-2026-02-20/), [repo](https://github.com/cyclikal94/godot-matrix-rtc). Last commit 2026-02-17.
- Both the plugin and Keyboard-Kart use the RTC application ID `com.github.toger5.rtc-application-type` (looks like a placeholder) — [plugin](https://github.com/cyclikal94/godot-matrix-rtc/blob/main/addons/godot-matrix-rtc/index.html), [Kart](https://github.com/toger5/Godot-MatrixRTC-Keyboard-Kart/blob/main/matrixRTC/index.html). They are added with `/addwidget`, so no room type is involved.
- The talk explains the model: an admin opens a slot with a state event, players join with sticky events, data goes over LiveKit. Widgets are recommended because the game never gets the user's keys — [transcript](https://ftp.fau.de/fosdem/2026/aw1126/UW9GKA-matrixrtc-godot-battle-royale.vtt).

**Bots, bridges and older experiments**
- mxgame (2016 hackathon library): a bot owns the game, publishes `m.room.game` and reads `m.room.game.action`. Abandoned — [repo](https://github.com/lukebarnard1/mxgame).
- Federated Triangle of Doom (2021): Godot demo in which any chat message containing "boom" spawns an enemy — [TWIM 2021-10-29](https://matrix.org/blog/2021/10/29/this-week-in-matrix-2021-10-29/).
- Chat-bot games on plain messages: Mappo, social deduction — [TWIM 2023-09-29](https://matrix.org/blog/2023/09/29/this-week-in-matrix-2023-09-29/); Matrix Plays GameBoy — [repo](https://github.com/jaller94/matrix-plays-pokemon), last commit 2022-11-12; Guildhall, a text roguelite bot — [repo](https://github.com/Celestial5952/matrix_rpg_app), last commit 2026-08-17, whose player data sits in a local directory.
- AAGRINDER, a text sandbox game, only bridges its chat to Matrix — [TWIM 2021-09-17](https://matrix.org/blog/2021/09/17/this-week-in-matrix-2021-09-17/).
- Commet's own "Park Chess" and "Watch Together" widgets were announced as in testing — [TWIM 2026-10-16](https://matrix.org/blog/2026/10/16/this-week-in-matrix-2026-10-16/).
- Element X iOS gained widget support, explicitly including games — [TWIM 2026-09-25](https://matrix.org/blog/2026/09/25/this-week-in-matrix-2026-09-25/).

### Inferences
- Four patterns emerge: (1) typed room per durable object, server-written (Hacker Town); (2) one state event as shared memory (St. Petersburg); (3) event log with relations (Matrix-Chess); (4) Matrix only for identity, membership and discovery (Matrix Activities, Godot games). Recent work sits in pattern 4.
- For turn-based games, `last_move` in Matrix-Chess is a cheap way to detect two conflicting moves without relying on state resolution.

### Gaps
- Park Chess: no source or event types found, so its data model is unverified.
- FlappyRoyal: the repository could not be cloned; its code is unverified.
- A Battleship game (2021) and a 2016 "MUD in Matrix" hack are mentioned on matrix.org, but no code was found for either.
- No card game, MUD or tabletop client with its own room type was found. Only matrix.org's blog and general web search were covered, so this is absence of evidence, not proof.

## Whiteboards: how do NeoBoard, TheBoard, Excalidraw/tldraw integrations and similar store boards?

### Takeaway
Neither NeoBoard nor TheBoard uses a room type; both recognise a board by a state event. NeoBoard stores Yjs snapshots split into timeline events and sends live edits over LiveKit, while TheBoard sends each stroke as a permanent timeline event. No Excalidraw or tldraw integration with Matrix was found.

### Cited Findings

**NeoBoard (Nordeck)**
- Widget version 3.0.3, last commit 2026-12-29 — [changelog](https://github.com/nordeck/matrix-neoboard/blob/main/matrix-neoboard-widget/CHANGELOG.md), [repo](https://github.com/nordeck/matrix-neoboard). The repository is `matrix-neoboard`; `matrix-neoboard-widget` is a folder inside it.
- No room type: `m.room.create` appears only in test code in its source. One room can hold several whiteboards, each keyed by state key — [events model](https://github.com/nordeck/matrix-neoboard/blob/main/docs/model/matrix-events.md).
- Storage chain — [events model](https://github.com/nordeck/matrix-neoboard/blob/main/docs/model/matrix-events.md):
  1. State event `net.nordeck.whiteboard` (state key = whiteboard ID) holds only `documentId`. It is a pointer because state events are not encrypted.
  2. Timeline event `net.nordeck.whiteboard.document.create` is an empty anchor.
  3. Timeline event `net.nordeck.whiteboard.document.snapshot` relates to the anchor and gives `chunkCount`.
  4. Timeline events `net.nordeck.whiteboard.document.chunk` relate to the snapshot and carry base64 data.
- The document is a Yjs CRDT — [ADR004](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr004-using-yjs-as-a-crdt-implementation.md). Images are uploaded media, referenced by `mxc` — [CRDT model](https://github.com/nordeck/matrix-neoboard/blob/main/docs/model/crdt-documents.md).
- Older realtime path: `net.nordeck.whiteboard.sessions` state events for discovery, `net.nordeck.whiteboard.connection_signaling` to-device messages for WebRTC setup, then a full mesh — [ADR006](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr006-webrtc-for-real-time-communication.md).
- Current default: MatrixRTC with LiveKit — [SDK changelog](https://github.com/nordeck/matrix-neoboard/blob/main/packages/react-sdk/CHANGELOG.md), [configuration](https://github.com/nordeck/matrix-neoboard/blob/main/docs/configuration.md). ADR009 (status "draft") says it replaces the mesh "because of the scalability and stability issues we encountered" — [ADR009](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr009-matrix-rtc-livekit.md).
- In that mode a slot state event `org.matrix.msc4143.rtc.slot` has state key `net.nordeck.whiteboard#<whiteboard-id>`; participants are sticky timeline events `org.matrix.msc4143.rtc.member`, not state — [ADR009](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr009-matrix-rtc-livekit.md).

**NeoBoard Standalone**
- A whiteboard-only Matrix client, open-sourced in November 2025 under AGPL-3.0 and announced as the default whiteboard of openDesk — [TWIM 2025-11-07](https://matrix.org/blog/2025/11/07/this-week-in-matrix-2025-11-07/). Version 1.2.0, last commit 2026-12-29 — [repo](https://github.com/nordeck/matrix-neoboard-standalone).
- Creates one room per board with only a name (plus a power-level override outside MatrixRTC mode), and no `creation_content` — [Dashboard.tsx](https://github.com/nordeck/matrix-neoboard-standalone/blob/main/src/components/Dashboard/Dashboard.tsx).
- It then writes the whiteboard state event and, if a widget URL is configured, the `im.vector.modular.widgets` and `io.element.widgets.layout` events, so Element shows the board in the centre of the same room — [createWhiteboard.ts](https://github.com/nordeck/matrix-neoboard-standalone/blob/main/src/components/Dashboard/createWhiteboard.ts).
- Boards are found through state: the dashboard code selects `net.nordeck.whiteboard` state events — [selectWhiteboards.ts](https://github.com/nordeck/matrix-neoboard-standalone/blob/main/src/store/api/selectors/selectWhiteboards.ts). The ADR instead describes looking for the `net.nordeck.whiteboard` widget type in room state — [ADR002](https://github.com/nordeck/matrix-neoboard-standalone/tree/main/docs/adrs).

**TheBoard (toger5)**
- Not abandoned: version 0.12.0 on 2026-11-17, with both standalone and widget backends in the source — [repo](https://github.com/toger5/TheBoard). Its README still calls it alpha and warns that the event format may change — [README](https://github.com/toger5/TheBoard/blob/main/readme.md).
- No room type. A room counts as a board if it has the state event `com.github.TheBoard` (or legacy `p.whiteboard.settings`). Any existing room can be converted — [filter.js](https://github.com/toger5/TheBoard/blob/main/src/backend/filter.js), [SDK driver](https://github.com/toger5/TheBoard/blob/main/src/backend/matrix-backend-driver-sdk.ts).
- Notebooks are Matrix spaces that contain board rooms — [SDK driver](https://github.com/toger5/TheBoard/blob/main/src/backend/matrix-backend-driver-sdk.ts).
- Strokes, text, images and PDFs are timeline events `com.github.TheBoard.object`; image and PDF files are uploaded media. Editing means redacting and re-sending, so the board is "just the collection of non-redacted events" — [spec](https://github.com/toger5/TheBoard/blob/main/spec.md).
- The spec defines commits for fast loading: `com.github.TheBoard.commit` links an uploaded file of all live events, and `lastCommit` in the state event points to it — [spec](https://github.com/toger5/TheBoard/blob/main/spec.md). In the source only constants and a type check for commits were found, so it appears specified but not implemented.

**Excalidraw / tldraw**
- Web searches and a scan of matrix.org's blog archive found no Matrix integration of either.

### Inferences
- Both whiteboards chose a marker state event over a room type because the board is added to existing rooms or shares a room with chat and other widgets. A creation type cannot be added to an existing room later. The projects do not state this reason themselves.
- NeoBoard Standalone shows a workable middle way: one room per board that stays an ordinary, readable room in Element.
- The cost: without a type, a client must load room state to tell boards from chats, and other clients list board rooms as empty chats.

### Gaps
- Release dates for individual version tags were not retrieved; status relies on commits and changelogs.

## Which design lessons are documented?

### Takeaway
The projects agree on one division of labour: Matrix for identity, permissions, durable snapshots and discovery; WebRTC or LiveKit for anything faster than about one update per second. NeoBoard's ADRs are the best written source, with concrete numbers.

### Cited Findings

**Size limits**
- Events are capped at 64 kB including overhead. NeoBoard splits data into 34 kB blocks, which grow to about 45 kB in base64 and about 60 kB when encrypted — [ADR005](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr005-data-structure-for-storing-whiteboards-in-matrix-rooms.md).
- NeoBoard would have preferred uploading snapshots as media, but the widget API could not access the content repository when the ADR was written — [ADR005](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr005-data-structure-for-storing-whiteboards-in-matrix-rooms.md).

**Rate limits**
- NeoBoard's first design sent changes as events and hit rate limits; one user may only send some messages per second (under 10), varying by server — [ADR002](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr002-multi-layer-communication-and-storage-architecture.md).
- It sends one snapshot every 5 seconds if the board changed, and recommends Synapse `rc_message` 5 per second with burst 25 — [configuration](https://github.com/nordeck/matrix-neoboard/blob/main/docs/configuration.md#rate-limiting-settings).
- A 1 MB board is about 23 chunks, or about 8 seconds to save at 3 events per second — [ADR005](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr005-data-structure-for-storing-whiteboards-in-matrix-rooms.md).
- The README warns that many servers' limits are too low and recommends running your own server — [README](https://github.com/nordeck/matrix-neoboard/blob/main/README.md).

**Latency**
- matrix.org, 2017: 50–200 ms through a busy Synapse, excluding network; "useless for publishing the realtime state of a virtual world". It already suggested Matrix as signalling only — [matrix.org](https://matrix.org/blog/2017/04/04/opening-up-cyberspace-with-matrix-and-webvr/). Old figure, but the conclusion still matches current designs.
- To-device messages are not a shortcut: NeoBoard put them in the range of a couple of seconds and noted that undelivered ones pile up at the sync endpoint — [ADR006](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr006-webrtc-for-real-time-communication.md).
- Element's blog puts real-time needs at under 100 ms — [Element](https://element.io/blog/exploring-matrixrtc-real-time-communication-in-rooms/).

**Conflicts**
- NeoBoard merges concurrent edits with a CRDT, so lost live updates are repaired by later snapshots. Only one-off commands such as "present this slide" are sent reliably — [ADR009](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr009-matrix-rtc-livekit.md).
- Hacker Town uses a single writer plus an expiring lock event — [matrix.ts](https://gitlab.com/jaller94/hacker-town/-/blob/main/src/matrix.ts).
- Third Room gives one peer authority per object, passing it temporarily to whoever holds the object — [protocol docs](https://github.com/matrix-org/thirdroom/blob/main/docs/protocol/index.md).

**Late joiners and snapshots**
- NeoBoard reads the newest snapshot, checks that all chunks arrived and validate, and falls back to the previous one if not — [ADR005](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr005-data-structure-for-storing-whiteboards-in-matrix-rooms.md).
- A widget can be closed without time to save, so NeoBoard also caches the document locally — [ADR007](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr007-local-storage-for-offline-capabilities.md).

**Presence and participants**
- Sessions as state events leave stale entries behind; NeoBoard documented false positives — [ADR006](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr006-webrtc-for-real-time-communication.md). MatrixRTC moved participants to sticky events, which expire, need no special power level and can be encrypted — [FOSDEM transcript](https://ftp.fau.de/fosdem/2026/aw1126/UW9GKA-matrixrtc-godot-battle-royale.vtt).

**Permissions and privacy**
- State events are not encrypted, so NeoBoard keeps content out of them — [events model](https://github.com/nordeck/matrix-neoboard/blob/main/docs/model/matrix-events.md).

**Room upgrades**
- NeoBoard content does not follow a room upgrade; users should export the board first and import it into the new room — [README](https://github.com/nordeck/matrix-neoboard/blob/main/README.md#matrix-room-upgrades).

**Unstable specs**
- As of September 2026, NeoBoard says all MatrixRTC proposals it depends on are still under discussion and it expects more changes. LiveKit and an auth service must be deployed as well — [ADR009](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr009-matrix-rtc-livekit.md).

### Inferences
- Use a room type when the room *is* the object and is created for it (world, character). Use a marker state event or widget when the feature is added to an existing or shared room. This rule is derived from the projects; none of them states it.
- A room type and MatrixRTC slots solve different problems: the type says what the room is, a slot says which live session is running. Buzzar uses both.

### Gaps
- No project documented a real case of Matrix state resolution destroying app data; the designs avoid the risk with single writers, per-user keys or CRDTs.
- No independent benchmarks of user counts or latency were found.
