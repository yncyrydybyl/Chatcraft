# Custom Matrix events: technical behaviour and design practice (state: 30 December 2026)

Status labels used below: **[SPEC]** = released spec v1.20 (17 Dec 2026); **[MSC]** = proposal, not (yet) in the spec; **[IMPL]** = behaviour read in source code of the `main`/`develop` branch on 30 Dec 2026. The latest room version in the spec is 12. Spec links point to v1.20 or `latest` (= v1.20 at access time).

## 1. Which kinds of event can be custom, and what is the status of the newer primitives?

### Takeaway
Clients can freely invent types for state events, message-like (timeline) events, to-device messages and account data; custom *ephemeral* events (EDUs) still cannot be sent. The big change of late 2026 is that **delayed events (MSC4140) and sticky events (MSC4354) are in the released spec since v1.20 (17 Dec 2026)**, and sticky events are now the sanctioned answer for "temporary shared state"; encrypted state (MSC4362) and user-defined EDUs (MSC2477) remain open proposals.

### Cited Findings

**Overview table**

| Kind | Custom allowed? | Endpoint | Status |
|---|---|---|---|
| State event | yes | `PUT /rooms/{roomId}/state/{eventType}/{stateKey}` | [SPEC] |
| Message-like / timeline | yes | `PUT /rooms/{roomId}/send/{eventType}/{txnId}` | [SPEC] |
| Sticky message event | yes (any message-like type) | same, plus `?sticky_duration_ms=` | [SPEC] since v1.20 |
| Delayed event (message, state or sticky) | yes | `PUT /rooms/{roomId}/delayed_event/{eventType}/{txnId}` | [SPEC] since v1.20, server may disable it |
| To-device | yes | `PUT /sendToDevice/{eventType}/{txnId}` | [SPEC] |
| Account data (global / per room) | yes | `PUT /user/{userId}/account_data/{type}`, `.../rooms/{roomId}/account_data/{type}` | [SPEC] |
| Ephemeral room event (EDU) | **no** | proposed `PUT .../ephemeral/{eventType}/{txnId}` | [MSC] MSC2477, open |
| Encrypted state | experimental | normal state endpoint with outer type `m.room.encrypted` | [MSC] MSC4362, draft |

