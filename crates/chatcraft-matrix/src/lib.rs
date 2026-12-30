//! Matrix backend for ChatCraft, built on `matrix-sdk`.
//!
//! It runs a Tokio runtime on a background thread, receives
//! [`Command`]s from the UI, and emits [`Event`]s. Mapping:
//!
//! | ChatCraft      | Matrix                                   |
//! |----------------|------------------------------------------|
//! | Server         | top-level space (`m.space`)              |
//! | Category       | sub-space of a top-level space           |
//! | Channel        | room that is a child of a space          |
//! | Home / DMs     | direct rooms and rooms in no space       |
//! | Voice channel  | room with type `org.matrix.msc3417.call` |
//! | Thread         | `m.thread` relation                      |
//! | Reaction       | `m.reaction` annotation                  |

#![recursion_limit = "256"]

pub mod convert;
pub mod inventory;
mod rooms;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use matrix_sdk::{
    Client, Room,
    authentication::matrix::MatrixSession,
    config::SyncSettings,
    deserialized_responses::EncryptionInfo,
    media::{MediaFormat, MediaRequestParameters},
    room::MessagesOptions,
    encryption::recovery::RecoveryState,
    notification_settings::RoomNotificationMode,
    ruma::{
        DeviceId, Int, OwnedEventId, OwnedRoomOrAliasId, OwnedTransactionId, OwnedUserId, RoomId, UInt,
        api::client::{
            presence::set_presence,
            receipt::create_receipt::v3::ReceiptType,
            room::{Visibility, create_room::v3::Request as CreateRoomRequest},
            uiaa,
        },
        api::error::{ErrorKind, RetryAfter},
        events::{
            AnySyncEphemeralRoomEvent, AnySyncTimelineEvent,
            reaction::ReactionEventContent,
            receipt::ReceiptThread,
            relation::{Annotation, InReplyTo, Thread},
            room::{
                MediaSource,
                message::{Relation, ReplacementMetadata, RoomMessageEventContent},
            },
        },
        presence::PresenceState,
        serde::Raw,
    },
};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use chatcraft_core::model::*;
use chatcraft_core::protocol::{self, AccountInfo, BackendHandle, Command, DeviceInfo, Emitter, Event, Outgoing, SyncStatus, Waker};

use crate::convert::Converted;

/// Prefix marking an encrypted attachment; followed by the `file` JSON.
pub const ENCRYPTED_MEDIA_PREFIX: &str = "mxc-encrypted:";

#[derive(Serialize, Deserialize)]
struct SavedSession {
    homeserver: String,
    db_path: PathBuf,
    session: MatrixSession,
    #[serde(default)]
    display_name: Option<String>,
}

#[derive(Clone, Debug)]
struct ReactionRef {
    room: String,
    target: String,
    key: String,
    sender: String,
}

#[derive(Default)]
struct Shared {
    /// Pagination token per room for loading older history.
    back_tokens: HashMap<String, Option<String>>,
    /// Reaction event id -> what it annotated, so redactions can undo it.
    reactions: HashMap<String, ReactionRef>,
    /// Own reactions: (room, target, key) -> reaction event id.
    my_reactions: HashMap<(String, String, String), String>,
    my_user_id: String,
    /// Rooms the user muted this session, reflected onto their channels.
    muted: HashSet<String>,
}

struct Backend {
    data_dir: PathBuf,
    emit: Emitter,
    client: Mutex<Option<Client>>,
    inventories: Mutex<Arc<inventory::Inventories>>,
    shared: Arc<Mutex<Shared>>,
    sync_task: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

/// Start the Matrix backend. `data_dir` holds the session file and stores.
pub fn connect(waker: Waker, data_dir: PathBuf) -> BackendHandle {
    let (handle, port) = protocol::channel("matrix", waker);
    std::thread::Builder::new()
        .name("chatcraft-matrix".into())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().expect("tokio runtime");
            let backend = Arc::new(Backend {
                data_dir,
                inventories: Mutex::new(inventory::Inventories::new(port.emitter())),
                emit: port.emitter(),
                client: Mutex::new(None),
                shared: Arc::default(),
                sync_task: Mutex::new(None),
            });
            // Bridge the blocking std receiver into the async world.
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            std::thread::spawn(move || {
                while let Ok(cmd) = port.commands.recv() {
                    if tx.send(cmd).is_err() {
                        break;
                    }
                }
            });
            rt.block_on(async move {
                while let Some(cmd) = rx.recv().await {
                    let b = backend.clone();
                    // Login/logout must be ordered; everything else runs concurrently.
                    let ordered = matches!(
                        cmd,
                        Command::Restore
                            | Command::Login(_)
                            | Command::Register(_)
                            | Command::Logout
                            | Command::SwitchAccount { .. }
                            | Command::AddAccount
                    );
                    let fut = async move {
                        let label = command_label(&cmd);
                        if let Err(e) = b.handle(cmd).await {
                            tracing::warn!("{label} failed: {e:#}");
                            b.emit.emit(Event::Error(format!("{label} failed: {e:#}")));
                        }
                    };
                    if ordered {
                        fut.await
                    } else {
                        tokio::spawn(fut);
                    }
                }
            });
        })
        .expect("spawn matrix thread");
    handle
}

