//! One message row: avatar, header, body, attachments, reactions, actions.

use chrono_lite::*;
use egui::{Align2, Color32, CornerRadius, Frame, Margin, RichText, Sense, Ui, UiBuilder, vec2};

use chatcraft_core::{Attachment, Message, MessageKind, Role, SendState};

use crate::app::{ChatApp, Dialog, EmojiTarget, RightPanel};
use crate::ui::{markdown, widgets};

/// Should `msg` be drawn as a continuation of `prev` (no avatar/name)?
pub fn continues(prev: Option<&Message>, msg: &Message) -> bool {
    prev.is_some_and(|p| {
        p.sender == msg.sender
            && p.kind != MessageKind::System
            && msg.kind != MessageKind::System
            && msg.reply_to.is_none()
            && msg.timestamp.saturating_sub(p.timestamp) < 7 * 60 * 1000
            && same_day(p.timestamp, msg.timestamp)
    })
}

pub struct RowOpts {
    pub in_thread: bool,
    pub highlight: bool,
}

pub fn show(app: &mut ChatApp, ui: &mut Ui, channel: &str, msg: &Message, prev: Option<&Message>, opts: RowOpts) -> egui::Response {
    let p = app.palette;
    if msg.kind == MessageKind::System {
        return system_row(app, ui, msg);
    }
    let compact = app.prefs.compact;
    let cont = continues(prev, msg);
    let me = app.store.me_id().to_owned();
    let mentioned = msg.sender != me && app.store.me.as_ref().is_some_and(|u| msg.mentions(u));

    // Reserve a background shape we fill in once we know the row's size.
    let bg = ui.painter().add(egui::Shape::Noop);
    let top = ui.cursor().top();
    let gutter = if compact { 0.0 } else { 56.0 };

    let inner = ui.scope_builder(UiBuilder::new(), |ui| {
        Frame::new().inner_margin(Margin { left: 16, right: 48, top: if cont { 1 } else { 8 }, bottom: 2 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(reply) = &msg.reply_to {
                reply_preview(app, ui, channel, reply, gutter);
            }
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 0.0), egui::Layout::left_to_right(egui::Align::Min), |ui| {
                // Gutter: avatar or hover timestamp.
                let (gutter_rect, _) = ui.allocate_exact_size(vec2(gutter, if cont { 0.0 } else { 40.0 }), Sense::hover());
                if !compact && !cont {
                    let user = app.store.user(&msg.sender).cloned();
                    let name = app.store.display_name(&msg.sender).to_owned();
                    let rect = egui::Rect::from_min_size(gutter_rect.min, vec2(40.0, 40.0));
                    let img = user.and_then(|u| u.avatar_url).and_then(|u| widgets::media_uri(app, ui.ctx(), &u));
                    widgets::paint_avatar(ui, rect, &p, &name, &msg.sender, img.as_deref(), None);
                    if ui.interact(rect, ui.scope_id().with(("av", &msg.id)), Sense::click()).clicked() {
                        app.dialog = Some(Dialog::Profile { user: msg.sender.clone() });
                    }
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    if !cont || compact {
                        header(app, ui, channel, msg, compact);
                    }
                    body(app, ui, channel, msg);
                    if !msg.reactions.is_empty() {
                        reactions(app, ui, channel, msg);
                    }
                    if !opts.in_thread {
                        thread_summary(app, ui, channel, msg);
                    }
                });
            });
        });
    });
    let rect = egui::Rect::from_min_max(egui::pos2(ui.max_rect().left(), top), inner.response.rect.max);
    let hovered = ui.rect_contains_pointer(rect) && !msg.redacted;
    let fill = if opts.highlight {
        p.accent.gamma_multiply(0.18)
    } else if mentioned {
        p.mention_bg
    } else if hovered {
        p.hover.gamma_multiply(0.6)
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().set(bg, egui::Shape::rect_filled(rect, 0, fill));
    if mentioned {
        let bar = egui::Rect::from_min_size(rect.min, vec2(2.0, rect.height()));
        ui.painter().rect_filled(bar, 0, p.accent);
    }
    if cont && hovered && !compact {
        widgets::text_at(ui, egui::pos2(rect.left() + 22.0, rect.top() + 11.0), Align2::LEFT_CENTER, time_of_day(msg.timestamp), 10.5, p.faint, false);
    }
    // Keep the action bar (and its overflow menu) alive while the menu is open,
    // even after the pointer leaves the row to reach the menu items.
    let menu_id = ui.make_persistent_id(("moremenu", &msg.id));
    if (hovered || egui::Popup::is_id_open(ui.ctx(), menu_id)) && msg.send_state == SendState::Sent {
        action_bar(app, ui, channel, msg, rect, opts.in_thread, menu_id);
    }
    let resp = ui.interact(rect, ui.scope_id().with(("row", &msg.id)), Sense::hover());
    if opts.highlight {
        resp.scroll_to_me(Some(egui::Align::Center));
    }
    resp
}

