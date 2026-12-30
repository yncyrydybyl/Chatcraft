# Matrix-Nutzer über Ausschreibungen, Stellenanzeigen und Vorträge

Stand: 30. Dezember 2026. Kurze Suche nach leicht erreichbaren Funden, keine Vollerhebung. „Neu“ heißt: steht nicht in der Liste „Matrix Apps zum Pruefen.md“ mit ihren 28 Apps, Kontrollproben und Randnotizen.

**Ergiebigste Quelle waren die Programme der Matrix Conference, vor allem 2026. Als APK-Kandidaten kommen zwei Apps hinzu: Axiom von Labrys (Matrix belegt) und Filament (nur Dritte).** Ausschreibungen bestätigten meist Bekanntes.

## Methode

- **TED:** offizielle Such-API ohne Schlüssel, 18 Volltextabfragen. Beschreibungstexte von 14 Bekanntmachungen über dieselbe API angefordert; bei älteren kamen teils keine Texte.
- **Frankreich:** offene BOAMP-Datenbank. **Schweiz:** Such-API von simap.ch, eine Abfrage „Matrix Messenger“, erste 20 Treffer.
- **Vorträge:** Programmdaten der Matrix Conference 2024, 2025 und 2026 (zusammen rund 180 Einträge) sowie FOSDEM 2023 bis 2026. Gelesen wurden Titel und Kurzfassungen, keine Videos und nur vereinzelt Folien.
- **Stellen:** vier Websuchen, danach einzelne Anzeigen geöffnet.
- **Zählregel:** Ein Fund zählt nur, wenn die Quelle eindeutig das Protokoll meint.

## Neue Funde

### Mit eigener App oder eigenem Client

