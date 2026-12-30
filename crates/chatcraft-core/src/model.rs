//! Backend-agnostic chat domain model.
//!
//! The vocabulary is "community chat": a *server* groups *channels*, which
//! may be organised into *categories*. The Matrix backend maps these onto
//! spaces, rooms and sub-spaces respectively; direct messages are rooms
//! flagged as DMs and live under the virtual "Home" server.

use serde::{Deserialize, Serialize};

pub type UserId = String;
pub type ServerId = String;
pub type ChannelId = String;
pub type MessageId = String;

/// Milliseconds since the Unix epoch.
pub type Timestamp = u64;

/// Text shown in place of a message that this device has no key for.
pub const UNDECRYPTABLE: &str = "🔒 Unable to decrypt this message yet. Verify this device to read history.";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub id: UserId,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub presence: Presence,
    pub status_msg: Option<String>,
}

impl User {
    pub fn new(id: impl Into<UserId>, display_name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            display_name: display_name.into(),
            avatar_url: None,
            presence: Presence::Offline,
            status_msg: None,
        }
    }

    /// Name to show, falling back to the localpart of the id.
    pub fn name(&self) -> &str {
        if self.display_name.is_empty() {
            localpart(&self.id)
        } else {
            &self.display_name
        }
    }
}

/// `@alice:example.org` -> `alice`.
pub fn localpart(user_id: &str) -> &str {
    let s = user_id.strip_prefix('@').unwrap_or(user_id);
    s.split(':').next().unwrap_or(s)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Presence {
    Online,
    Idle,
    DoNotDisturb,
    #[default]
    Offline,
}

impl Presence {
    pub fn label(self) -> &'static str {
        match self {
            Presence::Online => "Online",
            Presence::Idle => "Idle",
            Presence::DoNotDisturb => "Do not disturb",
            Presence::Offline => "Offline",
        }
    }
}

/// Role derived from a member's power level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Role {
    Admin,
    Moderator,
    #[default]
    Member,
}

