# Matrix-Einsätze über Anbieter und ihre Partner

Stand: 30. Dezember 2026. Ausgangspunkt waren die bekannten Matrix-Firmen; verfolgt wurden ihre Partner, Kunden und Ankündigungen. „Neu“ heißt: Der Name stand bei einer Stichwortsuche in keiner unserer bisherigen Notizen.

**Die drei stärksten Funde sind Neo (Behördenpost der FITKO), Pangea Chat (Sprachenlernen) und bytEM (Datenaustausch). Neo und Pangea haben offene Quelltexte mit vielen eigenen Event-Typen.** Bei Siemens fand sich kein Matrix-Beleg.

## Vorgehen

1. Mitgliederliste der Matrix.org Foundation, Ökosystemseiten (Hosting, Integrationen) sowie Sponsoren der Matrix Conference 2025 und 2026 gelesen.
2. Startseiten und, soweit vorhanden, Partner-, Kunden- und Projektseiten geöffnet: Element, Famedly, Nordeck, Awesome Technologies, Verji, Rocket.Chat, Liberbyte, Pangea, etke.cc, infra.run, IndieHosters, LU-CIX, FlatTurtle, Polychat, Moonlight Institute, B1 Systems, Veilant und Virtru.
3. „This Week in Matrix“ (TWIM): die Ausgaben von Januar 2025 bis 18. Dezember 2026 geladen, Überschriften per Skript gesichtet, rund 45 Abschnitte gelesen.
4. Spuren einen Schritt weiterverfolgt, zum Beispiel vom Anbieter Nordeck zum Projekt Neo und dessen Quelltext.

Abgerufen wurden rund 215 Seiten, dazu neun öffentliche Repositories per `git clone`. Code wurde nur gelesen, nicht ausgeführt.

**Stärke:** *hoch* = Quelltext oder Beschreibung durch den Betreiber selbst; *mittel* = konkrete Beschreibung durch den Anbieter; *schwach* = nur Logo, Name oder Absicht. Aussagen von Anbietern über sich selbst sind **Behauptungen**, auch wenn sie konkret klingen.

## Die besten neuen Einsätze jenseits von Chat

### 1. Neo: Behördenpost mit Formularen und Vorgängen (FITKO)