| Organisation, Produkt | Wofür | Beleg | Datum | App |
|---|---|---|---|---|
| **Labrys Technologies (UK), Axiom** | Militärische Führungssoftware (C2) mit verschlüsselter Kommunikation | „The fourth version introduces full end-to-end encryption using the Matrix protocol“ ([UK Defence Journal](https://ukdefencejournal.org.uk/british-firm-unveils-encrypted-phone-app-for-commanders/)); dazu ein [Vortrag 2026](https://cfp.2026.matrix.org/matrix-conference-2026/talk/3PYU7E/) | 07.10.2026; Version 4 für November angekündigt | [`tech.labrys.axiom.android`](https://play.google.com/store/apps/details?id=tech.labrys.axiom.android) (50+ Downloads, Stand 11.12.2026), dazu [`tech.labrys.axiom.demo`](https://play.google.com/store/apps/details?id=tech.labrys.axiom.demo) („Axiom X“, 1.000+, Stand 17.09.2026). Ob die erste App schon Version 4 ist, ist ungeprüft |
| **Serpro und Universität UFC (Brasilien), MSG GOV** | Messenger der Bundesregierung, mit gov.br-Anmeldung und eigener Post-Quanten-Erweiterung | „a Matrix-based messaging platform for the Brazilian federal government“ ([Vortrag](https://cfp.2026.matrix.org/matrix-conference-2026/talk/LNVNTW/), [Kryptografie](https://cfp.2026.matrix.org/matrix-conference-2026/talk/TZ8ZYX/)) | 22.10.2026 | Keine Play-Seite gefunden. Laut Suchauszug aus [Tecnoblog](https://tecnoblog.net/noticias/abin-regulamenta-app-de-mensagens-para-substituir-whatsapp-em-orgaos-publicos/) ist die Weitergabe der App untersagt; daher kein APK-Kandidat |
| **Acter (Dänemark), Acter** | Organisieren für Vereine und Aktivisten: Aufgaben, Termine, Updates | „a mobile-first organzing app based on Matrix“ ([Vortrag](https://cfp.matrix.org/matrixconf2024/talk/MTZJQL/)) | 21.09.2024 | `global.acter.a3` laut [Quellcode](https://github.com/acterglobal/a3); Play-Seite nicht gefunden (404). Code offen, daher gute Kontrollprobe |
| **WorkAdventure (Frankreich)** | Virtuelle Büros und Veranstaltungen | „we decided to migrate the chat system from XMPP to Matrix“ ([Vortrag](https://cfp.matrix.org/matrixconf2024/talk/HGUKQV/)) | 21.09.2024 | Web-Client; keine Android-App gefunden |
| **BreakFree (USA)** | App-Blocker, der Instagram-Nachrichten über eine Matrix-Bridge erhält | „an app blocker with a texting layer built on Matrix“ ([Vortrag](https://cfp.2026.matrix.org/matrix-conference-2026/talk/TDZNKE/)) | 22.10.2026 | iOS `com.break-free.app`; Android nicht gefunden |
| **Gua** | Versuchs-Messenger mit WhatsApp-artiger Bedienung | „an experimental Matrix-based messenger“ auf Basis der Element-Clients ([Vortrag](https://cfp.2026.matrix.org/matrix-conference-2026/talk/FEBUFM/)) | 22.10.2026 | Paketname nicht gesucht |

### Behörden, Infrastruktur und Einbettungen

| Organisation, Produkt | Wofür | Beleg | Datum |
|---|---|---|---|
| **FITKO** (Auftragnehmer adesso SE; vermutlich das im [Vortrag 2026](https://cfp.2026.matrix.org/matrix-conference-2026/talk/EYBZT9/) genannte „Project Neo“) | Kommunikation zwischen Behörden und Bürgern oder Firmen | Auftrag umfasst „Erstellung von notwendigen Erweiterungen der Matrix-Spezifikation (MSCs)“ und die Anbindung von Fachverfahren ([TED 408023-2025](https://ted.europa.eu/de/notice/-/detail/408023-2025), Ausschreibung [30577-2025](https://ted.europa.eu/de/notice/-/detail/30577-2025)) | Vergabe 25.06.2025 |
| **ELGA GmbH und Stadt Wien (Österreich)** | Nationaler Messenger-Standard im Gesundheitswesen | ELGA „began drafting a standardized specification for adopting the Matrix protocol“; Wien führt einen größeren Pilotversuch durch ([Vortrag von Famedly](https://cfp.2026.matrix.org/matrix-conference-2026/talk/AWDD8K/)) | 22.10.2026 |
| **Salzburger Landeskliniken, „Medspeak“** | Pilot zwischen Klinik und Praxen, mit Famedly und x-tention | dieselbe Quelle; Medspeak ist „a grassroots Matrix server initiative“ | 22.10.2026 |
| **Waldur (Estland)** | Chat je Projekt in einer Verwaltungsplattform für Cloud und Hochleistungsrechnen | „a Matrix integration for Waldur using the Application Service API, giving every project its own room“ ([Vortrag](https://cfp.2026.matrix.org/matrix-conference-2026/talk/E9YU9X/)) | 21.10.2026, erste Testnutzer |
| **Europäische Kommission** | Neuer Dienst im digitalen Arbeitsplatz | „powered by Matrix / Element“ ([Vortrag](https://cfp.2026.matrix.org/matrix-conference-2026/talk/YHV8XB/)) | 21.10.2026 |
| **Niederländisches Verteidigungsministerium** und Partner | Archivierbare Behördenkommunikation | „we are launching a Matrix-based solution“ ([Vortrag](https://cfp.2026.matrix.org/matrix-conference-2026/talk/KS3A8F/)) | 22.10.2026, Start |
| **eSam und Trafikverket (Schweden)** | Föderation zwischen Behörden; Trafikverket nutzt Rocket.Chat | Alle 42 Mitglieder empfehlen Matrix „as the open standard for federation between chat solutions“ ([Matrix.org](https://matrix.org/blog/2026/12/swedens-esam-recommends-matrix/)) | Beschluss 04.12.2026 |
| **Tele2 (Schweden), Samarbete / Collaborate** | Kommunikationspaket für Behörden | Element wird „provided by Tele2 as part of a new service“ ([Element](https://element.io/blog/element-signs-partnership-deal-with-tele2-for-secure-collaboration/)) | 08.04.2024 |
| **Adullact und Déclic (Frankreich)** | Messenger-Föderation für Kommunen | „fédération Matrix“, Pflege durch Element ([Localtis](https://localtis.banquedesterritoires.fr/bibliotheque-des-actualites/declic-et-ladullact-lancent-une-messagerie-instantanee-dediee-aux-collectivites)) | Start 14.09.2026 |
| **Charité Berlin** (Auftragnehmer Famedly) | TI-Messenger mit Anbindung an Klinik- und Bildsysteme sowie Patientenportal | Ausschreibung [119173-2025](https://ted.europa.eu/de/notice/-/detail/119173-2025), Vergabe [794015-2025](https://ted.europa.eu/de/notice/-/detail/794015-2025) | Vergabe 01.12.2025 |
| **XiVO (Frankreich)** | Telefonanlage in Element | Bridge „built as a Synapse module for now“ ([Vortrag](https://cfp.2025.matrix.org/matrix-conf-2025/talk/CYXHGK/)) | 16.10.2025 |
| **Alertrix (Deutschland)** | Rückmeldung und Koordination bei Feuerwehren | „Alertrix aims to extend matrix with this functionality“ ([Vortrag](https://cfp.matrix.org/matrixconf2024/talk/WQERYB/)) | 20.09.2024, Entwicklungsprojekt |
| **Ridgeline International (USA)** | Schutz vor digitaler Überwachung | „Ridgeline’s partnership with Element and its integration into Ridgeline’s suite“ ([Vortrag](https://cfp.matrix.org/matrixconf2024/talk/JMST7E/)) | 20.09.2024 |
| **Mondsimulation in der LUNA-Anlage der ESA** | Medizinische Anleitung bei 20 Sekunden Verzögerung | „Matrix/Element carrying clinical guidance“ in „a tiny, structured grammar“ ([Vortrag](https://cfp.2025.matrix.org/matrix-conf-2025/talk/PUUXDL/)) | 16.10.2025, Versuch |

### Bekannte Produkte, neue Vergabedaten

| Käufer | Gegenstand | Gewinner | Quelle |
|---|---|---|---|
| Techniker Krankenkasse | TI-Messenger | Famedly | [763199-2024](https://ted.europa.eu/de/notice/-/detail/763199-2024), 13.12.2024 |
| BARMER | TI-Messenger | T-Systems International | [691572-2024](https://ted.europa.eu/de/notice/-/detail/691572-2024), 13.11.2024 |
| Mobil ISC | ePA-Vertrag; TED-Suche nach „TI-Messenger“ trifft ihn | RISE | [5759-2026](https://ted.europa.eu/de/notice/-/detail/5759-2026), 07.01.2026 |
| BWI | Schutzsoftware („App Shielding“) für mobile Apps; TED-Suche nach „BundesMessenger“ trifft ihn | Promon AS | [477954-2025](https://ted.europa.eu/de/notice/-/detail/477954-2025), 22.07.2025 |
| DINUM (Frankreich) | Betrieb und Entwicklung von Tchap | New Vector (heute Element) | [BOAMP 21-116814](https://www.boamp.fr/pages/avis/?q=idweb:21-116814), 01.09.2021 |
| Schulministerium NRW | LOGINEO NRW Messenger, „auf der Basis eines Matrix-Servers und der App Element“, etwa 1.800 Schulen | nicht genannt | [201099-2024](https://ted.europa.eu/de/notice/-/detail/201099-2024), 05.04.2024; laut Titel Aufhebung |

Die Promon-Vergabe ist für das APK-Vorhaben wichtig: Falls der Schutz in BwMessenger oder BundesMessenger eingebaut wird, dürfte eine statische Analyse neuerer Versionen schwieriger werden. Das ist eine Schlussfolgerung, kein geprüfter Befund.

## Verdachtsfälle

- **Filament** (Filament Industries, USA; `im.filament.app`, 500+ Downloads, Play-Stand 21.12.2026): Gruppenchat für Menschen und KI-Agenten. Ein [Verzeichnis](https://completeaitraining.com/ai-tools/filament/) schreibt „It runs on the Matrix protocol and is built with Rust“. Ein Suchauszug zur [Stellenseite](https://filament.dm/backend-engineer) nannte eine veränderte Synapse-Version; die Seite selbst enthielt das beim Abruf nicht mehr. Filament hat nach eigener Angabe im August 2026 die Richtung gewechselt. Ob die heutige App noch Matrix nutzt, ist offen. Die Seite fordert Leser auf, ältere Inhalte zu ignorieren; das wurde hier nicht befolgt, der ältere Hinweis steht bewusst mit da.
- **Ungenannter öffentlicher Auftraggeber** (Digital Associates, Bonn): „entwickelt das Admin-Portal einer Messenger-Plattform auf Basis des Matrix-Protokolls mit Synapse weiter“ ([Anzeige](https://www.freelancermap.de/projekt/deed-backend-developer-python-matrix), 14.12.2026). Matrix ist belegt, der Auftraggeber nicht. Es kann ein bekanntes Projekt sein.
- **Zwei ungenannte Endkunden** suchen Kotlin-Entwickler mit Matrix-Erfahrung ab Januar 2027: über [Darize](https://www.freelancermap.de/projekt/senior-kotlin-kmp-developer-m-w-d-ti-messenger-sdk-id-30836) (TI-Messenger-SDK) und [percision services](https://www.freelancermap.de/projekt/kotlin-entwickler-m-w-d-erfahrung-verschluesselungsverfahren-olm-megolm) (Olm/MegOlm). Beide Anzeigen ähneln sich stark und könnten denselben Kunden betreffen.
- **Berliner Start-up auf Founderio:** Laut Suchauszug sind Kenntnisse zu matrix.org ein Pluspunkt. Die [Anzeige](https://www.founderio.com/startup/3823667/career) war gesperrt (403), der Name blieb unbekannt.
- **Trixnity in fremden Apps:** Das SDK stecke „in multiple Matrix-based messengers, though you’d only know it by digging into app license disclosures“ ([Vortrag](https://cfp.2025.matrix.org/matrix-conf-2025/talk/BCLRR3/)). Das ist eine Herstellerangabe, aber ein brauchbares Suchmerkmal.
- **Hochschulplattform:** Ein [Vortrag 2025](https://cfp.2025.matrix.org/matrix-conf-2025/talk/MLHCY7/) beschreibt eine angepasste Element-Lösung für Tausende Studierende, nennt die Hochschule in der Kurzfassung aber nicht.

## Geprüft und verworfen

- **Schweizer Polizei, „Secure Messenger“:** ging 2026 an Threema für 4,92 Mio. CHF ([simap](https://www.simap.ch), Projekt 32725). Kein Matrix.
- **Britisches „Matrix Programme“:** Verwaltungssoftware mehrerer Ministerien, nicht das Protokoll.
- **„Element“ plus „Synapse“ auf TED:** 135 Treffer, die gesichteten 25 waren Bau, Labor, Reinigung und Ähnliches. Die Kombination ist unbrauchbar.
- **Métropole de Lyon:** Vergabe mit Instant Messaging an Apitech (2021), ohne Hinweis auf Matrix in den abgerufenen Feldern.

## Was nicht ging

- **TED-Webseiten** antworteten auf direkte Abrufe leer (HTTP 202), vermutlich eine Bot-Prüfung. Nicht umgangen; Zitate stammen aus der offiziellen API. Die TED-Links oben sind aus den Nummern gebildet und nicht einzeln geöffnet.
- **TED-Altbestand:** Für mehrere Bekanntmachungen bis 2022 lieferte die API keinen Beschreibungstext, etwa zwei gematik-Aufträge und frühe LOGINEO-Vergaben.
- **service.bund.de:** Die versuchte Suchadresse gab 404. **oeffentlichevergabe.de** lieferte nur eine Weiterleitung und wurde nicht weiter untersucht. **evergabe** wurde nicht geprüft.
- **UK, Niederlande, Schweden:** nur eine Websuche, keine Portalabfrage. Kein Matrix-Treffer; das sagt wenig aus.
- **Stellenbörsen:** Die Suche zeigt fast nur Element und Famedly. Zwei weitere Anzeigen waren gelöscht (404).
- **Vergabeunterlagen:** Leistungsverzeichnisse liegen meist als Anhang auf Vergabeplattformen und sind in keiner dieser Suchen enthalten. Matrix-Vorgaben stehen oft nur dort.
- **FOSDEM 2026:** Das Programm wurde nur nach Stichwörtern gefiltert.
- **APKs:** keine heruntergeladen oder untersucht.

## Lohnender nächster Schritt

1. **`tech.labrys.axiom.android` und `im.filament.app` in die Prüfliste aufnehmen.** Axiom zuerst: geschlossen, militärischer Einsatz, Matrix öffentlich belegt. Eigene Event-Typen für Lage- oder Auftragsdaten sind denkbar, aber nicht belegt. Bei Filament klärt die APK zugleich, ob Matrix noch drinsteckt.
2. **In APKs und Lizenzhinweisen nach Trixnity suchen**, nicht nur nach `org.matrix.*`.
3. **Projekt der FITKO auf Open CoDE ansehen** ([matrix-g2x](https://gitlab.opencode.de/fitko/matrix-g2x), [Pilot](https://gitlab.opencode.de/fitko/g2x-matrix-pilot); Links aus den Vorträgen, nicht geöffnet): Der Auftrag verlangt Matrix-Erweiterungen und die Anbindung von Fachverfahren. Dort sind Event-Typen jenseits von Chat am ehesten öffentlich nachlesbar.
4. **Folien und Videos 2026** von Labrys, MSG GOV, Waldur und Famedly/ELGA auswerten.

> **Nachtrag 30.12.2026:** MSG GOV hat doch einen Eintrag bei Google Play (`br.gov.comunicacaosegura`), siehe `suedamerika.md`. Nicht gescannt, weil die Verordnung die App als „material de acesso restrito“ bezeichnet.
