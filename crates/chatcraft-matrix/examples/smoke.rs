//! End-to-end smoke test of the Matrix backend against a real homeserver.
//!
//! Two ChatCraft backends (the same code the app runs) sign in as two users and
//! exercise servers, channels, invites, messages, replies, threads, reactions,
//! edits, pins, typing, members, uploads, media, encrypted DMs, history,
//! session restore and logout. Each step is checked from the *other* user's
//! side where that makes sense.
//!
//! ```sh
//! CHATCRAFT_HS=ess.localhost \
//! CHATCRAFT_USER1=alice CHATCRAFT_PASS1=... \
//! CHATCRAFT_USER2=bob   CHATCRAFT_PASS2=... \
//! cargo run -p chatcraft-matrix --example smoke
//! ```
//!
//! Exits non-zero if any step fails. `docs/testing-with-ess.md` shows how to
//! stand up ESS Community locally for it.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use chatcraft_core::model::{Attachment, ChannelKind, MessageKind, Role};
use chatcraft_core::protocol::{BackendHandle, Command, Event, LoginRequest, Outgoing, SyncStatus};

const TIMEOUT: Duration = Duration::from_secs(60);

struct Peer {
    name: &'static str,
    handle: BackendHandle,
    seen: Vec<Event>,
    user_id: String,
}

impl Peer {
    fn connect(name: &'static str, dir: PathBuf) -> Self {
        let handle = chatcraft_matrix::connect(Arc::new(|| {}), dir);
        Self { name, handle, seen: Vec::new(), user_id: String::new() }
    }

    fn send(&self, cmd: Command) {
        self.handle.send(cmd);
    }

