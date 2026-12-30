# APK-Scans proprietärer Apps (30.12.2026)

Statische Suche nach Zeichenketten mit `scan_apk.py`; keine App wurde gestartet oder dekompiliert.

| App | Version | Quelle | Ergebnis | Echtheit |
|---|---|---|---|---|
| Beeper `com.beeper.android` | 4.70.3 | APKPure, geladen mit apkeep 1.1.0 | Matrix; 135 eigene `com.beeper`-Namen | Signatur gültig, Zertifikat nennt Beeper; kein offizieller Fingerabdruck zum Abgleich gefunden |
| Reddit `com.reddit.frontpage` | 2022.43.0 | Aptoide | Matrix Android SDK, Server `matrix.redditspace.com`; kein eindeutig eigener Event-Typ | Fingerabdruck stimmt mit `reddit.com/.well-known/assetlinks.json` überein |
| TK-App `de.tk.tkapp` | 3.12.0 | Aptoide | keine Spur | Signatur gültig, nicht abgeglichen |
| AOK Mein Leben `de.aok.digen` | 2.6.12 | Aptoide | keine Spur | Signatur gültig, nicht abgeglichen |
| LaoApp `com.unitel.mocha.app` | 1.0.33 | Aptoide | keine Spur; XMPP und Linphone | Signatur gültig, nicht abgeglichen |

"Keine Spur" gilt nur für diese Datei; die Versionen bei Aptoide können veraltet sein.

## Beeper: Namen, die im geprüften offenen Code fehlen (78)

Verglichen mit: acterglobal/_a3, beeper/ai-bridge, beeper/bridge-manager, beeper/desktop-api-js, cinnyapp/_cinny, commetchat/_commet, element-hq/_element-web, gomuks/gomuks, lightning, matrix-org/_matrix-hookshot, matrix-org/_matrix-js-sdk, mautrix/_go, mautrix/docs, mautrix/go, mautrix/imessage, mautrix/meta, mautrix/signal, mautrix/telegram, mautrix/whatsapp, mxorg, nordeck/_matrix-meetings, nordeck/_matrix-neoboard, nordeck/_matrix-poll, ruma/_ruma, the-draupnir-project/_Draupnir, toger5/_TheBoard, zam. Die Art (State, Nachricht, Account Data, Feld in einem Event, lokale Einstellung) ist aus der Zeichenkette **nicht** ablesbar.

- `com.beeper.auto_archive_settings`
- `com.beeper.blast`
- `com.beeper.blast.batch`
- `com.beeper.blasts`
- `com.beeper.bookmark`
- `com.beeper.bookmarks`
- `com.beeper.bridge_state`
- `com.beeper.buttons`
- `com.beeper.change_reason`
- `com.beeper.chat`
- `com.beeper.chat_list_rules`
- `com.beeper.chats.auto_archive`
- `com.beeper.chats.reminder`
- `com.beeper.chats.snoozed`
- `com.beeper.current_content`
- `com.beeper.delay`
- `com.beeper.derive_dm_sender_names`
- `com.beeper.draft`
- `com.beeper.emoji_skin_tone`
- `com.beeper.enable_nudges`
- `com.beeper.expect_revision_id`
- `com.beeper.favourites_order`
- `com.beeper.freebie_usage`
- `com.beeper.gemini-agent.login.cookies`
- `com.beeper.handled_app_store_review.android`
- `com.beeper.icon.alias`
- `com.beeper.icon.default`
- `com.beeper.icon.order`
- `com.beeper.icon.preview`
- `com.beeper.image_pack`
- `com.beeper.imessage.id`
- `com.beeper.inbox.done`
- `com.beeper.is_dm`
- `com.beeper.label`
- `com.beeper.label.active_hours`
- `com.beeper.label.child_account`
- `com.beeper.label.color`
- `com.beeper.label.icon`
- `com.beeper.label.inbox_visibility`
- `com.beeper.label.snoozed`
- `com.beeper.label.v1_uuid`
- `com.beeper.labels`
- `com.beeper.labels_v2.legacy_labels_alert_dismissed`
- `com.beeper.labs.tg_topics_as_spaces`
- `com.beeper.labs.wa_communities_as_spaces`
- `com.beeper.local`
- `com.beeper.local_bridge_state`
- `com.beeper.mark_read_when_archive`
- `com.beeper.markdown`
- `com.beeper.message_reminder`
- `com.beeper.message_requests.last_viewed_at`
- `com.beeper.multipart_upload`
- `com.beeper.muted`
- `com.beeper.nudge`
- `com.beeper.origin_client_ts`
- `com.beeper.origin_client_type`
- `com.beeper.origin_client_version`
- `com.beeper.profile_error`
- `com.beeper.recent_emoji_sp`
- `com.beeper.recovery_code_info`
- `com.beeper.reminder_settings`
- `com.beeper.reminders`
- `com.beeper.removed_message`
- `com.beeper.removed_messages`
- `com.beeper.request_app_store_review.android`
- `com.beeper.revision_id`
- `com.beeper.rooms.note_to_self`
- `com.beeper.rooms.notebook`
- `com.beeper.subscriptions.expiry_banner_dismissed`
- `com.beeper.target_room_id`
- `com.beeper.thread_follows`
- `com.beeper.threads.browser_fallback.blocked`
- `com.beeper.tip`
- `com.beeper.transcription.language`
- `com.beeper.union`
- `com.beeper.unknown_qr_code`
- `com.beeper.unmergeable`
- `com.beeper.whoami.user_info`