fn header(app: &mut ChatApp, ui: &mut Ui, channel: &str, msg: &Message, compact: bool) {
    let p = app.palette;
    let name = app.store.display_name(&msg.sender).to_owned();
    let role = app
        .store
        .members
        .get(channel)
        .and_then(|m| m.iter().find(|m| m.user_id == msg.sender))
        .map(|m| m.role)
        .unwrap_or_default();
    let color = match role {
        Role::Admin => p.accent,
        Role::Moderator => p.teal,
        Role::Member => crate::theme::name_color(&msg.sender).lerp_to_gamma(p.strong, 0.35),
    };
    ui.horizontal(|ui| {
        if compact {
            ui.label(RichText::new(time_of_day(msg.timestamp)).small().color(p.faint));
        }
        let r = ui.add(egui::Label::new(RichText::new(&name).strong().color(color)).sense(Sense::click()));
        if r.on_hover_text(&msg.sender).clicked() {
            app.dialog = Some(Dialog::Profile { user: msg.sender.clone() });
        }
        if role == Role::Admin {
            ui.label(RichText::new("ADMIN").size(9.5).color(p.accent_text).background_color(p.accent));
        }
        if msg.sender.contains("bot") {
            ui.label(RichText::new("BOT").size(9.5).color(Color32::WHITE).background_color(p.teal));
        }
        if !compact {
            ui.label(RichText::new(format_timestamp(msg.timestamp, crate::app::now_ms())).small().color(p.faint));
        }
    });
}

fn body(app: &mut ChatApp, ui: &mut Ui, channel: &str, msg: &Message) {
    let p = app.palette;
    if msg.redacted {
        ui.label(RichText::new("🗑 This message was deleted").italics().color(p.faint));
        return;
    }
    let editing = app.editing.as_ref().is_some_and(|(id, _)| id == &msg.id);
    let muted = msg.send_state == SendState::Sending || msg.kind == MessageKind::Notice;
    if msg.poll.is_some() {
        poll_widget(app, ui, channel, msg);
    } else if crate::app::is_jumbo(&msg.body) && msg.reply_to.is_none() {
        // Jumbo "sticker" rendering for messages that are only emoji.
        ui.label(RichText::new(msg.body.trim()).size(44.0));
    } else {
        let text = if msg.kind == MessageKind::Emote {
            format!("*{}* {}", app.store.display_name(&msg.sender), msg.body)
        } else {
            msg.body.clone()
        };
        if !text.is_empty() {
            ui.scope(|ui| {
                markdown::render(app, ui, &text, &markdown::Ctx { id: &msg.id, muted: muted || editing, italic: msg.kind == MessageKind::Emote });
            });
            link_preview(app, ui, &msg.body);
        }
    }
    if msg.edited {
        ui.label(RichText::new("(edited)").size(10.5).color(p.faint));
    }
    if let Some(att) = &msg.attachment {
        attachment(app, ui, att);
    }
    if msg.send_state == SendState::Failed {
        ui.horizontal(|ui| {
            ui.label(RichText::new("⚠ Failed to send.").color(p.danger));
            if ui.link("Retry").clicked() {
                let body = msg.body.clone();
                let thread = msg.thread_root.clone();
                let ch = channel.to_owned();
                if let Some(tl) = app.store.timelines.get_mut(&ch) {
                    tl.messages.retain(|m| m.id != msg.id);
                }
                app.submit(&ch, body, thread);
            }
            if ui.link("Discard").clicked()
                && let Some(tl) = app.store.timelines.get_mut(channel) {
                    tl.messages.retain(|m| m.id != msg.id);
                }
        });
    }
}

