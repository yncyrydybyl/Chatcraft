# Suitability of (Simplified) Sliding Sync for non-chat Matrix apps with custom room types (as of 30 December 2026)

Method note: MSC text and source code were read from default branches (`main`/`develop`) on 2026-12-30. **Nothing was run or tested against a live server.** GitHub PR pages were read through a summarising fetcher, so PR status quotes are second-hand. "MSC text" and "implementation" are kept apart below; they differ in several places.

Abbreviated links used repeatedly:
[MSC4186 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4186-simplified-sliding-sync.md) ·
[Synapse handler](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/handlers/sliding_sync/__init__.py) ·
[Synapse room_lists](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/handlers/sliding_sync/room_lists.py) ·
[Tuwunel rooms.rs](https://raw.githubusercontent.com/matrix-construct/tuwunel/main/src/api/client/sync/v5/rooms.rs) ·
[Continuwuity v5.rs](https://forgejo.ellis.link/continuwuation/continuwuity/raw/branch/main/src/api/client/sync/v5.rs)

## 1. Status of MSC4186 (and MSC3575)

### Takeaway
MSC4186 is accepted and merged as a proposal (mid-2026), but it is **not in any released spec version**: v1.20 (17 Dec 2026) says it is accepted but not yet written up. Servers still expose the older, unstable wire format, which differs from the merged text. MSC3575 is closed as superseded.

### Cited Findings
- "MSC4186: Simplified Sliding Sync" was accepted by the Spec Core Team in the week before 3 July 2026. At that time all extension MSCs were still in review, and it would not land in the spec "until at least a couple of those are accepted as well" — [TWIM 2026-07-03](https://matrix.org/blog/2026/07/03/this-week-in-matrix-2026-07-03/)
- PR #4186 is shown as merged; the page header date is 29 June 2026 (not explicitly labelled as the merge date) — [PR 4186](https://github.com/matrix-org/matrix-spec-proposals/pull/4186). The file is on `main` and identical to the `erikj/sss` branch copy (byte comparison) — [MSC4186 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4186-simplified-sliding-sync.md)
- Matrix v1.20 (2026-12-17) lists as accepted "but not quite written up into spec PRs yet": MSC4186, MSC4508 (common extension format + typing), MSC4551 (receipts), MSC4548 (account data), MSC4543 (E2EE), MSC4538 (to-device). MSC4480 (sticky events extension) awaits SCT review — [Matrix v1.20 release](https://matrix.org/blog/2026/12/17/matrix-v1.20-release/)
- MSC3575 was closed unmerged on 15 Jan 2025 as superseded by #4186 — [PR 3575](https://github.com/matrix-org/matrix-spec-proposals/pull/3575). The old proxy is archived — [sliding-sync README](https://raw.githubusercontent.com/matrix-org/sliding-sync/main/README.md)
- Target endpoint: `POST /_matrix/client/v4/sync`; unstable: `/_matrix/client/unstable/org.matrix.simplified_msc3575/sync` — [MSC4186 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4186-simplified-sliding-sync.md). Synapse develop registers only the unstable path (`releases=[]`) — [Synapse rest/client/sync.py](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/rest/client/sync.py)
- The MSC's own changelog lists differences from Synapse v1.151's implementation, including: `required_state` request format changed, `ranges` -> `range`, `is_invite` -> `is_invited`, `invite_state` -> `stripped_state`, `lists` and `membership` added per room, and a stub event for deleted state — [MSC4186 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4186-simplified-sliding-sync.md)

### Inferences
- An app writing its own client in Dec 2026 must speak the **unstable** format (`ranges`, `[["type","state_key"]]` tuples, `is_invite`) and plan a later migration.

### Gaps
- Exact FCP start/end dates were not visible on the fetched PR page.

## 2. Filters, room configs and state semantics in the MSC text

### Takeaway
The protocol is type-agnostic: `room_types` takes arbitrary strings and `required_state` takes arbitrary event types. A state change alone is delivered and moves the room up the *server's* activity order. It does **not** change `bump_stamp`, because custom types are not in the fixed, non-configurable list.

### Cited Findings
All from [MSC4186 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4186-simplified-sliding-sync.md) unless stated.

**Room type filters**
- `room_types: [string|null]`: only rooms whose `m.room.create` `type` matches one of the strings; `null` selects rooms without a type. `not_room_types` is the inverse and wins on conflict.
- `spaces: [string]`: rooms directly listed in `m.space.child` of the given *joined* spaces; servers must not walk subspaces.
- There is no filter on other state (e.g. "rooms where `com.example.game.status` = open").

**required_state (merged format)**
- Object with `include`, `exclude` (lists of `{type?, state_key?}`) and `lazy_members`. An omitted field is a wildcard, so `{}` matches everything and `{state_key: X}` alone matches that key for all types. `exclude` filters `include`, but not lazily loaded members. No prefix or glob matching is defined.
- `lazy_members` returns memberships of timeline senders and membership-event targets, plus all membership changes when `limited` is false. On `limited: true` clients must flush a cached member list.
- The user's own membership is not automatically included; add it explicitly.

**Lists, range, subscriptions**
- `range` is a single inclusive 0-based pair; omitting it means all matching rooms. The MSC caps lists at 100 and room subscriptions at 100 per request.
- Lists are ordered by last received event of any kind, explicitly *not* by `bump_stamp`: "all events will cause the room to bubble to the top of the list".
- A room matching several rules gets the superset: maximum `timeline_limit`, union of `required_state`.
- Expanded `required_state` causes newly matching state to be sent.
- `room_subscriptions` always return the given room if there are updates, regardless of list range; the user must be, or have been, a member (no peeking).
- `timeline_limit` caps events per room per response. There is **no timeline filtering by event type**: "This proposal does not support timeline filtering ... easy to add at a later date".

**State delivery**
- `required_state` in the response is "Changes in the current state of the room". A room is returned when there are updates since it was last sent on that connection.
- Informing clients about state changed by state resolution is a stated goal. Deleted state is signalled by a `StateStub` (`type` + `state_key`, no `content`).
- MSC4222 describes it thus: `required_state` includes "all state changes between the previous sync and the end of the current sync", and clients do not update state from the timeline — [MSC4222 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4222-sync-v2-state-after.md)

**bump_stamp**
- Proper activity is defined as exactly: `m.room.create`, `m.room.message`, `m.room.encrypted`, `m.sticker`, `m.call.invite`, `m.poll.start`, `m.beacon_info`. The value is opaque; an omitted value means unchanged. No request parameter configures the types.
- After the merge, reviewers were still questioning the statement that rooms are not ordered by `bump_stamp` (comments of 6 Aug 2026) — [PR 4186](https://github.com/matrix-org/matrix-spec-proposals/pull/4186)

### Inferences
- An unencrypted custom event or custom state event (game move, stock change) returns the room and raises its server-side position, but does not move it in a client list sorted by `bump_stamp`.
- In encrypted rooms, custom *message* events travel as `m.room.encrypted` and therefore do count as a bump.
- Workaround: sort locally on your own timestamp taken from state, or send an occasional `m.room.message` (e.g. "your turn").
- With `range`, a very active game room can push others out of the window. For small custom-type sets, omit the range or use a dedicated list per type.

### Gaps
- No proposal re-adding configurable `bump_event_types` to MSC4186 was found (one search; not exhaustive).

## 3. Gaps: `limited`, `prev_batch`, `num_live` and completeness of state

### Takeaway
After a gap the timeline is truncated but the state is not: you get the latest value of every changed key matching `required_state`. Intermediate states are missing unless you backfill. State is therefore the safe carrier for "current world", the timeline for history. Synapse has one documented hole: deleted state is not reported.

### Cited Findings
- `limited` = more events exist than were sent; `prev_batch` feeds `/rooms/{id}/messages`; `num_live` = count of last N timeline events that just happened — [MSC4186 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4186-simplified-sliding-sync.md)
- If a room leaves and later re-enters the window, the server resumes from when it was last sent. Synapse records rooms as LIVE / PREVIOUSLY / NEVER and uses the last-sent token as the lower bound — [Synapse handler](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/handlers/sliding_sync/__init__.py)
- Synapse computes incremental state from its current-state delta stream between those tokens, keeps the last event per `(type, state_key)`, then applies the `required_state` filter. This is independent of `timeline_limit` and `limited`; only lazy *member* loading narrows when `limited` — [Synapse handler](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/handlers/sliding_sync/__init__.py)
- Synapse limitation: `# TODO: Handle state resets where event_id is None` — removed state keys are skipped, so the MSC's `StateStub` is not implemented there — [Synapse handler](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/handlers/sliding_sync/__init__.py)
- Synapse sends a room only if it has new info, state or timeline events; a non-empty `required_state` alone is enough. With no matching state and an empty timeline (e.g. `timeline_limit: 0`), nothing is sent — [Synapse types](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/types/handlers/sliding_sync.py)
- Synapse answers `M_UNKNOWN_POS` (forcing a restart) if more than 100 rooms in the window have updates **and** the connection was unused for over 1 hour — [Synapse room_lists](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/handlers/sliding_sync/room_lists.py). The MSC allows expiry at any time — [MSC4186 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4186-simplified-sliding-sync.md)

### Inferences
- Event-sourced apps (every move is a timeline event) must handle `limited: true` by paginating with `prev_batch`, or keep periodic snapshots in state.
- "Deleting" an item should be modelled as a state event with empty or tombstoned content, never as an expectation that a key disappears.
- On `initial: true`, replace the whole local room state.

### Gaps
- Behaviour was derived from source, not observed.

## 4. Server implementations

### Takeaway
Custom room type filtering is present in Synapse, Tuwunel and Continuwuity; the `spaces` filter works only in Tuwunel. `required_state` behaviour differs notably: a `["*","*"]` wildcard works in Synapse but, by source reading, matches nothing in Tuwunel and Continuwuity. Dendrite has no sliding sync.

### Cited Findings

| Aspect | Synapse (develop, 1.167.x) | Tuwunel (main, 2.1.1) | Continuwuity (main) | Dendrite |
|---|---|---|---|---|
| Sliding sync | yes, on by default | yes | yes | no |
| `room_types`/`not_room_types`, incl. null | yes | yes | yes | – |
| `spaces` filter | `NotImplementedError` | yes | not modelled (TODO) | – |
| tags filters | yes | yes | not modelled (TODO) | – |
| Incremental state | delta | delta | full requested state resent | – |
| Custom types in bump list | no | no | no | – |

- **Synapse**: both filter code paths raise `NotImplementedError()` for `spaces` (and `room_name_like`); `room_types` compares plain strings/null, and rooms whose type cannot be determined are dropped — [Synapse room_lists](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/handlers/sliding_sync/room_lists.py). `msc3575_enabled` defaults to `True` — [Synapse experimental config](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/config/experimental.py)
- Synapse: a wildcard *event type* with a specific state key (`["*", "x"]`) currently returns **all** state — [Synapse handler](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/handlers/sliding_sync/__init__.py). `timeline_limit` max 1000 — [Synapse request model](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/types/rest/client/__init__.py)
- Synapse bump types: create, message, encrypted, sticker, call invite, poll start, live location start; hard-coded — [Synapse types/handlers](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/types/handlers/__init__.py)
- Synapse 1.155 made room-subscription changes return immediately (an earlier attempt in 1.153 was reverted for performance) — [Synapse changelog](https://raw.githubusercontent.com/element-hq/synapse/develop/CHANGES.md). The MSC's note that Synapse waits for the next update is therefore at least partly outdated.
- Synapse rejects sliding sync for application-service users (`NotImplementedError`) — [Synapse handler](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/handlers/sliding_sync/__init__.py)
- **Tuwunel**: implements `spaces`, `tags`, `room_types`, also for knocked rooms via stripped state — [Tuwunel filter.rs](https://raw.githubusercontent.com/matrix-construct/tuwunel/main/src/api/client/sync/v5/filter.rs). State is a delta against the last delivered state snapshot, so it does not depend on the timeline window; timeline capped at 100 events — [Tuwunel rooms.rs](https://raw.githubusercontent.com/matrix-construct/tuwunel/main/src/api/client/sync/v5/rooms.rs)
- Tuwunel bump types omit `m.room.create`, add the user's own membership, and use the *beacon* event rather than `beacon_info` — [Tuwunel bump_stamp.rs](https://raw.githubusercontent.com/matrix-construct/tuwunel/main/src/api/client/sync/v5/rooms/bump_stamp.rs)
- Tuwunel wildcards: only `state_key == "*"` is expanded, by listing keys whose event type **equals** the requested type — [Tuwunel rooms.rs](https://raw.githubusercontent.com/matrix-construct/tuwunel/main/src/api/client/sync/v5/rooms.rs), [state.rs](https://raw.githubusercontent.com/matrix-construct/tuwunel/main/src/service/rooms/state_accessor/state.rs)
- **Continuwuity**: applies room type filters; comment says ruma's `ListFilters` does not model `spaces`, `tags`, `not_tags`. `collect_required_state` always returns the full requested state whenever the room is sent, and rooms with an empty timeline (and no receipts/account data) are skipped on incremental sync — [Continuwuity v5.rs](https://forgejo.ellis.link/continuwuation/continuwuity/raw/branch/main/src/api/client/sync/v5.rs). A PR adding deltas was closed unmerged as stale on 2026-04-28 — [PR 1450](https://forgejo.ellis.link/continuwuation/continuwuity/pulls/1450)
- Continuwuity's `v5.rs` contains no handling of the special state keys `$ME` or `$LAZY`; they are passed on as literal state keys, so members requested that way appear not to be returned (source reading, untested) — [Continuwuity v5.rs](https://forgejo.ellis.link/continuwuation/continuwuity/raw/branch/main/src/api/client/sync/v5.rs)
- **Dendrite**: README states it does not support MSC4186 — [Dendrite README](https://raw.githubusercontent.com/element-hq/dendrite/main/README.md)
- **Conduit**: "Support for simplified sliding sync" since v0.10.0 (2025-05-09); latest is v0.10.18 — [Conduit changelog](https://conduit.rs/changelog)

### Inferences
- `["*","*"]` appears to return nothing on Tuwunel and Continuwuity, since no event has the literal type `*`. **Portable rule: list each custom type explicitly as `["com.example.item","*"]`.** Worth a quick test, because this is source reading only.
- On Continuwuity `timeline_limit: 0` would suppress state-only updates (the loaded timeline is then empty), and large inventories in state are resent on each event. Use `timeline_limit >= 1`.
- For space-based grouping on Synapse, read `m.space.child` via `required_state` and use `room_subscriptions` or client-side filtering.

### Gaps
- Conduit's `room_types` support not verified (source fetch was rate-limited). Other servers (e.g. Zendrite) not examined.

## 5. Client SDKs

### Takeaway
Both SDKs' low-level sliding sync APIs let an app define its own lists with custom `room_types` and `required_state`. The convenience layer in Rust (`RoomListService`, and so the FFI bindings) does **not**: its lists and `required_state` are hard-coded for chat, so custom state never arrives through it.

### Cited Findings

**matrix-rust-sdk (0.21.0, 2026-12-17)**
- `Client::sliding_sync(id)` returns a public builder (id max. 16 characters) — [client.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk/src/sliding_sync/client.rs). List builder methods include `required_state(Vec<(StateEventType, String)>)`, `filters(Option<ListFilters>)`, `timeline_limit`, `sync_mode` — [list/builder.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk/src/sliding_sync/list/builder.rs). Lists can also be added at runtime (`add_list`) and room subscriptions set with own settings — [sliding_sync/mod.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk/src/sliding_sync/mod.rs)
- ruma's unstable `ListFilters` has `is_dm`, `is_encrypted`, `is_invite`, `room_types`, `not_room_types`; `spaces`/`tags` exist only in the new v4 type and are dropped on conversion — [ruma msc4186.rs](https://raw.githubusercontent.com/ruma/ruma/main/crates/ruma-client-api/src/sync/sync_events/msc4186.rs)
- `RoomListService` declares one list, `all_rooms`, with constant `DEFAULT_REQUIRED_STATE` (name, encryption, members, topic, power levels, create, space parent/child, call member, etc.; no custom types). `new_with` exposes only `share_pos`, `connection_id`, `timeline_limit`; the underlying `sliding_sync()` accessor is test-only; subscriptions use fixed settings adding only pinned events — [room_list_service/mod.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk-ui/src/room_list_service/mod.rs)
- Room list filters are client-side closures over a room item; built-ins cover `space` but no generic room type — [filters/mod.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk-ui/src/room_list_service/filters/mod.rs). `Room::room_type()` is public and the item derefs to `Room` — [room/mod.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk-base/src/room/mod.rs), [room_list.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk-ui/src/room_list_service/room_list.rs)
- FFI (Swift/Kotlin): fixed filter enum (`Space`, `NonSpace`, ...), no room-type variant — [ffi room_list.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/bindings/matrix-sdk-ffi/src/room_list.rs)
- State is taken **only** from `required_state`: "Don't read state events from the `timeline` field, because they might be incomplete or staled" — [response processor](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk-base/src/response_processors/room/msc4186/mod.rs)
- Added in 0.20.0 (2026-11-25): `Room::subscribe_to_state_events` (stream per event type), `Client::subscribe_to_custom_to_device_messages`, delayed-event API, sticky events extension behind `unstable-msc4354` — [SDK changelog](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk/CHANGELOG.md). State-event and to-device subscriptions are also in the FFI; the state docs show `com.example.custom` — [ffi room/mod.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/bindings/matrix-sdk-ffi/src/room/mod.rs), [ffi client.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/bindings/matrix-sdk-ffi/src/client.rs)

**matrix-js-sdk (45.4.0, 2026-12-17)**
- `new SlidingSync(proxyBaseUrl, lists, roomSubscriptionInfo, client, timeout)` is passed to `startClient({slidingSync})`. Lists carry `filters` with `room_types?: string[]`, `not_room_types?`, `spaces?`, `tags?`. Public methods: `setList`, `setListRanges`, `modifyRoomSubscriptions`, `addCustomSubscription`, `registerExtension` (arbitrary extension handlers) — [sliding-sync.ts](https://raw.githubusercontent.com/matrix-org/matrix-js-sdk/develop/src/sliding-sync.ts), [client.ts](https://raw.githubusercontent.com/matrix-org/matrix-js-sdk/develop/src/client.ts)
- The SDK writes `required_state` to `room.currentState` and adds timeline events with `addToState: false` — [sliding-sync-sdk.ts](https://raw.githubusercontent.com/matrix-org/matrix-js-sdk/develop/src/sliding-sync-sdk.ts)
- Reference usage: Element Web defines a list filtered by `room_types: ["m.space"]` and a subscription with `["*","*"]` — [SlidingSyncManager.ts](https://raw.githubusercontent.com/element-hq/element-web/develop/apps/web/src/SlidingSyncManager.ts). There it is still an off-by-default labs feature — [Settings.tsx](https://raw.githubusercontent.com/element-hq/element-web/develop/apps/web/src/settings/Settings.tsx)

### Inferences
- **Main pitfall:** in both SDKs a custom state event seen in the timeline does not update room state unless its type is also in `required_state`. A forgotten entry looks like "state never updates".
- Rust apps should open their own `Client::sliding_sync("myapp")` connection with a custom list, optionally alongside `SyncService` for E2EE. Swift/Kotlin apps using only the FFI cannot request custom types by sync; they would need a Rust wrapper/fork or REST `/state` reads. `subscribe_to_state_events` over FFI fires only for state that sync actually delivers.
- The TypeScript type `room_types?: string[]` lacks `null`; "untyped rooms only" needs a cast or `not_room_types`.

### Gaps
- Interaction of a custom Rust connection running in parallel with `RoomListService` was not tested.

## 6. Realtime and ephemeral data

### Takeaway
Matrix v1.20 now specifies sticky events, delayed events and the MatrixRTC core, which gives apps presence/session primitives. High-frequency data (cursors, positions) still belongs in a MatrixRTC transport such as LiveKit. Generic custom ephemeral events (MSC2477) remain unmerged, and encrypted state (MSC4362) is a draft.

### Cited Findings

| Mechanism | Status Dec 2026 | In sliding sync |
|---|---|---|
| Custom to-device | in spec; extension MSC4538 accepted | `to_device` extension |
| Sticky events MSC4354 | in spec v1.20 | MSC4480 extension, in review |
| Delayed events MSC4140 | in spec v1.20 | ordinary events once sent |
| MatrixRTC MSC4143 | in spec v1.20 | slot = state; members = sticky events |
| LiveKit transport MSC4195 | accepted, not in spec text | outside sync |
| Custom ephemeral MSC2477 | open, needs-implementation | none |
| Encrypted state MSC4362 | open draft | normal state, packed key |

Statuses of the first five: [Matrix v1.20 release](https://matrix.org/blog/2026/12/17/matrix-v1.20-release/).

**To-device**
- MSC4538 is type-agnostic (`type`, `sender`, `content`), global rather than per room, default limit 100, with its own `since`/`next_batch` acknowledgement — [MSC4538 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4538-sliding-sync-extension-to-device.md)
- The response field is `messages` in the MSC, but Synapse still emits `events` — [Synapse rest/client/sync.py](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/rest/client/sync.py)

**Sticky events**
- Message events with `sticky.duration_ms`, max. 1 hour, reliably delivered regardless of timeline gaps; any joined user permitted to send the event can use it; not for state events; durations under 5 minutes discouraged — [MSC4354 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4354-sticky-events.md)
- MSC4480: opt-in extension scoped by `lists`/`rooms`; a room entering scope gets all unexpired sticky events; events already in the timeline are not repeated; no type filter; limit is per room (default 100) — [MSC4480 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/refs/pull/4480/head/proposals/4480-sliding-sync-sticky-events.md). FCP was proposed 15 Oct 2026; PR still open — [PR 4480](https://github.com/matrix-org/matrix-spec-proposals/pull/4480)
- Synapse implements it, but `msc4354_enabled` defaults to `False` — [Synapse experimental config](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/config/experimental.py). Tuwunel and Continuwuity contain sticky-event sync code — [Tuwunel extensions.rs](https://raw.githubusercontent.com/matrix-construct/tuwunel/main/src/api/client/sync/v5/extensions.rs), [Continuwuity v5.rs](https://forgejo.ellis.link/continuwuation/continuwuity/raw/branch/main/src/api/client/sync/v5.rs)

**Delayed events**
- Server sends a (state or message) event after `delay_ms` unless restarted or cancelled — [MSC4140 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4140-delayed-events-futures.md). On Synapse they are disallowed unless `max_event_delay_duration` is set — [Synapse config docs](https://raw.githubusercontent.com/element-hq/synapse/develop/docs/usage/configuration/config_documentation.md)

**MatrixRTC / LiveKit**
- MSC4143 is explicitly generic: applications may be "a call, a shared document, or a real-time game", identified by a namespaced type; slot `state_key` = `{application_type}#{slot_id}` — [MSC4143 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4143-matrix-rtc.md)
- MSC4576 (merged 23 Nov 2026) requires `video.canPublishData` to equal `video.canPublish`, so whoever may publish media may also publish LiveKit data; NeoBoard is cited as a use case — [MSC4576](https://github.com/matrix-org/matrix-spec-proposals/pull/4576/files), [PR 4576](https://github.com/matrix-org/matrix-spec-proposals/pull/4576)
- Synapse 1.167 (Dec 2026) ships built-in MSC4195 LiveKit endpoints — [Synapse changelog](https://raw.githubusercontent.com/element-hq/synapse/develop/CHANGES.md)

**Custom ephemeral events (MSC2477)**
- Open, labelled needs-implementation; on 11 Nov 2026 a reviewer suggested closing it because sticky events cover its use cases; one Tuwunel fork merged an experimental relay — [PR 2477](https://github.com/matrix-org/matrix-spec-proposals/pull/2477)
- Sliding sync has separate fixed extensions for typing and receipts. Servers must silently ignore unknown extensions, and clients detect support via `unstable_features` — [MSC4508 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4508-sliding-sync-extension-typing.md)

**Encrypted state (MSC4362)**
- Draft, needs-implementation — [PR 4362](https://github.com/matrix-org/matrix-spec-proposals/pull/4362). Encrypted state gets type `m.room.encrypted` and `state_key` = `{type}:{state_key}`; `m.room.create` stays unencrypted — [MSC4362 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/refs/pull/4362/head/proposals/4362-simplified-encrypted-state.md)
- matrix-rust-sdk has an `experimental-encrypted-state-events` feature — [response processor](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk-base/src/response_processors/room/msc4186/mod.rs)

### Inferences
- With MSC4362 the room type stays server-visible, so `room_types` filtering keeps working. But a request for `["com.example.item","*"]` would no longer match; the app must request `["m.room.encrypted","*"]` (all encrypted state) or exact packed keys, since there is no prefix match.
- Encrypted state changes would also count as a bump in Synapse and Tuwunel, because both check only the event type.
- Suggested layering: durable world state -> state events; actions/history -> timeline events; "who is here" -> sticky events plus delayed leave; cursors/positions -> LiveKit data; private or targeted signals -> to-device.
- Sticky and timeline events persist in the room DAG and are not suited to many updates per second.

### Gaps
- No source found quantifying practical update rates through sliding sync.
- No MSC for generic custom ephemeral data in sliding sync was found.

## 7. Overall assessment and practical request shape

### Takeaway
Simplified Sliding Sync is a good fit for *discovering* custom-typed rooms and *mirroring current state*; it is weak on activity ordering for custom events, type-filtered timelines and ephemeral data.

### Cited Findings
- Tuple format, `ranges` and `filters.room_types` as accepted by Synapse today — [Synapse request model](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/types/rest/client/__init__.py)

### Inferences
Portable request for today's unstable endpoint (constructed from the sources above, untested):

```json
{
  "conn_id": "myapp",
  "lists": {
    "boards": {
      "ranges": [[0, 99]],
      "timeline_limit": 1,
      "filters": { "room_types": ["com.example.board"] },
      "required_state": [
        ["m.room.create", ""], ["m.room.name", ""],
        ["m.room.member", "$ME"], ["com.example.board.meta", ""]
      ]
    }
  },
  "room_subscriptions": {
    "!open:example.com": {
      "timeline_limit": 50,
      "required_state": [
        ["com.example.item", "*"], ["m.room.power_levels", ""],
        ["m.room.member", "$LAZY"]
      ]
    }
  }
}
```

Shortcomings and workarounds:

| Shortcoming | Workaround |
|---|---|
| Custom events do not bump | own timestamp in state; local sort |
| No timeline type filter | keep noisy data out of the room; discard client-side |
| `spaces` filter missing on Synapse | read `m.space.child`; subscribe by room ID |
| Wildcard differences between servers | name every custom type explicitly |
| Deleted state not reported by Synapse | tombstone content instead |
| Rust `RoomListService`/FFI fixed to chat | own `sliding_sync()` connection |
| Chat clients list custom rooms as chats | `not_room_types` is the client's job |

- A chat client only hides custom-type rooms if it filters by type itself; the protocol default (no filter) returns all rooms.

### Gaps
- No end-to-end test was run on any server/SDK combination; the wildcard and `timeline_limit: 0` findings deserve one before relying on them.
