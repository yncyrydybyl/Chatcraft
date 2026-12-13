//! Channel list for the selected server, plus the user panel at the bottom.

use egui::{Align2, Color32, Frame, Margin, RichText, Ui, vec2};

use chatcraft_core::{Channel, ChannelKind, Command, HOME, Presence};

use crate::app::{ChatApp, Dialog, SettingsTab};
use crate::ui::widgets;

pub fn show(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    header(app, ui);

    egui::Panel::bottom("user-panel")
        .exact_size(56.0)
        .show_separator_line(false)
        .frame(Frame::new().fill(p.rail.lerp_to_gamma(p.sidebar, 0.5)).inner_margin(Margin::symmetric(8, 8)))
        .show(ui, |ui| user_panel(app, ui));

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        Frame::new().inner_margin(Margin { left: 8, right: 8, top: 8, bottom: 8 }).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            if app.server == HOME {
                home_list(app, ui);
            } else {
                server_list(app, ui);
            }
        });
    });
}

fn header(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    let title = if app.server == HOME {
        "Direct messages".to_owned()
    } else {
        app.store.servers.get(&app.server).map(|s| s.name.clone()).unwrap_or_default()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), egui::Sense::click());
    if resp.hovered() && app.server != HOME {
        ui.painter().rect_filled(rect, 0, p.hover);
    }
    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], (1.0, p.rail));
    widgets::text_at(ui, rect.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, widgets::ellipsize(&title, 22), 15.0, p.strong, true);
    if app.server == HOME {
        let plus = egui::Rect::from_center_size(rect.right_center() - vec2(22.0, 0.0), vec2(24.0, 24.0));
        let r = ui.interact(plus, ui.scope_id().with("new-dm"), egui::Sense::click()).on_hover_text("New direct message");
        widgets::text_at(ui, plus.center(), Align2::CENTER_CENTER, "+", 20.0, if r.hovered() { p.strong } else { p.muted }, false);
        if r.clicked() {
            app.dialog = Some(Dialog::NewDm { user: String::new() });
        }
        return;
    }
    widgets::text_at(ui, rect.right_center() - vec2(16.0, 0.0), Align2::RIGHT_CENTER, "▼", 16.0, p.muted, false);
    let server = app.server.clone();
    egui::Popup::menu(&resp).show(|ui| {
        ui.set_min_width(200.0);
        if ui.button("➕  Create channel").clicked() {
            app.dialog = Some(Dialog::CreateChannel {
                server: Some(server.clone()),
                name: String::new(),
                topic: String::new(),
                kind: ChannelKind::Text,
            });
        }
        if ui.button("🔊  Create voice channel").clicked() {
            app.dialog = Some(Dialog::CreateChannel {
                server: Some(server.clone()),
                name: String::new(),
                topic: String::new(),
                kind: ChannelKind::Voice,
            });
        }
        if ui.button("✉  Invite people").clicked() {
            app.dialog = Some(Dialog::Invite { channel: server.clone(), user: String::new() });
        }
        if ui.button("📋  Copy server ID").clicked() {
            ui.ctx().copy_text(server.clone());
        }
        ui.separator();
        if ui.button(RichText::new("🚪  Leave server").color(p.danger)).clicked() {
            app.dialog = Some(Dialog::ConfirmLeave { channel: server.clone() });
        }
    });
}

fn home_list(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    let all: Vec<Channel> = app.store.channels_of(HOME).into_iter().cloned().collect();
    let (invites, rest): (Vec<_>, Vec<_>) = all.into_iter().partition(|c| c.invited);
    let (dms, rooms): (Vec<_>, Vec<_>) = rest.into_iter().partition(|c| c.is_dm());

    if !invites.is_empty() {
        widgets::section_header(ui, &p, &format!("Invites — {}", invites.len()), None);
        for c in &invites {
            invite_row(app, ui, c);
        }
        ui.add_space(10.0);
    }
    widgets::section_header(ui, &p, "Direct messages", None);
    if dms.is_empty() {
        ui.label(RichText::new("No conversations yet. Press + above to start one.").small().color(p.faint));
    }
    for c in &dms {
        dm_row(app, ui, c);
    }
    if !rooms.is_empty() {
        ui.add_space(10.0);
        widgets::section_header(ui, &p, "Rooms", None);
        for c in &rooms {
            channel_row(app, ui, c);
        }
    }
}

