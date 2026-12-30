# Föderation und Internet-Scanner: welche Matrix-Raumtypen sind wirklich im Einsatz?

Stand: 30.12.2026. Kurzer Durchgang, nur öffentliche Endpunkte ohne Anmeldung.

**Ergebnis:** In 7.862 Verzeichniseinträgen von 86 Homeservern haben 966 einen Raumtyp. 916 davon sind normale Spaces, nur **50 (0,6 %) tragen einen anderen Typ**. Der beste Fund ist `haven.software` mit **18 öffentlichen 3D-Welten** vom Typ `org.matrix.msc3815.world`. Auch Commets Kalender und der Forentyp `pl.chrome.forum` kommen in echten Räumen vor, je einmal.

## Raumtypen im öffentlichen Verzeichnis

Beobachtet sind Typ, Anzahl, Server und Raumname. Die Spalte „Projekt“ ist eine Zuordnung; „belegt“ heißt, dass die Zeichenkette im Quellcode oder in unserem Raumtypen-Bericht steht. Welche Software einen Raum angelegt hat, zeigt das Verzeichnis nicht.

| Raumtyp | Einträge | Server | Projekt | Sicherheit |
|---|---:|---:|---|---|
| (keiner) | 6.896 | 84 | normaler Chat | – |
| `m.space` | 916 | 73 | Spezifikation | belegt |
| `org.matrix.msc3815.world` | 18 | 1 | Buzzar / Third Room (3D-Welten) | belegt; Buzzar naheliegend, ein Raum heißt „Buzzar Test Room“ |
| `org.matrix.msc3417.call` | 13 (12 verschiedene) | 10 | Sprach-/Videoraum, u. a. Element, Cinny, Commet | belegt |
| `io.element.video` | 13 | 8 | Element-Videoraum | belegt ([matrix-js-sdk](https://github.com/matrix-org/matrix-js-sdk/blob/develop/src/@types/event.ts)) |
| `org.matrix.msc4501.social.group` | 1 | 1 | Haven, evtl. PIAF (Social) | Typ belegt, Haven wegen des Servers naheliegend |
| `org.matrix.msc3639.social.profile` | 1 | 1 | vermutlich älterer MSC-Name für Social-Profile, evtl. MinesTRIX/PIAF | **Vermutung** |
| `chat.commet.calendar` | 1 | 1 | Commet-Kalender | belegt |
| `pl.chrome.forum` | 1 | 1 | Forenraum, u. a. in Sable | belegt |
| `support.feline.policy.lists.msc.v1` | 1 | 1 | Mjolnir-Sperrliste | belegt ([PolicyList.ts](https://github.com/matrix-org/mjolnir/blob/main/src/models/PolicyList.ts)) |
| `public_chat` | 1 | 1 | vermutlich Fehlbedienung: Name einer Raumvorlage als Typ eingetragen | **Vermutung** |

Neu gegenüber dem Raumtypen-Bericht sind `org.matrix.msc3639.social.profile`, `io.element.video`, die genaue Mjolnir-Zeichenkette und `public_chat` sowie der Nachweis, dass die übrigen Typen im Netz vorkommen.

**Wo die Räume liegen**

- **haven.software:** 18 Welten, darunter „Mobile Home Camping Resort“ (8 Mitglieder), „Backrooms Maze“ (7), „Third Room Public“ (5) und „Leon Cathedral Cloisters“ (5). Die Welten haben 4 bis 8 Mitglieder. Das spricht eher für eine Vorführ- und Testumgebung als für breite Nutzung (Vermutung). Dazu die Social-Gruppe „Haven Software“ (18).
- **bark.lgbt:** Kalender „Events“ (2 Mitglieder) und Forum „Discussions“ (1).
- **the-apothecary.club:** Sperrliste „[List] Spam“ (27) und ein Social-Profilraum (10).
- **Videoräume:** piratenpartei.de nutzt drei, etwa „Stammtisch Braunschweig“ (9) und „Videoraum Neumitgliederempfang“ (6). Fedora hat die „Community Ops Lounge“ (49). Sie erscheint auf `fedora.im` und `fedoraproject.org` und ist oben doppelt gezählt.

**Nicht gefunden:** NeoDateFix, PIAF-Notizen, Circles, Hacker Town, BugMine, TI-Messenger-Typen und der neue Typ `m.policy`. Das belegt keine fehlende Nutzung, denn solche Räume sind meist privat.

**Eigene Event-Typen** lassen sich so nicht finden. Das Verzeichnis liefert nur Metadaten. Dafür müsste man Raum-State lesen, was hier ausgeschlossen war.

## Vorgehen

1. `GET /.well-known/matrix/client`, danach `GET /_matrix/client/v3/publicRooms?limit=500` mit Weiterblättern und 1 s Pause je Seite. Ehrlicher User-Agent, höchstens 12 Server gleichzeitig, keine Wiederholung bei Ablehnung.
2. Runde 1: 101 bekannte Server. Runde 2: die 200 Server mit den meisten Räumen in der öffentlichen [Sitemap von MatrixRooms.info](https://matrixrooms.info/stats/sitemap.xml), soweit nicht schon abgefragt. Das sind deutlich mehr als die angepeilten paar Dutzend, aber je Server nur wenige Abrufe.
3. Doppelte Räume wurden je Server entfernt, **nicht serverübergreifend**. 7.862 ist daher die Zahl der Einträge, nicht der verschiedenen Räume.

| Antwort | Server |
|---|---:|
| Verzeichnis offen | 86 (84 mit Räumen), alle vollständig gelesen |
| Anmeldung verlangt (401) | 157 |
| Verbindungs- oder TLS-Fehler | 27 |
| Kein Endpunkt (404) | 22 |
| Kein JSON / Serverfehler | 8 |
| **Summe** | **300** (301 abgefragt, zwei Namen zeigen auf denselben Server) |

## Vorhandene Statistiken und Listen

| Quelle | Inhalt | Zugang |
|---|---|---|
| [MatrixRooms.info](https://matrixrooms.info/stats.md) | 20.836 Server online, 3.937 indexierbar, 20.523 Räume. Software: 15.592 Synapse, 2.224 Continuwuity, 2.156 Tuwunel, 444 Conduit, 214 Dendrite, 206 andere | Website und Sitemap (7,4 MB, 41.374 Adressen, Räume auf 1.815 Servern) sind für Crawler frei. **Die API führt `room_type`, ihre `robots.txt` verbietet aber jeden automatischen Abruf.** |
| [MRS](https://github.com/etkecc/mrs) | Software hinter MatrixRooms.info, AGPL | frei; selbst betreibbar, fragt Verzeichnisse über die Föderations-API ab |
| [DSN Traveller, KIT](https://www.dsn.kastel.kit.edu/matrix/traveller/data.html) | anonymisierter Netzgraph vom 25.07.2018: Nutzer, Server, Räume | 2 MiB, CC BY 4.0. Vermutlich ohne Raumtypen (nicht heruntergeladen); älter als die heutigen Typen |
| servers.joinmatrix.org | Serverliste | im Test nicht erreichbar (Verbindung abgebrochen) |
| serverstats.nordgedanken.dev | frühere Serverstatistik | im Test nicht erreichbar |
| [Federation Tester](https://federationtester.matrix.org/) | prüft einzelne Server | keine Gesamtdaten gefunden |

Ein paar API-Abrufe bei MatrixRooms.info (Statistik und Probesuche) liefen, bevor die `robots.txt` gelesen war. Danach wurde die API nicht mehr benutzt. Die Softwarezahlen oben stammen aus diesem Statistik-Abruf.

## Internet-Scanner

**Netlas liefert Trefferzahlen ohne Konto.** Abfrage: `https://app.netlas.io/api/responses_count/?q=…`

| Abfrage | Treffer |
|---|---:|
| `http.headers.server:Synapse*` | 6.315 |
| `uri:*_matrix*` | 6.247 |
| `http.title:"Synapse is running"` | 2.529 |
| `port:8448` | 71 |
| `http.title:"Element"` | 13.464 (unscharf, das Wort ist zu allgemein) |
| `http.title:"Synapse Admin"` | 853 |
| `http.title:"Matrix Authentication Service"` | 541 |
| `http.title:"Cinny"` | 329 |
| `http.title:"Element Call"` | 298 |
| `http.title:"FluffyChat"` | 59 |
| `http.title:"Commet"` | 52 |
| `http.title:"Hydrogen Chat"` | 47 |
| `http.title:"NeoBoard"` | 17 |
| `http.title:"SchildiChat"` | 14 |
| `http.title:"maubot"` | 7 |
| `http.title:"Third Room"` | 2 |

Das sind Antworten, nicht zwingend verschiedene Server. Titeltreffer wurden nicht einzeln geprüft; „Commet“, „NeoBoard“ und „Third Room“ können auch fremde Produkte sein. Port 8448 ist bei Netlas offenbar kaum erfasst und taugt dort nicht als Maß.

| Dienst | Ohne Konto | Mit Konto | Sinnvolle Abfrage (ungetestet) |
|---|---|---|---|
| Netlas | Trefferzahlen; auch die Ergebnissuche antwortete | [Community](https://netlas.io/pricing/): 50 Anfragen/Tag, 2.500 Suchergebnisse/Monat, nur nichtkommerziell | `http.title:"NeoBoard"`, `http.title:"Third Room"` |
| Shodan | Suche 403 (Bot-Schutz), API 401 | Gratiskonto: einfache Suche. Die [Mitgliedschaft](https://account.shodan.io/billing) ist eine Einmalzahlung mit mehr Ergebnissen und API-Zugriff; Preisangaben schwanken zwischen 49 und 69 USD. Eine gefilterte API-Suche kostet [1 Credit](https://help.shodan.io/the-basics/credit-types-explained) | `port:8448 "Synapse"`, Facetten `country,org,product` |
| Censys | nur JavaScript-Prüfseite | Gratiskonto: [100 Credits/Monat](https://docs.censys.com/docs/platform-credits-free-starter), je 1 Credit für Suche oder Bericht | Hosts mit Port 8448 und Server-Header `Synapse`, als Bericht nach Land. Syntax vor Ort prüfen |
| ZoomEye, FOFA | Seite lädt, Trefferzahl im HTML nicht auslesbar | nicht geprüft | `port=8448`; FOFA auch `header="Synapse"` |

Einen veröffentlichten Bericht mit aktuellen Shodan- oder Censys-Zahlen zu Matrix fanden wir nicht. Scanner sehen nur Software an der Oberfläche, **keine Raum- oder Event-Typen**. Sie helfen beim Finden besonderer Webclients, nicht beim Zählen von Räumen.

## Grenzen

- **Kleine, verzerrte Stichprobe:** 86 von rund 20.800 Servern, bevorzugt große und offene. Mehr als die Hälfte der abgefragten Server verlangt eine Anmeldung.
- **Nur öffentlich gelistete Räume.** Kalender, Notizen, Meetings und Spiele sind meist privat. Die Zahlen sind Untergrenzen und keine Marktanteile.
- **matrix.org** zeigt ohne Anmeldung nur 97 Räume, in der MatrixRooms-Sitemap stehen für diesen Server 1.078.

## Lohnender nächster Schritt

1. **etke.cc fragen**, ob sie für MatrixRooms.info eine Auszählung nach `room_type` herausgeben oder die API-Nutzung erlauben. Das deckt rund 20.500 Räume auf einmal ab, ohne einen einzigen weiteren Server zu belasten.
2. **haven.software genauer ansehen:** der einzige gefundene Server mit einer ganzen Sammlung von Nicht-Chat-Räumen.
3. Falls etke.cc ablehnt: die übrigen rund 1.500 Server der Sitemap langsam abfragen. Viele neue Typen sind dort nicht sicher, da Runde 2 mit 200 Servern nur zwei zusätzliche Typen brachte, beide auf haven.software.

## Anhang: abgefragte Server

**Geantwortet (Einträge):** tchncs.de (1586), mozilla.org (1200), midov.pl (485), stadtgestalten.org (375), nerdsin.space (284), fosdem.org (261), fedora.im (248), asra.gr (228), grin.hu (194), gnome.org (175), ngmvs.one (174), nixos.org (141), fedoraproject.org (125), the-apothecary.club (112), tum.de (111), piratenpartei.de (107), opensuse.org (99), matrix.org (97), glasgow.social (82), utwente.io (79), cat.casa (73), aria-net.org (63), nope.chat (59), auxolotl.org (59), n1ko.dev (57), mxchat.cz (52), uni-goettingen.de (51), mindlesstux.com (50), bark.lgbt (43), pixelplanet.fun (42), riot.firechicken.net (41), jupiterbroadcasting.com (35), systemausfall.org (35), maunium.net (34), vow.chat (34), matrix.sensin.eu (33), osgeo.org (32), matrix.utopiastadt.eu (32), fsfe.org (30), in.tum.de (30), darkfasel.net (29), hackerspace.pl (29), dobro.bar (29), genzedong.xyz (28), moodle.com (27), continuwuity.org (26), almalinux.im (26), sk.community (26), c1.uba.be (25), foxyden.eu (24), chat.marimoko.biz (23), 4d2.org (22), hackerspace-bremen.de (22), haven.software (21), matrix.solved.cz (21), aowis.org (21), matrix.gibiris.org (20), gwdg.de (20), matrixim.cc (20), gemeinsam.jetzt (19), matrix.openlab-augsburg.de (19), matrix.teckids.org (19), chiefgyk3d.com (18), mtka.eu (18), nymtech.chat (18), fyrfli.chat (18), matrix.oevsv.at (17), matrix.elnovenocirculo.com (17), kompot.si (17), computyourself.fr (17), squirrel.rocks (16), jharmison.dev (16), dontremember.me (16), matrix.the-creed.org (14), matrix.taglar.feste-ip.net (14), socialnetwork24.com (13), aftermath.gg (13), dendrite.matrix.org (12), mint.lgbt (11), grapheneos.org (9), rollenspiel.chat (8), underworld.fr (8), archlinux.org (4), explodie.org (4), gitter.im (0), mtrnord.blog (0)

**Kein Endpunkt (404), 22:** envs.net, privacytools.io, rwth-aachen.de, uni-hannover.de, tedomum.net, feneas.org, cactus.chat, libera.chat, acter.global, commet.chat, haven.chat, web3.foundation, freifunk.net, disroot.org, kabi.tk, oftc.net, tetaneutral.net, tu-chemnitz.de, privex.io, nakama.tv, bonfire.link, digigov.grnet.gr

**Anmeldung verlangt (401), 157:** nitro.chat, kde.org, ubuntu.com, matrix.im, unredacted.org, catgirl.cloud, cutefunny.art, synod.im, tuwien.ac.at, tu-dresden.de, fau.de, hu-berlin.de, ccc.ac, fachschaften.org, systemli.org, zirco.dev, pixie.town, converser.eu, poddery.com, element.io, beeper.com, neko.dev, t2bot.io, monero.social, parity.io, decred.org, pub.solar, linuxdelta.com, foad.me.uk, integrations.ems.host, stratum0.org, c3d2.de, thirdroom.io, matrix.fbi.h-da.de, themultiverse.school, rebuild.chat, developers.italia.it, uchar.uz, lamyne.org, dnull.xyz, matrix.tu-bs.de, kif.rocks, matrix.eclipse.org, matrix.debian.social, prometheus.physik.uni-kiel.de, matrix.lrn.fm, 42.chat, datanauten.de, fairydust.space, matrix.interhop.org, freiburg.social, matrix.fedibird.com, consoledated.com, cyberia.club, arcticfoxes.net, matrix.lmu.de, tiers-lieux.org, staffchat.ethz.ch, fossi-chat.org, libre.bzh, matrix.binary-kitchen.de, chat.dezentrale.space, club1.fr, matrix.eigenbaukombinat.de, epfl.ch, exarius.org, uni-jena.de, hope.net, matrix.c3re.de, labyrin.org, private.coffee, seattlematrix.org, matrix.nrp-nautilus.io, allhandsactive.org, ungleich.ch, codestorm.net, noevil.pl, deprutser.be, frei.chat, yatrix.org, postmarketos.org, matrix.domainepublic.net, norge.chat, poa.st, matrix.informatik.uni-bonn.de, homelabber.fr, chat.tugraz.at, m3x.baumhaus.digital, koots.net, matrix.kyiv.dcomm.net.ua, devconf.cz, matrix.uni-marburg.de, matrix.cyber4edu.org, matrix.cccgoe.de, chatwave.org, chaos.jetzt, polymake.org, group.lt, matrix.eclabs.de, nether.im, entropia.de, pikaviestin.fi, mochiart.moe, phys.ethz.ch, chatbrainz.org, rimfaxe.net, das-labor.org, laquadrature.net, interfoodcoop.net, inf.ethz.ch, kimiblock.top, piratenpartei.ch, dod.ngo, worldethicaldataforum.org, synyx.de, infosec.exchange, mgamers.com, mtux.nl, bitcoin-xbt.xyz, shokoanime.com, matrix.unibw.de, gstreamer.org, starfallinn.com, chat.grisu.app, matrix.neondystopia.world, pawb.social, studibla.ch, techniverse.net, lightnode.ru, carnot.cc, studentchat.ethz.ch, nerdberg.de, data.coop, matrix.lrz.de, inex.rocks, pumpkinmc.org, poweron.dk, darksheep.chat, matrix.rezel.net, praxis.red, cttue.de, thorp.eu, sizecraft.net, apexive.com, virto.community, matrix.yourdevice.ch, matrix.ergonaut.space, etke.cc, opensource.mt, altlinux.org, underzsea.com, wetfish.chat, matrix.uni-greifswald.de, klasseklima.org, tsuki.games, mentormerlin.com, keimai.space

**Kein JSON, 7:** debian.social, halogen.city, status.im, blackforestbytes.com, transfem.dev, hackint.org, sans-nuage.fr

**Verbindungs- oder TLS-Fehler, 27:** matrix.thisisjoes.site, chat.interbyte.de, hackliberty.org, perthchat.org, conduit.rs, chat.mistli.net, matrix.eu.org, sibnsk.net, m-1.acter.global, matrix.parity.io, spec.cat, jugendhacks.de, snopyta.org, exozy.me, studichat.de, thirdroom.dev, darc.de, cleverlibre.org, lpc.events, olli.ng, events.ccc.de, hack-hro.de, 3dns.eu, feegle.nerv-project.eu, matrix.un-hack-bar.de, immercord.de, wpm.pub

**Serverfehler (502), 1:** raim.ist

Rohdaten und Skripte (temporär): `/tmp/claude-0/s/461435542843/scratchpad/fed/` (`crawl.py`, `agg.py`, `r1.jsonl`, `r2.jsonl`).