impl Role {
    pub fn from_power_level(pl: i64) -> Self {
        if pl >= 100 {
            Role::Admin
        } else if pl >= 50 {
            Role::Moderator
        } else {
            Role::Member
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Role::Admin => "Admins",
            Role::Moderator => "Moderators",
            Role::Member => "Members",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub user_id: UserId,
    pub role: Role,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Server {
    pub id: ServerId,
    pub name: String,
    pub avatar_url: Option<String>,
    pub topic: Option<String>,
    /// Categories in display order (sub-spaces in Matrix).
    pub categories: Vec<Category>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChannelKind {
    #[default]
    Text,
    Announcement,
    Voice,
    /// A one-to-one or small group conversation.
    Direct,
}

impl ChannelKind {
    pub fn glyph(self) -> &'static str {
        match self {
            ChannelKind::Text => "#",
            ChannelKind::Announcement => "📢",
            ChannelKind::Voice => "🔊",
            ChannelKind::Direct => "@",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Channel {
    pub id: ChannelId,
    /// `None` for channels that belong to no server (DMs and loose rooms).
    pub server: Option<ServerId>,
    pub category: Option<String>,
    pub name: String,
    pub topic: Option<String>,
    pub kind: ChannelKind,
    pub encrypted: bool,
    /// Server-reported unread count, used until messages are loaded.
    pub unread: u32,
    pub mentions: u32,
    /// Invite that has not been accepted yet.
    pub invited: bool,
    /// Display order hint inside its server/category.
    pub order: String,
    pub pinned: Vec<MessageId>,
    /// For DMs: the other party.
    pub dm_user: Option<UserId>,
    pub last_activity: Timestamp,
    /// Muted channels still count unread but never raise a notification badge.
    pub muted: bool,
}

impl Channel {
    pub fn new(id: impl Into<ChannelId>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            server: None,
            category: None,
            name: name.into(),
            topic: None,
            kind: ChannelKind::Text,
            encrypted: false,
            unread: 0,
            mentions: 0,
            invited: false,
            order: String::new(),
            pinned: Vec::new(),
            dm_user: None,
            last_activity: 0,
            muted: false,
        }
    }

    pub fn is_dm(&self) -> bool {
        self.kind == ChannelKind::Direct
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reaction {
    pub key: String,
    pub senders: Vec<UserId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Attachment {
    Image { name: String, url: String, width: Option<u32>, height: Option<u32> },
    File { name: String, url: String, size: Option<u64> },
    Video { name: String, url: String },
    Audio { name: String, url: String },
}

impl Attachment {
    pub fn name(&self) -> &str {
        match self {
            Attachment::Image { name, .. }
            | Attachment::File { name, .. }
            | Attachment::Video { name, .. }
            | Attachment::Audio { name, .. } => name,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageKind {
    #[default]
    Text,
    /// `/me` style emote.
    Emote,
    Notice,
    /// Membership changes, topic changes etc.
    System,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SendState {
    #[default]
    Sent,
    Sending,
    Failed,
}

/// A simple single- or multi-choice poll carried inside a message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Poll {
    pub question: String,
    pub options: Vec<String>,
    /// Voters per option, index-aligned with `options`.
    pub votes: Vec<Vec<UserId>>,
    pub closed: bool,
}

impl Poll {
    pub fn new(question: impl Into<String>, options: Vec<String>) -> Self {
        let n = options.len();
        Self { question: question.into(), options, votes: vec![Vec::new(); n], closed: false }
    }

    /// Record `voter` for `option`, removing them from any other option
    /// (single choice). Returns false if the index is out of range.
    pub fn vote(&mut self, option: usize, voter: &str) -> bool {
        if option >= self.options.len() || self.closed {
            return false;
        }
        let already = self.votes[option].iter().any(|v| v == voter);
        for slot in &mut self.votes {
            slot.retain(|v| v != voter);
        }
        if !already {
            self.votes[option].push(voter.to_owned());
        }
        true
    }

    pub fn total(&self) -> usize {
        self.votes.iter().map(|v| v.len()).sum()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub id: MessageId,
    pub channel: ChannelId,
    pub sender: UserId,
    pub timestamp: Timestamp,
    pub kind: MessageKind,
    /// Markdown-ish plain body.
    pub body: String,
    pub attachment: Option<Attachment>,
    /// Present when this message is a poll.
    pub poll: Option<Poll>,
    pub reply_to: Option<MessageId>,
    /// Root event if this message lives in a thread.
    pub thread_root: Option<MessageId>,
    pub edited: bool,
    pub redacted: bool,
    pub reactions: Vec<Reaction>,
    pub send_state: SendState,
    /// Transaction id used to reconcile a local echo with the remote event.
    pub txn_id: Option<String>,
}

impl Message {
    pub fn text(
        id: impl Into<MessageId>,
        channel: impl Into<ChannelId>,
        sender: impl Into<UserId>,
        timestamp: Timestamp,
        body: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            channel: channel.into(),
            sender: sender.into(),
            timestamp,
            kind: MessageKind::Text,
            body: body.into(),
            attachment: None,
            poll: None,
            reply_to: None,
            thread_root: None,
            edited: false,
            redacted: false,
            reactions: Vec::new(),
            send_state: SendState::Sent,
            txn_id: None,
        }
    }

    pub fn add_reaction(&mut self, key: &str, sender: &str) {
        match self.reactions.iter_mut().find(|r| r.key == key) {
            Some(r) => {
                if !r.senders.iter().any(|s| s == sender) {
                    r.senders.push(sender.to_owned());
                }
            }
            None => self.reactions.push(Reaction { key: key.to_owned(), senders: vec![sender.to_owned()] }),
        }
    }

    pub fn remove_reaction(&mut self, key: &str, sender: &str) {
        if let Some(r) = self.reactions.iter_mut().find(|r| r.key == key) {
            r.senders.retain(|s| s != sender);
        }
        self.reactions.retain(|r| !r.senders.is_empty());
    }

    /// Whether `user` is mentioned by id or display name.
    pub fn mentions(&self, user: &User) -> bool {
        let body = self.body.to_lowercase();
        body.contains(&user.id.to_lowercase())
            || (!user.display_name.is_empty() && body.contains(&format!("@{}", user.display_name.to_lowercase())))
            || body.contains("@room")
            || body.contains("@everyone")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reactions_aggregate_and_remove() {
        let mut m = Message::text("$1", "!c", "@a:x", 0, "hi");
        m.add_reaction("👍", "@a:x");
        m.add_reaction("👍", "@b:x");
        m.add_reaction("👍", "@b:x");
        m.add_reaction("🎉", "@a:x");
        assert_eq!(m.reactions.len(), 2);
        assert_eq!(m.reactions[0].senders.len(), 2);
        m.remove_reaction("🎉", "@a:x");
        assert_eq!(m.reactions.len(), 1);
    }

    #[test]
    fn localpart_and_roles() {
        assert_eq!(localpart("@alice:example.org"), "alice");
        assert_eq!(Role::from_power_level(100), Role::Admin);
        assert_eq!(Role::from_power_level(50), Role::Moderator);
        assert_eq!(Role::from_power_level(0), Role::Member);
    }

    #[test]
    fn mention_detection() {
        let me = User::new("@bob:x", "Bob");
        assert!(Message::text("1", "c", "a", 0, "hey @bob how are you").mentions(&me));
        assert!(Message::text("1", "c", "a", 0, "ping @bob:x").mentions(&me));
        assert!(!Message::text("1", "c", "a", 0, "hello world").mentions(&me));
    }
}
