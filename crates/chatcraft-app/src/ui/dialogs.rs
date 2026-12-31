//! Modal dialogs: create/join, settings, quick switcher, profiles, help.

use egui::{Key, RichText, TextEdit, Ui, vec2};

use chatcraft_core::{ChannelKind, Command, Presence, Role, slash};

use crate::app::{BackendKind, ChatApp, Dialog, SettingsTab};
use crate::theme::ThemeKind;
use crate::ui::widgets;

enum Outcome {
    Keep(Dialog),
    Close,
}

pub fn show(app: &mut ChatApp, ctx: &egui::Context) {
    let Some(dialog) = app.dialog.take() else { return };
    let modal = egui::Modal::new(egui::Id::unique("dialog")).show(ctx, |ui| {
        ui.set_width(match dialog {
            Dialog::Settings { .. } => 560.0,
            Dialog::Help => 520.0,
            _ => 420.0,
        });
        body(app, ui, dialog)
    });
    let close_requested = modal.should_close();
    match modal.inner {
        Outcome::Keep(d) if !close_requested => app.dialog = Some(d),
        _ => {}
    }
}

fn title(ui: &mut Ui, app: &ChatApp, text: &str, sub: &str) {
    ui.label(RichText::new(text).size(20.0).strong().color(app.palette.strong));
    if !sub.is_empty() {
        ui.label(RichText::new(sub).color(app.palette.muted));
    }
    ui.add_space(10.0);
}

/// Primary + cancel buttons; returns (primary clicked, cancel clicked).
fn buttons(ui: &mut Ui, app: &ChatApp, label: &str, enabled: bool) -> (bool, bool) {
    let p = app.palette;
    ui.add_space(12.0);
    let mut out = (false, false);
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let primary = egui::Button::new(RichText::new(label).strong().color(p.accent_text)).fill(p.accent).min_size(vec2(96.0, 32.0));
        out.0 = ui.add_enabled(enabled, primary).clicked() || (enabled && ui.input(|i| i.key_pressed(Key::Enter)));
        out.1 = ui.add(egui::Button::new("Cancel").frame(false)).clicked();
    });
    out
}

fn field(ui: &mut Ui, app: &ChatApp, label: &str) {
    ui.label(RichText::new(label).size(11.5).strong().color(app.palette.faint));
}