## Beeper: Namen, die auch im offenen Code stehen (57)

- `com.beeper.accept_message_request`
- `com.beeper.action_message`
- `com.beeper.allow_backward`
- `com.beeper.auto_join_invites`
- `com.beeper.bridge.identifiers`
- `com.beeper.bridge.is_bridge_bot`
- `com.beeper.bridge.is_network_bot`
- `com.beeper.bridge.network`
- `com.beeper.bridge.remote_id`
- `com.beeper.bridge.service`
- `com.beeper.bridge_account_id`
- `com.beeper.bridge_name`
- `com.beeper.bridged_emojis`
- `com.beeper.broadcast_outside_thread`
- `com.beeper.completed_at`
- `com.beeper.cross_room_id`
- `com.beeper.delete_chat`
- `com.beeper.disappearing_timer`
- `com.beeper.dont_render_edited`
- `com.beeper.dont_render_redacted_placeholder`
- `com.beeper.exclude_from_timeline`
- `com.beeper.from_backup`
- `com.beeper.fully_read.extra`
- `com.beeper.hs.order`
- `com.beeper.hs.order_string`
- `com.beeper.hs.suborder`
- `com.beeper.inbox.preview`
- `com.beeper.initial_members`
- `com.beeper.is_scheduled`
- `com.beeper.linkpreviews`
- `com.beeper.local_room_id`
- `com.beeper.max_age_ms`
- `com.beeper.max_messages`
- `com.beeper.message_request`
- `com.beeper.message_send_retry`
- `com.beeper.message_send_status`
- `com.beeper.metadata`
- `com.beeper.msc3870.upload_url`
- `com.beeper.msc4459.image_source_packs`
- `com.beeper.per_message_profile`
- `com.beeper.quote`
- `com.beeper.read.extra`
- `com.beeper.read.private.extra`
- `com.beeper.relates_to`
- `com.beeper.relation_snippet`
- `com.beeper.room_account_data`
- `com.beeper.room_features`
- `com.beeper.room_type`
- `com.beeper.room_type.v2`
- `com.beeper.stream`
- `com.beeper.to_device`
- `com.beeper.transcription`
- `com.beeper.transcription.model`
- `com.beeper.unique_id`
- `com.beeper.unresolved_media`
- `com.beeper.user_blocked`
- `com.beeper.view_limited`

## Durchlauf über APKPure (37 Apps, apkeep)

Signaturen sind gültig, aber nur bei Reddit mit einem offiziellen Fingerabdruck abgeglichen. Google-Zertifikat = von Google Play verwaltete Signatur.

