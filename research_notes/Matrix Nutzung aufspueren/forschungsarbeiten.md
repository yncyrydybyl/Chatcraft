# Forschungsarbeiten und Förderprojekte zu Matrix

Stand: 30.12.2026. Die Fachliteratur behandelt Matrix vor allem als Prüfobjekt (Kryptografie, Event-Graph, Forensik). Die konkreten Anwendungen stehen woanders: in den **Schlussberichten deutscher Förderprojekte bei der TIB Hannover**. Dort fanden wir zwölf Vorhaben, die Matrix nutzen, erproben oder einbauen wollten, darunter eine Drohnenlogistik für Krankenhäuser, Maschinenalarme in der Fabrik und einen Polizei-Messenger. Fast keine dieser Arbeiten taucht bei einer Suche nach „Matrix protocol“ in Paper-Datenbanken auf.

**Lesestand** in den Tabellen: **V** = vollständig gelesen. **T** = Volltext geladen, nur die Matrix-, Partner- und Verwertungsstellen gelesen. **A** = nur Abstract oder Katalogeintrag.

## Die wichtigsten Spuren

1. **EULE (Aachen): Matrix-Räume disponieren Transportdrohnen.** Jeder Transportauftrag ist ein eigener Raum. Die Missionssteuerung wird als Matrix-Nutzer eingeladen, und Position, Temperatur und Vibration laufen in denselben Raum. Docs in Clouds nutzt die Schnittstelle nach eigener Angabe in weiteren Vorhaben. Eine direkte Vermarktung der Projektlösung ist derzeit nicht vorgesehen.
2. **TWENTY (Polizei Niedersachsen, Bechtle): Messenger für Einsatzkräfte.** Er baut auf Serverkomponenten des BundesMessengers auf. Drei Server bei BDBOS und Kreisfeuerwehr Verden wurden testweise föderiert. Weiterentwicklung aus eigenen Mitteln ist angekündigt.
3. **AMPLIFY (TU Dortmund): Gruppenruf ohne TETRA.** Element Call läuft in einem autarken 5G-Netz mit Rettungsrobotern als Relais. Erprobt mit der Feuerwehr Dortmund.
4. **Akzent4BaSys (Fraunhofer IESE, DFKI, GS Kunststofftechnik): Maschinen melden sich im Chat.** Industrie-4.0-Verwaltungsschalen schicken Alarme über Matrix an einen Bot.
5. **AI-NET-PROTECT (Fraunhofer FIT, ysura): Patientendaten per Matrix-Chatbot.** Der Bot erfasst strukturierte Daten und übergibt sie im Format FHIR an einen Gesundheitsdatenraum.
6. **SensorStim (Start-up der TU Berlin, mit Charité): Matrix-Chat in Medizintechnik-Apps.** In zwei Projekten eingebaut, für Parkinson und Spastik.
7. **PubHubs (Radboud-Universität): Forschung wird Dienst.** Eigene Raum- und Event-Typen, letzter Commit 23.12.2026, bereits für Organisationen offen.
8. **SuperAPPS (Horizon Europe, 8,4 Mio. €, Start 1.1.2027): Third Room kehrt zurück.** Die Matrix-basierte 3D-Welt ist im Projektziel ausdrücklich genannt. Element und die Matrix.org Foundation sind Partner.

## Methode und Trefferzahlen

