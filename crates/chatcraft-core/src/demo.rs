//! An offline backend that simulates a small community.
//!
//! It runs on the UI thread (no threads, no clocks of its own), which makes
//! it usable in the WebAssembly build and in tests. Simulated members reply
//! to you, react, type and start threads so every UI feature can be tried
//! without a homeserver.

use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
};

use crate::inventory::{Change, Inventory, InventoryState, Op};
use crate::model::*;
use crate::protocol::*;

pub const ME: &str = "@you:chatcraft.local";

/// Supplies the current time in milliseconds since the epoch.
pub type Clock = fn() -> Timestamp;

struct Pending {
    due: Timestamp,
    event: Event,
}

pub struct DemoBackend {
    port: BackendPort,
    clock: Clock,
    rooms: HashMap<ChannelId, Vec<Message>>,
    channels: HashMap<ChannelId, Channel>,
    users: Vec<User>,
    queue: VecDeque<Pending>,
    seq: u64,
    logged_in: bool,
    rng: u64,
    /// Power-level overrides set through the role editor.
    power: HashMap<UserId, i64>,
    recovery_enabled: bool,
    recovery_verified: bool,
    /// The crates of #storage, made when first opened.
    inventory: Option<Arc<Inventory>>,
}

const PEOPLE: &[(&str, &str, Presence)] = &[
    ("@juniper:chatcraft.local", "Juniper", Presence::Online),
    ("@kestrel:chatcraft.local", "Kestrel", Presence::Online),
    ("@marlow:chatcraft.local", "Marlow", Presence::Idle),
    ("@ostara:chatcraft.local", "Ostara", Presence::DoNotDisturb),
    ("@pip:chatcraft.local", "Pip", Presence::Offline),
    ("@craftbot:chatcraft.local", "CraftBot", Presence::Online),
];

const REPLIES: &[&str] = &[
    "Ooh, nice. Tell me more!",
    "That's exactly what I was thinking 😄",
    "Has anyone tried this with **end-to-end encryption** on?",
    "Matrix spaces map surprisingly well to servers, honestly.",
    "`cargo run --release` and it flies 🚀",
    "I'll open a thread for that so we don't flood the channel.",
    "+1, ship it",
    "Wait, what homeserver are you on?",
];

impl DemoBackend {
    /// Create the demo backend and the handle the UI polls.
    pub fn connect(waker: Waker, clock: Clock) -> BackendHandle {
        let (handle, port) = crate::protocol::channel("demo", waker);
        let mut backend = DemoBackend {
            port,
            clock,
            rooms: HashMap::new(),
            channels: HashMap::new(),
            users: Vec::new(),
            queue: VecDeque::new(),
            seq: 0,
            logged_in: false,
            rng: clock() | 1,
            power: HashMap::new(),
            recovery_enabled: false,
            recovery_verified: false,
            inventory: None,
        };
        handle.with_pump(move || backend.pump())
    }

    fn now(&self) -> Timestamp {
        (self.clock)()
    }