| Paket | Version | Ergebnis | Zertifikat |
|---|---|---|---|
| `at.xtention.healthcare_messenger` |  | nicht geladen |  |
| `ch.klara.epost` | 1.56.0 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `care.amp.messenger.caritas` | 2023.11.0 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `chat.amp.tim.cherry` |  | nicht geladen |  |
| `app.twake.android.chat` | 3.0.0 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `chat.rocket.android` | 4.80.0 | keine Spur | CN=Rocket Chat, OU=RocketChat, O=RocketChat, L=Porto Alegre, ST=Rio Gr |
| `chat.amp.messenger` | 2025.12.0 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `com.oodrive.work` |  | nicht geladen |  |
| `com.reddit.frontpage` | 2026.49.0 | Matrix | CN=Mobile Apps, O=reddit Inc., L=San Francisco, ST=CA, C=US |
| `com.famedly.talk` | 2.89.0 | Matrix | CN=Marcel Radzio, OU=Unknown, O=Famedly, L=Berlin, ST=Berlin, C=DE |
| `com.rise_world.epa.kaufmaennischeKrankenkasse` | 3.3.1 | Matrix (Trixnity) | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `com.infinite.netsfere` | 6.13.0 | keine Spur | CN=Kris Rande, OU="Infinite Convergence Solutions, Inc.", O="Infinite  |
| `com.unitel.mocha.app` | 343 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `de.aok.digen` | 3.0.14 | Matrix (Trixnity) | CN=Tobias Fiebiger, OU=Referat Apps, O=AOK Bundesverband, L=Berlin, ST |
| `de.bwi.bwmessenger` | 2.29.1 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `de.barmer.ecare` | 3.5.3 | Matrix (Trixnity) | CN=Barmer GEK, OU=Barmer GEK, O=Barmer GEK, L=Barmer GEK, ST=Barmer GE |
| `de.bayern.stmuk.messenger.android` | 7.0.1 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `de.cherry.tim.urovision` |  | nicht geladen |  |
| `de.concat.timessengerprobyconcat` |  | nicht geladen |  |
| `de.bwi.messenger` | 2.29.0 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `de.rlp.schulchat` | 37.0.2 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `de.bwi.messenger.x` | 0.9.0 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `de.gedisa.apo_connect` | 3.1.1 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `de.tk.tkapp` | 11.3.1 | keine Spur | OU=Meine TK, O=Techniker Krankenkasse |
| `fr.gouv.tchap.a` | ? | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `im.filament.app` |  | nicht geladen |  |
| `global.acter.a3` | 1.25.18280 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `int.nato.ni2ce` | 1.9.0 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `im.next.app` | 26.07.29 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `io.meedio.android` |  | nicht geladen |  |
| `io.element.enterprise` | 25.06.0 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `lu.luxchat4gpe.android` | 3.22.19 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `lu.luxchat4gpe.android.x` |  | nicht geladen |  |
| `lu.luxchat4pro.android.x` |  | nicht geladen |  |
| `lu.etat.ci.luxchat.gov.android` | 3.22.16 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `tech.labrys.axiom.android` | 4.8.5 | unklar: nur Verschlüsselungsbibliothek vodozemac | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |
| `de.unimedizin_mainz.im` | 2.11.0 | Matrix | CN=Android, OU=Android, O=Google Inc., L=Mountain View, ST=California, |

KKH wurde zuerst übersehen; der Hinweis stand in der Lizenzliste der App (Trixnity). Das Skript erkennt Trixnity und vodozemac seitdem. AOK und LaoApp zeigten in den älteren Aptoide-Fassungen keine Spur, in den aktuellen Fassungen schon.

### Auffällige eigene Namen (Art aus der Zeichenkette nicht ablesbar)

- Famedly: `com.famedly.medical_order`, `com.famedly.task`, `com.famedly.task.list`, `com.famedly.task.state`, `com.famedly.room_type.contact_discovery`, `com.famedly.message_highlight`
- ApoPortal (GEDISA): `de.gedisa.chat.prescription`, `de.gedisa.chat.pharmacy`, `de.gedisa.chat.pharmacy.room.state`, `de.gedisa.client_request_status_key`
- Reddit: `com.reddit.chat.type`, `com.reddit.review_open`, `com.reddit.review_close`, `com.reddit.potentially_toxic`, `com.reddit.redacted_content`, `com.reddit.pinned_rooms`, `com.reddit.role.invite`
- ByCS: `m.room.hashed_pin`
- Schulchat RLP: `de.rlp.backup`, `m.poll.results`-ähnlich, `m.with_names`, `m.no_names`
- LaoApp: `m.laoid.verification_request`, `m.contact_sync`, `m.media_contents`
- Twake: `app.twake.chat.folders`, `app.twake.chat.meeting`, `app.twake.chat.voice_room`, `app.twake.chat.notes_room`
- Next: `m.room.ephemeral_local`

