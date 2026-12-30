# Nutzen große Konzerne das Matrix-Protokoll?

Stand: 30.12.2026. Gemeint ist das Protokoll von matrix.org, nicht Produkte oder Funktionen, die zufällig „Matrix“ heißen.

## Kurzfassung

- **Bestätigt im eigenen Produkt oder Betrieb:** Reddit, Automattic (Beeper), Deutsche Telekom/T-Systems, Thales (Ercom), Rocket.Chat, Mozilla (Community-Chat), Red Hat (bezahlt den Fedora-Chat).
- **Meta:** Element hat eine Matrix-WhatsApp-Kopplung mit Meta getestet und vorgeführt. Ein fertiges Produkt wurde nicht gefunden. Meta verlangt kein Matrix.
- **Nur indirekt:** AWS Wickr, Google, Cisco, IBM, Mattermost, Nextcloud, Microsoft, Slack, Discord, Telegram, Signal, Apple.
- **Kein Beleg gefunden:** Palantir, SAP, Oracle, Samsung, Zoom, Viber, Accenture, Capgemini, Atos und mehrere Rüstungsfirmen.

„Kein Beleg gefunden“ heißt nicht „nutzt es nicht“. Interne Server sind von außen meist nicht sichtbar.

**Kategorien:** *Bestätigt* = eigenes Produkt, eigener Server oder eigene Aussage. *Indirekt* = Brücke Dritter, Normungsarbeit, Förderung oder optionale Anbindung. *Kein Beleg* = in dieser Suche nichts gefunden.

„Eigene Abfrage“ = öffentliche Datei `/.well-known/matrix/…` oder Versionsabfrage des Servers, abgerufen am 30.12.2026.

## Tabelle