    fn rand(&mut self, n: usize) -> usize {
        // xorshift64
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng % n as u64) as usize
    }

    fn next_id(&mut self) -> String {
        self.seq += 1;
        format!("$demo{}", self.seq)
    }

    fn later(&mut self, delay_ms: u64, event: Event) {
        let due = self.now() + delay_ms;
        let pos = self.queue.partition_point(|p| p.due <= due);
        self.queue.insert(pos, Pending { due, event });
    }

    /// Process commands and deliver due simulated events. Returns the delay
    /// until the next scheduled event so the UI can sleep instead of spin.
    pub fn pump(&mut self) -> Option<u64> {
        while let Ok(cmd) = self.port.commands.try_recv() {
            self.handle(cmd);
        }
        let now = self.now();
        while self.queue.front().is_some_and(|p| p.due <= now) {
            let p = self.queue.pop_front().unwrap();
            // Internal scheduled actions ride on a Notice so they stay ordered
            // with the rest of the simulated timeline.
            if let Event::Notice(n) = &p.event
                && let Some(rest) = n.strip_prefix("pollvote:") {
                    let mut it = rest.splitn(3, ':');
                    if let (Some(ch), Some(msg), Some(voter)) = (it.next(), it.next(), it.next()) {
                        let (ch, msg, voter) = (ch.to_owned(), msg.to_owned(), voter.to_owned());
                        let option = self.rand(2);
                        self.apply_vote(&ch, &msg, option, &voter);
                    }
                    continue;
                }
            if let Event::MessageUpsert(m) = &p.event {
                self.rooms.entry(m.channel.clone()).or_default().push(m.clone());
            }
            self.port.emit(p.event);
        }
        self.queue.front().map(|p| p.due.saturating_sub(self.now()))
    }

    fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::SwitchAccount { .. } => self.login(),
            Command::Restore | Command::Logout | Command::AddAccount => {
                self.logged_in = false;
                self.port.emit(Event::LoggedOut);
            }
            Command::Login(_) | Command::Register(_) => self.login(),
            Command::Paginate { channel } => {
                let all = self.rooms.get(&channel).cloned().unwrap_or_default();
                self.port.emit(Event::History { channel, messages: all, older: true, at_start: true });
            }
            Command::Send(out) => self.send(out),
            Command::Upload { channel, path } => {
                let name = path.rsplit(['/', '\\']).next().unwrap_or(&path).to_owned();
                let id = self.next_id();
                let mut m = Message::text(id, &channel, ME, self.now(), "");
                m.attachment = Some(Attachment::File { name, url: format!("file://{path}"), size: None });
                self.rooms.entry(channel).or_default().push(m.clone());
                self.port.emit(Event::MessageUpsert(m));
            }
            Command::Edit { channel, message, body } => {
                if let Some(m) = self.find_mut(&channel, &message) {
                    m.body = body.clone();
                    m.edited = true;
                }
                self.port.emit(Event::Edited { channel, message, body });
            }
            Command::Redact { channel, message, .. } => {
                self.port.emit(Event::MessageRemoved { channel, message });
            }
            Command::React { channel, message, key } => {
                self.port.emit(Event::ReactionAdded { channel, message, key, sender: ME.into() });
            }
            Command::Unreact { channel, message, key } => {
                self.port.emit(Event::ReactionRemoved { channel, message, key, sender: ME.into() });
            }
            Command::Typing { .. } | Command::MarkRead { .. } => {}
            Command::Pin { channel, message, pinned } => {
                if let Some(c) = self.channels.get_mut(&channel) {
                    c.pinned.retain(|p| p != &message);
                    if pinned {
                        c.pinned.push(message);
                    }
                    let c = c.clone();
                    self.port.emit(Event::ChannelUpsert(c));
                }
            }
            Command::LoadMembers { channel } => {
                let members = self.members_snapshot();
                self.port.emit(Event::Members { channel, members });
            }
            Command::SetPowerLevel { channel, user, level } => {
                self.power.insert(user.clone(), level);
                let role = Role::from_power_level(level);
                let name = self.users.iter().find(|u| u.id == user).map(|u| u.name().to_owned()).unwrap_or_else(|| localpart(&user).to_owned());
                self.system(&channel, format!("set {name} to {}", role_word(role)));
                let members = self.members_snapshot();
                self.port.emit(Event::Members { channel, members });
            }
            Command::Join { alias_or_id } => {
                let name = alias_or_id.trim_start_matches(['#', '!']).split(':').next().unwrap_or("room").to_owned();
                let mut c = Channel::new(format!("!{name}:chatcraft.local"), name);
                c.topic = Some(format!("Joined via {alias_or_id}"));
                self.add_channel(c);
                self.port.emit(Event::Notice(format!("Joined {alias_or_id}")));
            }
            Command::AcceptInvite { channel } => {
                if let Some(c) = self.channels.get_mut(&channel) {
                    c.invited = false;
                    let c = c.clone();
                    self.port.emit(Event::ChannelUpsert(c));
                }
            }
            Command::Leave { channel } => {
                self.channels.remove(&channel);
                self.port.emit(Event::ChannelRemoved(channel));
            }
            Command::CreateServer { name } => {
                let id = format!("!{}:chatcraft.local", self.next_id().trim_start_matches('$'));
                self.port.emit(Event::ServerUpsert(Server {
                    id: id.clone(),
                    name: name.clone(),
                    avatar_url: None,
                    topic: None,
                    categories: vec![Category { id: format!("{id}/text"), name: "Text channels".into() }],
                }));
                let mut c = Channel::new(format!("{id}/general"), "general");
                c.server = Some(id.clone());
                c.category = Some(format!("{id}/text"));
                self.add_channel(c);
                self.port.emit(Event::Notice(format!("Created server {name}")));
            }
            Command::CreateChannel { server, name, topic, kind } => {
                let id = format!("!{}:chatcraft.local", self.next_id().trim_start_matches('$'));
                let mut c = Channel::new(id, slug(&name));
                c.server = server;
                c.topic = topic;
                c.kind = kind;
                c.order = "z".into();
                self.add_channel(c);
            }
            Command::SetTopic { channel, topic } => {
                if let Some(c) = self.channels.get_mut(&channel) {
                    c.topic = Some(topic.clone());
                    let c = c.clone();
                    self.port.emit(Event::ChannelUpsert(c));
                    self.system(&channel, format!("changed the topic to \"{topic}\""));
                }
            }
            Command::RenameChannel { channel, name } => {
                if let Some(c) = self.channels.get_mut(&channel) {
                    c.name = name;
                    let c = c.clone();
                    self.port.emit(Event::ChannelUpsert(c));
                }
            }
            Command::Invite { channel, user } => self.system(&channel, format!("invited {user}")),
            Command::Kick { channel, user, .. } => self.system(&channel, format!("kicked {user}")),
            Command::Ban { channel, user, .. } => self.system(&channel, format!("banned {user}")),
            Command::OpenDm { user } => {
                let id = format!("!dm-{}", localpart(&user));
                if !self.channels.contains_key(&id) {
                    let name = self.users.iter().find(|u| u.id == user).map(|u| u.name().to_owned());
                    let mut c = Channel::new(&id, name.unwrap_or_else(|| localpart(&user).to_owned()));
                    c.kind = ChannelKind::Direct;
                    c.dm_user = Some(user);
                    c.encrypted = true;
                    c.last_activity = self.now();
                    self.add_channel(c);
                }
                self.port.emit(Event::Notice(format!("open:{id}")));
            }
            Command::FetchMedia { url } => {
                self.port.emit(Event::Media { url, data: Err("no media in demo mode".into()) });
            }
            Command::InventoryOpen { channel } => self.emit_inventory(channel),
            Command::InventoryCreate { channel } => {
                self.port.emit(Event::Error("The demo only has an inventory in #storage.".into()));
                self.emit_inventory(channel);
            }
            Command::InventoryChange { channel, changes } => {
                let now = self.now();
                if let Some(inventory) = self.inventory.as_mut().filter(|_| channel == STORAGE) {
                    let inventory = Arc::make_mut(inventory);
                    for Change { id, set } in changes {
                        let seq = inventory.last_seq(ME, "demo") + 1;
                        inventory.apply(ME, 100, &Op { dev: "demo".into(), seq, at: now, id, set });
                    }
                }
                self.emit_inventory(channel);
            }
            Command::InventoryPhoto { .. } | Command::InventoryImport { .. } => {
                self.port.emit(Event::Error("The demo cannot read files. Use the desktop app with a Matrix account.".into()));
            }
            Command::SetDisplayName(name) => {
                if let Some(me) = self.users.iter_mut().find(|u| u.id == ME) {
                    me.display_name = name;
                    let me = me.clone();
                    self.port.emit(Event::UserUpsert(me));
                }
            }
            Command::SetPresence { presence, status } => {
                if let Some(me) = self.users.iter_mut().find(|u| u.id == ME) {
                    me.presence = presence;
                    me.status_msg = status;
                    let me = me.clone();
                    self.port.emit(Event::UserUpsert(me));
                }
            }
            Command::SetMuted { channel, muted } => {
                if let Some(c) = self.channels.get_mut(&channel) {
                    c.muted = muted;
                    let c = c.clone();
                    self.port.emit(Event::ChannelUpsert(c));
                }
            }
            Command::Forward { to, message } => {
                let id = self.next_id();
                let mut m = Message::text(&id, &to, ME, self.now(), &message.body);
                m.kind = message.kind;
                m.attachment = message.attachment.clone();
                m.poll = message.poll.clone();
                self.rooms.entry(to.clone()).or_default().push(m.clone());
                self.port.emit(Event::MessageUpsert(m));
            }
            Command::CreatePoll { channel, question, options, thread_root } => {
                let id = self.next_id();
                let mut m = Message::text(&id, &channel, ME, self.now(), "");
                m.thread_root = thread_root;
                m.poll = Some(Poll::new(question, options));
                self.rooms.entry(channel.clone()).or_default().push(m.clone());
                self.port.emit(Event::MessageUpsert(m));
                // A couple of simulated members vote over the next few seconds.
                let voters = [PEOPLE[1].0, PEOPLE[2].0, PEOPLE[3].0];
                for (i, v) in voters.into_iter().enumerate() {
                    self.later(900 + i as u64 * 1100, Event::Notice(format!("pollvote:{channel}:{id}:{v}")));
                }
            }
            Command::VotePoll { channel, message, option } => {
                self.apply_vote(&channel, &message, option, ME);
            }
            Command::EndPoll { channel, message } => {
                if let Some(m) = self.find_mut(&channel, &message)
                    && let Some(p) = &mut m.poll {
                        p.closed = true;
                        let m = m.clone();
                        self.port.emit(Event::MessageUpsert(m));
                    }
            }
            Command::ListDevices => {
                let devices = self.device_list();
                self.port.emit(Event::Devices { devices });
            }
            Command::VerifyDevice { device } => {
                self.port.emit(Event::Notice(format!("Verified {device}")));
                let devices = self.device_list();
                self.port.emit(Event::Devices { devices });
            }
            Command::SetupRecovery => {
                self.recovery_enabled = true;
                self.recovery_verified = true;
                let key = self.fake_recovery_key();
                self.port.emit(Event::Recovery { enabled: true, verified: true, recovery_key: Some(key) });
                let devices = self.device_list();
                self.port.emit(Event::Devices { devices });
            }
            Command::RecoverWithKey { key } => {
                if key.trim().len() >= 12 {
                    self.recovery_enabled = true;
                    self.recovery_verified = true;
                    self.port.emit(Event::Recovery { enabled: true, verified: true, recovery_key: None });
                    self.port.emit(Event::Notice("This session is now verified.".into()));
                    let devices = self.device_list();
                    self.port.emit(Event::Devices { devices });
                } else {
                    self.port.emit(Event::Error("That recovery key doesn't look right.".into()));
                }
            }
        }
    }

    fn emit_inventory(&mut self, channel: ChannelId) {
        let state = if channel == STORAGE {
            let now = self.now();
            let inventory = self.inventory.get_or_insert_with(|| Arc::new(demo_crates(now))).clone();
            InventoryState::Ready { inventory, keeper: true, warning: None }
        } else {
            InventoryState::Missing { can_create: false }
        };
        self.port.emit(Event::Inventory { channel, state });
    }

    fn members_snapshot(&self) -> Vec<Member> {
        self.users
            .iter()
            .map(|u| Member {
                user_id: u.id.clone(),
                role: match self.power.get(&u.id) {
                    Some(&pl) => Role::from_power_level(pl),
                    None => match u.id.as_str() {
                        ME | "@juniper:chatcraft.local" => Role::Admin,
                        "@craftbot:chatcraft.local" => Role::Moderator,
                        _ => Role::Member,
                    },
                },
            })
            .collect()
    }

    fn apply_vote(&mut self, channel: &str, message: &str, option: usize, voter: &str) {
        if let Some(m) = self.find_mut(channel, message)
            && let Some(p) = &mut m.poll {
                p.vote(option, voter);
                let m = m.clone();
                self.port.emit(Event::MessageUpsert(m));
            }
    }

    fn device_list(&self) -> Vec<DeviceInfo> {
        vec![
            DeviceInfo { device_id: "DEMODEVICE".into(), display_name: Some("ChatCraft Desktop".into()), verified: self.recovery_verified, is_current: true, last_seen: Some(self.now()) },
            DeviceInfo { device_id: "PHONE42".into(), display_name: Some("ChatCraft Android".into()), verified: self.recovery_verified, is_current: false, last_seen: Some(self.now().saturating_sub(3_600_000)) },
            DeviceInfo { device_id: "WEBAABB".into(), display_name: Some("Firefox on Linux".into()), verified: false, is_current: false, last_seen: Some(self.now().saturating_sub(86_400_000)) },
        ]
    }

    fn fake_recovery_key(&mut self) -> String {
        // Matrix recovery keys are 48 base58-ish chars in groups of four.
        const A: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";
        let mut out = String::new();
        for i in 0..12 {
            if i > 0 {
                out.push(' ');
            }
            for _ in 0..4 {
                out.push(A[self.rand(A.len())] as char);
            }
        }
        out
    }

    fn find_mut(&mut self, channel: &str, id: &str) -> Option<&mut Message> {
        self.rooms.get_mut(channel)?.iter_mut().find(|m| m.id == id)
    }

    fn system(&mut self, channel: &str, text: String) {
        let id = self.next_id();
        let mut m = Message::text(id, channel, ME, self.now(), text);
        m.kind = MessageKind::System;
        self.rooms.entry(channel.to_owned()).or_default().push(m.clone());
        self.port.emit(Event::MessageUpsert(m));
    }

    fn add_channel(&mut self, c: Channel) {
        self.rooms.entry(c.id.clone()).or_default();
        self.channels.insert(c.id.clone(), c.clone());
        self.port.emit(Event::ChannelUpsert(c));
    }

    fn send(&mut self, out: Outgoing) {
        let id = self.next_id();
        let now = self.now();
        let mut m = Message::text(&id, &out.channel, ME, now, &out.body);
        m.kind = out.kind;
        m.reply_to = out.reply_to.clone();
        m.thread_root = out.thread_root.clone();
        m.txn_id = Some(out.txn_id.clone());
        self.rooms.entry(out.channel.clone()).or_default().push(m.clone());
        self.port.emit(Event::SendResult { channel: out.channel.clone(), txn_id: out.txn_id, result: Ok(id.clone()) });

        // A simulated member notices and answers.
        let is_dm = self.channels.get(&out.channel).is_some_and(|c| c.is_dm());
        let who = if is_dm {
            self.channels[&out.channel].dm_user.clone().unwrap_or_else(|| PEOPLE[0].0.to_owned())
        } else {
            PEOPLE[self.rand(4)].0.to_owned()
        };
        let typing_at = 400 + self.rand(600) as u64;
        self.later(typing_at, Event::Typing { channel: out.channel.clone(), users: vec![who.clone()] });
        if self.rand(2) == 0 {
            let key = ["👍", "🔥", "😂", "🎉", "❤️"][self.rand(5)].to_owned();
            self.later(
                typing_at,
                Event::ReactionAdded { channel: out.channel.clone(), message: id.clone(), key, sender: who.clone() },
            );
        }
        let body = if out.body.to_lowercase().contains("help") {
            "Try `/help`, **Ctrl+K** to jump anywhere, or hover a message for actions.".to_owned()
        } else {
            REPLIES[self.rand(REPLIES.len())].to_owned()
        };
        let reply_id = self.next_id();
        let mut reply = Message::text(reply_id, &out.channel, &who, now + typing_at + 1500, body);
        reply.thread_root = out.thread_root;
        if out.reply_to.is_some() || self.rand(3) == 0 {
            reply.reply_to = Some(id);
        }
        self.later(typing_at + 1500, Event::MessageUpsert(reply));
        self.later(typing_at + 1500, Event::Typing { channel: out.channel, users: vec![] });
    }

    fn login(&mut self) {
        self.logged_in = true;
        let now = self.now();
        let mut me = User::new(ME, "You");
        me.presence = Presence::Online;
        self.users = PEOPLE
            .iter()
            .map(|(id, name, p)| {
                let mut u = User::new(*id, *name);
                u.presence = *p;
                u
            })
            .collect();
        self.users[0].status_msg = Some("refactoring the world".into());
        self.users.push(me.clone());

        self.port.emit(Event::Accounts {
            accounts: vec![AccountInfo { user_id: ME.into(), homeserver: "chatcraft.local".into(), display_name: Some("You".into()) }],
            active: Some(ME.into()),
        });
        self.port.emit(Event::LoggedIn { me, device_id: "DEMODEVICE".into(), homeserver: "chatcraft.local".into() });
        self.port.emit(Event::Sync(SyncStatus::Syncing));
        for u in self.users.clone() {
            self.port.emit(Event::UserUpsert(u));
        }

        let workshop = Server {
            id: "!workshop".into(),
            name: "Rust Workshop".into(),
            avatar_url: None,
            topic: Some("Building native apps in Rust".into()),
            categories: vec![
                Category { id: "info".into(), name: "Information".into() },
                Category { id: "text".into(), name: "Text channels".into() },
                Category { id: "voice".into(), name: "Voice channels".into() },
            ],
        };
        let lounge = Server {
            id: "!lounge".into(),
            name: "Matrix Lounge".into(),
            avatar_url: None,
            topic: Some("Decentralised chat nerds".into()),
            categories: vec![Category { id: "lounge".into(), name: "Hangout".into() }],
        };
        let studio = Server {
            id: "!studio".into(),
            name: "Craft Studio".into(),
            avatar_url: None,
            topic: Some("Art, design and tools".into()),
            categories: vec![],
        };
        for s in [workshop, lounge, studio] {
            self.port.emit(Event::ServerUpsert(s));
        }

        let chan = |id: &str, name: &str, server: &str, cat: &str, order: &str, kind: ChannelKind, topic: &str| {
            let mut c = Channel::new(id, name);
            c.server = Some(server.into());
            c.category = (!cat.is_empty()).then(|| cat.into());
            c.order = order.into();
            c.kind = kind;
            c.topic = (!topic.is_empty()).then(|| topic.into());
            c
        };
        let channels = vec![
            chan("!announce", "announcements", "!workshop", "info", "a", ChannelKind::Announcement, "Release notes and news"),
            chan("!rules", "rules", "!workshop", "info", "b", ChannelKind::Text, "Be kind. Ship things."),
            chan("!general", "general", "!workshop", "text", "c", ChannelKind::Text, "Anything Rust goes"),
            chan("!egui", "egui", "!workshop", "text", "d", ChannelKind::Text, "Immediate-mode GUI talk"),
            chan("!help", "help", "!workshop", "text", "e", ChannelKind::Text, "Ask anything, no question is dumb"),
            chan(STORAGE, "storage", "!workshop", "text", "e1", ChannelKind::Text, "500 crates. Press 📦 to open the inventory."),
            chan("!vc-pair", "Pairing", "!workshop", "voice", "f", ChannelKind::Voice, ""),
            chan("!lounge-chat", "chat", "!lounge", "lounge", "a", ChannelKind::Text, "Federation is fun"),
            chan("!lounge-e2ee", "encryption", "!lounge", "lounge", "b", ChannelKind::Text, "Olm, Megolm and friends"),
            chan("!studio-show", "show-and-tell", "!studio", "", "a", ChannelKind::Text, "Post what you made"),
        ];
        for mut c in channels {
            if c.id == "!lounge-e2ee" || c.id == STORAGE {
                c.encrypted = true;
            }
            self.channels.insert(c.id.clone(), c);
        }
        let mut dm = Channel::new("!dm-juniper", "Juniper");
        dm.kind = ChannelKind::Direct;
        dm.dm_user = Some(PEOPLE[0].0.into());
        dm.encrypted = true;
        self.channels.insert(dm.id.clone(), dm);
        let mut invite = Channel::new("!invite-art", "pixel-art");
        invite.invited = true;
        invite.topic = Some("Ostara invited you".into());
        self.channels.insert(invite.id.clone(), invite);

        // Seed history, oldest first, ending a few minutes ago.
        let script: &[(&str, usize, &str)] = &[
            ("!general", 1, "Morning all ☀️"),
            ("!general", 0, "Morning! I finally got the **Matrix** backend syncing. Spaces show up as servers now."),
            ("!general", 2, "Nice. Do threads work?"),
            ("!general", 0, "Yep, `m.thread` relations render in the side panel. Reactions and edits too."),
            ("!general", 3, "Hover a message to see the actions bar 👀"),
            ("!general", 5, "Tip: type `/` in the composer for commands, or press **Ctrl+K** for the quick switcher."),
            ("!egui", 1, "Anyone know how to make a `ScrollArea` stick to the bottom?"),
            ("!egui", 0, "`.stick_to_bottom(true)` — it only sticks while you're already at the bottom."),
            ("!help", 4, "How do I join a room by alias?"),
            ("!help", 5, "Use `/join #room:server.org` or the **+** button in the server rail."),
            (STORAGE, 1, "The crates for the congress are packed. Try `/inventory hdmi` or the 📦 button above."),
            ("!announce", 5, "📢 **ChatCraft 0.1** is out! Native, Rust, Matrix. Read more at https://matrix.org"),
            ("!rules", 0, "1. Be excellent to each other\n2. No spam\n3. Use threads for long tangents"),
            ("!lounge-chat", 2, "Federation question: does my server need to be online for me to read history?"),
            ("!lounge-chat", 3, "Your homeserver keeps its own copy of the room, so yes, yours must be up."),
            ("!lounge-e2ee", 1, "> Megolm sessions rotate every 100 messages or a week\nGood default imo"),
            ("!studio-show", 3, "Made a little pixel tileset this weekend ||it's frogs, it's all frogs|| 🐸"),
            ("!dm-juniper", 0, "Hey! Want to pair on the voice UI later?"),
        ];
        let mut ts = now - 1000 * 60 * 60 * 3;
        let mut first_id = HashMap::new();
        for (ch, who, body) in script {
            let id = self.next_id();
            first_id.entry(*ch).or_insert(id.clone());
            let m = Message::text(id, *ch, PEOPLE[*who].0, ts, *body);
            self.rooms.entry((*ch).into()).or_default().push(m);
            ts += 1000 * 60 * 7;
        }
        // Decorate: a thread, reactions, an edit and a reply.
        let gen_root = first_id["!general"].clone();
        if let Some(room) = self.rooms.get_mut("!general") {
            let n = room.len();
            room[1].add_reaction("🎉", PEOPLE[2].0);
            room[1].add_reaction("🎉", PEOPLE[3].0);
            room[1].add_reaction("🚀", PEOPLE[1].0);
            room[3].edited = true;
            room[n - 1].reply_to = Some(room[n - 2].id.clone());
            let root = room[3].id.clone();
            for (i, (who, body)) in [(2, "Do edits keep the original in history?"), (0, "Yes, `m.replace` keeps both.")]
                .iter()
                .enumerate()
            {
                let mut t = Message::text(format!("$thread{i}"), "!general", PEOPLE[*who].0, ts + i as u64, *body);
                t.thread_root = Some(root.clone());
                room.push(t);
            }
        }
        let _ = gen_root;

        // A poll and a jumbo-emoji "sticker" so those features are visible.
        if let Some(room) = self.rooms.get_mut("!general") {
            let mut poll = Message::text("$poll1", "!general", PEOPLE[0].0, ts + 1000, "");
            let mut p = Poll::new(
                "Which backend should we demo on Friday?",
                vec!["egui + Matrix (native)".into(), "The web (WASM) build".into(), "Both, side by side".into()],
            );
            p.vote(0, PEOPLE[1].0);
            p.vote(2, PEOPLE[2].0);
            p.vote(0, PEOPLE[3].0);
            poll.poll = Some(p);
            room.push(poll);
            room.push(Message::text("$sticker1", "!general", PEOPLE[2].0, ts + 2000, "🎉"));
        }

        for c in self.channels.values_mut() {
            c.last_activity = self.rooms.get(&c.id).and_then(|r| r.last()).map(|m| m.timestamp).unwrap_or(0);
        }
        self.channels.get_mut("!help").unwrap().unread = 2;
        self.channels.get_mut("!lounge-chat").unwrap().unread = 2;
        self.channels.get_mut("!dm-juniper").unwrap().unread = 1;
        self.channels.get_mut("!dm-juniper").unwrap().mentions = 1;
        self.channels.get_mut("!announce").unwrap().mentions = 1;
        self.channels.get_mut("!announce").unwrap().unread = 1;
        if let Some(room) = self.rooms.get("!general") {
            let pin = room[5].id.clone();
            self.channels.get_mut("!general").unwrap().pinned.push(pin);
        }

        let chans: Vec<_> = self.channels.values().cloned().collect();
        for c in chans {
            self.port.emit(Event::ChannelUpsert(c));
        }
        for (id, msgs) in self.rooms.clone() {
            self.port.emit(Event::History { channel: id, messages: msgs, older: false, at_start: true });
        }
        self.port.emit(Event::Sync(SyncStatus::Live));

        // Ambient activity so the client feels alive.
        self.later(
            6000,
            Event::MessageUpsert(Message::text("$ambient1", "!lounge-chat", PEOPLE[1].0, now + 6000, "Anyone tried sliding sync yet?")),
        );
        self.later(4000, Event::Typing { channel: "!general".into(), users: vec![PEOPLE[2].0.into()] });
        self.later(7000, Event::Typing { channel: "!general".into(), users: vec![] });
    }
}