## Große Anbieter (APKPure)

- Keine Spur: Facebook, Messenger, WhatsApp, Instagram, Google Messages, Google Chat, Google Meet, Teams, Outlook, Slack, Discord, Telegram, Signal, Viber, Zoom, LinkedIn, Snapchat. Verpackter oder verschleierter Code kann Spuren verbergen.
- Nextcloud Talk: enthält die Verschlüsselungsbibliothek vodozemac, aber keine Spur des Matrix-Protokolls.
- Nicht geladen: Webex, Wickr, drei geratene Palantir-Paketnamen.

## Apps aus der Suche in anderen Stores (APKPure)

- Matrix enthalten: GroupAlarm `com.groupalarm.app` 3.3.4, Rappler `com.rappler.mobile` 2.0.3, BLACKPIN `de.blackpin.live` 3.6.2, GetSafeNow `com.getsafenow.app`, quali.chat `chat.quali.android`.
- Eigene Namen bei BLACKPIN: `de.blackpin.call.encryption_key`, `de.blackpin.call.encryption_key_request`, `m.custom_receipt.v2`.
- Nicht geladen: Vivendi Messenger, C-COM, zwei geratene Siemens-Paketnamen.
- SalaX Secure Messaging `com.ssh.securemessaging`: Ergebnis siehe unten.
  - com.ssh.securemessaging | 151 MB | uses Matrix 

## Asien und Südamerika (APKPure)

- Matrix: Owla `com.goldenowl.gochat` 1.9.8 (Vietnam).
- Unklar: Viettel Tammi `com.viettel.appviettel`: Verschlüsselungsbibliothek vodozemac im Modul "secretchatcrypto", keine Spur des Matrix-Protokolls.
- Keine Spur: Mocha `com.viettel.mocha.app`, LaoOne `com.unitel.laoone`.
- Nicht geladen: Beep Pakistan, Uchar, Nexxo Chat.

### Owla: eigene Namen (`com.goldenowl.gochat.*`, Art nicht ablesbar)

- `activity_viewed`
- `ai_access`
- `ai_answer`
- `ai_room.topics`
- `apk`
- `batch_anchor`
- `batch_id`
- `batch_index`
- `bots`
- `broadcast_center`
- `calendar`
- `channel_type`
- `company_owner`
- `crm`
- `crm_aliases`
- `crm_ref`
- `crm_touch`
- `customer`
- `device_report`
- `device_sync`
- `digest_settings`
- `digest_tasks_done`
- `directory`
- `directory_config`
- `directory_modules`
- `directory_public_rooms`
- `directory_settings`
- `discussion`
- `discussion_closed`
- `discussion_created`
- `discussion_digest`
- `documents`
- `external_accounts`
- `flags`
- `flow_source`
- `folders`
- `group`
- `history-sync`
- `home_dismissed`
- `i18n_key`
- `journal`
- `journal.feedback`
- `journal_config`
- `journal_status`
- `l10n_key`
- `l10n_params`
- `marked_unread`
- `meeting`
- `meeting_created`
- `meeting_rsvp`
- `migrations`
- `must_change_password`
- `mutes`
- `needs_consent`
- `note_transfer`
- `org_structure`
- `questions`
- `report`
- `room_directory`
- `room_groups`
- `roomtask_roots`
- `sample_data`
- `section_order`
- `starred_threads`
- `stg`
- `sticker_packs`
- `storage`
- `task_plans`
- `tasksl`
- `team.capabilities`
- `vault`
- `vault.device`
- `vault.devices`
- `vault.item`
- `vault.keys`
- `vault.keyshare`
- `vault.master`
- `vault.member`
- `vault.pm`
- `vault.pm_room`
- `vault.registry`
- `vault_favorites`

### Viettel-Familie, Nachtrag

- com.mytel.myid | 95 MB | no sign of Matrix 
- com.metfone.selfcare | 170 MB | no sign of Matrix 
