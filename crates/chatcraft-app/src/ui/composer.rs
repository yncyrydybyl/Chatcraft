//! Message composer with slash-command and mention autocomplete.

use egui::{Frame, Key, Margin, Modifiers, RichText, TextEdit, Ui, text::CCursor, text_selection::CCursorRange};

use chatcraft_core::{Channel, emoji, slash};

use crate::app::{ChatApp, Dialog, EmojiTarget};
use crate::ui::widgets;

fn sticker_picker(app: &mut ChatApp, ui: &mut Ui, resp: &egui::Response, channel: &str) {
    egui::Popup::menu(resp).show(|ui| {
        ui.set_max_width(300.0);
        ui.label(RichText::new("Send a sticker").small().color(app.palette.faint));
        egui::Grid::new("sticker-grid").num_columns(8).spacing([2.0, 2.0]).show(ui, |ui| {
            for (i, s) in crate::app::STICKERS.iter().enumerate() {
                if ui.add(egui::Button::new(RichText::new(*s).size(28.0)).frame(false)).clicked() {
                    app.submit(channel, (*s).to_string(), None);
                    app.scroll_to_bottom = true;
                }
                if (i + 1) % 8 == 0 {
                    ui.end_row();
                }
            }
        });
    });
}

pub fn main(app: &mut ChatApp, ui: &mut Ui, channel: &Channel) {
    let p = app.palette;
    let id = channel.id.clone();
    let mut text = app.drafts.remove(&id).unwrap_or_default();

    // Context banner: replying / editing.
    if let Some(reply) = app.reply_to.clone() {
        let who = app
            .store
            .timeline(&id)
            .and_then(|t| t.find(&reply))
            .map(|m| app.store.display_name(&m.sender).to_owned())
            .unwrap_or_default();
        banner(app, ui, &format!("Replying to {who}"), |app| app.reply_to = None);
    } else if app.editing.is_some() {
        banner(app, ui, "Editing message — Esc to cancel, Enter to save", |app| app.editing = None);
    }

    let suggestions = autocomplete(app, &text, &id);
    if !suggestions.is_empty() {
        Frame::new().fill(p.elevated).corner_radius(8).inner_margin(6).show(ui, |ui| {
            ui.set_width(ui.available_width());
            for (i, (label, hint, _)) in suggestions.iter().enumerate().take(8) {
                ui.horizontal(|ui| {
                    let r = ui.selectable_label(i == 0, RichText::new(label).strong());
                    ui.label(RichText::new(hint).small().color(p.faint));
                    if r.clicked() {
                        text = apply_completion(&text, &suggestions[i].2);
                    }
                });
            }
            ui.label(RichText::new("Tab to complete").small().color(p.faint));
        });
    }

    let mut send = false;
    let mut edit_last = false;
    let mut typed = false;
    let out = Frame::new().fill(p.elevated).corner_radius(10).inner_margin(Margin::symmetric(8, 6)).show(ui, |ui| {
        ui.horizontal(|ui| {
            let plus = widgets::icon_button(ui, &p, "➕", "Upload, poll…", false);
            egui::Popup::menu(&plus).show(|ui| {
                ui.set_min_width(170.0);
                if ui.button("📎  Upload a file").clicked() {
                    app.dialog = Some(Dialog::Upload { channel: id.clone(), path: String::new() });
                }
                if ui.button("📊  Create a poll").clicked() {
                    app.dialog = Some(Dialog::Poll { channel: id.clone(), thread_root: None, question: String::new(), options: vec![String::new(), String::new()] });
                }
            });
            let hint = if channel.is_dm() { format!("Message @{}", channel.name) } else { format!("Message #{}", channel.name) };
            let width = ui.available_width() - 40.0;
            // Enter sends, Shift+Enter inserts a newline.
            let has_focus = ui.memory(|m| m.focused() == Some(ui.scope_id().with("composer-edit")));
            if has_focus {
                ui.input_mut(|i| {
                    if consume_plain_enter(i) {
                        send = true;
                    }
                    if !suggestions.is_empty() && i.consume_key(Modifiers::NONE, Key::Tab) {
                        text = apply_completion(&text, &suggestions[0].2);
                    }
                    if text.is_empty() && i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                        edit_last = true;
                    }
                });
            }
            let mut edit = TextEdit::multiline(&mut text)
                .id(ui.scope_id().with("composer-edit"))
                .hint_text(hint)
                .desired_rows(1)
                .desired_width(width)
                .frame(egui::Frame::NONE)
                .lock_focus(true)
                .show(ui);
            typed = edit.response.changed();
            if app.focus_composer {
                edit.response.request_focus();
                let end = CCursor::new(text.chars().count());
                edit.state.cursor.set_char_range(Some(CCursorRange::one(end)));
                edit.state.store(ui.ctx(), edit.response.id);
                app.focus_composer = false;
            }
            let sticker = widgets::icon_button(ui, &p, "🎴", "Stickers", app.sticker_picker);
            sticker_picker(app, ui, &sticker, &id);
            if widgets::icon_button(ui, &p, "☺", "Emoji", app.emoji == Some(EmojiTarget::Composer)).clicked() {
                app.emoji = Some(EmojiTarget::Composer);
            }
        });
    });
    let _ = out;

    if typed && !text.is_empty() && !text.starts_with('/') {
        app.typing(&id);
    }
    if edit_last {
        let me = app.store.me_id().to_owned();
        if let Some(m) = app.store.timeline(&id).and_then(|t| {
            t.main().filter(|m| m.sender == me && !m.redacted && m.attachment.is_none() && m.kind == chatcraft_core::MessageKind::Text).last()
        }) {
            app.editing = Some((m.id.clone(), m.body.clone()));
            text = m.body.clone();
            app.focus_composer = true;
        }
    }
    if let Some(insert) = app.take_emoji_for(EmojiTarget::Composer) {
        text.push_str(&insert);
        app.focus_composer = true;
    }
    if send {
        let body = emoji::expand_shortcodes(&text);
        text.clear();
        app.submit(&id, body, None);
    }

    typing_line(app, ui, &id);
    if !text.is_empty() {
        app.drafts.insert(id, text);
    }
}