fn command_label(cmd: &Command) -> &'static str {
    match cmd {
        Command::Restore => "Restoring session",
        Command::Login(_) => "Login",
        Command::Register(_) => "Registration",
        Command::Logout => "Logout",
        Command::SwitchAccount { .. } => "Switching account",
        Command::AddAccount => "Adding account",
        Command::Paginate { .. } => "Loading history",
        Command::Send(_) => "Sending",
        Command::Upload { .. } => "Upload",
        Command::Edit { .. } => "Edit",
        Command::Redact { .. } => "Delete",
        Command::React { .. } | Command::Unreact { .. } => "Reaction",
        Command::Typing { .. } => "Typing notice",
        Command::MarkRead { .. } => "Read receipt",
        Command::Pin { .. } => "Pin",
        Command::LoadMembers { .. } => "Loading members",
        Command::Join { .. } => "Join",
        Command::AcceptInvite { .. } => "Accepting invite",
        Command::Leave { .. } => "Leave",
        Command::CreateServer { .. } => "Creating server",
        Command::CreateChannel { .. } => "Creating channel",
        Command::SetTopic { .. } => "Setting topic",
        Command::RenameChannel { .. } => "Rename",
        Command::Invite { .. } => "Invite",
        Command::Kick { .. } => "Kick",
        Command::Ban { .. } => "Ban",
        Command::SetPowerLevel { .. } => "Changing role",
        Command::OpenDm { .. } => "Opening DM",
        Command::SetMuted { .. } => "Mute",
        Command::Forward { .. } => "Forward",
        Command::CreatePoll { .. } => "Creating poll",
        Command::VotePoll { .. } => "Voting",
        Command::EndPoll { .. } => "Closing poll",
        Command::ListDevices => "Loading devices",
        Command::VerifyDevice { .. } => "Verifying device",
        Command::SetupRecovery => "Setting up recovery",
        Command::RecoverWithKey { .. } => "Recovering keys",
        Command::FetchMedia { .. } => "Media download",
        Command::InventoryOpen { .. } => "Opening the inventory",
        Command::InventoryCreate { .. } => "Starting the inventory",
        Command::InventoryChange { .. } => "Changing the inventory",
        Command::InventoryPhoto { .. } => "Adding the photo",
        Command::InventoryImport { .. } => "Import",
        Command::SetDisplayName(_) => "Changing name",
        Command::SetPresence { .. } => "Setting status",
    }
}

/// Legacy single-account session file (migrated on first restore).
fn legacy_session_file(dir: &Path) -> PathBuf {
    dir.join("session.json")
}

fn sessions_dir(dir: &Path) -> PathBuf {
    dir.join("sessions")
}

fn session_file(dir: &Path, user_id: &str) -> PathBuf {
    sessions_dir(dir).join(format!("{}.json", sanitize(user_id)))
}

fn active_file(dir: &Path) -> PathBuf {
    dir.join("active-account")
}

fn sanitize(s: &str) -> String {
    s.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect()
}

impl Backend {
    async fn client(&self) -> Result<Client> {
        self.client.lock().await.clone().ok_or_else(|| anyhow!("not logged in"))
    }

    async fn inventories(&self) -> Arc<inventory::Inventories> {
        self.inventories.lock().await.clone()
    }

    /// Forget the open inventories of the account that is leaving.
    async fn close_inventories(&self) {
        let fresh = inventory::Inventories::new(self.emit.clone());
        std::mem::replace(&mut *self.inventories.lock().await, fresh).close();
    }

    async fn room(&self, id: &str) -> Result<Room> {
        let client = self.client().await?;
        let rid = <&matrix_sdk::ruma::RoomId>::try_from(id).context("bad room id")?;
        client.get_room(rid).ok_or_else(|| anyhow!("unknown room {id}"))
    }

