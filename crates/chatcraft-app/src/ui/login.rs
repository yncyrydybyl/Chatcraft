//! Sign-in screen.

use egui::{Align, Frame, Key, Layout, Margin, RichText, TextEdit, Ui, vec2};

use crate::app::ChatApp;

pub fn show(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    let ctx = ui.ctx().clone();
    egui::CentralPanel::no_frame().frame(Frame::new().fill(p.rail)).show(ui, |ui| {
        ui.with_layout(Layout::top_down(Align::Center), |ui| {
            let h = ui.available_height();
            ui.add_space((h / 2.0 - 260.0).max(24.0));
            Frame::new().fill(p.sidebar).corner_radius(14).inner_margin(Margin::same(32)).show(ui, |ui| {
                ui.set_width(380.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("ChatCraft").size(30.0).strong().color(p.accent));
                    ui.label(RichText::new("Native community chat on Matrix").color(p.muted));
                });
                ui.add_space(18.0);

                // Accounts that are still signed in: one click to switch back.
                let accounts = app.store.accounts.clone();
                if !accounts.is_empty() {
                    field(ui, &p, "SIGNED-IN ACCOUNTS");
                    for acc in accounts {
                        let name = acc.display_name.clone().unwrap_or_else(|| chatcraft_core::localpart(&acc.user_id).to_owned());
                        let b = egui::Button::new(RichText::new(format!("{name}  ·  {}", acc.user_id)).color(p.strong))
                            .min_size(vec2(ui.available_width(), 34.0));
                        if ui.add_enabled(!app.login.busy, b).clicked() {
                            app.switch_account(&acc.user_id);
                        }
                    }
                    ui.add_space(6.0);
                    ui.label(RichText::new("…or sign in to another account:").small().color(p.faint));
                    ui.add_space(6.0);
                }

                let busy = app.login.busy;
                ui.add_enabled_ui(!busy, |ui| {
                    field(ui, &p, "HOMESERVER");
                    ui.add(TextEdit::singleline(&mut app.prefs.homeserver).hint_text("matrix.org").desired_width(f32::INFINITY));
                    ui.add_space(8.0);
                    field(ui, &p, "USERNAME");
                    ui.add(
                        TextEdit::singleline(&mut app.prefs.username)
                            .hint_text("alice or @alice:example.org")
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(8.0);
                    field(ui, &p, "PASSWORD");
                    let pw = ui.add(TextEdit::singleline(&mut app.login.password).password(true).desired_width(f32::INFINITY));
                    let enter = pw.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    ui.add_space(14.0);

                    let label = if app.login.register { "Create account" } else { "Log in" };
                    let can = !app.prefs.username.trim().is_empty() && !app.login.password.is_empty();
                    let button = egui::Button::new(RichText::new(label).strong().color(p.accent_text))
                        .fill(p.accent)
                        .min_size(vec2(ui.available_width(), 38.0));
                    if (ui.add_enabled(can, button).clicked() || (enter && can)) && !busy {
                        app.login(&ctx);
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let toggle = if app.login.register { "Have an account? Log in" } else { "Need an account? Register" };
                        if ui.link(RichText::new(toggle).color(p.link)).clicked() {
                            app.login.register = !app.login.register;
                        }
                    });
                });

                if busy {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(RichText::new(app.sync_label().map(|s| s.1).unwrap_or_else(|| "Working…".into())).color(p.muted));
                    });
                }
                if let Some(err) = &app.store.login_error {
                    ui.add_space(8.0);
                    ui.label(RichText::new(err).color(p.danger));
                }

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(8.0);
                ui.vertical_centered(|ui| {
                    if ui.add(egui::Button::new("✨ Try the offline demo").min_size(vec2(ui.available_width(), 34.0))).clicked() {
                        app.start_demo(&ctx);
                    }
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Explore every feature with a simulated community. Nothing leaves your machine.")
                            .small()
                            .color(p.faint),
                    );
                });
            });
        });
    });
}

fn field(ui: &mut Ui, p: &crate::theme::Palette, label: &str) {
    ui.label(RichText::new(label).size(11.5).strong().color(p.faint));
}