fn poll_widget(app: &mut ChatApp, ui: &mut Ui, channel: &str, msg: &Message) {
    let p = app.palette;
    let Some(poll) = &msg.poll else { return };
    let me = app.store.me_id().to_owned();
    let is_mod = app.store.members.get(channel).and_then(|m| m.iter().find(|m| m.user_id == me)).is_some_and(|m| m.role != Role::Member);
    let total = poll.total().max(1);
    let my_vote = poll.votes.iter().position(|v| v.iter().any(|u| u == &me));
    let mut clicked = None;
    Frame::new().fill(p.elevated).corner_radius(10).inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_max_width(440.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("📊").size(16.0));
            ui.label(RichText::new(&poll.question).strong().color(p.strong));
        });
        if poll.closed {
            ui.label(RichText::new("Final results").small().color(p.faint));
        }
        ui.add_space(6.0);
        for (i, opt) in poll.options.iter().enumerate() {
            let count = poll.votes[i].len();
            let frac = count as f32 / total as f32;
            let mine = my_vote == Some(i);
            let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
            if r.clicked() && !poll.closed {
                clicked = Some(i);
            }
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(6), p.selected.gamma_multiply(0.4));
            let mut fill = rect;
            fill.set_width(rect.width() * frac);
            painter.rect_filled(fill, CornerRadius::same(6), if mine { p.accent.gamma_multiply(0.7) } else { p.accent.gamma_multiply(0.3) });
            if r.hovered() && !poll.closed {
                painter.rect_stroke(rect, CornerRadius::same(6), egui::Stroke::new(1.0, p.accent), egui::StrokeKind::Inside);
            }
            let label = if mine { format!("✓ {opt}") } else { opt.clone() };
            painter.text(rect.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, label, egui::FontId::proportional(14.0), p.text);
            painter.text(rect.right_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, format!("{count}"), egui::FontId::proportional(13.0), p.muted);
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} vote{}", poll.total(), if poll.total() == 1 { "" } else { "s" })).small().color(p.faint));
            if !poll.closed && (msg.sender == me || is_mod) {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("End poll").clicked() {
                        app.send(chatcraft_core::Command::EndPoll { channel: channel.to_owned(), message: msg.id.clone() });
                    }
                });
            }
        });
    });
    if let Some(i) = clicked {
        app.vote_poll(channel, &msg.id, i);
    }
}

/// A lightweight link card derived from the URL itself (no network fetch).
fn link_preview(app: &ChatApp, ui: &mut Ui, body: &str) {
    let Some(url) = first_url(body) else { return };
    let host = url.split("://").nth(1).unwrap_or(&url).split('/').next().unwrap_or("").trim_start_matches("www.");
    let (site, blurb): (&str, &str) = known_site(host).unwrap_or((host, "Opens in your browser."));
    let p = app.palette;
    Frame::new().fill(p.elevated).corner_radius(8).inner_margin(Margin::same(10)).show(ui, |ui| {
        ui.set_max_width(420.0);
        // Accent spine on the left, like a rich embed.
        ui.horizontal(|ui| {
            let (bar, _) = ui.allocate_exact_size(vec2(3.0, 44.0), Sense::hover());
            ui.painter().rect_filled(bar, CornerRadius::same(2), p.accent);
            ui.vertical(|ui| {
                ui.label(RichText::new(site).small().strong().color(p.accent));
                ui.label(RichText::new(blurb).color(p.text));
                if ui.link(RichText::new(&url).small().color(p.link)).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(&url));
                }
            });
        });
    });
}

fn first_url(body: &str) -> Option<String> {
    body.split_whitespace()
        .find(|w| w.starts_with("http://") || w.starts_with("https://"))
        .map(|w| w.trim_end_matches(['.', ',', ')', ']', '>']).to_owned())
}

/// A tiny built-in catalog so previews read sensibly without fetching.
fn known_site(host: &str) -> Option<(&'static str, &'static str)> {
    Some(match host {
        h if h.ends_with("matrix.org") => ("Matrix.org", "An open network for secure, decentralised communication."),
        h if h.ends_with("github.com") => ("GitHub", "Where people build software together."),
        h if h.ends_with("youtube.com") || h == "youtu.be" => ("YouTube", "Watch, listen and share videos."),
        h if h.ends_with("crates.io") => ("crates.io", "The Rust community's package registry."),
        h if h.ends_with("rust-lang.org") => ("Rust", "A language empowering everyone to build reliable, efficient software."),
        h if h.ends_with("zed.dev") => ("Zed", "A high-performance, multiplayer code editor."),
        h if h.ends_with("element.io") => ("Element", "Secure messaging on Matrix."),
        h if h.ends_with("wikipedia.org") => ("Wikipedia", "The free encyclopedia."),
        _ => return None,
    })
}