| Quelle | Abfrage (Auswahl) | Treffer | Bemerkung |
|---|---|---|---|
| OpenAlex, Titel und Abstract | „matrix.org“ / „Matrix protocol“ + messaging / Megolm / „Matrix homeserver“ | 11 / 9 / 7 / 5 | präzise |
| OpenAlex, Volltext | „matrix.org“ / Megolm / „Matrix protocol“ + IoT / „Matrix homeserver“ | 226 / 49 / 54 / 25 | viele bloße Erwähnungen; höchstens 50 je Abfrage geladen |
| Semantic Scholar | „matrix protocol“ + messaging / matrix + homeserver / matrix.org | 6 / 6 / 5 | zwei Abfragen durch Ratenlimit verloren |
| arXiv | „Matrix protocol“ (Informatik) / Megolm / „Matrix event graph“ | 1 / 1 / 1 | sucht nicht im Volltext |
| CORE | „matrix protocol“ / „matrix.org“ / Megolm | 72 / 8 / 3 | viele Fehltreffer |
| Zenodo | „matrix protocol“ / „matrix.org“ / „matrix chat“ | 11 / 2 / 3 | |
| DOAJ | „matrix protocol“ / „matrix.org“ | 12 / 0 | fast nur Fehltreffer |
| Crossref | 9 Abfragen, je 40 geladen | > 500.000 | keine Phrasensuche, Zahl ohne Aussage |
| DBLP | 8 Abfragen | – | Bot-Sperre, nicht umgangen |
| HAL (Frankreich) | „Matrix protocol“ | 4 | 1 einschlägig |
| OpenAIRE | „Matrix protocol“, Projekte / Publikationen | 0 / 55 | |
| CORDIS | „matrix.org“ / „matrix protocol“ + messaging | 2 / 1 | 1 Projekt: SuperAPPS |
| NLnet, sechs Themenseiten | „Matrix“ | 17 Projekte mit Matrix-Bezug | überwiegend Clients, Bridges, Moderation; keine Forschung |
| **TIB-Forschungsberichte** | „Matrix-Protokoll“ / „Matrixprotokoll“ / „Matrix-Server“ / „Matrix-Messenger“ | **10 / 12 / 5 / 4** | durchsucht Volltexte; beste Quelle |

