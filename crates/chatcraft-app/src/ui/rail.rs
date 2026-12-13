//! The vertical server rail on the far left.

use egui::{CornerRadius, RichText, Ui, pos2, vec2};

use chatcraft_core::HOME;

use crate::app::{ChatApp, Dialog};
use crate::ui::widgets;

pub fn show(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;

        // Home: DMs and loose rooms.
        let dnd = app.prefs.mute_all;
        let (home_unread, home_mentions) = if dnd { (0,0) } else { app.store.server_unread(HOME) };
        let selected = app.server == HOME;
        let resp = widgets::server_icon(ui, &p, "Chat Craft", "chatcraft-home", None, selected);
        decorate(ui, &p, &resp, selected, home_unread > 0, home_mentions);
        if resp.on_hover_text("Home: direct messages").clicked() {
            app.open_server(HOME);
        }

        let (rect, _) = ui.allocate_exact_size(vec2(32.0, 2.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(1), p.selected);

        egui::ScrollArea::vertical().auto_shrink([false, true]).max_height(ui.available_height() - 112.0).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                for id in app.store.server_order.clone() {
                    let Some(server) = app.store.servers.get(&id).cloned() else { continue };
                    let (unread, mentions) = if dnd { (0,0) } else { app.store.server_unread(&id) };
                    let selected = app.server == id;
                    let img = server.avatar_url.as_deref().and_then(|u| widgets::media_uri(app, ui.ctx(), u));
                    let resp = widgets::server_icon(ui, &p, &server.name, &id, img.as_deref(), selected);
                    decorate(ui, &p, &resp, selected, unread > 0, mentions);
                    let resp = resp.on_hover_text(&server.name);
                    if resp.clicked() {
                        app.open_server(&id);
                    }
                    resp.context_menu(|ui| {
                        if ui.button("Mark as read").clicked() {
                            let chans: Vec<String> = app.store.channels_of(&id).iter().map(|c| c.id.clone()).collect();
                            for c in chans {
                                if let Some(last) = app.store.mark_seen(&c) {
                                    app.send(chatcraft_core::Command::MarkRead { channel: c, message: last });
                                }
                            }
                            ui.close();
                        }
                        if ui.button("Create channel").clicked() {
                            app.dialog = Some(Dialog::CreateChannel {
                                server: Some(id.clone()),
                                name: String::new(),
                                topic: String::new(),
                                kind: chatcraft_core::ChannelKind::Text,
                            });
                            ui.close();
                        }
                        if ui.button("Copy server ID").clicked() {
                            ui.ctx().copy_text(id.clone());
                            ui.close();
                        }
                        ui.separator();
                        if ui.button(RichText::new("Leave server").color(p.danger)).clicked() {
                            app.dialog = Some(Dialog::ConfirmLeave { channel: id.clone() });
                            ui.close();
                        }
                    });
                }
            });
        });

        let add = add_button(ui, &p, "+", "Create a server");
        if add.clicked() {
            app.dialog = Some(Dialog::CreateServer { name: String::new() });
        }
        let join = add_button(ui, &p, "🌐", "Join a server or channel");
        if join.clicked() {
            app.dialog = Some(Dialog::JoinServer { alias: String::new() });
        }
    });
}

fn decorate(ui: &Ui, p: &crate::theme::Palette, resp: &egui::Response, selected: bool, unread: bool, mentions: u32) {
    let left = ui.max_rect().left();
    let r = resp.rect;
    // The pill on the left edge shows selection / hover / unread.
    let h = if selected {
        40.0
    } else if resp.hovered() {
        20.0
    } else if unread {
        8.0
    } else {
        0.0
    };
    if h > 0.0 {
        let pill = egui::Rect::from_min_max(pos2(left, r.center().y - h / 2.0), pos2(left + 4.0, r.center().y + h / 2.0));
        ui.painter().rect_filled(pill, CornerRadius { nw: 0, sw: 0, ne: 4, se: 4 }, p.strong);
    }
    if mentions > 0 {
        widgets::badge(ui, p, r.right_bottom() - vec2(6.0, 6.0), mentions);
    }
}

fn add_button(ui: &mut Ui, p: &crate::theme::Palette, icon: &str, tip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(48.0, 48.0), egui::Sense::click());
    let hovered = resp.hovered();
    let radius = if hovered { 16 } else { 24 };
    ui.painter().rect_filled(rect, CornerRadius::same(radius), if hovered { p.teal } else { p.elevated });
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        icon,
        egui::FontId::proportional(22.0),
        if hovered { egui::Color32::WHITE } else { p.teal },
    );
    resp.on_hover_text(tip)
}