    async fn handle(self: &Arc<Self>, cmd: Command) -> Result<()> {
        match cmd {
            Command::Restore => self.restore().await,
            Command::Login(req) => {
                let r = self.login(&req.homeserver, &req.username, &req.password, false).await;
                if let Err(e) = &r {
                    self.emit.emit(Event::LoginFailed(format!("{e:#}")));
                }
                Ok(())
            }
            Command::Register(req) => {
                let r = self.login(&req.homeserver, &req.username, &req.password, true).await;
                if let Err(e) = &r {
                    self.emit.emit(Event::LoginFailed(format!("{e:#}")));
                }
                Ok(())
            }
            Command::Logout => self.logout().await,
            Command::SwitchAccount { user_id } => self.switch(&user_id).await,
            Command::AddAccount => {
                self.stop_current().await;
                let _ = tokio::fs::remove_file(active_file(&self.data_dir)).await;
                self.emit.emit(Event::LoggedOut);
                self.emit_accounts(None).await;
                Ok(())
            }
            Command::Paginate { channel } => self.paginate(&channel).await,
            Command::Send(out) => {
                let channel = out.channel.clone();
                let txn_id = out.txn_id.clone();
                let result = self.send(out).await.map_err(|e| format!("{e:#}"));
                self.emit.emit(Event::SendResult { channel, txn_id, result });
                Ok(())
            }
            Command::Upload { channel, path } => {
                let room = self.room(&channel).await?;
                let data = tokio::fs::read(&path).await.with_context(|| format!("reading {path}"))?;
                let name = Path::new(&path).file_name().and_then(|n| n.to_str()).unwrap_or("file").to_owned();
                let mime = guess_mime(&name);
                room.send_attachment(name, &mime, data, matrix_sdk::attachment::AttachmentConfig::new()).await?;
                Ok(())
            }
            Command::Edit { channel, message, body } => {
                let room = self.room(&channel).await?;
                let eid = OwnedEventId::try_from(message)?;
                let content = RoomMessageEventContent::text_markdown(body)
                    .make_replacement(ReplacementMetadata::new(eid, None));
                room.send(content).await?;
                Ok(())
            }
            Command::Redact { channel, message, reason } => {
                let room = self.room(&channel).await?;
                room.redact(&OwnedEventId::try_from(message)?, reason.as_deref(), None).await?;
                Ok(())
            }
            Command::React { channel, message, key } => {
                let room = self.room(&channel).await?;
                let eid = OwnedEventId::try_from(message.clone())?;
                let resp = room.send(ReactionEventContent::new(Annotation::new(eid, key.clone()))).await?;
                self.shared.lock().await.my_reactions.insert((channel, message, key), resp.response.event_id.to_string());
                Ok(())
            }
            Command::Unreact { channel, message, key } => {
                let reaction = self.shared.lock().await.my_reactions.remove(&(channel.clone(), message, key));
                match reaction {
                    Some(rid) => {
                        let room = self.room(&channel).await?;
                        room.redact(&OwnedEventId::try_from(rid)?, None, None).await?;
                        Ok(())
                    }
                    None => Err(anyhow!("reaction not found")),
                }
            }
            Command::Typing { channel, typing } => {
                self.room(&channel).await?.typing_notice(typing).await?;
                Ok(())
            }
            Command::MarkRead { channel, message } => {
                if message.starts_with('$') {
                    let room = self.room(&channel).await?;
                    room.send_single_receipt(ReceiptType::Read, ReceiptThread::Unthreaded, OwnedEventId::try_from(message)?)
                        .await?;
                }
                Ok(())
            }
            Command::Pin { channel, message, pinned } => {
                let room = self.room(&channel).await?;
                let eid = OwnedEventId::try_from(message)?;
                if pinned {
                    room.pin_event(&eid).await?;
                } else {
                    room.unpin_event(&eid).await?;
                }
                Ok(())
            }
            Command::LoadMembers { channel } => self.load_members(&channel).await,
            Command::Join { alias_or_id } => {
                let client = self.client().await?;
                let id = OwnedRoomOrAliasId::try_from(alias_or_id.as_str()).context("expected #alias:server or !id:server")?;
                let room = client.join_room_by_id_or_alias(&id, &[]).await?;
                learn_encryption(&room).await;
                self.emit.emit(Event::Notice(format!("Joined {alias_or_id}")));
                self.publish_rooms().await;
                self.emit.emit(Event::Notice(format!("open:{}", room.room_id())));
                Ok(())
            }
            Command::AcceptInvite { channel } => {
                let room = self.room(&channel).await?;
                room.join().await?;
                learn_encryption(&room).await;
                self.publish_rooms().await;
                Ok(())
            }
            Command::Leave { channel } => {
                self.room(&channel).await?.leave().await?;
                self.emit.emit(Event::ChannelRemoved(channel.clone()));
                self.emit.emit(Event::ServerRemoved(channel));
                Ok(())
            }
            Command::CreateServer { name } => self.create_server(name).await,
            Command::CreateChannel { server, name, topic, kind } => {
                self.create_channel(server, name, topic, kind).await
            }
            Command::SetTopic { channel, topic } => {
                self.room(&channel).await?.set_room_topic(&topic).await?;
                Ok(())
            }
            Command::RenameChannel { channel, name } => {
                self.room(&channel).await?.set_name(name).await?;
                Ok(())
            }
            Command::Invite { channel, user } => {
                let uid = OwnedUserId::try_from(user.as_str())?;
                self.room(&channel).await?.invite_user_by_id(&uid).await?;
                self.emit.emit(Event::Notice(format!("Invited {user}")));
                Ok(())
            }
            Command::Kick { channel, user, reason } => {
                let uid = OwnedUserId::try_from(user.as_str())?;
                self.room(&channel).await?.kick_user(&uid, reason.as_deref()).await?;
                Ok(())
            }
            Command::Ban { channel, user, reason } => {
                let uid = OwnedUserId::try_from(user.as_str())?;
                self.room(&channel).await?.ban_user(&uid, reason.as_deref()).await?;
                Ok(())
            }
            Command::OpenDm { user } => {
                let client = self.client().await?;
                let uid = OwnedUserId::try_from(user.as_str())?;
                let room = match client.get_dm_room(&uid) {
                    Some(r) => r,
                    None => retry_rate_limited(|| client.create_dm(&uid)).await?,
                };
                learn_encryption(&room).await;
                self.publish_rooms().await;
                self.emit.emit(Event::Notice(format!("open:{}", room.room_id())));
                Ok(())
            }
            Command::FetchMedia { url } => {
                let data = self.fetch_media(&url).await.map(Arc::new).map_err(|e| format!("{e:#}"));
                self.emit.emit(Event::Media { url, data });
                Ok(())
            }
            Command::InventoryOpen { channel } => self.inventories().await.load(&self.room(&channel).await?).await,
            Command::InventoryCreate { channel } => self.inventories().await.create(&self.room(&channel).await?).await,
            Command::InventoryChange { channel, changes } => {
                self.inventories().await.change(&self.room(&channel).await?, changes).await
            }
            Command::InventoryPhoto { channel, id, path } => {
                self.inventories().await.add_photo(&self.room(&channel).await?, &id, &path).await
            }
            Command::InventoryImport { channel, path } => {
                self.inventories().await.import(&self.room(&channel).await?, &path).await
            }
            Command::SetDisplayName(name) => {
                let client = self.client().await?;
                client.account().set_display_name(Some(&name)).await?;
                self.publish_me(&client).await;
                Ok(())
            }
            Command::SetPresence { presence, status } => {
                let client = self.client().await?;
                let uid = client.user_id().ok_or_else(|| anyhow!("no user"))?.to_owned();
                let state = match presence {
                    Presence::Online | Presence::DoNotDisturb => PresenceState::Online,
                    Presence::Idle => PresenceState::Unavailable,
                    Presence::Offline => PresenceState::Offline,
                };
                let mut req = set_presence::v3::Request::new(uid, state);
                req.status_msg = match (presence, status) {
                    (Presence::DoNotDisturb, s) => Some(s.unwrap_or_else(|| "Do not disturb".into())),
                    (_, s) => s,
                };
                client.send(req).await?;
                let mut me = self.me(&client).await;
                me.presence = presence;
                self.emit.emit(Event::UserUpsert(me));
                Ok(())
            }
            Command::SetPowerLevel { channel, user, level } => {
                let room = self.room(&channel).await?;
                let uid = OwnedUserId::try_from(user.as_str())?;
                let lvl = Int::new(level).ok_or_else(|| anyhow!("power level out of range"))?;
                room.update_power_levels(vec![(&uid, lvl)]).await?;
                self.load_members(&channel).await
            }
            Command::SetMuted { channel, muted } => {
                {
                    let mut sh = self.shared.lock().await;
                    if muted {
                        sh.muted.insert(channel.clone());
                    } else {
                        sh.muted.remove(&channel);
                    }
                }
                let client = self.client().await?;
                let rid = <&RoomId>::try_from(channel.as_str())?;
                let mode = if muted { RoomNotificationMode::Mute } else { RoomNotificationMode::AllMessages };
                // Best-effort: keep the UI in step even if the push-rule write fails.
                if let Err(e) = client.notification_settings().await.set_room_notification_mode(rid, mode).await {
                    tracing::warn!("mute push rule: {e}");
                }
                self.publish_rooms().await;
                Ok(())
            }
            Command::Forward { to, message } => {
                let room = self.room(&to).await?;
                let body = if message.body.is_empty() {
                    message.attachment.as_ref().map(|a| format!("[{}]", a.name())).unwrap_or_default()
                } else {
                    message.body.clone()
                };
                room.send(RoomMessageEventContent::text_markdown(body)).await?;
                Ok(())
            }
            Command::CreatePoll { channel, question, options, thread_root: _ } => {
                // Federated as a readable text message; interactive tallying is
                // a client feature (the demo backend drives it live).
                let room = self.room(&channel).await?;
                let mut body = format!("📊 **{question}**");
                for (i, o) in options.iter().enumerate() {
                    body.push_str(&format!("\n{}. {o}", i + 1));
                }
                room.send(RoomMessageEventContent::text_markdown(body)).await?;
                Ok(())
            }
            Command::VotePoll { .. } | Command::EndPoll { .. } => Ok(()),
            Command::ListDevices => {
                self.emit_devices().await?;
                self.emit_recovery().await
            }
            Command::VerifyDevice { device } => {
                let client = self.client().await?;
                let uid = client.user_id().ok_or_else(|| anyhow!("no user"))?.to_owned();
                let did: &DeviceId = device.as_str().into();
                if let Some(dev) = client.encryption().get_device(&uid, did).await? {
                    dev.verify().await?;
                    self.emit.emit(Event::Notice(format!("Verified {device}")));
                }
                self.emit_devices().await
            }
            Command::SetupRecovery => {
                let client = self.client().await?;
                let key = client.encryption().recovery().enable().await?;
                self.emit.emit(Event::Recovery { enabled: true, verified: true, recovery_key: Some(key) });
                self.emit_devices().await
            }
            Command::RecoverWithKey { key } => {
                let client = self.client().await?;
                client.encryption().recovery().recover(key.trim()).await?;
                self.emit.emit(Event::Notice("This session is now verified.".into()));
                self.emit_recovery().await?;
                self.emit_devices().await
            }
        }
    }

