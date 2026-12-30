//! UI-side state: everything the client knows, updated only by [`Event`]s.

use std::collections::{BTreeMap, HashMap};

use crate::model::*;
use crate::protocol::{Event, SyncStatus};

/// The virtual server holding DMs and rooms outside any space.
pub const HOME: &str = "@home";

#[derive(Default, Debug)]
pub struct Timeline {
    pub messages: Vec<Message>,
    pub at_start: bool,
    pub loading: bool,
    /// Last message the local user has read.
    pub read_marker: Option<MessageId>,
}

impl Timeline {
    pub fn find(&self, id: &str) -> Option<&Message> {
        self.messages.iter().find(|m| m.id == id)
    }

    pub fn find_mut(&mut self, id: &str) -> Option<&mut Message> {
        self.messages.iter_mut().find(|m| m.id == id)
    }

    /// Insert or replace a message, keeping timestamp order.
    fn upsert(&mut self, msg: Message) {
        if let Some(existing) = self.messages.iter_mut().find(|m| m.id == msg.id) {
            // Keep reactions gathered so far if the update carries none.
            let reactions = std::mem::take(&mut existing.reactions);
            *existing = msg;
            if existing.reactions.is_empty() {
                existing.reactions = reactions;
            }
            return;
        }
        // Reconcile a local echo by transaction id.
        if let Some(txn) = &msg.txn_id
            && let Some(echo) = self.messages.iter_mut().find(|m| m.txn_id.as_deref() == Some(txn)) {
                *echo = msg;
                return;
            }
        let pos = self.messages.partition_point(|m| m.timestamp <= msg.timestamp);
        self.messages.insert(pos, msg);
    }

    /// Messages in the main channel view (thread replies excluded).
    pub fn main(&self) -> impl Iterator<Item = &Message> {
        self.messages.iter().filter(|m| m.thread_root.is_none())
    }

    pub fn thread(&self, root: &str) -> impl Iterator<Item = &Message> {
        let root = root.to_owned();
        self.messages.iter().filter(move |m| m.thread_root.as_deref() == Some(root.as_str()))
    }

    pub fn thread_count(&self, root: &str) -> usize {
        self.messages.iter().filter(|m| m.thread_root.as_deref() == Some(root)).count()
    }

    /// Number of messages after the read marker not sent by `me`.
    pub fn unread_after_marker(&self, me: &str) -> usize {
        let start = match &self.read_marker {
            Some(id) => match self.messages.iter().position(|m| &m.id == id) {
                Some(p) => p + 1,
                None => return 0,
            },
            None => return 0,
        };
        self.messages[start..].iter().filter(|m| m.sender != me).count()
    }
}

#[derive(Clone, Debug)]
pub enum MediaState {
    Loading,
    Ready(std::sync::Arc<Vec<u8>>),
    Failed(String),
}

#[derive(Default)]
pub struct Store {
    pub me: Option<User>,
    pub homeserver: String,
    pub device_id: String,
    pub sync: Option<SyncStatus>,
    pub logged_out: bool,
    pub login_error: Option<String>,

    pub servers: BTreeMap<ServerId, Server>,
    /// Server display order (insertion order).
    pub server_order: Vec<ServerId>,
    pub channels: HashMap<ChannelId, Channel>,
    pub users: HashMap<UserId, User>,
    pub timelines: HashMap<ChannelId, Timeline>,
    pub members: HashMap<ChannelId, Vec<Member>>,
    pub typing: HashMap<ChannelId, Vec<UserId>>,

    pub media: HashMap<String, MediaState>,
    pub accounts: Vec<crate::protocol::AccountInfo>,
    pub inventories: HashMap<ChannelId, crate::inventory::InventoryState>,
    /// Running inventory task per channel.
    pub inventory_busy: HashMap<ChannelId, String>,

    /// This account's login sessions (security settings).
    pub devices: Vec<crate::protocol::DeviceInfo>,
    /// (key backup enabled, this session verified).
    pub recovery: Option<(bool, bool)>,
    /// A freshly generated recovery key, shown once then cleared by the UI.
    pub recovery_key: Option<String>,

