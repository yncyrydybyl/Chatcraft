//! The central channel view and the right-hand thread / pins / search panels.

use egui::{Align, Align2, Frame, Layout, Margin, RichText, Sense, TextEdit, Ui, vec2};

use chatcraft_core::{ChannelKind, Message};

use crate::app::{ChatApp, Dialog, RightPanel};
use crate::ui::message::{self, RowOpts, chrono_lite};
use crate::ui::{composer, widgets};

pub fn show(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    let Some(channel_id) = app.channel.clone() else {
        empty_state(app, ui);
        return;
    };
    let Some(channel) = app.store.channels.get(&channel_id).cloned() else { return };

    // Header.
    egui::Panel::top("chat-header")
        .exact_size(48.0)
        .show_separator_line(false)
        .frame(Frame::new().fill(p.chat).inner_margin(Margin::symmetric(16, 0)))
        .show(ui, |ui| {
            let r = ui.max_rect();
            ui.painter().line_segment([r.left_bottom() - vec2(16.0, 0.0), r.right_bottom() + vec2(16.0, 0.0)], (1.0, p.rail));
            ui.horizontal_centered(|ui| {
                ui.label(RichText::new(channel.kind.glyph()).size(20.0).color(p.faint));
                ui.label(RichText::new(&channel.name).size(16.0).strong().color(p.strong));
                if channel.encrypted {
                    ui.label(RichText::new("🔒").color(p.teal)).on_hover_text("End-to-end encrypted");
                }
                if let Some(t) = channel.topic.as_deref().filter(|t| !t.is_empty()) {
                    ui.separator();
                    let r = ui.add(egui::Label::new(RichText::new(widgets::ellipsize(t, 80)).color(p.muted)).truncate().sense(Sense::click()));
                    if r.on_hover_text(t).clicked() && !channel.is_dm() {
                        app.dialog = Some(Dialog::EditChannel { channel: channel.id.clone(), name: channel.name.clone(), topic: t.to_owned() });
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::icon_button(ui, &p, "❔", "Help & shortcuts", false).clicked() {
                        app.dialog = Some(Dialog::Help);
                    }
                    let search = ui.add(
                        TextEdit::singleline(&mut app.search).hint_text("🔍 Search").desired_width(160.0),
                    );
                    if search.changed() && !app.search.is_empty() {
                        app.right = Some(RightPanel::Search);
                    }
                    if search.gained_focus() && !app.search.is_empty() {
                        app.right = Some(RightPanel::Search);
                    }
                    toggle(app, ui, "👥", "Member list", RightPanel::Members, &channel_id);
                    toggle(app, ui, "📌", "Pinned messages", RightPanel::Pins, &channel_id);
                    if widgets::icon_button(ui, &p, "✉", "Invite people", false).clicked() {
                        app.dialog = Some(Dialog::Invite { channel: channel_id.clone(), user: String::new() });
                    }
                });
            });
        });

    // Composer.
    egui::Panel::bottom("composer")
        .show_separator_line(false)
        .frame(Frame::new().fill(p.chat).inner_margin(Margin { left: 16, right: 16, top: 0, bottom: 4 }))
        .show(ui, |ui| {
            if channel.invited {
                invite_banner(app, ui, &channel_id);
            } else if channel.kind == ChannelKind::Voice {
                ui.label(RichText::new("🔊 Voice channel: calling is not implemented yet.").color(p.muted));
            } else {
                composer::main(app, ui, &channel);
            }
        });

    egui::CentralPanel::no_frame().show(ui, |ui| timeline(app, ui, &channel_id));
}

fn toggle(app: &mut ChatApp, ui: &mut Ui, icon: &str, tip: &str, panel: RightPanel, channel: &str) {
    let active = app.right == Some(panel);
    if widgets::icon_button(ui, &app.palette.clone(), icon, tip, active).clicked() {
        app.right = if active { None } else { Some(panel) };
        if panel == RightPanel::Members {
            app.prefs.show_members = !active;
            app.load_members_if_needed(channel);
        }
    }
}

fn empty_state(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    ui.centered_and_justified(|ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() / 3.0);
            ui.label(RichText::new("🛠").size(48.0));
            ui.label(RichText::new("Nothing selected").size(20.0).strong().color(p.strong));
            ui.label(RichText::new("Pick a channel, start a DM, or join a server with 🌐.").color(p.muted));
            ui.add_space(8.0);
            if ui.button("Join a channel").clicked() {
                app.dialog = Some(Dialog::JoinServer { alias: String::new() });
            }
        });
    });
}