    /// List this account's devices with their verification state.
    async fn emit_devices(&self) -> Result<()> {
        let client = self.client().await?;
        let me = client.user_id().ok_or_else(|| anyhow!("no user"))?.to_owned();
        let current = client.device_id().map(|d| d.to_string());
        let resp = client.devices().await?;
        let mut devices = Vec::new();
        for d in resp.devices {
            let verified = matches!(client.encryption().get_device(&me, &d.device_id).await, Ok(Some(dev)) if dev.is_verified());
            devices.push(DeviceInfo {
                device_id: d.device_id.to_string(),
                display_name: d.display_name,
                verified,
                is_current: Some(d.device_id.to_string()) == current,
                last_seen: d.last_seen_ts.map(|t| u64::from(t.0)),
            });
        }
        self.emit.emit(Event::Devices { devices });
        Ok(())
    }

    async fn emit_recovery(&self) -> Result<()> {
        let client = self.client().await?;
        let state = client.encryption().recovery().state();
        let enabled = matches!(state, RecoveryState::Enabled | RecoveryState::Incomplete);
        let verified = matches!(state, RecoveryState::Enabled);
        self.emit.emit(Event::Recovery { enabled, verified, recovery_key: None });
        Ok(())
    }

    // ---------------------------------------------------------------- auth

    async fn build_client(&self, homeserver: &str, db_path: &Path) -> Result<Client> {
        Client::builder()
            .server_name_or_homeserver_url(homeserver)
            .sqlite_store(db_path, None)
            .handle_refresh_tokens()
            .build()
            .await
            .context("connecting to homeserver")
    }

    /// All saved sessions, sorted by user id.
    async fn saved_sessions(&self) -> Vec<SavedSession> {
        let mut out = Vec::new();
        if let Ok(mut rd) = tokio::fs::read_dir(sessions_dir(&self.data_dir)).await {
            while let Ok(Some(entry)) = rd.next_entry().await {
                if let Ok(text) = tokio::fs::read_to_string(entry.path()).await
                    && let Ok(s) = serde_json::from_str::<SavedSession>(&text) {
                        out.push(s);
                    }
            }
        }
        out.sort_by(|a, b| a.session.meta.user_id.cmp(&b.session.meta.user_id));
        out
    }

