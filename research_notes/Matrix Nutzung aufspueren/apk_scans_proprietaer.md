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