fn server_list(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    let Some(server) = app.store.servers.get(&app.server).cloned() else { return };
    let channels: Vec<Channel> = app.store.channels_of(&server.id).into_iter().cloned().collect();
    if let Some(topic) = &server.topic {
        ui.label(RichText::new(topic).small().color(p.faint));
        ui.add_space(6.0);
    }

    for c in channels.iter().filter(|c| c.invited) {
        invite_row(app, ui, c);
    }
    let known: std::collections::HashSet<&str> = server.categories.iter().map(|c| c.id.as_str()).collect();
    let loose: Vec<&Channel> = channels
        .iter()
        .filter(|c| !c.invited && c.category.as_deref().is_none_or(|cat| !known.contains(cat)))
        .collect();
    for c in loose {
        channel_row(app, ui, c);
    }
    for cat in &server.categories {
        ui.add_space(12.0);
        let collapsed = app.prefs.collapsed.contains(&cat.id);
        ui.horizontal(|ui| {
            if widgets::section_header(ui, &p, &cat.name, Some(collapsed)).clicked() {
                if collapsed {
                    app.prefs.collapsed.remove(&cat.id);
                } else {
                    app.prefs.collapsed.insert(cat.id.clone());
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let r = ui.add(egui::Label::new(RichText::new("+").size(16.0).color(p.faint)).sense(egui::Sense::click()));
                if r.on_hover_text("Create channel").clicked() {
                    app.dialog = Some(Dialog::CreateChannel {
                        server: Some(server.id.clone()),
                        name: String::new(),
                        topic: String::new(),
                        kind: ChannelKind::Text,
                    });
                }
            });
        });
        for c in channels.iter().filter(|c| !c.invited && c.category.as_deref() == Some(&cat.id)) {
            // Collapsed categories still show the selected and unread channels.
            let show = !collapsed || app.channel.as_deref() == Some(&c.id) || c.unread > 0;
            if show {
                channel_row(app, ui, c);
            }
        }
    }
}

fn channel_row(app: &mut ChatApp, ui: &mut Ui, c: &Channel) {
    let p = app.palette;
    let selected = app.channel.as_deref() == Some(&c.id);
    let (resp, rect) = widgets::row(ui, &p, 32.0, selected);
    let silenced = c.muted || app.prefs.mute_all;
    let unread = c.unread > 0 && !selected && !silenced;
    let color = if selected || unread { p.strong } else if silenced { p.faint } else { p.muted };
    if unread {
        let dot = egui::Rect::from_center_size(egui::pos2(rect.left() - 6.0, rect.center().y), vec2(4.0, 8.0));
        ui.painter().rect_filled(dot, 2, p.strong);
    }
    widgets::text_at(ui, rect.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, c.kind.glyph(), 16.0, p.faint, false);
    let mut name = widgets::ellipsize(&c.name, 22);
    if c.encrypted {
        name.push_str(" 🔒");
    }
    if c.muted {
        name.push_str(" 🔇");
    }
    widgets::text_at(ui, rect.left_center() + vec2(32.0, 0.0), Align2::LEFT_CENTER, name, 14.5, color, unread);
    if c.mentions > 0 && !selected && !silenced {
        widgets::badge(ui, &p, rect.right_center() - vec2(16.0, 0.0), c.mentions);
    }
    let resp = match &c.topic {
        Some(t) if !t.is_empty() => resp.on_hover_text(t),
        _ => resp,
    };
    if resp.clicked() {
        if c.kind == ChannelKind::Voice {
            app.toast(false, "Voice and video channels show up here, but calling is not implemented yet.");
        } else {
            app.open_channel(&c.id);
        }
    }
    channel_menu(app, &resp, c);
}

