//! All drawing code. Each module draws one region of the window.

pub mod chat;
pub mod composer;
pub mod dialogs;
pub mod emoji;
pub mod inventory;
pub mod login;
pub mod markdown;
pub mod members;
pub mod message;
pub mod rail;
pub mod sidebar;
pub mod widgets;

use egui::{Align2, Frame, Key, Margin, Modifiers, RichText};

use crate::app::{ChatApp, Dialog, RightPanel};

/// The logged-in layout: rail | sidebar | chat | right panel.
pub fn shell(app: &mut ChatApp, ui: &mut egui::Ui) {
    shortcuts(app, ui.ctx());
    let p = app.palette;

    if app.inventory.channel.is_some() {
        egui::CentralPanel::no_frame().frame(Frame::new().fill(p.chat)).show(ui, |ui| inventory::show(app, ui));
        dialogs::show(app, ui.ctx());
        return;
    }

    egui::Panel::left("rail")
        .exact_size(72.0)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().fill(p.rail).inner_margin(Margin::symmetric(0, 10)))
        .show(ui, |ui| rail::show(app, ui));

    egui::Panel::left("sidebar")
        .default_size(244.0)
        .size_range(200.0..=360.0)
        .resizable(true)
        .show_separator_line(false)
        .frame(Frame::new().fill(p.sidebar))
        .show(ui, |ui| sidebar::show(app, ui));

    if let (Some(panel), Some(channel)) = (app.right, app.channel.clone()) {
        egui::Panel::right("right")
            .default_size(260.0)
            .size_range(220.0..=480.0)
            .resizable(true)
            .show_separator_line(false)
            .frame(Frame::new().fill(p.sidebar).inner_margin(Margin::same(12)))
            .show(ui, |ui| match panel {
                RightPanel::Members => members::show(app, ui, &channel),
                RightPanel::Thread => chat::thread_panel(app, ui, &channel),
                RightPanel::Pins => chat::pins_panel(app, ui, &channel),
                RightPanel::Search => chat::search_panel(app, ui, &channel),
            });
    }

    egui::CentralPanel::no_frame().frame(Frame::new().fill(p.chat)).show(ui, |ui| chat::show(app, ui));

    dialogs::show(app, ui.ctx());
    emoji::popup(app, ui.ctx());
    handle_dropped_files(app, ui.ctx());
}

fn shortcuts(app: &mut ChatApp, ctx: &egui::Context) {
    let (k, esc, alt_up, alt_down) = ctx.input_mut(|i| {
        (
            i.consume_key(Modifiers::COMMAND, Key::K),
            i.key_pressed(Key::Escape),
            i.consume_key(Modifiers::ALT, Key::ArrowUp),
            i.consume_key(Modifiers::ALT, Key::ArrowDown),
        )
    });
    if k {
        app.dialog = Some(Dialog::QuickSwitch { query: String::new(), selected: 0 });
    }
    if esc && app.inventory.channel.is_none() && app.dialog.is_none() && app.emoji.is_none() {
        if app.editing.take().is_some() {
            app.drafts.remove(app.channel.as_deref().unwrap_or_default());
        } else {
            app.reply_to = None;
        }
    }
    // Alt+Up/Down walks the channel list of the current server.
    if alt_up || alt_down {
        let list: Vec<String> = app
            .store
            .channels_of(&app.server)
            .iter()
            .filter(|c| c.kind != chatcraft_core::ChannelKind::Voice && !c.invited)
            .map(|c| c.id.clone())
            .collect();
        if let Some(pos) = app.channel.as_ref().and_then(|c| list.iter().position(|x| x == c)) {
            let next = if alt_up { pos.checked_sub(1) } else { Some(pos + 1).filter(|n| *n < list.len()) };
            if let Some(n) = next {
                app.open_channel(&list[n].clone());
            }
        }
    }
}

fn handle_dropped_files(app: &mut ChatApp, ctx: &egui::Context) {
    let dropped = ctx.input(|i| i.raw.dropped_files.clone());
    let Some(channel) = app.channel.clone() else { return };
    for f in dropped {
        let path = f.path();
        if !path.as_os_str().is_empty() {
            app.send(chatcraft_core::Command::Upload { channel: channel.clone(), path: path.display().to_string() });
            app.toast(false, format!("Uploading {}", path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default()));
        }
    }
    if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
        let p = app.palette;
        egui::Area::new(egui::Id::unique("drop-hint")).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            Frame::new().fill(p.accent).corner_radius(12).inner_margin(24).show(ui, |ui| {
                ui.label(RichText::new("Drop to upload").heading().color(p.accent_text));
            });
        });
    }
}

pub fn toasts(app: &mut ChatApp, ctx: &egui::Context) {
    let p = app.palette;
    egui::Area::new(egui::Id::unique("toasts")).anchor(Align2::RIGHT_BOTTOM, [-16.0, -16.0]).interactable(false).show(ctx, |ui| {
        for t in &app.toasts {
            Frame::new()
                .fill(if t.error { p.danger } else { p.elevated })
                .corner_radius(8)
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_max_width(380.0);
                    let color = if t.error { egui::Color32::WHITE } else { p.strong };
                    ui.label(RichText::new(&t.text).color(color));
                });
            ui.add_space(6.0);
        }
    });
}
