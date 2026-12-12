//! Render parsed chat Markdown with egui widgets.

use egui::{Color32, Frame, Margin, RichText, Sense, Stroke, Ui};

use chatcraft_core::markdown::{self, Block, Span, SpanKind};

use crate::app::{ChatApp, Dialog};

pub struct Ctx<'a> {
    pub id: &'a str,
    pub muted: bool,
    pub italic: bool,
}

pub fn render(app: &mut ChatApp, ui: &mut Ui, body: &str, cx: &Ctx<'_>) {
    let p = app.palette;
    for (bi, block) in markdown::parse(body).into_iter().enumerate() {
        match block {
            Block::Paragraph(spans) => spans_ui(app, ui, &spans, cx, bi),
            Block::Quote(spans) => {
                let resp = Frame::new().inner_margin(Margin { left: 12, right: 0, top: 2, bottom: 2 }).show(ui, |ui| {
                    spans_ui(app, ui, &spans, cx, bi);
                });
                let r = resp.response.rect;
                ui.painter().line_segment([r.left_top(), r.left_bottom()], Stroke::new(3.0, p.faint));
            }
            Block::Code { lang, code } => {
                Frame::new().fill(p.code_bg).corner_radius(6).inner_margin(Margin::same(10)).show(ui, |ui| {
                    ui.set_width(ui.available_width().min(720.0));
                    ui.horizontal(|ui| {
                        if let Some(l) = &lang {
                            ui.label(RichText::new(l).small().color(p.faint));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            if ui.small_button("Copy").clicked() {
                                ui.ctx().copy_text(code.clone());
                                app.toast(false, "Copied code to clipboard");
                            }
                        });
                    });
                    ui.add(egui::Label::new(RichText::new(&code).monospace().color(p.text)).wrap());
                });
            }
        }
    }
}

fn spans_ui(app: &mut ChatApp, ui: &mut Ui, spans: &[Span], cx: &Ctx<'_>, block: usize) {
    let p = app.palette;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (i, span) in spans.iter().enumerate() {
            let mut t = RichText::new(&span.text).color(if cx.muted { p.muted } else { p.text });
            if span.style.bold {
                t = t.strong().color(p.strong);
            }
            if span.style.italic || cx.italic {
                t = t.italics();
            }
            if span.style.strike {
                t = t.strikethrough();
            }
            if span.style.code {
                t = t.code().background_color(p.code_bg);
            }
            match &span.kind {
                SpanKind::Link(url) => {
                    ui.hyperlink_to(t.color(p.link), url).on_hover_text(url);
                }
                SpanKind::Mention(user) => {
                    let me = app.store.me_id() == user;
                    let name = format!("@{}", app.store.display_name(user));
                    let bg = if me { p.accent.gamma_multiply(0.35) } else { p.teal.gamma_multiply(0.25) };
                    let color = if me { p.strong } else { p.teal };
                    let r = ui.add(
                        egui::Label::new(RichText::new(name).color(color).background_color(bg)).sense(Sense::click()),
                    );
                    if r.on_hover_text(user).clicked() {
                        app.dialog = Some(Dialog::Profile { user: user.clone() });
                    }
                }
                SpanKind::Text if span.style.spoiler => {
                    let id = ui.scope_id().with((cx.id, block, i, "spoiler"));
                    let shown = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
                    let t = if shown { t.background_color(p.hover) } else { t.color(Color32::TRANSPARENT).background_color(p.faint) };
                    let r = ui.add(egui::Label::new(t).sense(Sense::click()));
                    if r.on_hover_text(if shown { "" } else { "Spoiler: click to reveal" }).clicked() {
                        ui.data_mut(|d| d.insert_temp(id, !shown));
                    }
                }
                SpanKind::Text => {
                    ui.add(egui::Label::new(t).wrap());
                }
            }
        }
    });
}