| Firma | Befund | Kategorie | Beleg | Datum |
|---|---|---|---|---|
| **Meta: WhatsApp** | Element testete die Kopplung mit Meta und zeigte 1:1-Chats zwischen Matrix und WhatsApp. Nicht als Produkt gefunden | Bestätigter Test, kein Betrieb belegt | „Element had been working with Meta on integrating with its DMA APIs in order to connect WhatsApp to Matrix“ ([matrix.org](https://matrix.org/blog/2024/09/whatsapp-dma/)) | 16.09.2024 |
| **Meta: Messenger, Instagram** | Brücken stammen von Dritten (mautrix-meta). Metas Missbrauchsschutz stört sie | Indirekt | Konferenzvortrag nennt „the collision with Meta's anti-abuse systems“ ([Vortrag](https://cfp.2026.matrix.org/matrix-conference-2026/talk/TDZNKE/)) | 22.10.2026 |
| **Reddit** | Reddit-Chat läuft über eine Matrix-Schnittstelle | Bestätigt | [reddit.com/.well-known/matrix/client](https://reddit.com/.well-known/matrix/client) nennt `https://matrix.redditspace.com`; dessen [Versionsantwort](https://matrix.redditspace.com/_matrix/client/versions) enthält `com.reddit.storage_version`. Passt zum APK-Fund in `apk_scans_proprietaer.md` | Eigene Abfrage |
| **Automattic / Beeper** | Beeper baut auf Matrix auf; Automattic ist Gold-Mitglied der Matrix.org Foundation | Bestätigt | „Beeper is built on top of the Matrix protocol“ ([Beeper-Entwicklerdoku](https://developers.beeper.com/bridges/)); [Mitgliederliste](https://matrix.org/foundation/members/); beeper.com verweist auf `synapse.beeper.com` | Abruf 30.12.2026; Kauf [April 2024](https://blog.beeper.com/2024/04/09/beeper-is-joining-automattic/) |
| **Deutsche Telekom / T-Systems** | Verkauft und betreibt TI-Messenger auf Matrix, Server von Element; unter anderem für Barmer | Bestätigt | „T-Systems International and Telekom Healthcare Solutions have now received gematik approval for their solution“ ([Element](https://element.io/blog/ti-messenger-goes-live/)); „This forms the backend for Matrix-based communication“ ([T-Systems](https://www.t-systems.com/de/en/insights/newsroom/news/ti-messenger-brings-secure-real-time-communication-to-hospitals-1190956)) | 16.07.2025; T-Systems ohne Datum |
| **Thales / Ercom** | Messenger Citadel Team basiert auf Matrix; Ercom ist Silber-Mitglied der Foundation | Bestätigt | „foundation based on the Matrix protocol, also used by the French State“ ([Thales](https://www.thalesgroup.com/en/news-centre/insights/confidential-business-communications-citadel-team-sovereign-alternative), nur als Suchauszug lesbar); [Mitgliederliste](https://matrix.org/foundation/members/) | Artikel ohne Datum; Liste 30.12.2026 |
| **Red Hat (IBM)** | Bezahlt den Matrix-Server der Fedora-Community. Auch Ansible hat einen Server bei Element. Kein Beleg für internen Firmenchat | Bestätigt für Communitys | „hosted by Element Matrix Services ("EMS") thanks to our sponsorship from Red Hat“ ([Fedora Magazine](https://fedoramagazine.org/fedora-chat-your-gateway-to-matrix/)); [ansible.com](https://ansible.com/.well-known/matrix/server) → `ansible.ems.host` | 17.04.2024; Server am 30.12.2026 noch eingetragen |
| **IBM selbst** | IBM bekam 2019 den Auftrag für die ePA von Barmer und HEK. Den Messenger darin bauten laut Quellen Telekom-Firmen, nicht IBM | Indirekt | „Barmer und HEK setzen auf IBM“ ([apotheke adhoc](https://www.apotheke-adhoc.de/nachrichten/detail/politik/epa-barmer-und-hek-setzen-auf-ibm-digitalisierung/)); „BARMER, Telekom MMS, and T-Systems developed a TI Messenger service“ ([Telekom MMS](https://www.telekom-mms.com/en/success-stories/references/barmer-ti-messenger)) | 23.10.2019; ohne Datum |
| **Mozilla** | Öffentlicher Community-Chat auf Matrix. Thunderbird ist Ökosystem-Mitglied der Foundation und hat Matrix eingebaut | Bestätigt | „Mozilla's preferred open discussion platform“ ([Mozilla-Wiki](https://wiki.mozilla.org/Matrix)); [mozilla.org](https://mozilla.org/.well-known/matrix/server) → `mozilla.modular.im`; [The Register](https://www.theregister.com/on-prem/2026/02/09/matrix-messaging-gaining-ground-in-government-it/4663932) zu Thunderbird | Abruf 30.12.2026; 09.02.2026 |
| **Rocket.Chat** | Matrix-Server direkt im Produkt eingebaut, ab Version 7.11 | Bestätigt | „built-in implementation of the Matrix protocol, introduced in version 7.11“ ([Doku](https://docs.rocket.chat/docs/federation-architecture-and-capabilities)); eigener Server meldet Version 9.2 | Abruf 30.12.2026 |
| **Amazon / AWS Wickr** | Bots können Wickr mit Matrix verbinden. Wickr selbst basiert laut Fund nicht auf Matrix | Indirekt, von AWS dokumentiert | „bridge communications with platforms such as Slack, Discord, or any Matrix-compatible endpoint“ ([AWS](https://docs.aws.amazon.com/wickr/latest/wickrio/bot-overview.html)) | Ohne Datum, Abruf 30.12.2026 |
| **Google** | Kein Produkt auf Matrix-Basis gefunden. Google setzt bei Messages auf RCS und MLS. Förderte Matrix-Projekte im Summer of Code, zuletzt belegt 2021 | Indirekt | „This year Matrix has been assigned seven students“ ([matrix.org](https://matrix.org/category/gsoc/)); [9to5Google zu MLS](https://9to5google.com/2023/07/19/google-messages-mls-encrypted/); Google und Matrix arbeiten beide in der IETF-Gruppe MIMI mit ([netzpolitik.org](https://netzpolitik.org/2024/interoperabilitaet-whatsapp-soll-bald-mit-anderen-messengern-reden-koennen/)) | 20.05.2021; 2023; 2024 |
| **Cisco** | Ein Cisco-Autor schreibt den MIMI-Entwurf gemeinsam mit zwei Matrix-Autoren. Das ist nicht Matrix selbst. Für Webex nichts gefunden | Indirekt | Autoren „R. L. Barnes, Cisco“ und „M. Hodgson, The Matrix.org Foundation“ ([Entwurf 06](https://datatracker.ietf.org/doc/html/draft-ietf-mimi-protocol-06)) | 25.04.2026 |
| **Microsoft** (Teams, Skype, GitHub) | Teams-Brücke kam von Element, nicht von Microsoft | Indirekt | „EMS launches bridging for Microsoft Teams“ ([Element](https://element.io/blog/ems-launches-bridging-for-microsoft-teams)) | 14.04.2021 |
| **Slack / Salesforce** | Nur Brücken Dritter gefunden | Indirekt | [Element zu Teams und Slack](https://element.io/blog/microsoft-teams-and-slack-integration-using-matrix) | Ohne Datum |
| **Mattermost** | Eine Matrix-Brücke ist mit Mattermost als Herausgeber gelistet, Status Beta | Indirekt | „matrix-as-mm, Beta, By Mattermost / Jan Ostgren“ ([matrix.org](https://www.matrix.org/ecosystem/bridges/mattermost/)) | Abruf 30.12.2026 |
| **Nextcloud** | Talk kann über das Zusatzprogramm Matterbridge mit Matrix verbunden werden | Indirekt | „conversations on other chat services like MS Teams, Discord, Matrix and others“ ([Doku](https://docs.nextcloud.com/server/stable/user_manual/en/talk/matterbridge.html)) | Abruf 30.12.2026 |
| **Signal** | Lehnt eine Anbindung ab. Brücken stammen von Dritten | Indirekt | Eine Zusammenarbeit „sogar mit einem Matrix-Man-in-the-Middle-Routing-Dienst“ wäre „eine Verschlechterung unserer Datenschutzverpflichtungen“ ([netzpolitik.org](https://netzpolitik.org/2024/interoperabilitaet-whatsapp-soll-bald-mit-anderen-messengern-reden-koennen/)) | 2024 |
| **Apple, Discord, Telegram** | Nur Brücken Dritter gefunden, etwa für iMessage | Indirekt | [Wikipedia-Liste der Brücken](https://en.wikipedia.org/wiki/Matrix_(protocol)) | Abruf 30.12.2026 |
| **Palantir** | Eigenes Chatprodukt, Protokoll nicht genannt | Kein Beleg | „Palantir Chat interoperates with existing messaging systems“ ([Broschüre](https://www.palantir.com/assets/xrfr7uokpv1b/4JWbqPQ8d6vYcNijOVqD0D/2857507783a328b6ddb6aef1ffc5fac4/Palantir_for_Secure_Collaboration__1_.pdf)) | Ohne Datum |
| **SAP** | Eine gezielte Suche ohne Treffer | Kein Beleg | – | 30.12.2026 |
| **Zoom, Samsung, Oracle, Rakuten/Viber** | Eine gemeinsame Suche ohne Treffer | Kein Beleg | – | 30.12.2026 |
| **Accenture, Capgemini, Atos/Eviden, Sopra Steria** | Zwei gemeinsame Suchen ohne Treffer | Kein Beleg | – | 30.12.2026 |
| **Airbus, Rheinmetall, Leonardo, Lockheed Martin, Saab, Hensoldt** | Eine gemeinsame Suche ohne Treffer. Militärische Nutzer wie Bundeswehr und NATO sind belegt, aber keine dieser Firmen | Kein Beleg | – | 30.12.2026 |

## WhatsApp und Messenger unter dem EU-Digitalgesetz (DMA)

- **Protokoll:** Meta bevorzugt das Signal-Protokoll, erlaubt aber andere mit nachweislich gleicher Sicherheit. Die Verbindung läuft über WhatsApps eigenes Protokoll, „based on the Extensible Messaging and Presence Protocol – XMPP“ ([Meta, 06.03.2024](https://engineering.fb.com/2024/03/06/security/whatsapp-messenger-messaging-interoperability-eu/)). Matrix wird dort nicht genannt.
- **Vorführung:** Element zeigte die Kopplung im Februar 2024 auf der FOSDEM und einige Tage vorher der EU-Kommission.
- **Hindernisse laut Matrix:** Nur Nutzer im Europäischen Wirtschaftsraum sind erlaubt. Jeder Matrix-Serverbetreiber müsste einen eigenen Vertrag mit Meta schließen. Matrix nannte die Beschränkung auf EU-Nutzer „the biggest obstacle for productising the native Matrix<>WhatsApp bridge“.
- **Letzter gefundener Matrix-Stand (September 2024):** „this work will only happen if explicitly sponsored by an organisation“. Eine neuere Meldung wurde nicht gefunden.
- **Aktive Partner:** Seit November 2025 [BirdyChat und Haiket](https://about.fb.com/news/2025/11/messaging-interoperability-whatsapp-enables-third-party-chats-for-users-in-europe/). Die [EU-Kommission](https://digital-markets-act.ec.europa.eu/businesses-portal/messaging-interoperability_en) bestätigt zwei Starts.
- **Dezember 2026:** BirdyChat heißt jetzt Balsio und ist „the first partner to go live with third-party group chats“ ([Meta, 04.12.2026](https://about.fb.com/news/2026/12/messaging-interoperability-whatsapp-brings-group-messaging-to-third-party-chats-in-europe/)). Weitere Partner sind angekündigt, aber nicht genannt.
- **Facebook Messenger:** Kein aktiver Partner gefunden.

Die übliche WhatsApp-Brücke für Matrix (mautrix-whatsapp) koppelt sich als weiteres Gerät an ein WhatsApp-Konto. Sie nutzt nicht die DMA-Schnittstelle.

## Palantir im Einzelnen

Geprüft und ohne Matrix-Fund:

- drei weitere Websuchen, auch gezielt auf Palantir-Seiten, GitHub und dem Stellenportal Lever
- der Text der Broschüre zu Palantir Chat
- `palantir.com/.well-known/matrix/`
- Programme der Matrix-Konferenzen [2025](https://cfp.2025.matrix.org/matrix-conf-2025/schedule/) (60 Einträge) und [2026](https://cfp.2026.matrix.org/matrix-conference-2026/schedule/) (70 Einträge)
- die Mitgliederliste der Matrix.org Foundation

Welche „existing messaging systems“ Palantir Chat anbindet, bleibt offen. GitHub-Repositorys von Palantir wurden nicht einzeln durchgesehen.

## Grenzen

- Die Matrix-Einträge wurden nur auf je einer Hauptdomain pro Firma geprüft. Unterdomains und interne Server fehlen.
- Viele Firmen wurden nur mit einer gemeinsamen Suche geprüft. Das gilt besonders für die Gruppe „Kein Beleg“.
- Offizielle Matrix-Räume von Google- oder Microsoft-Projekten wurden gesucht, aber nicht gefunden. Das Raumverzeichnis wurde nicht durchsucht.
- Die Teilnahme von Matrix am Summer of Code nach 2021 ist nicht geklärt.
- Aussagen von Element, Thales, T-Systems und Rocket.Chat sind Herstellerangaben.
- Barmer: `apk_scans_proprietaer.md` führt die App als „Matrix“. In der Ergebnistabelle steht der Zusatz „Trixnity“ nur bei der KKH.