    /// Toasts waiting to be shown: (is_error, text).
    pub toasts: Vec<(bool, String)>,
}

impl Store {
    pub fn me_id(&self) -> &str {
        self.me.as_ref().map(|u| u.id.as_str()).unwrap_or("")
    }

    pub fn user(&self, id: &str) -> Option<&User> {
        self.users.get(id)
    }

    /// Display name for a user id.
    pub fn display_name<'a>(&'a self, id: &'a str) -> &'a str {
        self.users.get(id).map(|u| u.name()).unwrap_or_else(|| localpart(id))
    }

    pub fn timeline(&self, channel: &str) -> Option<&Timeline> {
        self.timelines.get(channel)
    }

    pub fn timeline_mut(&mut self, channel: &str) -> &mut Timeline {
        self.timelines.entry(channel.to_owned()).or_default()
    }

    /// Channels of a server (or of [`HOME`]) sorted for display.
    pub fn channels_of(&self, server: &str) -> Vec<&Channel> {
        let mut v: Vec<&Channel> = self
            .channels
            .values()
            .filter(|c| match &c.server {
                Some(s) => s == server,
                None => server == HOME,
            })
            .collect();
        if server == HOME {
            // Most recently active first, like a DM inbox.
            v.sort_by(|a, b| b.last_activity.cmp(&a.last_activity).then(a.name.cmp(&b.name)));
        } else {
            v.sort_by(|a, b| (&a.order, &a.name).cmp(&(&b.order, &b.name)));
        }
        v
    }

    /// Server badge totals. Muted channels are excluded, like Discord.
    pub fn server_unread(&self, server: &str) -> (u32, u32) {
        self.channels_of(server)
            .iter()
            .filter(|c| !c.muted)
            .fold((0, 0), |(u, m), c| (u + c.unread, m + c.mentions))
    }

