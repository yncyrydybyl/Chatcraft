# Matrix für Spiele und IoT: wer nutzt es wirklich?

Stand 30.12.2026. „Quelle gelesen“ heißt: Repository geklont, Bezeichner im Code gesehen, nichts ausgeführt. „Letzte Aktivität“ ist der letzte Commit auf dem Standardzweig, sonst ist die Art des Datums genannt. Projekte aus den beiden früheren Berichten stehen nur kurz unter „Schon bekannt“.

## Kurzfassung

- **Spiele:** Der stärkste Fund ist **Decentraland**. Die kommerzielle virtuelle Welt betrieb Freundschaften, Privatchats und Kanäle auf Matrix, mit eigenem State-Event `org.decentraland.friendship`. Sie steigt wieder aus und nennt Matrix „a costly solution“. Sonst fanden wir Hobbyprojekte, Prototypen und Chat-Brücken.
- **IoT:** Wir fanden **kein Produkt und keine Firma**, die Matrix nachweislich als Haupttransport für Sensor- oder Maschinendaten im Betrieb hat. Belegt sind Prototypen, eine Studie von 2026 und Werkzeuge, bei denen Matrix die Chat-Oberfläche ist.
- **Bestes Vorbild für uns:** *wormgine* mit eigenem Raumtyp und sechs dokumentierten Event-Typen.
- **Prämisse:** „Matrix ist ein Ende-zu-Ende-verschlüsseltes IoT-Protokoll“ stimmt nur teilweise (nächster Abschnitt).

## Stimmt die Prämisse?

**Präziser wäre: Matrix ist ein allgemeines, föderiertes Protokoll für JSON-Events, das IoT als Einsatzzweck nennt und E2EE pro Raum optional anbietet.**

