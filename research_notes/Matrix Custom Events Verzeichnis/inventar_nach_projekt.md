# Inventar tatsächlich verwendeter Custom-Event-Typen in Matrix, nach Projekt (Stand 30.12.2026)

## 1. Was definieren die einzelnen Projekte?

### Takeaway
Die Tabelle enthält 292 Event-Typen aus rund 50 Projekten; jede Zeichenkette wurde im Quellcode gefunden und ist mit einer festen Commit-Zeile verlinkt. Die Liste ist breit, aber nicht vollständig und kann es nicht sein (siehe Gaps). Ein großer Teil der Custom-Typen sind keine Nachrichten, sondern State-Events (Raumkonfiguration) und Account-Data (Nutzereinstellungen).

### Cited Findings

**Methode und Lesehilfe**
- Rund 170 öffentliche Repos (Standard-Branch, 30.12.2026) wurden als Archiv geladen und nach Event-Typ-Konstanten durchsucht; Links zeigen auf den geprüften Commit. (Eigene Auswertung)
- **Art**: State = Raumzustand; Timeline = nachrichtenartig; To-Device = direkt an Geräte; Account-Data = private Nutzerdaten (global oder pro Raum); Ephemer = nicht gespeichert.
- „(abgeleitet)" = die Zeichenkette ist belegt, die Art aber aus Name/Umgebung geschlossen, nicht am Aufruf geprüft.
- **Status** beruht auf Datum des letzten Commits, README-Hinweisen und „Legacy"-Benennungen im Code. „aktiv" heißt: im gepflegten Code vorhanden, nicht: nachweislich viel gesendet.

#### Element Web (und matrix-js-sdk)

Viele Typen gelten auch für Element Android/iOS (Classic).

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `im.vector.modular.widgets` | State | Widgets eines Raums (Vorgänger-/Unstable-Name von `m.widget`) | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/ScalarMessaging.ts#L808) |
| `m.widgets` | Globale Account-Data | Widgets pro Nutzer (u. a. Sticker-Picker, Integration Manager); laut Code-Kommentar nicht in der Spec trotz `m.`-Präfix | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/ScalarMessaging.ts#L808) |
| `io.element.widgets.layout` | State | Anordnung/Größe angehefteter Widgets | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/stores/widgets/types.ts#L46) |
| `io.element.functional_members` | State | Bot-/Dienstmitglieder, die beim Raumnamen und DM-Erkennung ignoriert werden | aktiv | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L314) |
| `io.element.video.member` | State | Teilnehmer in Jitsi-Videoräumen | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/call-types.ts#L12) |
| `org.matrix.room.preview_urls` | State | URL-Vorschau pro Raum abschalten | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/components/structures/RoomView.tsx#L1423) |
| `org.matrix.preview_urls` | Globale Account-Data | URL-Vorschau pro Nutzer | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/settings/handlers/AccountSettingsHandler.ts#L47) |
| `im.vector.web.settings` | Globale Account-Data (auch als State deklariert) | Allgemeiner Einstellungsspeicher von Element Web | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/settings/handlers/RoomSettingsHandler.ts#L23) |
| `im.vector.setting.breadcrumbs` | Globale Account-Data | Zuletzt besuchte Räume | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/settings/handlers/AccountSettingsHandler.ts#L21) |
| `im.vector.riot.breadcrumb_rooms` | Globale Account-Data | Alter Breadcrumb-Typ | Legacy | [matrix-react-sdk](https://github.com/matrix-org/matrix-react-sdk/blob/b67a2303f912a8cab5caf089f3ea710850aa252c/src/settings/handlers/AccountSettingsHandler.ts#L27) |
| `im.vector.setting.integration_provisioning` | Globale Account-Data | Integration Manager erlaubt ja/nein | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/settings/handlers/AccountSettingsHandler.ts#L24) |
| `im.vector.setting.allowed_widgets` | Globale Account-Data | Erlaubte native Widgets | Legacy (nur in Classic-Apps/react-sdk gefunden) | [element-android](https://github.com/element-hq/element-android/blob/06ae34f17c380325de2c6cdcd6ce11ba5d6dff88/matrix-sdk-android/src/main/java/org/matrix/android/sdk/api/session/accountdata/UserAccountDataTypes.kt#L27) |
| `im.vector.setting.override_colors` | Globale Account-Data | Eigene Nutzerfarben überschreiben | aktiv (auch Commet) | [element-android](https://github.com/element-hq/element-android/blob/06ae34f17c380325de2c6cdcd6ce11ba5d6dff88/matrix-sdk-android/src/main/java/org/matrix/android/sdk/api/session/accountdata/UserAccountDataTypes.kt#L30) |
| `im.vector.analytics` | Globale Account-Data | Pseudonyme Analytics-ID und Opt-in | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/PosthogAnalytics.ts#L136) |
| `im.vector.room.read_pins` | Raum-Account-Data | Welche angehefteten Nachrichten gelesen sind | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/components/views/right_panel/types.ts#L9) |
| `im.vector.is_virtual_room` | Raum-Account-Data | Markiert virtuellen Raum (VoIP-Bridging) | Legacy | [element-android](https://github.com/element-hq/element-android/blob/06ae34f17c380325de2c6cdcd6ce11ba5d6dff88/matrix-sdk-android/src/main/java/org/matrix/android/sdk/api/session/room/accountdata/RoomAccountDataTypes.kt#L20) |
| `io.element.matrix_client_information.` | Globale Account-Data | Name/Version/URL des Clients pro Gerät (Suffix = Device-ID) | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/utils/device/clientInformation.ts#L33) |
| `io.element.recent_emoji` | Globale Account-Data | Häufig benutzte Emojis; Spec-Nachfolger `m.recent_emoji` seit v1.18 | aktiv (Migration) | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/settings/handlers/AccountSettingsHandler.ts#L22) |
| `io.element.recovery` | Globale Account-Data | Wiederherstellung (Recovery) ein/aus | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/device-listener/DeviceListenerCurrentDevice.ts#L43) |
| `m.org.matrix.custom.backup_disabled` | Globale Account-Data | Key-Backup bewusst abgeschaltet | aktiv | [matrix-rust-sdk](https://github.com/matrix-org/matrix-rust-sdk/blob/760b18645c2f97d95d2c878ecf7e2cdea8ce04bc/crates/matrix-sdk/src/encryption/recovery/types.rs#L112) |
| `io.element.performance_metric` | Timeline | Sendezeit-Messung in Debug-Raum | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/@types/matrix-js-sdk.d.ts#L56) |
| `io.element.voice_broadcast_info` | State | Voice Broadcast (Start/Pause/Stop) | Legacy (nicht mehr in Element Web gefunden) | [element-android](https://github.com/element-hq/element-android/blob/06ae34f17c380325de2c6cdcd6ce11ba5d6dff88/vector/src/main/java/im/vector/app/features/voicebroadcast/VoiceBroadcastConstants.kt#L15) |
| `m.room.plumbing` | State | Bridge-/Plumbing-Status über Integration Manager; im Code als „unspecced" markiert | Legacy | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/ScalarMessaging.ts#L626) |
| `m.room.bot.options` | State | Bot-Optionen über Integration Manager; „unspecced" | Legacy | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/ScalarMessaging.ts#L94) |
| `m.accepted_terms` | Globale Account-Data | Akzeptierte Nutzungsbedingungen (`m.`, laut Code nicht in Spec) | aktiv | [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/Terms.ts#L102) |
| `org.matrix.call.sdp_stream_metadata_changed` | Timeline | 1:1-VoIP: Stream-Metadaten, Unstable-Alias | Legacy | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L116) |
| `org.matrix.call.asserted_identity` | Timeline | 1:1-VoIP: Identität hinter Telefonie-Gateway | Legacy | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L119) |
| `org.matrix.msc3946.room_predecessor` | State | Dynamischer Vorgängerraum | aktiv (experimentell) | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L93) |
| `org.matrix.msc3531.visibility` | Timeline | Nachricht für Moderation verbergen | aktiv (experimentell) | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L324) |
| `org.matrix.msc3089.leaf` | State | Datei-Eintrag im Dateibaum-Space | Legacy | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L274) |
| `org.matrix.msc3089.branch` | State | Datei-Zweig/Version im Dateibaum-Space | Legacy | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L281) |
| `org.matrix.msc3088.purpose` | State | Raumzweck | Legacy | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L253) |
| `org.matrix.msc3890.local_notification_settings` | Globale Account-Data | Lokale Benachrichtigungen pro Gerät (Suffix = Device-ID) | aktiv | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L347) |
| `m.tagged_events` | Raum-Account-Data | Markierte/ausgeblendete Events (nicht in Spec) | Legacy | [element-android](https://github.com/element-hq/element-android/blob/06ae34f17c380325de2c6cdcd6ce11ba5d6dff88/matrix-sdk-android/src/main/java/org/matrix/android/sdk/api/session/room/accountdata/RoomAccountDataTypes.kt#L24) |

#### Element Call / MatrixRTC

Mit Spec v1.20 (17.12.2026) sind `m.rtc.slot`, `m.rtc.member` und `m.rtc.encryption_key` stabil; die Unstable-Typen laufen parallel weiter.

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `org.matrix.msc3401.call.member` | State | Teilnahme an Gruppenanruf, pro Nutzer/Gerät | aktiv, sehr verbreitet | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L167) |
| `org.matrix.msc3401.call` | State | Gruppenanruf (altes Vollmesh-Modell) | Legacy | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L166) |
| `org.matrix.msc4143.rtc.member` | Timeline (sticky) | Neue RTC-Mitgliedschaft, Unstable-Name | aktiv, Übergang zu `m.rtc.member` | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L181) |
| `org.matrix.msc4143.rtc.slot` | State | RTC-Slot im Raum, Unstable-Name | aktiv, Übergang zu `m.rtc.slot` | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L175) |
| `io.element.call.encryption_keys` | To-Device (früher auch Timeline) | Medienschlüssel der Teilnehmer; im SDK als „legacy" bezeichnet | aktiv/Legacy | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L125) |
| `org.matrix.msc4075.rtc.notification` | Timeline | Klingeln/Benachrichtigung bei Anrufstart | aktiv | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L199) |
| `org.matrix.msc4075.call.notify` | Timeline | Vorgänger von `rtc.notification` | Legacy | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L195) |
| `org.matrix.msc4310.rtc.decline` | Timeline | Anruf ablehnen | aktiv | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L204) |
| `io.element.call.reaction` | Timeline | Emoji-Reaktion im laufenden Anruf | aktiv | [element-call](https://github.com/element-hq/element-call/blob/ab62c20d4a21ccf1a70e533f278475b0d946f136/src/reactions/index.ts#L35) |
| `com.famedly.call.member.reaction` | Timeline | Reaktion/Handheben im Anruf (Famedly-SDK) | aktiv | [matrix-dart-sdk](https://github.com/famedly/matrix-dart-sdk/blob/88e9e8752530c27b1a83d519f7b9a2a958d07a2d/lib/matrix_api_lite/model/event_types.dart#L102) |
| `com.famedly.call.member` | State | Älterer Famedly-Teilnehmertyp | Legacy | [matrix-dart-sdk](https://github.com/famedly/matrix-dart-sdk/blob/88e9e8752530c27b1a83d519f7b9a2a958d07a2d/lib/matrix_api_lite/model/event_types.dart#L84) |

#### mautrix-go / Beeper

Zentrale Konstanten in `event/type.go`; Kind ist dort typisiert.

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `com.beeper.room_features` | State | Was der gebrückte Dienst im Raum kann (Fähigkeiten) | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L217) |
| `com.beeper.disappearing_timer` | State | Selbstlöschende Nachrichten | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L218) |
| `com.beeper.message_send_status` | Timeline | Zustellstatus einer Nachricht zur Gegenseite | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L254) |
| `com.beeper.transcription` | Timeline | Transkript von Sprachnachrichten | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L255) |
| `com.beeper.view_limited` | Timeline | Status von „einmal ansehen"-Medien | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L256) |
| `com.beeper.delete_chat` | Timeline | Chat auf der Gegenseite löschen | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L257) |
| `com.beeper.accept_message_request` | Timeline | Nachrichtenanfrage annehmen | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L258) |
| `com.beeper.block_user` | Timeline | Nutzer blockieren | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L259) |
| `com.beeper.send_state` | Timeline | State-Änderung über Timeline-Event anfordern | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L260) |
| `com.beeper.mute` | Raum-Account-Data | Stummschaltung eines Chats | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L284) |
| `com.beeper.room_key.ack` | To-Device | Empfang eines Raumschlüssels bestätigen | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L326) |
| `com.beeper.stream.subscribe` | To-Device | Live-Stream (z. B. KI-Antwort) abonnieren | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L327) |
| `com.beeper.stream.update` | To-Device | Live-Stream-Teilstück | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L328) |
| `org.matrix.msc4391.command_description` | State | Bot beschreibt seine Befehle | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L219) |
| `org.matrix.msc3230.space_order` | Raum-Account-Data | Reihenfolge der Spaces | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L285) |
| `fi.mau.msc4461.per_message_profiles.v3` | Globale Account-Data | Gespeicherte Personas (Profile pro Nachricht) | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L286) |
| `dev.zirco.msc4441.profile_annotations` | Globale Account-Data | Private Notizen zu Profilen | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L287) |
| `io.element.msc4385.secret.push` | To-Device | Geheimnisse aktiv an eigene Geräte schicken | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L310) |
| `org.matrix.room_key.withheld` | To-Device | Unstable-Name von `m.room_key.withheld` | Legacy | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L324) |

