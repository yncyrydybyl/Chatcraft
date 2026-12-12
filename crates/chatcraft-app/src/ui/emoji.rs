//! Emoji picker popup.

use egui::{RichText, TextEdit};

use chatcraft_core::emoji::{CATEGORIES, search};

use crate::app::{ChatApp, EmojiTarget};

pub fn popup(app: &mut ChatApp, ctx: &egui::Context) {
    let Some(target) = app.emoji.clone() else { return };
    let p = app.palette;
    let mut open = true;
    let mut picked: Option<String> = None;
    let id = egui::Id::unique("emoji-query");
    let mut query: String = ctx.data(|d| d.get_temp(id)).unwrap_or_default();

    egui::Window::new("Pick an emoji")
        .collapsible(false)
        .resizable(false)
        .default_width(340.0)
        .anchor(egui::Align2::RIGHT_BOTTOM, [-24.0, -80.0])
        .open(&mut open)
        .show(ctx, |ui| {
            let r = ui.add(TextEdit::singleline(&mut query).hint_text("Search emoji").desired_width(f32::INFINITY));
            if !r.has_focus() && query.is_empty() {
                r.request_focus();
            }
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                let grid = |ui: &mut egui::Ui, list: &[(&str, &str)], picked: &mut Option<String>| {
                    // Only offer emoji the loaded fonts can actually draw.
                    let font = egui::FontId::proportional(22.0);
                    let list: Vec<&(&str, &str)> =
                        list.iter().filter(|(e, _)| ui.ctx().fonts_mut(|f| f.has_glyphs(&font, e.trim_end_matches('\u{fe0f}')))).collect();
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
                        for (e, name) in list {
                            let b = ui.add(egui::Button::new(RichText::new(*e).size(22.0)).frame(false).min_size(egui::vec2(34.0, 34.0)));
                            if b.on_hover_text(format!(":{name}:")).clicked() {
                                *picked = Some((*e).to_owned());
                            }
                        }
                    });
                };
                if query.trim().is_empty() {
                    let recent: Vec<(&str, &str)> = app.prefs.recent_emoji.iter().map(|e| (e.as_str(), "recent")).collect();
                    if !recent.is_empty() {
                        ui.label(RichText::new("FREQUENTLY USED").small().color(p.faint));
                        grid(ui, &recent, &mut picked);
                    }
                    for c in CATEGORIES {
                        ui.label(RichText::new(c.name.to_uppercase()).small().color(p.faint));
                        grid(ui, c.emoji, &mut picked);
                    }
                } else {
                    let hits = search(&query);
                    if hits.is_empty() {
                        ui.label(RichText::new("No emoji found").color(p.faint));
                    }
                    if enter {
                        picked = hits.first().map(|(e, _)| (*e).to_owned());
                    }
                    grid(ui, &hits, &mut picked);
                }
            });
        });

    ctx.data_mut(|d| d.insert_temp(id, query));
    if let Some(e) = picked {
        ctx.data_mut(|d| d.remove::<String>(id));
        app.emoji = None;
        match target {
            EmojiTarget::React(msg) => {
                if let Some(ch) = app.channel.clone() {
                    app.react(&ch, &msg, &e);
                }
            }
            t => {
                app.remember_emoji(&e);
                app.picked_emoji = Some((t, e));
            }
        }
    } else if !open || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.emoji = None;
    }
}
