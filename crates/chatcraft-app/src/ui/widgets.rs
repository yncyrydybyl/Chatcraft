//! Small reusable widgets: avatars, badges, icon buttons.

use egui::{Align2, Color32, CornerRadius, FontId, Rect, Response, RichText, Sense, Stroke, Ui, Vec2, vec2};

use chatcraft_core::{MediaState, Presence};

use crate::app::ChatApp;
use crate::theme::{Palette, name_color};

/// First grapheme-ish of a name, uppercased.
pub fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split(|c: char| c.is_whitespace() || c == '-' || c == '_').filter(|w| !w.is_empty()).collect();
    let mut s: String = words.iter().take(2).filter_map(|w| w.chars().next()).collect();
    if s.is_empty() {
        s = name.chars().find(|c| c.is_alphanumeric()).map(String::from).unwrap_or_else(|| "?".into());
    }
    s.to_uppercase()
}

/// Ask for media and return an image URI once it is ready.
pub fn media_uri(app: &mut ChatApp, ctx: &egui::Context, url: &str) -> Option<String> {
    let uri = format!("bytes://{url}");
    match app.store.media.get(url) {
        Some(MediaState::Ready(bytes)) => {
            if app.registered_media.insert(url.to_owned()) {
                ctx.include_bytes(uri.clone(), bytes.as_slice().to_vec());
            }
            Some(uri)
        }
        Some(_) => None,
        None => {
            if app.store.want_media(url) {
                app.send(chatcraft_core::Command::FetchMedia { url: url.to_owned() });
            }
            None
        }
    }
}

/// Circle avatar with initials (or the picture once loaded) and presence dot.
pub fn avatar(
    app: &mut ChatApp,
    ui: &mut Ui,
    size: f32,
    name: &str,
    seed: &str,
    url: Option<&str>,
    presence: Option<Presence>,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let img = url.and_then(|u| media_uri(app, ui.ctx(), u));
    paint_avatar(ui, rect, &app.palette, name, seed, img.as_deref(), presence);
    resp
}

pub fn paint_avatar(ui: &Ui, rect: Rect, p: &Palette, name: &str, seed: &str, img: Option<&str>, presence: Option<Presence>) {
    let size = rect.width();
    let painter = ui.painter();
    match img {
        Some(uri) => {
            egui::Image::new(uri.to_owned()).corner_radius(CornerRadius::same((size / 2.0) as u8)).paint_at(ui, rect);
        }
        None => {
            painter.circle_filled(rect.center(), size / 2.0, name_color(seed));
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                initials(name),
                FontId::proportional(size * 0.4),
                Color32::from_black_alpha(200),
            );
        }
    }
    if let Some(pr) = presence {
        let r = (size * 0.16).max(4.0);
        let c = rect.right_bottom() - vec2(r, r) + vec2(1.0, 1.0);
        painter.circle(c, r, p.presence(pr), Stroke::new(r * 0.6, p.sidebar));
    }
}

/// Rounded-square server icon used in the rail.
pub fn server_icon(ui: &mut Ui, p: &Palette, name: &str, seed: &str, img: Option<&str>, selected: bool) -> Response {
    let size = 48.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hovered = resp.hovered();
    let radius = if selected || hovered { 16 } else { 24 };
    match img {
        Some(uri) => {
            egui::Image::new(uri.to_owned()).corner_radius(CornerRadius::same(radius)).paint_at(ui, rect);
        }
        None => {
            let fill = if selected || hovered { name_color(seed) } else { p.elevated };
            ui.painter().rect_filled(rect, CornerRadius::same(radius), fill);
            let text = if selected || hovered { Color32::from_black_alpha(210) } else { p.strong };
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, initials(name), FontId::proportional(17.0), text);
        }
    }
    resp
}

/// Red pill with a count.
pub fn badge(ui: &Ui, p: &Palette, anchor: egui::Pos2, count: u32) {
    let text = if count > 99 { "99+".to_owned() } else { count.to_string() };
    let galley = ui.painter().layout_no_wrap(text, FontId::proportional(11.0), Color32::WHITE);
    let w = (galley.size().x + 10.0).max(18.0);
    let rect = Rect::from_center_size(anchor, vec2(w, 18.0));
    ui.painter().rect(rect, CornerRadius::same(9), p.danger, Stroke::new(3.0, p.rail), egui::StrokeKind::Outside);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, Color32::WHITE);
}

/// Frameless icon button with hover highlight and tooltip.
pub fn icon_button(ui: &mut Ui, p: &Palette, icon: &str, tip: &str, active: bool) -> Response {
    let color = if active { p.strong } else { p.muted };
    let resp = ui.add(egui::Button::new(RichText::new(icon).size(16.0).color(color)).frame(false).min_size(vec2(28.0, 28.0)));
    if resp.hovered() {
        ui.painter().rect_filled(resp.rect, CornerRadius::same(6), p.hover.gamma_multiply(0.8));
        ui.painter().text(resp.rect.center(), Align2::CENTER_CENTER, icon, FontId::proportional(16.0), p.strong);
    }
    // Give screen readers the human label instead of the bare emoji glyph.
    let label = tip.to_owned();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, &label));
    resp.on_hover_text(tip)
}

/// A muted section header like "TEXT CHANNELS".
pub fn section_header(ui: &mut Ui, p: &Palette, text: &str, collapsed: Option<bool>) -> Response {
    let arrow = match collapsed {
        Some(true) => "▶ ",
        Some(false) => "▼ ",
        None => "",
    };
    ui.add(
        egui::Label::new(RichText::new(format!("{arrow}{}", text.to_uppercase())).size(11.5).strong().color(p.faint))
            .sense(Sense::click()),
    )
}

/// Full-width selectable row; returns (response, rect).
pub fn row(ui: &mut Ui, p: &Palette, height: f32, selected: bool) -> (Response, Rect) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let fill = if selected {
        p.selected
    } else if resp.hovered() {
        p.hover
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    (resp, rect)
}

pub fn text_at(ui: &Ui, pos: egui::Pos2, align: Align2, text: impl ToString, size: f32, color: Color32, strong: bool) -> Rect {
    let font = if strong { FontId::new(size, egui::FontFamily::Proportional) } else { FontId::proportional(size) };
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, color);
    let rect = align.anchor_size(pos, galley.size());
    ui.painter().galley(rect.min, galley, color);
    rect
}

/// Truncate to `max` characters with an ellipsis.
pub fn ellipsize(s: &str, max: usize) -> String {
    let one_line = s.lines().next().unwrap_or("");
    if one_line.chars().count() <= max && one_line.len() == s.len() {
        return s.to_owned();
    }
    let mut t: String = one_line.chars().take(max).collect();
    t.push('…');
    t
}

pub fn presence_dot(ui: &mut Ui, p: &Palette, presence: Presence) {
    let (rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.5, p.presence(presence));
}
