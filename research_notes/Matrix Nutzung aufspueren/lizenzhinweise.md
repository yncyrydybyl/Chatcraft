# Matrix-Nutzung über Lizenzhinweise aufspüren

Stand: 30.12.2026. Orientierung, keine Rechtsberatung.

**Kurzantwort: Halb richtig. Apache-2.0 verlangt bei ausgelieferter Software eine Kopie der Lizenz, aber nicht, jede Bibliothek beim Namen zu nennen.** Viele Hersteller tun es trotzdem, weil Build-Werkzeuge die Listen automatisch erzeugen. Im Web findet man diese Listen selten, in den Apps selbst oft: Von 24 geprüften Android-Apps mit Matrix-Code nannten 20 eine Matrix-Bibliothek in ihrer Lizenzliste.

## 1. Rechtsgrundlage

### Was Apache-2.0 verlangt

[Abschnitt 4](https://www.apache.org/licenses/LICENSE-2.0.txt) gilt bei Weitergabe „in Source or Object form“, also auch für Apps:

| Pflicht | Wortlaut | Folge für eine App |
|---|---|---|
| 4(a) Lizenzkopie | „You must give any other recipients of the Work or Derivative Works a copy of this License“ | Lizenztext muss mit. Dass dabei steht, *wofür* er gilt, verlangt der Wortlaut nicht |
| 4(b) Änderungen | geänderte Dateien müssen einen Hinweis tragen | im Binärpaket kaum sichtbar |
| 4(c) Copyright-Vermerke | nur „in the Source form of any Derivative Works“ | gilt nicht für reine Binärauslieferung |
| 4(d) NOTICE | „If the Work includes a ‚NOTICE‘ text file“ | nur dann muss dessen Inhalt lesbar mitgeliefert werden |

**Entscheidend ist 4(d): Keines der abgefragten Matrix-SDKs hat eine Datei `NOTICE` im Hauptverzeichnis** (HTTP 404 bei android-sdk2, ios-sdk, js-sdk, rust-sdk, react-sdk, vodozemac; geprüft am aktuellen Stand, nicht für jede alte Version). Der einzige Hebel, der einen Namen erzwingen könnte, greift hier also meist nicht. Ein namenloser Apache-Text irgendwo in der App kann genügen.

### Lizenzen der Matrix-Bausteine

| Baustein | Lizenz | Beleg |
|---|---|---|
| matrix-android-sdk2, matrix-ios-sdk, matrix-js-sdk, matrix-rust-sdk | Apache-2.0, auch nach der AGPL-Umstellung („will remain as Apache 2.0 projects“) | [Element, 5.9.2024](https://element.io/blog/sustainable-licensing-at-element-with-agpl), LICENSE-Dateien |
| vodozemac, libolm | Apache-2.0 | [vodozemac](https://github.com/matrix-org/vodozemac/blob/main/LICENSE), [libolm](https://gitlab.matrix.org/matrix-org/olm/-/blob/master/LICENSE) |
| Trixnity | Apache-2.0 | [LICENSE](https://gitlab.com/trixnity/trixnity/-/blob/main/LICENSE) |
| Trixnity Messenger (Aufsatz) | AGPL-3.0 | [Vortragsfolien 2025](https://matrix-2025.pages.dev/slides/slides_BCLRR3.pdf) |
| Dart-SDK `matrix` (Famedly) | AGPL-3.0, schon in Version 0.1.0; heute mit Ausnahme für den Apple App Store | [pub.dev](https://pub.dev/packages/matrix/versions/0.1.0/license), [README](https://github.com/famedly/matrix-dart-sdk) |
| matrix-react-sdk | altes Repo Apache-2.0; der Element-Nachfolger laut BWI GPL-3.0 | [BWI](https://messenger.bwi.de/copyright) |
| Element Web | bis mindestens v1.11.78 Apache-2.0; heute AGPL-3.0, GPL-3.0 oder kommerziell | LICENSE-Dateien im [Repo](https://github.com/element-hq/element-web) |
| Element Android / iOS (Classic) | früher Apache-2.0 (Android noch v1.6.22); heute AGPL-3.0 oder kommerziell | [Repo](https://github.com/element-hq/element-android) |
| Element X | Android v0.4.0 Apache-2.0, v0.7.0 AGPL-3.0; heute AGPL-3.0 oder kommerziell | [Repo](https://github.com/element-hq/element-x-android) |
| Synapse | bis Ende 2023 Apache-2.0; AGPL-3.0 seit Dezember 2023, alternativ kommerziell | [Element, 6.11.2023](https://element.io/blog/element-to-adopt-agplv3/) |

### Wer deshalb gar nicht auftauchen muss

- **Reine Serverbetreiber mit Apache-Code:** keine Weitergabe, keine Pflicht aus Abschnitt 4.
- **Betreiber von unverändertem AGPL-Synapse:** Die Netzwerkklausel ([AGPL §13](https://www.gnu.org/licenses/agpl-3.0.html)) greift bei veränderten Versionen.
- **Kunden mit kommerzieller Element-Lizenz:** Es gilt deren Vertrag, nicht die AGPL.
- **Eigenentwicklungen** auf Basis des offenen Protokolls ohne fremden Code.
- **Apps, die Apache-Code ausliefern, aber nur den Lizenztext ohne Namen zeigen.**

AGPL-Ableger müssen dagegen Quellcode anbieten. Deshalb sind Quellcode-Seiten ein eigener guter Suchpfad.

## 2. Funde im Web

### Neu gegenüber der Liste „Matrix Apps zum Pruefen“

| Produkt, Hersteller | Paket-ID | Bibliothek | Beleg | Einordnung |
|---|---|---|---|---|
| **quali.chat**, Keypair Establishment | `chat.quali.android` (100+), iOS `chat.quali.ios` | MatrixSDK (iOS), „Matrix SDK“ (Android); keine Version | [iOS](https://quali.chat/ios-third-party-notices/): „MatrixSDK … The iOS SDK to build apps compatible with Matrix … Copyright (c) 2014-2016 OpenMarket Ltd.“; [Android](https://quali.chat/android-third-party-notices/): „Matrix SDK Copyright (c) 2019 The Matrix.org Foundation C.I.C“ | **Bester Webfund.** Chat für Token-Besitzer; Matrix auf der Startseite nicht genannt. Quellcode nicht gefunden |
| **Letro**, Letro Tech GmbH (Schweiz) | `com.letro.cloudclient` (50+) | Forks von Element X iOS/Android und MAS; Synapse unverändert | [Copyright-Seite](https://www.letro.com/copyright): „All three products are derived from open-source software developed by Element Creations Ltd. and New Vector Ltd.“ | Kommerziell, für Kanzleien und Vermögensverwalter; Code laut Seite AGPL. Codeserver von hier nicht erreichbar |
| **2ecure Messenger** (Schweiz) | iOS `com.2ecure.chat`; Android laut Seite im Test | Element X v26.11.0 mit Änderungen, Synapse v1.166.0 | [Quellcode-Seite](https://2ecure.com/en/source/): „based on the open-source software Element and the open Matrix protocol“ | AGPL-Fork, laut Hersteller vollständig offen |
| **Spiral** | iOS `com.veruslogistics.messenger` | Element X iOS, matrix-rust-sdk (verändert) | [NOTICE](https://github.com/spiral-group/ios/blob/HEAD/NOTICE): „matrix-rust-sdk and matrix-rust-components-swift (Apache-2.0)“ | AGPL-Fork mit KI-Assistent, offen |

Nur quali.chat ist damit ein neuer, mutmaßlich geschlossener Kandidat. Bipe und Leveragers erschienen in der Suche als weitere offene Element-X-Forks auf GitHub, wurden aber nicht näher geprüft.

### Schon bekannte Produkte, jetzt mit Lizenzbeleg

| Produkt | Beleg |
|---|---|
| BwMessenger (BWI) | [Copyright-Seite](https://messenger.bwi.de/copyright) nennt Element Android/iOS, Element X, Matrix iOS SDK, Matrix React SDK, Matrix JS SDK. Ein Android-SDK fehlt dort |
| Luxchat | [App Third Party Notices](https://cms.luxchat.lu/app-third-party-notices/): MatrixSDK, OpenMarket Ltd |
| Luxchat4Gov | [Ministerium](https://mindigital.gouvernement.lu/fr/luxchat4gov/luxchat4gov-third-party-notices.html): gleicher Text |
| ByCS-Messenger | [Lizenzseite](https://www.bycs.de/rechtliche-dokumente/messenger/lizenz/index.html): „OSS Notice für element-hq/synapse, Version 1.131.0“, mit Quellpaketen |

## 3. Funde in den Apps selbst

Weil das Web wenig hergab, wurden die Lizenzlisten in den APKs gelesen, die andere Agenten schon von APKPure geladen hatten. Nur gelesen, nichts gestartet. Echtheit und Signaturen wurden hier nicht geprüft.

**28 Apps aus der Kandidatenliste: 24 enthalten Matrix-Code, 20 davon nennen eine Matrix-Bibliothek in der Lizenzliste.** Die Auswahl bestand aus vermuteten Matrix-Apps; die Quote gilt nicht für beliebige Apps.

### Die wichtigsten Treffer

| App (Version) | Paket-ID | Eintrag in der Lizenzliste | Datei |
|---|---|---|---|
| **AOK Mein Leben** (3.0.14) | `de.aok.digen` | `net.folivo:trixnity-client-jvm` 4.19.0, `de.connect2x:trixnity-messenger-android` 3.6.17, `…extensions-tim-android` 0.7.17 | `res/raw/aboutlibraries.json` |
| **KKH ePA / RISE** (3.3.1) | `com.rise_world.epa.kaufmaennischeKrankenkasse` | `net.folivo:trixnity-client-jvm:4.19.0` und weitere | `assets/dependencies/epaAppLicences.json` |
| **BARMER eCare / IBM** (3.5.3) | `de.barmer.ecare` | `net.folivo:trixnity-client…` 4.19.0, „Copyright 2022 Trixnity“ | `assets/ibmhealth_epa_ui_dependencies.json` |
| **ApoPortal / GEDISA** (3.1.1) | `de.gedisa.apo_connect` | Dart-Pakete `matrix`, `vodozemac`, `flutter_vodozemac` (Famedly) | `flutter_assets/NOTICES.Z` |
| **Next** (26.07.29) | `im.next.app` | `com.charungunes.rustcomponents:sdk-android` 26.07.15-p11, Quelle `git.baykartech.org/…/matrix-rust-components-kotlin`; „Embedded Element Call for Android (private fork)“, AGPL-3.0 | `assets/licensee-artifacts.json` |
| **LaoApp** (343) | `com.unitel.mocha.app` | „Matrix SDK, Copyright (c) 2019 The Matrix.org Foundation C.I.C“, „Matrix Rich Text Editor“ | `assets/open_source_licenses.html`, `res/raw/third_party_licenses` |
| **AMP.chat** (2025.12.0) | `chat.amp.messenger` | Trixnity 4.22.7, Trixnity Messenger | JSON in `classes3.dex` |
| Caritas Messenger (2023.11.0) | `care.amp.messenger.caritas` | „Matrix SDK, Copyright (c) 2016 OpenMarket Ltd“ | `assets/open_source_licenses.html` |
| Element Pro (25.06.0) | `io.element.enterprise` | `org.matrix.rustcomponents:sdk-android` 25.6.3 | `assets/licensee-artifacts.json` |
| Famedly (2.89.0), Schulchat RLP (37.0.2), Twake Chat (3.0.0) | siehe Liste | Dart-Pakete `matrix`, dazu `vodozemac` bzw. `olm` | `flutter_assets/NOTICES.Z` |

Den Standardeintrag „Matrix SDK“ von Element Android tragen außerdem ByCS, BwMessenger, BundesMessenger, UMessenger Mainz, NI2CE, Tchap, Luxchat und Luxchat4Gov.

Drei Ergebnisse stechen heraus:

- **AOK, BARMER und KKH nutzen alle Trixnity 4.19.0**, obwohl die Apps von verschiedenen Herstellern stammen. In den Vortragsfolien nennt connect2x Telekom (BARMER) und RISE als Nutzer.
- **AOK und LaoApp galten im früheren Scan als „keine Spur“.** Das betraf ältere Aptoide-Versionen (2.6.12 und 1.0.33). Die neueren Fassungen enthalten Matrix.
- **Next verweist auf einen Codeserver unter `baykartech.org`.** Der Name legt eine Verbindung zu Baykar nahe; das ist eine Schlussfolgerung, kein Beleg.

Ein AGPL-Eintrag in einer geschlossenen App beweist keinen Verstoß: Es kann eine kommerzielle Lizenz geben.

### Matrix im Code, aber nicht in der Liste

| App | Befund |
|---|---|
| **Reddit** (2026.49.0) | 562 Bibliotheken in `library_catalog.json`, kein Matrix-Eintrag. Im Code stehen aber zahlreiche Klassen unter `org/matrix/android/sdk/`. Auch die Version 2022.43.0 nennt es nicht |
| **ePost** (1.56.0) | `libmatrix_sdk_ffi.so` enthalten, kein Eintrag gefunden |
| **BundesMessengerX** (0.9.0) | Rust-SDK enthalten; `licensee-artifacts.json` nennt es nicht |
| **Acter** (1.25.18280) | Rust-SDK in `libacter.so`; die Flutter-Liste führt es nicht auf |

**Reddit zeigt die Grenze der Methode: Eine fehlende Nennung beweist nichts.** Ob das ein Lizenzverstoß wäre, lässt sich daraus nicht ableiten.

Beeper (4.70.3), getrennt geladen, nennt nur `beeper/matrix-messageformat-compose`. Ohne Matrix-Spur in Code und Liste: TK-App 11.3.1, NetSfere 6.13.0, Rocket.Chat 4.80.0 und Axiom 4.8.5.

### 18 große Apps als Gegenprobe

WhatsApp, Signal, Telegram, Slack, Discord, Teams, Zoom, Viber, Snapchat, Instagram, Facebook, Messenger, LinkedIn, Outlook, Nextcloud Talk und drei Google-Apps: kein Matrix-Eintrag, keine Matrix-Eventnamen im Klartext. Verschleierter oder nachgeladener Code bliebe unbemerkt.

## 4. Matrix-Kryptografie ohne Matrix-Chat

- **Nextcloud Talk** (`com.nextcloud.talk2`): „vodozemac 0.11.1“ in `META-INF/THIRD_PARTY_LICENSES.md`, dazu `libtalk_olm.so`. Offener Code; nur die Verschlüsselungsbibliothek, kein Hinweis auf das Matrix-Protokoll.
- **Jitsi** pflegt einen [Fork von libolm](https://github.com/jitsi/olm). Eine Herstellerliste, die libolm für ein Jitsi-Produkt nennt, fand sich nicht.

**Ein Treffer für olm oder vodozemac allein reicht deshalb nicht als Matrix-Beleg.**

## 5. Verdachtsfälle

- **Weitere Kassen-Apps von RISE** (`com.rise_world.epa.*`): vermutlich dieselbe Lizenzliste wie bei der KKH. Nicht geprüft.
- **TK-App:** Matrix ist für den TI-Messenger der TK belegt, in Version 11.3.1 aber nicht auffindbar. Möglich sind eine getrennte App, Nachladen oder ein Web-Client.

## 6. Was nicht funktioniert hat

- **Websuche:** Rund 40 Anfragen (Deutsch, Englisch, Französisch, Spanisch, Portugiesisch, Japanisch, Chinesisch) lieferten eine Handvoll brauchbarer Seiten. Anführungszeichen wurden nur ungefähr beachtet; lange Lizenzseiten sind offenbar schlecht erschlossen.
- **PDF-Handbücher und SBOMs:** kein Treffer mit Matrix-Bibliothek.
- **Direkt geprüfte Seiten ohne Matrix-Treffer:** Slack, Teams, RingCentral, NHS App, Discord, GeForce NOW, Cursor, Inflection, Vivox, Phocas, Police Luxembourg.
- **Verweigert, nicht umgangen:** ADT und Adobe Connect (403). Nicht vorhanden unter geratenen Adressen: Beeper, Reddit, Rocket.Chat (404). Nicht erreichbar: `git.postnumber.com` (Letro).
- **GitHub:** keine Codesuche und keine API; nur einzelne öffentliche Dateien wurden direkt gelesen.
- **iOS-Apps** wurden nicht untersucht.

## 7. Bewertung

| Weg | Nutzen |
|---|---|
| Lizenzseiten im Web | **Gering bis mittel.** Wenige, dafür eindeutige Treffer. Gute Suchwörter: „Vector Creations Ltd“, „third party notices“, „The iOS SDK to build apps compatible with Matrix“ |
| Quellcode-Seiten von AGPL-Forks | **Mittel.** Findet kleine kommerzielle Ableger |
| Lizenzlisten in APKs | **Hoch.** Schnell, mit Versionsnummern, ohne Dekompilieren |

**Empfehlung:** Den Scanner um diese Dateien erweitern und Lizenzliste und Code getrennt melden:

- `assets/flutter_assets/NOTICES.Z` (gzip)
- `res/raw/third_party_license_metadata` und `third_party_licenses`
- `aboutlibraries.json`, auch als JSON-Text in DEX-Dateien
- `assets/licensee-artifacts.json`, `assets/open_source_licenses.html`
- alle JSON-Dateien mit „licen“ oder „dependenc“ im Namen

Suchbegriffe: `org.matrix`, `net.folivo`, `de.connect2x`, `trixnity`, `matrix-rust-components`, `vodozemac`, `olm`, `OpenMarket Ltd`, `Matrix.org Foundation`.

Lehrreich ist Next: Dort ist die Gruppen-ID umbenannt, nur die Quelladresse verrät Matrix. Also auch URLs durchsuchen.

Rohdaten: `/tmp/claude-0/s/461435542843/scratchpad/lizenz/` (flüchtig).