fn invite_banner(app: &mut ChatApp, ui: &mut Ui, channel: &str) {
    let p = app.palette;
    Frame::new().fill(p.elevated).corner_radius(8).inner_margin(12).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("You've been invited to this channel.").color(p.strong));
            if ui.add(egui::Button::new(RichText::new("Accept").color(p.accent_text)).fill(p.accent)).clicked() {
                app.send(chatcraft_core::Command::AcceptInvite { channel: channel.into() });
            }
            if ui.button("Decline").clicked() {
                app.send(chatcraft_core::Command::Leave { channel: channel.into() });
            }
        });
    });
}

fn timeline(app: &mut ChatApp, ui: &mut Ui, channel: &str) {
    let p = app.palette;
    let messages: Vec<Message> = app
        .store
        .timeline(channel)
        .map(|t| t.main().filter(|m| app.prefs.show_join_leave || !is_membership(m)).cloned().collect())
        .unwrap_or_default();
    let (loading, at_start) = app.store.timeline(channel).map(|t| (t.loading, t.at_start)).unwrap_or((true, false));
    let jump = app.jump_to.take();
    let stick = std::mem::take(&mut app.scroll_to_bottom);

    let area = egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(true).id_salt(("timeline", channel));
    let out = area.show(ui, |ui| {
        ui.add_space(12.0);
        if at_start {
            channel_intro(app, ui, channel);
        } else if loading {
            ui.vertical_centered(|ui| ui.spinner());
        } else {
            ui.vertical_centered(|ui| {
                if ui.button("Load older messages").clicked() {
                    app.load_older(channel);
                }
            });
        }
        let now = crate::app::now_ms();
        let mut prev: Option<&Message> = None;
        for m in &messages {
            if prev.is_none_or(|pr| !chrono_lite::same_day(pr.timestamp, m.timestamp)) {
                day_divider(ui, &p, &chrono_lite::date_label(m.timestamp, now));
            }
            let highlight = jump.as_deref() == Some(&m.id);
            message::show(app, ui, channel, m, prev, RowOpts { in_thread: false, highlight });
            prev = Some(m);
        }
        ui.add_space(8.0);
        if stick {
            ui.scroll_to_cursor(Some(Align::BOTTOM));
        }
    });
    // Infinite scroll: fetch older history near the top.
    if out.state.clamped_offset().y < 40.0 && !loading && !at_start && !messages.is_empty() {
        app.load_older(channel);
    }
    if jump.as_ref().is_some_and(|j| !messages.iter().any(|m| &m.id == j)) {
        app.toast(false, "That message isn't loaded yet. Scroll up to load more history.");
    }
}

fn is_membership(m: &Message) -> bool {
    m.kind == chatcraft_core::MessageKind::System
        && (m.body.ends_with(" joined") || m.body.ends_with(" left") || m.body.contains(" is now known as "))
}

fn channel_intro(app: &mut ChatApp, ui: &mut Ui, channel: &str) {
    let p = app.palette;
    let Some(c) = app.store.channels.get(channel).cloned() else { return };
    Frame::new().inner_margin(Margin { left: 16, right: 16, top: 24, bottom: 12 }).show(ui, |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(68.0, 68.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 34.0, p.elevated);
        widgets::text_at(ui, rect.center(), Align2::CENTER_CENTER, c.kind.glyph(), 34.0, p.strong, false);
        let title = if c.is_dm() { c.name.clone() } else { format!("Welcome to #{}!", c.name) };
        ui.label(RichText::new(title).size(26.0).strong().color(p.strong));
        let sub = if c.is_dm() {
            format!("This is the beginning of your direct message history with {}.", c.name)
        } else {
            format!("This is the start of the #{} channel.", c.name)
        };
        ui.label(RichText::new(sub).color(p.muted));
        if let Some(t) = &c.topic {
            ui.label(RichText::new(t).color(p.muted).italics());
        }
    });
}

fn day_divider(ui: &mut Ui, p: &crate::theme::Palette, label: &str) {
    ui.add_space(8.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::hover());
    let y = rect.center().y;
    let galley = ui.painter().layout_no_wrap(label.to_owned(), egui::FontId::proportional(11.5), p.faint);
    let tw = galley.size().x + 16.0;
    let cx = rect.center().x;
    ui.painter().line_segment([egui::pos2(rect.left() + 16.0, y), egui::pos2(cx - tw / 2.0, y)], (1.0, p.selected));
    ui.painter().line_segment([egui::pos2(cx + tw / 2.0, y), egui::pos2(rect.right() - 16.0, y)], (1.0, p.selected));
    ui.painter().galley(egui::pos2(cx - galley.size().x / 2.0, y - galley.size().y / 2.0), galley, p.faint);
    ui.add_space(4.0);
}