    /// Apply one backend event.
    pub fn apply(&mut self, ev: Event) {
        match ev {
            Event::LoggedIn { me, device_id, homeserver } => {
                self.users.insert(me.id.clone(), me.clone());
                self.me = Some(me);
                self.device_id = device_id;
                self.homeserver = homeserver;
                self.logged_out = false;
                self.login_error = None;
            }
            Event::LoggedOut => {
                let accounts = std::mem::take(&mut self.accounts);
                *self = Store { logged_out: true, accounts, ..Default::default() };
            }
            Event::Accounts { accounts, .. } => self.accounts = accounts,
            Event::LoginFailed(e) => {
                self.logged_out = true;
                self.login_error = Some(e);
            }
            Event::Sync(s) => self.sync = Some(s),
            Event::ServerUpsert(s) => {
                if !self.server_order.contains(&s.id) {
                    self.server_order.push(s.id.clone());
                }
                self.servers.insert(s.id.clone(), s);
            }
            Event::ServerRemoved(id) => {
                self.servers.remove(&id);
                self.server_order.retain(|s| s != &id);
            }
            Event::ChannelUpsert(mut c) => {
                // Unread counters are owned by the client once a timeline is
                // loaded, unless the backend reports the channel as read.
                if let Some(old) = self.channels.get(&c.id) {
                    if c.unread != 0 && self.timelines.get(&c.id).is_some_and(|t| !t.messages.is_empty()) {
                        c.unread = c.unread.max(old.unread);
                    }
                    c.last_activity = c.last_activity.max(old.last_activity);
                }
                self.channels.insert(c.id.clone(), c);
            }
            Event::ChannelRemoved(id) => {
                self.channels.remove(&id);
                self.timelines.remove(&id);
            }
            Event::UserUpsert(u) => {
                if self.me.as_ref().is_some_and(|me| me.id == u.id) {
                    self.me = Some(u.clone());
                }
                self.users.insert(u.id.clone(), u);
            }
            Event::History { channel, messages, older, at_start } => {
                let last_ts = messages.iter().map(|m| m.timestamp).max().unwrap_or(0);
                let tl = self.timeline_mut(&channel);
                tl.loading = false;
                tl.at_start |= at_start;
                if older {
                    let mut fresh: Vec<Message> =
                        messages.into_iter().filter(|m| tl.find(&m.id).is_none()).collect();
                    fresh.sort_by_key(|m| m.timestamp);
                    fresh.append(&mut tl.messages);
                    tl.messages = fresh;
                } else {
                    for m in messages {
                        tl.upsert(m);
                    }
                }
                self.bump_activity(&channel, last_ts);
            }
            Event::MessageUpsert(msg) => {
                let me = self.me.clone();
                let channel = msg.channel.clone();
                let ts = msg.timestamp;
                let is_new = self.timeline(&channel).is_none_or(|t| t.find(&msg.id).is_none())
                    && msg.txn_id.as_ref().is_none_or(|txn| {
                        self.timeline(&channel)
                            .is_none_or(|t| !t.messages.iter().any(|m| m.txn_id.as_ref() == Some(txn)))
                    });
                let from_other = me.as_ref().is_some_and(|me| me.id != msg.sender);
                let mentioned = me.as_ref().is_some_and(|me| from_other && msg.mentions(me));
                self.timeline_mut(&channel).upsert(msg);
                if is_new && from_other
                    && let Some(c) = self.channels.get_mut(&channel) {
                        c.unread += 1;
                        if mentioned || c.is_dm() {
                            c.mentions += 1;
                        }
                    }
                self.bump_activity(&channel, ts);
            }
            Event::MessageRemoved { channel, message } => {
                if let Some(m) = self.timeline_mut(&channel).find_mut(&message) {
                    m.redacted = true;
                    m.body.clear();
                    m.attachment = None;
                    m.reactions.clear();
                }
            }
            Event::SendResult { channel, txn_id, result } => {
                let tl = self.timeline_mut(&channel);
                if let Some(m) = tl.messages.iter_mut().find(|m| m.txn_id.as_deref() == Some(&txn_id)) {
                    match result {
                        Ok(id) => {
                            m.id = id;
                            m.send_state = SendState::Sent;
                        }
                        Err(e) => {
                            m.send_state = SendState::Failed;
                            self.toasts.push((true, format!("Message failed to send: {e}")));
                        }
                    }
                }
                // Drop a duplicate if the remote echo already arrived.
                let tl = self.timeline_mut(&channel);
                let mut seen = std::collections::HashSet::new();
                tl.messages.retain(|m| seen.insert(m.id.clone()));
            }
            Event::ReactionAdded { channel, message, key, sender } => {
                if let Some(m) = self.timeline_mut(&channel).find_mut(&message) {
                    m.add_reaction(&key, &sender);
                }
            }
            Event::ReactionRemoved { channel, message, key, sender } => {
                if let Some(m) = self.timeline_mut(&channel).find_mut(&message) {
                    m.remove_reaction(&key, &sender);
                }
            }
            Event::Edited { channel, message, body } => {
                if let Some(m) = self.timeline_mut(&channel).find_mut(&message) {
                    m.body = body;
                    m.edited = true;
                }
            }
            Event::Typing { channel, users } => {
                let me = self.me_id().to_owned();
                self.typing.insert(channel, users.into_iter().filter(|u| *u != me).collect());
            }
            Event::Members { channel, members } => {
                self.members.insert(channel, members);
            }
            Event::ReadUpTo { channel, message } => {
                self.timeline_mut(&channel).read_marker = Some(message);
            }
            Event::Media { url, data } => {
                let state = match data {
                    Ok(bytes) => MediaState::Ready(bytes),
                    Err(e) => MediaState::Failed(e),
                };
                self.media.insert(url, state);
            }
            Event::Inventory { channel, state } => {
                self.inventories.insert(channel, state);
            }
            Event::InventoryBusy { channel, what } => {
                match what {
                    Some(what) => self.inventory_busy.insert(channel, what),
                    None => self.inventory_busy.remove(&channel),
                };
            }
            Event::Devices { devices } => self.devices = devices,
            Event::Recovery { enabled, verified, recovery_key } => {
                self.recovery = Some((enabled, verified));
                if recovery_key.is_some() {
                    self.recovery_key = recovery_key;
                }
            }
            Event::Notice(n) => self.toasts.push((false, n)),
            Event::Error(e) => self.toasts.push((true, e)),
        }
    }

