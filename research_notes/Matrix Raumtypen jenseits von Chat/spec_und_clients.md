# Matrix-Raumtypen in Spezifikation, MSCs und verbreiteten Clients (Stand 30.12.2026)

Methode: Quellcode aller genannten Repositories wurde am 30.12.2026 als aktueller Stand des Standard-Branches geklont und durchsucht; zusätzlich wurden alle 2573 PR-Branches von `matrix-spec-proposals` (auch nicht gemergte) nach "room type", `creation_content` und `m.room.create`+`type` durchsucht. Zeilenlinks sind auf den geprüften Commit fixiert. "Repo-Durchsicht" = Negativbefund aus dieser Suche.

## Was sagt die aktuelle Spezifikation über Raumtypen, und welche MSCs haben sie eingeführt?

### Takeaway
Die aktuelle Spezifikation v1.20 kennt genau zwei Raumtypen: `m.space` und, neu in v1.20, `m.policy`. Eigene Typen sind mit Namespace ausdrücklich erlaubt; wie Clients unbekannte Typen behandeln sollen, ist bewusst nicht vorgeschrieben.

### Cited Findings
- Raumtypen gibt es seit v1.2. Der Typ steht im Feld `type` des `m.room.create`-Events und wird über `creation_content` bei `/createRoom` gesetzt. Definiert sind `m.space` und `m.policy` ("Added in v1.20"). — [CS-API, Types](https://spec.matrix.org/latest/client-server-api/#types); [Spec-Quelltext Z. 3913-3916](https://github.com/matrix-org/matrix-spec/blob/a54c00c/content/client-server-api/_index.md#L3913)
- Ein Raum ohne Typ "does not necessarily mean it has a specific default function", ist aber meist ein Gesprächsraum. Typen eignen sich, wenn ein Client z. B. "conversation-holding and data-holding" unterscheiden muss. — [CS-API, Types](https://spec.matrix.org/latest/client-server-api/#types)
- Namensregel: nicht spezifizierte Typen sind "permitted through the use of Namespaced Identifiers". — [CS-API, Types](https://spec.matrix.org/latest/client-server-api/#types); Grammatik: [Appendices](https://spec.matrix.org/latest/appendices/#common-namespaced-identifier-grammar)
- MSC1772 (Spaces, gemergt) führte `type` in `m.room.create` und `m.space` ein. Zu unbekannten Typen: "no client behaviour is recommended for handling unknown room types"; Clients dürfen selbst entscheiden, ob sie sie verbergen, sollten aber bedenken, dass künftige gesprächsartige Typen älteren Clients unbekannt wären. — [MSC1772](https://github.com/matrix-org/matrix-spec-proposals/blob/main/proposals/1772-groups-as-rooms.md)
- `m.policy` stammt aus MSC3784 (gemergt, in v1.20). Räume, die nur Moderationslisten enthalten, SOLLEN den Typ nutzen; Policy-Events dürfen weiterhin in jedem Raum stehen. Genannter Zweck: Chat-Clients können solche Räume verbergen. Unstabiler Name: `support.feline.policy.lists.msc.v1`. — [MSC3784](https://github.com/matrix-org/matrix-spec-proposals/blob/main/proposals/3784-using-room-type-of-m.policy-for-policy-rooms.md); [Moderation policy lists](https://spec.matrix.org/latest/client-server-api/#moderation-policy-lists); [Changelog v1.20](https://spec.matrix.org/latest/changelog/v1.20/)
- Raumtypen sind unveränderlich (Folge des Create-Events); MSC3784 weist darauf hin, dass Räume mit altem Typnamen deshalb "unsupported" werden können. — [MSC3784](https://github.com/matrix-org/matrix-spec-proposals/blob/main/proposals/3784-using-room-type-of-m.policy-for-policy-rooms.md)
- Gemergte Folge-MSCs: MSC3818 (Raumupgrade MUSS den Typ kopieren), MSC3827 (Filter `room_types` im öffentlichen Verzeichnis; `null` = Räume ohne Typ), MSC3288 (`room_type` in 3PID-Einladungen). — [MSC3818](https://github.com/matrix-org/matrix-spec-proposals/blob/main/proposals/3818-copy-room-type-on-upgrade.md); [MSC3827](https://github.com/matrix-org/matrix-spec-proposals/blob/main/proposals/3827-space-explore.md); [MSC3288](https://github.com/matrix-org/matrix-spec-proposals/blob/main/proposals/3288-pass_room_type_in_3pid_invite.md); Status: [MSC-Übersicht](https://spec.matrix.org/proposals/)
- MSC1840 "Typed rooms" (2019) ist NICHT der Ursprung des heutigen Felds, sondern ein offener Alternativvorschlag: eigenes, änderbares State-Event `m.room.type` mit Werten wie `m.messaging`. — [MSC1840](https://github.com/matrix-org/matrix-spec-proposals/pull/1840); Status "Proposal In Review": [MSC-Übersicht](https://spec.matrix.org/proposals/)

### Inferences
- Ein eigener Typ wie `com.example.xyz` ist spezifikationskonform und braucht kein MSC. Er ist aber endgültig und muss vor der Raumerstellung feststehen.

### Gaps
- Veröffentlichungsdatum von v1.20 wurde nicht erhoben.

## Welche MSCs definieren weitere Raumtypen?

### Takeaway
Neben `m.space` und `m.policy` ist kein weiterer MSC-Raumtyp gemergt. Praktische Bedeutung hat nur der offene Anruf-/Sprachraum MSC3417; 2026 kamen neue Vorschläge für Kalender, Social Media, Emoji-Pakete und Lesezeichen hinzu.

### Cited Findings
Status laut [MSC-Übersicht](https://spec.matrix.org/proposals/) am 30.12.2026, soweit nicht anders angegeben. "Dev" = unstabiler Name laut MSC.

| Stabiler Name | Dev-Name | Zweck | Status | Quelle |
|---|---|---|---|---|
| `m.space` | `org.matrix.msc1772.space` (veraltet) | Ordner für Räume | Stabil | [MSC1772](https://github.com/matrix-org/matrix-spec-proposals/blob/main/proposals/1772-groups-as-rooms.md) |
| `m.policy` | `support.feline.policy.lists.msc.v1` | Sperr-/Moderationslisten | Stabil seit v1.20 | [MSC3784](https://github.com/matrix-org/matrix-spec-proposals/blob/main/proposals/3784-using-room-type-of-m.policy-for-policy-rooms.md) |
| `m.call` | `org.matrix.msc3417.call` | Dauerhafte Sprach-/Videoräume, Chat ist Nebensache | Offen, in Review; Dev-Name breit implementiert | [MSC3417](https://github.com/matrix-org/matrix-spec-proposals/pull/3417) |
| `m.calendar` | `org.matrix.msc4496.calendar` | Kalender (CalDAV-orientiert) | Offen, in Review (Juni 2026) | [MSC4496](https://github.com/matrix-org/matrix-spec-proposals/pull/4496) |
| `m.calendar` | `de.connect2x.msc4569.calendar` | Kalender (JSCalendar); konkurriert mit MSC4496 um denselben Namen | Offen, in Review (Okt. 2026) | [MSC4569](https://github.com/matrix-org/matrix-spec-proposals/pull/4569) |
| `m.social.profile`, `m.social.group` | `org.matrix.msc4501.social.profile`, `org.matrix.msc4501.social.group` | Social-Media-Profilseite bzw. -Gruppe | Offen, in Review (Juli 2026) | [MSC4501](https://github.com/matrix-org/matrix-spec-proposals/pull/4501) |
| `m.social.profile`, `m.social.group` | `org.matrix.msc3639.social.profile`, `org.matrix.msc3639.social.group` | Vorläufer von MSC4501 | Work in Progress, letzte Aktivität Jan. 2023 | [MSC3639](https://github.com/matrix-org/matrix-spec-proposals/pull/3639) |
| `m.image_pack` | `com.beeper.image_pack` | Emoji-/Sticker-Pakete, sollen nicht in der Chatliste stehen | Offen, Label needs-implementation (Mai 2026) | [MSC4476](https://github.com/matrix-org/matrix-spec-proposals/pull/4476) |
| `m.bookmarks` | noch keiner festgelegt | Persönliche Nachrichten-Lesezeichen | Work in Progress (Mai 2026) | [MSC4482](https://github.com/matrix-org/matrix-spec-proposals/pull/4482) |
| `m.server_notice` | `org.matrix.msc4279.server_notice` | Server-Hinweisräume | Offen, in Review, seit April 2025 ruhig | [MSC4279](https://github.com/matrix-org/matrix-spec-proposals/pull/4279) |
| `m.report` | keiner im Vorschlag gefunden | Meldungen an Moderation als Raum | Offen, seit Nov. 2024 ruhig | [MSC4226](https://github.com/matrix-org/matrix-spec-proposals/pull/4226) |
| `m.profile` | `support.feline.msc4201.profile` | Nutzerprofil als Raum | Offen, seit Okt. 2024 ruhig | [MSC4201](https://github.com/matrix-org/matrix-spec-proposals/pull/4201) |
| `m.vault`, `m.vault.secret` | `org.matrix.msc4114.vault`, `org.matrix.msc4114.vault.secret` | Passwort-Manager | Offen, seit Juni 2024 ruhig | [MSC4114](https://github.com/matrix-org/matrix-spec-proposals/pull/4114) |
| `m.world` | `org.matrix.msc3815.world` | 3D-Welten (Third Room) | Work in Progress (Eintrag zuletzt Nov. 2026 aktualisiert); Referenz-App siehe unten verwaist | [MSC3815](https://github.com/matrix-org/matrix-spec-proposals/pull/3815) |
| `m.repository_room` | `org.matrix.msc3948.repository_room` | Szenen-Katalog für Third Room | Work in Progress, seit Juni 2023 ruhig | [MSC3948](https://github.com/matrix-org/matrix-spec-proposals/pull/3948) |
| `m.drafts` | `org.matrix.msc4146.drafts` | Geräteübergreifende Entwürfe | Abandoned | [MSC4146](https://github.com/matrix-org/matrix-spec-proposals/pull/4146) |
| keiner | `msc3588.stories.stories-room` | 24-Stunden-Stories | Geschlossen 23.05.2023, abandoned | [MSC3588](https://github.com/matrix-org/matrix-spec-proposals/pull/3588) |
| `m.s2s` | `support.feline.s2s` | Kommunikation zwischen Servern | Geschlossen 06.02.2022, abandoned | [MSC3348](https://github.com/matrix-org/matrix-spec-proposals/pull/3348) |

- MSC3417 ist noch offen, aber gefährdet: Am 06.10.2026 wurde angeregt, es zugunsten von MSC4196 zu schließen; der Autor entgegnete, dass MSC4196 vermutlich keinen Ersatz für Discord-artige Sprachkanäle bietet. — [MSC3417](https://github.com/matrix-org/matrix-spec-proposals/pull/3417)
- MSC4196 (Sprach-/Videoanrufe für MatrixRTC, "Spec PR Missing", also angenommen) will Discord-artige Sprachkanäle mit abdecken, definiert laut Durchsicht aber keinen Raumtyp. MSC4143 (MatrixRTC) ist gemergt und definiert ebenfalls keinen. MSC3401 ist "Obsolete". — [MSC4196](https://github.com/matrix-org/matrix-spec-proposals/pull/4196); [MSC4143](https://github.com/matrix-org/matrix-spec-proposals/pull/4143); [MSC-Übersicht](https://spec.matrix.org/proposals/)

Kandidaten, die KEINEN Raumtyp definieren:
- MSC3088 (Untertypen): State-Event `m.room.purpose`, nicht `type`. — [MSC3088](https://github.com/matrix-org/matrix-spec-proposals/pull/3088)
- MSC3089 (Dateibäume): im SDK als MSC3088-Zweck `m.data_tree` / `org.matrix.msc3089.data_tree` umgesetzt. — [matrix-js-sdk event.ts Z. 267](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L267)
- MSC4171: "Service members" (Bots aus Namensberechnung ausnehmen), kein Server-Notice-Typ. — [MSC4171](https://github.com/matrix-org/matrix-spec-proposals/pull/4171)
- MSC3215 (dezentrale Moderation, geschlossen): nur State-Events wie `m.room.moderation.moderator_of`. — [MSC3215](https://github.com/matrix-org/matrix-spec-proposals/pull/3215)
- MSC1769 (Profile als Räume, alt): State-Event `m.profile`. — [MSC1769](https://github.com/matrix-org/matrix-spec-proposals/pull/1769)
- MSC2773 (Room kinds, abandoned): Feld `m.kind` mit `m.conversational` / `m.protocol`. — [MSC2773](https://github.com/matrix-org/matrix-spec-proposals/pull/2773)
- Server-Hinweise laufen in der Spezifikation heute über `msgtype: m.server_notice`, nicht über einen Raumtyp. — [CS-API, Server Notices](https://spec.matrix.org/latest/client-server-api/#server-notices)

### Inferences
- Für Foren, Bridges und Dateiablagen fand die Durchsicht aller MSC-Branches keinen vorgeschlagenen Raumtyp.
- Bei Kalendern ist die Namenswahl offen: zwei parallele Vorschläge beanspruchen `m.calendar`.

### Gaps
- Die Suche ist stichwortbasiert; ein MSC mit völlig anderer Wortwahl könnte fehlen. MSCs, die nur als Issue existieren, wurden nicht erfasst.

## Welche Typen legen Clients und Werkzeuge tatsächlich an oder erkennen sie?

### Takeaway
Über Clients hinweg verbreitet sind nur `m.space`, `org.matrix.msc3417.call` und die Policy-Typen. Alles andere (Jitsi-Videoraum, Forum, Kalender, Fotoalbum) ist an einen einzelnen Client gebunden. Im deutschen Gesundheitswesen kommen die gematik-Typen hinzu.

### Cited Findings

| Typ | Wer legt an / erkennt | Quelle (geprüfter Code) |
|---|---|---|
| `org.matrix.msc3417.call` | Element Web: anlegen und erkennen (Labs) | [event.ts Z. 242](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L242); [createRoom.ts](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/createRoom.ts#L407) |
| | Cinny: "Voice Room" anlegen und erkennen | [room.ts Z. 106](https://github.com/cinnyapp/cinny/blob/dc2824c06a51862bf8f883293c1ed72396088e0f/src/types/matrix/room.ts#L106); [CreateRoom.tsx Z. 153](https://github.com/cinnyapp/cinny/blob/dc2824c06a51862bf8f883293c1ed72396088e0f/src/app/features/create-room/CreateRoom.tsx#L153) |
| | Commet: anlegen und erkennen | [matrix_client.dart Z. 474](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/matrix_client.dart#L474) |
| | Sable (Cinny-Fork): anlegen | [CreateRoom.tsx](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/app/features/create-room/CreateRoom.tsx#L151) |
| | gomuks: eigene Element-Call-Ansicht | [RoomView.tsx](https://github.com/gomuks/gomuks/blob/518087a6d31d7f27e84425650012b4704a3551e0/web/src/ui/roomview/RoomView.tsx#L41) |
| | Fractal 14: Kamerasymbol plus Warnbanner | [TWIM 12.06.2026](https://matrix.org/blog/2026/06/12/this-week-in-matrix-2026-06-12/); [mod.rs Z. 1350](https://gitlab.gnome.org/World/fractal/-/blob/5c4e70e7eb6d7c3c8dc55558e3b9eaf1505cadea/src/session/room/mod.rs#L1350) |
| | Tesseract: anlegen und erkennen | [types.h Z. 1238](https://github.com/surakin/tesseract/blob/6c9aab09290b1775461fcb1060b4372d4569c2bc/client/include/tesseract/types.h#L1238) |
| `io.element.video` | Nur Element Web: ältere Videoräume mit Jitsi (Beta-Labs), proprietär, kein MSC | [event.ts Z. 243](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L243) |
| `m.policy` | Draupnir: legt neue Listen damit an, erkennt auch den alten Namen | [PolicyListRevision.ts Z. 30](https://github.com/the-draupnir-project/Draupnir/blob/d547d6d33afd8e9a6b28aa7f4497d0c0c21a5c61/packages/matrix-protection-suite/src/PolicyList/PolicyListRevision.ts#L30) |
| `support.feline.policy.lists.msc.v1` | Mjolnir: nutzt weiterhin ausschließlich den alten Namen | [PolicyList.ts Z. 129](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/models/PolicyList.ts#L129) |
| `pl.chrome.forum` | Sable: Forenraum, zeigt Threads als Themen; proprietär, kein MSC | [room.ts Z. 27](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/types/matrix/room.ts#L27); [CHANGELOG](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/CHANGELOG.md) |
| `chat.commet.calendar` | Commet: Kalenderraum (über Widget); proprietär | [matrix_client.dart Z. 486](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/matrix_client.dart#L486) |
| `chat.commet.photo_album` | Commet: Fotoalbum; proprietär | [matrix_client.dart Z. 470](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/matrix_client.dart#L470) |
| `fi.mau.msc2545.image_pack` | gomuks web: Emoji-Paket-Raum mit eigener Ansicht; weicht vom Dev-Namen in MSC4476 ab | [mxtypes.ts](https://github.com/gomuks/gomuks/blob/518087a6d31d7f27e84425650012b4704a3551e0/web/src/api/types/mxtypes.ts#L29) |
| `de.gematik.tim.roomtype.default.v1` | TI-Messenger: Pflicht-Standardtyp für gewöhnliche Chaträume; auch gomuks erkennt ihn | [gemSpec_TI-M_Basis 1.3.0, Kap. 5.6.1](https://gemspec.gematik.de/downloads/gemSpec/gemSpec_TI-M_Basis/gemSpec_TI-M_Basis_V1.3.0.pdf) |
| `de.gematik.tim.roomtype.default.v2` | TI-Messenger: Nachfolger; Clients müssen ihn unterstützen, Server müssen seine Nutzung in der Migrationsphase noch verhindern | [gemSpec_TI-M_Basis 1.3.0, Kap. 5.6.2](https://gemspec.gematik.de/downloads/gemSpec/gemSpec_TI-M_Basis/gemSpec_TI-M_Basis_V1.3.0.pdf) |
| `de.gematik.tim.roomtype.casereference.v1` | TI-Messenger: fallbezogene Räume. Älter: in Basis 1.1.1 (Dez. 2024) vorhanden, in 1.1.2, 1.2.0 und 1.3.0 nicht mehr | [Basis 1.1.1](https://gemspec.gematik.de/downloads/gemSpec/gemSpec_TI-M_Basis/gemSpec_TI-M_Basis_V1.1.1.pdf); [Basis 1.3.0](https://gemspec.gematik.de/downloads/gemSpec/gemSpec_TI-M_Basis/gemSpec_TI-M_Basis_V1.3.0.pdf) |
| `org.futo.social.timeline`, `org.futo.social.group`, `org.futo.social.gallery` | Circles (soziales Netz); beide Repos ohne Commit seit 03.02.2025, wohl inaktiv | [Constants.swift Z. 24](https://github.com/circles-project/circles-ios/blob/5aec0b5cdb379fe13113ec55f4475a020b9c1834/Circles/Constants.swift#L24) |
| `org.matrix.msc3815.world` | Third Room; letzter Commit 11.07.2023, verwaist | [useRoomsOfType.ts Z. 17](https://github.com/matrix-org/thirdroom/blob/01bc731b057bd2a0e01d2152ad4828c05f1f6302/src/ui/hooks/useRoomsOfType.ts#L17) |

- Element Web: `feature_video_rooms` ist Beta und standardmäßig aus. Nur mit zusätzlichem Flag `feature_element_call_video_rooms` ("In Development") entsteht `org.matrix.msc3417.call`, sonst `io.element.video`. — [labs.md](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/docs/labs.md); [SpaceContextMenu.tsx Z. 162](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/components/views/context_menus/SpaceContextMenu.tsx#L162)
- Cinny führte Sprach-/Videoräume im März 2026 ein. — [TWIM 13.03.2026](https://matrix.org/blog/2026/03/13/this-week-in-matrix-2026-03-13/)
- Commet blendet Kalender und Fotoalbum beim Anlegen nur unter bestimmten Bedingungen ein (`showAllRoomTypes || createPhotoRoom` bzw. `createCalendar`). — [get_or_create_room.dart](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/ui/pages/get_or_create_room/get_or_create_room.dart#L104)
- Element X: Android kennt Space, Room und `Other(type)`; das Rust-SDK erkennt Call-Räume (`is_call()`), in den Apps und FFI-Bindings fand die Durchsicht jedoch keine Nutzung. — [RoomType.kt](https://github.com/element-hq/element-x-android/blob/4c1c9840d460bf7494647e61592cde2a12b406f3/libraries/matrix/api/src/main/kotlin/io/element/android/libraries/matrix/api/room/RoomType.kt); [matrix-sdk-base Z. 191](https://github.com/matrix-org/matrix-rust-sdk/blob/760b18645c2f97d95d2c878ecf7e2cdea8ce04bc/crates/matrix-sdk-base/src/room/mod.rs#L191)
- Nur `m.space` kennen: FluffyChat ([room_creation_types.dart](https://github.com/famedly/matrix-dart-sdk/blob/88e9e8752530c27b1a83d519f7b9a2a958d07a2d/lib/matrix_api_lite/model/room_creation_types.dart)), NeoChat/libQuotient ([quotient_common.h Z. 187](https://github.com/quotient-im/libQuotient/blob/4e7702eb059e754402f0f3ac8cce3a5855a790d1/Quotient/quotient_common.h#L187)), Element Android klassisch ([RoomType.kt](https://github.com/element-hq/element-android/blob/06ae34f17c380325de2c6cdcd6ce11ba5d6dff88/matrix-sdk-android/src/main/java/org/matrix/android/sdk/api/session/room/model/RoomType.kt)), mautrix-go ([type.go Z. 22](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L22)).
- Nheko: wertet `m.space` aus; seine Bibliothek kennt zusätzlich die Konstante `support.feline.policy.lists.msc.v1`. — [create.hpp Z. 27](https://github.com/Nheko-Reborn/mtxclient/blob/f5766cb53c244a808b7e512c7b83b3942fb67834/include/mtx/events/create.hpp#L27)
- Ruma: `m.policy`, `m.space`, optional `org.matrix.msc3417.call`, sonst Custom. — [room.rs](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-common/src/room.rs#L20)
- FluffyChat hatte Stories (MSC3588) und hat sie in 1.17.0 durch Statusmeldungen ersetzt. — [MSC3588, Kommentar 22.10.2024](https://github.com/matrix-org/matrix-spec-proposals/pull/3588)
- Synapse verarbeitet Typen generisch: Beim Upgrade wird jeder Typ kopiert, Sonderlogik gibt es nur für `m.space`. — [handlers/room.py Z. 621](https://github.com/element-hq/synapse/blob/80a1f44c296b8d40f6be8af9283040766ac4d0a5/synapse/handlers/room.py#L621)
- Element Call: keine Fundstelle für Raumtypen im Repository (Repo-Durchsicht). — [element-call](https://github.com/element-hq/element-call/tree/ab62c20d4a21ccf1a70e533f278475b0d946f136)

### Inferences
- `org.matrix.msc3417.call` ist trotz des ungeklärten MSC-Status der faktische Standard für Sprachräume. Kein geprüfter Client legt Räume mit dem stabilen Namen `m.call` an.
- Kein geprüfter Client implementiert die Dev-Namen der neuen Kalender-, Social- oder Lesezeichen-MSCs.

### Gaps
- Beeper-Apps sind nicht quelloffen und nicht prüfbar. Belegt ist nur, dass MSC4476 `com.beeper.image_pack` als Dev-Namen nennt.
- GitHub-weite Codesuche war nicht verfügbar; kleine Clients und Bridges können weitere Typen verwenden.
- Nicht geprüft: tatsächliche Häufigkeit der Typen im Netz.
- Im Gematik-Fachteil TI-M Pro wurden 1.0.1 und teils spätere Versionen nur auf Typnamen durchsucht (kein Treffer); Verbleib von `casereference` ist damit nicht abschließend geklärt.

## Wie zeigen oder verbergen Clients Räume mit unbekanntem Typ?

### Takeaway
Fast alle geprüften Clients zeigen unbekannte Typen als ganz normalen Chatraum in der Raumliste. Einzige gefundene Ausnahme ist gomuks: Es blendet alles aus, was nicht auf einer festen Liste steht.

### Cited Findings
- Element Web: `isRoomVisible` verbirgt nur Spaces und lokale Räume, sonst `return true`. — [isRoomVisible.ts](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/stores/room-list-v3/isRoomVisible.ts)
- Element X Android: Raumliste filtert auf `NonSpace`; `RoomType.Other` wird in der Beitrittsansicht wie ein normaler Raum behandelt. — [RoomListFilterMapper.kt Z. 43](https://github.com/element-hq/element-x-android/blob/4c1c9840d460bf7494647e61592cde2a12b406f3/libraries/matrix/impl/src/main/kotlin/io/element/android/libraries/matrix/impl/roomlist/RoomListFilterMapper.kt#L43); [JoinRoomPresenter.kt Z. 259](https://github.com/element-hq/element-x-android/blob/4c1c9840d460bf7494647e61592cde2a12b406f3/features/joinroom/impl/src/main/kotlin/io/element/android/features/joinroom/impl/JoinRoomPresenter.kt#L259)
- Cinny: sondert nur `m.space` aus; unbekannte Typen erhalten das normale Raute-Symbol. — [context.ts Z. 402](https://github.com/cinnyapp/cinny/blob/dc2824c06a51862bf8f883293c1ed72396088e0f/src/client/context.ts#L402); [room.ts Z. 62](https://github.com/cinnyapp/cinny/blob/dc2824c06a51862bf8f883293c1ed72396088e0f/src/app/utils/room.ts#L62)
- Sable: `isRoom` ist alles außer `m.space`. Eine Funktion `isUnsupportedRoom` existiert, wird im Code aber nirgends aufgerufen. — [hierarchy.ts Z. 43](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/app/utils/room/hierarchy.ts#L43)
- FluffyChat: Chatliste filtert nur auf "kein Space". — [chat_list.dart Z. 158](https://github.com/krille-chan/fluffychat/blob/1c0108ce66fd075e4681ce94bd6f350c6a0a0ca8/lib/pages/chat_list/chat_list.dart#L158)
- Commet: unbekannter `room_type` wird in der Raumvorschau zu `defaultRoom`. — [matrix_client_extensions.dart Z. 44](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/extensions/matrix_client_extensions.dart#L44)
- NeoChat: alles außer Server-Hinweis (Tag) und Space fällt in die üblichen Kategorien bis "Normal". — [neochatroomtype.h Z. 38](https://invent.kde.org/network/neochat/-/blob/1612425b680fb38a76b0fa49ee60ea726812ccce/src/libneochat/enums/neochatroomtype.h#L38)
- gomuks: Kommentar "The room is not a normal room", dann ausblenden. Sichtbar sind nur: kein Typ, beide Policy-Namen, `org.matrix.msc3417.call`, `de.gematik.tim.roomtype.default.v1`, im Web zusätzlich `fi.mau.msc2545.image_pack`. — [store.go Z. 75](https://github.com/gomuks/gomuks/blob/518087a6d31d7f27e84425650012b4704a3551e0/pkg/rpc/store/store.go#L75); [main.ts Z. 285](https://github.com/gomuks/gomuks/blob/518087a6d31d7f27e84425650012b4704a3551e0/web/src/api/statestore/main.ts#L285)
- MSC4482 baut ausdrücklich darauf, dass "unknown room types are treated as regular rooms". — [MSC4482](https://github.com/matrix-org/matrix-spec-proposals/pull/4482)
- Serverseitig lassen sich Typen beim öffentlichen Verzeichnis filtern (`room_types`, seit v1.4). — [CS-API, publicRooms](https://spec.matrix.org/latest/client-server-api/#post_matrixclientv3publicrooms)

### Inferences
- Wer eigene Typen für Nicht-Chat-Daten einführt, muss damit rechnen, dass solche Räume bei Nutzern von Element, Cinny, FluffyChat usw. als scheinbar leere oder unverständliche Chats auftauchen. Ein lesbarer Raumname, ein Hinweis im Thema und hohe `events_default` mindern das.
- Umgekehrt verschwinden Räume mit eigenem Typ in gomuks vollständig, auch wenn dort normal gechattet wird.

### Gaps
- Aussagen stammen aus Code-Lektüre, nicht aus einem Test mit laufenden Clients.
- Für Element X iOS und Nheko wurde das Verhalten bei unbekannten Typen nicht direkt belegt; beide werten in den Fundstellen nur Spaces gesondert aus. Fractal hebt zusätzlich nur Call-Räume hervor.