Der erste Durchlauf ergab 943 verschiedene Titel. Ein Wortfilter ließ 49 übrig, die wir von Hand prüften. Weitere kamen aus den Folgeabfragen. Aussortiert wurden Matrizenrechnung, extrazelluläre Matrix und Ähnliches. Eine unabhängige Übersichtsarbeit bestätigt, wie klein das Feld ist: Sie prüfte 156 Arbeiten und behielt 21 ([Martins et al. 2026](https://doi.org/10.1186/s13677-025-00829-7)).

**Suchtipp:** In deutschen Berichten bringt „Matrixprotokoll“ ohne Bindestrich zusätzliche Treffer. EULE war nur so zu finden.

## Tabelle 1a: Anwendungen

| Titel | Jahr | Institut | Thema | Wofür Matrix dient | Lesestand |
|---|---|---|---|---|---|
| [TexPrax: A Messaging Application for Ethical, Real-time Data Collection and Annotation](https://aclanthology.org/2022.aacl-demo.2/) | 2022 | TU Darmstadt (UKP Lab, PTW), hessian.AI | Industrie | Bot sammelt Problem, Ursache und Lösung aus Werkstatt-Chats. 202 Dialoge, 1.027 Sätze, Lernfabrik CiP | T |
| [eHealth Assistant AI Chatbot](https://doi.org/10.3390/s24186140) | 2024 | TU Cluj-Napoca, Univ. Debrecen | Gesundheit | Verschlüsselter Kanal zwischen Patient und lokalem Sprachmodell; Dendrite und matrix-nio. Keine externe Förderung | T |
| [Advancing Decentralized IoT with Privacy-preserving AI](https://doi.org/10.1109/aibthings58340.2023.10292448) und [Folgearbeit](https://doi.org/10.1109/icmi60790.2024.10585926) | 2023, 2024 | Hochschule Heilbronn | IoT, föderiertes Lernen | Dendrite als dezentraler Kanal einer Flutter-App für Veranstaltungstipps | A |
| [A privacy-preserving federated learning architecture](https://doi.org/10.1108/ijieom-02-2023-0020) | 2023 | Univ. of Zimbabwe | IoT, Landwirtschaft | Pinecone-Homeserver und Edge-Geräte für Aquaponik-Anlagen im Haushalt | A (Volltext gesperrt) |
| [Congestion-Game-Inspired Server Selection for Edge DNN Inference](https://doi.org/10.1109/jiot.2026.3732867) | 2026 | LIP6/Sorbonne, UFRJ, Univ. Paris-Saclay | Edge-KI | Matrix als **gemeinsamer Datenraum**: Knoten schätzen damit die Serverlast. Nur simuliert | A |
| [DRIFT: E2EE spatial feature sharing](https://doi.org/10.1145/3557992.3565987) | 2022 | McGill, Univ. of Vermont | Karten | Nachrichten und Pins hängen an Orten statt an einer Zeitleiste | A |
| [Persistent Agent Interaction over Federated Messaging](https://doi.org/10.5281/zenodo.23135663), [Datensatz](https://doi.org/10.5281/zenodo.22727174) | 2026 | keine Einrichtung genannt | KI-Agenten | Gemeinsamer Verlauf über zwei Synapse-Domänen. Nach dem Neustart lieferte `/sync` nur 10 von 100 Anfragen, der Rest musste nachgeladen werden | A (Preprint) |
| [Matrix Chat Protocol for Life Sciences](https://zenodo.org/records/8411527) | 2023 | Univ. Tübingen, DataPLANT | Forschungsdaten | Synapse und Element mit ELIXIR-Anmeldung über Keycloak | T |
| [PubHubs identity management](https://doi.org/10.1093/logcom/exad062) | 2023 | Radboud-Univ. Nijmegen | Community | Angepasstes Matrix je Hub, Pseudonyme je Hub, Attributnachweise | A (Volltext gesperrt) |
| [Development of a Server Software Module for Protected Data Sharing](https://ceur-ws.org/Vol-2500/paper_12.pdf) | 2019 | nicht erfasst | Datenaustausch | Servermodul für gesicherten Datenaustausch | A |
| [Automatic messaging using Matrix protocol](https://core.ac.uk/works/158515371) (Bachelorarbeit) | 2024 | Univ. Lettland | Automatisierung | Synapse auf AWS, Meldungen als Sprachausgabe | A |
| [Nasazení Matrix serveru v Dockeru](https://openalex.org/W7208461080) (Bachelorarbeit) | 2026 | VŠB-TU Ostrava | Betrieb | Synapse-Bereitstellung | A |
| [Grapevine](https://openalex.org/W7240120310) (Abschlussarbeit) | 2026 | Univ. Thessalien | Messenger | Eigener Client | A |
| [GabyChat](https://doi.org/10.5281/zenodo.25564942) (Vorprojekt) | 2026 | keine Einrichtung genannt, Chile | Genossenschafts-Messenger | Matrix-Bezug **nicht bestätigt**, nur Suchtreffer | A |

## Tabelle 1b: Sicherheit, Kryptografie, Forensik

| Titel | Jahr | Institut | Beitrag | Lesestand |
|---|---|---|---|---|
| [Practically-exploitable Cryptographic Vulnerabilities in Matrix](https://doi.org/10.1109/sp46215.2023.10351027) („Nebuchadnezzar“) | 2023 | Royal Holloway, King's College London u. a. | Praktische Angriffe auf Standard und Hauptclient | A |
| [Device-Oriented Group Messaging](https://doi.org/10.1109/sp54263.2024.00075) | 2024 | King's College, Royal Holloway, Sheffield | Erste formale Beschreibung des Kryptokerns | A |
| [The Matrix Reloaded](https://doi.org/10.48550/arxiv.2408.12743) | 2024 | Northeastern Univ. | Maschinell geprüfte Analyse | A |
| [Forensic analysis of Matrix protocol and Riot.im](https://doi.org/10.1016/j.fsidi.2021.301118) | 2021 | Politieacademie (NL), Univ. College Dublin | Spuren auf dem Gerät | A |
| [DFRWS down the Rabbit-Hole](https://doi.org/10.1016/j.fsidi.2026.302049) | 2026 | East China Univ. of Political Science and Law | Spuren auf dem Synapse-Server | A |
| [Toward Post-Quantum Matrix Protocol](https://doi.org/10.1109/ISCC70364.2026.11740052), [msgX](https://doi.org/10.5753/sbseg.2026.29075) | 2026 | Univ. Federal do Ceará, CEPESC | Post-Quanten-Schutz, gedacht für den Staatseinsatz | A |
| [Sicherheitsanalyse des Instant-Messengers Riot](https://reposit.haw-hamburg.de/bitstream/20.500.12738/16419/1/BA_Sicherheitsanalyse%20des%20Instant-Messengers%20Riot%20unter%20Verwendung%20des%20Matrix-Protokolls_geschw%c3%a4rzt.pdf) (Bachelorarbeit) | 2020 | HAW Hamburg | Prüfung von Riot und Synapse | A |
| [Analysis of key management in Matrix](https://www.cs.ru.nl/bachelors-theses/2020/Floris_Hendriks___4749294___Analysis_of_key_management_in_Matrix.pdf) (Bachelorarbeit) | 2020 | Radboud-Univ. | Schlüsselverwaltung | A |
| [Implementing Encryption for Qt-based Matrix Client](https://openalex.org/W2991457041) (Abschlussarbeit) | 2019 | Metropolia Helsinki | E2EE in einem Qt-Client | A |

## Tabelle 1c: Netzmessung, Event-Graph, Leistung

| Titel | Jahr | Institut | Beitrag | Lesestand |
|---|---|---|---|---|
| [A Glimpse of the Matrix](https://arxiv.org/abs/1910.06295) | 2019 | KIT | Skalierungsgrenzen der Föderation | A |
| [Matrix Decomposition](https://doi.org/10.1145/3381991.3395399) | 2020 | KIT | Zugriffskontrolle ohne endgültige Reihenfolge | A |
| [Analysis of the Matrix Event Graph Replicated Data Type](https://doi.org/10.1109/access.2021.3058576) | 2021 | KIT | Formale Analyse als replizierter Datentyp; Förderer laut OpenAlex: Helmholtz | A |
| [On CRDTs in Byzantine Environments](https://doi.org/10.5445/ir/1000146481/pub), [Extend-Only Directed Posets](https://doi.org/10.1145/3578358.3591333) | 2022, 2023 | KIT | Verallgemeinerung auf böswillige Teilnehmer | A |
| [ReP2P Matrix](https://doi.org/10.1145/3694809.3700741), [Masterarbeit dazu](https://publikationen.bibliothek.kit.edu/1000174132/154641252) | 2024 | KIT | Relays für P2P-Matrix | A |
| [Towards Portable Identities in the Matrix Protocol](https://doi.org/10.1109/ICDCSW56584.2022.00025) | 2022 | u. a. Univ. Göttingen (Repositorium) | Nutzer-ID vom Server gelöst | A |
| [Demystifying Decentralized Matrix Communication Network](https://doi.org/10.1109/icpads60453.2023.00047) | 2023 | Chinese Academy of Sciences, Shandong Univ. u. a. | Vermessung des Netzes; Förderer laut OpenAlex: NSFC | A |
| [Synapse through Observability](https://doi.org/10.5753/sbrc.2026.19566), [/sync: Synapse und Tuwunel](https://doi.org/10.5753/sbrc.2026.19722) | 2026 | Univ. Federal do Ceará, UFPI, CEPESC | Engpässe; knapp 17.000 Sync-Anfragen. Simplified Sliding Sync auf Synapse hatte die geringste Latenz | A |
| [Tolerância a falhas no Synapse](https://doi.org/10.5753/wtf.2025.8814) | 2025 | UFPR, UTFPR | Ausfallverhalten | A |
| [Matrix protocol: systematic mapping study](https://doi.org/10.1186/s13677-025-00829-7) | 2026 | Univ. Federal do Ceará, UFPI u. a. | Literaturkarte | T |

Die brasilianischen Arbeiten hängen am Regierungsmessenger, den die Notiz zu Ausschreibungen bereits behandelt. CoMatrix (FH Campus Wien) steht in der Notiz zu Spielen und IoT.

## Tabelle 2: Von Institut und Projekt zum Einsatz

| Institut | Projekt und Förderung | Partner | Einsatz und Ergebnis | Status | Lesestand |
|---|---|---|---|---|---|
| RWTH Aachen (Flugsystemdynamik), FH Aachen, Uniklinik RWTH | [**EULE**](https://oa.tib.eu/renate/handle/123456789/20507), Modernitätsfonds (mFUND), 01FV2010A–H, 11/2021–04/2025 | Docs in Clouds TeleCare, flyXdrive, Droniq, Vodafone, Stadt Aachen | Drohnentransport medizinischer Güter. Matrix-Server von Docs in Clouds, im Flugbetrieb erprobt | Projekt beendet. Docs in Clouds nutzt die Erkenntnisse „bereits aktiv in anderen Entwicklungsvorhaben“ | T |
| Zentrale Polizeidirektion Niedersachsen, Innovation Hub | [**Messenger TWENTY**](https://oa.tib.eu/renate/handle/123456789/47996), KoPa_45, 16BEC0111, 09/2025–11/2026 | Bechtle; Famedly als Unterauftragnehmer für das Protokollierungs-Backend | Protokollbot, Drohnen-Livebild im Raum, Föderation von drei Testservern (BDBOS zweimal, Kreisfeuerwehr Verden). Push-to-Talk- und MCX-Ziele wurden angepasst; Border Gateway und Leitstellen-API nicht abgeschlossen | Soll zur Serienreife kommen und BOS lizenzfrei bereitstehen | V |
| TU Dortmund | [**AMPLIFY**](https://oa.tib.eu/renate/handle/123456789/44337), 16BEC0028 (gleiche Kennung 16BEC wie TWENTY), 11/2024–07/2026 | Feuerwehr Dortmund, Deutsches Rettungsrobotik-Zentrum | Element Call und Element X im autarken 5G-Netz, bis zu fünf Geräte | Beendet. [Relay-Code](https://github.com/tudo-cni/Open-Multi-Radio-Relay) laut Bericht offen, von uns nicht geöffnet | T |
| Fraunhofer IESE, DFKI | [**Akzent4BaSys**](https://oa.tib.eu/renate/handle/123456789/110063) ([DFKI-Teil](https://oa.tib.eu/renate/handle/123456789/100041)), BMBF, 01IS19048, 12/2019–03/2022 | GS Kunststofftechnik (Anwender), Kybeidos, VESATEC | BaSyx-Verwaltungsschale → Matrix-Raum → Maubot → Mitarbeiter. Eigener Server beim Industriepartner | Beendet. Einbringen in Eclipse BaSyx und Einsatz auf VESATECs „VERSAVERSE“ waren geplant, Umsetzung nicht geprüft | T |
| Fraunhofer FIT | [**AI-NET-PROTECT**](https://oa.tib.eu/renate/handle/123456789/28654), BMBF, 16KIS1282 und [16KIS1303](https://oa.tib.eu/renate/handle/123456789/22743), 2021–2024 | ysura GmbH | Matrix-FHIR-Schnittstelle, Chatbot, Eclipse-Datenraum-Connector. Homeserver in der simulierten Krankenversicherung | Prototyp, laut ysura ausdrücklich nicht zur Vermarktung | T |
| TU Berlin (Ausgründung), Charité | [**Mobil4Park**](https://oa.tib.eu/renate/handle/123456789/65121), 16SV8168, 2019–2022; [**STARS**](https://oa.tib.eu/renate/handle/123456789/31353), 13GW0486A, 2021–2024 | SensorStim Neurotechnology | Verschlüsselter Chat zwischen Kliniken und Patienten in der Therapie-App | Funktionsfähig, Marktstatus nicht geprüft | T |
| KIT (ITIV) | [**METIS**](https://oa.tib.eu/renate/handle/123456789/38035), 16SV8950, 08/2022–12/2024 | für den Folgeantrag: DZNE, PP.rt Reutlingen | Prototyp eines Chats mit KI-Coach in einer Demenz-/Neurologie-App | EXIST-Antrag 2024 abgelehnt; Folgeprojekt „Living@Home“ laut Bericht für 2025 erwartet | T |
| Charité, FU Berlin | [**DocTalk**](https://oa.tib.eu/renate/handle/123456789/100241), 01PG20002 | – | Lern-Chatbot für Ärzte lief zunächst anders. Nutzer wurden danach **auf einen Matrix-basierten Messenger der Charité umgezogen** | Projekt beendet | T |
| Dataport | [**Bildungsprototyp „Kommunikation, Open Source, lebenslanges Lernen …“**](https://oa.tib.eu/renate/handle/123456789/117948), 16INB3003B, 09/2021–02/2022 | nicht vollständig erfasst | Matrix und Element als Kern einer Lernumgebung, mit Whiteboard-, Stundenplan- und Jitsi-Widgets sowie Anschluss an die dBildungscloud | Prototyp | T |
| Uniklinikum Jena | [**wecare-AM**](https://oa.tib.eu/renate/handle/123456789/33437), 03WIR5804, 10/2022–09/2025 | wecare-Bündnis | Matrix nur als Projektchat | beendet | T |
| HAW Hamburg | [**SaM-fake**](https://oa.tib.eu/renate/handle/123456789/41586), 03DPS1, 07/2024–12/2025 | Chainstep | Bildsignaturen sollten ins Matrix-SDK. **Gescheitert:** Das Team nennt langwierige Matrix-Prozesse und fehlende Rückmeldung | eigene Messenger-Tests statt Matrix | T |
| TU Darmstadt | **TexPrax**, EFRE und Hessische Staatskanzlei, 20005482 | Unternehmen im [Transferbericht](https://doi.org/10.37544/1436-4980-2021-01-02-97) erwähnt, nicht namentlich im Abstract | Störungswissen aus Chats ins Dashboard | [Code](https://github.com/UKPLab/TexPrax) offen, letzter Commit 24.04.2024 | T |
| Univ. Tübingen | **DataPLANT / BioDATEN**, NFDI (DFG 442077441), Land Baden-Württemberg | de.NBI Cloud | Chat für Pflanzenforschung | [Playbook](https://github.com/nfdi4plants/CommunicationPlatform), letzter Commit 15.11.2023; Betrieb nicht geprüft | T |
| Radboud-Univ. → Stiftung Privacy by Design | [**PubHubs**](https://www.pubhubs.net/en/about/), NWO-Preise (Spinoza, Stevin), SIDN fonds, ZonMw | Univ. Utrecht, PublicSpaces | Hubs für Bibliotheken, Gemeinden, Patientenverbände, Krisenkommunikation. Hubs föderieren **nicht** | aktiv, laut README in den Niederlanden im Einsatz, Ausgründung aus der Universität in Vorbereitung | T |
| 22 Partner | [**SuperAPPS**](https://cordis.europa.eu/project/id/101342489), Horizon Europe, 8,4 Mio. €, 2027–2029 | Element Creations, Matrix.org Foundation, Igalia, Smile, XWiki, Mastodon, Yivi u. a. | Virtuelle Welten mit Third Room, dezentrale Apps, App-Stores | unterschrieben 15.12.2026, Start 1.1.2027 | A (CORDIS-Eintrag) |

SuperAPPS ist wichtig für unser Weltenthema: Bisher galt Third Room als ruhend und Buzzar als der lebende Ableger. Welcher Code gefördert wird, steht im CORDIS-Eintrag nicht.

## Eigene Raum- und Event-Typen

**PubHubs hat ein vollständiges eigenes Vokabular.** Geprüft im Quellcode, Commit [`df2d572`](https://github.com/PubHubs/PubHubs/tree/df2d572fab601c0cc718c152a94b81e9066e67ee). Die Namen tragen kein umgekehrtes Domain-Präfix und könnten daher mit fremden Namen kollidieren.

| Name | Art | Quelle |
|---|---|---|
| `ph.messages.default`, `ph.messages.restricted`, `ph.messages.dm`, `ph.messages.group`, `ph.messages.admin.contact`, `ph.messages.steward.contact`, `ph.forum-room` | Raumtyp | [TBaseRoom.ts](https://github.com/PubHubs/PubHubs/blob/df2d572fab601c0cc718c152a94b81e9066e67ee/hub-client/src/models/rooms/TBaseRoom.ts) |
| `pubhubs.timeout`, `pubhubs.yellow_card` | State-Event (Moderation) | [events.ts](https://github.com/PubHubs/PubHubs/blob/df2d572fab601c0cc718c152a94b81e9066e67ee/hub-client/src/logic/core/events.ts) |
| `pubhubs.voting_widget.reply`, `.modify`, `.pick_option` | Timeline-Event (Abstimmung) | [pubhubs.ts](https://github.com/PubHubs/PubHubs/blob/df2d572fab601c0cc718c152a94b81e9066e67ee/hub-client/src/stores/pubhubs.ts) |
| `pubhubs.voting_widget.widget`, `.vote`, `.add_vote_option`, `.open`, `.close`, `.edit` | im Code als Nachrichtentyp geführt; ob `type` oder `msgtype`, nicht einzeln geprüft | events.ts |
| `pubhubs.announcement_message`, `.ask_disclosure_message`, `.disclosed_message`, `.expert_verification`, `.hide_message`, `.roomlibrary.file`, `.roomlibrary.signed_file`, `.signed_message`, `.videocall`, `.videocall.modify`, `.videocall.ended`, `.whisper_message` | ebenso | events.ts |
| `nl.pubhubs.expert_profile`, `nl.pubhubs.user_description` | Profilfeld | [profile-fields.composable.ts](https://github.com/PubHubs/PubHubs/blob/df2d572fab601c0cc718c152a94b81e9066e67ee/hub-client/src/composables/profile-fields.composable.ts) |

**EULE** beschreibt eine interne API-Spezifikation, veröffentlicht aber keine technischen Typnamen. Bekannt ist das Datenmodell: ein Raum je Auftrag, dazu Räume für Flotte, Missionssteuerung und Landestation (medPort). Felder sind Start, Ziel, Priorität, Vibration, Temperatur, Gewicht, Ort und Status. Der Sicherheitsbereich wechselt von „Restricted Requested“ auf „Restricted“, sobald ein Mensch bestätigt. Ob dies State-Events sind, sagt der Bericht nicht.

**TexPrax** und **CoMatrix** nutzen im Code nur Standard-Events. TexPrax sammelt Bewertungen über Reaktionen. Bei Akzent4BaSys, TWENTY, AMPLIFY und den Medizinprojekten nennen die gelesenen Stellen keine eigenen Typen.

## Was das für eigene Anwendungen heißt

- **Ein Raum je Vorgang** ist in der Forschung praktisch erprobt: EULE bildet damit Auftrag, Beteiligte, Messwerte und Freigaben ab. Das ist das nächste Vorbild für Inventar- oder Auftragsabläufe.
- **Lose Kopplung funktioniert.** Akzent4BaSys lässt die Maschine nur einen kurzen Hinweis senden. Der Bot holt die Details über die Maschinen-API.
- **Verlauf ist noch kein Arbeitsstand.** Die Agentenstudie zeigt, dass ein Client nach einem Neustart selbst rekonstruieren muss, was er schon bearbeitet hat.

## Grenzen

- Die TIB-Sammlung ist deutsch. Andere Länder haben kein ähnlich durchsuchbares Archiv in unserer Auswahl, daher ist das Bild stark nach Deutschland verzerrt.
- DBLP sperrte Bots. Die Volltexte zu PubHubs und Simbabwe waren gesperrt. foerderportal.bund.de, GEPRIS (DFG) und theses.fr haben wir nicht durchsucht.
- Von den Kryptografie- und KIT-Arbeiten haben wir nur Abstracts gelesen. Institute stammen dort aus OpenAlex und können unvollständig sein.
- Aussagen zu Nutzen und Weiterbetrieb stammen aus Eigenberichten der Geförderten. Unabhängig bestätigt ist nur, was im Code sichtbar war (PubHubs, TexPrax, CoMatrix, DataPLANT). Eine Websuche zu TWENTY und zur Matrix-Nutzung von Docs in Clouds blieb ohne Treffer.
- Der Schlussbericht von Bechtle zu TWENTY (MCX, Push-to-Talk, Gateway) war bei der TIB noch nicht auffindbar.
- [ROSIC](https://researchonline.rca.ac.uk/5795/) (Robotersteuerung per Messenger) wirkt passend, nennt Matrix im Volltext aber nicht und wurde verworfen.
- Rohdaten: `/tmp/claude-0/s/461435542843/scratchpad/papers/` (flüchtig).