    /// Wait for an event matching `f`, returning what it extracts. Events seen
    /// while waiting are kept, so a later wait can still find them.
    fn wait<T>(&mut self, what: &str, mut f: impl FnMut(&Event) -> Option<T>) -> Result<T, String> {
        let start = Instant::now();
        let mut idx = 0;
        loop {
            self.seen.extend(self.handle.poll());
            while idx < self.seen.len() {
                if let Event::Error(e) = &self.seen[idx] {
                    eprintln!("    [{}] backend error: {e}", self.name);
                }
                if let Some(v) = f(&self.seen[idx]) {
                    self.seen.remove(idx);
                    return Ok(v);
                }
                idx += 1;
            }
            if start.elapsed() > TIMEOUT {
                return Err(format!("{}: timed out waiting for {what}", self.name));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn login(&mut self, hs: &str, user: &str, pass: &str) -> Result<String, String> {
        self.send(Command::Login(LoginRequest {
            homeserver: hs.into(),
            username: user.into(),
            password: pass.into(),
        }));
        let me = self.wait("LoggedIn", |e| match e {
            Event::LoggedIn { me, .. } => Some(Ok(me.id.clone())),
            Event::LoginFailed(err) => Some(Err(err.clone())),
            _ => None,
        })??;
        self.wait("live sync", |e| matches!(e, Event::Sync(SyncStatus::Live)).then_some(()))?;
        self.user_id = me.clone();
        Ok(me)
    }

    fn send_text(&mut self, channel: &str, body: &str, reply_to: Option<String>, thread_root: Option<String>) -> Result<String, String> {
        let txn = format!("smoke-{:x}", rand_u64());
        self.send(Command::Send(Outgoing {
            channel: channel.into(),
            body: body.into(),
            kind: MessageKind::Text,
            reply_to,
            thread_root,
            txn_id: txn.clone(),
        }));
        self.wait("SendResult", |e| match e {
            Event::SendResult { txn_id, result, .. } if *txn_id == txn => Some(result.clone()),
            _ => None,
        })?
    }
}

fn rand_u64() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u64(Instant::now().elapsed().as_nanos() as u64);
    h.finish()
}

fn env(key: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| panic!("set {key}"))
}

struct Report {
    passed: usize,
    failed: Vec<String>,
}

impl Report {
    fn step(&mut self, name: &str, r: Result<String, String>) {
        match r {
            Ok(detail) => {
                self.passed += 1;
                println!("ok    {name}{}", if detail.is_empty() { String::new() } else { format!(": {detail}") });
            }
            Err(e) => {
                println!("FAIL  {name}: {e}");
                self.failed.push(name.to_owned());
            }
        }
    }
}

fn main() {
    let hs = env("CHATCRAFT_HS");
    let (u1, p1) = (env("CHATCRAFT_USER1"), env("CHATCRAFT_PASS1"));
    let (u2, p2) = (env("CHATCRAFT_USER2"), env("CHATCRAFT_PASS2"));
    let root = std::env::temp_dir().join(format!("chatcraft-smoke-{}", std::process::id()));
    let dir_a = root.join("a");
    let dir_b = root.join("b");

    let mut a = Peer::connect("alice", dir_a.clone());
    let mut b = Peer::connect("bob", dir_b.clone());
    let mut r = Report { passed: 0, failed: Vec::new() };
    let t0 = Instant::now();

    // A failed prerequisite makes later steps meaningless: stop there.
    macro_rules! must {
        ($name:expr, $e:expr) => {
            match $e {
                Ok(v) => v,
                Err(e) => {
                    r.step($name, Err(e));
                    finish(r, &root);
                }
            }
        };
    }

    let t = Instant::now();
    let alice = must!("login (alice)", a.login(&hs, &u1, &p1));
    r.step("login (alice)", Ok(format!("{alice}, live sync after {:?}", t.elapsed())));
    let bob = must!("login (bob)", b.login(&hs, &u2, &p2));
    r.step("login (bob)", Ok(bob.clone()));

    // Server (space) and a channel inside it.
    let server_name = format!("Smoke Test {:x}", rand_u64() & 0xffff);
    a.send(Command::CreateServer { name: server_name.clone() });
    let server = must!("create server", a.wait("ServerUpsert", |e| match e {
        Event::ServerUpsert(s) if s.name == server_name => Some(s.id.clone()),
        _ => None,
    }));
    r.step("create server", Ok(server.clone()));

    a.send(Command::CreateChannel {
        server: Some(server.clone()),
        name: "smoke".into(),
        topic: Some("Smoke test".into()),
        kind: ChannelKind::Text,
    });
    let channel = must!("create channel in server", a.wait("ChannelUpsert in server", |e| match e {
        Event::ChannelUpsert(c) if c.name == "smoke" && c.server.as_deref() == Some(server.as_str()) => Some(c.id.clone()),
        _ => None,
    }));
    r.step("create channel in server", Ok(channel.clone()));

    // Invite bob to the server and the channel; bob accepts both.
    a.send(Command::Invite { channel: server.clone(), user: bob.clone() });
    a.send(Command::Invite { channel: channel.clone(), user: bob.clone() });
    let invited = b.wait("invite to channel", |e| match e {
        Event::ChannelUpsert(c) if c.id == channel && c.invited => Some(()),
        _ => None,
    });
    r.step("invite reaches the other user", invited.map(|_| String::new()));
    b.send(Command::AcceptInvite { channel: server.clone() });
    b.send(Command::AcceptInvite { channel: channel.clone() });
    let joined = b.wait("joined channel in server", |e| match e {
        Event::ChannelUpsert(c) if c.id == channel && !c.invited && c.server.as_deref() == Some(server.as_str()) => Some(()),
        _ => None,
    });
    r.step("accept invite; channel shows under the server", joined.map(|_| String::new()));
    // Let the join settle on alice's side before messaging.
    let _ = a.wait("bob joined", |e| match e {
        Event::MessageUpsert(m) if m.channel == channel && m.kind == MessageKind::System && m.sender == bob && m.body == "joined" => Some(()),
        _ => None,
    });

    // Message with markdown, seen by bob.
    let msg = must!("send message", a.send_text(&channel, "Hello from **ChatCraft** on ESS", None, None));
    let got = b.wait("message", |e| match e {
        Event::MessageUpsert(m) if m.id == msg => Some(m.body.clone()),
        _ => None,
    });
    r.step("message delivered to the other user", got.map(|b| format!("{b:?}")));

    // Reply and thread from bob, seen by alice with their relations.
    let reply = b.send_text(&channel, "A reply", Some(msg.clone()), None);
    let reply_seen = reply.and_then(|id| {
        a.wait("reply", |e| match e {
            Event::MessageUpsert(m) if m.id == id => Some(m.reply_to.clone()),
            _ => None,
        })
    });
    r.step("reply keeps its reply_to", match reply_seen {
        Ok(Some(t)) if t == msg => Ok(String::new()),
        Ok(other) => Err(format!("reply_to = {other:?}")),
        Err(e) => Err(e),
    });

    let thread = b.send_text(&channel, "In a thread", None, Some(msg.clone()));
    let thread_seen = thread.and_then(|id| {
        a.wait("thread reply", |e| match e {
            Event::MessageUpsert(m) if m.id == id => Some(m.thread_root.clone()),
            _ => None,
        })
    });
    r.step("thread reply keeps its thread_root", match thread_seen {
        Ok(Some(t)) if t == msg => Ok(String::new()),
        Ok(other) => Err(format!("thread_root = {other:?}")),
        Err(e) => Err(e),
    });

    // Reaction from bob.
    b.send(Command::React { channel: channel.clone(), message: msg.clone(), key: "👍".into() });
    let reacted = a.wait("reaction", |e| match e {
        Event::ReactionAdded { message, key, sender, .. } if *message == msg && key == "👍" && *sender == bob => Some(()),
        _ => None,
    });
    r.step("reaction", reacted.map(|_| String::new()));
    b.send(Command::Unreact { channel: channel.clone(), message: msg.clone(), key: "👍".into() });
    let unreacted = a.wait("reaction removed", |e| match e {
        Event::ReactionRemoved { message, key, .. } if *message == msg && key == "👍" => Some(()),
        _ => None,
    });
    r.step("remove reaction", unreacted.map(|_| String::new()));

    // Edit by alice.
    a.send(Command::Edit { channel: channel.clone(), message: msg.clone(), body: "Hello from **ChatCraft** on ESS (edited)".into() });
    let edited = b.wait("edit", |e| match e {
        Event::Edited { message, body, .. } if *message == msg => Some(body.clone()),
        _ => None,
    });
    r.step("edit", edited.map(|b| format!("{b:?}")));

    // Typing notice.
    a.send(Command::Typing { channel: channel.clone(), typing: true });
    let typing = b.wait("typing", |e| match e {
        Event::Typing { channel: c, users } if *c == channel && users.contains(&alice) => Some(()),
        _ => None,
    });
    r.step("typing indicator", typing.map(|_| String::new()));
    a.send(Command::Typing { channel: channel.clone(), typing: false });

    // Pin.
    a.send(Command::Pin { channel: channel.clone(), message: msg.clone(), pinned: true });
    let pinned = b.wait("pinned", |e| match e {
        Event::ChannelUpsert(c) if c.id == channel && c.pinned.contains(&msg) => Some(()),
        _ => None,
    });
    r.step("pin", pinned.map(|_| String::new()));

    // Members and roles.
    b.send(Command::LoadMembers { channel: channel.clone() });
    let members = b.wait("members", |e| match e {
        Event::Members { channel: c, members } if *c == channel => Some(members.clone()),
        _ => None,
    });
    r.step("member list with roles", members.and_then(|m| {
        let admin = m.iter().any(|x| x.user_id == alice && x.role == Role::Admin);
        let member = m.iter().any(|x| x.user_id == bob && x.role == Role::Member);
        if admin && member { Ok(format!("{} members, alice is admin", m.len())) } else { Err(format!("{m:?}")) }
    }));

    // Upload, then download the media as bob.
    let file = root.join("smoke-upload.txt");
    std::fs::create_dir_all(&root).ok();
    std::fs::write(&file, b"uploaded by the ChatCraft smoke test\n").unwrap();
    a.send(Command::Upload { channel: channel.clone(), path: file.to_string_lossy().into_owned() });
    let url = b.wait("attachment", |e| match e {
        Event::MessageUpsert(m) if m.channel == channel => match &m.attachment {
            Some(Attachment::File { url, name, .. }) if name == "smoke-upload.txt" => Some(url.clone()),
            _ => None,
        },
        _ => None,
    });
    r.step("file upload", url.clone());
    if let Ok(url) = url {
        b.send(Command::FetchMedia { url: url.clone() });
        let data = b.wait("media", |e| match e {
            Event::Media { url: u, data } if *u == url => Some(data.clone()),
            _ => None,
        });
        r.step("media download", match data {
            Ok(Ok(bytes)) if bytes.as_slice() == b"uploaded by the ChatCraft smoke test\n" => Ok(format!("{} bytes match", bytes.len())),
            Ok(Ok(bytes)) => Err(format!("{} bytes, content differs", bytes.len())),
            Ok(Err(e)) => Err(e),
            Err(e) => Err(e),
        });
    }

    // Redaction.
    let doomed = a.send_text(&channel, "This will be deleted", None, None);
    let redacted = doomed.and_then(|id| {
        b.wait("message to delete", |e| matches!(e, Event::MessageUpsert(m) if m.id == id).then_some(()))?;
        a.send(Command::Redact { channel: channel.clone(), message: id.clone(), reason: None });
        b.wait("redaction", |e| match e {
            Event::MessageRemoved { message, .. } if *message == id => Some(()),
            Event::MessageUpsert(m) if m.id == id && m.redacted => Some(()),
            _ => None,
        })
    });
    r.step("delete message", redacted.map(|_| String::new()));

    // History: a third backend for bob would be heavy; paginate on alice instead.
    a.send(Command::Paginate { channel: channel.clone() });
    let history = a.wait("history", |e| match e {
        Event::History { channel: c, messages, .. } if *c == channel => Some(messages.len()),
        _ => None,
    });
    r.step("load history", history.map(|n| format!("{n} messages")));

    // Encrypted DM: open (or reuse, on a server where these users already have
    // one), let bob join if he is only invited, send, decrypt on the other side.
    a.send(Command::OpenDm { user: bob.clone() });
    let dm = a.wait("DM room", |e| match e {
        Event::Notice(n) => n.strip_prefix("open:").map(str::to_owned),
        _ => None,
    });
    let dm_result = dm.and_then(|dm| {
        let (invited, listed_encrypted) = b.wait("DM in bob's list", |e| match e {
            Event::ChannelUpsert(c) if c.id == dm => Some((c.invited, c.encrypted)),
            _ => None,
        })?;
        let encrypted = if invited {
            b.send(Command::AcceptInvite { channel: dm.clone() });
            let encrypted = b.wait("DM joined", |e| match e {
                Event::ChannelUpsert(c) if c.id == dm && !c.invited => Some(c.encrypted),
                _ => None,
            })?;
            a.wait("bob joined DM", |e| match e {
                Event::MessageUpsert(m) if m.channel == dm && m.kind == MessageKind::System && m.sender == bob && m.body == "joined" => Some(()),
                _ => None,
            })?;
            encrypted
        } else {
            listed_encrypted
        };
        let id = a.send_text(&dm, "Secret hello", None, None)?;
        let body = b.wait("decrypted DM", |e| match e {
            Event::MessageUpsert(m) if m.id == id && m.body == "Secret hello" => Some(m.body.clone()),
            _ => None,
        })?;
        if encrypted { Ok(format!("encrypted room, decrypted {body:?}")) } else { Err("room is not encrypted".into()) }
    });
    r.step("encrypted DM", dm_result);

    // Display name.
    let new_name = format!("{} (smoke)", u2);
    b.send(Command::SetDisplayName(new_name.clone()));
    let renamed = b.wait("display name", |e| match e {
        Event::UserUpsert(u) if u.id == bob && u.display_name == new_name => Some(()),
        _ => None,
    });
    r.step("set display name", renamed.map(|_| String::new()));

    // Session restore: drop alice's backend and start a new one on the same data dir.
    drop(a);
    std::thread::sleep(Duration::from_secs(1));
    let mut a2 = Peer::connect("alice-restored", dir_a);
    a2.send(Command::Restore);
    let restored = a2.wait("restored session", |e| match e {
        Event::LoggedIn { me, .. } => Some(Ok(me.id.clone())),
        Event::LoggedOut => Some(Err("came back logged out".to_owned())),
        _ => None,
    });
    let restored = match restored {
        Ok(Ok(id)) if id == alice => a2
            .wait("server after restore", |e| matches!(e, Event::ServerUpsert(s) if s.id == server).then_some(()))
            .map(|_| "same account, server list back".to_owned()),
        Ok(Ok(id)) => Err(format!("restored as {id}")),
        Ok(Err(e)) | Err(e) => Err(e),
    };
    r.step("restore session", restored);

    // Logout.
    a2.send(Command::Logout);
    let out = a2.wait("logged out", |e| matches!(e, Event::LoggedOut).then_some(()));
    r.step("log out", out.map(|_| String::new()));

    println!("\n{} passed, {} failed in {:.1?}", r.passed, r.failed.len(), t0.elapsed());
    finish(r, &root);
}

fn finish(r: Report, root: &PathBuf) -> ! {
    let _ = std::fs::remove_dir_all(root);
    std::process::exit(if r.failed.is_empty() { 0 } else { 1 });
}