fn panel_header(app: &mut ChatApp, ui: &mut Ui, title: &str) -> bool {
    let p = app.palette;
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).strong().size(15.0).color(p.strong));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            close = widgets::icon_button(ui, &p, "×", "Close", false).clicked();
        });
    });
    ui.separator();
    if close {
        app.right = app.prefs.show_members.then_some(RightPanel::Members).filter(|_| app.right != Some(RightPanel::Members));
    }
    close
}

pub fn thread_panel(app: &mut ChatApp, ui: &mut Ui, channel: &str) {
    let p = app.palette;
    if panel_header(app, ui, "💬 Thread") {
        app.thread = None;
        return;
    }
    let Some(root_id) = app.thread.clone() else { return };
    let root = app.store.timeline(channel).and_then(|t| t.find(&root_id)).cloned();
    let replies: Vec<Message> = app.store.timeline(channel).map(|t| t.thread(&root_id).cloned().collect()).unwrap_or_default();

    egui::Panel::bottom("thread-composer")
        .show_separator_line(false)
        .frame(Frame::new().inner_margin(Margin::symmetric(0, 4)))
        .show(ui, |ui| composer::thread(app, ui, channel, &root_id));

    egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
        match &root {
            Some(r) => {
                message::show(app, ui, channel, r, None, RowOpts { in_thread: true, highlight: false });
            }
            None => {
                ui.label(RichText::new("Thread root isn't loaded.").color(p.faint));
            }
        }
        ui.add_space(4.0);
        ui.label(RichText::new(format!("{} {}", replies.len(), if replies.len() == 1 { "reply" } else { "replies" })).small().color(p.faint));
        ui.separator();
        let mut prev: Option<&Message> = None;
        for m in &replies {
            message::show(app, ui, channel, m, prev, RowOpts { in_thread: true, highlight: false });
            prev = Some(m);
        }
    });
}

pub fn pins_panel(app: &mut ChatApp, ui: &mut Ui, channel: &str) {
    let p = app.palette;
    if panel_header(app, ui, "📌 Pinned messages") {
        return;
    }
    let pinned = app.store.channels.get(channel).map(|c| c.pinned.clone()).unwrap_or_default();
    if pinned.is_empty() {
        ui.label(RichText::new("No pinned messages yet. Use … ➜ Pin on any message.").color(p.faint));
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for id in pinned.iter().rev() {
            let msg = app.store.timeline(channel).and_then(|t| t.find(id)).cloned();
            result_card(app, ui, channel, id, msg.as_ref());
        }
    });
}

pub fn search_panel(app: &mut ChatApp, ui: &mut Ui, channel: &str) {
    let p = app.palette;
    if panel_header(app, ui, "🔍 Search") {
        app.search.clear();
        return;
    }
    let mut all = ui.data(|d| d.get_temp::<bool>(egui::Id::unique("search-all"))).unwrap_or(false);
    ui.horizontal(|ui| {
        ui.selectable_value(&mut all, false, "This channel");
        ui.selectable_value(&mut all, true, "Everywhere");
    });
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("search-all"), all));
    let hits: Vec<Message> = app.store.search((!all).then_some(channel), &app.search).into_iter().take(100).cloned().collect();
    ui.label(RichText::new(format!("{} results in loaded history", hits.len())).small().color(p.faint));
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for m in &hits {
            if all {
                let name = app.store.channels.get(&m.channel).map(|c| c.name.clone()).unwrap_or_default();
                ui.label(RichText::new(format!("# {name}")).small().color(p.faint));
            }
            result_card(app, ui, &m.channel.clone(), &m.id, Some(m));
        }
    });
}

fn result_card(app: &mut ChatApp, ui: &mut Ui, channel: &str, id: &str, msg: Option<&Message>) {
    let p = app.palette;
    let resp = Frame::new().fill(p.chat).corner_radius(8).inner_margin(10).show(ui, |ui| {
        ui.set_width(ui.available_width());
        match msg {
            Some(m) => {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(app.store.display_name(&m.sender)).strong().color(p.strong));
                    ui.label(RichText::new(chrono_lite::format_timestamp(m.timestamp, crate::app::now_ms())).small().color(p.faint));
                });
                ui.label(RichText::new(widgets::ellipsize(&chatcraft_core::markdown::plain(&m.body), 200)).color(p.text));
            }
            None => {
                ui.label(RichText::new(format!("Message {id} (not loaded)")).color(p.faint));
            }
        }
    });
    let r = ui.interact(resp.response.rect, ui.scope_id().with(("res", id)), Sense::click());
    if r.on_hover_text("Jump to message").clicked() {
        if app.channel.as_deref() != Some(channel) {
            app.open_channel(channel);
        }
        app.jump_to = Some(id.to_owned());
    }
    ui.add_space(6.0);
}