    async fn save_session(&self, saved: &SavedSession) -> Result<()> {
        let uid = saved.session.meta.user_id.to_string();
        tokio::fs::create_dir_all(sessions_dir(&self.data_dir)).await?;
        tokio::fs::write(session_file(&self.data_dir, &uid), serde_json::to_vec_pretty(saved)?).await?;
        tokio::fs::write(active_file(&self.data_dir), &uid).await?;
        Ok(())
    }

    async fn emit_accounts(&self, active: Option<String>) {
        let accounts = self
            .saved_sessions()
            .await
            .into_iter()
            .map(|s| AccountInfo {
                user_id: s.session.meta.user_id.to_string(),
                homeserver: s.homeserver,
                display_name: s.display_name,
            })
            .collect();
        self.emit.emit(Event::Accounts { accounts, active });
    }

    /// Stop syncing and drop the active client without logging it out.
    async fn stop_current(&self) {
        if let Some(t) = self.sync_task.lock().await.take() {
            t.abort();
        }
        self.client.lock().await.take();
        *self.shared.lock().await = Shared::default();
        self.close_inventories().await;
    }

    async fn restore(self: &Arc<Self>) -> Result<()> {
        // Migrate the single-account layout.
        let legacy = legacy_session_file(&self.data_dir);
        if let Ok(text) = tokio::fs::read_to_string(&legacy).await {
            if let Ok(saved) = serde_json::from_str::<SavedSession>(&text) {
                self.save_session(&saved).await?;
            }
            let _ = tokio::fs::remove_file(&legacy).await;
        }
        let sessions = self.saved_sessions().await;
        let active = tokio::fs::read_to_string(active_file(&self.data_dir)).await.ok();
        let pick = active
            .as_deref()
            .and_then(|a| sessions.iter().position(|s| s.session.meta.user_id.as_str() == a.trim()));
        match pick {
            Some(i) => {
                let saved = sessions.into_iter().nth(i).unwrap();
                self.restore_saved(saved).await
            }
            None => {
                // Saved accounts but none active (e.g. "add account" was cancelled).
                self.emit.emit(Event::LoggedOut);
                self.emit_accounts(None).await;
                Ok(())
            }
        }
    }

    async fn restore_saved(self: &Arc<Self>, saved: SavedSession) -> Result<()> {
        self.emit.emit(Event::Sync(SyncStatus::Connecting));
        let uid = saved.session.meta.user_id.to_string();
        let client = self.build_client(&saved.homeserver, &saved.db_path).await?;
        if let Err(e) = client.restore_session(saved.session).await {
            self.emit.emit(Event::LoginFailed(format!("Saved session for {uid} is no longer valid: {e}")));
            self.emit_accounts(None).await;
            return Ok(());
        }
        tokio::fs::write(active_file(&self.data_dir), &uid).await?;
        self.start(client).await
    }

    async fn switch(self: &Arc<Self>, user_id: &str) -> Result<()> {
        let target = self.saved_sessions().await.into_iter().find(|s| s.session.meta.user_id.as_str() == user_id);
        let Some(saved) = target else { return Err(anyhow!("no saved session for {user_id}")) };
        self.stop_current().await;
        self.emit.emit(Event::LoggedOut);
        self.restore_saved(saved).await
    }

    async fn login(self: &Arc<Self>, homeserver: &str, username: &str, password: &str, register: bool) -> Result<()> {
        let homeserver = homeserver.trim();
        let homeserver = if homeserver.is_empty() { "matrix.org" } else { homeserver };
        // Allow full ids like @alice:example.org as the username.
        let (username, homeserver) = match username.strip_prefix('@').and_then(|u| u.split_once(':')) {
            Some((local, server)) if homeserver == "matrix.org" => (local.to_owned(), server.to_owned()),
            _ => (username.to_owned(), homeserver.to_owned()),
        };
        self.emit.emit(Event::Sync(SyncStatus::Connecting));
        let db_path = self.data_dir.join("accounts").join(sanitize(&format!("{username}@{homeserver}")));
        tokio::fs::create_dir_all(&db_path).await?;
        let client = self.build_client(&homeserver, &db_path).await?;
        let auth = client.matrix_auth();
        if register {
            let mut req = matrix_sdk::ruma::api::client::account::register::v3::Request::new();
            req.username = Some(username.clone());
            req.password = Some(password.to_owned());
            req.initial_device_display_name = Some("ChatCraft".into());
            if let Err(e) = auth.register(req.clone()).await {
                // Servers usually ask for a dummy UIAA stage first.
                let Some(info) = e.as_uiaa_response() else { return Err(e.into()) };
                let mut dummy = uiaa::Dummy::new();
                dummy.session = info.session.clone();
                req.auth = Some(uiaa::AuthData::Dummy(dummy));
                auth.register(req).await.context("registration needs a step this client can't do (e.g. captcha or email); register in a browser and log in here")?;
            }
        } else {
            auth.login_username(&username, password).initial_device_display_name("ChatCraft").await?;
        }
        if let Some(session) = auth.session() {
            let saved = SavedSession { homeserver: client.homeserver().to_string(), db_path, session, display_name: None };
            self.save_session(&saved).await?;
        }
        self.start(client).await
    }