#### Weitere Beeper-/mautrix-Projekte

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `com.beeper.backfill_status` | State | Fortschritt des Verlaufsimports | Legacy | [imessage](https://github.com/mautrix/imessage/blob/300ba6d0e5566d1f841d42ee1555779a9b6fa4be/historysync.go#L41) |
| `fi.mau.dummy.portal_created` | Timeline | Dummy-Event nach Portal-Erstellung (Backfill) | Legacy | [imessage](https://github.com/mautrix/imessage/blob/300ba6d0e5566d1f841d42ee1555779a9b6fa4be/historysync.go#L40) |
| `fi.mau.dummy.pre_backfill` | Timeline | Dummy-Event vor Backfill | Repo inaktiv/archiviert (deprecated) | [facebook](https://github.com/mautrix/facebook/blob/2ab4342c0d1ec1714de2b05f1a7ef6698d4fcf3f/mautrix_facebook/portal.py#L1055) |
| `fi.mau.imessage.backfill_state` | Globale Account-Data | Backfill-Zustand des Bots | Legacy | [imessage](https://github.com/mautrix/imessage/blob/300ba6d0e5566d1f841d42ee1555779a9b6fa4be/backfillqueue.go#L155) |
| `com.beeper.chatwoot.conversation_id` | State | Verknüpft Raum mit Chatwoot-Ticket | aktiv | [chatwoot](https://github.com/beeper/chatwoot/blob/28dd4b5add27edd9622047dabafb2f6bce66fbc3/chatwoot.go#L40) |
| `com.beeper.ai.tools` | State | Welche KI-Werkzeuge im Raum erlaubt sind | Repo inaktiv/archiviert („no longer supported") | [ai-bridge](https://github.com/beeper/ai-bridge/blob/d797acca2dabada715dcd9346078f7be33553b3a/pkg/aiid/ids.go#L19) |
| `fi.mau.gomuks.preferences` | Globale Account-Data | gomuks-Einstellungen | aktiv | [gomuks](https://github.com/gomuks/gomuks/blob/518087a6d31d7f27e84425650012b4704a3551e0/pkg/rpc/store/preferences.go#L9) |
| `fi.mau.meowlnir.watched_lists` | State | Moderationsbot Meowlnir: abonnierte Sperrlisten | aktiv | [meowlnir](https://github.com/maunium/meowlnir/blob/eabdc47e57a84e33a7093bec830b6bdcf327e644/config/event.go#L12) |
| `fi.mau.meowlnir.protected_rooms` | State | Moderationsbot Meowlnir: geschützte Räume | aktiv | [meowlnir](https://github.com/maunium/meowlnir/blob/eabdc47e57a84e33a7093bec830b6bdcf327e644/config/event.go#L13) |
| `m.bridge` | State | Bridge-Info (MSC2346): Netzwerk, Kanal, Bot | aktiv, De-facto-Standard ohne Spec | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L199) |
| `uk.half-shot.bridge` | State | Unstable-Name von `m.bridge`; mautrix sendet beide | aktiv | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L200) |

#### matrix-appservice-irc / -bridge / Bifrost

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `org.matrix.appservice-irc.config` | State | Bridge-Einstellungen pro Raum | aktiv | [matrix-appservice-irc](https://github.com/matrix-org/matrix-appservice-irc/blob/d3edeaa8306d33a213ba5307719a9a07e8788c9b/src/bridge/RoomConfig.ts#L22) |
| `org.matrix.appservice-irc.connection` | State | Verbindungsstatus eines Matrix-Nutzers zu IRC | aktiv | [matrix-appservice-irc](https://github.com/matrix-org/matrix-appservice-irc/blob/d3edeaa8306d33a213ba5307719a9a07e8788c9b/src/irc/PrivacyProtection.ts#L140) |
| `org.matrix.bridge.ping` | Timeline | Selbsttest der Bridge | aktiv | [matrix-appservice-bridge](https://github.com/matrix-org/matrix-appservice-bridge/blob/9aa792d0ce23e596b52130f9031903cd7a36ad2a/src/bridge.ts#L61) |
| `m.room.bridging` | State | Bridging-Status eines Raums (`m.` ohne Spec) | Legacy | [matrix-appservice-irc](https://github.com/matrix-org/matrix-appservice-irc/blob/d3edeaa8306d33a213ba5307719a9a07e8788c9b/src/bridge/IrcBridge.ts#L1569) |
| `io.t2bot.sdk.bot.remote_room_info` | Raum-Account-Data | matrix-bot-sdk: Infos zum Fremdraum | aktiv | [matrix-bot-sdk](https://github.com/element-hq/matrix-bot-sdk/blob/5847ea999c49b474aa8433e34cf2f4508f40d8df/src/appservice/MatrixBridge.ts#L5) |
| `io.t2bot.sdk.bot.remote_user_info` | Globale Account-Data | matrix-bot-sdk: Infos zum Fremdnutzer | aktiv | [matrix-bot-sdk](https://github.com/element-hq/matrix-bot-sdk/blob/5847ea999c49b474aa8433e34cf2f4508f40d8df/src/appservice/MatrixBridge.ts#L4) |
| `io.t2bot.sdk.bot.remote_room_map` | Globale Account-Data | matrix-bot-sdk: Fremdraum-ID → Raum (Präfix) | aktiv | [matrix-bot-sdk](https://github.com/element-hq/matrix-bot-sdk/blob/5847ea999c49b474aa8433e34cf2f4508f40d8df/src/appservice/MatrixBridge.ts#L7) |
| `io.t2bot.sdk.bot.remote_user_map` | Globale Account-Data | matrix-bot-sdk: Fremdnutzer-ID → Nutzer (Präfix) | aktiv | [matrix-bot-sdk](https://github.com/element-hq/matrix-bot-sdk/blob/5847ea999c49b474aa8433e34cf2f4508f40d8df/src/appservice/MatrixBridge.ts#L6) |

#### Hookshot

Jede Verbindung ist ein State-Event; der State-Key identifiziert die Ressource. Alte Namen `uk.half-shot.matrix-github.*`, `matrix-figma.*`, `matrix-challenger.*` werden als `LegacyEventType` weiter gelesen.

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `uk.half-shot.matrix-hookshot.github.repository` | State | GitHub-Repo im Raum | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/web/components/roomConfig/GithubRepoConfig.tsx#L30) |
| `uk.half-shot.matrix-hookshot.github.issue` | State | GitHub-Issue als Raum | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/GithubIssue.ts#L60) |
| `uk.half-shot.matrix-hookshot.github.discussion` | State | GitHub-Diskussion als Raum | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/GithubDiscussion.ts#L45) |
| `uk.half-shot.matrix-hookshot.github.discussion.space` | State | Space für Diskussionen | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/GithubDiscussionSpace.ts#L33) |
| `uk.half-shot.matrix-hookshot.github.project` | State | GitHub-Projekt | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/GithubProject.ts#L29) |
| `uk.half-shot.matrix-hookshot.github.user.space` | State | Space eines Nutzers | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/GithubUserSpace.ts#L30) |
| `uk.half-shot.matrix-hookshot.gitlab.repository` | State | GitLab-Repo | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/web/components/roomConfig/GitlabRepoConfig.tsx#L18) |
| `uk.half-shot.matrix-hookshot.gitlab.issue` | State | GitLab-Issue | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/GitlabIssue.ts#L49) |
| `uk.half-shot.matrix-hookshot.jira.project` | State | Jira-Projekt | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/web/components/roomConfig/JiraProjectConfig.tsx#L18) |
| `uk.half-shot.matrix-hookshot.generic.hook` | State | Eingehender Webhook | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/web/components/roomConfig/GenericWebhookConfig.tsx#L314) |
| `uk.half-shot.matrix-hookshot.outbound-hook` | State | Ausgehender Webhook | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/web/components/roomConfig/OutboundWebhookConfig.tsx#L149) |
| `uk.half-shot.matrix-hookshot.feed` | State | RSS-/Atom-Feed | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/FeedConnection.ts#L60) |
| `uk.half-shot.matrix-hookshot.figma.file` | State | Figma-Datei | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/FigmaFileConnection.ts#L30) |
| `uk.half-shot.matrix-hookshot.challengehound.activity` | State | Challenge-Hound-Aktivitäten | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/HoundConnection.ts#L116) |
| `uk.half-shot.matrix-hookshot.notif-filter` | State (abgeleitet) | Benachrichtigungsfilter (im Code als `LegacyStateType`) | Legacy | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/NotificationFilters.ts#L20) |
| `uk.half-shot.matrix-hookshot.github.room` | Raum-Account-Data | Admin-Raum-Einstellungen | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/AdminRoom.ts#L57) |
| `uk.half-shot.matrix-hookshot.github.notif_state` | Raum-Account-Data | GitHub-Benachrichtigungsstand | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/AdminRoom.ts#L59) |
| `uk.half-shot.matrix-hookshot.gitlab.notif_state` | Raum-Account-Data | GitLab-Benachrichtigungsstand | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/AdminRoom.ts#L61) |
| `uk.half-shot.matrix-hookshot.grant` | Raum-Account-Data | Erlaubnis, eine Ressource zu verbinden (Präfix) | aktiv | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/grants/GrantCheck.ts#L6) |
| `uk.half-shot.matrix-hookshot.feed.reader.seenEntries` | Globale Account-Data (abgeleitet) | Gesehene Feed-Einträge | Legacy | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/feeds/FeedReader.ts#L104) |
| `uk.half-shot.matrix-github.repository` | State | Alter Name für GitHub-Repo | Legacy | [matrix-hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/GithubRepo.ts#L577) |

#### Mjolnir / Draupnir / Moderation

Draupnir liest die Mjolnir-Typen weiter (eigene Konstanten in matrix-protection-suite).

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `org.matrix.mjolnir.rule.user` | State | Sperrregel für Nutzer; heute `m.policy.rule.user` | Legacy, noch gelesen | [matrix-protection-suite](https://github.com/Gnuxie/matrix-protection-suite/blob/59d1a72b94617ad470e3a29fd4bdf0f76077458f/src/MatrixTypes/PolicyEvents.ts#L38) |
| `org.matrix.mjolnir.rule.room` | State | Sperrregel für Räume | Legacy, noch gelesen | [matrix-protection-suite](https://github.com/Gnuxie/matrix-protection-suite/blob/59d1a72b94617ad470e3a29fd4bdf0f76077458f/src/MatrixTypes/PolicyEvents.ts#L43) |
| `org.matrix.mjolnir.rule.server` | State | Sperrregel für Server | Legacy, noch gelesen | [matrix-protection-suite](https://github.com/Gnuxie/matrix-protection-suite/blob/59d1a72b94617ad470e3a29fd4bdf0f76077458f/src/MatrixTypes/PolicyEvents.ts#L48) |
| `org.matrix.mjolnir.shortcode` | State | Kurzname einer Sperrliste | aktiv | [mjolnir](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/models/PolicyList.ts#L60) |
| `org.matrix.mjolnir.setting` | State | Einstellungen einzelner Schutzfunktionen (Verwaltungsraum) | aktiv | [mjolnir](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/protections/ProtectionManager.ts#L171) |
| `org.matrix.mjolnir.protected_rooms` | Globale Account-Data | Liste geschützter Räume | aktiv | [mjolnir](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/ProtectedRoomsConfig.ts#L22) |
| `org.matrix.mjolnir.watched_lists` | Globale Account-Data | Abonnierte Sperrlisten | aktiv | [mjolnir](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/models/PolicyList.ts#L54) |
| `org.matrix.mjolnir.enabled_protections` | Globale Account-Data | Aktive Schutzfunktionen | aktiv | [mjolnir](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/protections/ProtectionManager.ts#L53) |
| `org.matrix.mjolnir.default_list` | Globale Account-Data | Standard-Sperrliste | aktiv | [mjolnir](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/commands/SetDefaultBanListCommand.ts#L20) |
| `org.matrix.mjolnir.report_poll` | Globale Account-Data | Zeiger für Meldungs-Abfrage | aktiv | [mjolnir](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/Mjolnir.ts#L57) |
| `org.matrix.msc3215.room.moderation.moderator_of` | State | Moderationsraum-Verknüpfung | Legacy | [mjolnir](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/report/ReportManager.ts#L47) |
| `org.matrix.msc3215.room.moderation.moderated_by` | State | Gegenrichtung | Legacy | [mjolnir](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/protections/LocalAbuseReports.ts#L26) |
| `org.matrix.msc3215.abuse.report` | Timeline | Meldung an Moderationsraum | Legacy | [mjolnir](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/report/ReportManager.ts#L46) |
| `space.draupnir.zero_touch_deploy_room` | Globale Account-Data | Automatisch angelegter Verwaltungsraum | aktiv | [Draupnir](https://github.com/the-draupnir-project/Draupnir/blob/d547d6d33afd8e9a6b28aa7f4497d0c0c21a5c61/apps/draupnir/src/managedRoomAccountData.ts#L27) |
| `org.matrix.policyserv.command` | To-Device | Steuerbefehl an Policy-Server | aktiv | [policyserv](https://github.com/matrix-org/policyserv/blob/c886d4c94f7f331a258b13a87eba1fc0b6be0384/homeserver/todevice_redaction.go#L76) |
| `org.matrix.fama.rule.basic` | State | Cerulean: einfache Filterregeln | Repo inaktiv/archiviert | [cerulean](https://github.com/matrix-org/cerulean/blob/6c9d7814f63bdc5bf62a5e68dc9fbbdf118cc338/src/Client.js#L610) |

#### Cinny

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `in.cinny.spaces` | Globale Account-Data | Angeheftete Spaces/Ordner in der Seitenleiste | aktiv | [cinny](https://github.com/cinnyapp/cinny/blob/dc2824c06a51862bf8f883293c1ed72396088e0f/src/types/matrix/accountData.ts#L15) |
| `in.cinny.room.power_level_tags` | State | Namen, Farben, Icons für Power-Level (Rollen) | aktiv | [cinny](https://github.com/cinnyapp/cinny/blob/dc2824c06a51862bf8f883293c1ed72396088e0f/src/types/matrix/room.ts#L53) |

#### Sable (Cinny-Fork)

Das untersuchte Repo heißt nun „Sable Legacy", die Entwicklung läuft in Sable v2 (git.sable.moe, nicht geprüft).

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `moe.sable.app.settings` | Globale Account-Data | Client-Einstellungen | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/unstable/prefixes/sable/accountdata.ts#L8) |
| `moe.sable.app.nicknames` | Globale Account-Data | Eigene Spitznamen für andere | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/unstable/prefixes/sable/accountdata.ts#L5) |
| `moe.sable.app.pins_read_marker` | Raum-Account-Data (abgeleitet) | Gelesene Pins | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/unstable/prefixes/sable/accountdata.ts#L7) |
| `moe.sable.added_servers` | Globale Account-Data | Hinzugefügte Server im Verzeichnis | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/unstable/prefixes/sable/accountdata.ts#L20) |
| `moe.sable.dismissed_invites` | Globale Account-Data | Weggeklickte Einladungen | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/unstable/prefixes/sable/accountdata.ts#L19) |
| `moe.sable.favorite_gifs` | Globale Account-Data | Lieblings-GIFs | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/unstable/prefixes/sable/accountdata.ts#L23) |
| `pl.chrome.bookmarks.index` | Globale Account-Data | Lesezeichen-Index | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/unstable/prefixes/sable/accountdata.ts#L21) |
| `pl.chrome.bookmark.` | Globale Account-Data | Einzelnes Lesezeichen (Präfix) | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/unstable/prefixes/sable/accountdata.ts#L22) |
| `fyi.cisnt.permessageprofile` | Globale Account-Data | Personas (Vorläufer von MSC4461) | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/unstable/prefixes/sable/accountdata.ts#L13) |
| `moe.sable.room.cosmetics.color` | State | Namensfarbe pro Raum | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/types/matrix/room.ts#L18) |
| `moe.sable.room.cosmetics.font` | State | Schriftart pro Raum | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/types/matrix/room.ts#L19) |
| `moe.sable.room.cosmetics.pronouns` | State | Pronomen pro Raum | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/types/matrix/room.ts#L20) |
| `moe.sable.room.abbreviations` | State | Abkürzungen/Glossar im Raum | Legacy | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/types/matrix/room.ts#L21) |
| `page.codeberg.everypizza.room.banner` | State | Banner für Raum/Space (auch Commet) | aktiv | [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/types/matrix/room.ts#L22) |

#### Commet

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `chat.commet.calendar_event` | State | Kalendertermin | aktiv | [commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/widgets/calendar/lib/calendar.dart#L171) |
| `chat.commet.calendars` | State | Kalenderliste im Raum | aktiv | [commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/widgets/calendar/lib/calendar.dart#L185) |
| `chat.commet.calendar_create` | Timeline | Hinweis: Termin angelegt | aktiv | [commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/widgets/calendar/lib/calendar.dart#L226) |
| `chat.commet.petnames` | Globale Account-Data | Eigene Spitznamen | aktiv | [commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/components/petname/matrix_petname_component.dart#L5) |
| `chat.commet.sidebar_ordering` | Globale Account-Data | Reihenfolge der Seitenleiste | aktiv | [commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/components/sidebar_entries/matrix_sidebar_entries_component.dart#L118) |
| `chat.commet.favorite_stickers` | Globale Account-Data | Lieblingssticker | aktiv | [commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/components/gif/matrix_gif_component.dart#L65) |
| `chat.commet.recent_emoji` | Globale Account-Data | Zuletzt getippte Emojis | aktiv | [commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/components/emoticon_recent/matrix_recent_emoticon_component.dart#L27) |
| `chat.commet.recent_reaction_emoji` | Globale Account-Data | Zuletzt benutzte Reaktionen | aktiv | [commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/components/emoticon_recent/matrix_recent_emoticon_component.dart#L26) |

#### FluffyChat / Famedly Matrix Dart SDK

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `im.fluffychat.account_config` | Globale Account-Data | Konto-Einstellungen (z. B. Hintergrundbild) | aktiv | [fluffychat](https://github.com/krille-chan/fluffychat/blob/1c0108ce66fd075e4681ce94bd6f350c6a0a0ca8/lib/utils/account_config.dart#L9) |
| `im.fluffychat.account_bundles` | Globale Account-Data | Mehrere Konten bündeln (auch Commet) | aktiv | [fluffychat](https://github.com/krille-chan/fluffychat/blob/1c0108ce66fd075e4681ce94bd6f350c6a0a0ca8/lib/utils/account_bundles.dart#L51) |
| `com.famedly.marked_unread` | Raum-Account-Data | Unstable-Name von `m.marked_unread` | Legacy, noch in vielen Clients | [matrix-dart-sdk](https://github.com/famedly/matrix-dart-sdk/blob/88e9e8752530c27b1a83d519f7b9a2a958d07a2d/lib/src/utils/marked_unread.dart#L9) |
| `com.famedly.receipts_state` | Raum-Account-Data (abgeleitet, lokaler Speicher) | Zusammengefasste Lesebestätigungen | aktiv | [matrix-dart-sdk](https://github.com/famedly/matrix-dart-sdk/blob/88e9e8752530c27b1a83d519f7b9a2a958d07a2d/lib/src/models/receipts.dart#L201) |

#### Nheko (mtxclient)

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `im.nheko.hidden_events` | Raum-Account-Data/Globale Account-Data | Welche Eventtypen ausgeblendet werden | aktiv | [mtxclient](https://github.com/Nheko-Reborn/mtxclient/blob/f5766cb53c244a808b7e512c7b83b3942fb67834/lib/structs/events.cpp#L128) |
| `im.nheko.event_expiry` | Raum-Account-Data/Globale Account-Data | Eigene Nachrichten automatisch löschen | aktiv | [mtxclient](https://github.com/Nheko-Reborn/mtxclient/blob/f5766cb53c244a808b7e512c7b83b3942fb67834/lib/structs/events.cpp#L130) |
| `im.nheko.invite_permissions` | Globale Account-Data (abgeleitet) | Wer einladen darf | aktiv | [mtxclient](https://github.com/Nheko-Reborn/mtxclient/blob/f5766cb53c244a808b7e512c7b83b3942fb67834/lib/structs/events.cpp#L132) |

#### Twake Chat (Linagora)

Basiert auf FluffyChat-Code.

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `app.twake.chat.folders` | Globale Account-Data | Chat-Ordner | aktiv | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/data/datasource_impl/folders/folders_content.dart#L6) |
| `app.twake.chat.archived_rooms` | Globale Account-Data | Archivierte Chats | aktiv | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/data/archived_rooms/models/archived_rooms_content.dart#L7) |
| `app.twake.chat.deleted_chats` | Globale Account-Data | Gelöschte Chats | aktiv | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/utils/matrix_sdk_extensions/deleted_chat_extension.dart#L6) |
| `app.twake.chat.saved_messages` | Globale Account-Data | Gespeicherte Nachrichten | aktiv | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/data/saved_messages/models/saved_messages_content.dart#L24) |
| `app.twake.chat.auto_translate` | Globale Account-Data | Automatische Übersetzung | aktiv | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/data/translation/models/auto_translate_content.dart#L7) |
| `app.twake.chat.private_receipts` | Globale Account-Data | Private Lesebestätigungen | aktiv | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/data/private_receipts/models/private_receipts_content.dart#L4) |
| `app.twake.chat.room_notification_prefs` | Globale Account-Data | Zeitweise stumm u. a. | aktiv | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/data/room_notifications/datasources_impl/timed_mute_datasource_impl.dart#L8) |
| `app.twake.chat.thread_prefs` | Globale Account-Data | Thread-Einstellungen | aktiv | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/domain/model/thread/thread_prefs.dart#L8) |
| `app.twake.chat.thread_resolved` | State | Thread als erledigt markiert | aktiv | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/domain/model/thread/thread_resolved.dart#L3) |
| `app.twake.chat.scribe` | State | KI-Mitschrift im Raum erlaubt | aktiv | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/data/scribe/datasources_impl/scribe_room_source_impl.dart#L13) |
| `msc3588.stories.block-list` | Globale Account-Data | Story-Sperrliste (formal ohne Reverse-Domain) | Legacy | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/utils/matrix_sdk_extensions/client_stories_extension.dart#L12) |
| `org.matrix.msc4332.commands` | State | Bot-Befehlsliste (gelesen) | aktiv | [twake-on-matrix](https://github.com/linagora/twake-on-matrix/blob/5aaa82aba30384c6fddbd0ee4add447cb0c612fc/lib/data/assistant/datasources_impl/matrix_bot_command_source.dart#L9) |

#### Acter

Letzter Commit Oktober 2025. Vollständige Typdeklaration per `ruma_event`-Makro, deshalb ist die Art sicher.

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `global.acter.app_settings` | State | App-Funktionen pro Space | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/settings/space.rs#L72) |
| `global.acter.category` | State | Kategorien (State-Key) | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/common/categories.rs#L7) |
| `global.acter.user_app_settings` | Globale Account-Data | Nutzereinstellungen | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/settings/user.rs#L42) |
| `global.acter.bookmarks` | Globale Account-Data | Lesezeichen | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/bookmarks.rs#L5) |
| `global.acter.dev.news.update` | Timeline | Änderung an News/Boost | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/news.rs#L248) |
| `global.acter.dev.story` | Timeline | Story | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/stories.rs#L129) |
| `global.acter.dev.story.update` | Timeline | Story ändern | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/stories.rs#L139) |
| `global.acter.dev.pin` | Timeline | Pin/Link/Notiz | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/models.rs#L75) |
| `global.acter.dev.pin.update` | Timeline | Pin ändern | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/pins.rs#L36) |
| `global.acter.dev.calendar_event` | Timeline | Kalendertermin | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/calendar.rs#L182) |
| `global.acter.dev.calendar_event.update` | Timeline | Termin ändern | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/calendar.rs#L272) |
| `global.acter.dev.rsvp` | Timeline | Zu-/Absage | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/rsvp.rs#L40) |
| `global.acter.dev.tasklist` | Timeline | Aufgabenliste | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/models.rs#L63) |
| `global.acter.dev.tasklist.update` | Timeline | Liste ändern | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/tasks.rs#L91) |
| `global.acter.dev.task` | Timeline | Aufgabe | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/tasks.rs#L212) |
| `global.acter.dev.task.update` | Timeline | Aufgabe ändern | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/tasks.rs#L295) |
| `global.acter.dev.task.self_assign` | Timeline | Aufgabe übernehmen | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/tasks.rs#L458) |
| `global.acter.dev.task.self_unassign` | Timeline | Aufgabe abgeben | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/tasks.rs#L468) |
| `global.acter.dev.comment` | Timeline | Kommentar an Objekt | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/app/lib/features/notifications/types.dart#L14) |
| `global.acter.dev.comment.update` | Timeline | Kommentar ändern | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/comments.rs#L27) |
| `global.acter.dev.attachment` | Timeline | Anhang an Objekt | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/attachments.rs#L232) |
| `global.acter.dev.attachment.update` | Timeline | Anhang ändern | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/attachments.rs#L244) |
| `global.acter.dev.invite` | Timeline | Einladung zu Objekt | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/explicit_invites.rs#L11) |
| `global.acter.dev.read` | Timeline | Gelesen-Markierung an Objekt | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/read_receipt.rs#L10) |
| `global.acter.dev.subscribe` | Timeline | Objekt abonnieren | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/subscription.rs#L10) |
| `global.acter.dev.unsubscribe` | Timeline | Abo beenden | aktiv | [a3](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/subscription.rs#L20) |

#### Circles (FUTO)

Letzter Commit im GitHub-Repo Februar 2025; ob anderswo weiterentwickelt wird, wurde nicht geprüft.

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `org.futo.circles.config` | Globale Account-Data | Raumhierarchie v1 | Repo inaktiv/archiviert | [circles-ios](https://github.com/circles-project/circles-ios/blob/5aec0b5cdb379fe13113ec55f4475a020b9c1834/Circles/Models/CirclesConfigV1.swift#L11) |
| `org.futo.circles.config.v2` | Globale Account-Data | Raumhierarchie v2 | Repo inaktiv/archiviert | [circles-ios](https://github.com/circles-project/circles-ios/blob/5aec0b5cdb379fe13113ec55f4475a020b9c1834/Circles/Models/CirclesConfigV2.swift#L11) |
| `m.circle.filter` | Raum-Account-Data (abgeleitet) | Welche Timelines ein Kreis zeigt (`m.` ohne Spec) | Repo inaktiv/archiviert | [circles-android](https://github.com/circles-project/circles-android/blob/250f9e53382d20e266be6a3d865582b4f7704879/core/src/main/java/org/futo/circles/core/feature/circles/filter/CircleFilterAccountDataManager.kt#L50) |
| `m.room.media_backup` | Raum-Account-Data | Fotobackup-Einstellungen (`m.` ohne Spec) | Repo inaktiv/archiviert | [circles-android](https://github.com/circles-project/circles-android/blob/250f9e53382d20e266be6a3d865582b4f7704879/gallery/src/main/java/org/futo/circles/gallery/feature/backup/RoomAccountDataSource.kt#L78) |

#### Nordeck-Widgets: Meetings

Räume/Termine werden über Events gesteuert, die ein Bot ausführt. Deutsch­sprachig relevant (Umfeld öffentliche Verwaltung/openDesk, nicht geprüft).

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `net.nordeck.meetings.metadata` | State | Metadaten eines Termins (Kalender, Ersteller) | aktiv | [matrix-meetings](https://github.com/nordeck/matrix-meetings/blob/6642d2749a2632fa64a47dff85a380cf0598db8a/matrix-meetings-bot/src/model/StateEventName.ts#L34) |
| `net.nordeck.meetings.meeting.create` | Timeline | Bot-Befehl: Termin anlegen | aktiv | [matrix-meetings](https://github.com/nordeck/matrix-meetings/blob/6642d2749a2632fa64a47dff85a380cf0598db8a/matrix-meetings-bot/src/model/RoomEventName.ts#L24) |
| `net.nordeck.meetings.meeting.update` | Timeline | Termin ändern | aktiv | [matrix-meetings](https://github.com/nordeck/matrix-meetings/blob/6642d2749a2632fa64a47dff85a380cf0598db8a/matrix-meetings-bot/src/model/RoomEventName.ts#L26) |
| `net.nordeck.meetings.meeting.close` | Timeline | Termin schließen | aktiv | [matrix-meetings](https://github.com/nordeck/matrix-meetings/blob/6642d2749a2632fa64a47dff85a380cf0598db8a/matrix-meetings-bot/src/model/RoomEventName.ts#L28) |
| `net.nordeck.meetings.meeting.widgets.handle` | Timeline | Widgets hinzufügen/entfernen | aktiv | [matrix-meetings](https://github.com/nordeck/matrix-meetings/blob/6642d2749a2632fa64a47dff85a380cf0598db8a/matrix-meetings-bot/src/model/RoomEventName.ts#L31) |
| `net.nordeck.meetings.meeting.participants.handle` | Timeline | Teilnehmer ändern | aktiv | [matrix-meetings](https://github.com/nordeck/matrix-meetings/blob/6642d2749a2632fa64a47dff85a380cf0598db8a/matrix-meetings-bot/src/model/RoomEventName.ts#L30) |
| `net.nordeck.meetings.meeting.change.message_permissions` | Timeline | Schreibrechte ändern | aktiv | [matrix-meetings](https://github.com/nordeck/matrix-meetings/blob/6642d2749a2632fa64a47dff85a380cf0598db8a/matrix-meetings-bot/src/model/RoomEventName.ts#L27) |
| `net.nordeck.meetings.breakoutsessions.create` | Timeline | Gruppenräume anlegen | aktiv | [matrix-meetings](https://github.com/nordeck/matrix-meetings/blob/6642d2749a2632fa64a47dff85a380cf0598db8a/matrix-meetings-bot/src/model/RoomEventName.ts#L25) |
| `net.nordeck.meetings.sub_meetings.send_message` | Timeline | Nachricht an Gruppenräume | aktiv | [matrix-meetings](https://github.com/nordeck/matrix-meetings/blob/6642d2749a2632fa64a47dff85a380cf0598db8a/matrix-meetings-bot/src/model/RoomEventName.ts#L29) |

#### Nordeck-Widgets: Whiteboard, Umfrage, BarCamp

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `net.nordeck.whiteboard` | State | Whiteboard im Raum, verweist auf Dokument | aktiv | [matrix-neoboard](https://github.com/nordeck/matrix-neoboard/blob/da3554b8bd89f07feac7e566af7a8be4ad8c57c6/packages/react-sdk/src/model/whiteboard.ts#L21) |
| `net.nordeck.whiteboard.document.create` | Timeline | Dokument anlegen (Anker für Relationen) | aktiv | [matrix-neoboard](https://github.com/nordeck/matrix-neoboard/blob/da3554b8bd89f07feac7e566af7a8be4ad8c57c6/packages/react-sdk/src/model/documentCreate.ts#L18) |
| `net.nordeck.whiteboard.document.snapshot` | Timeline | CRDT-Schnappschuss (Kopf) | aktiv | [matrix-neoboard](https://github.com/nordeck/matrix-neoboard/blob/da3554b8bd89f07feac7e566af7a8be4ad8c57c6/packages/react-sdk/src/model/documentSnapshot.ts#L22) |
| `net.nordeck.whiteboard.document.chunk` | Timeline | Teilstück eines Schnappschusses | aktiv | [matrix-neoboard](https://github.com/nordeck/matrix-neoboard/blob/da3554b8bd89f07feac7e566af7a8be4ad8c57c6/packages/react-sdk/src/model/documentChunk.ts#L22) |
| `net.nordeck.whiteboard.sessions` | State | Aktive Sitzungen; wird durch MatrixRTC ersetzt | Legacy | [matrix-neoboard](https://github.com/nordeck/matrix-neoboard/blob/da3554b8bd89f07feac7e566af7a8be4ad8c57c6/packages/react-sdk/src/model/whiteboardSessions.ts#L22) |
| `net.nordeck.whiteboard.connection_signaling` | To-Device | WebRTC-Signalisierung | aktiv | [matrix-neoboard](https://github.com/nordeck/matrix-neoboard/blob/da3554b8bd89f07feac7e566af7a8be4ad8c57c6/packages/react-sdk/src/model/connectionSignaling.ts#L22) |
| `net.nordeck.poll` | State | Umfrage | aktiv | [matrix-poll](https://github.com/nordeck/matrix-poll/blob/d133d102faf5dc1e4de6e03b6164758fead5ba5b/src/model/IPoll.ts#L22) |
| `net.nordeck.poll.start` | Timeline | Start einer Abstimmung | aktiv | [matrix-poll](https://github.com/nordeck/matrix-poll/blob/d133d102faf5dc1e4de6e03b6164758fead5ba5b/src/model/pollStartEvent.ts#L17) |
| `net.nordeck.poll.vote` | Timeline | Stimme | aktiv | [matrix-poll](https://github.com/nordeck/matrix-poll/blob/d133d102faf5dc1e4de6e03b6164758fead5ba5b/src/model/IVote.ts#L21) |
| `net.nordeck.poll.group` | State | Gruppen/Fraktionen | aktiv | [matrix-poll](https://github.com/nordeck/matrix-poll/blob/d133d102faf5dc1e4de6e03b6164758fead5ba5b/src/model/IGroup.ts#L22) |
| `net.nordeck.poll.settings` | State | Umfrage-Einstellungen | aktiv | [matrix-poll](https://github.com/nordeck/matrix-poll/blob/d133d102faf5dc1e4de6e03b6164758fead5ba5b/src/model/IPollSettings.ts#L21) |
| `net.nordeck.barcamp.session_grid` | State | Sessionplan | aktiv | [matrix-barcamp](https://github.com/nordeck/matrix-barcamp/blob/e12def54c78547d0792d1551ac6bc478136903e7/src/lib/events/sessionGridEvent.ts#L22) |
| `net.nordeck.barcamp.topic` | State | Thema | aktiv | [matrix-barcamp](https://github.com/nordeck/matrix-barcamp/blob/e12def54c78547d0792d1551ac6bc478136903e7/src/lib/events/topicEvent.ts#L21) |
| `net.nordeck.barcamp.topic_submission` | Timeline | Themenvorschlag | aktiv | [matrix-barcamp](https://github.com/nordeck/matrix-barcamp/blob/e12def54c78547d0792d1551ac6bc478136903e7/src/lib/events/topicSubmissionEvent.ts#L22) |
| `net.nordeck.barcamp.linked_room` | State | Verknüpfter Session-Raum | aktiv | [matrix-barcamp](https://github.com/nordeck/matrix-barcamp/blob/e12def54c78547d0792d1551ac6bc478136903e7/src/lib/events/linkedRoomEvent.ts#L22) |

#### Third Room

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `org.matrix.msc3815.world` | State (auch Raumtyp) | 3D-Welt: Szene, Skript | Repo inaktiv/archiviert | [thirdroom](https://github.com/matrix-org/thirdroom/blob/01bc731b057bd2a0e01d2152ad4828c05f1f6302/src/ui/hooks/useRoomsOfType.ts#L17) |
| `org.matrix.msc3815.world.profile` | State | 3D-Avatar | Repo inaktiv/archiviert | [thirdroom](https://github.com/matrix-org/thirdroom/blob/01bc731b057bd2a0e01d2152ad4828c05f1f6302/src/ui/utils/matrixUtils.ts#L84) |
| `org.matrix.msc3815.world.home` | Globale Account-Data | Heimatwelt | Repo inaktiv/archiviert | [thirdroom](https://github.com/matrix-org/thirdroom/blob/01bc731b057bd2a0e01d2152ad4828c05f1f6302/src/ui/hooks/useHomeWorld.ts#L80) |
| `io.thirdroom.onboarding` | Globale Account-Data | Einführung gesehen | Repo inaktiv/archiviert | [thirdroom](https://github.com/matrix-org/thirdroom/blob/01bc731b057bd2a0e01d2152ad4828c05f1f6302/src/ui/hooks/useOnboarding.ts#L5) |

#### MindRoom (KI-Agenten in Matrix)

Sehr aktives Projekt mit dem größten eigenen Typensatz, den die Suche ergab. Auswahl; Quelle listet weitere (Desktop-Fernsteuerung, HTTP-über-Matrix).

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `io.mindroom.agent_call` | State | Sprachanruf eines Agenten | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L42) |
| `io.mindroom.active_runs` | State | Laufende Antworten eines Agenten | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L49) |
| `io.mindroom.background_jobs` | State | Hintergrundaufgaben eines Agenten | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L47) |
| `io.mindroom.server` | State | Zuständiger MindRoom-Server und Rolle | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L52) |
| `io.mindroom.accounts` | State | Liste vertrauenswürdiger Agentenkonten | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L57) |
| `io.mindroom.router` | State | Bindung des „Verwalters" im Raum | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L61) |
| `io.mindroom.auto_approve` | State | Zeitfenster für automatische Freigaben | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L54) |
| `io.mindroom.room_settings` | State | Einstellungen pro Raum (State-Key = Name) | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L74) |
| `io.mindroom.thread_mode` | State | Antworten in Threads oder nicht | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix_content_keys.py#L212) |
| `com.mindroom.thread.tags` | State | Schlagworte an Threads | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/thread_tags.py#L35) |
| `io.mindroom.thread.link` | State (abgeleitet) | Verknüpfung von Threads | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/thread_links.py#L28) |
| `io.mindroom.canvas_state` | State oder Timeline (ungeklärt) | Zustand einer Arbeitsfläche | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/custom_tools/chat_ui.py#L87) |
| `io.mindroom.tool_approval` | Timeline | Freigabeanfrage für Werkzeug | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/approval/manager.py#L94) |
| `io.mindroom.tool_approval_response` | Timeline | Antwort auf Freigabe | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/journal_ingress.py#L55) |
| `io.mindroom.workflow` | Ephemer | Live-Graph eines Workflows | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L63) |
| `io.mindroom.workflow_answer` | Timeline | Antwort auf Workflow-Frage | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L69) |
| `io.mindroom.workflow_control` | Timeline | Workflow steuern | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L72) |
| `io.mindroom.http.request` | To-Device | HTTP über Olm-verschlüsselte To-Device-Nachrichten | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/http_protocol.py#L74) |
| `io.mindroom.http.response` | To-Device | Antwort dazu | aktiv | [mindroom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/http_protocol.py#L75) |

#### Bots

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `cc.etke.baibot.global_config` | Globale Account-Data | baibot (KI-Bot): globale Konfiguration | aktiv | [baibot](https://github.com/etkecc/baibot/blob/260d56984b251288d1ff83143286eebb5e410a75/src/entity/globalconfig/entity.rs#L14) |
| `cc.etke.baibot.room_config` | Raum-Account-Data | baibot: Konfiguration pro Raum | aktiv | [baibot](https://github.com/etkecc/baibot/blob/260d56984b251288d1ff83143286eebb5e410a75/src/entity/roomconfig/entity/mod.rs#L27) |
| `cc.etke.baibot.catch_up_marker` | Globale Account-Data | baibot: Nachhol-Marke | aktiv | [baibot](https://github.com/etkecc/baibot/blob/260d56984b251288d1ff83143286eebb5e410a75/src/entity/catch_up_marker/entity.rs#L9) |
| `cc.etke.honoroit.config` | Globale Account-Data | Honoroit (Helpdesk): Konfiguration | aktiv | [honoroit](https://github.com/etkecc/honoroit/blob/b35ea05f01faab4cc351fdce8411211f623ae665/internal/matrix/config/manager.go#L12) |
| `cc.etke.honoroit.mapping.` | Globale Account-Data | Honoroit: Raum ↔ Thread (Präfix) | aktiv | [honoroit](https://github.com/etkecc/honoroit/blob/b35ea05f01faab4cc351fdce8411211f623ae665/internal/matrix/mappings.go#L13) |
| `cc.etke.postmoogle.config` | Globale Account-Data | Postmoogle (E-Mail): Konfiguration | aktiv | [postmoogle](https://github.com/etkecc/postmoogle/blob/11556d905a0d77c6ab704b6957a7970cad1b2f21/internal/bot/config/bot.go#L12) |
| `cc.etke.postmoogle.settings` | Raum-Account-Data | Postmoogle: Postfach des Raums | aktiv | [postmoogle](https://github.com/etkecc/postmoogle/blob/11556d905a0d77c6ab704b6957a7970cad1b2f21/internal/bot/config/room.go#L14) |
| `cc.etke.postmoogle.mailqueue` | Globale Account-Data | Postmoogle: Warteschlange | aktiv | [postmoogle](https://github.com/etkecc/postmoogle/blob/11556d905a0d77c6ab704b6957a7970cad1b2f21/internal/bot/queue/manager.go#L15) |
| `cc.etke.postmoogle.banlist` | Globale Account-Data | Postmoogle: Sperrliste | aktiv | [postmoogle](https://github.com/etkecc/postmoogle/blob/11556d905a0d77c6ab704b6957a7970cad1b2f21/internal/bot/config/lists.go#L13) |
| `cc.etke.postmoogle.greylist` | Globale Account-Data | Postmoogle: Graylist | aktiv | [postmoogle](https://github.com/etkecc/postmoogle/blob/11556d905a0d77c6ab704b6957a7970cad1b2f21/internal/bot/config/lists.go#L14) |
| `xyz.maubot.rss` | State | maubot-RSS: nur als Schlüssel in den Power-Levels benutzt | aktiv | [rss](https://github.com/maubot/rss/blob/66d5b4fb75f101ba461bed878072932ed8450980/rss/bot.py#L48) |
| `org.matrix.confbot.locator` | State | Conference-Bot (FOSDEM): Zweck eines Raums | aktiv | [conference-bot](https://github.com/matrix-org/conference-bot/blob/d654d56f70af6e2eeb0fe57a62f707cfedb78e03/src/models/room_kinds.ts#L66) |
| `org.matrix.confbot.person.v2` | State | Conference-Bot: Person ↔ Rolle | aktiv | [conference-bot](https://github.com/matrix-org/conference-bot/blob/d654d56f70af6e2eeb0fe57a62f707cfedb78e03/src/models/room_state.ts#L44) |
| `org.matrix.confbot.subspace` | State | Conference-Bot: Unter-Space | aktiv | [conference-bot](https://github.com/matrix-org/conference-bot/blob/d654d56f70af6e2eeb0fe57a62f707cfedb78e03/src/models/room_state.ts#L30) |
| `org.matrix.confbot.managed_alias` | State | Conference-Bot: verwalteter Alias | aktiv | [conference-bot](https://github.com/matrix-org/conference-bot/blob/d654d56f70af6e2eeb0fe57a62f707cfedb78e03/src/utils/aliases.ts#L118) |
| `org.matrix.confbot.scheduler_info` | Globale Account-Data | Conference-Bot: Zeitplan-Zustand | aktiv | [conference-bot](https://github.com/matrix-org/conference-bot/blob/d654d56f70af6e2eeb0fe57a62f707cfedb78e03/src/Scheduler.ts#L39) |
| `io.t2bot.stickers.metadata` | State | Dimension: Stickerpack-Kopf | Repo inaktiv/archiviert | [matrix-dimension](https://github.com/turt2live/matrix-dimension/blob/2f9f848fb082af2eb717c7efe52807d99acbd51a/src/matrix/MatrixStickerBot.ts#L47) |
| `io.t2bot.stickers.sticker` | State | Dimension: einzelner Sticker | Repo inaktiv/archiviert | [matrix-dimension](https://github.com/turt2live/matrix-dimension/blob/2f9f848fb082af2eb717c7efe52807d99acbd51a/src/matrix/MatrixStickerBot.ts#L108) |

#### Kleinere Anwendungen und Server-Module

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `com.danilafe.highlight` | Timeline | Matrix Highlight: Webseiten-Markierung | Repo inaktiv/archiviert | [matrix-highlight](https://github.com/DanilaFe/matrix-highlight/blob/feccbad1788ec71a643b3e1b03478c773b309f83/src/common/model/matrix.ts#L3) |
| `com.danilafe.highlight_edit` | Timeline | Matrix Highlight: Markierung ändern | Repo inaktiv/archiviert | [matrix-highlight](https://github.com/DanilaFe/matrix-highlight/blob/feccbad1788ec71a643b3e1b03478c773b309f83/src/common/model/matrix.ts#L4) |
| `org.decentraland.friendship` | State | Decentraland: Freundschaftsstatus | Repo inaktiv/archiviert | [matrix-client](https://github.com/decentraland/matrix-client/blob/bd2b2d25d3ae6dc121a3d63db3fb52d9b52b2f4f/src/FriendsManagementClient.ts#L18) |
| `com.github.TheBoard.object` | Timeline (abgeleitet) | TheBoard: Zeichenobjekt (Vorgänger `p.whiteboard.object`) | Repo inaktiv/archiviert | [TheBoard](https://github.com/toger5/TheBoard/blob/f306098f0c8e32beef3b918494a5ac5be76a6142/src/backend/board-event-consts.js#L1) |
| `de.gematik.msc4431.room.name.private` | Raum-Account-Data | SchildiChat Next: privater Raumname | aktiv | [schildichat-android-next](https://github.com/SchildiChat/schildichat-android-next/blob/0d2b45b1655440707c14408e9e3a623a0dac4b7a/schildi/matrixcore/src/main/kotlin/chat/schildi/matrixsdk/PersonalRoomNameOverrides.kt#L5) |
| `im.vector.room.access_rules` | State | Tchap (franz. Behörden): Zugang für Externe | aktiv | [tchap-android](https://github.com/tchapgouv/tchap-android/blob/b559cadea78cb3d4d8b2de155f2e1d863707c123/matrix-sdk-android/src/main/java/fr/gouv/tchap/android/sdk/api/session/events/model/TchapEventType.kt#L25) |
| `org.matrix.room.frozen` | State | Synapse-Modul: Raum eingefroren | Repo inaktiv/archiviert | [synapse-freeze-room](https://github.com/matrix-org/synapse-freeze-room/blob/f5e614a68ea223263e1adf42c8b78dabaa379814/freeze_room/__init__.py#L29) |
| `com.devture.matrix.corporal.avatar_source_uri_hashes` | Globale Account-Data | matrix-corporal: Avatar-Abgleich | Repo inaktiv/archiviert | [matrix-corporal](https://github.com/devture/matrix-corporal/blob/cda0c430124b7d89087f5d2a7a305587075eb65f/corporal/connector/api.go#L17) |
| `org.matrix.dummy_event` | Timeline | Synapse: DAG-Enden zusammenführen | aktiv | [synapse](https://github.com/element-hq/synapse/blob/80a1f44c296b8d40f6be8af9283040766ac4d0a5/synapse/api/constants.py#L175) |
| `io.element.synapse.admin_client_config` | Globale Account-Data | Synapse: Admin-Ansicht (z. B. soft-failed Events) | aktiv | [synapse](https://github.com/element-hq/synapse/blob/80a1f44c296b8d40f6be8af9283040766ac4d0a5/synapse/api/constants.py#L365) |

#### Unstable-MSC-Typen in Bibliotheken (Polls, Standort, Sticker, Extensible Events)

| Event-Typ | Art | Zweck | Status | Quelle |
|---|---|---|---|---|
| `org.matrix.msc3381.poll.start` | Timeline | Umfrage starten | aktiv, sehr verbreitet | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L164) |
| `org.matrix.msc3381.poll.response` | Timeline | Stimme | aktiv, sehr verbreitet | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L169) |
| `org.matrix.msc3381.poll.end` | Timeline | Umfrage beenden | aktiv, sehr verbreitet | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L174) |
| `org.matrix.msc3672.beacon_info` | State | Live-Standort: Freigabe | aktiv | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/beacon_info.rs#L17) |
| `org.matrix.msc3672.beacon` | Timeline | Live-Standort: Positionsupdate | aktiv | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L177) |
| `im.ponies.room_emotes` | State | Sticker-/Emoji-Pack im Raum; stabil `m.room.image_pack` seit v1.19 | aktiv, Migration | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L207) |
| `im.ponies.emote_rooms` | Globale Account-Data | Aktivierte Packs; stabil `m.image_pack.rooms` | aktiv, Migration | [go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L290) |
| `im.ponies.user_emotes` | Globale Account-Data | Persönliches Pack | aktiv | [cinny](https://github.com/cinnyapp/cinny/blob/dc2824c06a51862bf8f883293c1ed72396088e0f/src/types/matrix/accountData.ts#L19) |
| `org.matrix.msc1763.retention` | State | Aufbewahrungsdauer | aktiv | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L226) |
| `m.room.retention` | State | Aufbewahrungsdauer; stabiler Name schon genutzt, nicht in Spec | aktiv | [synapse](https://github.com/element-hq/synapse/blob/80a1f44c296b8d40f6be8af9283040766ac4d0a5/synapse/api/constants.py#L173) |
| `org.matrix.msc4334.room.language` | State | Sprache des Raums | aktiv (experimentell) | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L218) |
| `org.matrix.msc4471.stream.subscribe` | To-Device | Streaming: abonnieren | aktiv (experimentell) | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/stream/subscribe.rs#L15) |
| `org.matrix.msc4471.stream.update` | To-Device | Streaming: Teilstück | aktiv (experimentell) | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/stream/update.rs#L19) |
| `org.matrix.msc4471.stream.cancel` | To-Device | Streaming: abbrechen | aktiv (experimentell) | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/stream/cancel.rs#L17) |
| `org.matrix.msc1767.message` | Timeline | Extensible Events: Textnachricht als eigener Typ | aktiv (experimentell) | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L159) |
| `org.matrix.msc3245.voice.v2` | Timeline | Extensible Events: Sprachnachricht als eigener Typ | aktiv (experimentell) | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L188) |
| `dm.filament.do_not_disturb` | Globale Account-Data | Nicht stören | aktiv (experimentell) | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L72) |
| `org.continuwuity.presence_v2.msc4495.room.presence_sharing` | State | Präsenz im Raum teilen | aktiv (experimentell) | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L233) |
| `org.matrix.msc4380.invite_permission_config` | Globale Account-Data | Einladungen blockieren; stabil `m.invite_permission_config` | Legacy | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/invite_permission_config.rs#L74) |
| `org.matrix.msc4155.invite_permission_config` | Globale Account-Data | Einladungsfilter | aktiv | [synapse](https://github.com/element-hq/synapse/blob/80a1f44c296b8d40f6be8af9283040766ac4d0a5/synapse/api/constants.py#L359) |
| `io.element.msc4278.media_preview_config` | Globale Account-Data und Raum-Account-Data | Medienvorschau; stabil `m.media_preview_config` | Legacy, noch genutzt | [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L87) |
| `io.element.msc4268.room_key_bundle` | To-Device | Schlüsselbündel für alten Verlauf; stabil `m.room_key_bundle` | Legacy | [matrix-rust-sdk](https://github.com/matrix-org/matrix-rust-sdk/blob/760b18645c2f97d95d2c878ecf7e2cdea8ce04bc/crates/matrix-sdk-crypto/src/types/events/room_key_bundle.rs#L38) |
| `org.matrix.msc4284.policy` | State | Policy-Server; stabil `m.room.policy` | Legacy | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L208) |
| `org.matrix.msc2716.marker` | Timeline | Verlaufsimport | Legacy | [matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L289) |


**Besonders ergiebige Einzelquellen**
- mautrix-go `event/type.go` listet Typen samt Art, auch Fremdtypen wie `im.ponies.*` und `org.matrix.mjolnir.*` — [mautrix-go](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L217)
- Element Web deklariert seine Nicht-Spec-Typen gesammelt und kommentiert `m.room.plumbing`/`m.room.bot.options` als „unspecced" — [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/@types/matrix-js-sdk.d.ts#L48)
- Hookshot führt pro Verbindung `CanonicalEventType` und `LegacyEventType`; ein Beispiel dafür, wie eine Umbenennung alte Räume weiter unterstützt — [GithubRepo.ts](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/GithubRepo.ts#L577)
- Das untersuchte Sable-Repo ist „no longer actively maintained", Nachfolger ist Sable v2 — [README](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/README.md#L4); Beepers ai-bridge ist „no longer supported" — [README](https://github.com/beeper/ai-bridge/blob/d797acca2dabada715dcd9346078f7be33553b3a/README.md#L4)

**Fallen: sehen aus wie Event-Typen, sind aber keine**
- Nachrichtentypen (`msgtype` in `m.room.message`): `io.element.effect.*`, `nic.custom.confetti`, `nic.custom.fireworks` — [mtxclient](https://github.com/Nheko-Reborn/mtxclient/blob/f5766cb53c244a808b7e512c7b83b3942fb67834/lib/structs/events.cpp#L311)
- Rein lokale Kennungen: `im.vector.fake.*` sind Element-interne Listen-Tags — [element-web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/stores/room-list-v3/skip-list/tag.ts#L17)
- Raumtypen im `m.room.create`-Feld `type`: z. B. `chat.commet.calendar` — [Commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/matrix_client.dart#L486); ebenso `pl.chrome.forum`, `org.matrix.msc3417.call`, `io.element.video`
- State-Keys: `org.jobmachine.communitybot.event` ist ein State-Key, kein Typ — [communitybot](https://github.com/williamkray/maubot-communitybot/blob/59ac1f15aaaff3444f54e42624568a615d2ffbeb/community/bot.py#L3617)
- Felder im Event-Inhalt: u. a. `com.beeper.per_message_profile`, `com.beeper.linkpreviews`, `page.codeberg.everypizza.msc4193.spoiler`, die meisten `fi.mau.<netzwerk>.*`, `xyz.maubot.*` (außer dem Power-Level-Schlüssel `xyz.maubot.rss`). (Eigene Auswertung derselben Repos)

### Inferences
- Große Projekte trennen sauber: Konfiguration als State, private Einstellungen als Account-Data, Inhalte als Timeline. Acter ist das vollständigste Beispiel einer Fachanwendung (Termine, Aufgaben, Zusagen, Kommentare), Nordeck Meetings das Beispiel für „Events als Befehle an einen Bot".
- KI-Agenten sind 2026 ein neuer Treiber für Custom-Typen: MindRoom hat den größten projekteigenen Satz im Bestand, dazu kommen baibot, Beeper-Streaming und MSC4471.
- Mehrere Projekte nutzen `m.`-Namen ohne Spec-Grundlage (`m.widgets`, `m.accepted_terms`, `m.circle.filter`, `m.room.media_backup`). Das ist beobachtete Praxis, kein Vorbild.

### Gaps
- **Prinzipiell unvollständig:** Jeder kann beliebige Typen senden; geschlossene Apps, private Bots und interne Firmen-Widgets sind unsichtbar. Es wurde keine Verbreitung im echten Netz gemessen.
- **Nicht geprüft:** Codeberg (blockierte Anfragen mit HTTP 429), die meisten GitLab-Projekte außer Trixnity und Fractal, Sable v2, Extera, Cactus Comments, Populus, KB1RD State-Notes, proprietäre Clients (Beeper Desktop/Mobile, BwMessenger, TI-Messenger), Mastodon-/Forum-artige Projekte.
- Dynamisch zusammengesetzte Typnamen und Namen ohne Punkt-Schema findet die Suche nicht. Bei MindRoom ist nur eine Auswahl gelistet; `io.mindroom.canvas_state` ist hinsichtlich der Art ungeklärt.
- Maubot: Nur die offiziellen Plugins im GitHub-Namespace `maubot` und zwei Community-Plugins geprüft; dort fanden sich fast nur Inhaltsfelder.
- Tchaps `im.vector.room.access_rules` ist belegt, die heutige serverseitige Nutzung nicht geprüft.

## 2. Welche Unstable-MSC-Typen sind breit im Einsatz?

### Takeaway
Am weitesten verbreitet sind Polls (`org.matrix.msc3381.*`), MatrixRTC (`org.matrix.msc3401.call.member`, `org.matrix.msc4075.*`, `org.matrix.msc4143.*`) und Sticker-/Emoji-Packs (`im.ponies.*`). Neu 2026: Image-Packs sind seit Spec v1.19 und MatrixRTC seit v1.20 stabil; Polls sind angenommen, aber noch nicht im Spec-Text.

### Cited Findings
- **Image-Packs:** Spec v1.19 (08.07.2026) ergänzt `m.room.image_pack` und `m.image_pack.rooms` — [Changelog v1.19](https://github.com/matrix-org/matrix-spec/blob/a54c00c461d4d116d1e09355b7d37e7fef2d03c2/content/changelog/v1.19.md#L23). gomuks verarbeitet alten und neuen Namen nebeneinander — [gomuks](https://github.com/gomuks/gomuks/blob/518087a6d31d7f27e84425650012b4704a3551e0/web/src/api/client.ts#L678). Für `im.ponies.user_emotes` wurde im v1.19-Eintrag kein Gegenstück genannt.
- **MatrixRTC:** Spec v1.20 (17.12.2026) ergänzt `m.rtc.slot` (State), `m.rtc.member` (Message-Event) und `m.rtc.encryption_key` (To-Device) gemäß MSC4143 — [Changelog v1.20](https://github.com/matrix-org/matrix-spec/blob/a54c00c461d4d116d1e09355b7d37e7fef2d03c2/content/changelog/v1.20.md#L36). matrix-js-sdk führt stabile und unstable Namen parallel — [event.ts](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L179) und bezeichnet `io.element.call.encryption_keys` als legacy — [ToDeviceKeyTransport](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/matrixrtc/ToDeviceKeyTransport.ts#L102)
- **Klingeln/Ablehnen** (`org.matrix.msc4075.rtc.notification`, `org.matrix.msc4310.rtc.decline`) sind im Spec-Repo nicht enthalten, also weiter unstable. (Suche im Spec-Repo, Commit `a54c00c461`)
- **Polls:** MSC3381 liegt im Hauptzweig der Proposals, ist also angenommen — [MSC3381](https://github.com/matrix-org/matrix-spec-proposals/blob/e0a9359671ada422a37fd73515dd3c76800e80cf/proposals/3381-polls.md); `m.poll.start` kommt im Spec-Repo nicht vor. In der Praxis wird überwiegend `org.matrix.msc3381.poll.*` verwendet (21 Projekte im Bestand, siehe Abschnitt 3).
- **Live-Standort:** `org.matrix.msc3672.beacon_info` (State) und `.beacon` (Timeline) in 7 bzw. 8 Projekten; der zugehörige MSC ist nicht im Hauptzweig der Proposals — [Proposals-Verzeichnis](https://github.com/matrix-org/matrix-spec-proposals/tree/e0a9359671ada422a37fd73515dd3c76800e80cf/proposals)
- **Sprachnachrichten** laufen meist nicht als eigener Typ, sondern als `m.room.message` (`m.audio`) mit dem Feld `org.matrix.msc3245.voice` (22 Projekte im Bestand). Den eigenen Typ `org.matrix.msc3245.voice.v2` fanden wir nur in ruma und Sable — [ruma](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L188)
- **Threads** sind keine Event-Typen, sondern Relationen (`io.element.thread` war der Unstable-Name von `m.thread`). **Sticker** nutzen den Spec-Typ `m.sticker`; custom sind nur die Packs. **Reaktionen** nutzen `m.reaction`; Erweiterungen wie `com.beeper.reaction.shortcode` sind Inhaltsfelder.
- **Widgets:** `im.vector.modular.widgets` ist der praktisch genutzte Name (25 Projekte); weder dieser noch `m.widget` steht im Spec-Repo.
- **Raum-Banner, Personas, Bot-Befehle** sind junge Unstable-Typen mit zwei bis drei Nutzern: `page.codeberg.everypizza.room.banner`, `fi.mau.msc4461.per_message_profiles.v3` — [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/unstable/prefixes/sable/accountdata.ts#L17), `org.matrix.msc4391.command_description`

### Inferences
- Unstable-Namen leben nach der Standardisierung Jahre weiter, weil alte Räume und Clients sie enthalten. Neue Anwendungen sollten stabile Namen schreiben und alte zusätzlich lesen.
- Für RTC ist 2027 eine Übergangszeit zu erwarten: Die Spec ist erst 13 Tage alt, `org.matrix.msc3401.call.member` hat noch die breiteste Unterstützung.

### Gaps
- Kein Nachweis, welche Clients die stabilen Namen in ausgelieferten Versionen bereits **senden**.
- Der genaue Diskussionsstand der nicht angenommenen MSCs wurde nicht einzeln geprüft.

## 3. Welche Typen sind De-facto-Standards?

### Takeaway
Klare De-facto-Standards über Organisationsgrenzen hinweg: Widgets, Anruf-Mitgliedschaft, Polls, `im.ponies.*`, Bridge-Info und `io.element.recent_emoji`. Rein anwendungsfachliche Typen (Aufgaben, Kalender, Whiteboards) hat bisher kein zweites unabhängiges Projekt übernommen, soweit im Bestand erkennbar.

### Cited Findings
Gezählt sind Projekte, in deren Nicht-Test-Code die Zeichenkette vorkommt (Forks und Alt-Repos so weit wie möglich entfernt). Vorkommen heißt nicht zwingend „sendet"; SDK und zugehöriger Client zählen einzeln, mautrix-Bridges teilen sich eine Bibliothek. (Eigene Auswertung; Belegzeilen je Typ in Abschnitt 1)

| Typ | Projekte | Beispiele | Einordnung |
|---|---|---|---|
| `im.vector.modular.widgets` | 25 | Element, Cinny, Commet, NeoChat, Hookshot, Rocket.Chat, Nordeck | De-facto-Standard, nie in der Spec |
| `org.matrix.msc3401.call.member` | 24 | Element Call, Cinny, Commet, FluffyChat, NeoChat, Rocket.Chat | wird durch `m.rtc.member` abgelöst |
| `org.matrix.msc3381.poll.start` | 21 | Element, FluffyChat, NeoChat, gomuks, WhatsApp-/Signal-/Telegram-Bridge | faktischer Umfrage-Standard |
| `im.ponies.room_emotes` | 17 | Cinny, FluffyChat, Nheko, NeoChat, gomuks, Commet, OOYE | jetzt `m.room.image_pack` |
| `org.matrix.msc4075.rtc.notification` | 16 | Element X, FluffyChat, gomuks, Rocket.Chat | Klingel-Standard, unstable |
| `io.element.call.encryption_keys` | 11 | Element, FluffyChat, Commet, Trixnity | Übergang |
| `im.ponies.emote_rooms` / `user_emotes` | 10 / 9 | wie oben | Übergang / weiter unstable |
| `m.bridge` / `uk.half-shot.bridge` | je 9 | mautrix, Element Web, appservice-bridge, OOYE | faktischer Bridge-Standard, nicht in der Spec |
| `m.room.retention` | 9 | Synapse, Element, Twake | verbreitet, nicht in der Spec |
| `org.matrix.msc4143.rtc.member` / `.slot` | 9 / 8 | Element, Cinny, Rocket.Chat, NeoBoard | jetzt `m.rtc.*` |
| `io.element.recent_emoji` | 8 | Element, Cinny, gomuks, Robrix | jetzt `m.recent_emoji` |
| `io.element.call.reaction` | 7 | Element Call, Cinny, FluffyChat, Rocket.Chat | De-facto-Typ |
| `org.matrix.msc3230.space_order` | 7 | Element, gomuks, SchildiChat Next | De-facto, unstable |
| `io.element.functional_members` | 6 | Element, mautrix-go, appservice-irc, ruma | De-facto-Typ für Bots |
| `io.element.widgets.layout` | 6 | Element, Commet, Nordeck, Conference-Bot | De-facto-Typ |
| `org.matrix.mjolnir.rule.*` | 5–6 | Mjolnir, Draupnir, Element Web, mautrix-go | Legacy, heute `m.policy.rule.*` |

- Kleinere Übernahmen zwischen Projekten: `in.cinny.room.power_level_tags` in Cinny und Sable — [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/types/matrix/room.ts#L16); `im.fluffychat.account_bundles` in FluffyChat und Commet — [Commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/components/account_switch_prefix/matrix_account_switch_prefix.dart#L13); Elements `im.vector.setting.override_colors` in Commet — [Commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/commet/lib/client/matrix/components/user_color/matrix_user_color_component.dart#L10)
- NeoBoard ersetzt seinen eigenen Sitzungs-State-Typ durch MatrixRTC, ein Beispiel für den Umstieg von einem Eigentyp auf einen gemeinsamen Mechanismus — [NeoBoard-Doku](https://github.com/nordeck/matrix-neoboard/blob/da3554b8bd89f07feac7e566af7a8be4ad8c57c6/docs/model/matrix-rtc-events.md#L9)

### Inferences
- Übernommen werden vor allem Typen, die (a) in Element oder einer verbreiteten Bibliothek stecken und (b) eine Client-Grundfunktion abdecken. Fachliche Typen bleiben projektlokal; Interoperabilität entsteht dort nicht von selbst.
- Wer eine eigene Anwendung baut, sollte zuerst Widgets, Polls, Packs, RTC, Bridge-Info und `functional_members` wiederverwenden und nur den fachlichen Rest selbst benennen.

### Gaps
- Die Zahlen gelten nur für den geprüften Bestand und sind kein Marktanteil. Forks (Cinny → Sable, FluffyChat → Twake) sind nicht vollständig herausgerechnet.