fn attachment(app: &mut ChatApp, ui: &mut Ui, att: &Attachment) {
    let p = app.palette;
    match att {
        Attachment::Image { name, url, width, height } => {
            let uri = widgets::media_uri(app, ui.ctx(), url);
            let (w, h) = (width.unwrap_or(400) as f32, height.unwrap_or(300) as f32);
            let scale = (400.0 / w).min(300.0 / h).min(1.0);
            let size = vec2(w * scale, h * scale);
            match uri {
                Some(uri) => {
                    let r = ui.add(egui::Image::new(uri).fit_to_exact_size(size).corner_radius(CornerRadius::same(8)).sense(Sense::click()));
                    r.on_hover_text(name);
                }
                None => {
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    ui.painter().rect_filled(rect, CornerRadius::same(8), p.elevated);
                    let failed = matches!(app.store.media.get(url), Some(chatcraft_core::MediaState::Failed(_)));
                    widgets::text_at(ui, rect.center(), Align2::CENTER_CENTER, if failed { format!("🖼 {name}") } else { "Loading…".into() }, 13.0, p.muted, false);
                }
            }
        }
        Attachment::File { name, size, .. } => file_card(ui, &p, "📄", name, *size),
        Attachment::Video { name, .. } => file_card(ui, &p, "🎞", name, None),
        Attachment::Audio { name, .. } => file_card(ui, &p, "🎵", name, None),
    }
}

fn file_card(ui: &mut Ui, p: &crate::theme::Palette, icon: &str, name: &str, size: Option<u64>) {
    Frame::new().fill(p.elevated).corner_radius(8).inner_margin(Margin::same(12)).show(ui, |ui| {
        ui.set_max_width(400.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(icon).size(26.0));
            ui.vertical(|ui| {
                ui.label(RichText::new(name).color(p.link));
                if let Some(s) = size {
                    ui.label(RichText::new(human_size(s)).small().color(p.faint));
                }
            });
        });
    });
}

fn human_size(b: u64) -> String {
    let units = ["B", "KB", "MB", "GB"];
    let mut v = b as f64;
    let mut u = 0;
    while v >= 1024.0 && u < units.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 { format!("{b} B") } else { format!("{v:.1} {}", units[u]) }
}

fn reactions(app: &mut ChatApp, ui: &mut Ui, channel: &str, msg: &Message) {
    let p = app.palette;
    let me = app.store.me_id().to_owned();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for r in &msg.reactions {
            let mine = r.senders.contains(&me);
            let text = RichText::new(format!("{} {}", r.key, r.senders.len())).color(if mine { p.strong } else { p.muted });
            let btn = egui::Button::new(text)
                .fill(if mine { p.accent.gamma_multiply(0.25) } else { p.elevated })
                .stroke(egui::Stroke::new(1.0, if mine { p.accent } else { Color32::TRANSPARENT }))
                .corner_radius(CornerRadius::same(8));
            let names: Vec<&str> = r.senders.iter().map(|s| app.store.display_name(s)).collect();
            let tip = format!("{} reacted with {}", names.join(", "), r.key);
            if ui.add(btn).on_hover_text(tip).clicked() {
                app.react(channel, &msg.id, &r.key);
            }
        }
        let add = ui.add(egui::Button::new(RichText::new("☺+").color(p.faint)).fill(p.elevated).corner_radius(CornerRadius::same(8)));
        if add.on_hover_text("Add reaction").clicked() {
            app.emoji = Some(EmojiTarget::React(msg.id.clone()));
        }
    });
}

fn thread_summary(app: &mut ChatApp, ui: &mut Ui, channel: &str, msg: &Message) {
    let p = app.palette;
    let Some(tl) = app.store.timeline(channel) else { return };
    let n = tl.thread_count(&msg.id);
    if n == 0 {
        return;
    }
    let last = tl.thread(&msg.id).last().map(|m| (m.sender.clone(), m.timestamp));
    Frame::new().fill(p.elevated).corner_radius(6).inner_margin(Margin::symmetric(10, 6)).show(ui, |ui| {
        ui.horizontal(|ui| {
            let label = format!("💬 {n} {}", if n == 1 { "reply" } else { "replies" });
            if ui.link(RichText::new(label).strong().color(p.link)).clicked() {
                app.thread = Some(msg.id.clone());
                app.right = Some(RightPanel::Thread);
            }
            if let Some((who, ts)) = last {
                ui.label(RichText::new(format!("last by {} · {}", app.store.display_name(&who), format_timestamp(ts, crate::app::now_ms()))).small().color(p.faint));
            }
        });
    });
}