fn body(app: &mut ChatApp, ui: &mut Ui, dialog: Dialog) -> Outcome {
    let p = app.palette;
    match dialog {
        Dialog::CreateServer { mut name } => {
            title(ui, app, "Create a server", "A server is a Matrix space: a home for channels.");
            field(ui, app, "SERVER NAME");
            ui.add(TextEdit::singleline(&mut name).hint_text("My cool server").desired_width(f32::INFINITY)).request_focus();
            let (ok, cancel) = buttons(ui, app, "Create", !name.trim().is_empty());
            if ok {
                app.send(Command::CreateServer { name: name.trim().to_owned() });
                return Outcome::Close;
            }
            if cancel {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::CreateServer { name })
        }
        Dialog::JoinServer { mut alias } => {
            title(ui, app, "Join a server or channel", "Enter a room alias, room ID or matrix.to link.");
            field(ui, app, "ADDRESS");
            ui.add(TextEdit::singleline(&mut alias).hint_text("#rust:matrix.org").desired_width(f32::INFINITY)).request_focus();
            let target = normalize_alias(&alias);
            let (ok, cancel) = buttons(ui, app, "Join", target.is_some());
            if ok {
                app.send(Command::Join { alias_or_id: target.unwrap() });
                return Outcome::Close;
            }
            if cancel {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::JoinServer { alias })
        }
        Dialog::CreateChannel { server, mut name, mut topic, mut kind } => {
            title(ui, app, "Create channel", "");
            field(ui, app, "CHANNEL TYPE");
            ui.horizontal(|ui| {
                ui.selectable_value(&mut kind, ChannelKind::Text, "# Text");
                ui.selectable_value(&mut kind, ChannelKind::Announcement, "📢 Announcement");
                ui.selectable_value(&mut kind, ChannelKind::Voice, "🔊 Voice");
            });
            ui.add_space(6.0);
            field(ui, app, "CHANNEL NAME");
            ui.add(TextEdit::singleline(&mut name).hint_text("new-channel").desired_width(f32::INFINITY)).request_focus();
            ui.add_space(6.0);
            field(ui, app, "TOPIC (OPTIONAL)");
            ui.add(TextEdit::singleline(&mut topic).desired_width(f32::INFINITY));
            let slug = chatcraft_core::demo::slug(&name);
            let (ok, cancel) = buttons(ui, app, "Create channel", !slug.is_empty());
            if ok {
                let name = if kind == ChannelKind::Voice { name.trim().to_owned() } else { slug };
                app.send(Command::CreateChannel { server, name, topic: (!topic.trim().is_empty()).then_some(topic), kind });
                return Outcome::Close;
            }
            if cancel {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::CreateChannel { server, name, topic, kind })
        }
        Dialog::NewDm { mut user } => {
            title(ui, app, "New direct message", "Start a private, encrypted conversation.");
            field(ui, app, "MATRIX ID");
            ui.add(TextEdit::singleline(&mut user).hint_text("@someone:example.org").desired_width(f32::INFINITY)).request_focus();
            let known: Vec<(String, String)> = app
                .store
                .users
                .values()
                .filter(|u| u.id != app.store.me_id() && !user.is_empty() && (u.id.contains(&user) || u.name().to_lowercase().contains(&user.to_lowercase())))
                .take(5)
                .map(|u| (u.id.clone(), u.name().to_owned()))
                .collect();
            for (id, name) in known {
                if ui.selectable_label(false, format!("{name}  ·  {id}")).clicked() {
                    user = id;
                }
            }
            let valid = user.starts_with('@') && user.contains(':');
            let (ok, cancel) = buttons(ui, app, "Start", valid);
            if ok {
                app.send(Command::OpenDm { user: user.trim().to_owned() });
                return Outcome::Close;
            }
            if cancel {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::NewDm { user })
        }
        Dialog::EditChannel { channel, mut name, mut topic } => {
            title(ui, app, "Edit channel", "");
            field(ui, app, "NAME");
            ui.add(TextEdit::singleline(&mut name).desired_width(f32::INFINITY));
            field(ui, app, "TOPIC");
            ui.add(TextEdit::multiline(&mut topic).desired_rows(3).desired_width(f32::INFINITY));
            let (ok, cancel) = buttons(ui, app, "Save", !name.trim().is_empty());
            if ok {
                let current = app.store.channels.get(&channel).cloned();
                if current.as_ref().is_some_and(|c| c.name != name) {
                    app.send(Command::RenameChannel { channel: channel.clone(), name });
                }
                if current.as_ref().is_some_and(|c| c.topic.as_deref().unwrap_or("") != topic) {
                    app.send(Command::SetTopic { channel, topic });
                }
                return Outcome::Close;
            }
            if cancel {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::EditChannel { channel, name, topic })
        }
        Dialog::Invite { channel, mut user } => {
            let name = app.store.channels.get(&channel).map(|c| c.name.clone())
                .or_else(|| app.store.servers.get(&channel).map(|s| s.name.clone())).unwrap_or_default();
            title(ui, app, &format!("Invite to {name}"), "");
            field(ui, app, "MATRIX ID");
            ui.add(TextEdit::singleline(&mut user).hint_text("@friend:example.org").desired_width(f32::INFINITY)).request_focus();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Or share a link:").small().color(p.faint));
                if ui.small_button("Copy matrix.to link").clicked() {
                    ui.ctx().copy_text(format!("https://matrix.to/#/{channel}"));
                }
            });
            let (ok, cancel) = buttons(ui, app, "Invite", user.starts_with('@') && user.contains(':'));
            if ok {
                app.send(Command::Invite { channel, user: user.trim().to_owned() });
                return Outcome::Close;
            }
            if cancel {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::Invite { channel, user })
        }
        Dialog::Upload { channel, mut path } => {
            title(ui, app, "Upload a file", "Tip: you can also drag & drop files onto the window.");
            field(ui, app, "FILE PATH");
            ui.add(TextEdit::singleline(&mut path).hint_text("/home/me/picture.png").desired_width(f32::INFINITY)).request_focus();
            let (ok, cancel) = buttons(ui, app, "Upload", !path.trim().is_empty());
            if ok {
                app.send(Command::Upload { channel, path: path.trim().to_owned() });
                app.toast(false, "Uploading…");
                return Outcome::Close;
            }
            if cancel {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::Upload { channel, path })
        }
        Dialog::ConfirmLeave { channel } => {
            let name = app.store.channels.get(&channel).map(|c| c.name.clone())
                .or_else(|| app.store.servers.get(&channel).map(|s| s.name.clone())).unwrap_or_default();
            title(ui, app, &format!("Leave {name}?"), "You can rejoin later if it's public or you're invited again.");
            let (ok, cancel) = buttons(ui, app, "Leave", true);
            if ok {
                app.send(Command::Leave { channel });
                return Outcome::Close;
            }
            if cancel {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::ConfirmLeave { channel })
        }
        Dialog::ConfirmLogout => {
            title(ui, app, "Log out of this account?", "Other signed-in accounts stay signed in. Encryption keys for this device are kept in the local store.");
            let (ok, cancel) = buttons(ui, app, "Log out", true);
            if ok {
                app.send(Command::Logout);
                return Outcome::Close;
            }
            if cancel {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::ConfirmLogout)
        }
        Dialog::QuickSwitch { mut query, mut selected } => {
            title(ui, app, "Jump to a conversation", "");
            let r = ui.add(TextEdit::singleline(&mut query).hint_text("Where would you like to go?").desired_width(f32::INFINITY));
            r.request_focus();
            let hits: Vec<(String, String, String)> = app
                .store
                .quick_switch(&query)
                .into_iter()
                .map(|c| {
                    let server = c.server.as_ref().and_then(|s| app.store.servers.get(s)).map(|s| s.name.clone()).unwrap_or_else(|| "Home".into());
                    (c.id.clone(), format!("{} {}", c.kind.glyph(), c.name), server)
                })
                .collect();
            let (down, up, enter) = ui.input_mut(|i| {
                (i.consume_key(egui::Modifiers::NONE, Key::ArrowDown), i.consume_key(egui::Modifiers::NONE, Key::ArrowUp), i.key_pressed(Key::Enter))
            });
            if down {
                selected = (selected + 1).min(hits.len().saturating_sub(1));
            }
            if up {
                selected = selected.saturating_sub(1);
            }
            if r.changed() {
                selected = 0;
            }
            let mut go = None;
            for (i, (id, label, server)) in hits.iter().enumerate() {
                ui.horizontal(|ui| {
                    if ui.selectable_label(i == selected, RichText::new(label).strong()).clicked() {
                        go = Some(id.clone());
                    }
                    ui.label(RichText::new(server).small().color(p.faint));
                });
            }
            if enter {
                go = hits.get(selected).map(|h| h.0.clone());
            }
            ui.add_space(6.0);
            ui.label(RichText::new("↑↓ to navigate · Enter to open · Esc to close").small().color(p.faint));
            if let Some(id) = go {
                app.open_channel(&id);
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::QuickSwitch { query, selected })
        }
        Dialog::Profile { user } => {
            let u = app.store.user(&user).cloned();
            let name = app.store.display_name(&user).to_owned();
            let presence = u.as_ref().map(|u| u.presence).unwrap_or(Presence::Offline);
            ui.horizontal(|ui| {
                widgets::avatar(app, ui, 72.0, &name, &user, u.as_ref().and_then(|u| u.avatar_url.as_deref()), Some(presence));
                ui.vertical(|ui| {
                    ui.label(RichText::new(&name).size(20.0).strong().color(p.strong));
                    ui.label(RichText::new(&user).color(p.muted));
                    ui.label(RichText::new(presence.label()).small().color(p.presence(presence)));
                    if let Some(s) = u.as_ref().and_then(|u| u.status_msg.clone()) {
                        ui.label(RichText::new(s).italics().color(p.text));
                    }
                });
            });
            ui.add_space(12.0);
            let me = app.store.me_id() == user;
            let channel = app.channel.clone();
            let my_role = channel.as_ref().and_then(|c| app.store.members.get(c)).and_then(|m| m.iter().find(|m| m.user_id == app.store.me_id())).map(|m| m.role);
            let mut close = false;
            ui.horizontal(|ui| {
                if !me && ui.button("💬 Message").clicked() {
                    app.send(Command::OpenDm { user: user.clone() });
                    close = true;
                }
                if !me && ui.button("@ Mention").clicked() {
                    if let Some(c) = &channel {
                        let d = app.drafts.entry(c.clone()).or_default();
                        d.push_str(&format!("{user} "));
                        app.focus_composer = true;
                    }
                    close = true;
                }
                if ui.button("📋 Copy ID").clicked() {
                    ui.ctx().copy_text(user.clone());
                }
            });
            if !me && my_role == Some(Role::Admin)
                && let Some(c) = &channel {
                    let target_role = app.store.members.get(c).and_then(|m| m.iter().find(|m| m.user_id == user)).map(|m| m.role).unwrap_or(Role::Member);
                    ui.add_space(8.0);
                    field(ui, app, "ROLE");
                    ui.horizontal(|ui| {
                        for (role, level, label) in [(Role::Member, 0i64, "Member"), (Role::Moderator, 50, "Moderator"), (Role::Admin, 100, "Admin")] {
                            if ui.selectable_label(target_role == role, label).clicked() && target_role != role {
                                app.send(Command::SetPowerLevel { channel: c.clone(), user: user.clone(), level });
                            }
                        }
                    });
                }
            if !me && my_role.is_some_and(|r| r != Role::Member)
                && let Some(c) = &channel {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button(RichText::new("Kick").color(p.danger)).clicked() {
                            app.send(Command::Kick { channel: c.clone(), user: user.clone(), reason: None });
                            close = true;
                        }
                        if ui.button(RichText::new("Ban").color(p.danger)).clicked() {
                            app.send(Command::Ban { channel: c.clone(), user: user.clone(), reason: None });
                            close = true;
                        }
                    });
                }
            if close {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::Profile { user })
        }
        Dialog::Help => {
            title(ui, app, "Help & shortcuts", "");
            egui::Grid::new("keys").num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
                for (k, v) in [
                    ("Ctrl/⌘ + K", "Quick switcher"),
                    ("Alt + ↑ / ↓", "Previous / next channel"),
                    ("Enter", "Send message"),
                    ("Shift + Enter", "New line"),
                    ("↑ in empty composer", "Edit your last message"),
                    ("Tab", "Complete command, @mention or :emoji:"),
                    ("Esc", "Cancel reply / edit, close dialogs"),
                ] {
                    ui.label(RichText::new(k).monospace().color(p.accent));
                    ui.label(v);
                    ui.end_row();
                }
            });
            ui.add_space(10.0);
            ui.label(RichText::new("SLASH COMMANDS").size(11.5).strong().color(p.faint));
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                egui::Grid::new("slash").num_columns(2).spacing([16.0, 4.0]).show(ui, |ui| {
                    for c in slash::COMMANDS {
                        ui.label(RichText::new(format!("/{} {}", c.name, c.args)).monospace().color(p.teal));
                        ui.label(c.help);
                        ui.end_row();
                    }
                });
            });
            ui.add_space(8.0);
            ui.label(RichText::new("Formatting: **bold**  *italic*  ~~strike~~  `code`  ```blocks```  > quote  ||spoiler||").small().color(p.muted));
            if buttons(ui, app, "Got it", true).0 {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::Help)
        }
        Dialog::Forward { message, mut query } => {
            title(ui, app, "Forward message", "Pick a channel to re-post this into.");
            let preview: String = {
                let b = if message.body.is_empty() {
                    message.attachment.as_ref().map(|a| format!("[{}]", a.name())).unwrap_or_else(|| "(poll)".into())
                } else {
                    message.body.clone()
                };
                b.chars().take(120).collect()
            };
            ui.label(RichText::new(preview).italics().color(p.muted));
            ui.add_space(8.0);
            let r = ui.add(TextEdit::singleline(&mut query).hint_text("Search channels…").desired_width(f32::INFINITY));
            r.request_focus();
            let hits: Vec<(String, String, String)> = app
                .store
                .quick_switch(&query)
                .into_iter()
                .filter(|c| !c.invited && c.kind != ChannelKind::Voice)
                .take(8)
                .map(|c| {
                    let server = c.server.as_ref().and_then(|s| app.store.servers.get(s)).map(|s| s.name.clone()).unwrap_or_else(|| "Home".into());
                    (c.id.clone(), format!("{} {}", c.kind.glyph(), c.name), server)
                })
                .collect();
            let mut go = None;
            egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                for (id, label, server) in &hits {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(false, RichText::new(label).strong()).clicked() {
                            go = Some(id.clone());
                        }
                        ui.label(RichText::new(server).small().color(p.faint));
                    });
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                return Outcome::Close;
            }
            if let Some(id) = go {
                app.forward(&id, (*message).clone());
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::Forward { message, query })
        }
        Dialog::Poll { channel, thread_root, mut question, mut options } => {
            title(ui, app, "Create a poll", "Up to six options. People pick one.");
            field(ui, app, "QUESTION");
            ui.add(TextEdit::singleline(&mut question).hint_text("What should we do?").desired_width(f32::INFINITY)).request_focus();
            ui.add_space(6.0);
            field(ui, app, "OPTIONS");
            let mut remove = None;
            for i in 0..options.len() {
                ui.horizontal(|ui| {
                    ui.add(TextEdit::singleline(&mut options[i]).hint_text(format!("Option {}", i + 1)).desired_width(ui.available_width() - 34.0));
                    if options.len() > 2 && ui.add(egui::Button::new("×").frame(false)).clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some(i) = remove {
                options.remove(i);
            }
            if options.len() < 6 && ui.add(egui::Button::new("+ Add option").frame(false)).clicked() {
                options.push(String::new());
            }
            let filled: Vec<String> = options.iter().map(|o| o.trim().to_owned()).filter(|o| !o.is_empty()).collect();
            let valid = !question.trim().is_empty() && filled.len() >= 2;
            let (ok, cancel) = buttons(ui, app, "Create poll", valid);
            if ok {
                app.send(Command::CreatePoll { channel, question: question.trim().to_owned(), options: filled, thread_root });
                app.scroll_to_bottom = true;
                return Outcome::Close;
            }
            if cancel {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::Poll { channel, thread_root, question, options })
        }
        Dialog::Feedback { mut text } => {
            title(ui, app, "Send feedback", "Your recent logs are attached automatically, like a bug report.");
            ui.add(TextEdit::multiline(&mut text).hint_text("What happened? What did you expect?").desired_rows(4).desired_width(f32::INFINITY)).request_focus();
            ui.add_space(6.0);
            ui.collapsing("What gets attached", |ui| {
                ui.label(RichText::new(app.feedback_report(if text.trim().is_empty() { "(your message)" } else { text.trim() })).monospace().small().color(p.muted));
            });
            let (ok, cancel) = buttons(ui, app, "Save report", !text.trim().is_empty());
            if ok {
                #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
                match app.write_feedback(text.trim()) {
                    Ok(path) => {
                        ui.ctx().copy_text(path.display().to_string());
                        app.toast(false, format!("Saved feedback to {} (path copied)", path.display()));
                    }
                    Err(e) => app.toast(true, format!("Could not save feedback: {e}")),
                }
                #[cfg(any(target_arch = "wasm32", target_os = "android"))]
                {
                    ui.ctx().copy_text(app.feedback_report(text.trim()));
                    app.toast(false, "Feedback report copied to clipboard");
                }
                return Outcome::Close;
            }
            if cancel {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::Feedback { text })
        }
        Dialog::Settings { mut tab, mut display_name, mut status } => {
            let mut close = false;
            ui.horizontal(|ui| {
                ui.label(RichText::new("Settings").size(20.0).strong().color(p.strong));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close = widgets::icon_button(ui, &p, "×", "Close", false).clicked();
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for (t, l) in [(SettingsTab::Account, "My account"), (SettingsTab::Appearance, "Appearance"), (SettingsTab::Chat, "Chat"), (SettingsTab::Notifications, "Notifications"), (SettingsTab::Security, "Security"), (SettingsTab::Performance, "Performance"), (SettingsTab::About, "About")] {
                    ui.selectable_value(&mut tab, t, l);
                }
            });
            ui.separator();
            ui.add_space(6.0);
            match tab {
                SettingsTab::Account => account_tab(app, ui, &mut display_name, &mut status, &mut close),
                SettingsTab::Appearance => {
                    field(ui, app, "THEME");
                    ui.horizontal(|ui| {
                        for t in ThemeKind::ALL {
                            ui.selectable_value(&mut app.prefs.theme, t, t.label());
                        }
                    });
                    ui.add_space(8.0);
                    field(ui, app, "ZOOM");
                    ui.add(egui::Slider::new(&mut app.prefs.font_scale, 0.75..=1.6).step_by(0.05));
                    ui.add_space(8.0);
                    ui.checkbox(&mut app.prefs.compact, "Compact message layout (no avatars)");
                }
                SettingsTab::Chat => {
                    ui.checkbox(&mut app.prefs.show_join_leave, "Show join / leave / rename events");
                    ui.checkbox(&mut app.prefs.send_typing, "Let others see when I'm typing");
                    ui.checkbox(&mut app.prefs.show_members, "Open the member list by default");
                    ui.add_space(8.0);
                    if ui.button("Clear recent emoji").clicked() {
                        app.prefs.recent_emoji.clear();
                    }
                }
                SettingsTab::Notifications => notifications_tab(app, ui),
                SettingsTab::Security => security_tab(app, ui),
                SettingsTab::Performance => performance_tab(app, ui),
                SettingsTab::About => {
                    ui.label(RichText::new(format!("ChatCraft {}", env!("CARGO_PKG_VERSION"))).strong().color(p.strong));
                    ui.label("A native Rust community chat client built on the Matrix protocol.");
                    ui.label("UI: egui/eframe · Protocol: matrix-rust-sdk · License: MIT OR Apache-2.0");
                    ui.add_space(6.0);
                    let backend = match app.backend_kind {
                        BackendKind::Matrix => "Matrix (matrix-sdk, SQLite store, E2EE)",
                        BackendKind::Demo => "Offline demo",
                        BackendKind::Widget => "Widget in another Matrix client",
                        BackendKind::None => "None",
                    };
                    ui.label(RichText::new(format!("Backend: {backend}")).color(p.muted));
                    ui.add_space(10.0);
                    if ui.button("🛟  Send feedback / export logs").clicked() {
                        app.pending_dialog = Some(Dialog::Feedback { text: String::new() });
                        close = true;
                    }
                }
            }
            if close {
                return Outcome::Close;
            }
            Outcome::Keep(Dialog::Settings { tab, display_name, status })
        }
    }
}

fn account_tab(app: &mut ChatApp, ui: &mut Ui, display_name: &mut String, status: &mut String, close: &mut bool) {
    let p = app.palette;
    let Some(me) = app.store.me.clone() else { return };
    ui.horizontal(|ui| {
        widgets::avatar(app, ui, 64.0, me.name(), &me.id, me.avatar_url.as_deref(), Some(me.presence));
        ui.vertical(|ui| {
            ui.label(RichText::new(me.name()).size(18.0).strong().color(p.strong));
            ui.label(RichText::new(&me.id).color(p.muted));
        });
    });
    ui.add_space(10.0);
    field(ui, app, "DISPLAY NAME");
    ui.horizontal(|ui| {
        ui.add(TextEdit::singleline(display_name).desired_width(280.0));
        if ui.add_enabled(!display_name.trim().is_empty() && display_name != &me.display_name, egui::Button::new("Save")).clicked() {
            app.send(Command::SetDisplayName(display_name.trim().to_owned()));
        }
    });
    field(ui, app, "STATUS MESSAGE");
    ui.horizontal(|ui| {
        ui.add(TextEdit::singleline(status).hint_text("What are you up to?").desired_width(280.0));
        if ui.button("Set").clicked() {
            app.send(Command::SetPresence { presence: me.presence, status: (!status.trim().is_empty()).then(|| status.trim().to_owned()) });
        }
    });
    ui.add_space(10.0);
    egui::Grid::new("session").num_columns(2).spacing([16.0, 4.0]).show(ui, |ui| {
        ui.label(RichText::new("Homeserver").color(p.faint));
        ui.label(&app.store.homeserver);
        ui.end_row();
        ui.label(RichText::new("Device ID").color(p.faint));
        ui.label(RichText::new(&app.store.device_id).monospace());
        ui.end_row();
    });
    ui.add_space(12.0);
    if ui.button(RichText::new("Log out").color(p.danger)).clicked() {
        app.dialog = None;
        *close = true;
        // Re-open as a confirmation on the next frame.
        app.pending_dialog = Some(Dialog::ConfirmLogout);
    }
}

fn notifications_tab(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    ui.checkbox(&mut app.prefs.mute_all, "Do not disturb — hide every notification badge");
    ui.label(RichText::new("Unread counts still update; only the red badges are hidden.").small().color(p.faint));
    ui.add_space(12.0);
    field(ui, app, "MUTED CHANNELS");
    let muted: Vec<(String, String)> = {
        let mut v: Vec<(String, String)> = app.store.channels.values().filter(|c| c.muted).map(|c| (c.id.clone(), c.name.clone())).collect();
        v.sort_by(|a, b| a.1.cmp(&b.1));
        v
    };
    if muted.is_empty() {
        ui.label(RichText::new("No muted channels. Right-click a channel to mute it.").color(p.muted));
    } else {
        for (id, name) in muted {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("# {name}")).color(p.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Unmute").clicked() {
                        app.toggle_mute(&id);
                    }
                });
            });
        }
    }
}