/// Channel of the demo that has an inventory.
pub const STORAGE: &str = "!storage";

/// 500 crates with 6 to 12 items each. The same every time.
fn demo_crates(now: Timestamp) -> Inventory {
    const KINDS: [(&str, &[&str]); 8] = [
        ("Sound", &["XLR cable 10 m", "Microphone", "DI box", "Speaker stand", "Mixer power supply", "Gaffer tape"]),
        ("Video", &["HDMI cable 5 m", "SDI cable", "Projector", "Capture card", "HDMI splitter", "Tripod"]),
        ("Light", &["LED bar", "DMX cable", "Safety wire", "Clamp", "Dimmer", "Spare lamp"]),
        ("Network", &["Patch cable 3 m", "Switch 24 port", "Access point", "PoE injector", "SFP module", "Label tape"]),
        ("Power", &["Extension cable 20 m", "Power strip", "CEE adapter", "Cable drum", "Earth cable", "Fuse box"]),
        ("Tools", &["Soldering iron", "Screwdriver set", "Multimeter", "Side cutter", "Cordless drill", "Hot glue gun"]),
        ("Kitchen", &["Coffee machine", "Mugs", "Kettle", "Cutlery", "Tea towels", "Dishwashing kit"]),
        ("Decoration", &["Fairy lights", "Banner", "Table cloth", "Laser cut signs", "UV paint", "Fabric"]),
    ];
    const PLACES: [&str; 8] = ["Basement", "Workshop", "Main hall", "Shelf A1", "Shelf B2", "Truck 1", "Truck 2", "Hall 3"];
    const NOTES: [&str; 5] = ["", "tested", "one is broken", "borrowed from the workshop", "labelled in yellow"];
    let mut n = 42usize;
    let mut pick = move |len: usize| {
        n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345) & 0x7fff_ffff;
        (n >> 8) % len
    };
    let mut inventory = Inventory::default();
    let mut seq = 0;
    let mut put = |id: String, set: &[(&str, &str)]| {
        seq += 1;
        let who = PEOPLE[seq as usize % 5].0;
        let Change { id, set } = Change::new(id, set);
        // Each change is a few minutes older than the next.
        let at = now.saturating_sub((6_000 - seq.min(6_000)) * 400_000);
        inventory.apply(who, 100, &Op { dev: "import".into(), seq, at, id, set });
    };
    let mut numbers = [0; KINDS.len()];
    for c in 0..500 {
        let id = format!("{:04X}", c * 131 + 17);
        let k = pick(KINDS.len());
        let (kind, own) = KINDS[k];
        numbers[k] += 1;
        let event = ["Camp", "Congress", "Summer party", "Workshop"][pick(4)];
        put(id.clone(), &[
            ("name", &format!("{kind} {}", numbers[k])),
            ("note", &format!("Packed for the {}. Return it complete.", event.to_lowercase())),
            ("place", PLACES[pick(PLACES.len())]),
            ("tags", &format!("event:{}\ntransport:{}", event.to_lowercase(), pick(6) + 1)),
        ]);
        // What the label says, plus a few strays from other crates.
        let mut things = own.to_vec();
        for _ in 0..pick(7) {
            let other = KINDS[pick(KINDS.len())].1;
            let stray = other[pick(other.len())];
            if !things.contains(&stray) {
                things.push(stray);
            }
        }
        for (i, thing) in things.into_iter().enumerate() {
            put(format!("{id}.{i:02}"), &[
                ("crate", &id),
                ("name", thing),
                ("qty", &(pick(12) + 1).to_string()),
                ("note", NOTES[pick(NOTES.len())]),
            ]);
        }
    }
    inventory
}