fn reply_preview(app: &mut ChatApp, ui: &mut Ui, channel: &str, reply: &str, indent: f32) {
    let p = app.palette;
    let target = app.store.timeline(channel).and_then(|t| t.find(reply)).cloned();
    ui.horizontal(|ui| {
        ui.add_space(indent.max(4.0) - 4.0);
        ui.label(RichText::new("↱").color(p.faint));
        match target {
            Some(t) => {
                let name = app.store.display_name(&t.sender).to_owned();
                ui.label(RichText::new(format!("@{name}")).small().strong().color(p.muted));
                let snippet = if t.redacted {
                    "deleted message".to_owned()
                } else if t.body.is_empty() {
                    t.attachment.as_ref().map(|a| format!("📎 {}", a.name())).unwrap_or_default()
                } else {
                    widgets::ellipsize(&chatcraft_core::markdown::plain(&t.body), 80)
                };
                let r = ui.add(egui::Label::new(RichText::new(snippet).small().color(p.faint)).sense(Sense::click()));
                if r.on_hover_text("Jump to message").clicked() {
                    app.jump_to = Some(t.id.clone());
                }
            }
            None => {
                ui.label(RichText::new("Original message not loaded").small().italics().color(p.faint));
            }
        }
    });
}

fn action_bar(app: &mut ChatApp, ui: &mut Ui, channel: &str, msg: &Message, rect: egui::Rect, in_thread: bool, menu_id: egui::Id) {
    let p = app.palette;
    let me = app.store.me_id().to_owned();
    let mine = msg.sender == me;
    let is_mod = app
        .store
        .members
        .get(channel)
        .and_then(|m| m.iter().find(|m| m.user_id == me))
        .is_some_and(|m| m.role != Role::Member);
    let pinned = app.store.channels.get(channel).is_some_and(|c| c.pinned.contains(&msg.id));

    let width = if in_thread { 128.0 } else { 160.0 };
    let bar = egui::Rect::from_min_size(egui::pos2(rect.right() - width - 16.0, rect.top() - 10.0), vec2(width, 30.0));
    let bar = if bar.top() < ui.clip_rect().top() { bar.translate(vec2(0.0, ui.clip_rect().top() - bar.top() + 2.0)) } else { bar };
    // A child that does not advance the parent's cursor: the bar floats over the row.
    let mut child = ui.new_child(UiBuilder::new().max_rect(bar));
    let ui = &mut child;
    {
        Frame::new().fill(p.elevated).corner_radius(6).stroke(egui::Stroke::new(1.0, p.selected)).inner_margin(Margin::same(1)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for quick in app.prefs.recent_emoji.iter().take(2).cloned().collect::<Vec<_>>() {
                    if widgets::icon_button(ui, &p, &quick, &format!("React with {quick}"), false).clicked() {
                        app.react(channel, &msg.id, &quick);
                    }
                }
                if widgets::icon_button(ui, &p, "☺", "Add reaction", false).clicked() {
                    app.emoji = Some(EmojiTarget::React(msg.id.clone()));
                }
                if !in_thread {
                    if widgets::icon_button(ui, &p, "↩", "Reply", false).clicked() {
                        app.reply_to = Some(msg.id.clone());
                        app.focus_composer = true;
                    }
                    if widgets::icon_button(ui, &p, "💬", "Open thread", false).clicked() {
                        app.thread = Some(msg.id.clone());
                        app.right = Some(RightPanel::Thread);
                    }
                }
                let more = widgets::icon_button(ui, &p, "…", "More", false);
                egui::Popup::menu(&more).id(menu_id).show(|ui| {
                    ui.set_min_width(180.0);
                    if mine && msg.attachment.is_none() && ui.button("✏  Edit").clicked() {
                        app.editing = Some((msg.id.clone(), msg.body.clone()));
                        app.drafts.insert(channel.to_owned(), msg.body.clone());
                        app.focus_composer = true;
                    }
                    if !in_thread && ui.button("↩  Reply").clicked() {
                        app.reply_to = Some(msg.id.clone());
                        app.focus_composer = true;
                    }
                    if ui.button(if pinned { "📌  Unpin" } else { "📌  Pin" }).clicked() {
                        app.send(chatcraft_core::Command::Pin { channel: channel.into(), message: msg.id.clone(), pinned: !pinned });
                    }
                    if ui.button("📋  Copy text").clicked() {
                        ui.ctx().copy_text(msg.body.clone());
                    }
                    if ui.button("↪  Forward…").clicked() {
                        app.dialog = Some(Dialog::Forward { message: Box::new(msg.clone()), query: String::new() });
                    }
                    if ui.button("🔗  Copy message link").clicked() {
                        ui.ctx().copy_text(format!("https://matrix.to/#/{}/{}", channel, msg.id));
                    }
                    if ui.button("🆔  Copy message ID").clicked() {
                        ui.ctx().copy_text(msg.id.clone());
                    }
                    if mine || is_mod {
                        ui.separator();
                        if ui.button(RichText::new("🗑  Delete message").color(p.danger)).clicked() {
                            app.store.apply(chatcraft_core::Event::MessageRemoved { channel: channel.into(), message: msg.id.clone() });
                            app.send(chatcraft_core::Command::Redact { channel: channel.into(), message: msg.id.clone(), reason: None });
                        }
                    }
                });
            });
        });
    }
}