    /// Returns true if the media must be requested from the backend.
    pub fn want_media(&mut self, url: &str) -> bool {
        if self.media.contains_key(url) {
            return false;
        }
        self.media.insert(url.to_owned(), MediaState::Loading);
        true
    }

    fn bump_activity(&mut self, channel: &str, ts: Timestamp) {
        if let Some(c) = self.channels.get_mut(channel) {
            c.last_activity = c.last_activity.max(ts);
        }
    }

    /// Optimistically add a local echo for an outgoing message.
    pub fn local_echo(&mut self, out: &crate::protocol::Outgoing, now: Timestamp) {
        let me = self.me_id().to_owned();
        let mut m = Message::text(format!("~{}", out.txn_id), &out.channel, me, now, &out.body);
        m.kind = out.kind;
        m.reply_to = out.reply_to.clone();
        m.thread_root = out.thread_root.clone();
        m.txn_id = Some(out.txn_id.clone());
        m.send_state = SendState::Sending;
        self.timeline_mut(&out.channel).messages.push(m);
        self.bump_activity(&out.channel, now);
    }

    /// Clear unread counters when the user views a channel.
    pub fn mark_seen(&mut self, channel: &str) -> Option<MessageId> {
        if let Some(c) = self.channels.get_mut(channel) {
            c.unread = 0;
            c.mentions = 0;
        }
        let tl = self.timelines.get_mut(channel)?;
        let last = tl.messages.iter().rev().find(|m| m.send_state == SendState::Sent)?.id.clone();
        if tl.read_marker.as_ref() == Some(&last) {
            return None;
        }
        tl.read_marker = Some(last.clone());
        Some(last)
    }

    /// Case-insensitive search over loaded messages, newest first.
    pub fn search(&self, channel: Option<&str>, query: &str) -> Vec<&Message> {
        let q = query.to_lowercase();
        if q.trim().is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<&Message> = self
            .timelines
            .iter()
            .filter(|(id, _)| channel.is_none_or(|c| c == id.as_str()))
            .flat_map(|(_, t)| t.messages.iter())
            .filter(|m| !m.redacted && m.body.to_lowercase().contains(&q))
            .collect();
        hits.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        hits
    }

    /// Fuzzy-ish quick switcher over channels, servers and DMs.
    pub fn quick_switch(&self, query: &str) -> Vec<&Channel> {
        let q = query.to_lowercase();
        let mut v: Vec<(i32, &Channel)> = self
            .channels
            .values()
            .filter_map(|c| {
                let name = c.name.to_lowercase();
                let score = if q.is_empty() {
                    0
                } else if name.starts_with(&q) {
                    0
                } else if name.contains(&q) {
                    1
                } else if subsequence(&q, &name) {
                    2
                } else {
                    return None;
                };
                Some((score, c))
            })
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.last_activity.cmp(&a.1.last_activity)));
        v.into_iter().map(|(_, c)| c).take(20).collect()
    }
}