fn role_word(role: Role) -> &'static str {
    match role {
        Role::Admin => "admin",
        Role::Moderator => "moderator",
        Role::Member => "member",
    }
}

/// `My Channel!` -> `my-channel`.
pub fn slug(name: &str) -> String {
    let s: String = name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NOW: AtomicU64 = AtomicU64::new(1_700_000_000_000);
    fn clock() -> Timestamp {
        NOW.load(Ordering::SeqCst)
    }

    #[test]
    fn demo_round_trip() {
        let mut h = DemoBackend::connect(Arc::new(|| {}), clock);
        let mut s = Store::default();
        h.send(Command::Login(LoginRequest { homeserver: String::new(), username: String::new(), password: String::new() }));
        for e in h.poll() {
            s.apply(e);
        }
        assert_eq!(s.me_id(), ME);
        assert_eq!(s.servers.len(), 3);
        assert!(s.timeline("!general").unwrap().messages.len() > 3);
        assert_eq!(s.timeline("!general").unwrap().thread_count(&s.timeline("!general").unwrap().messages[3].id), 2);

        let out = Outgoing {
            channel: "!general".into(),
            body: "hello".into(),
            kind: MessageKind::Text,
            reply_to: None,
            thread_root: None,
            txn_id: "t".into(),
        };
        s.local_echo(&out, clock());
        h.send(Command::Send(out));
        for e in h.poll() {
            s.apply(e);
        }
        let before = s.timeline("!general").unwrap().messages.len();
        NOW.fetch_add(10_000, Ordering::SeqCst);
        for e in h.poll() {
            s.apply(e);
        }
        assert!(s.timeline("!general").unwrap().messages.len() > before, "simulated reply arrives");
    }

    #[test]
    fn demo_inventory_can_be_searched_and_changed() {
        let mut h = DemoBackend::connect(Arc::new(|| {}), clock);
        let mut s = Store::default();
        h.send(Command::InventoryOpen { channel: STORAGE.into() });
        h.send(Command::InventoryChange { channel: STORAGE.into(), changes: vec![Change::new("0011", &[("place", "Roof")])] });
        for e in h.poll() {
            s.apply(e);
        }
        let Some(InventoryState::Ready { inventory, .. }) = s.inventories.get(STORAGE) else { panic!() };
        let index = inventory.index();
        assert_eq!(index.crates().len(), 500);
        assert!(index.crates().iter().all(|c| (6..=12).contains(&c.items.len())));
        assert_eq!(index.search("roof"), ["0011"]);
        assert!(index.search("hdmi").len() > 10);
    }

    #[test]
    fn slugs() {
        assert_eq!(slug("  My Cool Channel! "), "my-cool-channel");
    }
}