    async fn logout(self: &Arc<Self>) -> Result<()> {
        if let Some(t) = self.sync_task.lock().await.take() {
            t.abort();
        }
        if let Some(client) = self.client.lock().await.take() {
            if let Some(uid) = client.user_id() {
                let _ = tokio::fs::remove_file(session_file(&self.data_dir, uid.as_str())).await;
            }
            let _ = client.matrix_auth().logout().await;
        }
        let _ = tokio::fs::remove_file(active_file(&self.data_dir)).await;
        *self.shared.lock().await = Shared::default();
        self.close_inventories().await;
        self.emit.emit(Event::LoggedOut);
        // Fall back to another signed-in account, if any.
        match self.saved_sessions().await.into_iter().next() {
            Some(next) => self.restore_saved(next).await,
            None => {
                self.emit_accounts(None).await;
                Ok(())
            }
        }
    }

    async fn me(&self, client: &Client) -> User {
        let uid = client.user_id().map(|u| u.to_string()).unwrap_or_default();
        let name = client.account().get_display_name().await.ok().flatten().unwrap_or_default();
        let mut me = User::new(uid, name);
        me.presence = Presence::Online;
        me.avatar_url = client.account().get_avatar_url().await.ok().flatten().map(|u| u.to_string());
        me
    }

    async fn publish_me(&self, client: &Client) {
        let me = self.me(client).await;
        self.emit.emit(Event::UserUpsert(me));
    }

    // ---------------------------------------------------------------- sync

    async fn start(self: &Arc<Self>, client: Client) -> Result<()> {
        let me = self.me(&client).await;
        if let Some(uid) = client.user_id().map(|u| u.to_string()) {
            let path = session_file(&self.data_dir, &uid);
            if let Ok(text) = tokio::fs::read_to_string(&path).await
                && let Ok(mut saved) = serde_json::from_str::<SavedSession>(&text)
                    && !me.display_name.is_empty() && saved.display_name.as_deref() != Some(&me.display_name) {
                        saved.display_name = Some(me.display_name.clone());
                        let _ = tokio::fs::write(&path, serde_json::to_vec_pretty(&saved).unwrap_or_default()).await;
                    }
            self.emit_accounts(Some(uid)).await;
        }
        self.emit.emit(Event::LoggedIn {
            me,
            device_id: client.device_id().map(|d| d.to_string()).unwrap_or_default(),
            homeserver: client.homeserver().to_string(),
        });
        *self.client.lock().await = Some(client.clone());
        self.shared.lock().await.my_user_id = client.user_id().map(|u| u.to_string()).unwrap_or_default();
        self.install_handlers(&client);

        // Show cached rooms immediately, then sync.
        self.publish_rooms().await;
        self.emit.emit(Event::Sync(SyncStatus::Syncing));

        let me = self.clone();
        let task = tokio::spawn(async move {
            let settings = SyncSettings::default().timeout(Duration::from_secs(30));
            let first = std::sync::atomic::AtomicBool::new(true);
            let was_offline = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let res = client
                .sync_with_result_callback(settings, |res| {
                    let me = me.clone();
                    let first = first.swap(false, std::sync::atomic::Ordering::Relaxed);
                    let was_offline = was_offline.clone();
                    async move {
                        match res {
                            Ok(resp) => {
                                let changed = first
                                    || !resp.rooms.joined.is_empty()
                                    || !resp.rooms.invited.is_empty()
                                    || !resp.rooms.left.is_empty();
                                if changed {
                                    me.publish_rooms().await;
                                }
                                let back = was_offline.swap(false, std::sync::atomic::Ordering::Relaxed);
                                me.resume_inventories(&resp, back).await;
                                me.emit.emit(Event::Sync(SyncStatus::Live));
                                Ok(matrix_sdk::LoopCtrl::Continue)
                            }
                            Err(e) => {
                                was_offline.store(true, std::sync::atomic::Ordering::Relaxed);
                                me.emit.emit(Event::Sync(SyncStatus::Offline(e.to_string())));
                                tokio::time::sleep(Duration::from_secs(5)).await;
                                Ok(matrix_sdk::LoopCtrl::Continue)
                            }
                        }
                    }
                })
                .await;
            if let Err(e) = res {
                me.emit.emit(Event::Sync(SyncStatus::Offline(e.to_string())));
            }
        });
        *self.sync_task.lock().await = Some(task);
        Ok(())
    }

    /// Catch up on rooms whose sync skipped events, or on all after a break.
    async fn resume_inventories(&self, resp: &matrix_sdk::sync::SyncResponse, all: bool) {
        let Ok(client) = self.client().await else { return };
        let inventories = self.inventories().await;
        for room in client.joined_rooms() {
            if all || resp.rooms.joined.get(room.room_id()).is_some_and(|r| r.timeline.limited) {
                inventories.resume(&room).await;
            }
        }
    }

    fn install_handlers(self: &Arc<Self>, client: &Client) {
        let me = self.clone();
        client.add_event_handler(move |ev: Raw<AnySyncTimelineEvent>, room: Room, encryption: Option<EncryptionInfo>| {
            let me = me.clone();
            async move {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(ev.json().get()) {
                    me.inventories().await.receive(&room, &v, encryption.is_some()).await;
                    me.ingest(room.room_id().as_str(), &v).await;
                }
            }
        });
        let me = self.clone();
        client.add_event_handler(move |ev: Raw<AnySyncEphemeralRoomEvent>, room: Room| {
            let me = me.clone();
            async move {
                let Ok(v) = serde_json::from_str::<serde_json::Value>(ev.json().get()) else { return };
                if v.get("type").and_then(|t| t.as_str()) == Some("m.typing") {
                    let users = v
                        .pointer("/content/user_ids")
                        .and_then(|u| u.as_array())
                        .map(|a| a.iter().filter_map(|u| u.as_str().map(str::to_owned)).collect())
                        .unwrap_or_default();
                    me.emit.emit(Event::Typing { channel: room.room_id().to_string(), users });
                }
            }
        });
    }