fn security_tab(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    if !app.security_loaded {
        app.security_loaded = true;
        app.send(Command::ListDevices);
    }
    let (enabled, verified) = app.store.recovery.unwrap_or((false, false));
    field(ui, app, "KEY BACKUP & VERIFICATION");
    let (dot, label, color) = if verified {
        ("●", "This session is verified. Encrypted history is recoverable.", p.online)
    } else if enabled {
        ("●", "Key backup exists. Verify this session to read old messages.", p.idle)
    } else {
        ("●", "No key backup yet. Set one up so you never lose encrypted history.", p.danger)
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(dot).color(color));
        ui.label(RichText::new(label).color(p.text));
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if !enabled && ui.add(egui::Button::new(RichText::new("Set up recovery").strong().color(p.accent_text)).fill(p.accent)).clicked() {
            app.send(Command::SetupRecovery);
        }
        if ui.button(if enabled { "Enter recovery key" } else { "I have a recovery key" }).clicked() {
            app.pending_recovery = Some(String::new());
        }
    });
    // A freshly minted recovery key, shown once.
    if let Some(key) = app.store.recovery_key.clone() {
        ui.add_space(8.0);
        egui::Frame::new().fill(p.elevated).corner_radius(8).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.label(RichText::new("Your recovery key — write it down now, it won't be shown again:").small().color(p.idle));
            ui.horizontal(|ui| {
                ui.label(RichText::new(&key).monospace().color(p.strong));
                if ui.small_button("Copy").clicked() {
                    ui.ctx().copy_text(key.clone());
                }
            });
            if ui.small_button("I saved it").clicked() {
                app.store.recovery_key = None;
            }
        });
    }
    // Inline recovery-key entry.
    if let Some(mut entry) = app.pending_recovery.take() {
        ui.add_space(8.0);
        let r = ui.add(TextEdit::singleline(&mut entry).hint_text("abcd efgh … (48 chars)").desired_width(f32::INFINITY));
        r.request_focus();
        ui.horizontal(|ui| {
            if ui.button("Verify").clicked() && entry.trim().len() >= 12 {
                app.send(Command::RecoverWithKey { key: entry.trim().to_owned() });
            } else {
                app.pending_recovery = Some(entry);
            }
        });
    }

    ui.add_space(14.0);
    field(ui, app, "YOUR SESSIONS");
    let devices = app.store.devices.clone();
    if devices.is_empty() {
        ui.label(RichText::new("Loading sessions…").color(p.muted));
    }
    for d in devices {
        ui.horizontal(|ui| {
            let (mark, mc) = if d.verified { ("✔", p.online) } else { ("•", p.muted) };
            ui.label(RichText::new(mark).color(mc));
            ui.vertical(|ui| {
                let name = d.display_name.clone().unwrap_or_else(|| d.device_id.clone());
                let suffix = if d.is_current { "  (this device)" } else { "" };
                ui.label(RichText::new(format!("{name}{suffix}")).strong().color(p.strong));
                ui.label(RichText::new(&d.device_id).monospace().small().color(p.faint));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !d.verified && !d.is_current && ui.small_button("Verify").clicked() {
                    app.send(Command::VerifyDevice { device: d.device_id.clone() });
                }
            });
        });
    }
}

