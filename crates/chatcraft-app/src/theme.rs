//! ChatCraft's own look: warm amber accents on layered slate.

use egui::{Color32, CornerRadius, Stroke, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeKind {
    #[default]
    Slate,
    Midnight,
    Paper,
}

impl ThemeKind {
    pub const ALL: [ThemeKind; 3] = [ThemeKind::Slate, ThemeKind::Midnight, ThemeKind::Paper];
    pub fn label(self) -> &'static str {
        match self {
            ThemeKind::Slate => "Slate",
            ThemeKind::Midnight => "Midnight",
            ThemeKind::Paper => "Paper",
        }
    }
}

/// Colours used by custom-painted widgets.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub rail: Color32,
    pub sidebar: Color32,
    pub chat: Color32,
    pub elevated: Color32,
    pub hover: Color32,
    pub selected: Color32,
    pub text: Color32,
    pub strong: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub teal: Color32,
    pub danger: Color32,
    pub mention_bg: Color32,
    pub code_bg: Color32,
    pub link: Color32,
    pub online: Color32,
    pub idle: Color32,
    pub dnd: Color32,
    pub dark: bool,
}

impl Palette {
    pub fn of(kind: ThemeKind) -> Self {
        let common = |p: Palette| p;
        match kind {
            ThemeKind::Slate => common(Palette {
                rail: hex(0x14161c),
                sidebar: hex(0x1b1e26),
                chat: hex(0x22262f),
                elevated: hex(0x2c313c),
                hover: hex(0x2a2e38),
                selected: hex(0x343a47),
                text: hex(0xd9dce3),
                strong: hex(0xf3f4f7),
                muted: hex(0x9aa1b2),
                faint: hex(0x6b7283),
                accent: hex(0xf2a541),
                accent_text: hex(0x1b1406),
                teal: hex(0x3fb5a3),
                danger: hex(0xe5484d),
                mention_bg: Color32::from_rgba_unmultiplied(242, 165, 65, 28),
                code_bg: hex(0x181a21),
                link: hex(0x6cc4ff),
                online: hex(0x3fb56b),
                idle: hex(0xf2c94c),
                dnd: hex(0xe5484d),
                dark: true,
            }),
            ThemeKind::Midnight => Palette {
                rail: hex(0x000000),
                sidebar: hex(0x0b0c10),
                chat: hex(0x101218),
                elevated: hex(0x1a1d25),
                hover: hex(0x171a21),
                selected: hex(0x222632),
                code_bg: hex(0x07080b),
                ..Palette::of(ThemeKind::Slate)
            },
            ThemeKind::Paper => Palette {
                rail: hex(0xe4e2dc),
                sidebar: hex(0xf0eee8),
                chat: hex(0xfbfaf7),
                elevated: hex(0xffffff),
                hover: hex(0xe9e6de),
                selected: hex(0xdedad0),
                text: hex(0x2b2d33),
                strong: hex(0x0f1014),
                muted: hex(0x666b78),
                faint: hex(0x9a9ea9),
                accent: hex(0xd9822b),
                accent_text: hex(0xffffff),
                teal: hex(0x2a8f80),
                danger: hex(0xc9353a),
                mention_bg: Color32::from_rgba_unmultiplied(217, 130, 43, 34),
                code_bg: hex(0xefece4),
                link: hex(0x1f6fb2),
                online: hex(0x2f9a57),
                idle: hex(0xc99a1c),
                dnd: hex(0xc9353a),
                dark: false,
            },
        }
    }

    pub fn presence(&self, p: chatcraft_core::Presence) -> Color32 {
        use chatcraft_core::Presence::*;
        match p {
            Online => self.online,
            Idle => self.idle,
            DoNotDisturb => self.dnd,
            Offline => self.faint,
        }
    }
}

pub const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// Deterministic colour for a user or server name (avatars, names).
pub fn name_color(seed: &str) -> Color32 {
    const COLORS: [u32; 8] = [0xf2a541, 0x3fb5a3, 0xe57373, 0x7e8cf0, 0xc77dda, 0x5cb85c, 0xf06292, 0x4fc3f7];
    let h = seed.bytes().fold(5381u32, |h, b| h.wrapping_mul(33) ^ b as u32);
    hex(COLORS[(h as usize) % COLORS.len()])
}

pub fn apply(ctx: &egui::Context, kind: ThemeKind, font_scale: f32) {
    let p = Palette::of(kind);
    let mut v = if p.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.chat;
    v.window_fill = p.elevated;
    v.extreme_bg_color = p.code_bg;
    v.faint_bg_color = p.hover;
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.link;
    v.selection.bg_fill = p.accent.gamma_multiply(0.45);
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_stroke = Stroke::new(1.0, p.selected);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(6);
    }
    // Buttons use weak_bg_fill; checkboxes, radio buttons and slider rails use
    // bg_fill, which must differ from window_fill or they vanish in dialogs.
    v.widgets.inactive.weak_bg_fill = p.elevated;
    v.widgets.inactive.bg_fill = p.selected;
    v.widgets.hovered.weak_bg_fill = p.selected;
    v.widgets.hovered.bg_fill = p.accent.gamma_multiply(0.45);
    v.widgets.active.weak_bg_fill = p.accent.gamma_multiply(0.6);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.hover);
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.interaction.selectable_labels = false;
    });
    ctx.set_zoom_factor(font_scale);
}