    /// Apply one live timeline event.
    async fn ingest(&self, room: &str, v: &serde_json::Value) {
        let ev = match convert::convert(room, v) {
            Converted::Events(evs) => {
                for e in evs {
                    self.emit.emit(e);
                }
                return;
            }
            Converted::Reaction { reaction_id, target, key, sender } => {
                self.remember_reaction(room, reaction_id, target, key, sender).await
            }
            Converted::Redaction { redacts } => self.resolve_redaction(room, redacts).await,
            Converted::Ignored => return,
        };
        self.emit.emit(ev);
    }

    async fn paginate(&self, channel: &str) -> Result<()> {
        let room = self.room(channel).await?;
        let token = self.shared.lock().await.back_tokens.get(channel).cloned();
        let token = match token {
            Some(None) => {
                // Already at the start.
                self.emit.emit(Event::History { channel: channel.into(), messages: vec![], older: true, at_start: true });
                return Ok(());
            }
            Some(Some(t)) => Some(t),
            None => None,
        };
        let mut opts = MessagesOptions::backward();
        opts.from = token;
        opts.limit = UInt::from(50u32);
        let resp = room.messages(opts).await?;
        self.shared.lock().await.back_tokens.insert(channel.into(), resp.end.clone());

        // Chunk is newest-first. Messages go out as one page; relations
        // (edits, reactions, redactions) follow once their targets exist.
        let mut messages = Vec::new();
        let mut deferred = Vec::new();
        for ev in resp.chunk.iter().rev() {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(ev.raw().json().get()) else { continue };
            match convert::convert(channel, &v) {
                Converted::Events(evs) => {
                    for e in evs {
                        match e {
                            Event::MessageUpsert(m) => messages.push(m),
                            other => deferred.push(other),
                        }
                    }
                }
                Converted::Reaction { reaction_id, target, key, sender } => {
                    deferred.push(self.remember_reaction(channel, reaction_id, target, key, sender).await)
                }
                Converted::Redaction { redacts } => deferred.push(self.resolve_redaction(channel, redacts).await),
                Converted::Ignored => {}
            }
        }
        self.emit.emit(Event::History {
            channel: channel.into(),
            messages,
            older: true,
            at_start: resp.end.is_none(),
        });
        for e in deferred {
            self.emit.emit(e);
        }
        Ok(())
    }

    async fn remember_reaction(&self, room: &str, reaction_id: String, target: String, key: String, sender: String) -> Event {
        let mut sh = self.shared.lock().await;
        if sh.my_user_id == sender {
            sh.my_reactions.insert((room.to_owned(), target.clone(), key.clone()), reaction_id.clone());
        }
        sh.reactions.insert(
            reaction_id,
            ReactionRef { room: room.into(), target: target.clone(), key: key.clone(), sender: sender.clone() },
        );
        Event::ReactionAdded { channel: room.into(), message: target, key, sender }
    }

    async fn resolve_redaction(&self, room: &str, redacts: String) -> Event {
        let mut sh = self.shared.lock().await;
        match sh.reactions.remove(&redacts) {
            Some(r) => {
                sh.my_reactions.retain(|_, v| v != &redacts);
                Event::ReactionRemoved { channel: r.room, message: r.target, key: r.key, sender: r.sender }
            }
            None => Event::MessageRemoved { channel: room.into(), message: redacts },
        }
    }

    async fn send(&self, out: Outgoing) -> Result<String> {
        let room = self.room(&out.channel).await?;
        let mut content = match out.kind {
            MessageKind::Emote => RoomMessageEventContent::emote_markdown(out.body.clone()),
            MessageKind::Notice => RoomMessageEventContent::notice_plain(out.body.clone()),
            _ => RoomMessageEventContent::text_markdown(out.body.clone()),
        };
        let reply = out.reply_to.as_deref().map(OwnedEventId::try_from).transpose()?;
        content.relates_to = match (out.thread_root.as_deref(), reply) {
            (Some(root), Some(reply)) => {
                let root = OwnedEventId::try_from(root)?;
                Some(Relation::Thread(Thread::reply(root, reply)))
            }
            (Some(root), None) => {
                let root = OwnedEventId::try_from(root)?;
                // Fall back to replying to the root for clients without threads.
                Some(Relation::Thread(Thread::plain(root.clone(), root)))
            }
            (None, Some(reply)) => Some(Relation::Reply(matrix_sdk::ruma::events::relation::Reply::new(InReplyTo::new(reply)))),
            (None, None) => None,
        };
        let resp = room.send(content).with_transaction_id(OwnedTransactionId::from(out.txn_id)).await?;
        Ok(resp.response.event_id.to_string())
    }

    async fn load_members(&self, channel: &str) -> Result<()> {
        let room = self.room(channel).await?;
        let members = room.members(matrix_sdk::RoomMemberships::JOIN).await?;
        let mut out = Vec::with_capacity(members.len());
        for m in members {
            let pl = match m.power_level() {
                matrix_sdk::ruma::events::room::power_levels::UserPowerLevel::Infinite => 100,
                matrix_sdk::ruma::events::room::power_levels::UserPowerLevel::Int(i) => i64::from(i),
                _ => 0,
            };
            let mut u = User::new(m.user_id().to_string(), m.display_name().unwrap_or_default());
            u.avatar_url = m.avatar_url().map(|a| a.to_string());
            u.presence = Presence::Offline;
            self.emit.emit(Event::UserUpsert(u));
            out.push(Member { user_id: m.user_id().to_string(), role: Role::from_power_level(pl) });
        }
        self.emit.emit(Event::Members { channel: channel.into(), members: out });
        Ok(())
    }

