# Siemens und das Matrix-Protokoll: öffentliche Belege

Stand: 30.12.2026. Nur öffentliche Quellen. Rohdaten: `/tmp/claude-0/s/461435542843/scratchpad/siemens/` (flüchtig).

## Kurzfazit

- **Kein öffentlicher Beleg**, dass Siemens Matrix in einem Produkt, als internen Messenger oder als Kunde/Sponsor/Mitglied von Element bzw. der Matrix.org Foundation nutzt.
- **Ein belegter, aber schmaler Berührungspunkt:** Das Open-Source-Projekt Eclipse SW360 ("Developed at Siemens and Bosch") nennt einen Matrix-Raum als Kontaktweg. Eingetragen wurde er in Commits mit @siemens.com-Adresse. Den Matrix-Server betreibt die Eclipse Foundation, nicht Siemens.
- **Ein ungeklärter Hinweis:** ein DNS-Name `matrix.siemens-healthineers.com`. Er beweist nichts, "Matrix" kann dort vieles heißen.

## Funde

### 1. Eclipse SW360: Matrix-Raum als Projektkanal (BESTÄTIGT als Community-Nutzung, INDIREKT für Siemens)

- Siemens über SW360: "Developed at Siemens and Bosch, it is now under the stewardship of the Eclipse Foundation." <https://opensource.siemens.com/projects/community> (abgerufen 30.12.2026)
- Projektseite zum Google Summer of Code 2025 und 2026: "Matrix group", Link auf `#technology.sw360-general:matrix.eclipse.org`. <https://eclipse.dev/sw360/gsoc/gsoc-projects-2026/>
- Beide Einträge stammen aus Commits mit Autorenadresse @siemens.com: 09.02.2025 ([7a04fba](https://github.com/eclipse-sw360/sw360.website/commit/7a04fba)) und 31.01.2026 ([4e87f98](https://github.com/eclipse-sw360/sw360.website/commit/4e87f98)).
- Gewicht von Siemens im Projekt: 1.430 von 4.011 Commits im Hauptrepo mit Siemens-Adresse (2018 bis 2026, davon 292 im Jahr 2026).
- Eclipse führt einen SW360-Space mit Räumen u. a. für Entwicklung, UI und Steering Committee; "General" zeigt 218 Personen. <https://chat.eclipse.org/docs/rooms/>. Der Dienst basiert auf Synapse und Element Web.
- Siemens ist "Contributing Member" der Eclipse Foundation: <https://opensource.siemens.com/memberships/>
- **Grenze:** Belegt ist, dass Siemens-Beitragende Außenstehende in einen Matrix-Raum einladen. Nicht belegt sind eigener Server, Produkt oder interne Nutzung. Die README von SW360 wirbt weiterhin für Slack.

### 2. Eclipse Tractus-X / Catena-X (INDIREKT, schwach)

- Tractus-X koordiniert sich über Matrix-Räume bei Eclipse, z. B. Release-Hinweis vom 01.10.2025 mit "Eclipse Matrix Channel". <https://github.com/eclipse-tractusx/eclipse-tractusx.github.io>
- Im selben Dokumentations-Repo: 144 von 7.039 Commits mit @siemens.com-Adresse (2023 bis 2026), die gesichteten betreffen Fachinhalte (z. B. CBAM), nicht Matrix.
- Dass diese Beitragenden die Räume nutzen, ist naheliegend, aber nicht belegt. Die Datenräume selbst laufen nicht über Matrix, soweit gesehen.

### 3. DNS-Name `matrix.siemens-healthineers.com` (UNGEKLÄRT, höchstens schwacher Verdacht)

- Der Name steht im öffentlichen DNS und zeigt auf eine private, von außen nicht erreichbare Adresse (abgefragt 30.12.2026). Ein Zufallsname in derselben Zone existiert nicht, es ist also ein gezielter Eintrag und kein Platzhalter.
- Keine Matrix-typischen Einträge dazu: kein SRV-Eintrag, kein `.well-known` auf der Hauptdomain, kein Zertifikat bei Cert Spotter gefunden.
- **Dagegen:** Healthineers verwendet "Matrix" für MRT-Spulentechnik (Tim/Matrix) und wie jeder Konzern für Organisations- und Berechtigungsmatrizen. Nicht als Beleg zitieren. Es wurde nicht auf den Host zugegriffen.

### 4. Kleinkram (kein Beleg)

- coreboot: Siemens nennt es als Projekt, an dem es mitarbeitet; coreboot verlinkt einen Raum `#coreboot:matrix.org`. Kein Siemens-Bezug des Raums.
- Mendix-Forum: Eine Frage "Add Matrix.org Chat to Mendix" (offenbar von einem Anwender mit eigenem Matrix-Server). Nur Suchtreffer, Seite nicht lesbar, kein Mendix-Produkt. <https://community.mendix.com/link/space/app-development/questions/111042>

## Verworfene Falschtreffer

- `element.siemens.io`: gehört zum Designsystem "Siemens Element" (`github.com/siemens/element`), nicht zum Messenger Element.
- `chat.siemens.com`: existiert mit Zertifikaten, aber ohne erkennbaren Matrix-Bezug; Zweck nicht geprüft.
- "Safety Matrix" (SIMATIC), "Matrix Technologies, Inc." (Partner), "Azure Synapse" und "matrix environment" in Stellenanzeigen.
- OpenAlex: Arbeiten mit Siemens-Affiliation zu "Matrix protocol" betreffen Laboranalytik und Energiehandel. Die Energiehandels-Treffer wurden nur an verwandten arXiv-Fassungen gegengeprüft: kein "Matrix" im Text.

## Gesucht, nichts gefunden

| Bereich | Umfang | Ergebnis |
|---|---|---|
| Commits in Matrix-Projekten | 37 Repos, rund 426.000 Commits (mit Doppelungen durch Forks), u. a. Synapse, Element Web/X/Call, JS-/Rust-SDK, Spec, MSCs, mautrix, Hookshot, ESS Helm, LiveKit | 0 mit Siemens-, Mendix- oder evosoft-Adresse, 0 Nennungen von "Siemens" in Commit-Texten |
| "Siemens" im Quelltext | vorhandene Checkouts von rund 35 Matrix-Repos | kein Copyright-Vermerk, nur ein Treffer in einer Wortliste |
| matrix.org | gesamte Website inkl. Blog und This Week in Matrix (1.171 Blog-Dateien), Sponsoren | 0 |
| Matrix Conference 2024, 2025, 2026 | vollständige Programmdaten (53, 60, 70 Einträge) | 0; Teilnehmerlisten sind nicht öffentlich |
| FOSDEM 2020 bis 2026 | Programmdaten | Siemens-Vorträge vorhanden, keiner zu Matrix |
| Anbieter | element.io (Kunden, Fallstudien, Partner, Deutschland/Europa), Startseiten von Famedly, Nordeck, Beeper, etke.cc | 0 |
| Siemens Open Source | opensource.siemens.com inkl. Suchindex und Vorträgen, GitLab-Gruppe siemens, 8 Siemens-Repos (z. B. ix, element, kas), developer.siemens.com | 0 |
| Dokumente Smart Infrastructure | Volltextsuche auf sid.siemens.com nach matrix-js-sdk, libolm, vodozemac, matrix.org, New Vector | 0 (Kontrollsuche "react": 298) |
| Readme-OSS-Dateien | 3 lesbare Stichproben | 0 |
| Matrix-Discovery (`.well-known`, SRV) | 26 Domains von Siemens, Töchtern und früheren Töchtern | kein gültiger Eintrag; 6 Siemens-Domains ohne Webantwort |
| Zertifikate | crt.sh für matrix/synapse/element.siemens.com, matrix.siemens.cloud/.de, matrix.mendix.com | leer |
| Patente | Google Patents, Anmelder Siemens + "matrix.org" bzw. "matrix protocol" + homeserver | 0; dritte Abfrage gesperrt |
| Förderprojekte, Stellen, Presse, Betriebsrat, TI-Messenger | nur Websuche, deutsch und englisch | 0 |

## Frühere Verbindungen (zählen nicht als Siemens)

Atos, Eviden, Unify (heute Mitel), Gigaset, Yunex Traffic, Innomotics: keine Matrix-Einträge im DNS/Discovery; für Atos/Eviden/Unify/Gigaset auch per Websuche keine Matrix-Partnerschaft gefunden.

## Grenzen

- Private oder anonymisierte Commit-Adressen (`users.noreply.github.com`) bleiben unsichtbar. Null Treffer heißt nicht: keine Mitarbeit.
- Ein internes, nicht föderiertes System wäre mit diesen Mitteln nicht sichtbar.
- Nicht lesbar: SiePortal-Readme-OSS (Verbindung scheiterte), support.industry.siemens.com (403), GitHub-Organisationslisten (403), code.siemens.com (Login), connect2x.de (nur Rumpfseite). Die Lizenzlisten der meisten Siemens-Produkte sind damit **ungeprüft**.
- crt.sh war überlastet; Abfragen für Healthineers und Energy sind nicht belastbar.
- CORDIS, Förderkatalog, Espacenet, Podcasts und LinkedIn wurden nicht direkt durchsucht.

## Nächste Schritte für einen Menschen

1. **Readme-OSS-Dateien** im Siemens-Support (SIOS) im Browser suchen: "matrix-js-sdk", "libolm", "vodozemac", "matrix-org". Aussichtsreichster Weg für Produktnutzung.
2. **Neutral anfragen** beim Siemens Open Source Team (opensource@siemens.com, öffentliche Adresse): Welche offenen Chat-Protokolle werden in Projekten genutzt? Die Eclipse-Räume wären ein öffentlicher Aufhänger.
3. **Element, Famedly, connect2x, Nordeck** allgemein nach Referenzen aus der Industrie fragen.
4. **Förderkatalog des Bundes und CORDIS** nach Projekten mit Siemens-Beteiligung durchsehen, dann Projektberichte auf "Matrix/Synapse" prüfen.
