//! Application state and the glue between UI and backend.

use std::collections::{HashMap, HashSet};

use chatcraft_core::{
    BackendHandle, ChannelKind, Command, Event, HOME, MessageKind, Outgoing, Store, SyncStatus,
    inventory::{Change, InventoryState},
    protocol::{LoginRequest, RegisterRequest},
    slash::{self, Slash},
};
use serde::{Deserialize, Serialize};
use web_time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::theme::{Palette, ThemeKind};

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Settings persisted between runs.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: ThemeKind,
    pub font_scale: f32,
    pub compact: bool,
    pub show_members: bool,
    pub show_join_leave: bool,
    pub send_typing: bool,
    pub homeserver: String,
    pub username: String,
    pub last_server: Option<String>,
    pub last_channel: HashMap<String, String>,
    pub collapsed: HashSet<String>,
    pub recent_emoji: Vec<String>,
    /// Do-not-disturb: suppress every channel's notification badge.
    pub mute_all: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemeKind::Slate,
            font_scale: 1.0,
            compact: false,
            show_members: true,
            show_join_leave: true,
            send_typing: true,
            homeserver: "matrix.org".into(),
            username: String::new(),
            last_server: None,
            last_channel: HashMap::new(),
            collapsed: HashSet::new(),
            recent_emoji: vec!["👍".into(), "❤️".into(), "😂".into(), "🎉".into(), "🔥".into()],
            mute_all: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Dialog {
    CreateServer { name: String },
    JoinServer { alias: String },
    CreateChannel { server: Option<String>, name: String, topic: String, kind: ChannelKind },
    NewDm { user: String },
    EditChannel { channel: String, name: String, topic: String },
    Invite { channel: String, user: String },
    Settings { tab: SettingsTab, display_name: String, status: String },
    QuickSwitch { query: String, selected: usize },
    Profile { user: String },
    ConfirmLogout,
    ConfirmLeave { channel: String },
    Upload { channel: String, path: String },
    Help,
    /// Pick a destination to re-post a message into.
    Forward { message: Box<chatcraft_core::Message>, query: String },
    /// Compose a poll for a channel (or a thread root).
    Poll { channel: String, thread_root: Option<String>, question: String, options: Vec<String> },
    /// Send diagnostics / feedback.
    Feedback { text: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    Account,
    Appearance,
    Chat,
    Notifications,
    Security,
    Performance,
    About,
}

#[derive(Clone, Debug, PartialEq)]
pub enum EmojiTarget {
    Composer,
    Thread,
    React(String),
}

/// Built-in "stickers": large emoji sent on their own, rendered jumbo.
pub const STICKERS: &[&str] = &[
    "🎉", "🔥", "😂", "❤️", "👍", "🚀", "🦀", "🐸", "✨", "💯", "🙌", "😎", "🤝", "👀", "🥳", "☕",
];

/// A message is shown jumbo (sticker-style) when it is only a few emoji.
pub fn is_jumbo(body: &str) -> bool {
    let t = body.trim();
    if t.is_empty() {
        return false;
    }
    let mut count = 0;
    for ch in t.chars() {
        if ch.is_whitespace() {
            continue;
        }
        if ch.is_ascii() || ch.is_alphanumeric() {
            return false;
        }
        count += 1;
        // Variation selectors / ZWJ don't add to the visible count.
        if !matches!(ch, '\u{200d}' | '\u{fe0f}' | '\u{fe0e}') && count > 8 {
            return false;
        }
    }
    t.chars().filter(|c| !c.is_whitespace() && !matches!(c, '\u{200d}' | '\u{fe0f}' | '\u{fe0e}')).count() <= 3
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightPanel {
    Members,
    Thread,
    Pins,
    Search,
}

/// Measured message-row heights for the virtualised timeline.
/// Invalidated when the channel or the available width changes.
#[derive(Default)]
pub struct RowCache {
    channel: String,
    width: f32,
    heights: HashMap<String, f32>,
}

impl RowCache {
    pub fn prepare(&mut self, channel: &str, width: f32) {
        if self.channel != channel || (self.width - width).abs() > 0.5 {
            self.channel = channel.to_owned();
            self.width = width;
            self.heights.clear();
        }
    }

    pub fn get(&self, id: &str) -> Option<f32> {
        self.heights.get(id).copied()
    }

    pub fn put(&mut self, id: &str, h: f32) {
        self.heights.insert(id.to_owned(), h);
    }
}

pub struct Toast {
    pub error: bool,
    pub text: String,
    pub until: Instant,
}

#[derive(Default)]
pub struct LoginForm {
    pub password: String,
    pub register: bool,
    pub busy: bool,
}

pub struct ChatApp {
    pub backend: Option<BackendHandle>,
    pub backend_kind: BackendKind,
    pub store: Store,
    pub prefs: Prefs,
    pub palette: Palette,
    applied_theme: Option<(ThemeKind, f32)>,

    pub server: String,
    pub channel: Option<String>,
    pub drafts: HashMap<String, String>,
    pub reply_to: Option<String>,
    pub editing: Option<(String, String)>,
    pub thread: Option<String>,
    pub thread_draft: String,
    pub right: Option<RightPanel>,
    pub search: String,
    pub dialog: Option<Dialog>,
    pub emoji: Option<EmojiTarget>,
    pub toasts: Vec<Toast>,
    pub login: LoginForm,

    pub requested_history: HashSet<String>,
    pub requested_members: HashSet<String>,
    last_typing: Option<(String, Instant)>,
    pub scroll_to_bottom: bool,
    pub jump_to: Option<String>,
    pub focus_composer: bool,
    pending_open: Option<String>,
    pub registered_media: HashSet<String>,
    pub picked_emoji: Option<(EmojiTarget, String)>,
    pub sticker_picker: bool,
    /// Whether the security tab has fetched the device list this session.
    pub security_loaded: bool,
    /// Inline recovery-key entry buffer in the security tab.
    pub pending_recovery: Option<String>,
    /// Recent notices/errors, attached to feedback reports.
    pub log: std::collections::VecDeque<String>,
    pub pending_dialog: Option<Dialog>,
    pub row_cache: RowCache,
    pub inventory: crate::ui::inventory::View,
    /// Pictures the person picked in the browser, each with its crate.
    pub picked_photos: std::rc::Rc<std::cell::RefCell<Vec<(String, Vec<u8>)>>>,
    /// `/move` waiting for the inventory to load: channel, crate, place.
    pending_move: Option<(String, String, String)>,
    /// Open the demo inventory once its channel is there.
    start_in_inventory: bool,
    pub stats: crate::perf::Stats,
    pub bench: Option<crate::perf::Bench>,
    seq: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(target_arch = "wasm32", target_os = "android"), allow(dead_code))]
pub enum BackendKind {
    None,
    Demo,
    Matrix,
    /// Inside another Matrix client: nothing but the inventory of its room.
    Widget,
}

impl ChatApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        crate::fonts::install(&cc.egui_ctx);
        let prefs: Prefs = cc.storage.and_then(|s| eframe::get_value(s, "prefs")).unwrap_or_default();
        let mut app = ChatApp {
            backend: None,
            backend_kind: BackendKind::None,
            store: Store { logged_out: true, ..Default::default() },
            palette: Palette::of(prefs.theme),
            server: prefs.last_server.clone().unwrap_or_else(|| HOME.into()),
            prefs,
            applied_theme: None,
            channel: None,
            drafts: HashMap::new(),
            reply_to: None,
            editing: None,
            thread: None,
            thread_draft: String::new(),
            right: None,
            search: String::new(),
            dialog: None,
            emoji: None,
            toasts: Vec::new(),
            login: LoginForm::default(),
            requested_history: HashSet::new(),
            requested_members: HashSet::new(),
            last_typing: None,
            scroll_to_bottom: true,
            jump_to: None,
            focus_composer: true,
            pending_open: None,
            registered_media: HashSet::new(),
            picked_emoji: None,
            sticker_picker: false,
            security_loaded: false,
            pending_recovery: None,
            log: std::collections::VecDeque::new(),
            pending_dialog: None,
            row_cache: RowCache::default(),
            inventory: Default::default(),
            picked_photos: Default::default(),
            pending_move: None,
            start_in_inventory: false,
            stats: Default::default(),
            bench: crate::perf::Bench::from_args(),
            seq: 0,
        };
        if app.prefs.show_members {
            app.right = Some(RightPanel::Members);
        }
        // Desktop: resume a saved Matrix session straight away, or run the demo.
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
        if std::env::args().any(|a| a == "--demo" || a == "--bench") {
            app.start_demo(&cc.egui_ctx);
            app.start_in_inventory = std::env::args().any(|a| a == "--inventory");
        } else {
            app.start_matrix(&cc.egui_ctx);
            app.send(Command::Restore);
            app.login.busy = true;
        }
        // Android has no Matrix backend compiled in, so boot straight into the demo.
        #[cfg(target_os = "android")]
        app.start_demo(&cc.egui_ctx);
        // A web page can go straight to the demo inventory:
        // <canvas id="chatcraft_canvas" data-start="inventory">
        #[cfg(target_arch = "wasm32")]
        if let Some(setup) = chatcraft_widget::setup() {
            app.prefs.theme = if setup.light { ThemeKind::Paper } else { ThemeKind::Slate };
            app.backend = chatcraft_widget::connect(Self::waker(&cc.egui_ctx));
            app.backend_kind = BackendKind::Widget;
        } else if crate::canvas().is_some_and(|c| c.get_attribute("data-start").as_deref() == Some("inventory")) {
            app.start_demo(&cc.egui_ctx);
            app.start_in_inventory = true;
        }
        app.stats.app_ready_ms = Some(crate::perf::since_start_ms());
        app
    }

    fn waker(ctx: &egui::Context) -> chatcraft_core::protocol::Waker {
        let ctx = ctx.clone();
        std::sync::Arc::new(move || ctx.request_repaint())
    }

    pub fn start_demo(&mut self, ctx: &egui::Context) {
        self.reset_view();
        self.backend = Some(chatcraft_core::demo::DemoBackend::connect(Self::waker(ctx), now_ms));
        self.backend_kind = BackendKind::Demo;
        self.send(Command::Login(LoginRequest {
            homeserver: String::new(),
            username: String::new(),
            password: String::new(),
        }));
    }

    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
    pub fn start_matrix(&mut self, ctx: &egui::Context) {
        if self.backend_kind == BackendKind::Matrix {
            return;
        }
        let dir = dirs::data_dir().unwrap_or_else(|| ".".into()).join("chatcraft");
        self.backend = Some(chatcraft_matrix::connect(Self::waker(ctx), dir));
        self.backend_kind = BackendKind::Matrix;
    }

    #[cfg(any(target_arch = "wasm32", target_os = "android"))]
    pub fn start_matrix(&mut self, _ctx: &egui::Context) {
        self.toast(true, "This build runs the offline demo. Use the desktop app to connect to Matrix.");
    }

    pub fn login(&mut self, ctx: &egui::Context) {
        self.start_matrix(ctx);
        self.login.busy = true;
        self.store.login_error = None;
        let (homeserver, username, password) =
            (self.prefs.homeserver.clone(), self.prefs.username.clone(), self.login.password.clone());
        if self.login.register {
            self.send(Command::Register(RegisterRequest { homeserver, username, password }));
        } else {
            self.send(Command::Login(LoginRequest { homeserver, username, password }));
        }
    }

    fn reset_view(&mut self) {
        self.store = Store { logged_out: true, ..Default::default() };
        self.requested_history.clear();
        self.requested_members.clear();
        self.channel = None;
        self.thread = None;
        self.reply_to = None;
        self.editing = None;
        self.security_loaded = false;
        self.inventory = Default::default();
        self.pending_move = None;
    }

    pub fn switch_account(&mut self, user_id: &str) {
        self.login.busy = true;
        self.send(Command::SwitchAccount { user_id: user_id.to_owned() });
    }

    pub fn send(&mut self, cmd: Command) {
        if let Some(b) = &self.backend {
            b.send(cmd);
        }
    }

    pub fn toast(&mut self, error: bool, text: impl Into<String>) {
        let text = text.into();
        self.log.push_back(format!("[{}] {}", if error { "err" } else { "info" }, text));
        while self.log.len() > 40 {
            self.log.pop_front();
        }
        self.toasts.push(Toast {
            error,
            text,
            until: Instant::now() + Duration::from_secs(if error { 7 } else { 4 }),
        });
    }

    /// Mute or unmute a channel. Applies optimistically so the Matrix backend
    /// (which only writes the push rule) still reflects in the UI at once.
    pub fn toggle_mute(&mut self, channel: &str) {
        let muted = self.store.channels.get(channel).map(|c| !c.muted);
        if let (Some(muted), Some(c)) = (muted, self.store.channels.get_mut(channel)) {
            c.muted = muted;
            self.send(Command::SetMuted { channel: channel.to_owned(), muted });
            self.toast(false, if muted { "Channel muted" } else { "Channel unmuted" });
        }
    }

    pub fn forward(&mut self, to: &str, message: chatcraft_core::Message) {
        self.send(Command::Forward { to: to.to_owned(), message: Box::new(message) });
        self.open_channel(to);
        self.toast(false, "Message forwarded");
    }

    pub fn vote_poll(&mut self, channel: &str, message: &str, option: usize) {
        let me = self.store.me_id().to_owned();
        if let Some(m) = self.store.timeline_mut(channel).find_mut(message)
            && let Some(p) = &mut m.poll {
                p.vote(option, &me);
            }
        self.send(Command::VotePoll { channel: channel.to_owned(), message: message.to_owned(), option });
    }

    /// Write a feedback/diagnostics report to disk and return its path.
    #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
    pub fn write_feedback(&self, message: &str) -> std::io::Result<std::path::PathBuf> {
        use std::io::Write;
        let dir = dirs::data_dir().unwrap_or_else(|| ".".into()).join("chatcraft");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("feedback-{}.txt", now_ms()));
        let mut f = std::fs::File::create(&path)?;
        writeln!(f, "{}", self.feedback_report(message))?;
        Ok(path)
    }

    /// The diagnostics text; logs are attached by default, like Phoenix.
    pub fn feedback_report(&self, message: &str) -> String {
        use std::fmt::Write;
        let mut s = String::new();
        let _ = writeln!(s, "ChatCraft {} feedback", env!("CARGO_PKG_VERSION"));
        let _ = writeln!(s, "backend: {:?}", self.backend_kind);
        let _ = writeln!(s, "homeserver: {}", self.store.homeserver);
        let _ = writeln!(s, "device: {}", self.store.device_id);
        let _ = writeln!(s, "theme: {:?}  scale: {:.2}", self.prefs.theme, self.prefs.font_scale);
        let _ = writeln!(s, "memory (RSS): {}", crate::perf::mb(crate::perf::rss_bytes()));
        let _ = writeln!(s, "frames: {}  mean: {:.2} ms  p95: {:.2} ms", self.stats.frames, self.stats.mean_ms(), self.stats.p95_ms());
        let _ = writeln!(s, "channels: {}  servers: {}", self.store.channels.len(), self.store.servers.len());
        let _ = writeln!(s, "\n--- message ---\n{message}");
        let _ = writeln!(s, "\n--- recent log (attached automatically) ---");
        for line in &self.log {
            let _ = writeln!(s, "{line}");
        }
        s
    }

    pub fn next_txn(&mut self) -> String {
        self.seq += 1;
        format!("cc{}-{}", now_ms(), self.seq)
    }

    /// Drain backend events into the store.
    pub fn pump(&mut self, ctx: &egui::Context) {
        let events = self.backend.as_mut().map(|b| b.poll()).unwrap_or_default();
        if let Some(ms) = self.backend.as_ref().and_then(|b| b.next_wake_ms) {
            ctx.request_repaint_after(Duration::from_millis(ms.max(1)));
        }
        let had_me = self.store.me.is_some();
        for ev in events {
            match &ev {
                Event::LoginFailed(_) | Event::LoggedOut => self.login.busy = false,
                Event::LoggedIn { .. } => self.login.busy = false,
                Event::Sync(SyncStatus::Connecting) if self.store.me.is_none() => self.login.busy = true,
                Event::MessageUpsert(m) if Some(&m.channel) == self.channel.as_ref() => {}
                Event::Notice(n) if n.starts_with("open:") => {
                    let id = n["open:".len()..].to_owned();
                    self.pending_open = Some(id);
                    continue;
                }
                _ => {}
            }
            if let Event::LoggedOut = ev {
                self.reset_view();
            }
            self.store.apply(ev);
        }
        for (error, text) in std::mem::take(&mut self.store.toasts) {
            self.toast(error, text);
        }
        if let Some(id) = self.pending_open.take() {
            if self.store.channels.contains_key(&id) {
                self.open_channel(&id);
            } else {
                self.pending_open = Some(id);
            }
        }
        if !had_me && self.store.me.is_some() {
            ctx.request_repaint();
        }
        self.ensure_selection();
        self.finish_move();
        if self.backend_kind == BackendKind::Widget
            && self.inventory.channel.is_none()
            && let Some(room) = self.store.channels.keys().next().cloned()
        {
            self.inventory = crate::ui::inventory::View::open(&room, String::new());
        }
        if self.start_in_inventory && self.store.channels.contains_key(chatcraft_core::demo::STORAGE) {
            self.start_in_inventory = false;
            self.open_channel(chatcraft_core::demo::STORAGE);
            self.open_inventory(chatcraft_core::demo::STORAGE, String::new());
        }

        // Keep the current channel's read state in sync.
        if let Some(c) = self.channel.clone()
            && self.inventory.channel.is_none()
            && ctx.input(|i| i.focused)
                && let Some(last) = self.store.mark_seen(&c) {
                    self.send(Command::MarkRead { channel: c, message: last });
                }

        // Theme.
        let wanted = (self.prefs.theme, self.prefs.font_scale);
        if self.applied_theme != Some(wanted) {
            crate::theme::apply(ctx, wanted.0, wanted.1);
            self.palette = Palette::of(wanted.0);
            self.applied_theme = Some(wanted);
        }

        // Expire toasts.
        let now = Instant::now();
        self.toasts.retain(|t| t.until > now);
        if let Some(next) = self.toasts.iter().map(|t| t.until).min() {
            ctx.request_repaint_after(next.saturating_duration_since(now));
        }
    }

    /// Pick a sensible server/channel when nothing valid is selected.
    fn ensure_selection(&mut self) {
        if self.store.me.is_none() {
            return;
        }
        if self.server != HOME && !self.store.servers.contains_key(&self.server) {
            self.server = HOME.into();
        }
        let valid = self.channel.as_ref().is_some_and(|c| self.store.channels.contains_key(c));
        if !valid {
            let remembered = self.prefs.last_channel.get(&self.server).cloned();
            let pick = remembered.filter(|c| self.store.channels.contains_key(c)).or_else(|| {
                self.store
                    .channels_of(&self.server)
                    .iter()
                    .find(|c| c.kind != ChannelKind::Voice && !c.invited)
                    .map(|c| c.id.clone())
            });
            match pick {
                Some(id) => self.open_channel(&id),
                None => self.channel = None,
            }
        }
    }

    pub fn open_server(&mut self, server: &str) {
        self.server = server.to_owned();
        self.prefs.last_server = Some(server.to_owned());
        self.channel = None;
        self.ensure_selection();
    }

    pub fn open_channel(&mut self, id: &str) {
        let Some(c) = self.store.channels.get(id) else { return };
        let server = c.server.clone().unwrap_or_else(|| HOME.into());
        self.server = server.clone();
        self.prefs.last_server = Some(server.clone());
        self.prefs.last_channel.insert(server, id.to_owned());
        if self.channel.as_deref() != Some(id) {
            self.stop_typing();
            self.channel = Some(id.to_owned());
            self.reply_to = None;
            self.editing = None;
            self.thread = None;
            if self.right == Some(RightPanel::Thread) {
                self.right = self.prefs.show_members.then_some(RightPanel::Members);
            }
            self.scroll_to_bottom = true;
            self.focus_composer = true;
        }
        self.load_history_if_needed(id);
        if self.right == Some(RightPanel::Members) {
            self.load_members_if_needed(id);
        }
    }

    pub fn load_history_if_needed(&mut self, id: &str) {
        let loaded = self.store.timeline(id).is_some_and(|t| t.messages.len() >= 20 || t.at_start);
        if !loaded && self.requested_history.insert(id.to_owned()) {
            self.store.timeline_mut(id).loading = true;
            self.send(Command::Paginate { channel: id.to_owned() });
        }
    }

    pub fn load_older(&mut self, id: &str) {
        let tl = self.store.timeline_mut(id);
        if tl.loading || tl.at_start {
            return;
        }
        tl.loading = true;
        self.send(Command::Paginate { channel: id.to_owned() });
    }

    pub fn load_members_if_needed(&mut self, id: &str) {
        if self.requested_members.insert(id.to_owned()) {
            self.send(Command::LoadMembers { channel: id.to_owned() });
        }
    }

    pub fn typing(&mut self, channel: &str) {
        if !self.prefs.send_typing {
            return;
        }
        let fresh = match &self.last_typing {
            Some((c, t)) => c != channel || t.elapsed() > Duration::from_secs(4),
            None => true,
        };
        if fresh {
            self.last_typing = Some((channel.to_owned(), Instant::now()));
            self.send(Command::Typing { channel: channel.to_owned(), typing: true });
        }
    }

    pub fn stop_typing(&mut self) {
        if let Some((c, _)) = self.last_typing.take() {
            self.send(Command::Typing { channel: c, typing: false });
        }
    }

    /// Handle composer submission: slash commands, edits or plain sends.
    pub fn submit(&mut self, channel: &str, text: String, thread_root: Option<String>) {
        let text = text.trim_end().to_owned();
        if text.trim().is_empty() {
            return;
        }
        self.stop_typing();
        if thread_root.is_none()
            && let Some((msg, _)) = self.editing.take() {
                self.store.apply(Event::Edited { channel: channel.into(), message: msg.clone(), body: text.clone() });
                self.send(Command::Edit { channel: channel.into(), message: msg, body: text });
                return;
            }
        let (body, kind) = match slash::parse(&text) {
            None => (text, MessageKind::Text),
            Some(Slash::Say { body, kind }) => (body, kind),
            Some(other) => {
                self.run_slash(channel, other);
                return;
            }
        };
        let reply_to = if thread_root.is_none() { self.reply_to.take() } else { None };
        let out = Outgoing { channel: channel.into(), body, kind, reply_to, thread_root, txn_id: self.next_txn() };
        self.store.local_echo(&out, now_ms());
        self.scroll_to_bottom = true;
        self.send(Command::Send(out));
    }

    fn run_slash(&mut self, channel: &str, cmd: Slash) {
        let server = self.store.channels.get(channel).and_then(|c| c.server.clone());
        let c = channel.to_owned();
        match cmd {
            Slash::Say { .. } => {}
            Slash::Join(alias) => self.send(Command::Join { alias_or_id: alias }),
            Slash::Leave => self.dialog = Some(Dialog::ConfirmLeave { channel: c }),
            Slash::Nick(n) => self.send(Command::SetDisplayName(n)),
            Slash::Topic(t) => self.send(Command::SetTopic { channel: c, topic: t }),
            Slash::Invite(u) => self.send(Command::Invite { channel: c, user: u }),
            Slash::Kick { user, reason } => self.send(Command::Kick { channel: c, user, reason }),
            Slash::Ban { user, reason } => self.send(Command::Ban { channel: c, user, reason }),
            Slash::Dm(u) => self.send(Command::OpenDm { user: u }),
            Slash::CreateChannel { name, kind } => {
                self.send(Command::CreateChannel { server, name, topic: None, kind })
            }
            Slash::Status(p) => self.send(Command::SetPresence { presence: p, status: None }),
            Slash::Inventory(query) => self.open_inventory(&c, query),
            Slash::Move { id, place } => {
                self.want_inventory(&c);
                self.pending_move = Some((c, id, place));
                self.finish_move();
            }
            Slash::Help => self.dialog = Some(Dialog::Help),
            Slash::Unknown(s) => self.toast(true, format!("Unknown command: {s}. Type /help for a list.")),
        }
    }

    /// Show the crates of a channel in the whole window.
    pub fn open_inventory(&mut self, channel: &str, query: String) {
        self.stop_typing();
        self.want_inventory(channel);
        self.inventory = crate::ui::inventory::View::open(channel, query);
    }

    fn want_inventory(&mut self, channel: &str) {
        if !matches!(self.store.inventories.get(channel), Some(InventoryState::Ready { .. })) {
            self.store.inventories.remove(channel);
            self.send(Command::InventoryOpen { channel: channel.to_owned() });
        }
    }

    /// Carry out `/move` once the inventory is there.
    fn finish_move(&mut self) {
        let Some((channel, id, place)) = self.pending_move.take() else { return };
        match self.store.inventories.get(&channel) {
            None => self.pending_move = Some((channel, id, place)),
            Some(InventoryState::Ready { inventory, .. }) => match inventory.get(&id, "name") {
                Some(name) => {
                    let text = format!("{name} ({id}) is now at {place}");
                    self.send(Command::InventoryChange { channel, changes: vec![Change::new(id, &[("place", &place), ("holder", "")])] });
                    self.toast(false, text);
                }
                None => self.toast(true, format!("There is no crate {id}")),
            },
            Some(InventoryState::Missing { .. }) => self.toast(true, "This channel has no inventory yet"),
            Some(InventoryState::Failed(e)) => {
                let text = e.clone();
                self.toast(true, text);
            }
        }
    }

    pub fn react(&mut self, channel: &str, message: &str, key: &str) {
        let me = self.store.me_id().to_owned();
        let mine = self
            .store
            .timeline(channel)
            .and_then(|t| t.find(message))
            .is_some_and(|m| m.reactions.iter().any(|r| r.key == key && r.senders.contains(&me)));
        let (c, m, k) = (channel.to_owned(), message.to_owned(), key.to_owned());
        if mine {
            self.store.apply(Event::ReactionRemoved { channel: c.clone(), message: m.clone(), key: k.clone(), sender: me });
            self.send(Command::Unreact { channel: c, message: m, key: k });
        } else {
            self.store.apply(Event::ReactionAdded { channel: c.clone(), message: m.clone(), key: k.clone(), sender: me });
            self.send(Command::React { channel: c, message: m, key: k.clone() });
            self.remember_emoji(&k);
        }
    }

    /// Emoji chosen in the picker for a text target, if any.
    pub fn take_emoji_for(&mut self, target: EmojiTarget) -> Option<String> {
        if self.picked_emoji.as_ref().is_some_and(|(t, _)| *t == target) {
            return self.picked_emoji.take().map(|(_, e)| e);
        }
        None
    }

    pub fn remember_emoji(&mut self, e: &str) {
        self.prefs.recent_emoji.retain(|x| x != e);
        self.prefs.recent_emoji.insert(0, e.to_owned());
        self.prefs.recent_emoji.truncate(16);
    }

    pub fn sync_label(&self) -> Option<(bool, String)> {
        match self.store.sync.as_ref()? {
            SyncStatus::Connecting => Some((false, "Connecting…".into())),
            SyncStatus::Syncing => Some((false, "Syncing…".into())),
            SyncStatus::Live => None,
            SyncStatus::Offline(e) => Some((true, format!("Offline: {e}"))),
        }
    }
}

impl eframe::App for ChatApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let started = web_time::Instant::now();
        self.ui_inner(ui);
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        self.stats.record(ms);
        if self.bench.is_some() {
            crate::bench::step(self, ui.ctx(), ms);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.bench.is_none() {
            eframe::set_value(storage, "prefs", &self.prefs);
        }
    }
}

impl ChatApp {
    fn ui_inner(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.pump(&ctx);
        if self.backend_kind == BackendKind::Widget && self.store.channels.is_empty() {
            crate::ui::inventory::connecting(self, ui);
        } else if self.store.me.is_none() {
            crate::ui::login::show(self, ui);
        } else {
            crate::ui::shell(self, ui);
        }
        crate::ui::toasts(self, &ctx);
        if self.dialog.is_none() {
            self.dialog = self.pending_dialog.take();
        }
    }
}