    async fn fetch_media(&self, url: &str) -> Result<Vec<u8>> {
        let client = self.client().await?;
        let source = match url.strip_prefix(ENCRYPTED_MEDIA_PREFIX) {
            Some(json) => MediaSource::Encrypted(Box::new(serde_json::from_str(json)?)),
            None => MediaSource::Plain(url.into()),
        };
        let req = MediaRequestParameters { source, format: MediaFormat::File };
        Ok(client.media().get_media_content(&req, true).await?)
    }

    async fn create_server(&self, name: String) -> Result<()> {
        let client = self.client().await?;
        let mut req = CreateRoomRequest::new();
        req.name = Some(name.clone());
        req.creation_content = Some(Raw::from_json_string(r#"{"type":"m.space"}"#.into())?);
        req.visibility = Visibility::Private;
        let space = retry_rate_limited(|| client.create_room(req.clone())).await?;
        // Every server starts with a #general channel.
        self.create_channel(Some(space.room_id().to_string()), "general".into(), None, ChannelKind::Text).await?;
        self.emit.emit(Event::Notice(format!("Created server {name}")));
        Ok(())
    }

    async fn create_channel(
        &self,
        server: Option<String>,
        name: String,
        topic: Option<String>,
        kind: ChannelKind,
    ) -> Result<()> {
        let client = self.client().await?;
        let mut req = CreateRoomRequest::new();
        req.name = Some(name);
        req.topic = topic;
        if kind == ChannelKind::Voice {
            req.creation_content = Some(Raw::from_json_string(r#"{"type":"org.matrix.msc3417.call"}"#.into())?);
        }
        let room = retry_rate_limited(|| client.create_room(req.clone())).await?;
        if let Some(space_id) = server.filter(|s| s != chatcraft_core::HOME) {
            let space = self.room(&space_id).await?;
            let via = client.user_id().map(|u| u.server_name().to_string()).unwrap_or_default();
            let child = serde_json::json!({ "via": [via] });
            space.send_state_event_raw("m.space.child", room.room_id().as_str(), child.clone()).await?;
            let parent = serde_json::json!({ "via": [via], "canonical": true });
            room.send_state_event_raw("m.space.parent", space.room_id().as_str(), parent).await?;
        }
        self.publish_rooms().await;
        Ok(())
    }

    /// Emit servers and channels for every known room.
    async fn publish_rooms(&self) {
        let Ok(client) = self.client().await else { return };
        let snapshot = rooms::snapshot(&client).await;
        let muted = self.shared.lock().await.muted.clone();
        for s in snapshot.servers {
            self.emit.emit(Event::ServerUpsert(s));
        }
        for mut c in snapshot.channels {
            c.muted = muted.contains(&c.id);
            self.emit.emit(Event::ChannelUpsert(c));
        }
    }
}

/// A freshly joined or created room has no synced state yet, so its encryption
/// state is "unknown" and the channel list would show it as unencrypted. Ask the
/// server once. Must not run inside the sync callback (it takes the store lock).
async fn learn_encryption(room: &Room) {
    if let Err(e) = room.request_encryption_state().await {
        tracing::warn!(room = %room.room_id(), "couldn't fetch encryption state: {e}");
    }
}

/// matrix-sdk never retries room creation (a lost response could create a
/// duplicate room), but a 429 means the server refused the request, so trying
/// again after the delay it asks for is safe. Busy servers such as ESS hit this
/// when a server, its channels and a DM are created in quick succession.
async fn retry_rate_limited<T, Fut>(mut attempt: impl FnMut() -> Fut) -> matrix_sdk::Result<T>
where
    Fut: std::future::Future<Output = matrix_sdk::Result<T>>,
{
    let mut tries = 0;
    loop {
        match attempt().await {
            Err(e) if tries < 5 => match rate_limit_delay(&e) {
                Some(wait) => {
                    tries += 1;
                    tracing::info!(?wait, "rate limited, retrying");
                    tokio::time::sleep(wait).await;
                }
                None => return Err(e),
            },
            result => return result,
        }
    }
}

/// How long the server asked us to wait, if `e` is a 429 (`M_LIMIT_EXCEEDED`).
fn rate_limit_delay(e: &matrix_sdk::Error) -> Option<Duration> {
    let ErrorKind::LimitExceeded(data) = e.client_api_error_kind()? else { return None };
    let wait = match &data.retry_after {
        Some(RetryAfter::Delay(d)) => *d,
        Some(RetryAfter::DateTime(t)) => t.duration_since(std::time::SystemTime::now()).unwrap_or_default(),
        None => Duration::from_secs(2),
    };
    Some(wait.clamp(Duration::from_millis(200), Duration::from_secs(60)))
}

fn guess_mime(name: &str) -> mime::Mime {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" => mime::IMAGE_PNG,
        "jpg" | "jpeg" => mime::IMAGE_JPEG,
        "gif" => mime::IMAGE_GIF,
        "webp" => "image/webp".parse().unwrap(),
        "svg" => mime::IMAGE_SVG,
        "mp4" => "video/mp4".parse().unwrap(),
        "webm" => "video/webm".parse().unwrap(),
        "mp3" => "audio/mpeg".parse().unwrap(),
        "ogg" => "audio/ogg".parse().unwrap(),
        "pdf" => mime::APPLICATION_PDF,
        "txt" | "md" | "rs" | "toml" | "log" => mime::TEXT_PLAIN_UTF_8,
        "json" => mime::APPLICATION_JSON,
        _ => mime::APPLICATION_OCTET_STREAM,
    }
}