/// Consumes an Enter press without Shift. `consume_key(Modifiers::NONE, ..)`
/// is not enough: egui ignores extra Shift there, so Shift+Enter would send
/// instead of starting a new line.
fn consume_plain_enter(i: &mut egui::InputState) -> bool {
    let pos = i.events.iter().position(|e| {
        matches!(e, egui::Event::Key { key: Key::Enter, pressed: true, modifiers, .. }
            if !modifiers.shift && !modifiers.alt && !modifiers.command && !modifiers.ctrl)
    });
    match pos {
        Some(n) => {
            i.events.remove(n);
            true
        }
        None => false,
    }
}

pub fn thread(app: &mut ChatApp, ui: &mut Ui, channel: &str, root: &str) {
    let p = app.palette;
    let mut send = false;
    Frame::new().fill(p.elevated).corner_radius(10).inner_margin(Margin::symmetric(8, 6)).show(ui, |ui| {
        ui.horizontal(|ui| {
            let has_focus = ui.memory(|m| m.focused() == Some(ui.scope_id().with("thread-edit")));
            if has_focus && ui.input_mut(consume_plain_enter) {
                send = true;
            }
            ui.add(
                TextEdit::multiline(&mut app.thread_draft)
                    .id(ui.scope_id().with("thread-edit"))
                    .hint_text("Reply in thread")
                    .desired_rows(1)
                    .desired_width(ui.available_width() - 36.0)
                    .frame(egui::Frame::NONE),
            );
            if widgets::icon_button(ui, &p, "☺", "Emoji", false).clicked() {
                app.emoji = Some(EmojiTarget::Thread);
            }
        });
    });
    if let Some(e) = app.take_emoji_for(EmojiTarget::Thread) {
        app.thread_draft.push_str(&e);
    }
    if send {
        let body = emoji::expand_shortcodes(&std::mem::take(&mut app.thread_draft));
        app.submit(channel, body, Some(root.to_owned()));
    }
}

fn banner(app: &mut ChatApp, ui: &mut Ui, text: &str, on_close: impl FnOnce(&mut ChatApp)) {
    let p = app.palette;
    Frame::new().fill(p.hover).corner_radius(egui::CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 }).inner_margin(Margin::symmetric(12, 6)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(text).small().color(p.muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("×").clicked() {
                    on_close(app);
                }
            });
        });
    });
}

fn typing_line(app: &mut ChatApp, ui: &mut Ui, channel: &str) {
    let p = app.palette;
    let names: Vec<String> = app
        .store
        .typing
        .get(channel)
        .map(|v| v.iter().map(|u| app.store.display_name(u).to_owned()).collect())
        .unwrap_or_default();
    let text = match names.len() {
        0 => String::new(),
        1 => format!("{} is typing…", names[0]),
        2 => format!("{} and {} are typing…", names[0], names[1]),
        n => format!("{n} people are typing…"),
    };
    ui.label(RichText::new(if text.is_empty() { " ".into() } else { format!("✏ {text}") }).small().color(p.muted));
    if !text.is_empty() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
    }
}

/// (label, hint, replacement for the last word)
fn autocomplete(app: &ChatApp, text: &str, channel: &str) -> Vec<(String, String, String)> {
    if text.starts_with('/') && !text.contains(' ') {
        return slash::suggestions(text)
            .into_iter()
            .map(|c| (format!("/{} {}", c.name, c.args), c.help.to_owned(), format!("/{} ", c.name)))
            .collect();
    }
    let last = text.rsplit(char::is_whitespace).next().unwrap_or("");
    if let Some(q) = last.strip_prefix('@').filter(|q| !q.is_empty()) {
        let q = q.to_lowercase();
        let mut users: Vec<&str> = app
            .store
            .members
            .get(channel)
            .map(|m| m.iter().map(|m| m.user_id.as_str()).collect())
            .unwrap_or_else(|| app.store.users.keys().map(String::as_str).collect());
        users.sort();
        return users
            .into_iter()
            .filter(|u| u.to_lowercase().contains(&q) || app.store.display_name(u).to_lowercase().contains(&q))
            .take(8)
            .map(|u| (app.store.display_name(u).to_owned(), u.to_owned(), format!("{u} ")))
            .collect();
    }
    if let Some(q) = last.strip_prefix(':').filter(|q| q.len() >= 2 && !q.contains(':')) {
        return emoji::search(q).into_iter().take(8).map(|(e, n)| (format!("{e}  :{n}:"), String::new(), e.to_owned())).collect();
    }
    Vec::new()
}

fn apply_completion(text: &str, replacement: &str) -> String {
    if text.starts_with('/') && !text.contains(' ') {
        return replacement.to_owned();
    }
    let cut = text.rfind(char::is_whitespace).map(|i| i + 1).unwrap_or(0);
    format!("{}{}", &text[..cut], replacement)
}
