# Registries of custom Matrix event types, and the naming rules (state: 30 December 2026)

## Does an official registry exist, and what are the official naming rules?

### Takeaway
No official registry of custom event types was found. The Foundation's spec blog said in July 2026 that no MSC for an event registry existed yet. The spec does the opposite of registering: anyone may invent a type, provided it is namespaced by reverse domain name (`com.example.thing`); `m.` is reserved for the spec.

### Cited Findings
**No registry**
- The spec update by Andrew Morgan in This Week in Matrix (TWIM), 31 July 2026: "There's no such MSC for an event registry yet, and I'm cautious about starting one until MSC4518 has some more time in the oven. But it's only a matter of time!" — [TWIM 2026-07-31](https://www.matrix.org/blog/2026/07/31/this-week-in-matrix-2026-07-31/)
- The proposals page of the spec mentions a "wider standardised Matrix event registry" only as a hypothetical home for things such as MRI visualisation events that would never enter the core spec. — [Spec Change Proposals](https://spec.matrix.org/proposals/), [source](https://raw.githubusercontent.com/matrix-org/matrix-spec/main/content/proposals.md)
- Contrast: Matrix does keep a small registry for something else. "Matrix maintains a registry of identifiers" for SSO login brands (Apple, Facebook, ...); additions need only a PR, not an MSC. This shows a lightweight official registry is possible, but it does not cover events. — [Client-Server API](https://spec.matrix.org/latest/client-server-api/), [idp-brands.md](https://github.com/matrix-org/matrix-spec/blob/main/informal/idp-brands.md)

**Naming rules** (current published spec version seen: v1.20, [spec.matrix.org/latest](https://spec.matrix.org/latest/))
- Spec overview: "`type` values MUST be uniquely globally namespaced following Java's package naming conventions, e.g. `com.example.myapp.event`. The special top-level namespace `m.` is reserved for events defined in the Matrix specification". — [Matrix Specification, Events](https://spec.matrix.org/latest/#events)
- The Client-Server API is softer: the type key "SHOULD follow the Java package naming convention". It adds that "New or custom event types can be created on a whim", assuming the client "has access to the `com.example` namespace". The two passages differ (MUST versus SHOULD); treat MUST as the safe reading. — [Client-Server API, Types of room events](https://spec.matrix.org/latest/client-server-api/#types-of-room-events)
- General rule: "Custom or non-specified namespaces used in the wild MUST use the Java package naming convention to prevent conflicts." — [Matrix Specification, Namespacing](https://spec.matrix.org/latest/#namespacing)
- Common Namespaced Identifier Grammar (added in v1.2): 1 to 255 characters; starts with `[a-z]`; only `[a-z]`, `[0-9]`, `-`, `_`, `.`; `m.` reserved; everything else should use reverse DNS. It applies to "some identifiers", namely where the spec refers to it. — [Appendices](https://spec.matrix.org/latest/appendices/#common-namespaced-identifier-grammar)
- An event `type` must not exceed 255 bytes; the complete event must not exceed 65,536 bytes. — [Client-Server API, Size limits](https://spec.matrix.org/latest/client-server-api/#size-limits)
- Unstable prefixes: before an MSC is accepted, implementations use a prefix such as `org.matrix.msc1234` in place of the stable `m.` name (e.g. `org.matrix.msc1234.space` for `m.space`); own prefixes such as `com.example.space` are also fine. — [matrix-spec-proposals README](https://github.com/matrix-org/matrix-spec-proposals#unstable-prefixes)
- The newer proposals page is stricter: the `org.matrix` namespace should be used by authors with a Foundation mandate and "is otherwise restricted. Authors who don't own a domain MAY use the `io.github` namespace instead." This is in tension with the README wording above. — [Spec Change Proposals](https://spec.matrix.org/proposals/#unstable-endpoints-features-and-vendor-prefixes)

### Inferences
- Domain ownership replaces central registration: it prevents name clashes, but provides no discovery. That is why nobody can produce a full list from official sources.
- Lower-case, reverse-DNS names within the common grammar are the safest choice. Real-world names do deviate: the community directory contains `com.github.TheBoard`, with capitals.

### Gaps
- No spec text was found that explicitly applies the Common Namespaced Identifier Grammar to event types today. MSC4518 (a proposal) assumes it for a future event registry.

## Were registries ever proposed, and what happened?

### Takeaway
Yes. The idea has been raised for years, and got its first formal vehicle in July 2026 with MSC4518 "Registries". That MSC only defines how registries would work. Its final comment period was cancelled on 26 August 2026, and it remained open on the last evidence found.

### Cited Findings
- **MSC3935 "Cute Events" (2022 to 2024):** Travis Ralston (turt2live), 27 November 2023: "I generally agree that this should wait until we have a formal 'event registry' or similar." Matthew Hodgson (ara4n), 30 January 2024: "I don't think we should block this on an 'event registry' though." — [PR 3935](https://github.com/matrix-org/matrix-spec-proposals/pull/3935)
- **MSC4518 "Registries":** opened 23 July 2026 by turt2live. It describes "a structured place" for optional, implementation-specific details and names event types as the first example. — [PR 4518](https://github.com/matrix-org/matrix-spec-proposals/pull/4518), [proposal text](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/refs/pull/4518/head/proposals/4518-registries.md)
  - Its non-normative event registry example would hold the event `type`, a description, a schema for `content`, and a second table for Extensible Event content blocks. Curation would be through MSCs or could move to a working group.
  - It cites the community site matrix.directory as "some prior art in the community".
  - It says an event types registry would have to declare that unregistered custom types remain allowed. Registration would therefore not become compulsory.
- **Review:** HarHarLinks asked on 3 August whether off-spec registries could be indexed, naming Nordeck widget, gematik medical and FITKO administration event types. turt2live answered that registries are meant "for specified features, not for off-spec things", but "the event types registry, when/if it exists, would likely support all of your examples." — [PR 4518](https://github.com/matrix-org/matrix-spec-proposals/pull/4518)
- **Setback:** a merge was proposed on 3 August and cancelled on 26 August 2026: "Per SCT internal discussion, we do not believe this is required for Matrix 2.0. It also likely needs more thought". (SCT = Spec Core Team.) State seen: open, `proposal-in-review`. — [PR 4518](https://github.com/matrix-org/matrix-spec-proposals/pull/4518)
- **MSC4519 "MatrixRTC Transports Registry":** meant as the first user of the concept. Its final comment period was cancelled on 1 September 2026, with turt2live saying it "can be left to bitrot". — [PR 4519](https://github.com/matrix-org/matrix-spec-proposals/pull/4519)
- The spec's proposal tracker still lists MSC4518 with last update 2026-08-26. — [Spec proposals tracker](https://spec.matrix.org/proposals/)
- TWIM called an event registry "a noble and long-requested effort". — [TWIM 2026-07-31](https://www.matrix.org/blog/2026/07/31/this-week-in-matrix-2026-07-31/)

### Inferences
- An official event registry in the near term looks unlikely: the framework MSC is stalled, its first use case was dropped, and a separate event-registry MSC would still be needed.

### Gaps
- A text scan of the TWIM issues from 7 August to 18 December 2026 found no mention of MSC4518 or of an event registry. Discussion in Matrix rooms (e.g. the SCT office) was not searched.
- The PR pages were read through a page-summarising tool. The key cancellation quote came back identically in two reads, but some comments were collapsed ("31 hidden items") and not seen.

## Which partial directories exist?

### Takeaway
The only live site found that is meant as a directory of custom events is **matrix.directory**, a volunteer project with 10 entries (6 of them custom), unchanged since July 2023. The most useful working lists are in practice the type definitions in SDKs, which cover only what each SDK supports.

### Cited Findings
**Dedicated directories**

| Directory | Scope and format | Maintainer | Last update | Completeness |
|---|---|---|---|---|
| [matrix.directory](https://matrix.directory/) / [Matrix-Events-Directory](https://github.com/BramvdnHeuvel/Matrix-Events-Directory) | Website plus one JSON file per type (description, sources, fields, examples); licence EUPL-1.2 | Bram van den Heuvel and volunteers | Last commit 2 July 2023; last event added January 2023 | [10 types](https://raw.githubusercontent.com/BramvdnHeuvel/Matrix-Events-Directory/HEAD/events/_dir.json), 4 of which are spec events shown as a demonstration |
| [unofficial-matrix-spec](https://github.com/LorenDB/unofficial-matrix-spec) | Markdown | LorenDB | Archived 18 January 2023 | Event types: ["None documented yet"](https://raw.githubusercontent.com/LorenDB/unofficial-matrix-spec/master/event-types.md); one message type, `nic.custom.confetti` |

- The six custom types in matrix.directory are `com.github.TheBoard`, `.commit`, `.object`, `.page`, `io.element.functional_members` and `uk.half-shot.bridge`. — [_dir.json](https://raw.githubusercontent.com/BramvdnHeuvel/Matrix-Events-Directory/HEAD/events/_dir.json)
- The site was online when checked on 30 December 2026 and served its data; its HTTP last-modified date was 2 July 2023. — [matrix.directory](https://matrix.directory/)
- It was announced in TWIM as a place to "look up and register custom event types". — [TWIM 2022-12-16](https://www.matrix.org/blog/2022/12/16/this-week-in-matrix-2022-12-16/)
- Its README disclaims completeness: a comprehensive list of every custom type "is practically unfeasible". It asks that a type be used by at least one Matrix project. — [README](https://github.com/BramvdnHeuvel/Matrix-Events-Directory)
- 13 issues are open, mostly suggestions never processed: Hookshot, MinesTRIX, Populus Viewer, matrix-barcamp, matrix-poll, widget state events, and Nordeck's whiteboard (June 2024, the newest). — [Issues](https://github.com/BramvdnHeuvel/Matrix-Events-Directory/issues)

**Official lists (spec events and proposals only)**
- The spec's event schemas: 83 schema files, about 71 distinct `m.*` types after merging variants (own count, main branch, 30 December 2026). They contain no third-party events. — [event-schemas](https://github.com/matrix-org/matrix-spec/tree/main/data/event-schemas/schema)
- The MSC repository: 280 proposal files on the main branch, 92 of which contain an MSC-style unstable prefix (own count). Open MSCs sit in pull requests and are not included. — [proposals folder](https://github.com/matrix-org/matrix-spec-proposals/tree/main/proposals)

**SDK type definitions** (own counts from the development branches on 30 December 2026; string matching, so approximate, and not only event types in every case)

| Source | Distinct identifiers | Not starting with `m.` | Examples |
|---|---|---|---|
| [mautrix-go `event/type.go`](https://github.com/mautrix/go/blob/main/event/type.go) | 98 | 28 | `com.beeper.*`, `im.ponies.*`, `org.matrix.mjolnir.*`, `fi.mau.*` |
| [ruma `ruma-events/src/enums.rs`](https://github.com/ruma/ruma/blob/main/crates/ruma-events/src/enums.rs) (used by matrix-rust-sdk) | 97 | 34 | `org.continuwuity.*`, `dm.filament.do_not_disturb`, many `org.matrix.msc*` |
| [matrix-js-sdk `src/@types/event.ts`](https://github.com/matrix-org/matrix-js-sdk/blob/develop/src/@types/event.ts) | 89 | 33 | mainly `org.matrix.msc*` and `io.element.*` |

- Of these, mautrix-go is the richest in true vendor events; ruma and matrix-js-sdk mostly list MSC prefixes. — same source files
- SDKs let applications add their own types instead of listing them centrally: [ruma-events documents extending it with custom events](https://docs.rs/ruma-events), and [Trixnity lets you register custom events](https://gitlab.com/connect2x/trixnity/trixnity).
- matrix-events-sdk describes itself as "a work in progress" for extensible events, not as a catalogue. — [README](https://github.com/matrix-org/matrix-events-sdk)

**Vendor-specific documentation** (examples)
- Nordeck documents the data model of its meetings application. — [data-model.md](https://github.com/nordeck/matrix-meetings/blob/main/docs/data-model.md)
- Beeper has a Go package of "Event types shared across bridge/bot/modules", e.g. `com.beeper.llm`. — [pkg.go.dev](https://pkg.go.dev/github.com/beeper/agentremote/pkg/matrixevents)

### Inferences
- No source found covers more than a small part of the custom events in use. Combining the three SDK files with the MSC prefixes and vendor docs would already surpass matrix.directory many times over.
- An own project could submit its types to matrix.directory by pull request, but with no commit since mid-2023 acceptance is uncertain.

### Gaps
- No academic dataset or public statistic listing event types by frequency was found.
- The [jryans awesome-matrix list](https://github.com/jryans/awesome-matrix) README contains no match for "event type", "custom event" or "directory". Other awesome lists were not found at the addresses tried.
- matrix-widget-api, Kotlin and Dart SDKs, and FITKO or gematik event documentation were not examined in detail.

## How could such a directory be built, and what are the limits?

### Takeaway
A useful, but never complete, directory can be built by combining source-code search, MSC mining and vendor docs. Crawling public rooms adds real usage data. Private rooms and encrypted messages stay invisible in principle.

### Cited Findings
- **MSC mining works:** the proposals repository can be downloaded whole and searched for prefixes (92 of 280 files matched, own test). Open MSCs must be read from their pull requests. — [matrix-spec-proposals](https://github.com/matrix-org/matrix-spec-proposals)
- **GitHub code search has limits:** at most 100 results per search, login required, default branch only, files over 350 KiB excluded, and not all code indexed. — [GitHub Docs](https://docs.github.com/en/search-github/github-code-search/about-github-code-search)
- **Crawling has precedent:** a 2018 research crawler joined 798 public rooms and saw 131,463 users on 2,003 servers. Private, invite-only rooms were missing by design. — [Jacob et al., arXiv 1910.06295](https://arxiv.org/abs/1910.06295)
- **Encryption hides message types:** in an encrypted room the outside `type` is always `m.room.encrypted`; the real type is inside the encrypted payload. — [Client-Server API, Megolm](https://spec.matrix.org/latest/client-server-api/#mmegolmv1aes-sha2)
- **State events are visible to participating servers:** MSC4362 states "Currently, all state events are unencrypted" and proposes changing this, which would hide more. — [MSC4362](https://github.com/matrix-org/matrix-spec-proposals/pull/4362)
- **Data model to reuse:** matrix.directory's JSON format (name, description, sources, event kind, state key meaning, fields, examples) is documented. MSC4518's example needs only type, description and schema. — [events/README.md](https://github.com/BramvdnHeuvel/Matrix-Events-Directory/blob/main/events/README.md), [MSC4518](https://github.com/matrix-org/matrix-spec-proposals/pull/4518)

### Inferences
- A sensible order: (1) SDK definition files, (2) accepted and open MSCs, (3) code search for `com.`, `io.`, `org.`, `net.` strings near event-sending calls, including GitLab and Codeberg, (4) vendor docs, (5) optional public-room state sampling to confirm real use.
- Steps 1 to 4 show that a type exists in code, not that it is used. Step 5 shows use, but only for public rooms, and mainly for state events.
- Crawling raises consent and data-protection questions. Recording only type names and counts, not content or users, would reduce them.
- Account data and to-device events are not visible in a room crawl; they can only be found through code and documentation.

### Gaps
- No tool or project that regularly crawls Matrix for event types was found.
- How many custom types exist overall is unknown; no reliable estimate was found.

### Searches made for a registry
Reported so that "none found" can be judged. All were made on 30 December 2026.
- Web searches: registry or list of custom event types; "event type registry" and variants with matrix.org; matrix-spec issues on a registry; catalogue or schema repository with TWIM; "Matrix Events Directory"; MSC4518; awesome-matrix with Nordeck, FITKO and gematik; client documentation of custom events; academic measurements and datasets (two searches).
- GitHub issue search: "registry" in matrix-spec issues (5 hits, none about event types); "registry" in matrix-spec-proposals titles (only MSC4518 and MSC4519); "event registry" in PRs (MSC3935, MSC4143, MSC4518); "custom event types" and "custom event".
- GitHub repository search for "matrix event types": the two dedicated directories above, plus an SDK type library and one single-project schema repository, [vauxl-protocol](https://github.com/VauxlNet/vauxl-protocol).
- Text scans: spec sources (overview, appendices, Client-Server API, proposals), all proposal files on main, and TWIM issues of 24 and 31 July and 7 August to 18 December 2026.
