# Data applications on Matrix (documents, tasks, calendars, CMS, social, IoT, inventory) and their room types

Method note: as of 2026-12-30. Unless stated otherwise, identifiers were read directly in source code of shallow git clones (default branch HEAD) and "last commit" is the HEAD commit date of that clone. Spec version consulted: Client-Server API v1.20. MSC pull request states were read from the PR pages via a summarising fetch tool; MSC texts for 4569, 3089 and 4362 were read raw. No app was run. Links to repositories point to the repo or to the file in which the identifier was seen.

## 1. Which apps define their own room types, and what is their data model?

### Takeaway
Custom room types for data are real but still a minority pattern. In code we verified them in Commet (calendar, photo album), PIAF/MinesTRIX (notes, formerly todo lists), Haven and PIAF (social profiles/groups, MSC4501), Circles (abandoned), Nordeck NeoDateFix (meetings), BugMine (dormant) and the matrix-calendar-sdk (MSC4496). Many others use no type and identify rooms by a marker state event, a purpose event on an `m.space`, the room name, an account-data index, or simply a room ID supplied by the user.

### Cited Findings

**Spec basis**
- The spec says room types "are best applied when a client might need to differentiate between two different rooms, such as conversation-holding and data-holding". It specifies `m.space` and `m.policy` (added in v1.20); other types are permitted through namespaced identifiers and set with `creation_content`. — [Client-Server API v1.20, "Types"](https://spec.matrix.org/latest/client-server-api/#types)
- `m.policy` (MSC3784) is therefore the first standardised *data-holding* non-space room type; released with v1.20 on 2026-12-17. — [Matrix v1.20 release](https://matrix.org/blog/2026/12/17/matrix-v1.20-release/)

**Overview table (verified in code unless flagged)**

| Project | Purpose | Status (last commit) | Room type | Where the data lives |
|---|---|---|---|---|
| Commet | chat client with calendar and album rooms | active, 2026-12-22 | `chat.commet.calendar`, `chat.commet.photo_album` | calendar: timeline events related to a root event, pointer in state; album: media in the timeline (album storage not examined in depth) |
| PIAF (ex MinesTRIX), Rust | social client with notes | active, 2026-12-28 | `cc.carnot.piaf.note`; `org.matrix.msc4501.social.profile` / `.group` | encrypted timeline: Yjs updates + chunked snapshots |
| MinesTRIX, old Flutter branch | social, todo, calendar | superseded, 2025-11-12 | `fr.henri2h.todo` | timeline |
| Haven Desktop | Element Web fork with social app | active, 2026-12-30 | `org.matrix.msc4501.social.profile` / `.group` | timeline posts |
| NeoDateFix (matrix-meetings) | meeting scheduling | active, 2026-12-29, bot 2.9.0 | `net.nordeck.meetings.meeting`, `net.nordeck.meetings.breakoutsession` | one state event with iCalendar-like data |
| matrix-calendar-sdk | Rust SDK for MSC4496 | active, 2026-10-05 | `org.matrix.msc4496.calendar` (stable `m.calendar`) | timeline + metadata in state |
| MSC4569 / Tammy | calendar | open MSC, prototype | `m.calendar` (proposed) | state per record, timeline patches, room account data |
| Circles | E2EE social network, galleries | **abandoned**, 2025-02-03 | `org.futo.social.timeline`, `.group`, `.gallery` | encrypted timeline + media |
| BugMine | issue tracker | **dormant**, 2024-07-09 | `gay.rory.bugmine.project` | issues as timeline events, project info in state |
| matrix-apps | CRM + docs prototype | prototype, 2026-08-07 | none (`m.space` for the doc root) | encrypted timeline; index in account data |
| Matrix Issue Tracker Widget | schema-driven kanban | early, 2026-02-27 | none | state events |
| Acter (ex Effektio) | tasks, events, pins | **discontinued**, 2025-10-16 | none: `m.space` + purpose event | custom timeline events |
| Files SDK / MSC3089 | file trees | **dormant** (SDK 2023-11-29, demo 2025-01-31) | none: `m.space` + purpose event | file events in timeline, index in state |
| matrix-crdt | Yjs backend library | **dormant**, 2023-05-04 | none | timeline updates + snapshots |
| MatrixCrudRepository | CRUD persistence | **dormant**, 2024-02-10 | none: marker state event | one room per record, state |
| medienhaus-cms / -spaces | CMS, art school portal | dormant, 2024-07-12 / 2024-12-04 | none custom: `m.space`, literal `m.room` + meta event | state meta + timeline content |
| Populus-Viewer | PDF annotation | active, 2026-12-29 | none: `m.space` + extra key in create event | create event, `m.space.child`, timeline |
| MatrixFS | FUSE filesystem | **abandoned**, 2021-02-02 | none | state, path as state key |
| opsdroid Matrix database | bot memory | opsdroid 2025-11-24 | none | state, or encrypted timeline + state pointer |
| NeoChoice (matrix-poll) | polls widget | active, 2026-12-24, v1.6.4 | none (runs in host room) | poll definition in state, votes in timeline |

**Calendars and events**
- *Commet*. `createRoom` sets `creation_content.type` to `chat.commet.photo_album` or `chat.commet.calendar`; for calendars it also pre-installs a widget via `im.vector.modular.widgets`. — [matrix_client.dart](https://github.com/commetchat/commet/blob/main/commet/lib/client/matrix/matrix_client.dart)
- Commet maps `room_type` from room summaries back to its own UI, so rooms are recognised before joining. — [matrix_client_extensions.dart](https://github.com/commetchat/commet/blob/main/commet/lib/client/matrix/extensions/matrix_client_extensions.dart)
- Commet calendar data: a root timeline event `chat.commet.calendar_create`; a state event `chat.commet.calendars` (empty state key) holding the root event ID; entries as `chat.commet.calendar_events` timeline events related to the root by `m.reference`, format `chat.commet.calendar.event.rfc8984`, fetched through relations with a limit of 100 per page. — [calendar.dart](https://github.com/commetchat/commet/blob/main/widgets/calendar/lib/calendar.dart)
- The same file contains a **migration away from state**: earlier versions kept each user's events in a state event `chat.commet.calendar_event` with the user ID as state key; the code moves them to timeline events and empties the state. — [calendar.dart](https://github.com/commetchat/commet/blob/main/widgets/calendar/lib/calendar.dart)
- Calendar and photo album rooms shipped in v0.4.0; encryption for calendar rooms followed in v0.4.1. — [TWIM 2026-02-06](https://matrix.org/blog/2026/02/06/this-week-in-matrix-2026-02-06/), [TWIM 2026-03-06](https://matrix.org/blog/2026/03/06/this-week-in-matrix-2026-03-06/)
- *NeoDateFix*. Its data model doc states that rooms have type `net.nordeck.meetings.meeting` or `net.nordeck.meetings.breakoutsession`. State event `net.nordeck.meetings.metadata` holds `calendar[]` (uid, dtstart, dtend, rrule), `force_deletion_at` and `external_data`; `m.room.tombstone` marks a cancelled meeting; a bot executes commands sent as room messages ("RPC over Matrix"); an optional "room reaper" service prunes rooms. — [data-model.md](https://github.com/nordeck/matrix-meetings/blob/main/docs/data-model.md)
- *MSC4569 "Calendar"* (Benedict Benken, connect2x; open, label needs-implementation) proposes room type `m.calendar`; state `m.jscalendar.group` (exactly one) and `m.jscalendar.event` (state key = record uid); timeline `m.jscalendar.patch` for participant changes; room account data `m.jscalendar.patch.<state_key>` for private data. The type "just marks the room's main purpose" and does not prevent messages. — [proposal text](https://github.com/benkuly/matrix-spec-proposals/blob/calendar/proposals/4569-calendar.md), [PR](https://github.com/matrix-org/matrix-spec-proposals/pull/4569)
- MSC4569 lets the same state events live in ordinary rooms or spaces too; the room type is optional. — [proposal text](https://github.com/benkuly/matrix-spec-proposals/blob/calendar/proposals/4569-calendar.md)
- *Tammy*: hackathon result of May 2026, "every calendar event is a Matrix room". — [TWIM 2026-05-15](https://matrix.org/blog/2026/05/15/this-week-in-matrix-2026-05-15/). A prototype was announced for the Matrix Conference on 2026-10-21. — [talk page](https://cfp.2026.matrix.org/matrix-conference-2026/talk/WWLM98/). We found no calendar code on the default branches of Tammy or trixnity-messenger, so treat it as an unmerged prototype.
- *MSC4496 "Calendar Events, Invites, and Availability"* (MTRNord; open, needs-implementation) is a **competing proposal that also claims `m.calendar`** but puts events in the timeline. — [PR](https://github.com/matrix-org/matrix-spec-proposals/pull/4496). The identifiers (`m.calendar`, unstable `org.matrix.msc4496.calendar`; `m.calendar.event` edited via `m.replace`; state `m.calendar.info`) were read in the implementing SDK. — [matrix-calendar-sdk README](https://github.com/bitbetterde/matrix-calender-sdk), [ids.rs](https://github.com/bitbetterde/matrix-calender-sdk/blob/main/src/ids.rs)

**Notes and documents**
- *PIAF notes*: one encrypted room per note, `m.room.create` type `cc.carnot.piaf.note`; timeline events `cc.carnot.piaf.note.update` and `.snapshot`; cursors as encrypted to-device messages. Stated rationale: "Not state events: those aren't encrypted, are capped at 64 KiB, and the last writer would silently win." The title is kept inside the encrypted document, not in the room name. — [notes/mod.rs](https://github.com/henri2h/minestrix/blob/rust/src/utils/notes/mod.rs)
- *matrix-crdt*: Yjs updates as `matrix-crdt.doc_update` timeline events, snapshots as `matrix-crdt.doc_snapshot`; the room is given by ID or alias. — [README](https://github.com/YousefED/Matrix-CRDT). Its helper creates a public, world-readable room with no `creation_content`, and the encryption block is commented out. — [matrixRoomManagement.ts](https://github.com/YousefED/Matrix-CRDT/blob/main/packages/matrix-crdt/src/matrixRoomManagement.ts). Latest npm version 0.2.1-alpha.1, 2023-03-30. — [npm registry](https://registry.npmjs.org/matrix-crdt)
- SyncedStore is a store library on top of Yjs; Matrix is only one possible sync provider through matrix-crdt, so it has no Matrix room model of its own. — [matrix-crdt README](https://github.com/YousefED/Matrix-CRDT)
- *matrix-apps* (revolunet): CRM (contacts, companies, trainings) and Notion-like docs with no application server. Details in section 5. — [README](https://github.com/revolunet/matrix-apps)
- *Matrix Notepad* (KB1RD): **abandoned**, last commit 2020-06-30; its author mentioned hitting rate limits. — [repo](https://github.com/KB1RD/matrix-notepad), [TWIM 2021-01-22](https://matrix.org/blog/2021/01/22/this-week-in-matrix-2021-01-22/)
- *Collabs* (CMU CRDT library): last commit 2025-03-25; a Matrix-powered encrypted markdown editor was demonstrated in 2021. — [repo](https://github.com/composablesys/collabs), [Holiday Special 2021](https://matrix.org/blog/2021/12/22/the-mega-matrix-holiday-special-2021/)

**Files**
- *MSC3089*: "We introduce a new room subtype, `m.data_tree`, to be applied to spaces". It "intentionally does not use state events to represent each leaf as encrypted state events are not possible currently". — [proposal text](https://github.com/matrix-org/matrix-spec-proposals/blob/travis/msc/trees/proposals/3089-file-tree-structures.md). Draft PR, last dated comment seen 2021-09. — [PR](https://github.com/matrix-org/matrix-spec-proposals/pull/3089)
- The js-sdk implementation (still in the develop branch) creates an encrypted room of type `m.space` plus a state event `org.matrix.msc3088.purpose` with state key `org.matrix.msc3089.data_tree`. So this is a **purpose/subtype, not a room type**. — [client.ts](https://github.com/matrix-org/matrix-js-sdk/blob/develop/src/client.ts), [event.ts](https://github.com/matrix-org/matrix-js-sdk/blob/develop/src/%40types/event.ts)
- The Files SDK writes an index entry per file as state event `org.matrix.msc3089.branch`; the demo shows versions, sharing and E2EE. — [matrix-files-sdk](https://github.com/matrix-org/matrix-files-sdk), [demo](https://github.com/vector-im/files-sdk-demo)
- The Files SDK filters invites by comparing the *room type* to the MSC3089 subtype, while the js-sdk sets that value as purpose; the two do not match. — [MatrixFiles.ts](https://github.com/matrix-org/matrix-files-sdk/blob/main/src/MatrixFiles.ts)
- *MatrixFS*: file system in state events `dev.ananace.matrixfs`, state key = path; larger or binary files are fragmented and base64-encoded because of the 64 kB limit. — [README](https://github.com/ananace/ruby-matrix-fs)

**Tasks, issues, kanban**
- *Acter*: tasks (`global.acter.dev.task`), task lists (`global.acter.dev.tasklist`), pins, news and calendar events are message-like (timeline) events, updates are separate `*.update` events; tasks are modelled on JMAP Task. — [tasks.rs](https://github.com/acterglobal/a3/blob/main/native/matrix/src/events/tasks.rs). App settings and categories are state, bookmarks are global account data. — [events directory](https://github.com/acterglobal/a3/tree/main/native/matrix/src/events)
- Acter recognises its spaces as `m.space` plus state event `org.matrix.msc3088.room.purpose` with state key `global.acter.team`. — [spaces.rs](https://github.com/acterglobal/a3/blob/main/native/matrix/src/spaces.rs), [statics.rs](https://github.com/acterglobal/a3/blob/main/native/matrix/src/statics.rs)
- Acter announced the shutdown of its service by 2026-02-01 for lack of funding. — [Acter announcement](https://acter.global/news/we-are-shutting-down-acter-app-and-service-by-february-2026/)
- *Matrix Issue Tracker Widget* (LaPingvino): kanban and list views; each issue is a state event `eu.kiefte.issue` with a unique state key; the field definitions are themselves a state event `eu.kiefte.issues.schema` (text, enum, user, date), so columns are configurable per room; deletion via `_deleted: true`. — [README](https://github.com/LaPingvino/matrix-issue-widget)
- *BugMine*: room type `gay.rory.bugmine.project`; issues are `gay.rory.bugmine.issue` timeline events related to the room's create event, so all issues can be listed through the relations API. — [BugMineProject.cs](https://cgit.rory.gay/matrix/tools/BugMine.git/), announced as "very early stage" in [TWIM 2024-04-19](https://matrix.org/blog/2024/04/19/this-week-in-matrix-2024-04-19/)
- *Vikunja bridge*: tasks stay in Vikunja; Matrix only holds the room-to-project mapping in state. Last commit 2026-03-11. — [repo](https://github.com/emadomedher/matrix-appservice-vikunja)
- *Expenses widget*: expenses are ordinary human-readable messages; the widget computes balances. Widgets do not get the full room history by default. — [TWIM 2026-02-13](https://matrix.org/blog/2026/02/13/this-week-in-matrix-2026-02-13/)

**Social, blogs, CMS**
- *Circles*: room types `org.futo.social.timeline`, `org.futo.social.group`, `org.futo.social.gallery`; profiles are `m.space`. — [Constants.swift](https://github.com/circles-project/circles-ios/blob/main/NSE/Constants.swift). README: development "wrapped up in late 2024"; it adds that "Getting good performance out of Matrix servers is something of a dark art". — [README](https://github.com/circles-project/circles-ios)
- *MSC4501 "Social Media on Matrix"* (open since July 2026, needs-implementation): room types `m.social.profile` and `m.social.group`, post event `m.social.post`. — [PR](https://github.com/matrix-org/matrix-spec-proposals/pull/4501). Two independent clients use the unstable names. — [Haven room-classifier.ts](https://github.com/Haven-Organization/Haven-Desktop/blob/develop/src/apps/social/utils/room-classifier.ts), [PIAF social/mod.rs](https://github.com/henri2h/minestrix/blob/rust/src/utils/social/mod.rs)
- Haven still recognises the older MSC3639 type strings read-only: evidence that renaming a room type creates permanent legacy handling, because `m.room.create` cannot be changed. — [room-classifier.ts](https://github.com/Haven-Organization/Haven-Desktop/blob/develop/src/apps/social/utils/room-classifier.ts)
- *medienhaus-cms*: "decentralized-first, room-based" CMS, used for the UdK Berlin Rundgang 2021 and 2022. — [README](https://github.com/medienhaus/medienhaus-cms). Structure uses `m.space` and state event `dev.medienhaus.meta` with `type` and `template`; medienhaus-spaces writes the literal type `m.room` for non-space rooms, which is not a specified type. — [MatrixAuthProvider.js](https://github.com/medienhaus/medienhaus-spaces/blob/develop/lib/auth/MatrixAuthProvider.js)
- *Blog on Matrix* (evolved.systems, 2021): blog = space, post = room. — [TWIM 2021-05-28](https://matrix.org/blog/2021/05/28/this-week-in-matrix-2021-05-28/)
- *matrix-site*: posts as custom timeline event `io.gitlab.ugrp.post` in a public room; last commit 2024-01-02. — [TWIM 2024-01-05](https://matrix.org/blog/2024/01/05/this-week-in-matrix-2024-01-05/)
- *Journal* (blog engine): **abandoned**, last commit 2019-12-22. — [repo](https://github.com/lukebarnard1/journal). *matrix-art*: **dormant**, 2023-06-06. — [repo](https://github.com/MTRNord/matrix-art)

**Annotation, IoT, location, workplace suites**
- *Populus-Viewer*: each PDF/media resource is an `m.space` whose create event carries an extra key `com.open-tower.msc3574.markup.resource` with URL, MIME type and size; annotations are attached through `m.space.child`. — [fileUpload.js](https://github.com/opentower/populus-viewer/blob/development/src/fileUpload.js), [constants.js](https://github.com/opentower/populus-viewer/blob/development/src/constants.js)
- *Grid* (location sharing): active (2026-12-14); no room type seen, rooms are named by pattern such as `Grid:Direct:<user>:<user>` and created with `m.federate: false`. — [Grid-Mobile](https://github.com/Rezivure/Grid-Mobile)
- IoT hits in TWIM are gateways, chat-ops and notifications (WebThings adapter, CoMatrix for constrained devices), not data stores with room types. — [TWIM 2020-07-10](https://matrix.org/blog/2020/07/10/this-week-in-matrix-2020-07-10/), [TWIM 2021-09-03](https://matrix.org/blog/2021/09/03/this-week-in-matrix-2021-09-03/)
- *openDesk* does **not** put business data in Matrix: chat is Element with Nordeck widgets, while files are in Nextcloud, knowledge in XWiki and projects in OpenProject. — [openDesk README](https://gitlab.opencode.de/bmi/opendesk/deployment/opendesk)
- *Tammy* itself is a messenger, not a data app. — [Tammy README](https://gitlab.com/connect2x/tammy)

### Inferences
- Four identification patterns exist: (a) room type, (b) `m.space` + purpose state event, (c) marker/meta state event, (d) naming convention or account-data index. Pattern (a) is what most of the *currently active* projects chose; (b) is confined to projects now discontinued or dormant.
- The reasons to prefer (a) are practical: the type is immutable, returned in room summaries and stripped state, and lets other clients hide the room. matrix-apps shows the cost of (d): it pairs rooms by name and documents this as fragile (see section 5).
- One type per *kind of container*, not per record type, is the norm (project, calendar, note).

### Gaps
- "Trix" and a "Ditto-like" data tool: no matching Matrix data application found (hits were CLI/API libraries with similar names). "Luhmann-type" knowledge tools: nothing found. Collabora-style editing inside Matrix rooms: nothing found with its own room type.
- maubot communitybot was seen only as a community-management bot in TWIM headings; its storage was not examined.
- MatrixRTC-related types, whiteboards (NeoBoard, TheBoard) and virtual worlds are left to the other researcher.
- Private or commercial apps are not visible to this method; GitHub code search needs authentication and was not available, so the list cannot be complete.

## 2. Does any inventory, asset, logistics or ERP project on Matrix exist?

### Takeaway
We found no inventory, warehouse, logistics or ERP system that stores its stock data in Matrix rooms, and therefore no existing room type for it. The nearest relatives are a CRM prototype (matrix-apps), a bot module that manages workshop assets in GitHub issues, and an association-management system that uses Matrix only alongside its own backend.

### Cited Findings
- *matrix-apps*: the only generic business-record app found; contacts, companies, trainings. Explicitly "a prototype, not a product". — [README](https://github.com/revolunet/matrix-apps)
- *Hemppa* bot, module `ghproj`: "GitHub based asset management" for hackerspaces (machines, spaces, todo). The data lives in GitHub issues and labels, not in Matrix. Repo last commit 2025-04-03. — [Hemppa README](https://github.com/vranki/hemppa), [TWIM 2021-02-05](https://matrix.org/blog/2021/02/05/this-week-in-matrix-2021-02-05/)
- *cannaUNITY* (cannabis social clubs, with "Track & Trace"): describes Matrix/Synapse and Element X integration for member communication. Nothing in the README says that stock data is stored in Matrix. Last commit 2026-01-09. — [README](https://github.com/cannatoshi/cannaUNITY-INT-EDITION)
- The TWIM/matrix.org blog corpus (all posts 2014 to 2026) contains no inventory, warehouse or ERP project; "inventory" occurs only for Ansible inventories. — [matrix.org repository](https://github.com/matrix-org/matrix.org)

**Searches made**
- Full-text grep over the complete matrix.org blog for: inventory; warehouse, logistic, ERP, asset management, supply chain, stock management/level; kanban; to-do/task list; calendar; wiki; notepad; CMS/blog engine; "Matrix as a database/backend"; IoT; sensor; spreadsheet.
- GitHub repository search (name, description, README) for: matrix-protocol + inventory; matrix-js-sdk + inventory / warehouse / kanban; matrix-nio + inventory / warehouse; matrix-bot-sdk + inventory; maubot + inventory; matrix-rust-sdk + inventory; homebox + matrix-org; "matrix protocol" + "inventory management" / "asset management" / "warehouse"; "matrix homeserver" + "shopping list"; "m.room.create" + "room type"; "custom room type" + matrix.
- Web search for: Matrix protocol inventory management; Matrix as database + ERP/logistics/asset tracking/warehouse; decentralized inventory/supply chain/asset management + "Matrix protocol".
- Keyword scan of the published 2025 and 2026 Matrix Conference schedules: no inventory or logistics talk.

### Inferences
- An inventory system with its own room type would be a first as far as public sources show; there is no convention to be compatible with, so a self-owned reverse-domain namespace is the right choice.

### Gaps
- Absence of evidence only: README and name search does not see private projects or code without documentation. FOSDEM programmes were not searched systematically.

## 3. What limits matter for data-heavy use?

### Takeaway
The hard limits are 64 KiB per event and 255 bytes per state key; the design-shaping ones are that state is unencrypted and silently overwritten, state is not removed by purging, writes are rate-limited, and there is no query API beyond type/key lookup, relations and text search.

### Cited Findings
- **Event size**: the complete event must not exceed 65536 bytes including signatures; `state_key` and `type` max 255 bytes each. — [CS API, size limits](https://spec.matrix.org/latest/client-server-api/#size-limits)
- With encryption the usable payload is much smaller: PIAF uses 30,000 raw bytes per chunk because base64 is applied twice. — [notes/doc.rs](https://github.com/henri2h/minestrix/blob/rust/src/utils/notes/doc.rs)
- **Last writer wins**: matrix-apps warns that two people editing the same contact "can silently overwrite each other's changes". — [README](https://github.com/revolunet/matrix-apps). PIAF gives the same reason for avoiding state. — [notes/mod.rs](https://github.com/henri2h/minestrix/blob/rust/src/utils/notes/mod.rs)
- **State is unencrypted**: "Currently, all state events are unencrypted." — [MSC4362 text](https://github.com/matrix-org/matrix-spec-proposals/blob/kaylendog/msc/simplified-encrypted-state/proposals/4362-simplified-encrypted-state.md). Spec v1.20 itself says encrypted state events "are not currently defined by the Matrix specification". — [CS API v1.20](https://spec.matrix.org/latest/client-server-api/)
- **MSC4362** (simplified encrypted state): open draft, not in FCP, labelled needs-implementation; experimental support was merged in Element Web (linked 2025-12-11) and exists in the js and rust SDKs; an open Element X Android issue (linked 2026-05-29) concerns a second device that cannot decrypt state. — [PR](https://github.com/matrix-org/matrix-spec-proposals/pull/4362)
- Under MSC4362 the event type and state key stay visible (`{type}:{state_key}`), and `m.room.create` and hence the room type is never encrypted. — [MSC4362 text](https://github.com/matrix-org/matrix-spec-proposals/blob/kaylendog/msc/simplified-encrypted-state/proposals/4362-simplified-encrypted-state.md)
- **MSC3414** is the older, broader approach; MSC4362 calls its mechanism potentially problematic because it may require full state resolution on the client. — [MSC4362 text](https://github.com/matrix-org/matrix-spec-proposals/blob/kaylendog/msc/simplified-encrypted-state/proposals/4362-simplified-encrypted-state.md)
- **Per-record write protection**: power levels apply per event type, so anyone allowed to create an `m.jscalendar.event` can edit others' (raised in review). — [MSC4569 PR](https://github.com/matrix-org/matrix-spec-proposals/pull/4569). MSC3757 (restrict who may overwrite a state event) (and the related MSC3779 "owned" state events) was in final comment period with disposition *close* in October 2025, i.e. heading for rejection. — [TWIM 2025-10-24](https://matrix.org/blog/2025/10/24/this-week-in-matrix-2025-10-24/)
- **Rate limits**: Synapse default for client messages is 0.2 per second with a burst of 10. — [Synapse config, rc_message](https://github.com/element-hq/synapse/blob/develop/docs/usage/configuration/config_documentation.md). matrix-apps reports that matrix.org throttles room creation and sending so that creating several entities quickly fails, and calls a self-hosted server necessary for realistic use. — [README](https://github.com/revolunet/matrix-apps)
- **Retention and purge (Synapse)**: retention policies "don't apply to state events". — [message_retention_policies.md](https://github.com/element-hq/synapse/blob/develop/docs/message_retention_policies.md). The purge API always preserves room state and by default does not delete events sent by local users. — [purge_history_api.md](https://github.com/element-hq/synapse/blob/develop/docs/admin_api/purge_history_api.md)
- **Querying**: the spec offers state by type/key, relations of an event, and a server-side full-text search. — [CS API](https://spec.matrix.org/latest/client-server-api/#server-side-search). MatrixCrudRepository implements lookup by property by loading all items and filtering in the client. — [MatrixCrudRepository.ts](https://github.com/heusalagroup/fi.hg.matrix/blob/main/MatrixCrudRepository.ts)
- **Partial timelines**: matrix-apps syncs only 20 events per room at start, so the newest record version may be missed after other traffic. — [limitations.md, LIMIT-08](https://github.com/revolunet/matrix-apps/blob/main/docs/limitations.md)
- **Evolution**: room version 12 changes the state resolution algorithm. — [Room v12](https://spec.matrix.org/latest/rooms/v12/)

### Inferences
- Default Synapse limits mean a bulk import of 1,000 items as single events by one user would take about 80 minutes ((1000-10)/0.2 s); batching, a rate-limit exemption or an application service is needed.
- Stock quantities must not be a mutable number in state: two concurrent "-1" writes would lose one. Send movements (+/-) as immutable timeline events and derive the balance.
- Do not enable history purging or retention on a room whose timeline is the source of truth, unless a snapshot is written first and kept.
- Room type, item IDs used as state keys and event types will be visible to the server in every scenario; keep them non-sensitive.

### Gaps
- No measured benchmark was found for rooms with thousands of custom state events; no authoritative recommended maximum.
- `rc_room_creation` defaults were not verified.

## 4. How do these projects deal with snapshots versus change logs?

### Takeaway
Three schools exist: CRDT log with periodic snapshots (documents), full-record overwrite (records), and base record plus small patches (calendars, tasks). Only the first one bounds load time, and none of them reduces stored history.

### Cited Findings
- **Log + snapshot, matrix-crdt**: snapshot after 30 events by default, carrying `last_event_id`; a client reads backwards until it meets a snapshot. — [README](https://github.com/YousefED/Matrix-CRDT). To avoid several simultaneous snapshots, the sender of the N-th event is elected; the source calls this "probably not fool-proof". — [MatrixReader.ts](https://github.com/YousefED/Matrix-CRDT/blob/main/packages/matrix-crdt/src/reader/MatrixReader.ts)
- **Log + snapshot, PIAF**: edits batched for 700 ms, snapshot every 50 updates, chunked with id/seq/count; on load, local edits missing from the room are re-sent. — [notes/engine.rs](https://github.com/henri2h/minestrix/blob/rust/src/utils/notes/engine.rs). Version history with authors is rebuilt from the same events. — [notes/history.rs](https://github.com/henri2h/minestrix/blob/rust/src/utils/notes/history.rs)
- **Full snapshot per edit, matrix-apps CRM**: every edit sends the complete record as an encrypted timeline event; "the room timeline grows forever, with no compaction". Its docs part uses Yjs updates with squashed snapshots. — [README](https://github.com/revolunet/matrix-apps)
- **State overwrite**: issue widget, NeoDateFix and MatrixCrudRepository replace the whole record in state; the last one also stores a `version` counter with the data. — [issue widget](https://github.com/LaPingvino/matrix-issue-widget), [data-model.md](https://github.com/nordeck/matrix-meetings/blob/main/docs/data-model.md), [MatrixCrudRepository.ts](https://github.com/heusalagroup/fi.hg.matrix/blob/main/MatrixCrudRepository.ts)
- **Base + patches**: MSC4569 keeps the record in state with a `sequence` number; patches name the sequence they apply to, are ordered by `origin_server_ts` and then `event_id`, and may only touch the sender's own entry. — [proposal text](https://github.com/benkuly/matrix-spec-proposals/blob/calendar/proposals/4569-calendar.md)
- **Base + update events**: Acter creates an object once and sends typed `*.update` events. — [tasks.rs](https://github.com/acterglobal/a3/blob/main/native/matrix/src/events/tasks.rs)
- **Encrypted value + state pointer**: opsdroid sends values as encrypted timeline events and stores only the reference in state `dev.opsdroid.database`. It recommends one state key per entry over a single JSON object, and warns that keys are not encrypted and that losing decryption keys loses the data. — [opsdroid docs](https://docs.opsdroid.dev/en/latest/databases/matrix.html)

### Inferences
- The opsdroid pointer pattern plus the PIAF chunk format gives fast loading *and* encryption: a small state event says "newest snapshot is event X"; clients load X and replay what follows.
- Stock movements are additive (commutative), so they need no CRDT library; master data edits do need conflict handling (expected version, or per-field patches).

### Gaps
- No project was found that deletes or archives old log events after a snapshot in production.

## 5. Which existing models are the best templates for an inventory management system?

### Takeaway
Combine: room type and layered model from MSC4569, configurable schema from the Issue Tracker Widget, encrypted log plus chunked snapshots from PIAF, and the entity registry (and its documented mistakes) from matrix-apps. None of these can be adopted as is.

### Cited Findings
- **MSC4569** separates shared master data (state, one key per record), participant changes (timeline patches) and private data (room account data), behind an optional room type. — [proposal text](https://github.com/benkuly/matrix-spec-proposals/blob/calendar/proposals/4569-calendar.md)
- **Issue Tracker Widget** stores the field schema in the room, so any client can render unknown fields. — [README](https://github.com/LaPingvino/matrix-issue-widget)
- **PIAF** is the most complete current example of an encrypted data room with its own type. — [notes/mod.rs](https://github.com/henri2h/minestrix/blob/rust/src/utils/notes/mod.rs)
- **matrix-apps**: a new record type needs only a schema and a config. — [README](https://github.com/revolunet/matrix-apps). Known weaknesses: two rooms per record, index in the creator's account data, no search or filter on lists, no deletion UI, pairing by room name that "fails silently" if a name is malformed, no compaction. — [limitations.md](https://github.com/revolunet/matrix-apps/blob/main/docs/limitations.md)
- **MatrixCrudRepository** (one non-federated room per record, access for members of given rooms through restricted joins) shows per-record access control. — [MatrixCrudRepository.ts](https://github.com/heusalagroup/fi.hg.matrix/blob/main/MatrixCrudRepository.ts)
- **BugMine** lists all records via relations to the create event. — [repo](https://cgit.rory.gay/matrix/tools/BugMine.git/)
- **NeoDateFix** shows a trusted bot that validates commands and writes the state. — [data-model.md](https://github.com/nordeck/matrix-meetings/blob/main/docs/data-model.md)

### Inferences (our design recommendation, not sourced facts)

| Inventory element | Suggested storage | Template |
|---|---|---|
| Warehouse / site | one room with own type, e.g. `<own.domain>.inventory` | BugMine, PIAF, MSC4569 |
| Company with several sites | `m.space` as parent | MSC4569, blog-on-Matrix |
| Field definitions, units, categories | state event "schema" | Issue Tracker Widget |
| Item master data | state, one key per item, if the server may read it; otherwise encrypted timeline + pointer | MSC4569 / opsdroid |
| Stock movements (in, out, transfer, count) | immutable timeline events with item ID, signed quantity, reason | Acter, BugMine |
| Current stock | computed; periodic snapshot event, chunked, with last included event ID | PIAF, matrix-crdt |
| Photos, manuals | encrypted media, reference in event | matrix-apps, Files SDK |
| Personal favourites, filters | (room) account data | MSC4569 |
| Search, reports, low-stock alerts | local index in the client, or a bot with its own database fed from the room | NeoDateFix (bot role) |

- Do not use one room per item: room creation is throttled and every user must join every room. Use it only where individual items need separate access rights.
- Decide on encryption first. It determines whether master data may sit in state. MSC4362 is not mature enough to depend on.
- If strictly correct stock levels are required (no overselling), Matrix alone does not provide transactions; one designated writer (bot) must confirm movements.
- Choose the type string carefully and once: it cannot be changed after room creation (see Haven's legacy handling).

### Gaps
- No existing project proves this combined model at scale; a load test with realistic item counts on a self-hosted server is needed before committing.