fn dm_row(app: &mut ChatApp, ui: &mut Ui, c: &Channel) {
    let p = app.palette;
    let selected = app.channel.as_deref() == Some(&c.id);
    let (resp, rect) = widgets::row(ui, &p, 44.0, selected);
    let user = c.dm_user.as_deref().and_then(|u| app.store.user(u)).cloned();
    let presence = user.as_ref().map(|u| u.presence).unwrap_or(Presence::Offline);
    let av = egui::Rect::from_min_size(rect.left_top() + vec2(8.0, 6.0), vec2(32.0, 32.0));
    let img = user.as_ref().and_then(|u| u.avatar_url.clone()).and_then(|url| widgets::media_uri(app, ui.ctx(), &url));
    widgets::paint_avatar(ui, av, &p, &c.name, c.dm_user.as_deref().unwrap_or(&c.id), img.as_deref(), Some(presence));
    let unread = c.unread > 0 && !selected;
    let color = if selected || unread { p.strong } else { p.muted };
    let name_y = if user.as_ref().is_some_and(|u| u.status_msg.is_some()) { -7.0 } else { 0.0 };
    widgets::text_at(ui, rect.left_center() + vec2(50.0, name_y), Align2::LEFT_CENTER, widgets::ellipsize(&c.name, 20), 14.5, color, unread);
    if let Some(status) = user.as_ref().and_then(|u| u.status_msg.clone()) {
        widgets::text_at(ui, rect.left_center() + vec2(50.0, 9.0), Align2::LEFT_CENTER, widgets::ellipsize(&status, 24), 11.5, p.faint, false);
    }
    if c.mentions > 0 && !selected {
        widgets::badge(ui, &p, rect.right_center() - vec2(16.0, 0.0), c.mentions);
    }
    if resp.clicked() {
        app.open_channel(&c.id);
    }
    channel_menu(app, &resp, c);
}

fn invite_row(app: &mut ChatApp, ui: &mut Ui, c: &Channel) {
    let p = app.palette;
    Frame::new().fill(p.elevated).corner_radius(8).inner_margin(8).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(format!("{} {}", c.kind.glyph(), c.name)).strong().color(p.strong));
        if let Some(t) = &c.topic {
            ui.label(RichText::new(t).small().color(p.muted));
        }
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(RichText::new("Accept").color(p.accent_text)).fill(p.accent)).clicked() {
                app.send(Command::AcceptInvite { channel: c.id.clone() });
            }
            if ui.button("Decline").clicked() {
                app.send(Command::Leave { channel: c.id.clone() });
            }
        });
    });
    ui.add_space(4.0);
}

fn channel_menu(app: &mut ChatApp, resp: &egui::Response, c: &Channel) {
    let p = app.palette;
    resp.context_menu(|ui| {
        if ui.button("Mark as read").clicked() {
            if let Some(last) = app.store.mark_seen(&c.id) {
                app.send(Command::MarkRead { channel: c.id.clone(), message: last });
            }
            ui.close();
        }
        if !c.is_dm() && ui.button("Edit channel").clicked() {
            app.dialog = Some(Dialog::EditChannel {
                channel: c.id.clone(),
                name: c.name.clone(),
                topic: c.topic.clone().unwrap_or_default(),
            });
            ui.close();
        }
        if ui.button("Invite people").clicked() {
            app.dialog = Some(Dialog::Invite { channel: c.id.clone(), user: String::new() });
            ui.close();
        }
        if ui.button(if c.muted { "Unmute channel" } else { "Mute channel" }).clicked() {
            app.toggle_mute(&c.id);
            ui.close();
        }
        if ui.button("Copy channel ID").clicked() {
            ui.ctx().copy_text(c.id.clone());
            ui.close();
        }
        ui.separator();
        let label = if c.is_dm() { "Close conversation" } else { "Leave channel" };
        if ui.button(RichText::new(label).color(p.danger)).clicked() {
            app.dialog = Some(Dialog::ConfirmLeave { channel: c.id.clone() });
            ui.close();
        }
    });
}