fn subsequence(needle: &str, hay: &str) -> bool {
    let mut it = hay.chars();
    needle.chars().all(|c| it.any(|h| h == c))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::Outgoing;

    fn store() -> Store {
        let mut s = Store::default();
        s.apply(Event::LoggedIn { me: User::new("@me:x", "Me"), device_id: "D".into(), homeserver: "x".into() });
        let mut c = Channel::new("!general", "general");
        c.server = Some("!srv".into());
        s.apply(Event::ChannelUpsert(c));
        s
    }

    #[test]
    fn unread_and_mentions() {
        let mut s = store();
        s.apply(Event::MessageUpsert(Message::text("$1", "!general", "@a:x", 1, "hello")));
        s.apply(Event::MessageUpsert(Message::text("$2", "!general", "@a:x", 2, "hi @me:x")));
        s.apply(Event::MessageUpsert(Message::text("$2", "!general", "@a:x", 2, "hi @me:x")));
        s.apply(Event::MessageUpsert(Message::text("$3", "!general", "@me:x", 3, "mine")));
        let c = &s.channels["!general"];
        assert_eq!((c.unread, c.mentions), (2, 1));
        assert_eq!(s.server_unread("!srv"), (2, 1));
        assert_eq!(s.mark_seen("!general").as_deref(), Some("$3"));
        assert_eq!(s.channels["!general"].unread, 0);
        assert_eq!(s.mark_seen("!general"), None);
    }

    #[test]
    fn local_echo_reconciles() {
        let mut s = store();
        let out = Outgoing {
            channel: "!general".into(),
            body: "yo".into(),
            kind: MessageKind::Text,
            reply_to: None,
            thread_root: None,
            txn_id: "t1".into(),
        };
        s.local_echo(&out, 10);
        let mut remote = Message::text("$9", "!general", "@me:x", 11, "yo");
        remote.txn_id = Some("t1".into());
        s.apply(Event::MessageUpsert(remote));
        s.apply(Event::SendResult { channel: "!general".into(), txn_id: "t1".into(), result: Ok("$9".into()) });
        let tl = s.timeline("!general").unwrap();
        assert_eq!(tl.messages.len(), 1);
        assert_eq!(tl.messages[0].id, "$9");
        assert_eq!(tl.messages[0].send_state, SendState::Sent);
    }

    #[test]
    fn history_prepends_and_dedups() {
        let mut s = store();
        s.apply(Event::MessageUpsert(Message::text("$3", "!general", "@a:x", 30, "c")));
        s.apply(Event::History {
            channel: "!general".into(),
            messages: vec![
                Message::text("$2", "!general", "@a:x", 20, "b"),
                Message::text("$1", "!general", "@a:x", 10, "a"),
                Message::text("$3", "!general", "@a:x", 30, "c"),
            ],
            older: true,
            at_start: true,
        });
        let ids: Vec<_> = s.timeline("!general").unwrap().messages.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["$1", "$2", "$3"]);
        assert!(s.timeline("!general").unwrap().at_start);
    }

    #[test]
    fn threads_edits_redactions_reactions() {
        let mut s = store();
        s.apply(Event::MessageUpsert(Message::text("$1", "!general", "@a:x", 1, "root")));
        let mut r = Message::text("$2", "!general", "@b:x", 2, "in thread");
        r.thread_root = Some("$1".into());
        s.apply(Event::MessageUpsert(r));
        let tl = s.timeline("!general").unwrap();
        assert_eq!(tl.main().count(), 1);
        assert_eq!(tl.thread_count("$1"), 1);

        s.apply(Event::Edited { channel: "!general".into(), message: "$1".into(), body: "root!".into() });
        s.apply(Event::ReactionAdded {
            channel: "!general".into(),
            message: "$1".into(),
            key: "🔥".into(),
            sender: "@b:x".into(),
        });
        let m = s.timeline("!general").unwrap().find("$1").unwrap();
        assert!(m.edited);
        assert_eq!(m.body, "root!");
        assert_eq!(m.reactions.len(), 1);

        s.apply(Event::MessageRemoved { channel: "!general".into(), message: "$1".into() });
        assert!(s.timeline("!general").unwrap().find("$1").unwrap().redacted);
    }

    #[test]
    fn search_and_switcher() {
        let mut s = store();
        s.apply(Event::MessageUpsert(Message::text("$1", "!general", "@a:x", 1, "Rust is great")));
        s.apply(Event::MessageUpsert(Message::text("$2", "!general", "@a:x", 2, "so is matrix")));
        assert_eq!(s.search(None, "rust").len(), 1);
        assert_eq!(s.search(Some("!other"), "rust").len(), 0);
        assert_eq!(s.quick_switch("gnl")[0].id, "!general");
        assert!(s.quick_switch("zzz").is_empty());
    }
}
