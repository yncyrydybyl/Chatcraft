# Eigene Matrix-Raumtypen tragen mehr als Chat

Eigene Raumtypen jenseits von Chat sind Ende 2026 real, aber selten. Aktiv gepflegt werden vor allem **Buzzar** (3D-Welten), **PIAF** (Notizen, Social), **Commet** (Kalender, Fotoalbum), **Haven** (Social), **NeoDateFix** (Meetings) und ein Kalender-SDK. Das beste Vorbild für Spielwelten ist Buzzar, für rundenbasierte Spiele das ruhende Hacker Town. Für Whiteboards ist es das Datenmodell von NeoBoard, das selbst *keinen* Raumtyp nutzt. Ein Inventarsystem auf Matrix fanden wir nicht; am nächsten kommt eine Kombination aus PIAF, BugMine und dem Kalendervorschlag MSC4569. Bewährt hat sich überall dieselbe Aufteilung: Der Raumtyp sagt, was der Raum ist. Kleine, aktuelle Werte liegen in State-Events, Verlauf und große Inhalte in der Timeline, schnelle Bewegungen laufen über LiveKit. Simplified Sliding Sync passt gut dazu, weil es Räume nach beliebigem Typ filtert und nach Lücken den aktuellen State nachliefert. Es sortiert eigene Events aber nicht zuverlässig nach Aktivität und filtert die Timeline nicht nach Event-Typ. Alle technischen Aussagen stammen aus Quellcode und Spezifikationstexten; wir haben keine App und keinen Server getestet.

## Nur zwei Typen sind Standard, eigene sind erlaubt und endgültig