/// Accept `#alias:server`, `!id:server` or a matrix.to link.
pub fn normalize_alias(input: &str) -> Option<String> {
    let s = input.trim();
    let s = s.strip_prefix("https://matrix.to/#/").unwrap_or(s);
    let s = s.split('?').next().unwrap_or(s);
    let ok = (s.starts_with('#') || s.starts_with('!')) && s.contains(':') && !s.contains(' ');
    ok.then(|| s.to_owned())
}

/// Live resource usage, in the spirit of a lean native client.
fn performance_tab(app: &mut ChatApp, ui: &mut Ui) {
    use crate::perf;
    let p = app.palette;
    let loaded: usize = app.store.timelines.values().map(|t| t.messages.len()).sum();
    egui::Grid::new("perf").num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
        let mut row = |k: &str, v: String| {
            ui.label(RichText::new(k).color(p.faint));
            ui.label(RichText::new(v).monospace().color(p.strong));
            ui.end_row();
        };
        row("Memory (RSS)", perf::mb(perf::rss_bytes()));
        row("Peak memory", perf::mb(perf::peak_rss_bytes()));
        row("Startup to first frame", app.stats.first_frame_ms.map(|m| format!("{m:.0} ms")).unwrap_or_default());
        row("UI time per frame (mean)", format!("{:.2} ms", app.stats.mean_ms()));
        row("UI time per frame (p95)", format!("{:.2} ms", app.stats.p95_ms()));
        row("Frames drawn", app.stats.frames.to_string());
        row("Messages in memory", loaded.to_string());
        row("Channels", app.store.channels.len().to_string());
    });
    ui.add_space(8.0);
    ui.label(
        RichText::new(
            "ChatCraft only repaints when something changes, and only lays out the messages on screen. \
             Run `chatcraft --bench 5000` for a scripted measurement.",
        )
        .small()
        .color(p.faint),
    );
    // Keep the numbers fresh while this tab is open.
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
}