(Endpoints: [CS API v1.20](https://spec.matrix.org/v1.20/client-server-api/); the last two rows: [MSC2477 text](https://raw.githubusercontent.com/ananace/matrix-doc/user-defined-edus/proposals/2477-user-defined-ephemeral-events.md), [MSC4362 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/kaylendog/msc/simplified-encrypted-state/proposals/4362-simplified-encrypted-state.md))

**Room events**
- [SPEC] "Events are not limited to the types defined in this specification. New or custom event types can be created on a whim using the Java package naming convention"; the spec's own example is `com.example.game.score`. (Naming is covered by another researcher.) — [CS API, Types of room events](https://spec.matrix.org/v1.20/client-server-api/#types-of-room-events)
- [SPEC] State events update room metadata, keyed by `(type, state_key)`, and are overwritten for the same key; message events are "transient once-off activity". — [CS API, Types of room events](https://spec.matrix.org/v1.20/client-server-api/#types-of-room-events)

**To-device**
- [SPEC] Signalling messages delivered exactly once to each client device, not stored in the room history. Meant for data that is "meaningless or undesirable to persist in the room DAG"; "not intended for conversational data". Receiving clients should "ignore any they do not understand". One message per device per transaction, all of the same type. — [CS API, Send-to-Device](https://spec.matrix.org/v1.20/client-server-api/#send-to-device-messaging)

**Account data**
- [SPEC] Custom config data for the user's own account, global or per room, synced between that user's devices and visible only to that user. Per-room data does not inherit from global data. — [CS API, Client Config](https://spec.matrix.org/v1.20/client-server-api/#client-config)

**Custom ephemeral events: MSC2477 [MSC, open]**
- Open since 2020, labels `needs-implementation` and `requires-room-version`, not in FCP. On 11 Nov 2026 kegsay suggested closing it because MSC4354 has merged and its use cases "can be achieved with sticky events". — [MSC2477 PR](https://github.com/matrix-org/matrix-spec-proposals/pull/2477)
- It would add power-level keys `ephemeral` and `ephemeral_default` (default 50). — [MSC2477 text](https://raw.githubusercontent.com/ananace/matrix-doc/user-defined-edus/proposals/2477-user-defined-ephemeral-events.md)
- Problems raised: EDUs have no reference point in the DAG, so servers may disagree on authorisation, and a sender can send different EDUs to different servers. — [MSC2477 PR](https://github.com/matrix-org/matrix-spec-proposals/pull/2477)

**Sticky events: MSC4354 [SPEC since v1.20]**
- The proposal finished FCP and was merged on 20 Oct 2026. — [MSC4354 PR](https://github.com/matrix-org/matrix-spec-proposals/pull/4354). It is in the v1.20 changelog (17 Dec 2026), for both the Client-Server and the federation API and for all room versions. — [v1.20 changelog](https://spec.matrix.org/v1.20/changelog/v1.20/)
- Definition: "a primitive that allows clients to share temporary state within a room without having to rely on state events". It is a *message event* that, while sticky, is reliably delivered to all joined users and servers regardless of sync gaps. — [CS API, Sticky Events](https://spec.matrix.org/v1.20/client-server-api/#sticky-events)
- Duration: the server caps it at 1 hour (3,600,000 ms); values below 300,000 ms (5 min) SHOULD NOT be used because of clock skew. Longer stickiness means re-sending. — [CS API, delayed_event endpoint](https://spec.matrix.org/v1.20/client-server-api/#put_matrixclientv3roomsroomiddelayed_eventeventtypetxnid), [Sticky Events](https://spec.matrix.org/v1.20/client-server-api/#sticky-events)
- They may be encrypted. Newly joined users also get unexpired sticky events, and history-visibility checks are not applied to them. — [Sticky Events](https://spec.matrix.org/v1.20/client-server-api/#sticky-events)
- State-like map: put a string `sticky_key` in `content`; clients key by `(room_id, sender, type, content.sticky_key)`. Winner = highest `origin_server_ts + sticky.duration_ms`, then highest event ID. Consequences stated in the spec: never use a shorter duration than the previous event for the same key; wait at least 1 ms between sends; delete an entry by sending the same key with the other properties omitted. — [Building ephemeral state-like maps](https://spec.matrix.org/v1.20/client-server-api/#building-ephemeral-state-like-maps)
- Clients MUST use `unsigned.sticky_duration_remaining_ms` for expiry, not `origin_server_ts`. Redaction removes stickiness, so redact only with a redaction that is itself sticky. Servers may cap the number of sticky events per sender. — [Sticky Events](https://spec.matrix.org/v1.20/client-server-api/#sticky-events)
- Known weaknesses named by the MSC: no guarantee that all servers agree on whether an event is accepted; "flickering" through old values after a server has been offline; encryption reduces reliability. — [MSC4354 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4354-sticky-events.md)
- [IMPL] Synapse 1.167.1 (develop): `msc4354_enabled` still defaults to `False`. — [Synapse experimental.py](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/config/experimental.py). An issue of 11 Dec 2026 asks to enable MSC4140/MSC4354 by default; a contributor answered on 29 Dec that more work may be needed before stabilising. — [Synapse #20623](https://github.com/element-hq/synapse/issues/20623)
- The Sliding Sync extension for sticky events (MSC4480) is not accepted yet; it awaits Spec Core Team review. — [TWIM 2026-12-18](https://matrix.org/blog/2026/12/18/this-week-in-matrix-2026-12-18/)

**Delayed events: MSC4140 [SPEC since v1.20]**
- The homeserver sends an event after `delay_ms`; the client can `restart`, `send` or `cancel` it. Works for message events, for state events (`state_key`) and for sticky events (`sticky_duration_ms`); the last two are mutually exclusive. — [Delayed Events](https://spec.matrix.org/v1.20/client-server-api/#delayed-events)
- The server advertises limits in the capability `m.delayed_events` (`max_delay_ms`, `max_scheduled`). If the capability is missing, clients MUST treat the feature as disabled. — [m.delayed_events capability](https://spec.matrix.org/v1.20/client-server-api/#mdelayed_events-capability)
- It may be sent up to 30 s late. Permissions are checked again at send time, and events that fail permission or rate-limit checks are cancelled. — [Sending delayed events](https://spec.matrix.org/v1.20/client-server-api/#sending-delayed-events)
- [IMPL] Synapse: off unless `max_event_delay_duration` is set (default `null`). — [Synapse config manual](https://raw.githubusercontent.com/element-hq/synapse/develop/docs/usage/configuration/config_documentation.md)

**Encrypted state: MSC4362 [MSC, draft]**
- Open draft, labels include `needs-implementation`, not in FCP; experimental code exists in matrix-js-sdk, matrix-rust-sdk and element-web. — [MSC4362 PR](https://github.com/matrix-org/matrix-spec-proposals/pull/4362)
- Mechanism: outer `type` = `m.room.encrypted`, outer `state_key` = `{type}:{state_key}`; opt-in via `encrypt_state_events` in `m.room.encryption`. Eight protocol-critical types (create, member, join_rules, power_levels and so on) stay in the clear. Type and state key **remain readable by the server**, and together must fit in 255 bytes. — [MSC4362 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/kaylendog/msc/simplified-encrypted-state/proposals/4362-simplified-encrypted-state.md)
- The text names ongoing whiteboard sessions as an example of state that new joiners could not read without key sharing (MSC4268). — [MSC4362 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/kaylendog/msc/simplified-encrypted-state/proposals/4362-simplified-encrypted-state.md). MSC4268 has been in the spec since v1.19. — [v1.19 changelog](https://spec.matrix.org/v1.20/changelog/v1.19/)
- Reviewers noted in March 2026 that permission checks rest on the outer type `m.room.encrypted`. — [MSC4362 PR](https://github.com/matrix-org/matrix-spec-proposals/pull/4362)

### Inferences
- Before v1.20 the usual choice for live data was "state or nothing". For new designs, sticky events are the forward-looking choice for presence, cursors-per-session, locks and lobby membership, but they need a runtime check and a fallback until servers enable them by default.
- Delayed + sticky event together form a dead-man's switch ("player left") without a bot: schedule a "left" event and keep restarting it.
- Today, custom *state* in an encrypted room is in practice plaintext for the server. Sensitive data belongs in encrypted message-like events or to-device messages.

### Gaps
- Support for v1.20 sticky/delayed events in homeservers other than Synapse was not checked.
- For MSC4140 the exact acceptance date was not confirmed; only its inclusion in v1.20.

## 2. State, timeline, to-device or account data? Which hard limits apply?

### Takeaway
State = small, long-lived, "current value" data under permission control; timeline = append-only history (moves, stock bookings, strokes); sticky = temporary shared values; to-device = targeted signalling; account data = private settings. Hard limits: 64 KiB per event, 255 bytes for `type` and `state_key`, integers only, and redaction empties custom content completely.

### Cited Findings

**Size and JSON**
- [SPEC] The complete event MUST NOT exceed 65,536 bytes in federation format including signatures, as canonical JSON. `type` and `state_key` are each limited to 255 bytes. — [Size limits](https://spec.matrix.org/v1.20/client-server-api/#size-limits)
- [SPEC] Canonical JSON: numbers must be integers in [-(2^53)+1, 2^53-1]; "Float values are not permitted". — [Appendices, Canonical JSON](https://spec.matrix.org/v1.20/appendices/#canonical-json). Current room versions enforce this strictly: `/send` returns 400 `M_BAD_JSON`, and over federation the event is discarded. — [Room v12, Canonical JSON](https://spec.matrix.org/v1.20/rooms/v12/#canonical-json)
- [IMPL] To-device content has no size limit in the spec yet; Synapse uses its own limit of 65,536 bytes. — [Synapse constants.py](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/api/constants.py)
- [SPEC] Event bodies are untrusted; applications must validate the shape before using them. — [Room event format](https://spec.matrix.org/v1.20/client-server-api/#room-event-format)

**State keys and overwriting**
- [SPEC] State is overwritten if room ID, type and state key all match. The state endpoint takes no transaction ID. — [PUT state](https://spec.matrix.org/v1.20/client-server-api/#put_matrixclientv3roomsroomidstateeventtypestatekey)
- [SPEC] A `state_key` starting with `@` is only accepted if it equals the sender's own user ID. This applies to custom types too. — [Room v12, auth rules](https://spec.matrix.org/v1.20/rooms/v12/#authorisation-rules)
- MSC3757 ("Restricting who can overwrite a state event", i.e. several owned keys per user) was **rejected**; its FCP to close ended on 26 Oct 2025, and the Spec Core Team pointed to approaches such as MSC4354. — [MSC3757 PR](https://github.com/matrix-org/matrix-spec-proposals/pull/3757)
- Arguments against per-user/per-device data in state: unprivileged users could pile up state that can never be cleaned up because the DAG is append-only; state resolution "can cause rollbacks". Live location sharing is named as having the same problem. — [MSC4354 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4354-sticky-events.md)
- [SPEC] On room upgrade, servers copy only a recommended list of `m.*` state; they should *not* transfer state that is sensitive to who sent it, "such as events outside of the Matrix namespace". — [CS API, Room upgrades](https://spec.matrix.org/v1.20/client-server-api/#room-upgrades)

**Redaction**
- [SPEC] Redaction strips `content` completely except for six listed `m.room.*` types (member, create, join_rules, power_levels, history_visibility, redaction). `type`, `state_key` and `sender` survive. — [Room v12, Redactions](https://spec.matrix.org/v1.20/rooms/v12/#redactions)
- [SPEC] A redacted state event still occupies its key; the value does not fall back to the previous one. — [CS API, Redactions](https://spec.matrix.org/v1.20/client-server-api/#redactions)

**Rate limits**
- [SPEC/doc oddity] The spec marks `/send` and `/state` as "Rate-limited: No", but the delayed-event endpoint as "Yes". — [CS API](https://spec.matrix.org/v1.20/client-server-api/#sending-events-to-a-room)
- [IMPL] Real servers do limit: Synapse default `rc_message` is **0.2 events per second with a burst of 10** per account; creating delayed events counts towards it, while managing them has its own limit `rc_delayed_event_mgmt` (1/s, burst 5). — [Synapse config manual](https://raw.githubusercontent.com/element-hq/synapse/develop/docs/usage/configuration/config_documentation.md)

### Inferences

**Decision table** (synthesised from the findings above)

| Need | Use | Reason / caution |
|---|---|---|
| Configuration, board metadata, item master data, rule set | State, one `state_key` per object | Everyone gets the current value; not encrypted; last writer wins |
| Moves, strokes, stock bookings, audit trail | Timeline events | History, encryption, no lost updates; every client must fold the log |
| Large documents, images, snapshots | Media upload + `mxc://` reference in the event | 64 KiB limit |
| Lobby presence, "who is editing", turn timer, soft lock | Sticky event with `sticky_key` (+ delayed event for "left") | Expires by itself; needs server support |
| Private hand of cards, WebRTC signalling, secrets for one person | To-device (encrypted with Olm) | Not in history; needs device handling |
| Personal view settings, last opened board | Account data | Only visible to the user; not end-to-end encrypted by default |
| Cursor positions at several Hz | Not Matrix events; use a data channel (MatrixRTC/WebRTC) or strong throttling | 0.2 events/s default in Synapse |

- **Inventory:** do not store `quantity` in a state event that several people update. Two concurrent writes both based on 10 lose one booking. Send `delta` bookings as timeline events and derive the stock; optionally write a snapshot as state with the event ID up to which it counts.
- **Board games:** treat each move as an event containing a move number and a reference to the previous move, and let every client validate deterministically. The homeserver checks only power levels, not game rules, so illegal moves must be ignored by clients or handled by a referee bot.
- **Whiteboards:** send batched strokes/CRDT operations per event, plus periodic snapshots (as media) so new joiners need not replay everything.
- Floats: use integers in a smaller unit (cents, milli-pixels) or strings ("12.50").
- Encrypted events lose usable space: Megolm ciphertext is Base64, which grows data by about a third. That leaves under roughly 48 KiB of plaintext (65,536 × 3/4 = 49,152 bytes before overhead). Own calculation; aim for well under 40 KiB.
- Put everything needed to identify the object in `state_key` (not only in `content`), because it survives redaction. Do not put personal data in it, for the same reason.
- Prefer deleting state by writing `{}` or a `deleted: true` marker to redacting it, if you need to keep meaning; both leave the key in the room forever.

### Gaps
- No official recommended maximum number of state events per room was found.
- The effective overhead of encryption was calculated, not measured.

## 3. Power levels and the effects of encryption

### Takeaway
Every custom type can have its own power level, but in encrypted rooms this works only for state events, because the server sees all message-like events as `m.room.encrypted`. The same blindness breaks server-side push rules, type filters, search and relation filtering by type.

### Cited Findings

**Power levels**
- [SPEC] The required level is `events[<type>]` if present; otherwise `state_default` (default **50**) for state events and `events_default` (default **0**) for message events. — [m.room.power_levels](https://spec.matrix.org/v1.20/client-server-api/#mroompower_levels)
- [SPEC] The server enforces this in the auth rules: if the event type's required level exceeds the sender's level, the event is rejected. — [Room v12, auth rules](https://spec.matrix.org/v1.20/rooms/v12/#authorisation-rules)
- [SPEC] Redacting one's own event needs the `m.room.redaction` level; other people's events additionally need `redact` (default 50). — [m.room.power_levels](https://spec.matrix.org/v1.20/client-server-api/#mroompower_levels)

**Encryption**
- [SPEC] In encrypted rooms message-like events are sent with type `m.room.encrypted`; the real type is inside the ciphertext. — [m.room.encrypted](https://spec.matrix.org/v1.20/client-server-api/#mroomencrypted)
- [SPEC] Push rules for encrypted events are "all or nothing": the server cannot match on content. The defaults `.m.rule.encrypted` and `.m.rule.encrypted_room_one_to_one` notify for every encrypted event. — [Push rules](https://spec.matrix.org/v1.20/client-server-api/#push-rules)
- [SPEC] Server-side search covers only `content.body` of `m.room.message` plus room name and topic, and not encrypted rooms. Custom types are therefore never searchable server-side. — [Search categories](https://spec.matrix.org/v1.20/client-server-api/#search-categories)
- [SPEC] `m.relates_to` must stay in the clear outside the ciphertext, otherwise the server cannot aggregate; a copy inside the ciphertext is ignored. — [Forming relationships](https://spec.matrix.org/v1.20/client-server-api/#forming-relationships-between-events)
- Encrypted sticky events expose only room ID and sender of the four-part key to the server; type and `sticky_key` are hidden, so the server cannot filter by them. — [MSC4354 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4354-sticky-events.md)
- [IMPL] matrix-rust-sdk encrypts custom events automatically in encrypted rooms, except `m.reaction`. — [matrix-rust-sdk room/mod.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk/src/room/mod.rs)
- [SPEC] Sync filters work by event type (`types`, `not_types`). — [Filtering](https://spec.matrix.org/v1.20/client-server-api/#filtering). Sliding Sync (MSC4186, proposal merged 29 Jun 2026, but not in spec v1.20) lets the client request exactly the state `(type, state_key)` it needs via `required_state.include/exclude`. — [MSC4186 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4186-simplified-sliding-sync.md), [v1.20 release post](https://matrix.org/blog/2026/12/17/matrix-v1.20-release/)

**Example configuration** (own example)
```json
{
  "events_default": 0,
  "state_default": 50,
  "events": {
    "com.example.inventory.item": 50,
    "com.example.inventory.booking": 10,
    "com.example.game.seat": 0
  }
}
```

### Inferences
- With default settings an ordinary user (level 0) can send *any* custom timeline event but *no* custom state event. An app that lets normal members write state must set `events` when creating the room (`power_level_content_override`) or have an admin change it. This is an easy trap for a first implementation.
- In the example, `booking: 10` has **no effect in an encrypted room**, because the server only sees `m.room.encrypted`. A level for `m.room.encrypted` would cover chat and app events alike. Options: check the sender's level on the client after decryption, use a separate room for the app, or use a bot as the authority.
- Encrypted custom events can cause push wake-ups: the server sends a push for every encrypted event under the default rules, and only the client can suppress the visible notification after decryption. High-frequency app data therefore belongs in a separate, muted room or in sub-rooms of a space.
- A client-side filter by custom type cannot save bandwidth in encrypted rooms.
- With MSC4362, all encrypted state would share one server-side level (that of `m.room.encrypted`), unless the proposal changes. Do not plan on per-type rights there.

### Gaps
- How Element's mobile push extensions treat an unknown decrypted type was not checked.

## 4. Fallback, extensibility, relations, unknown types, notifications and unread counts

### Takeaway
Unknown event types are silently dropped or hidden by mainstream clients, and they create neither visible messages nor (in unencrypted rooms) notifications. Extensible events, the planned general fallback, are still not usable in any stable room version. Whoever wants chat users to see something must send an additional `m.room.message`, or put the custom data as extra keys into one.

### Cited Findings

**Extensible events (MSC1767)**
- The core MSC is accepted and merged into the proposals repository (2023), but the SCT notes call it "BLOCKED" as it needs a room version; labels include `blocked`, `requires-room-version`, `spec-pr-missing`. — [MSC1767 PR](https://github.com/matrix-org/matrix-spec-proposals/pull/1767)
- The MSC itself says it will not be written into the spec until all "core" extensible events MSCs pass and a stable room version exists. — [MSC1767 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/1767-extensible-events.md)
- The v1.20 release post (17 Dec 2026) does not mention extensible events. — [v1.20 release post](https://matrix.org/blog/2026/12/17/matrix-v1.20-release/). A project board "Extensible Events" exists in the matrix-org GitHub organisation, last updated 16 Dec 2026 (contents not readable). — [matrix-org projects](https://github.com/orgs/matrix-org/projects?query=extensible)
- Idea: top-level keys in `content` are reusable "content blocks"; a client that does not know the type looks for blocks it does know. All types are strongly recommended to carry at least `m.text`. The worked example is a custom temperature event: `org.example.temperature` with `m.text` plus `org.example.probe_value`. — [MSC1767 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/1767-extensible-events.md)
- Unknown *state* events should not be rendered through fallback, even with `m.text`. One event must represent only one logical piece of information. — [MSC1767 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/1767-extensible-events.md)
- Until stable, the prefix is `org.matrix.msc1767` (for example `org.matrix.msc1767.text`). — [MSC1767 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/1767-extensible-events.md)
- [IMPL] Synapse: `msc1767_enabled` defaults to `False`. — [Synapse experimental.py](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/config/experimental.py)

**Relations**
- [SPEC] Any event can relate to another in the same room via `m.relates_to: {rel_type, event_id}`; custom `rel_type` values are allowed (namespaced; the spec shows `org.example.relationship`). — [Forming relationships](https://spec.matrix.org/v1.20/client-server-api/#forming-relationships-between-events)
- [SPEC] Aggregation formats are defined per `rel_type`; the spec defines replacements, annotations, threads and references (rich replies have no `rel_type`). — [Relationship types](https://spec.matrix.org/v1.20/client-server-api/#relationship-types)
- [SPEC] `GET /relations/{eventId}/{relType}/{eventType}` returns all children of an event; useful for "all moves of game X". Filters apply to recursive results as well. — [Relationships API](https://spec.matrix.org/v1.20/client-server-api/#relationships-api)
- [SPEC] `m.reference` is aggregated as a list (`chunk`) of the child event IDs. — [Reference relations](https://spec.matrix.org/v1.20/client-server-api/#reference-relations)
- [SPEC] State events do not receive bundled aggregations. Redacting the parent leaves the children in place. Children in non-visible history are missing from aggregations; the spec names votes as an example of where this matters. — [Aggregations](https://spec.matrix.org/v1.20/client-server-api/#aggregations-of-child-events)

**Unknown types in clients**
- [IMPL] Element Web: a type without a registered tile gets no renderer and is not shown; only with "show hidden events" does it appear as JSON. Modules can register their own renderers through the module API (`customComponents`). — [EventTileFactory.tsx](https://raw.githubusercontent.com/element-hq/element-web/develop/apps/web/src/events/EventTileFactory.tsx)
- [IMPL] matrix-rust-sdk UI timeline (the base for Element X): the default filter shows a fixed list of message-like types and drops everything else (`_ => false`), while *all* state events pass the filter. Apps can supply their own filter. — [timeline/controller/mod.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk-ui/src/timeline/controller/mod.rs)

**Notifications and unread counts**
- [SPEC] "If no rules match an event, the homeserver MUST NOT notify the Push Gateway." The default message rules match only `m.room.message` (and `m.room.encrypted`), so an unencrypted custom event does not trigger them. — [Push rules](https://spec.matrix.org/v1.20/client-server-api/#push-rules)
- [SPEC] Users/clients can add their own rules, for example an `override`/`underride` rule with `event_match` on `type`. — [Push rules](https://spec.matrix.org/v1.20/client-server-api/#push-rules)
- [IMPL] Element Web counts an event as unread only if it has a renderer; hidden events never count. — [Unread.ts](https://raw.githubusercontent.com/element-hq/element-web/develop/apps/web/src/Unread.ts)
- [IMPL] matrix-rust-sdk counts only a fixed list as unread: messages, polls, stickers and `m.room.encrypted`; other types are "not interesting". — [read_receipts.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk/src/event_cache/caches/read_receipts.rs)
- MSC4186 (Sliding Sync): any event moves a room to the top of the server-side list window, but `bump_stamp` is based only on listed types (messages, encrypted, stickers, calls, polls, beacons, create). — [MSC4186 PR](https://github.com/matrix-org/matrix-spec-proposals/pull/4186)

### Inferences

**Three fallback patterns usable today**

| Pattern | Visible in normal clients? | Good for |
|---|---|---|
| Pure custom type | no | Machine data, moves, strokes |
| `m.room.message` (often `m.notice`) with `body` + extra namespaced key in `content` | yes, as text | Results, invitations, alerts: "Anna won the match" |
| Custom events + occasional summary message (by client or bot) | only the summary | Games, inventory with low-stock alert |

- Pattern 2 example (own example):
```json
{
  "msgtype": "m.notice",
  "body": "Stock low: 3 screws M4 left",
  "com.example.inventory.alert": { "v": 1, "item": "screw-m4", "left": 3 }
}
```
- It is cheap to add an MSC1767-style text block already (`org.matrix.msc1767.text`), but do not rely on any client showing it.
- Recommended structure for a game or board: one root event (timeline), all moves with `rel_type: m.reference` or a custom `rel_type` to the root. Use `m.thread` only if the moves should appear in a thread. Remember that `m.relates_to` is readable by the server even in encrypted rooms.
- A custom rel_type can be fetched through `/relations`, but do not expect servers to bundle it in `unsigned`; clients must aggregate themselves.
- Encrypted rooms: an app event may briefly count as unread while it is not yet decrypted, and it triggers the "encrypted" push rule on the server.

### Gaps
- FluffyChat, Cinny, Nheko and others were not checked.
- No published timetable for an extensible-events room version was found.

## 5. Versioning, migration and SDK support

### Takeaway
There is no official schema-versioning mechanism for custom events. The usable building blocks are a new type name for breaking changes, tolerant parsing for additive changes, and reading old and new types in parallel. All major SDKs support custom events; ruma/matrix-rust-sdk offers the strongest typing, matrix-widget-api requires explicit permissions per type.

### Cited Findings

**Versioning patterns seen in the protocol**
- [SPEC] Do not assume that all expected fields exist or have the expected type. — [Room event format](https://spec.matrix.org/v1.20/client-server-api/#room-event-format)
- Matrix itself migrates by changing names: MSCs use an unstable prefix and later the stable name (MSC1767: `org.matrix.msc1767.message` → `m.message`). — [MSC1767 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/1767-extensible-events.md)
- [IMPL] ruma supports reading two type names in its own event enums through an `alias` attribute, meant for stable/unstable prefixes. — [ruma-macros lib.rs](https://raw.githubusercontent.com/ruma/ruma/main/crates/ruma-macros/src/lib.rs)
- [IMPL] Warning example: matrix-js-sdk 45.x switched `m.rtc.member` to the stable name and marked it as "breaking previous users of the unstable sticky event type". — [matrix-js-sdk changelog](https://raw.githubusercontent.com/matrix-org/matrix-js-sdk/develop/CHANGELOG.md)

**ruma (0.18.0 / ruma-events 0.36.0 on docs.rs)**
- `#[derive(EventContent)]` with `#[ruma_event(type = "...", kind = ...)]`. Kinds: `MessageLike`, `State`, `GlobalAccountData`, `RoomAccountData`, `ToDevice`, `EphemeralRoom`. State needs `state_key_type`. — [ruma events docs](https://docs.rs/ruma/latest/ruma/events/index.html), [ruma-macros lib.rs](https://raw.githubusercontent.com/ruma/ruma/main/crates/ruma-macros/src/lib.rs)
```rust
#[derive(Clone, Debug, Deserialize, Serialize, EventContent)]
#[ruma_event(type = "org.example.event", kind = State, state_key_type = String)]
pub struct ExampleContent { field: String }
```
  — [ruma-events lib.rs](https://raw.githubusercontent.com/ruma/ruma/main/crates/ruma-events/src/lib.rs)
- The macro also generates the redacted form and a "possibly redacted" form; for state, fields lost on redaction must be optional or have `#[serde(default)]`. Struct names must end in `Content`, ideally `EventContent`. — [ruma-macros lib.rs](https://raw.githubusercontent.com/ruma/ruma/main/crates/ruma-macros/src/lib.rs)
- Limitation: custom types are not part of the `Any…Event` enums; they must be deserialised from `Raw<_>`. — [ruma-events lib.rs](https://raw.githubusercontent.com/ruma/ruma/main/crates/ruma-events/src/lib.rs)

**matrix-rust-sdk (0.21.0, 17 Dec 2026)**
- `room.send(content)` takes any derived message-like type; the docs contain an example headed "Custom events work too". `send_raw` takes a type name plus JSON. State: `send_state_event`, `send_state_event_for_key`, `send_state_event_raw`, `get_state_events_static`; also `account_data_static` / `set_account_data`. — [room/mod.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk/src/room/mod.rs)
- Event handlers are selected by the static kind/type of the event argument, for any type implementing `SyncEvent`; handler kinds include state, message-like, to-device and account data. — [event_handler/mod.rs](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk/src/event_handler/mod.rs)
- Sticky events: `with_sticky_duration` (feature `unstable-msc4354`), check with `Client::supports_sticky_events`; delayed events via `into_delayed`; encrypted state behind `experimental-encrypted-state-events`. — [matrix-rust-sdk changelog](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk/CHANGELOG.md)

**matrix-js-sdk (45.4.0, 17 Dec 2026)**
- `sendEvent`, `sendStateEvent`, `setAccountData` and `setRoomAccountData` are typed through the interfaces `TimelineEvents`, `StateEvents`, `AccountDataEvents` and `RoomAccountDataEvents`; `sendToDevice` takes a free string. — [client.ts](https://raw.githubusercontent.com/matrix-org/matrix-js-sdk/develop/src/client.ts), [@types/event.ts](https://raw.githubusercontent.com/matrix-org/matrix-js-sdk/develop/src/@types/event.ts)
- Sticky/delayed: `_unstable_sendStickyEvent`, `_unstable_sendDelayedEvent`, `_unstable_sendDelayedStateEvent`, `_unstable_sendStickyDelayedEvent`; the names still carry `_unstable_`. — [client.ts](https://raw.githubusercontent.com/matrix-org/matrix-js-sdk/develop/src/client.ts)

**Widgets (matrix-widget-api)**
- MSC2762 (send/receive events) is still an open proposal; last review comments February 2026. — [MSC2762 PR](https://github.com/matrix-org/matrix-spec-proposals/pull/2762)
- Therefore the code uses unstable capability strings: `org.matrix.msc2762.send.event:<type>`, `…receive.event:<type>`, `…send.state_event:<type>#<state_key>`, `…receive.state_event:…`; to-device `org.matrix.msc3819.send.to_device:<type>`; room account data `com.beeper.capabilities.<send|receive>.room_account_data:<type>`. — [WidgetEventCapability.ts](https://raw.githubusercontent.com/matrix-org/matrix-widget-api/master/src/models/WidgetEventCapability.ts)
- A type containing `#` must be escaped. State capabilities without a key cover all keys. — [WidgetEventCapability.ts](https://raw.githubusercontent.com/matrix-org/matrix-widget-api/master/src/models/WidgetEventCapability.ts)
- Delayed and sticky events need extra capabilities, all marked experimental (`org.matrix.msc4157.send.delayed_event`, `org.matrix.msc4157.update_delayed_event`, `org.matrix.msc4407.send.sticky_event`, `org.matrix.msc4407.receive.sticky_event`). — [Capabilities.ts](https://raw.githubusercontent.com/matrix-org/matrix-widget-api/master/src/interfaces/Capabilities.ts)
- Per MSC2762 the host client encrypts and decrypts; the widget needs no knowledge of encryption. Users should be asked for approval of the capabilities. — [MSC2762 text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/travis/msc/widgets-send-receive-events/proposals/2762-widget-event-receiving.md)

### Inferences

**Recommended versioning rules**
1. Additive change (new optional field): same type; readers ignore unknown fields and preserve them when rewriting state.
2. Breaking change: new type name, for example `com.example.board.item.v2`. Old clients ignore it instead of misreading it. Update `events` in the power levels for the new name.
3. A `version` integer in `content` helps for internal variants, but readers must then define what they do with a higher number (ignore and show "please update").
4. Migration: first ship readers for old + new, then switch writers, optionally write both for a transition period. Timeline history cannot be rewritten, so readers for old versions must be kept permanently.
5. State migration needs one authorised actor (admin client or bot); otherwise several clients migrate at once.
6. Publish the schema (JSON Schema plus example events) with the project.

**Checklist for a new custom event**
1. Is there already an `m.*` type or MSC? 2. Persistent, temporary or targeted? 3. Who may write, and does this hold in encrypted rooms? 4. What happens with two simultaneous writes? 5. Does it stay well below 64 KiB, without floats? 6. What remains after redaction? 7. What does a user of an ordinary client see? 8. How often is it sent (rate limit, push)? 9. How is v2 introduced? 10. Does the reader validate every field?

- In TypeScript, custom types are normally added by declaration merging (`declare module "matrix-js-sdk/..." { interface TimelineEvents { "com.example.game.move": MoveContent } }`). This follows from the interface-based typing; no official guide for it was found.
- Because ruma's custom types are outside the enums, generic code (timeline, `Any…Event` matches) will not see their fields; plan on `Raw` or typed event handlers.

### Gaps
- No official Matrix guidance on versioning custom schemas was found; the rules above are derived, not cited.
- SDKs for Dart, Python, Kotlin/Trixnity were not checked.
- GitHub label/status data was read via a page-summarising tool because direct API access was blocked; file contents were read directly.