Spezifikation v1.20 definiert genau zwei Raumtypen, `m.space` und neu `m.policy`. Eigene Typen mit Namespace wie `com.example.board` sind ausdrücklich zulässig, und die Spezifikation empfiehlt Typen genau dort, wo ein Client Gesprächs- von Datenräumen unterscheiden muss ([CS-API](https://spec.matrix.org/latest/client-server-api/#types)). Ein eigenes MSC ist dafür nicht nötig.

**Der Typ lässt sich nach der Erstellung nicht mehr ändern.** Haven muss deshalb die Typnamen des älteren MSC3639 dauerhaft miterkennen ([Quellcode](https://github.com/Haven-Organization/Haven-Desktop/blob/develop/src/apps/social/utils/room-classifier.ts)). Wählen Sie den Namen also einmal und unter eigener Domain. Bei einem Raumupgrade muss der Server den Typ immerhin kopieren ([MSC3818](https://github.com/matrix-org/matrix-spec-proposals/blob/main/proposals/3818-copy-room-type-on-upgrade.md)).

**Fremde Clients verstecken Ihre Datenräume meist nicht.** Element Web blendet nur Spaces und lokale Räume aus ([Quellcode](https://github.com/element-hq/element-web/blob/483f34012c0506e551b944bea85fb8b6656fe015/apps/web/src/stores/room-list-v3/isRoomVisible.ts)); Cinny und FluffyChat verhalten sich ähnlich. gomuks macht das Gegenteil und verbirgt jeden Typ, der nicht auf seiner festen Liste steht ([Quellcode](https://github.com/gomuks/gomuks/blob/518087a6d31d7f27e84425650012b4704a3551e0/pkg/rpc/store/store.go#L75)). Ein lesbarer Raumname, ein Hinweis im Thema und eingeschränkte Schreibrechte für normale Nachrichten begrenzen die Verwirrung.

## Aktive Projekte nutzen Typen für Welten, Notizen und Kalender

Die Tabelle zeigt die Projekte jenseits von Chat. „Aktiv“ heißt: letzter Commit im letzten Quartal 2026. Die Spalte zu Sliding Sync ist unsere Einschätzung aus dem Datenmodell, keine Messung.

| Projekt | Status | Raumtyp | Datenmodell | Sliding Sync |
|---|---|---|---|---|
| [Buzzar](https://github.com/Haven-Organization/buzzar) (Fork von Third Room) | aktiv | `org.matrix.msc3815.world` | Szene als State-Event mit `mxc://`-Verweis; Bewegung über LiveKit | sehr gut |
| [PIAF](https://github.com/henri2h/minestrix/blob/rust/src/utils/notes/mod.rs) (Notizen) | aktiv | `cc.carnot.piaf.note` | verschlüsselte Timeline: Yjs-Updates plus Snapshots in Teilstücken | gut, Nachladen nötig |
| [Commet](https://github.com/commetchat/commet/blob/main/widgets/calendar/lib/calendar.dart) | aktiv | `chat.commet.calendar`, `chat.commet.photo_album` | Kalender: Zeiger im State, Einträge in der Timeline | gut, Einträge über Relations-API |
| [NeoDateFix](https://github.com/nordeck/matrix-meetings/blob/main/docs/data-model.md) | aktiv | `net.nordeck.meetings.meeting`, `…breakoutsession` | ein State-Event mit Kalenderdaten, geschrieben von einem Bot | sehr gut |
| [Haven](https://github.com/Haven-Organization/Haven-Desktop/blob/develop/src/apps/social/utils/room-classifier.ts), [PIAF](https://github.com/henri2h/minestrix/blob/rust/src/utils/social/mod.rs) (Social) | aktiv | `org.matrix.msc4501.social.profile`, `….group` | Beiträge in der Timeline | mittel |
| [matrix-calendar-sdk](https://github.com/bitbetterde/matrix-calender-sdk) | aktiv | `org.matrix.msc4496.calendar` | Termine in der Timeline, Metadaten im State | gut |
| [Hacker Town](https://gitlab.com/jaller94/hacker-town/-/blob/main/src/matrix.ts) | ruht seit 2023 | `de.chrpaul.city.character`, `….lobby` | ein State-Event pro Figur, nur der Spielserver schreibt | sehr gut |
| [BugMine](https://cgit.rory.gay/matrix/tools/BugMine.git/) | ruht seit 2024 | `gay.rory.bugmine.project` | Tickets als Timeline-Events, Projektinfo im State | mittel |
| [Circles](https://github.com/circles-project/circles-ios) | aufgegeben | `org.futo.social.timeline`, `….group`, `….gallery` | verschlüsselte Timeline plus Medien | mittel |

Näher am Chat liegen die am weitesten verbreiteten Typen. `org.matrix.msc3417.call` ist der faktische Standard für Sprachräume, unter anderem in Element Web (Labs), [Cinny](https://github.com/cinnyapp/cinny/blob/dc2824c06a51862bf8f883293c1ed72396088e0f/src/types/matrix/room.ts#L106) und Commet, obwohl das [MSC3417](https://github.com/matrix-org/matrix-spec-proposals/pull/3417) noch offen ist. Hinzu kommen Policy-Listen (Draupnir, Mjolnir), der Forenraum `pl.chrome.forum` in [Sable](https://github.com/SableClient/Sable/blob/3adfe1e6cddf9cc724574a6bf58fb7eac041d294/src/types/matrix/room.ts#L27) und die Pflichttypen des deutschen TI-Messengers ([gematik](https://gemspec.gematik.de/downloads/gemSpec/gemSpec_TI-M_Basis/gemSpec_TI-M_Basis_V1.3.0.pdf)).

Bei Kalendern sollten Sie auf keinen stabilen Namen setzen: [MSC4496](https://github.com/matrix-org/matrix-spec-proposals/pull/4496) und [MSC4569](https://github.com/matrix-org/matrix-spec-proposals/pull/4569) beanspruchen beide `m.calendar`, mit unterschiedlichen Datenmodellen.

Die Liste ist nicht vollständig. Eine GitHub-weite Codesuche war nicht möglich, private Projekte sind unsichtbar, und zur Zahl solcher Räume im Netz fanden wir keine Daten.

## State hält den aktuellen Stand, die Timeline den Verlauf

Drei Eigenschaften entscheiden, wohin Daten gehören:

| | State-Event | Timeline-Event |
|---|---|---|
| Gleichzeitige Änderungen | letzter Schreiber gewinnt, ohne Warnung | beide bleiben erhalten |
| Verschlüsselung | nein | ja |
| Nach einer Sync-Lücke | aktueller Wert kommt automatisch | ältere Events müssen nachgeladen werden |
| Geeignet für | Regeln, Zeiger, Figurenstand, Schema | Züge, Buchungen, Dokumentänderungen |

Zwei Projekte belegen, dass zu viel State zum Problem wird. **Commet hat seine Kalendereinträge vom State in die Timeline umgezogen**; der Migrationscode steht noch im Repository ([calendar.dart](https://github.com/commetchat/commet/blob/main/widgets/calendar/lib/calendar.dart)). PIAF begründet seine Entscheidung ausdrücklich: State sei unverschlüsselt, auf 64 KiB begrenzt, und der letzte Schreiber gewinne stillschweigend ([Quellcode](https://github.com/henri2h/minestrix/blob/rust/src/utils/notes/mod.rs)). Verschlüsselter State ([MSC4362](https://github.com/matrix-org/matrix-spec-proposals/pull/4362)) ist weiterhin ein Entwurf, und der Raumtyp bliebe auch damit für den Server lesbar.

Die Timeline hat eigene Grenzen. Ein Event darf höchstens 65.536 Bytes groß sein ([CS-API](https://spec.matrix.org/latest/client-server-api/#size-limits)). Synapse erlaubt standardmäßig nur **0,2 Nachrichten pro Sekunde** bei einem Puffer von 10 ([Konfiguration](https://github.com/element-hq/synapse/blob/develop/docs/usage/configuration/config_documentation.md)). Rechnerisch dauert ein Import von 1.000 Einzel-Events damit rund 80 Minuten. Eine datenlastige App braucht deshalb Sammel-Events oder einen eigenen Server mit höheren Limits.

Für alles, was sich mehrmals pro Sekunde ändert, taugt beides nicht. NeoBoard stieß mit Events für Live-Änderungen an die Rate-Limits ([ADR002](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr002-multi-layer-communication-and-storage-architecture.md)) und nutzt heute MatrixRTC mit LiveKit. Der Kern von MatrixRTC steht seit v1.20 in der Spezifikation ([Release](https://matrix.org/blog/2026/12/17/matrix-v1.20-release/)) und nennt Dokumente und Echtzeitspiele ausdrücklich als Anwendungen ([MSC4143](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4143-matrix-rtc.md)).

## Sliding Sync findet typisierte Räume, sortiert sie aber schlecht

MSC4186 ist angenommen, steht aber noch in keiner veröffentlichten Spezifikation ([v1.20](https://matrix.org/blog/2026/12/17/matrix-v1.20-release/)). Synapse bietet nur den instabilen Endpunkt an ([Quellcode](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/rest/client/sync.py)), dessen Format vom angenommenen Text abweicht. Planen Sie also eine spätere Umstellung ein.

**Der größte Vorteil eines Raumtyps ist hier der Serverfilter.** `room_types` nimmt beliebige Zeichenketten an, während sich Räume nicht nach dem Inhalt anderer State-Events filtern lassen ([MSC4186](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4186-simplified-sliding-sync.md)). Projekte ohne Typ wie NeoBoard müssen erst den Raum-State laden, um Boards von Chats zu unterscheiden. Synapse, [Tuwunel](https://raw.githubusercontent.com/matrix-construct/tuwunel/main/src/api/client/sync/v5/filter.rs) und [Continuwuity](https://forgejo.ellis.link/continuwuation/continuwuity/raw/branch/main/src/api/client/sync/v5.rs) unterstützen den Filter; Dendrite kennt kein Sliding Sync ([README](https://raw.githubusercontent.com/element-hq/dendrite/main/README.md)).

Fünf Fallstricke sollten Sie von Anfang an einplanen:

| Fallstrick | Gegenmaßnahme |
|---|---|
| Unverschlüsselte eigene Events ändern den `bump_stamp` nicht ([MSC4186](https://raw.githubusercontent.com/matrix-org/matrix-spec-proposals/main/proposals/4186-simplified-sliding-sync.md)) | lokal nach eigenem Zeitstempel sortieren |
| Die SDKs übernehmen State nur aus `required_state`, nicht aus der Timeline ([Rust](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk-base/src/response_processors/room/msc4186/mod.rs), [JS](https://raw.githubusercontent.com/matrix-org/matrix-js-sdk/develop/src/sliding-sync-sdk.ts)) | jeden eigenen State-Typ einzeln anfordern, nicht `["*","*"]` |
| Synapse meldet entfernten State nicht ([Quellcode](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/handlers/sliding_sync/__init__.py)) | Löschen als Inhalt markieren, etwa `deleted: true` |
| Continuwuity sendet den gesamten angeforderten State bei jeder Raumaktualisierung neu ([Quellcode](https://forgejo.ellis.link/continuwuation/continuwuity/raw/branch/main/src/api/client/sync/v5.rs)) | keine Tausenden Einträge im State halten |
| Der `spaces`-Filter fehlt in Synapse ([Quellcode](https://raw.githubusercontent.com/element-hq/synapse/develop/synapse/handlers/sliding_sync/room_lists.py)) | `m.space.child` lesen und Räume gezielt abonnieren |

Praktisch heißt das: eine Liste pro Raumtyp mit wenig State und `timeline_limit: 1` für die Übersicht, dazu ein Raum-Abonnement mit vollem State und mehr Timeline für den geöffneten Raum.

Das betrifft auch ChatCraft. Das Projekt nutzt `matrix-sdk` 0.20 mit dem klassischen `/sync` (`crates/chatcraft-matrix/src/lib.rs`) und kennt neben Spaces nur `org.matrix.msc3417.call`; andere eigene Typen erscheinen dort als normale Kanäle (`crates/chatcraft-matrix/src/rooms.rs`). Bei einem Umstieg reicht der fertige `RoomListService` nicht aus, weil seine State-Liste fest auf Chat zugeschnitten ist ([Quellcode](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk-ui/src/room_list_service/mod.rs)). Nötig wäre eine eigene Verbindung über `Client::sliding_sync()` ([Quellcode](https://raw.githubusercontent.com/matrix-org/matrix-rust-sdk/main/crates/matrix-sdk/src/sliding_sync/client.rs)).

## Klare Empfehlung: ein Typ pro Behälter, drei Datenmodelle

Ein eigener Typ lohnt sich, wenn der Raum *das Objekt ist* und dafür angelegt wird. Kommt die Funktion in einen bestehenden Raum, ist ein Marker im State die richtige Wahl, weil sich der Typ nicht nachrüsten lässt. Diese Regel leiten wir aus den Projekten ab; keines formuliert sie selbst.

| Anwendungsfall | Raumtyp? | Vorbild | State | Timeline | Live-Daten |
|---|---|---|---|---|---|
| Rundenspiel | ja, pro Partie | Hacker Town (Rechte), Matrix-Chess (Züge) | Regeln, Spieler, aktueller Stand | jeder Zug mit Verweis auf den vorigen | nicht nötig |
| Echtzeitspiel, Welt | ja, pro Welt | Buzzar | Szene, Regeln, RTC-Slot | Chat, Ergebnisse | LiveKit |
| Whiteboard | ja bei eigenem Client, nein als Widget | NeoBoard, dazu PIAF | Zeiger auf das Dokument | Yjs-Snapshots in Teilstücken | LiveKit |
| Inventar | ja, pro Lager | PIAF, BugMine, MSC4569 | Schema, Zeiger auf den Snapshot | Buchungen und Snapshots | nicht nötig |

### Spiele: Der Server schreibt den Stand, die Spieler senden Züge

Hacker Town löst das Schummelproblem mit Bordmitteln: Spieler haben Power-Level 50, die Figuren-Events verlangen 100, also schreibt nur der Spielserver ([Quellcode](https://gitlab.com/jaller94/hacker-town/-/blob/main/src/matrix.ts)). Matrix-Chess ergänzt die passende Zugkette, denn jeder Zug nennt mit `last_move` seinen Vorgänger, sodass widersprüchliche Züge auffallen ([Quellcode](https://github.com/BramvdnHeuvel/Matrix-Chess/blob/main/src/Chess.elm)). Beide Projekte ruhen, taugen also als Muster und nicht als Codebasis. Bei verdeckten Karten oder Zufall brauchen Sie einen Schiedsrichter-Bot: Beim serverlosen St.-Petersburg-Widget können Spieler laut README das Ergebnis möglicher Züge vorhersehen ([README](https://github.com/toger5/st-petersburg-widget#under-the-hood)).

Für Echtzeit ist Buzzar die Vorlage. Der Raumtyp beschreibt die Welt, und mehrere Instanzen laufen als getrennte MatrixRTC-Slots im selben Raum, standardmäßig mit je 40 Spielern ([Checkliste](https://github.com/Haven-Organization/buzzar/blob/develop/docs/buzzar/parity-checklist.md)). Die dort genannte Skalierung ist eine Entwicklerangabe ohne Benchmark.

Das Gegenargument: Neuere Spiele wie die Godot-Demos und Matrix Activities verzichten auf eigene Räume und laufen als Widget. Das ist der schnellere Weg, wenn ein Spiel nur in einem vorhandenen Chat starten soll. Für eine eigene Spieleübersicht oder dauerhafte Partien bleibt der Raumtyp überlegen.

### Whiteboards: Das Modell von NeoBoard übernehmen, den Typ ergänzen

NeoBoard ist aktiv und am besten dokumentiert. Ein kleines State-Event zeigt auf das Dokument, der Inhalt liegt als Yjs-Snapshot in der Timeline ([Event-Modell](https://github.com/nordeck/matrix-neoboard/blob/main/docs/model/matrix-events.md)). Teilstücke von 34 kB halten jedes Event auch verschlüsselt unter der Grenze ([ADR005](https://github.com/nordeck/matrix-neoboard/blob/main/docs/adrs/adr005-data-structure-for-storing-whiteboards-in-matrix-rooms.md)). PIAF zeigt, dass dieselbe Technik mit eigenem Raumtyp funktioniert. In einem eigenen Client sollten Sie beides verbinden, denn so findet Sliding Sync die Boards direkt.

Nicht nachahmen sollten Sie TheBoard, das jeden Strich als dauerhaftes Event speichert ([Spezifikation](https://github.com/toger5/TheBoard/blob/main/spec.md)). Das vorgesehene Zusammenfassen alter Events fanden wir im Code nicht umgesetzt. Eine Excalidraw- oder tldraw-Anbindung an Matrix fanden wir ebenfalls nicht.

### Inventar: Bewegungen buchen, Bestände berechnen

Hier gibt es kein fertiges Vorbild, der folgende Entwurf ist unsere Synthese. **Speichern Sie den Bestand nie als veränderliche Zahl im State**, denn bei zwei gleichzeitigen Entnahmen ginge eine verloren. Schreiben Sie stattdessen jede Bewegung als unveränderliches Event mit Artikel-ID, Menge mit Vorzeichen und Grund. Der Bestand ergibt sich aus dem letzten Snapshot plus den folgenden Buchungen. PIAF erstellt nach diesem Muster alle 50 Updates einen Snapshot ([Quellcode](https://github.com/henri2h/minestrix/blob/rust/src/utils/notes/engine.rs)).

Ein Zeiger im State auf den neuesten Snapshot, wie ihn opsdroid für Einzelwerte nutzt ([Dokumentation](https://docs.opsdroid.dev/en/latest/databases/matrix.html)), macht den Start mit Sliding Sync schnell. Felddefinitionen gehören als Schema in den State; das zeigt das [Issue-Tracker-Widget](https://github.com/LaPingvino/matrix-issue-widget). Artikelstammdaten können Sie wie in [MSC4569](https://github.com/benkuly/matrix-spec-proposals/blob/calendar/proposals/4569-calendar.md) mit einem Schlüssel pro Datensatz im State halten, sofern der Server sie lesen darf und die Menge überschaubar bleibt. Sonst gehören sie in die verschlüsselte Timeline.

Verwenden Sie einen Raum pro Lager, nicht pro Artikel, und einen Space für mehrere Standorte. BugMine macht es mit einem Raum pro Projekt und Tickets als Events genauso ([Quellcode](https://cgit.rory.gay/matrix/tools/BugMine.git/)). Der CRM-Prototyp matrix-apps mit zwei Räumen pro Datensatz dokumentiert die Folgen: gedrosselte Raumerstellung und fehleranfällige Zuordnung über Raumnamen ([Einschränkungen](https://github.com/revolunet/matrix-apps/blob/main/docs/limitations.md), [README](https://github.com/revolunet/matrix-apps)). Matrix kennt keine Transaktionen. Darf nie überbucht werden, muss ein einzelner Bot jede Entnahme bestätigen.

## Fazit

Die Raumtypen selbst sind der einfache Teil: ein String, einmal gesetzt, vom Server filterbar. Schwer umkehrbar sind zwei andere Entscheidungen, die vor der ersten Raumerstellung fallen müssen. Die eine ist, ob der Server die Daten lesen darf, denn davon hängt ab, wie viel überhaupt in den State kann. Die andere ist, wer schreiben darf, denn nur ein einzelner Schreiber garantiert faire Spiele und korrekte Bestände.

Als erster Prototyp eignet sich das Rundenspiel: Es braucht weder LiveKit noch große Datenmengen und prüft trotzdem Raumtyp, Rechte und Sliding Sync zusammen. Das Inventar trägt das größte Risiko, weil wir keine Messwerte für Räume mit Tausenden eigener State-Events fanden. Dort gehört ein Lasttest auf dem eigenen Server vor die Festlegung des Datenmodells.
