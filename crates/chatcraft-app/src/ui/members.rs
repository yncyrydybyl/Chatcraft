//! Member list grouped by role and presence.

use egui::{Align2, RichText, Ui, vec2};

use chatcraft_core::{Member, Presence, Role};

use crate::app::{ChatApp, Dialog};
use crate::ui::widgets;

pub fn show(app: &mut ChatApp, ui: &mut Ui, channel: &str) {
    let p = app.palette;
    app.load_members_if_needed(channel);
    let Some(members) = app.store.members.get(channel).cloned() else {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new("Loading members…").color(p.faint));
        });
        return;
    };

    let presence = |app: &ChatApp, m: &Member| app.store.user(&m.user_id).map(|u| u.presence).unwrap_or(Presence::Offline);
    let mut groups: Vec<(String, Vec<Member>)> = Vec::new();
    for role in [Role::Admin, Role::Moderator, Role::Member] {
        let mut online: Vec<Member> =
            members.iter().filter(|m| m.role == role && presence(app, m) != Presence::Offline).cloned().collect();
        online.sort_by_key(|m| app.store.display_name(&m.user_id).to_lowercase());
        if !online.is_empty() {
            groups.push((format!("{} — {}", role.label(), online.len()), online));
        }
    }
    let mut offline: Vec<Member> = members.iter().filter(|m| presence(app, m) == Presence::Offline).cloned().collect();
    offline.sort_by_key(|m| app.store.display_name(&m.user_id).to_lowercase());
    if !offline.is_empty() {
        groups.push((format!("Offline — {}", offline.len()), offline));
    }

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (title, list) in groups {
            ui.add_space(10.0);
            widgets::section_header(ui, &p, &title, None);
            for m in list {
                row(app, ui, &m);
            }
        }
    });
}

fn row(app: &mut ChatApp, ui: &mut Ui, m: &Member) {
    let p = app.palette;
    let user = app.store.user(&m.user_id).cloned();
    let pres = user.as_ref().map(|u| u.presence).unwrap_or(Presence::Offline);
    let name = app.store.display_name(&m.user_id).to_owned();
    let (resp, rect) = widgets::row(ui, &p, 42.0, false);
    let av = egui::Rect::from_min_size(rect.left_top() + vec2(6.0, 5.0), vec2(32.0, 32.0));
    let img = user.as_ref().and_then(|u| u.avatar_url.clone()).and_then(|u| widgets::media_uri(app, ui.ctx(), &u));
    widgets::paint_avatar(ui, av, &p, &name, &m.user_id, img.as_deref(), Some(pres));
    let color = match (pres, m.role) {
        (Presence::Offline, _) => p.faint,
        (_, Role::Admin) => p.accent,
        (_, Role::Moderator) => p.teal,
        _ => p.text,
    };
    let status = user.as_ref().and_then(|u| u.status_msg.clone());
    let dy = if status.is_some() { -7.0 } else { 0.0 };
    widgets::text_at(ui, rect.left_center() + vec2(46.0, dy), Align2::LEFT_CENTER, widgets::ellipsize(&name, 22), 14.0, color, false);
    if let Some(s) = status {
        widgets::text_at(ui, rect.left_center() + vec2(46.0, 9.0), Align2::LEFT_CENTER, widgets::ellipsize(&s, 26), 11.0, p.faint, false);
    }
    if resp.on_hover_text(&m.user_id).clicked() {
        app.dialog = Some(Dialog::Profile { user: m.user_id.clone() });
    }
    let _ = RichText::new("");
}
