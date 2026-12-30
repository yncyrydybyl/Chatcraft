# Matrix erfindet Events, niemand führt Buch

**Nein, ein Verzeichnis aller in Matrix verwendeten Custom Events gibt es nicht, und ein vollständiges kann es nicht geben.** Die Matrix Foundation schrieb im Juli 2026, dass noch nicht einmal ein Vorschlag (MSC) für ein Event-Register existiert ([TWIM, 31.07.2026](https://www.matrix.org/blog/2026/07/31/this-week-in-matrix-2026-07-31/)). Der Rahmenvorschlag, der Register überhaupt erst ermöglichen sollte, liegt seit August 2026 auf Eis ([MSC4518](https://github.com/matrix-org/matrix-spec-proposals/pull/4518)). Die einzige gefundene öffentliche Seite mit diesem Zweck, [matrix.directory](https://matrix.directory/), enthält sechs echte Custom-Typen und ruht seit Juli 2023. Für diesen Bericht wurden deshalb rund 170 öffentliche Repositories durchsucht: Sie ergaben **292 Event-Typen aus rund 50 Projekten**. Quer durch Projekte verbreitet sind darunter vor allem Client-Grundfunktionen wie Widgets, Anrufe, Umfragen und Sticker-Packs; für Whiteboards, Aufgaben oder Kalender fand sich kein Typ, den mehrere unabhängige Projekte teilen. Bei Namen gilt: umgekehrter Domainname wie `com.example.game.move`, niemals `m.`. Für eigene Anwendungen heißt das: vorhandene Typen für Grundfunktionen übernehmen, den fachlichen Rest selbst benennen und das Schema veröffentlichen.

## Ein offizielles Register ist im August 2026 vorerst gescheitert

Die Idee ist alt. Schon 2023 wollte Travis Ralston vom Spec Core Team einen anderen Vorschlag zurückstellen, bis es ein formales „event registry“ gibt ([MSC3935](https://github.com/matrix-org/matrix-spec-proposals/pull/3935)). Im Juli 2026 legte er mit MSC4518 einen Rahmen für Register vor und nannte Event-Typen als erstes Beispiel. **Am 26. August 2026 wurde die Annahme abgebrochen**: Der Vorschlag sei für Matrix 2.0 nicht nötig und müsse weiter durchdacht werden ([MSC4518](https://github.com/matrix-org/matrix-spec-proposals/pull/4518)). Auch das zuerst geplante Register, eines für RTC-Transporte, wurde fallen gelassen ([MSC4519](https://github.com/matrix-org/matrix-spec-proposals/pull/4519)). Kurzfristig ist daher kein offizielles Event-Register zu erwarten. Selbst dieses würde nicht registrierte Typen weiter erlauben ([Vorschlagstext](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/refs/pull/4518/head/proposals/4518-registries.md)).

Stattdessen existieren Teillisten, die jeweils nur einen Ausschnitt zeigen:

| Quelle | Inhalt | Eignung |
|---|---|---|
| [matrix.directory](https://github.com/BramvdnHeuvel/Matrix-Events-Directory) | 10 Typen als JSON, davon 6 Custom; letzter Commit 02.07.2023 | Gutes Datenformat, kaum Inhalt |
| [unofficial-matrix-spec](https://github.com/LorenDB/unofficial-matrix-spec) | Bei Event-Typen: „None documented yet“; archiviert 2023 | Praktisch leer |
| [mautrix-go `type.go`](https://github.com/mautrix/go/blob/main/event/type.go) | 98 Kennungen, 28 davon ohne `m.` | Beste Einzelliste für echte Herstellertypen |
| [ruma `enums.rs`](https://github.com/ruma/ruma/blob/main/crates/ruma-events/src/enums.rs) | 97 Kennungen, 34 ohne `m.` | Vor allem vorläufige MSC-Namen |
| [matrix-js-sdk `event.ts`](https://github.com/matrix-org/matrix-js-sdk/blob/develop/src/@types/event.ts) | 89 Kennungen, 33 ohne `m.` | MSC- und Element-Typen |
| [Spec-Schemas](https://github.com/matrix-org/matrix-spec/tree/main/data/event-schemas/schema) | etwa 71 `m.*`-Typen | Vollständig für die Spec, keine Fremdtypen |

Die Zahlen sind eigene, näherungsweise Zählungen vom 30. Dezember 2026.

Die Lücke hat strukturelle Gründe. Die Spec erlaubt ausdrücklich, neue Typen nach Belieben zu erfinden ([Client-Server API](https://spec.matrix.org/latest/client-server-api/#types-of-room-events)). In verschlüsselten Räumen steht außen nur `m.room.encrypted`; der echte Typ einer Nachricht liegt im Chiffrat ([Client-Server API](https://spec.matrix.org/latest/client-server-api/#mmegolmv1aes-sha2)). Der Betreiber von matrix.directory nennt eine vollständige Liste selbst „practically unfeasible“ ([README](https://github.com/BramvdnHeuvel/Matrix-Events-Directory)). Wer ein besseres Verzeichnis bauen will, kombiniert SDK-Dateien, angenommene und offene MSCs, Codesuche und Herstellerdokumentation. Das belegt allerdings nur, dass ein Typ im Code vorkommt, nicht dass er gesendet wird.

## 292 Typen zeigen, wofür Projekte Custom Events nutzen

Der eigene Bestand widerlegt die naheliegende Vorstellung, Custom Events seien vor allem besondere Nachrichten. **105 Typen sind State-Events** (Raumzustand), **98 Account-Data** (private Nutzereinstellungen), nur 73 sind Timeline-Events und 14 To-Device-Nachrichten; bei zweien ist die Art ungeklärt oder ein Sonderfall. Meist speichern Projekte also Konfiguration. Knapp ein Viertel der Einträge gilt als Legacy oder stammt aus inaktiven Projekten.

| Projekt | Beispiele | Zweck |
|---|---|---|
| [Element Web](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/stores/widgets/types.ts#L46) | `io.element.widgets.layout`, `im.vector.web.settings` | Widget-Anordnung, Einstellungen |
| [Beeper / mautrix](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L217) | `com.beeper.room_features`, `com.beeper.message_send_status` | Fähigkeiten und Zustellstatus von Bridges |
| [Hookshot](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/FeedConnection.ts#L60) | `uk.half-shot.matrix-hookshot.feed`, `….github.repository` | Verbindungen zu GitHub, Jira, Feeds |
| [Mjolnir](https://github.com/matrix-org/mjolnir/blob/a73aa9bd73d00ca3786a6fa6c2c0390f35be7179/src/ProtectedRoomsConfig.ts#L22) | `org.matrix.mjolnir.protected_rooms` | Moderation |
| [Cinny](https://github.com/cinnyapp/cinny/blob/dc2824c06a51862bf8f883293c1ed72396088e0f/src/types/matrix/room.ts#L53) | `in.cinny.room.power_level_tags` | Rollennamen und Farben |
| [Commet](https://github.com/commetchat/commet/blob/bc7ba072de1a450bd36a4d033284ee3dd8fb795b/widgets/calendar/lib/calendar.dart#L171) | `chat.commet.calendar_event` | Kalender |
| [Acter](https://github.com/acterglobal/a3/blob/bea92dddfe8ffab0b70581a0fbe4750bb491549e/native/matrix/src/events/tasks.rs#L212) | `global.acter.dev.task`, `….calendar_event`, `….rsvp` | Aufgaben, Termine, Zusagen |
| [Nordeck Whiteboard](https://github.com/nordeck/matrix-neoboard/blob/da3554b8bd89f07feac7e566af7a8be4ad8c57c6/packages/react-sdk/src/model/documentSnapshot.ts#L22) | `net.nordeck.whiteboard.document.snapshot`, `….chunk` | Whiteboard-Dokumente |
| [Nordeck Meetings](https://github.com/nordeck/matrix-meetings/blob/6642d2749a2632fa64a47dff85a380cf0598db8a/matrix-meetings-bot/src/model/RoomEventName.ts#L24) | `net.nordeck.meetings.meeting.create` | Befehle an einen Bot |
| [Third Room](https://github.com/matrix-org/thirdroom/blob/01bc731b057bd2a0e01d2152ad4828c05f1f6302/src/ui/hooks/useRoomsOfType.ts#L17) (inaktiv) | `org.matrix.msc3815.world` | 3D-Welten |
| [MindRoom](https://github.com/mindroom-ai/mindroom/blob/39f930962868ccda421bd5e1cb8cf91f72bd2cc0/src/mindroom/matrix/event_types.py#L42) | `io.mindroom.active_runs`, `io.mindroom.tool_approval` | KI-Agenten |

Drei Vorbilder lohnen einen Blick in den Quellcode. **Acter** ist mit 26 Typen die vollständigste Fachanwendung im Bestand und trennt Anlegen (`task`) von Ändern (`task.update`). **Nordeck Whiteboard** kommt dem Whiteboard-Fall am nächsten: Ein State-Event verweist auf das Dokument, dessen Schnappschüsse in Teilstücken in der Timeline liegen. **Nordeck Meetings** nutzt Events als Befehle, die ein Bot prüft und ausführt. Für Spiele bietet der Bestand nur das inaktive Third Room, und **für Inventory Management enthält er gar kein Projekt**.

Die Suche hat Grenzen. Codeberg, die meisten GitLab-Projekte und geschlossene Apps fehlen, und die Verbreitung im echten Netz wurde nicht gemessen. Außerdem sehen manche Kennungen nur wie Event-Typen aus: `nic.custom.confetti` etwa ist ein Nachrichtentyp innerhalb von `m.room.message` ([mtxclient](https://github.com/Nheko-Reborn/mtxclient/blob/f5766cb53c244a808b7e512c7b83b3942fb67834/lib/structs/events.cpp#L311)). Die vollständige Tabelle mit Quellcode-Link je Typ steht in `/home/user/Chatcraft/research_notes/Matrix Custom Events Verzeichnis/inventar_nach_projekt.md`.

## De-facto-Standards decken nur Client-Grundfunktionen ab

Gezählt wurde, in wie vielen Projekten des Bestands eine Zeichenkette im Nicht-Test-Code vorkommt. Das ist kein Marktanteil, denn SDK und zugehöriger Client zählen einzeln, und Forks ließen sich nicht ganz herausrechnen.

| Typ | Projekte | Stand Dezember 2026 |
|---|---|---|
| [`im.vector.modular.widgets`](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/ScalarMessaging.ts#L808) | 25 | Widget-Standard, nicht in der Spec |
| [`org.matrix.msc3401.call.member`](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L167) | 24 | Wird durch `m.rtc.member` abgelöst |
| [`org.matrix.msc3381.poll.start`](https://github.com/ruma/ruma/blob/fba6f842287ae83675c47fa977d2847a4e2c4803/crates/ruma-events/src/enums.rs#L164) | 21 | MSC angenommen, noch nicht im Spec-Text |
| [`im.ponies.room_emotes`](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L207) | 17 | Stabil als `m.room.image_pack` seit v1.19 |
| [`org.matrix.msc4075.rtc.notification`](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L199) | 16 | Klingeln, weiter vorläufig |
| [`m.bridge`](https://github.com/mautrix/go/blob/355b87e813fe9f407415985b6a44cc498dcc1f8e/event/type.go#L199) / `uk.half-shot.bridge` | je 9 | Bridge-Standard, nicht in der Spec |
| [`io.element.recent_emoji`](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/settings/handlers/AccountSettingsHandler.ts#L22) | 8 | Stabil als `m.recent_emoji` seit v1.18 |
| [`io.element.functional_members`](https://github.com/matrix-org/matrix-js-sdk/blob/2675f8248baa189c245cf624463ac98398856a5d/src/@types/event.ts#L314) | 6 | Kennzeichnet Bots |

Das Muster ist deutlich: Übernommen wird, was in Element oder einer verbreiteten Bibliothek steckt und eine Grundfunktion abdeckt. Ein guter Name allein erzeugt keine Interoperabilität. Vorläufige Namen halten sich zudem lange, weil alte Räume und Clients sie enthalten. gomuks verarbeitet deshalb bei Image-Packs alten und neuen Namen nebeneinander ([gomuks](https://github.com/gomuks/gomuks/blob/518087a6d31d7f27e84425650012b4704a3551e0/web/src/api/client.ts#L678)). Für neue Software heißt die Regel: **stabile Namen schreiben, alte zusätzlich lesen**.

Bei Anrufen braucht das Geduld. `m.rtc.slot` und `m.rtc.member` kamen erst mit [Spec v1.20 am 17. Dezember 2026](https://github.com/matrix-org/matrix-spec/blob/a54c00c461d4d116d1e09355b7d37e7fef2d03c2/content/changelog/v1.20.md#L36). Welche ausgelieferten Clients sie schon senden, ist nicht belegt.

## Der Domainname ersetzt die Registrierung

Die Spec-Übersicht verlangt, dass Typen global eindeutig nach Javas Paketkonvention benannt werden, etwa `com.example.myapp.event`; `m.` ist der Spec vorbehalten ([Spec, Events](https://spec.matrix.org/latest/#events)). Die Client-Server API formuliert dasselbe nur als SHOULD ([Client-Server API](https://spec.matrix.org/latest/client-server-api/#types-of-room-events)). Die strengere Lesart ist die sichere.

**Wer keine Domain besitzt, darf für vorläufige Namen `io.github` verwenden**, während `org.matrix` Autoren mit Foundation-Mandat vorbehalten ist ([Spec Change Proposals](https://spec.matrix.org/proposals/#unstable-endpoints-features-and-vendor-prefixes)). Ältere Hinweise im [Proposals-README](https://github.com/matrix-org/matrix-spec-proposals#unstable-prefixes) lesen sich großzügiger. Für eigene Anwendungen ist `io.github.<name>.…` ohne Domain also die naheliegende Wahl.

Technisch darf ein Typ höchstens 255 Byte lang sein ([Größenlimits](https://spec.matrix.org/latest/client-server-api/#size-limits)). Sicher ist die [gemeinsame Grammatik der Spec](https://spec.matrix.org/latest/appendices/#common-namespaced-identifier-grammar): Kleinbuchstaben, Ziffern, Punkt, Binde- und Unterstrich, beginnend mit einem Buchstaben. Dass sie für Event-Typen zwingend gilt, steht nirgends ausdrücklich. Mehrere Projekte verletzen die `m.`-Regel, etwa Element mit [`m.accepted_terms`](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/Terms.ts#L102). Das ist gelebte Praxis, kein Vorbild.

## Gutes Design beginnt mit der Wahl des Event-Kanals

Die wichtigste Entscheidung ist nicht der Name, sondern der Transportweg. Die folgende Zuordnung ist eine Empfehlung, abgeleitet aus den Regeln der Spec:

| Bedarf | Kanal | Grund |
|---|---|---|
| Regeln, Board-Metadaten, Artikelstammdaten | State, ein `state_key` je Objekt | Alle sehen den aktuellen Wert; der letzte Schreiber gewinnt |
| Spielzüge, Striche, Lagerbuchungen | Timeline | Verlauf bleibt erhalten, keine verlorenen Updates |
| Lobby, „wer bearbeitet gerade“, weiche Sperren | Sticky Event | Läuft von selbst ab |
| Verdeckte Karten, Signalisierung | To-Device, verschlüsselt | Nicht im Raumverlauf |
| Zuletzt geöffnetes Board, Ansicht | Account-Data | Nur für den Nutzer selbst sichtbar |
| Große Bilder und Schnappschüsse | Medien-Upload mit Verweis | 64-KiB-Grenze je Event |
| Mauszeiger mehrmals pro Sekunde | Datenkanal, z. B. WebRTC | Zu häufig für Events |

**Sticky Events** sind die wichtigste Neuerung: Seit Spec v1.20 teilen sie temporären Zustand für bis zu eine Stunde, ohne den Raumzustand dauerhaft zu füllen ([Sticky Events](https://spec.matrix.org/v1.20/client-server-api/#sticky-events)). Zusammen mit verzögerten Events ergibt sich ein automatisches „Spieler hat verlassen“. In Synapse ist die Funktion jedoch noch [standardmäßig ausgeschaltet](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/config/experimental.py). Prüfen Sie also die Serverunterstützung und bauen Sie eine Alternative ein. Frei definierte flüchtige Events sind weiterhin nicht Teil der Spec ([MSC2477](https://github.com/matrix-org/matrix-spec-proposals/pull/2477)).

### Drei Anwendungen, drei Datenmodelle

**Spiele** erhalten ein Start-Event, auf das alle Züge per `m.relates_to` verweisen, sodass der Server sie [gesammelt liefern kann](https://spec.matrix.org/v1.20/client-server-api/#relationships-api). Jeder Zug trägt eine Zugnummer und den Verweis auf den vorherigen Zug. Der Server kennt nur Berechtigungen, keine Spielregeln; ungültige Züge müssen Clients oder ein Schiedsrichter-Bot verwerfen.

**Whiteboards** bündeln Striche oder CRDT-Operationen und legen regelmäßig Schnappschüsse ab, damit neue Teilnehmer nicht alles nachspielen müssen.

**Inventory Management** sollte den Bestand nie als gemeinsam beschriebene Zahl im State führen. Buchen zwei Personen gleichzeitig auf Basis von zehn Stück, geht eine Buchung verloren. Besser sind Buchungen als Differenz in der Timeline, aus denen jeder Client den Bestand berechnet:

```json
{
  "type": "com.example.inventory.booking",
  "content": { "v": 1, "item": "screw-m4", "delta": -3, "reason": "sale" }
}
```

### Fünf Fallen, die erste Implementierungen treffen

**Berechtigungen:** Ohne Anpassung dürfen normale Mitglieder jedes Custom-Timeline-Event senden, aber keinen Custom-State, weil dafür [Level 50 nötig ist](https://spec.matrix.org/v1.20/client-server-api/#mroompower_levels). Die Rechte gehören deshalb schon beim Anlegen des Raums gesetzt.

**Verschlüsselung:** Bei verschlüsselten Nachrichten sieht der Server nur [`m.room.encrypted`](https://spec.matrix.org/v1.20/client-server-api/#mroomencrypted). Rechte je Typ greifen dort nicht, und jede App-Nachricht kann eine Push-Benachrichtigung auslösen. Ein eigener, stummgeschalteter Raum hilft. State bleibt umgekehrt für den Server lesbar; die Verschlüsselung dafür ist [noch ein Entwurf](https://github.com/matrix-org/matrix-spec-proposals/pull/4362).

**Zahlen und Tempo:** Gleitkommazahlen sind [nicht erlaubt](https://spec.matrix.org/v1.20/appendices/#canonical-json); rechnen Sie in Cent oder Millimetern. Synapse drosselt standardmäßig auf [0,2 Events pro Sekunde bei einer Reserve von 10](https://raw.githubusercontent.com/element-hq/synapse/develop/docs/usage/configuration/config_documentation.md).

**Löschen:** Eine Schwärzung leert den Inhalt von Custom Events vollständig, während Typ, Absender und `state_key` [erhalten bleiben](https://spec.matrix.org/v1.20/rooms/v12/#redactions). Persönliche Daten gehören deshalb nicht in den `state_key`.

**Sichtbarkeit:** Element Web zeigt unbekannte Typen [nicht an](https://raw.githubusercontent.com/element-hq/element-web/develop/apps/web/src/events/EventTileFactory.tsx). Soll jeder das Ergebnis sehen, senden Sie zusätzlich eine normale `m.room.message` mit lesbarem `body`. Die geplante allgemeine Lösung, Extensible Events, ist angenommen, aber [weiter blockiert](https://github.com/matrix-org/matrix-spec-proposals/pull/1767).

### Versionen über den Typnamen trennen

Eine offizielle Anleitung zur Versionierung wurde nicht gefunden. Aus der Praxis abgeleitet ergibt sich: Neue optionale Felder behalten den Typ, inkompatible Änderungen erhalten einen neuen Namen wie `com.example.board.item.v2`. Zuerst lernen alle Clients, beide Fassungen zu lesen, dann stellen die Schreiber um. Hookshot macht das mit getrennten [aktuellen und alten Typnamen](https://github.com/Half-Shot/matrix-hookshot/blob/66ca47040071e82488db2055351f4101f544b3a1/src/Connections/GithubRepo.ts#L577) vor. Leser für alte Versionen bleiben dauerhaft nötig, denn die Timeline lässt sich nicht umschreiben.

## Fazit

Matrix hat das Problem der Namenskollision gelöst, nicht das der Auffindbarkeit. Wer Aufgaben, Whiteboards oder Lagerbestände über Matrix abbildet, erfindet heute fast zwangsläufig ein eigenes Format. Gerade für Spiele und Inventory ist das Feld offen: Ein früh veröffentlichtes, sauber dokumentiertes Schema hätte die Chance, zum Bezugspunkt zu werden, zumal kein bestehender Standard zu verdrängen ist.

Das wertvollste Verzeichnis wäre daher keine Handsammlung, sondern eine regelmäßig erzeugte Liste aus Quellcode und MSCs, die zu jedem Typ Art, Status und Fundstelle nennt. Das JSON-Format von matrix.directory ist dafür eine brauchbare Grundlage. Ob das Projekt nach dreieinhalb Jahren Stillstand noch Beiträge annimmt, ist offen; ein eigener Fork wäre der verlässlichere Weg.