### Was matrix.org zu IoT sagt
- Die aktuelle Spezifikation nennt „Instant Messaging (IM), Voice over IP (VoIP) and Internet of Things (IoT) communication“ und zählt „IoT devices/hubs“ zu den typischen Clients ([Spezifikation](https://spec.matrix.org/latest/)). IoT ist also offiziell gemeint, aber eines von mehreren Zielen.
- Schon 2016 warb Matrix für Telemetrie und Steuerung über Matrix, auch mit CoAP+CBOR oder MQTT als Transport ([FOSDEM-Folien, PDF](https://www.matrix.org/blog/wp-content/uploads/2016/02/2016-01-29-Matrix-IOT-FOSDEM.pdf)). 2014 hieß es, Matrix sei eine föderierte *Ergänzung* zu MQTT und CoAP ([Blog](https://matrix.org/blog/2014/11/29/matrix-on-the-road-2-a-winning-tour/)).
- Einen Standard für Sensor- oder Gerätedaten enthält die Spezifikation nicht. Unter den angenommenen MSCs kommt „IoT“ nur in einem Zitat des obigen Satzes vor (Textsuche im [MSC-Repository](https://github.com/matrix-org/matrix-spec-proposals)).

### Ist E2EE immer an?
**Nein.** „Matrix optionally supports end-to-end encryption“ ([Spezifikation](https://spec.matrix.org/latest/client-server-api/#end-to-end-encryption)). Ein Raum wird erst durch das State-Event `m.room.encryption` verschlüsselt. Die FAQ sagt, neue Räume seien standardmäßig verschlüsselt ([FAQ](https://matrix.org/docs/older/faq/)); das ist eine Voreinstellung der Clients. Einmal eingeschaltet, lässt sich die Verschlüsselung in einem Raum nicht wieder abschalten ([Leitfaden](https://matrix.org/docs/matrix-concepts/end-to-end-encryption/)). Ein selbst gebautes Gerät muss E2EE selbst einschalten und beherrschen.

### Was bleibt lesbar?
- **State-Events.** Matrix-Projektleiter Matthew Hodgson schrieb am 24.12.2026: State-Events wie Raumnamen und Mitgliedschaften „aren’t encrypted end-to-end“ ([Blog](https://matrix.org/blog/2026/12/24/metadata-private-matrix)). Ein Messwert im State ist damit für jeden beteiligten Server lesbar.
- **Metadaten.** Der Server sieht laut demselben Beitrag, wer in welchem Raum wann spricht, welche Geräte ein Nutzer hat, dazu Tippanzeigen und Reaktionen. Bei Sensoren kann schon der Takt etwas verraten, zum Beispiel Anwesenheit (unsere Folgerung).
- **Raumtyp.** Er steht in `m.room.create` und bliebe auch mit den aktuellen Vorschlägen sichtbar.

### Vorschläge zu verschlüsseltem State
- **[MSC4362](https://github.com/matrix-org/matrix-spec-proposals/pull/4362)** ist weiter ein Entwurf (`needs-implementation`, Kommentare bis September 2026, Text zuletzt 13.11.2025). Er verschlüsselt den Inhalt, lässt den Event-Typ aber absichtlich sichtbar. Der Schlüssel heißt dann `{type}:{state_key}`; `com.example.temperatur:kueche` bliebe also lesbar. Acht Typen bleiben ganz unverschlüsselt, darunter `m.room.create`, `m.room.member` und `m.room.power_levels`.
- **[MSC3414](https://github.com/matrix-org/matrix-spec-proposals/pull/3414)** ist der ältere Vorschlag und will auch die Typen verbergen.
- **Tachyon und Neutrino** sollen Metadaten ganz vom Server fernhalten. Tachyon nennt der Autor „pretty much science fiction“, Neutrino ist experimentell ([Blog](https://matrix.org/blog/2026/12/24/metadata-private-matrix)).

### Vergleich mit MQTT und Matter/Thread

| | Matrix | MQTT 5 | Matter, oft über Thread |
|---|---|---|---|
| Zweck | föderierte Räume mit dauerhaftem Verlauf | leichtes Publish/Subscribe über Broker | lokale Smart-Home-Geräte mit festen Gerätemodellen |
| E2EE | eingebaut, pro Raum optional | nicht eingebaut; Anwendung kann Nutzdaten selbst verschlüsseln, der Topic-Name bleibt lesbar ([Spezifikation 5.4.5](https://docs.oasis-open.org/mqtt/mqtt/v5.0/os/mqtt-v5.0-os.html)) | Sitzungen zwischen Geräten, Nutzdaten mit AES verschlüsselt ([Silicon Labs](https://docs.silabs.com/matter/1.0.4/matter-overview-guides/security)); Thread verschlüsselt zusätzlich im Funknetz ([OpenThread](https://openthread.io/guides/thread-primer)) |
| Overhead | HTTP + JSON, für kleinste Geräte Gateway nötig | fester Header ab 2 Byte ([Spezifikation](https://docs.oasis-open.org/mqtt/mqtt/v5.0/os/mqtt-v5.0-os.html)) | für kleine Geräte entworfen |
| Verlauf, Föderation | ja | Broker hält höchstens letzten Wert und Sitzungen | nein |
| Home-Assistant-Installationen | **510** | **296.533** | **268.252** (Thread: 239.878) |

Zahlen: [Home Assistant Analytics](https://analytics.home-assistant.io/current_data.json), abgerufen 30.12.2026, bei 620.748 Installationen mit Integrationsdaten. Die Teilnahme ist freiwillig, und die Matrix-Integration verschickt Chat-Nachrichten, sie ersetzt also kein MQTT. Als Größenordnung taugt der Vergleich trotzdem.

### Warum blieb IoT klein?
Belegt:
1. **Zu schwer für kleine Geräte.** Das CoMatrix-Team hält die Architektur aus HTTP, REST, JSON und TLS für „not suitable for constrained devices“ ([rC3 2021](https://pretalx.c3voc.de/rc3-2021/talk/9/)). Schon das Zugriffstoken von über 290 Byte sprengte den Standardpuffer von 128 Byte; Synapse 1.34 kürzte es auf rund 40 ([Folien, PDF](https://www.netidee.at/sites/default/files/2021-09/comatrix.pdf)).
2. **Die leichte Variante wurde nie Standard.** [MSC3079](https://github.com/matrix-org/matrix-spec-proposals/pull/3079) (CoAP/CBOR) ist seit 2021 offen. Matrix.org schrieb 2019, weitere Arbeit hänge von einem Sponsor ab ([Blog](https://matrix.org/blog/2019/03/12/breaking-the-100bps-barrier-with-matrix-meshsim-coap-proxy/)). Der Code ([lb](https://github.com/matrix-org/lb)) ruht seit 25.08.2022.
3. **P2P Matrix verlor 2023 die Finanzierung.** Der Nachfolger Neutrino wird jetzt von der niederländischen Regierung gefördert ([Blog](https://matrix.org/blog/2026/12/24/metadata-private-matrix)), das Ziel ist Messaging auf Telefonen.
4. **Betriebskosten.** Decentraland nennt aufwendige Infrastruktur und eine große Datenbank für einfache Aufgaben ([ADR-208](https://github.com/decentraland/adr/blob/main/content/ADR-208-private-chat.md)).

Unsere Einschätzung: Es fehlen außerdem gemeinsame Gerätemodelle, und MQTT und Matter waren schon da. Sinnvoll ist Matrix *über* dem Gerätenetz: für Alarme, Freigaben, Verlauf und Austausch zwischen Organisationen.

## Tabelle 1: Spiele

| Projekt | Status | Letzte Aktivität | Datenmodell | Eigene Typen | Beleg |
|---|---|---|---|---|---|
| **Decentraland** (virtuelle Welt, kommerziell) | war produktiv, wird abgelöst | Client-Paket 07.09.2023, Dienst 31.10.2023, Ausstiegs-ADR 01.07.2025 | Freundschaft als State im DM-Raum, doppelt geschrieben: Schlüssel leer und Nutzer-ID. Später Vermittlungsdienst vor Synapse. Ersatz: LiveKit ohne Serververlauf | State `org.decentraland.friendship` mit `type`: `request`, `cancel`, `accept`, `reject`, `delete` | [Server-Code](https://github.com/decentraland/social-service/blob/539170b88b1921082f2610d831db07d8d4d1cfbb/src/api/routes/synapse/room_events.rs), [npm-Client](https://www.npmjs.com/package/dcl-social-client), [ADR-113](https://github.com/decentraland/adr/blob/main/content/ADR-113-social-service.md), [ADR-208](https://github.com/decentraland/adr/blob/main/content/ADR-208-private-chat.md) |
| **wormgine / Kobold Kombat** (Worms-artig, Browser) | spielbarer Prototyp | 24.09.2025 | ein Raum pro Partie; Regeln und Phase im State, Züge und Figurenupdates in der Timeline, Karte als `mxc://`. Raum wird ohne E2EE angelegt | **siehe Detailliste** | [Typen](https://github.com/Half-Shot/wormgine/blob/611a9d1f948e65e6d22e74f866e899ad7bca44bd/src/net/models.ts), [Protokoll](https://github.com/Half-Shot/wormgine/blob/611a9d1f948e65e6d22e74f866e899ad7bca44bd/docs/technical/net_proto.md), [TWIM](https://matrix.org/blog/2025/01/27/this-week-in-matrix-2025-01-27/) |
| **Matrix Treasure Hunt** (Rätselspiel als Bot) | laut Autor live | Vortrag 22.10.2026 | Rätsel per DM, Lösung bringt Einladung in den nächsten Raum; Spielstand als versioniertes JSON | nicht geprüft (Codeberg sperrte den Abruf) | [Matrix Conference 2026](https://cfp.2026.matrix.org/matrix-conference-2026/talk/RXVU33/) |
| **AAGRINDER** (Text-Sandbox, Browser) | live, gepflegt | 25.12.2026 | Spielchat über Appservice gebrückt, je Spieler ein Matrix-Nutzer; kein Spielstand | keine | [Brücke](https://gitlab.com/MRAAGH/aagrinder/-/blob/main/server/matrixappservice.js) |
| **Minecraft-Brücken** (mind. 5 auf Modrinth) | in Nutzung, klein | Matrix Bridge 20.09.2026 (2.939 Downloads), MC Matrix Bridge 20.12.2026 (1.246), MatrixSpigotBridge v2 25.07.2026 (718), MatrixSRV 08.12.2026 (431), Matrix Chat Bridge 18.02.2026 (89) | nur Chat; Datum = letztes Modrinth-Update | keine gefunden, Code nicht gelesen | [Modrinth-Suche](https://modrinth.com/mods?q=matrix%20bridge) |
| **Valheim Matrix Bridge** | ruht | 16.12.2022 | Chatbrücke im Spielclient | keine | [Repo](https://nheko.im/nheko-reborn/valheimmatrix) |
| **godot-matrix** (C++-Modul, Godot 3) | aufgegeben | 05.11.2021 | nur Standard-Chat | keine | [Repo](https://gitlab.com/vurpo/godot-matrix) |
| **Federated Triangle of Doom** (Godot, Game Jam) | Machbarkeitsprobe | Oktober 2021 | Nachricht „boom“ erzeugt ein Objekt | keine | [TWIM](https://matrix.org/blog/2021/10/29/this-week-in-matrix-2021-10-29/) |
| **Godot MatrixRTC-Plugin / Keyboard Kart** | Demo, nutzbar | 17.02.2026 / 11.02.2026 | Live-Daten über MatrixRTC, kein eigener State | RTC-Anwendungstyp (Platzhalter) `com.github.toger5.rtc-application-type` | [Plugin](https://github.com/cyclikal94/godot-matrix-rtc/blob/main/addons/godot-matrix-rtc/index.html), [Kart](https://github.com/toger5/Godot-MatrixRTC-Keyboard-Kart) |
| **tenebrous-dicebot** (Rollenspiel-Würfel) | Status nicht geprüft | nicht geprüft | Bot, auch in verschlüsselten Räumen | nicht geprüft | [Repo](https://git.agnos.is/kg333/tenebrous-dicebot) |

### Detailliste wormgine
Raumtyp: `uk.half-shot.wormgine.v1` ([client.ts](https://github.com/Half-Shot/wormgine/blob/611a9d1f948e65e6d22e74f866e899ad7bca44bd/src/net/client.ts)).

| Event-Typ | Art | Zweck |
|---|---|---|
| `uk.half-shot.wormgine.game_config` | State | Regeln, Teams, Karte |
| `uk.half-shot.uk.wormgine.game_stage` | State | Lobby, läuft, beendet |
| `uk.half-shot.uk.wormgine.proposed_team` | State | Teamvorschlag eines Spielers |
| `uk.half-shot.uk.wormgine.ready` | Timeline | Spieler hat geladen |
| `uk.half-shot.wormgine.game_action` | Timeline | Spielaktion, Rundenphase |
| `uk.half-shot.wormgine.game_state` | Timeline | fortlaufende Figurenupdates |

Das doppelte `uk` in drei Namen steht so im Code. Der Autor schreibt, der Server müsse „fairly high volumes of messages“ zulassen; er betreibt dafür einen eigenen. Das passt zu unserer Empfehlung, schnelle Bewegung über MatrixRTC zu schicken.

**Schon bekannt:** Third Room (tot seit 2023), Buzzar (aktiv), Hacker Town, Matrix-Chess, St. Petersburg, AlexGames, Matrix Activities. Siehe `reports/Matrix Raumtypen jenseits von Chat.md`.

**Nicht gefunden:** ein Unity- oder Unreal-Plugin speziell für Matrix, ein großes Studio, eine Brücke für Factorio oder Foundry VTT. Für C# gibt es nur allgemeine SDKs wie [Matrix.Sdk](https://www.nuget.org/packages/Matrix.Sdk).

## Tabelle 2: IoT, Maschinen, Robotik

| Projekt | Status | Letzte Aktivität | Datenmodell | Eigene Typen | Beleg |
|---|---|---|---|---|---|
| **CoMatrix** (FH Campus Wien, netidee-gefördert) | Forschungsprototyp, ruht | 12.05.2023 | Mikrocontroller mit RIOT-OS → CoAP/CBOR → Gateway → Synapse. Beispiel: Temperatur jede Minute als Text. Funkstrecke im Klartext | keine, `m.room.message` | [Repo](https://gitlab.com/comatrix/comatrix) |
| **Studie der UFC, Brasilien** (SBRC 2026) | Forschung | 25.05.2026 | baut auf CoMatrix auf. Laut Abstract **50,5 % weniger Datenverkehr als MQTT**, Latenz um 200 ms; für den realen Einsatz noch Anpassungen nötig | im Abstract nicht genannt | [Paper](https://sol.sbc.org.br/index.php/sbrc_estendido/article/view/42611) |
| **Tuple** (Matrix-MQTT-Brücke) + Wetterstation (ESP8266) | aufgegeben | 12.06.2020 | Sensor → MQTT → Matrix; Messwerte strukturiert im Feld `weather` | **msgtype** `de.eiselecloud.weather` in `m.room.message` | [Code](https://github.com/derEisele/tuple-weather-example/blob/05aee5586a0b156746620519bc7a59fb91087ffe/tuple-weather/tuple.py) |
| **Überwachungskamera mit E2EE** (Portland State University, FUTO) | Studienprojekt, beendet | 23.05.2022 (Kamera), 25.06.2022 (App) | Raspberry Pi; Bilder und Videos verschlüsselt, Befehle als JSON-Text in `m.text` | keine Event-Typen; Feld `type` im Text, z. B. `cam-config`, `snapshot-send`, `video-send`, `thumbnail` | [Code](https://github.com/Open-Source-Videos/Matrix-surveillance-camera-controller/blob/a26cd694d9d2452ef98be39e1dcba883a428cf98/ossc_client.py), [TWIM](https://matrix.org/blog/2022/06/10/this-week-in-matrix-2022-06-10/) |
| **MMRelay** (Meshtastic/LoRa ↔ Matrix) | **in Nutzung, sehr aktiv** | 30.12.2026 | Funknetz bleibt Meshtastic, Matrix ist Gegenstelle; E2EE möglich | Zusatzfelder im Nachrichteninhalt: `meshtastic_packet`, `mmrelay_suppress` | [Schlüssel](https://github.com/jeremiah-k/meshtastic-matrix-relay/blob/cb538acab6ea24ae911dfa7ffae6d8152a1a91cb/src/mmrelay/constants/formats.py) |
| **Home-Assistant-Integration** | in Nutzung, 510 Installationen, als „Legacy“ eingestuft | Stand 30.12.2026 | Benachrichtigung und Chat-Befehle | keine (`matrix_command` ist ein HA-internes Ereignis) | [Doku](https://www.home-assistant.io/integrations/matrix/) |
| **node-red-contrib-matrix-chat** | gepflegt, 22 Downloads pro Woche | v1.1.0, etwa Oktober 2026 | Matrix-Client in Node-RED, E2EE | keine dokumentiert | [Node-RED](https://flows.nodered.org/node/node-red-contrib-matrix-chat) |
| **matrix-mqtt-bridge** (Raspberry Pi Pico) | laut README nicht gepflegt | 04.08.2024 | Text hin und her; Raum **muss unverschlüsselt** sein | keine | [README](https://github.com/rubenhoenle/matrix-mqtt-bridge) |
| **HASSkbot** (Freigabe per Reaktion) | ruht | 10.04.2023 | Bot fragt, Reaktion löst Automation aus | keine gefunden | [Repo](https://gitlab.com/olegfiksel/hasskbot) |
| **WebThings-Adapter** (früher Mozilla IoT) | ruht | 15.10.2021 | Hausereignis → Textnachricht | keine gefunden | [Repo](https://gitlab.com/webthings/matrix-adapter) |
| **matrix-esp8266** | aufgegeben | 17.02.2017 | Client direkt auf dem Chip, ruft `http://matrix.org` ohne TLS auf | keine, `m.room.message` | [Code](https://github.com/matt-williams/matrix-esp8266/blob/master/matrix-esp8266.ino) |
| **Drohne und Roboter von matrix.org** | Messe-Demos | 2014–2015 | Parrot-Drohne und Hexapod über WebRTC-Gateway | nicht geprüft | [Blog](https://matrix.org/blog/2015/05/18/matrix-wins-best-of-show-at-webrtc-world/) |

**openHAB:** Nur Bastellösungen im Forum gefunden, keine eigene Anbindung ([Forum](https://community.openhab.org/t/matrix-synapse/107718)).

**Leicht falsch zu verstehen: NATO Task Force X.** Ein Vortrag von 2025 verbindet Matrix mit „telemetry and video streams from uncrewed platforms“. Laut Text lief aber die *Koordination* über Matrix. Dass Telemetrie durch Matrix floss, steht dort nicht ([Vortrag](https://cfp.2025.matrix.org/matrix-conf-2025/talk/7ZXT8V/)).

**Aktuelle Bewegung:** Der Matrix Community Summit 2026 stand unter dem Motto „Beyond Chat“ und nannte IoT ausdrücklich ([TWIM](https://matrix.org/blog/2026/03/13/this-week-in-matrix-2026-03-13/)). In Krems war für September 2026 ein Block zu „Home Assistant and IoT“ geplant ([TWIM](https://matrix.org/blog/2026/07/31/this-week-in-matrix-2026-07-31/)). Ergebnisse fanden wir nicht. In den Programmen der Matrix Conference 2025 (60 Einträge) und 2026 (70) ergab die Stichwortsuche keinen IoT-Vortrag.

## Was das für eigene Event-Typen heißt

1. **IoT ist unbesetzt.** Wir fanden keinen eigenen Event-*Typ* für Sensordaten. Tuple nutzt einen eigenen `msgtype`, die Kamera versteckt JSON im Text.
2. **Messwerte in die Timeline, nicht in den State.** Nur dort greift E2EE. Für den „aktuellen Wert“ im State müsste man akzeptieren, dass Server ihn lesen.
3. **Typnamen und State-Schlüssel neutral halten**, weil sie auch mit MSC4362 sichtbar bleiben.
4. **Geschäftslogik früh einplanen.** Decentraland konnte Blockieren und Obergrenzen mit reinem Client-State nicht korrekt umsetzen und stellte deshalb einen Dienst vor Matrix ([ADR-113](https://github.com/decentraland/adr/blob/main/content/ADR-113-social-service.md)).

## Grenzen

- Keine GitHub-weite Codesuche. Private und firmeninterne Nutzung ist unsichtbar. „Nicht gefunden“ heißt nicht „gibt es nicht“.
- Hauptquelle für Hobbyprojekte war eine Stichwortsuche im Blog-Archiv von matrix.org (2014 bis Dezember 2026). Wer dort nie berichtete, fehlt eher.
- Vom brasilianischen Paper lag nur das Abstract vor. Aufbau, Messgrößen und E2EE sind ungeprüft; die 50,5 % gelten für das Hybridmodell mit Gateway, nicht für normales Matrix.
- Nicht abrufbar: Quellcode von Tuple selbst, µtrix (MicroPython-Client, Teckids 2021), Treasure Hunt und Triangle of Doom.
- Ob Decentralands Matrix-Server heute noch läuft, ist nicht geprüft. ADR-208 sagt nur, Matrix „is set to be deprecated“.
- Asiatische und lateinamerikanische Quellen nur mit je einzelnen Suchen gestreift; ein Treffer: die UFC-Studie. „MatrixIoT“ auf Gitee hat nichts mit matrix.org zu tun.