fn system_row(app: &mut ChatApp, ui: &mut Ui, msg: &Message) -> egui::Response {
    let p = app.palette;
    let resp = Frame::new().inner_margin(Margin { left: 16, right: 16, top: 4, bottom: 4 }).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.add_space(18.0);
            ui.label(RichText::new("➜").color(p.teal));
            ui.add_space(14.0);
            // System texts never name the actor ("joined", "invited Bob"), so the
            // sender's display name always goes first.
            ui.label(RichText::new(app.store.display_name(&msg.sender)).strong().color(p.muted));
            ui.label(RichText::new(&msg.body).color(p.muted));
            ui.label(RichText::new(format_timestamp(msg.timestamp, crate::app::now_ms())).small().color(p.faint));
        });
    });
    resp.response
}

/// Minimal date maths so we don't pull in a time zone database.
/// Times are shown in UTC offset by the local offset when available.
pub mod chrono_lite {
    pub fn days(ts: u64) -> i64 {
        ((ts as i64) + offset_ms()) / 86_400_000
    }

    pub fn same_day(a: u64, b: u64) -> bool {
        days(a) == days(b)
    }

    fn offset_ms() -> i64 {
        crate::ui::message::LOCAL_OFFSET_MS.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn time_of_day(ts: u64) -> String {
        let ms = ((ts as i64) + offset_ms()).rem_euclid(86_400_000);
        let (h, m) = (ms / 3_600_000, (ms / 60_000) % 60);
        format!("{h:02}:{m:02}")
    }

    /// Civil date from days since epoch (Howard Hinnant's algorithm).
    pub fn ymd(days: i64) -> (i64, u32, u32) {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        (if m <= 2 { y + 1 } else { y }, m, d)
    }

    pub fn date_label(ts: u64, now: u64) -> String {
        let (d, today) = (days(ts), days(now));
        if d == today {
            "Today".into()
        } else if d == today - 1 {
            "Yesterday".into()
        } else {
            let (y, m, dd) = ymd(d);
            const MONTHS: [&str; 12] =
                ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
            format!("{} {dd}, {y}", MONTHS[(m - 1) as usize])
        }
    }

    pub fn format_timestamp(ts: u64, now: u64) -> String {
        let (d, today) = (days(ts), days(now));
        if d == today {
            format!("Today at {}", time_of_day(ts))
        } else if d == today - 1 {
            format!("Yesterday at {}", time_of_day(ts))
        } else {
            let (y, m, dd) = ymd(d);
            format!("{dd:02}/{m:02}/{y} {}", time_of_day(ts))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn dates() {
            assert_eq!(ymd(0), (1970, 1, 1));
            assert_eq!(ymd(19_723), (2024, 1, 1));
            assert_eq!(time_of_day(3_600_000 * 13 + 60_000 * 5), "13:05");
        }
    }
}

/// Local UTC offset in ms. Set once at startup where the platform allows.
pub static LOCAL_OFFSET_MS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