- **Was:** Rückfragen und Bescheide zu Online-Anträgen. Jeder Vorgang ist ein Matrix-Raum: „Each case is represented by a Matrix room“ ([Architektur, Zeile 28](https://gitlab.opencode.de/fitko/matrix-g2x/solution-architecture/-/blob/f84c8d7638dac6c00ee2c93a8a8837492993f282/05_building_block_view.md#L28)).
- **Wer:** FITKO und BMDS; gebaut von adesso, Element und Nordeck ([Projektseite](https://gitlab.opencode.de/fitko/matrix-g2x/gitlab-profile)).
- **Angebunden:** GA-Lotse (Gesundheitsamt Frankfurt) und der Empfangsclient Baden-Württemberg, vorgeführt als Live-Demos am 23.06.2026.
- **Stand:** Prototyp abgeschlossen; laut Abschlussfolien ist kein eigenes Produkt geplant. Die Zielarchitektur ZaPuK soll laut Element 2028 in Betrieb gehen ([30.06.2026](https://element.io/blog/matrix-based-zapuk-confirmed-as-a-core-component-within-germanys-deutschland-stack/)).
- **App:** iOS, Basis-ID `dev.fitko.neo`, und Web. **Eine Android-App wurde nicht gefunden.**

Eigene Typen aus dem [Neo-Rust-SDK](https://gitlab.opencode.de/fitko/matrix-g2x/neo-rust-sdk/-/tree/90ae89b3aa9f45976080ef452b65dace66103f89/crates/fitko-neo-sdk-events), im Code gelesen:

| Art | Typen |
|---|---|
| State | `dev.fitko.neo.state.meta.case.v1` |
| Nachricht, im Code definiert | `dev.fitko.neo.meta.case_id.v1`, `.button.v1`, `.infobox.v1`, `.file.v1`, `.image.v1`, `.video.v1`, `.audio.v1`, `.poll.response.v1` (alle mit `dev.fitko.neo` davor) |
| Rückfragen | Die Doku nennt `dev.fitko.neo.inquiry.message.v1`, `.inquiry.file.v1` und `.inquiry.poll.v1`. Der Rust-Code meldet stattdessen verschachtelte Namen an, etwa `dev.fitko.neo.inquiry.dev.fitko.neo.file.v1.v1` |
| Nur in der Architektur-Doku gelesen | `dev.fitko.neo.dialogue.v1`, `dev.fitko.multi.v1`, `dev.fitko.neo.inquiry.poll.v2`, `dev.fitko.neo.poll.response.v2` |
| Inhaltsbausteine, keine eigenen Events | zum Beispiel `dev.fitko.neo.label.v1`, `.title.v1`, `.hyperlink.v1`, `.poll.v1`, `.relationships.chain.v1` |

### 2. Pangea Chat: Sprachenlernen mit Kursen und Lernstand

- **Was:** Lernplattform mit Kursen, Rollenspielen, Lernauswertung und Bot. Die Firma ist Silber-Mitglied der Foundation: „Pangea uses Matrix as the basis for their language learning“ ([TWIM, 06.03.2026](https://matrix.org/blog/2026/03/06/this-week-in-matrix-2026-03-06/)).
- **Wer nutzt es:** Die Firma nennt drei begonnene Universitätsstudien (Arizona State, NYU, Alabama) ([Pangea](https://pangea.chat/about)). Das ist eine Eigenaussage.
- **Android:** [`com.talktolearn.chat`](https://play.google.com/store/apps/details?id=com.talktolearn.chat), 1.000+ Downloads. Die ID steht auch im Quelltext.
- **Quelltext:** [pangeachat/client](https://github.com/pangeachat/client/tree/65db189c5fd27c220fde8c9ec7a89d0a5f800630), AGPL 3.0. Daher eher Codeauswertung als APK-Scan.

| Art | Typen |
|---|---|
| **Raumtypen** | `p.analytics` und `p.activity.session:<Aktivitäts-ID>`. Beide werden beim Anlegen gesetzt: [Analyse](https://github.com/pangeachat/client/blob/65db189c5fd27c220fde8c9ec7a89d0a5f800630/lib/features/analytics/client_analytics_extension.dart#L156), [Aktivität](https://github.com/pangeachat/client/blob/65db189c5fd27c220fde8c9ec7a89d0a5f800630/lib/routes/chat/activity_sessions/launch_activity_session.dart#L140) |
| State, an der Aufrufstelle gesehen | `pangea.course_plan`, `pangea.course_settings`, `pangea.teacher_mode`, `pangea.activity_plan`, `pangea.activity_roles`, `pangea.activity_room_ids`, `pangea.analytics_settings` |
| Art nicht einzeln geprüft | unter anderem `pangea.construct`, `.record`, `.representation`, `.tokens`, `.call`, `.course_missions`, `.course_progress`, `.course_management`, `.session_xp`, `.can_do_stars`, `.orchestrator_output`, `p.course_user` |

Vollständige Liste: [pangea_event_types.dart](https://github.com/pangeachat/client/blob/65db189c5fd27c220fde8c9ec7a89d0a5f800630/lib/routes/chat/events/constants/pangea_event_types.dart).

### 3. bytEM und OUDEA: Datenmarkt über Föderation (Liberbyte)

- **Was:** Datensätze anbieten, finden und liefern. Matrix dient „not primarily for communication, but as the underlying infrastructure for a federated data exchange architecture“ ([TWIM, 09.10.2026](https://matrix.org/blog/2026/10/09/this-week-in-matrix-2026-10-09/)).
- **Wie:** Es gibt Angebots- und Nachfrageräume; ein Bot schreibt den Raumzustand ([Glossar](https://github.com/liberbyte/bytEM-installer/blob/2db56e8a71ff5426cc10a75ce5abbf017c3b0cff/GLOSSARY.md)).
- **Live:** [cities.app](https://bytem.de.cities.app/) mit Trinkwasserdaten. Umwelt, Strom und Firmendaten sind als Alpha-Demos angekündigt ([Liberbyte](https://www.liberbyte.com/indexes.html)).
- **Eigene Typen:** wahrscheinlich, aber bewusst nicht veröffentlicht: „without publishing private bytEM event/state layouts“ ([OUDEA](https://oudea.org/)). Der Installer lädt fertige Docker-Images; diese wurden nicht untersucht.

### 4. PflegeKIonTour: KI-Agenten schreiben Wundberichte

- **Was:** Abstimmung über Matrix, KI-Agenten entwerfen den Bericht, die Pflegekraft gibt ihn frei, danach geht er strukturiert (FHIR) ins Pflegesystem.
- **Wer:** Awesome Technologies, Hochschule Hof (Leitung), C&S; gefördert vom Bundesforschungsministerium, 01.05.2026 bis 31.10.2027.
- **Beleg:** „Der Messenger setzt auf dem Matrix-Protokoll auf“; genutzt wird der TI-Messenger oder der Caritas Messenger ([Projektseite](https://awesome-technologies.de/innovation-pflege-ki-on-tour/)).
- **Android:** `care.amp.messenger.caritas` (schon auf unserer Liste). Dass die App die Agentenfunktion enthält, ist nicht belegt.

### 5. Aurea: gemeinsames Erinnerungstagebuch

- **Was:** Ereignisse mit Text, Fotos und Orten als Sternkarte. Der Entwickler schreibt ausdrücklich, es sei keine Chat-App ([TWIM, 11.12.2026](https://matrix.org/blog/2026/12/11/this-week-in-matrix-2026-12-11/)).
- **Beleg:** „Powered by the open, decentralized Matrix protocol“ ([Google Play](https://play.google.com/store/apps/details?id=com.ncdev.aurea)).
- **Android:** `com.ncdev.aurea`, 10+ Downloads. Eigene Typen sind naheliegend, aber nicht geprüft; einen Quelltext-Link nennt die Ankündigung nicht. **Bester neuer APK-Kandidat.**

### 6. Verji: Fallräume und Unterschriften mit BankID (Norwegen)

- **Was:** Räume je Fall, Projekt oder Firma, Gäste mit BankID-Prüfung, Dokumente per BankID unterschreiben ([Verji](https://verji.com/)).
- **Kunden laut Verji:** Kommune Sandefjord mit „egne rom rundt hvert barn“ (eigene Räume je Kind) für Eltern, Schule und Fachleute ([14.12.2026](https://verji.com/sandefjord-kommune)); dazu Anwälte, Prüfer und Buchhalter ([Kundenseite](https://verji.com/kundehistorier/)).
- **Beleg:** „The core of Verji is based on Matrix“ ([Technikseite](https://verji.no/en/overview-of-technology-and-security-in-verji)).
- **Android:** Paketname nicht gefunden; zwei geratene IDs ergaben 404. iOS: [Verji](https://apps.apple.com/us/app/verji/id1558512305).

## Tabelle: Anbieter, Partner, Einsatz

| Anbieter | Partner oder Kunde | Einsatz | Beleg | Stärke |
|---|---|---|---|---|
| Nordeck, adesso, Element | FITKO, Gesundheitsamt Frankfurt, Baden-Württemberg | Neo, siehe oben | [Projektseite](https://gitlab.opencode.de/fitko/matrix-g2x/gitlab-profile), 2026 | hoch |
| Pangea Chat | drei US-Universitäten | Sprachenlernen | Quelltext, siehe oben | hoch (Technik), mittel (Kunden) |
| Liberbyte | noch keine Kunden genannt | Datenaustausch | siehe oben | hoch |
| Awesome Technologies | Hochschule Hof, C&S | KI-Wundberichte | siehe oben | mittel |
| Awesome Technologies | Cherry Digital Health, Concat | TI-Messenger unter eigener Marke | „bieten auf dieser Basis heute TI-Messenger unter eigener Marke an“ ([Plattformpartner](https://awesome-technologies.de/plattformpartner/)) | mittel; **bestätigt unseren früheren Verdacht zu Cherry** und klärt den Zulieferer von Concat |
| Verji | Kommune Sandefjord, Kanzleien | Fallräume, BankID | siehe oben | mittel |
| Element | CompuGroup Medical (CGM) | CGM TI-Messenger und CGM Messenger, „both built on the Matrix open standard“; Einbettung in Medizingeräte und IoT nur als Möglichkeit genannt | [10.06.2026](https://element.io/blog/compugroup-medical-cgm-and-element-partner-to-transform-healthcare-communications/) | mittel; Paketnamen nicht gefunden |
| Element | Virtru | Zugriff auf Räume nach Freigabestufe und Nationalität, Entzug „typically within minutes“; nutzt den Policy Server (MSC4284) | [Virtru](https://www.virtru.com/partners/technology/element), ohne Datum | mittel |
| Element | Cord3, Veilant, IBM SiXworks, Everforth ECS, General Dynamics, Leidos, Raytheon | Partner und Integratoren, vor allem Verteidigung | „We've also leaned into partnerships this year“ ([22.12.2026](https://element.io/blog/elements-year-in-review-interoperability-in-the-real-world/)) | schwach, keine Projekte genannt |
| Element | ENTSO-E (europäische Stromnetzbetreiber) | „uses Element for its critical communication“ | [Element](https://element.io/en/sectors/mission-critical-communications), ohne Datum | mittel |
| Element | Arawa, Adullact, Déclic | Föderation französischer Kommunen (Adullact und Déclic waren bekannt, Arawa ist neu) | [23.09.2026](https://element.io/blog/element-partners-with-arawa-to-bring-sovereign-open-standard-federated-communications-to-french-local-authorities/) | mittel |
| Element | Victoria Police, Australian Federal Police, US Space Force | Kein Projekt beschrieben | nur Logos auf der [Blaulichtseite](https://element.io/en/sectors/interoperable-blue-light-emergency-services) | schwach |
| Rocket.Chat | Damovo, mit Mitel und Pexip | Militärpaket für Koalitionen; spricht Matrix und XMPP und „can also integrate with TAK and ATAK situational awareness systems“ | [IT Brief, 10.11.2026](https://itbrief.co.uk/story/damovo-unveils-defence-comms-platform-for-coalition-ops) | mittel; **dass Lagedaten über Matrix laufen, steht dort nicht** |
| Famedly | samedi | TI-Messenger als Modul im Patientenportal | [Interview, 01.10.2024](https://www.famedly.com/blog/famedly-samedi-ti-messenger-partnerschaft) | mittel; Umsetzung unklar |
| Famedly | x-tention | „bereits in das x-tention Patientenportal integriert“ | [Famedly](https://www.famedly.com/blog/ti-messenger-kis-integration), ohne Datum | mittel; **stützt den Verdacht zum xt4health Messenger** |
| Famedly | BWI | Neuer Homeserver Arminius, noch nicht einsatzbereit | [TWIM, 06.11.2026](https://matrix.org/blog/2026/11/06/this-week-in-matrix-2026-11-06/) | hoch |
| LU-CIX | Digitalministerium und Handelskammer Luxemburg | Luxchat in drei Varianten: 4Gov, 4Pro, privat | [TWIM, 21.11.2025](https://matrix.org/blog/2025/11/21/this-week-in-matrix-2025-11-21/) | hoch; 4Pro ist weniger bekannt |
| etke.cc | „Federal Ministry Of Defence“ | nicht beschrieben, Land nicht genannt | nur Logo auf [etke.cc](https://etke.cc/) | schwach |

## Kleinere Funde aus „This Week in Matrix“

| Produkt | Einsatz | Beleg |
|---|---|---|
| Oh Dear | Website-Überwachung schickt Alarme in Matrix-Räume | [11.12.2026](https://matrix.org/blog/2026/12/11/this-week-in-matrix-2026-12-11/) |
| matrix-for-ai | Jeder KI-Agent bekommt ein eigenes Matrix-Konto | [11.12.2026](https://matrix.org/blog/2026/12/11/this-week-in-matrix-2026-12-11/) |
| Drupal mit Matrix (Freelock) | Website-Kommentare und Matrix-Räume laufen in beide Richtungen zusammen | [18.12.2026](https://matrix.org/blog/2026/12/18/this-week-in-matrix-2026-12-18/) |
| Solidar App | Bluesky-Ableger mit privaten Nachrichten über Matrix; als Web-App beschrieben, keine Play-Seite gefunden | [20.03.2026](https://matrix.org/blog/2026/03/20/this-week-in-matrix-2026-03-20/) |
| Venoom | Bluesky- und Matrix-Client in einem, Android-Testversion angekündigt | [11.09.2026](https://matrix.org/blog/2026/09/11/this-week-in-matrix-2026-09-11/) |
| djangomatrixappservice | Kernbaustein von Alertrix (Feuerwehr), jetzt neu geschrieben | [09.10.2026](https://matrix.org/blog/2026/10/09/this-week-in-matrix-2026-10-09/) |
| Expenses Widget | Gemeinsame Ausgaben in einem Raum abrechnen | [27.02.2026](https://matrix.org/blog/2026/02/27/this-week-in-matrix-2026-02-27/) |
| godot-matrix-rtc | Mehrspieler-Spiele als Widget im Raum | [20.02.2026](https://matrix.org/blog/2026/02/20/this-week-in-matrix-2026-02-20/) |

## Siemens

**Kein öffentlicher Matrix-Beleg in dieser Runde.** Das Wort „Siemens“ kam in den geladenen Seiten nur einmal vor: als Logo auf der Startseite von [FlatTurtle](https://flatturtle.com/). FlatTurtle ist Silber-Mitglied der Matrix.org Foundation, verkauft aber WLAN, Bildschirme und Gebäude-IT; Matrix kommt auf der Seite nicht vor. **Das Logo ist daher kein Hinweis auf Matrix bei Siemens.** Eine zusätzliche Websuche nach Siemens und Matrix brachte ebenfalls nichts.

## Android-Pakete für den Scan

| Paket | App | Warum |
|---|---|---|
| `com.ncdev.aurea` | Aurea | Kein Chat, Matrix belegt, Typen unbekannt |
| `com.talktolearn.chat` | Pangea Chat | Kontrollprobe: Die Typen stehen im offenen Code |

Noch ohne Paketnamen: Verji, CGM Messenger, CGM TI-Messenger, Luxchat4Pro, Venoom.

Suchmuster für künftige Scans: `dev.fitko.neo.`, `dev.fitko.multi.`, `pangea.`, `p.activity.session`, `p.analytics`.

## Grenzen

- **Nicht erreichbar oder gesperrt:** connect2x (Seite ohne lesbaren Text), Ercom (Zertifikatsfehler), Roke (403), Partnerforce (Abbruch), Meedio unter `meedio.io` und Unomed (Verbindungsfehler oder leere Seite). Dort wurde nicht weiter versucht.
- **Nicht oder kaum geprüft:** eigene Seiten von BWI, IONOS, STACKIT, Univention, Bundesdruckerei, Linagora, KDE, GNOME, akquinet, Connext, Mozilla, DINUM und der Element-Partner wie Leidos oder General Dynamics. Bei Fairkom und Automattic wurde kein Kunde verfolgt. Die Sponsoren der Konferenz 2024 wurden nicht gesondert gelesen.
- **TWIM:** Überschriften wurden gefiltert, nicht jede Ausgabe ganz gelesen. Einzelne Projekte können fehlen.
- **Regelverstoß bei opencode.de:** Die Projektliste der Gruppe wurde einmal über `/api/` abgefragt, bevor die robots.txt gelesen war. Diese sperrt `/api/`. Danach wurde die Schnittstelle nicht mehr genutzt; die geklonten Projekte sind auch auf der öffentlichen Projektseite verlinkt. Auch zwei PDF-Dateien von fitko.de und docs.fitko.de wurden im selben Schritt wie die robots.txt-Prüfung geladen; fitko.de lieferte dabei keine lesbare robots.txt.
- **Eigene Typen** bei Neo und Pangea stehen im Quelltext. Ob sie im Betrieb gesendet werden, wurde nicht getestet.
- Keine APK wurde geladen oder untersucht.