fn user_panel(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    let Some(me) = app.store.me.clone() else { return };
    ui.horizontal_centered(|ui| {
        let resp = widgets::avatar(app, ui, 36.0, me.name(), &me.id, me.avatar_url.as_deref(), Some(me.presence));
        let resp = resp.on_hover_text("Set status");
        egui::Popup::menu(&resp).show(|ui| {
            for pr in [Presence::Online, Presence::Idle, Presence::DoNotDisturb, Presence::Offline] {
                ui.horizontal(|ui| {
                    widgets::presence_dot(ui, &p, pr);
                    let label = if pr == Presence::Offline { "Invisible" } else { pr.label() };
                    if ui.selectable_label(me.presence == pr, label).clicked() {
                        app.send(Command::SetPresence { presence: pr, status: me.status_msg.clone() });
                        ui.close();
                    }
                });
            }
        });
        let name_resp = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(2.0);
            ui.label(RichText::new(format!("{} ▼", widgets::ellipsize(me.name(), 14))).strong().color(p.strong));
            let sub = match (&app.sync_label(), &me.status_msg) {
                (Some((true, s)), _) => RichText::new(widgets::ellipsize(s, 22)).small().color(p.danger),
                (Some((false, s)), _) => RichText::new(s).small().color(p.idle),
                (None, Some(s)) => RichText::new(widgets::ellipsize(s, 22)).small().color(p.faint),
                (None, None) => RichText::new(widgets::ellipsize(&me.id, 22)).small().color(p.faint),
            };
            ui.label(sub);
        });
        let name_resp = ui.interact(name_resp.response.rect, ui.scope_id().with("account-menu"), egui::Sense::click())
            .on_hover_text("Switch account");
        egui::Popup::menu(&name_resp).show(|ui| account_menu(app, ui, &me.id));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::icon_button(ui, &p, "⚙", "User settings", false).clicked() {
                app.dialog = Some(Dialog::Settings {
                    tab: SettingsTab::Account,
                    display_name: me.display_name.clone(),
                    status: me.status_msg.clone().unwrap_or_default(),
                });
            }
        });
    });
    let _ = Color32::TRANSPARENT;
}

/// Account switcher: every saved account, plus add / log out.
fn account_menu(app: &mut ChatApp, ui: &mut Ui, me: &str) {
    let p = app.palette;
    ui.set_min_width(240.0);
    ui.label(RichText::new("ACCOUNTS").size(11.0).strong().color(p.faint));
    for acc in app.store.accounts.clone() {
        let active = acc.user_id == me;
        let name = acc.display_name.clone().unwrap_or_else(|| chatcraft_core::localpart(&acc.user_id).to_owned());
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(28.0, 28.0), egui::Sense::hover());
            widgets::paint_avatar(ui, rect, &p, &name, &acc.user_id, None, None);
            let label = RichText::new(format!("{name}\n{}", acc.user_id)).color(if active { p.strong } else { p.text });
            if ui.selectable_label(active, label).clicked() && !active {
                app.switch_account(&acc.user_id);
                ui.close();
            }
            if active {
                ui.label(RichText::new("✔").color(p.online));
            }
        });
    }
    ui.separator();
    if ui.button("➕  Add an account").clicked() {
        app.send(Command::AddAccount);
        ui.close();
    }
    if ui.button(RichText::new("🚪  Log out of this account").color(p.danger)).clicked() {
        app.dialog = Some(Dialog::ConfirmLogout);
        ui.close();
    }
}
