//! The message protocol between the UI and a backend.
//!
//! The UI never talks to Matrix directly. It sends [`Command`]s and applies
//! the [`Event`]s that come back to its [`crate::store::Store`]. This keeps the
//! UI single-threaded and identical across the native Matrix backend, the
//! in-memory demo backend, and the WebAssembly build.

use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::inventory::{Change, InventoryState};
use crate::model::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginRequest {
    pub homeserver: String,
    pub username: String,
    pub password: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub homeserver: String,
    pub username: String,
    pub password: String,
}

/// A signed-in account the client can switch to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountInfo {
    pub user_id: UserId,
    pub homeserver: String,
    pub display_name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outgoing {
    pub channel: ChannelId,
    pub body: String,
    pub kind: MessageKind,
    pub reply_to: Option<MessageId>,
    pub thread_root: Option<MessageId>,
    /// Client-generated id used to reconcile the local echo.
    pub txn_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    /// Restore a saved session if one exists, otherwise emit `LoggedOut`.
    Restore,
    Login(LoginRequest),
    Register(RegisterRequest),
    /// Log out the active account (other saved accounts stay signed in).
    Logout,
    /// Make another saved account active without logging anything out.
    SwitchAccount { user_id: UserId },
    /// Park the active account and show the login screen to add another.
    AddAccount,

    /// Load older history for a channel.
    Paginate { channel: ChannelId },
    Send(Outgoing),
    /// Upload a file from local disk (native only) and post it.
    Upload { channel: ChannelId, path: String },
    Edit { channel: ChannelId, message: MessageId, body: String },
    Redact { channel: ChannelId, message: MessageId, reason: Option<String> },
    React { channel: ChannelId, message: MessageId, key: String },
    Unreact { channel: ChannelId, message: MessageId, key: String },
    Typing { channel: ChannelId, typing: bool },
    MarkRead { channel: ChannelId, message: MessageId },
    Pin { channel: ChannelId, message: MessageId, pinned: bool },

    LoadMembers { channel: ChannelId },
    Join { alias_or_id: String },
    AcceptInvite { channel: ChannelId },
    Leave { channel: ChannelId },
    CreateServer { name: String },
    CreateChannel { server: Option<ServerId>, name: String, topic: Option<String>, kind: ChannelKind },
    SetTopic { channel: ChannelId, topic: String },
    RenameChannel { channel: ChannelId, name: String },
    Invite { channel: ChannelId, user: UserId },
    Kick { channel: ChannelId, user: UserId, reason: Option<String> },
    Ban { channel: ChannelId, user: UserId, reason: Option<String> },
    /// Set a member's power level (0 member, 50 moderator, 100 admin).
    SetPowerLevel { channel: ChannelId, user: UserId, level: i64 },
    OpenDm { user: UserId },

    /// Silence a channel's notifications (keeps the unread count).
    SetMuted { channel: ChannelId, muted: bool },
    /// Re-post an existing message into another channel.
    Forward { to: ChannelId, message: Box<Message> },
    CreatePoll { channel: ChannelId, question: String, options: Vec<String>, thread_root: Option<MessageId> },
    VotePoll { channel: ChannelId, message: MessageId, option: usize },
    EndPoll { channel: ChannelId, message: MessageId },

    /// Enumerate this account's devices/sessions.
    ListDevices,
    /// Mark another of my devices as verified (demo/best-effort).
    VerifyDevice { device: String },
    /// Set up secure key backup, returning a recovery key once.
    SetupRecovery,
    /// Restore key backup / verify this session with a recovery key.
    RecoverWithKey { key: String },

    /// Download media (`mxc://` or backend-specific URL) for display.
    FetchMedia { url: String },

    /// Load a channel's inventory; answered by [`Event::Inventory`].
    InventoryOpen { channel: ChannelId },
    /// Start an empty inventory. Turns on encryption if it is off.
    InventoryCreate {
        channel: ChannelId,
    },
    InventoryChange {
        channel: ChannelId,
        changes: Vec<Change>,
    },
    /// Add a picture to a crate. `id` is the crate, or already the full id of
    /// the new photo record.
    InventoryPhoto {
        channel: ChannelId,
        id: String,
        picture: Picture,
    },
    /// Add all crates of a JSON file on local disk (native only).
    InventoryImport { channel: ChannelId, path: String },

    SetDisplayName(String),
    SetPresence { presence: Presence, status: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Picture {
    /// A file on local disk (native only).
    Path(String),
    Bytes(Arc<Vec<u8>>),
}

/// Connection / sync state shown in the UI.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncStatus {
    Connecting,
    Syncing,
    Live,
    Offline(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    LoggedIn { me: User, device_id: String, homeserver: String },
    LoggedOut,
    LoginFailed(String),
    /// Saved accounts and which one is active.
    Accounts { accounts: Vec<AccountInfo>, active: Option<UserId> },
    Sync(SyncStatus),

    ServerUpsert(Server),
    ServerRemoved(ServerId),
    ChannelUpsert(Channel),
    ChannelRemoved(ChannelId),
    UserUpsert(User),

    /// A page of history. `older` pages are prepended; `at_start` means
    /// the beginning of the channel was reached.
    History { channel: ChannelId, messages: Vec<Message>, older: bool, at_start: bool },
    MessageUpsert(Message),
    MessageRemoved { channel: ChannelId, message: MessageId },
    /// Local echo was confirmed or failed.
    SendResult { channel: ChannelId, txn_id: String, result: Result<MessageId, String> },
    ReactionAdded { channel: ChannelId, message: MessageId, key: String, sender: UserId },
    ReactionRemoved { channel: ChannelId, message: MessageId, key: String, sender: UserId },
    Edited { channel: ChannelId, message: MessageId, body: String },
    Typing { channel: ChannelId, users: Vec<UserId> },
    Members { channel: ChannelId, members: Vec<Member> },
    ReadUpTo { channel: ChannelId, message: MessageId },

    Media { url: String, data: Result<std::sync::Arc<Vec<u8>>, String> },

    Inventory { channel: ChannelId, state: InventoryState },
    /// Progress of a long inventory task; `None` when it ended.
    InventoryBusy { channel: ChannelId, what: Option<String> },

    /// This account's devices/sessions.
    Devices { devices: Vec<DeviceInfo> },
    /// Secure-storage / key-backup state, plus a freshly minted recovery key.
    Recovery { enabled: bool, verified: bool, recovery_key: Option<String> },

    /// Transient feedback to show as a toast.
    Notice(String),
    Error(String),
}

/// One of the account's login sessions, as shown in the security settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub device_id: String,
    pub display_name: Option<String>,
    pub verified: bool,
    pub is_current: bool,
    /// Last-seen timestamp in ms, if the server reports one.
    pub last_seen: Option<Timestamp>,
}

/// Function the backend calls after queueing events, so the UI can repaint.
pub type Waker = Arc<dyn Fn() + Send + Sync>;

/// UI side of a backend connection.
pub struct BackendHandle {
    commands: Sender<Command>,
    events: Receiver<Event>,
    pub name: &'static str,
    /// For backends that run on the UI thread (demo, wasm): called on poll.
    /// Returns how many ms until it next has work, if it has any scheduled.
    pump: Option<Box<dyn FnMut() -> Option<u64>>>,
    /// Set by [`Self::poll`]: when a same-thread backend wants to run again.
    pub next_wake_ms: Option<u64>,
}

impl BackendHandle {
    pub fn send(&self, cmd: Command) {
        // A dead backend surfaces as an error event the next time it is polled.
        let _ = self.commands.send(cmd);
    }

    /// Attach a function that advances a same-thread backend.
    pub fn with_pump(mut self, pump: impl FnMut() -> Option<u64> + 'static) -> Self {
        self.pump = Some(Box::new(pump));
        self
    }

    /// Drain all pending events without blocking.
    pub fn poll(&mut self) -> Vec<Event> {
        self.next_wake_ms = self.pump.as_mut().and_then(|p| p());
        let mut out = Vec::new();
        loop {
            match self.events.try_recv() {
                Ok(ev) => out.push(ev),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    out.push(Event::Sync(SyncStatus::Offline("backend stopped".into())));
                    break;
                }
            }
        }
        out
    }
}

/// Backend side of a connection.
pub struct BackendPort {
    pub commands: Receiver<Command>,
    events: Sender<Event>,
    waker: Waker,
}

impl BackendPort {
    pub fn emit(&self, ev: Event) {
        let _ = self.events.send(ev);
        (self.waker)();
    }

    pub fn emitter(&self) -> Emitter {
        Emitter { events: self.events.clone(), waker: self.waker.clone() }
    }
}

/// Cloneable, thread-safe event sender for backend tasks.
#[derive(Clone)]
pub struct Emitter {
    events: Sender<Event>,
    waker: Waker,
}

impl Emitter {
    pub fn emit(&self, ev: Event) {
        let _ = self.events.send(ev);
        (self.waker)();
    }
}

/// Create a connected handle/port pair.
pub fn channel(name: &'static str, waker: Waker) -> (BackendHandle, BackendPort) {
    let (ctx, crx) = mpsc::channel();
    let (etx, erx) = mpsc::channel();
    (BackendHandle { commands: ctx, events: erx, name, pump: None, next_wake_ms: None }, BackendPort { commands: crx, events: etx, waker })
}
