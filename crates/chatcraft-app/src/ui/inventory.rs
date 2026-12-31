//! The inventory of a channel: crates, what is in them and where they are.
//! Fills the whole window, so it also works on a phone-sized screen.

use std::{
    collections::{BTreeMap, VecDeque},
    sync::Arc,
};

use chatcraft_core::{
    Command, Picture,
    inventory::{Change, Index, Inventory, InventoryState},
};
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Frame, Key, Layout, Margin, Rect, RichText, Sense, TextEdit, Ui, pos2, text::LayoutJob,
    text::TextWrapping, vec2,
};
use web_time::Instant;

use crate::app::{BackendKind, ChatApp, now_ms};
use crate::theme::{Palette, name_color};
use crate::ui::widgets;

const ROW: f32 = 66.0;
/// Pictures of crates kept in graphics memory while scrolling.
const KEEP_PREVIEWS: usize = 80;

/// What the person is looking at and typing. The inventory itself is in the store.
#[derive(Default)]
pub struct View {
    pub channel: Option<String>,
    query: String,
    place: Option<String>,
    selected: Option<String>,
    focus_search: bool,
    /// Put the cursor into the name of a new crate.
    focus_name: bool,
    search_field: Option<egui::Id>,
    scroll_to_selected: bool,

    index: Index,
    built_from: Option<Arc<Inventory>>,
    places: Vec<(String, usize)>,
    rows: Vec<usize>,
    rows_for: Option<(String, Option<String>)>,
    search_ms: f64,
    previews: VecDeque<String>,

    move_to: String,
    form: Option<Form>,
    new_item: ItemForm,
    photo_path: Option<String>,
    import_path: Option<String>,
    confirm_delete: bool,
    /// Takes the last move or deletion back.
    undo: Option<(String, Change)>,
    photo: Option<(String, String)>,
}

enum Form {
    Crate { name: String, note: String, tags: String },
    Item { id: String, item: ItemForm },
}

#[derive(Clone, Default)]
struct ItemForm {
    name: String,
    qty: String,
    note: String,
}

impl View {
    pub fn open(channel: &str, query: String) -> Self {
        View { channel: Some(channel.to_owned()), query, focus_search: true, ..Default::default() }
    }

    fn select(&mut self, id: Option<String>) {
        if self.selected != id {
            self.selected = id;
            self.move_to.clear();
            self.form = None;
            self.new_item = ItemForm::default();
            self.photo_path = None;
            self.confirm_delete = false;
            self.photo = None;
        }
    }

    /// Bring index and result list up to date if something changed.
    fn refresh(&mut self, inventory: &Arc<Inventory>) {
        if !self.built_from.as_ref().is_some_and(|b| Arc::ptr_eq(b, inventory)) {
            self.index.update(inventory);
            self.built_from = Some(inventory.clone());
            self.rows_for = None;
            let mut places: BTreeMap<&str, usize> = BTreeMap::new();
            for c in self.index.crates() {
                *places.entry(inventory.get(&c.id, "place").unwrap_or_default()).or_default() += 1;
            }
            self.places = places.into_iter().filter(|(p, _)| !p.is_empty()).map(|(p, n)| (p.to_owned(), n)).collect();
            self.places.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            if self.selected.as_deref().is_some_and(|id| self.index.crate_by_id(id).is_none()) {
                self.select(None);
            }
        }
        let wanted = (self.query.clone(), self.place.clone());
        if self.rows_for.as_ref() != Some(&wanted) {
            let started = Instant::now();
            self.rows = self.index.search_words(&self.query);
            self.search_ms = started.elapsed().as_secs_f64() * 1000.0;
            let crates = self.index.crates();
            if let Some(place) = &self.place {
                self.rows.retain(|n| inventory.get(&crates[*n].id, "place") == Some(place));
            }
            // A hit in the number or name counts more than one in the contents.
            let query = self.query.trim().to_lowercase();
            if !query.is_empty() {
                self.rows.sort_by_key(|n| {
                    let id = &crates[*n].id;
                    let name = inventory.get(id, "name").unwrap_or_default().to_lowercase();
                    (id.to_lowercase() != query, !name.contains(&query), *n)
                });
            }
            self.rows_for = Some(wanted);
        }
    }
}

/// While the Matrix client around this page has not said anything yet.
pub fn connecting(app: &mut ChatApp, ui: &mut Ui) {
    let p = app.palette;
    egui::CentralPanel::no_frame().frame(Frame::new().fill(p.chat).inner_margin(24)).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() / 4.0);
            ui.label(RichText::new("📦").size(48.0).color(p.strong));
            match &app.store.login_error {
                Some(e) => ui.label(RichText::new(e).color(p.strong)),
                None => {
                    ui.spinner();
                    ui.label(RichText::new("Allow the permissions your Matrix client asks for. The inventory opens after that.").color(p.muted))
                }
            };
        });
    });
}

pub fn show(app: &mut ChatApp, ui: &mut Ui) {
    // Taken out so that drawing may use the app and the view side by side.
    let mut view = std::mem::take(&mut app.inventory);
    let Some(channel) = view.channel.clone() else { return };
    if !app.store.channels.contains_key(&channel) {
        return;
    }
    let mut open = true;
    let state = app.store.inventories.get(&channel).cloned();
    match state {
        Some(InventoryState::Ready { inventory, keeper, warning }) => {
            view.refresh(&inventory);
            Screen { app, view: &mut view, inventory: &inventory, channel: &channel, keeper }.show(ui, warning, &mut open);
        }
        other => without_inventory(app, ui, &channel, other, &mut open),
    }
    if open {
        app.inventory = view;
    }
}

fn without_inventory(app: &mut ChatApp, ui: &mut Ui, channel: &str, state: Option<InventoryState>, open: &mut bool) {
    let p = app.palette;
    let name = app.store.channels.get(channel).map(|c| c.name.clone()).unwrap_or_default();
    let alone = app.backend_kind == BackendKind::Widget;
    if !alone && ui.input(|i| i.key_pressed(Key::Escape)) {
        *open = false;
    }
    Frame::new().inner_margin(16).show(ui, |ui| {
        if !alone && ui.button("← Chat").clicked() {
            *open = false;
        }
        ui.vertical_centered(|ui| {
            ui.set_max_width(440.0);
            ui.add_space(ui.available_height() / 4.0);
            ui.label(RichText::new("📦").size(48.0).color(p.strong));
            let heading = |ui: &mut Ui, text: String| ui.label(RichText::new(text).size(20.0).strong().color(p.strong));
            match state {
                None => {
                    heading(ui, "Opening the inventory…".into());
                    ui.spinner();
                }
                Some(InventoryState::Missing { can_create }) => {
                    heading(ui, format!("No inventory in {name} yet"));
                    if can_create {
                        ui.label(RichText::new("Everyone in this channel will see the crates and can move them. Moderators can change everything.").color(p.muted));
                        ui.add_space(8.0);
                        if !app.store.channels.get(channel).is_some_and(|c| c.encrypted) {
                            ui.label(RichText::new("This also turns on encryption for the channel. That cannot be undone.").color(p.idle));
                            ui.add_space(8.0);
                        }
                        if primary(ui, &p, "Start an inventory").clicked() {
                            app.store.inventories.remove(channel);
                            app.send(Command::InventoryCreate { channel: channel.to_owned() });
                        }
                    } else {
                        ui.label(RichText::new("A moderator of this channel can start one.").color(p.muted));
                    }
                }
                Some(InventoryState::Failed(e)) => {
                    heading(ui, "The inventory did not open".into());
                    ui.label(RichText::new(e).color(p.muted));
                    ui.add_space(8.0);
                    if ui.button("Try again").clicked() {
                        app.store.inventories.remove(channel);
                        app.send(Command::InventoryOpen { channel: channel.to_owned() });
                    }
                }
                Some(InventoryState::Ready { .. }) => {}
            }
        });
    });
}

struct Screen<'a> {
    app: &'a mut ChatApp,
    view: &'a mut View,
    inventory: &'a Inventory,
    channel: &'a str,
    keeper: bool,
}

impl Screen<'_> {
    fn get(&self, id: &str, field: &str) -> &str {
        self.inventory.get(id, field).unwrap_or_default()
    }

    fn change(&mut self, changes: Vec<Change>) {
        self.app.send(Command::InventoryChange { channel: self.channel.to_owned(), changes });
    }

    /// Files can only be read from disk where the native backend runs.
    fn files(&self) -> bool {
        self.keeper && self.app.backend_kind == BackendKind::Matrix
    }

    fn may_add_photos(&self) -> bool {
        self.files() || self.keeper && self.alone()
    }

    /// As a widget, there is no chat to go back to.
    fn alone(&self) -> bool {
        self.app.backend_kind == BackendKind::Widget
    }

    fn show(&mut self, ui: &mut Ui, warning: Option<String>, open: &mut bool) {
        let p = self.app.palette;
        let wide = ui.available_width() >= 760.0;
        self.keys(ui, open);
        let detail_only = !wide && self.view.selected.is_some();

        if !detail_only {
            egui::Panel::top("inventory-header")
                .show_separator_line(false)
                .frame(Frame::new().fill(p.sidebar).inner_margin(Margin::symmetric(12, 10)))
                .show(ui, |ui| self.header(ui, warning, open));
        }
        if wide {
            egui::Panel::left("inventory-list")
                .default_size(400.0)
                .size_range(300.0..=560.0)
                .resizable(true)
                .show_separator_line(false)
                .frame(Frame::new().fill(p.sidebar).inner_margin(Margin { left: 8, right: 4, top: 0, bottom: 0 }))
                .show(ui, |ui| self.list(ui));
        }
        egui::CentralPanel::no_frame().frame(Frame::new().fill(p.chat)).show(ui, |ui| {
            if wide || detail_only {
                self.detail(ui, !wide);
            } else {
                self.list(ui);
            }
        });
        self.large_photo(ui);
        self.dropped_photos(ui);
    }

    fn keys(&mut self, ui: &Ui, open: &mut bool) {
        if self.app.dialog.is_some() {
            return;
        }
        let (esc, up, down) = ui.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown)));
        if esc {
            // Close the innermost thing that is open.
            let closed = self.view.photo.take().is_some()
                || self.view.form.take().is_some()
                || self.view.photo_path.take().is_some()
                || self.view.import_path.take().is_some();
            if closed {
                // Enough for one key press.
            } else if self.view.selected.is_some() {
                self.view.select(None);
            } else if !self.view.query.is_empty() {
                self.view.query.clear();
            } else if !self.alone() {
                *open = false;
            }
        }
        // Not while typing somewhere else, such as a new item.
        let free = ui.memory(|m| m.focused()).is_none_or(|f| Some(f) == self.view.search_field);
        if (up || down) && free && self.view.form.is_none() && !self.view.rows.is_empty() {
            let crates = self.view.index.crates();
            let at = self.view.rows.iter().position(|n| Some(&crates[*n].id) == self.view.selected.as_ref());
            let next = match at {
                Some(at) if down => (at + 1).min(self.view.rows.len() - 1),
                Some(at) => at.saturating_sub(1),
                None => 0,
            };
            let id = crates[self.view.rows[next]].id.clone();
            self.view.select(Some(id));
            self.view.scroll_to_selected = true;
        }
    }

    fn header(&mut self, ui: &mut Ui, warning: Option<String>, open: &mut bool) {
        let p = self.app.palette;
        ui.horizontal(|ui| {
            if !self.alone() && ui.button("← Chat").clicked() {
                *open = false;
            }
            let name = self.app.store.channels.get(self.channel).map(|c| c.name.as_str()).unwrap_or_default();
            ui.label(RichText::new(format!("📦 {name}")).size(17.0).strong().color(p.strong));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.keeper && primary(ui, &p, "+ New crate").clicked() {
                    self.new_crate();
                }
                if self.files() && ui.button("Import…").clicked() {
                    self.view.import_path = Some(String::new());
                }
            });
        });
        ui.add_space(6.0);
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 32.0), Layout::right_to_left(Align::Center), |ui| {
            egui::ComboBox::from_id_salt("place-filter")
                .width(140.0)
                .truncate()
                .selected_text(self.view.place.as_deref().unwrap_or("All places"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.view.place, None, "All places");
                    for (place, n) in &self.view.places {
                        ui.selectable_value(&mut self.view.place, Some(place.clone()), format!("{place} ({n})"));
                    }
                });
            let search = ui.add(
                TextEdit::singleline(&mut self.view.query)
                    .hint_text("🔍 Search crates, contents, places, notes")
                    .margin(Margin::symmetric(10, 7))
                    .desired_width(ui.available_width()),
            );
            self.view.search_field = Some(search.id);
            if std::mem::take(&mut self.view.focus_search) {
                search.request_focus();
            }
        });
        if let Some(mut path) = self.view.import_path.take() {
            let mut keep = true;
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let field = ui.add(TextEdit::singleline(&mut path).hint_text("/home/me/crates.json").desired_width((ui.available_width() - 160.0).max(100.0)));
                if path.is_empty() {
                    field.request_focus();
                }
                if ui.add_enabled(!path.trim().is_empty(), egui::Button::new("Import")).clicked() {
                    self.app.send(Command::InventoryImport { channel: self.channel.to_owned(), path: path.trim().to_owned() });
                    keep = false;
                }
                keep &= !ui.button("Cancel").clicked();
            });
            if keep {
                self.view.import_path = Some(path);
            }
        }
        // The query may just have changed; count what will be shown.
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let total = self.view.index.crates().len();
            let text = if self.view.query.trim().is_empty() && self.view.place.is_none() {
                format!("{total} crates")
            } else {
                format!("{} of {total} crates, searched in {:.2} ms", self.view.rows.len(), self.view.search_ms)
            };
            ui.label(RichText::new(text).size(12.0).color(p.muted));
            if let Some(what) = self.app.store.inventory_busy.get(self.channel) {
                ui.spinner();
                ui.label(RichText::new(what).size(12.0).color(p.muted));
            }
            self.undo(ui, None);
        });
        if let Some(warning) = warning {
            ui.label(RichText::new(warning).size(12.0).color(p.idle));
        }
    }

    // ------------------------------------------------------------------ list

    fn list(&mut self, ui: &mut Ui) {
        let p = self.app.palette;
        if self.view.rows.is_empty() {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                let text = if self.view.index.crates().is_empty() { "No crates yet. Add the first one." } else { "Nothing found." };
                ui.label(RichText::new(text).color(p.muted));
            });
            return;
        }
        let query = self.view.query.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt("crates").show_viewport(ui, |ui, viewport| {
            let (left, top, width) = (ui.max_rect().left(), ui.max_rect().top(), ui.available_width());
            let row_rect = |n: usize| Rect::from_min_size(pos2(left, top + n as f32 * ROW), vec2(width, ROW));
            let count = self.view.rows.len();
            ui.allocate_rect(Rect::from_min_size(pos2(left, top), vec2(width, count as f32 * ROW)), Sense::hover());
            if self.view.scroll_to_selected {
                let crates = self.view.index.crates();
                if let Some(n) = self.view.rows.iter().position(|n| Some(&crates[*n].id) == self.view.selected.as_ref()) {
                    ui.scroll_to_rect(row_rect(n), None);
                    self.view.scroll_to_selected = false;
                }
            }
            let first = (viewport.min.y / ROW).max(0.0) as usize;
            let last = ((viewport.max.y / ROW).ceil().max(0.0) as usize).min(count);
            for n in first..last {
                self.row(ui, row_rect(n), self.view.rows[n], &words);
            }
        });
    }

    fn row(&mut self, ui: &mut Ui, rect: Rect, at: usize, words: &[&str]) {
        let p = self.app.palette;
        let entry = &self.view.index.crates()[at];
        let id = entry.id.clone();
        let name = self.get(&id, "name").to_owned();
        let place = match self.get(&id, "holder") {
            "" => self.get(&id, "place").to_owned(),
            who => format!("with {}", self.app.store.display_name(who)),
        };
        let hit = |id: &str| {
            let text = format!("{}\n{}", self.get(id, "name"), self.get(id, "note")).to_lowercase();
            words.iter().any(|w| text.contains(w))
        };
        let mut hits: Vec<&str> = entry.items.iter().filter(|i| hit(i)).map(|i| self.get(i, "name")).collect();
        hits.sort_unstable();
        hits.dedup();
        let (contents, color) = if hits.is_empty() {
            (format!("{} items", entry.items.len()), p.faint)
        } else {
            (hits.join(", "), p.teal)
        };
        let thumb = entry.photos.first().map(|f| self.get(f, "thumb").to_owned());

        let resp = ui.interact(rect, ui.scope_id().with(&id), Sense::click());
        let label = format!("Crate {id}, {name}, {place}");
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, &label));
        let selected = self.view.selected.as_ref() == Some(&id);
        let fill = if selected { p.selected } else if resp.hovered() { p.hover } else { Color32::TRANSPARENT };
        ui.painter().rect_filled(rect.shrink2(vec2(2.0, 1.0)), 8, fill);

        let picture = Rect::from_min_size(rect.min + vec2(8.0, 7.0), vec2(52.0, 52.0));
        self.picture(ui, picture, &name, thumb.as_deref());
        let x = picture.right() + 10.0;
        let right = rect.right() - 10.0;
        let code = widgets::text_at(ui, pos2(right, rect.top() + 9.0), Align2::RIGHT_TOP, &id, 12.0, p.faint, false);
        line(ui, x, rect.top() + 7.0, code.left() - x - 8.0, &name, 15.0, p.strong);
        line(ui, x, rect.top() + 27.0, right - x, &place, 13.0, p.text);
        line(ui, x, rect.top() + 45.0, right - x, &contents, 12.0, color);
        if resp.clicked() {
            self.view.select(Some(id));
        }
    }

    /// The photo, or a coloured tile while there is none.
    fn picture(&mut self, ui: &mut Ui, rect: Rect, name: &str, url: Option<&str>) {
        match url.and_then(|u| Some((u, widgets::media_uri(self.app, ui.ctx(), u)?))) {
            Some((url, uri)) => {
                let mut image = egui::Image::new(uri).corner_radius(CornerRadius::same(6));
                // Fill the frame and cut off what does not fit.
                if let Ok(size) = image.load_for_size(ui.ctx(), rect.size()).map(|t| t.size())
                    && let Some(size) = size
                {
                    let part = rect.size() / size;
                    image = image.uv(Rect::from_center_size(pos2(0.5, 0.5), part / part.max_elem()));
                }
                image.paint_at(ui, rect);
                self.keep_preview(ui.ctx(), url);
            }
            None => {
                ui.painter().rect_filled(rect, 6, name_color(name.trim_end_matches(|c: char| c.is_numeric() || c == ' ')));
                let font = FontId::proportional(rect.height() * 0.36);
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, widgets::initials(name), font, Color32::from_black_alpha(200));
            }
        }
    }

    /// Remember a preview as just used and free the one unused for longest.
    fn keep_preview(&mut self, ctx: &egui::Context, url: &str) {
        let previews = &mut self.view.previews;
        if let Some(at) = previews.iter().position(|u| u == url) {
            previews.remove(at);
        }
        previews.push_back(url.to_owned());
        if previews.len() > KEEP_PREVIEWS
            && let Some(old) = previews.pop_front()
        {
            ctx.forget_image(&format!("bytes://{old}"));
            self.app.registered_media.remove(&old);
        }
    }

    // ---------------------------------------------------------------- detail

    fn detail(&mut self, ui: &mut Ui, back: bool) {
        let p = self.app.palette;
        let Some(id) = self.view.selected.clone() else {
            ui.centered_and_justified(|ui| ui.label(RichText::new("Pick a crate on the left, or type to search.").color(p.muted)));
            return;
        };
        let Some(entry) = self.view.index.crate_by_id(&id) else { return };
        let (items, photos) = (entry.items.clone(), entry.photos.clone());
        egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt(("crate", &id)).show(ui, |ui| {
            Frame::new().inner_margin(Margin::symmetric(20, 14)).show(ui, |ui| {
                ui.set_max_width(ui.available_width().min(760.0));
                if back && ui.button("← All crates").clicked() {
                    self.view.select(None);
                    return;
                }
                self.title(ui, &id);
                ui.add_space(10.0);
                self.whereabouts(ui, &id);
                ui.add_space(14.0);
                self.photos(ui, &id, &photos);
                self.items(ui, &id, &items);
            });
        });
    }

    fn title(&mut self, ui: &mut Ui, id: &str) {
        let p = self.app.palette;
        if let Some(Form::Crate { mut name, mut note, mut tags }) = self.view.form.take_if(|f| matches!(f, Form::Crate { .. })) {
            let mut done = false;
            ui.label(RichText::new(format!("Crate {id}")).monospace().color(p.muted));
            ui.label(RichText::new("Name").size(12.0).color(p.muted));
            let field = ui.add(TextEdit::singleline(&mut name).desired_width(f32::INFINITY));
            if std::mem::take(&mut self.view.focus_name) {
                field.request_focus();
            }
            ui.label(RichText::new("Note").size(12.0).color(p.muted));
            ui.add(TextEdit::multiline(&mut note).desired_rows(2).desired_width(f32::INFINITY));
            ui.label(RichText::new("Tags, separated by commas").size(12.0).color(p.muted));
            ui.add(TextEdit::singleline(&mut tags).desired_width(f32::INFINITY));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.add_enabled_ui(!name.trim().is_empty(), |ui| primary(ui, &p, "Save")).inner.clicked() {
                    let tags: Vec<&str> = tags.split(',').map(str::trim).filter(|t| !t.is_empty()).collect();
                    self.save(id, &[("name", name.trim()), ("note", note.trim()), ("tags", &tags.join("\n"))]);
                    done = true;
                }
                done |= ui.button("Cancel").clicked();
            });
            if !done {
                self.view.form = Some(Form::Crate { name, note, tags });
            }
            return;
        }
        ui.horizontal_top(|ui| {
            ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                if self.keeper {
                    if self.view.confirm_delete {
                        self.view.confirm_delete = !ui.button("Keep").clicked();
                        if ui.add(egui::Button::new(RichText::new("Delete crate").color(Color32::WHITE)).fill(p.danger)).clicked() {
                            self.change(vec![Change::new(id, &[("deleted", "1")])]);
                            self.view.undo = Some((format!("{id} deleted."), Change::new(id, &[("deleted", "")])));
                            self.view.confirm_delete = false;
                        }
                    } else {
                        if ui.button("Delete…").clicked() {
                            self.view.confirm_delete = true;
                        }
                        if ui.button("Edit").clicked() {
                            self.view.form = Some(Form::Crate {
                                name: self.get(id, "name").to_owned(),
                                note: self.get(id, "note").to_owned(),
                                tags: self.get(id, "tags").replace('\n', ", "),
                            });
                        }
                    }
                }
                ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                    ui.add(egui::Label::new(RichText::new(self.get(id, "name")).size(24.0).strong().color(p.strong)).wrap());
                    ui.label(RichText::new(format!("Crate {id}")).monospace().color(p.muted));
                });
            });
        });
        let note = self.get(id, "note");
        if !note.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(note).color(p.text));
        }
        let tags = self.get(id, "tags").to_owned();
        if !tags.is_empty() {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for tag in tags.lines() {
                    if ui.add(egui::Button::new(RichText::new(tag).size(12.0).color(p.link)).small()).on_hover_text("Search for this tag").clicked() {
                        self.view.query = tag.to_owned();
                    }
                }
            });
        }
    }

    /// Send only the fields that differ.
    fn save(&mut self, id: &str, fields: &[(&str, &str)]) {
        let new: Vec<_> = fields.iter().copied().filter(|(k, v)| self.get(id, k) != *v).collect();
        if !new.is_empty() {
            self.change(vec![Change::new(id, &new)]);
        }
    }

    fn whereabouts(&mut self, ui: &mut Ui, id: &str) {
        let p = self.app.palette;
        let me = self.app.store.me_id().to_owned();
        let (place, holder) = (self.get(id, "place").to_owned(), self.get(id, "holder").to_owned());
        Frame::new().fill(p.elevated).corner_radius(10).inner_margin(14).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let title = match (holder.as_str(), place.as_str()) {
                ("", "") => "Place unknown".to_owned(),
                ("", place) => place.to_owned(),
                (who, _) if who == me => "With you".to_owned(),
                (who, _) => format!("With {}", self.app.store.display_name(who)),
            };
            ui.label(RichText::new(title).size(20.0).strong().color(p.strong));
            let last = ["place", "holder"].iter().filter_map(|f| self.inventory.changed(id, f)).max_by_key(|(_, at)| *at);
            if let Some((who, at)) = last {
                let belongs = if holder.is_empty() || place.is_empty() { String::new() } else { format!(" · belongs at {place}") };
                ui.label(RichText::new(format!("{}, {}{belongs}", self.app.store.display_name(who), ago(at))).size(12.0).color(p.muted));
            }
            ui.add_space(8.0);
            let mut target = None;
            ui.horizontal_wrapped(|ui| {
                let field = ui.add(TextEdit::singleline(&mut self.view.move_to).hint_text("New place").desired_width(200.0));
                let entered = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                let typed = self.view.move_to.trim().to_owned();
                if (ui.add_enabled_ui(!typed.is_empty(), |ui| primary(ui, &p, "Move here")).inner.clicked() || entered) && !typed.is_empty() {
                    target = Some(typed);
                }
                if holder != me {
                    if quiet(ui, &p, "I have it").clicked() {
                        self.change(vec![Change::new(id, &[("holder", &me)])]);
                    }
                } else if quiet(ui, &p, "Put it back").on_hover_text(format!("Back to {place}")).clicked() {
                    self.change(vec![Change::new(id, &[("holder", "")])]);
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let typed = self.view.move_to.trim().to_lowercase();
                let fitting = self.view.places.iter().filter(|(n, _)| (*n != place || !holder.is_empty()) && n.to_lowercase().contains(&typed));
                for (name, _) in fitting.take(8) {
                    if quiet(ui, &p, name).on_hover_text(format!("Move to {name}")).clicked() {
                        target = Some(name.clone());
                    }
                }
            });
            self.undo(ui, Some(id));
            if let Some(target) = target {
                self.change(vec![Change::new(id, &[("place", &target), ("holder", "")])]);
                let back = Change::new(id, &[("place", &place), ("holder", &holder)]);
                self.view.undo = Some((format!("Moved to {target}."), back));
                self.view.move_to.clear();
            }
        });
    }

    /// The offer to take back the last action, on the crate it was about or,
    /// if that crate is gone, above the list.
    fn undo(&mut self, ui: &mut Ui, here: Option<&str>) {
        let Some((text, change)) = &self.view.undo else { return };
        let gone = self.view.index.crate_by_id(&change.id).is_none();
        if here.map_or(!gone, |id| id != change.id) {
            return;
        }
        let p = self.app.palette;
        let (text, change) = (text.clone(), change.clone());
        ui.horizontal(|ui| {
            ui.label(RichText::new(text).size(12.0).color(p.muted));
            if quiet(ui, &p, "Undo").clicked() {
                self.change(vec![change]);
                self.view.undo = None;
            }
        });
    }

    fn photos(&mut self, ui: &mut Ui, id: &str, photos: &[String]) {
        let p = self.app.palette;
        if photos.is_empty() && !self.may_add_photos() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for photo in photos {
                let (rect, resp) = ui.allocate_exact_size(vec2(150.0, 112.0), Sense::click());
                let thumb = self.get(photo, "thumb").to_owned();
                self.picture(ui, rect, "…", Some(&thumb));
                if resp.on_hover_text("Show large").clicked() {
                    self.view.photo = Some((self.get(photo, "photo").to_owned(), photo.clone()));
                }
            }
            if self.may_add_photos()
                && self.view.photo_path.is_none()
                && ui.button("+ Photo").on_hover_text("Or drop a picture onto the window").clicked()
            {
                #[cfg(target_arch = "wasm32")]
                pick_photos(id, self.app.picked_photos.clone(), ui.ctx().clone());
                #[cfg(not(target_arch = "wasm32"))]
                {
                    self.view.photo_path = Some(String::new());
                }
            }
        });
        if let Some(mut path) = self.view.photo_path.take() {
            let mut keep = true;
            ui.horizontal(|ui| {
                let field = ui.add(TextEdit::singleline(&mut path).hint_text("/home/me/crate.jpg").desired_width(260.0));
                if path.is_empty() {
                    field.request_focus();
                }
                if ui.add_enabled_ui(!path.trim().is_empty(), |ui| primary(ui, &p, "Add photo")).inner.clicked() {
                    self.add_photo(id, Picture::Path(path.trim().to_owned()));
                    keep = false;
                }
                keep &= !ui.button("Cancel").clicked();
            });
            if keep {
                self.view.photo_path = Some(path);
            }
        }
        ui.add_space(14.0);
    }

    fn add_photo(&mut self, id: &str, picture: Picture) {
        self.app.send(Command::InventoryPhoto { channel: self.channel.to_owned(), id: id.to_owned(), picture });
    }

    /// Pictures dropped onto the window or picked in the browser.
    fn dropped_photos(&mut self, ui: &Ui) {
        let picked = self.app.picked_photos.take();
        for (id, data) in picked {
            self.add_photo(&id, Picture::Bytes(Arc::new(data)));
        }
        let dropped = ui.input(|i| i.raw.dropped_files.clone());
        for file in dropped {
            let Some(id) = self.view.selected.clone().filter(|_| self.may_add_photos()) else {
                self.app.toast(true, "Open a crate you may edit, then drop the picture again.");
                return;
            };
            #[cfg(target_arch = "wasm32")]
            {
                let (picked, ctx) = (self.app.picked_photos.clone(), ui.ctx().clone());
                wasm_bindgen_futures::spawn_local(async move {
                    if let Ok(data) = file.bytes_async().await {
                        picked.borrow_mut().push((id, data));
                        ctx.request_repaint();
                    }
                });
            }
            #[cfg(not(target_arch = "wasm32"))]
            self.add_photo(&id, Picture::Path(file.path().display().to_string()));
        }
    }

    fn items(&mut self, ui: &mut Ui, id: &str, items: &[String]) {
        let p = self.app.palette;
        ui.label(RichText::new(format!("Contents ({})", items.len())).size(16.0).strong().color(p.strong));
        ui.add_space(4.0);
        let query = self.view.query.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        for item in items {
            if let Some(Form::Item { id: editing, item: mut form }) = self.view.form.take_if(|f| matches!(f, Form::Item { id, .. } if id == item)) {
                let mut keep = true;
                ui.horizontal_wrapped(|ui| {
                    item_fields(ui, &mut form);
                    if ui.add_enabled_ui(!form.name.trim().is_empty(), |ui| primary(ui, &p, "Save")).inner.clicked() {
                        self.save(item, &[("name", form.name.trim()), ("qty", form.qty.trim()), ("note", form.note.trim())]);
                        keep = false;
                    }
                    if ui.button("Remove").clicked() {
                        self.change(vec![Change::new(item.clone(), &[("deleted", "1")])]);
                        keep = false;
                    }
                    keep &= !ui.button("Cancel").clicked();
                });
                if keep {
                    self.view.form = Some(Form::Item { id: editing, item: form });
                }
                continue;
            }
            let form = ItemForm { name: self.get(item, "name").to_owned(), qty: self.get(item, "qty").to_owned(), note: self.get(item, "note").to_owned() };
            let text = format!("{}\n{}", form.name, form.note).to_lowercase();
            let hit = words.iter().any(|w| text.contains(w));
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), if self.keeper { Sense::click() } else { Sense::hover() });
            if self.keeper && resp.hovered() {
                ui.painter().rect_filled(rect, 6, p.hover);
            }
            let y = rect.center().y;
            widgets::text_at(ui, pos2(rect.left() + 38.0, y), Align2::RIGHT_CENTER, format!("{} ×", form.qty), 14.0, p.muted, false);
            let note = widgets::ellipsize(&form.note, 40);
            let note = widgets::text_at(ui, pos2(rect.right() - 8.0, y), Align2::RIGHT_CENTER, note, 13.0, p.muted, false);
            line(ui, rect.left() + 48.0, y - 9.0, note.left() - rect.left() - 60.0, &form.name, 14.0, if hit { p.teal } else { p.text });
            if self.keeper {
                let label = format!("Edit {}", form.name);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, &label));
                if resp.on_hover_text("Click to edit").clicked() {
                    self.view.form = Some(Form::Item { id: item.clone(), item: form });
                }
            }
        }
        if self.keeper {
            ui.add_space(8.0);
            let mut form = std::mem::take(&mut self.view.new_item);
            ui.horizontal_wrapped(|ui| {
                let field = item_fields(ui, &mut form);
                let entered = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                let named = !form.name.trim().is_empty();
                if (ui.add_enabled(named, egui::Button::new("Add item")).clicked() || entered) && named {
                    // Ready for the next item.
                    field.request_focus();
                    let qty = if form.qty.trim().is_empty() { "1" } else { form.qty.trim() };
                    // Two people may add an item at once, so the id says who.
                    let who = self.app.store.device_id.clone();
                    let set = [("name", form.name.trim()), ("qty", qty), ("note", form.note.trim())];
                    self.change(vec![Change::new(format!("{id}.{:x}-{who}", now_ms()), &set)]);
                    form = ItemForm::default();
                }
            });
            self.view.new_item = form;
        }
    }

    fn new_crate(&mut self) {
        let Some(id) = self.inventory.next_number() else {
            self.app.toast(true, "There are no free crate numbers left");
            return;
        };
        self.change(vec![Change::new(id.clone(), &[("name", "New crate")])]);
        self.view.query.clear();
        self.view.place = None;
        // Shown as soon as the change comes back from the backend.
        self.view.select(Some(id));
        self.view.scroll_to_selected = true;
        self.view.focus_name = true;
        self.view.form = Some(Form::Crate { name: String::new(), note: String::new(), tags: String::new() });
    }

    fn large_photo(&mut self, ui: &Ui) {
        let Some((url, photo)) = self.view.photo.clone() else { return };
        let thumb = self.get(&photo, "thumb").to_owned();
        let screen = ui.ctx().content_rect();
        let uri = widgets::media_uri(self.app, ui.ctx(), &url).or_else(|| widgets::media_uri(self.app, ui.ctx(), &thumb));
        let area = egui::Area::new(egui::Id::unique("large-photo")).order(egui::Order::Foreground).fixed_pos(screen.min);
        area.show(ui.ctx(), |ui| {
            let (_, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(screen, 0, Color32::from_black_alpha(225));
            if let Some(uri) = uri {
                let image = egui::Image::new(uri);
                let space = screen.shrink(24.0);
                if let Some(size) = image.load_and_calc_size(ui, space.size()) {
                    let scale = (space.width() / size.x).min(space.height() / size.y);
                    image.paint_at(ui, Rect::from_center_size(space.center(), size * scale));
                }
            }
            if resp.on_hover_text("Click to close").clicked() {
                self.view.photo = None;
                ui.ctx().forget_image(&format!("bytes://{url}"));
                self.app.registered_media.remove(&url);
            }
        });
    }
}

/// Let the person choose pictures; on a phone also from the camera.
#[cfg(target_arch = "wasm32")]
fn pick_photos(id: &str, picked: std::rc::Rc<std::cell::RefCell<Vec<(String, Vec<u8>)>>>, ctx: egui::Context) {
    use eframe::wasm_bindgen::{JsCast as _, closure::Closure};
    let document = web_sys::window().and_then(|w| w.document());
    let Some(input) = document.and_then(|d| d.create_element("input").ok()?.dyn_into::<web_sys::HtmlInputElement>().ok()) else {
        return;
    };
    input.set_type("file");
    input.set_accept("image/*");
    input.set_multiple(true);
    let (id, field) = (id.to_owned(), input.clone());
    let chosen = Closure::once_into_js(move || {
        let files = field.files();
        for file in (0..files.as_ref().map_or(0, |f| f.length())).filter_map(|n| files.as_ref()?.get(n)) {
            let (id, picked, ctx) = (id.clone(), picked.clone(), ctx.clone());
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(data) = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await {
                    picked.borrow_mut().push((id, js_sys::Uint8Array::new(&data).to_vec()));
                    ctx.request_repaint();
                }
            });
        }
    });
    input.set_onchange(Some(chosen.unchecked_ref()));
    input.click();
}

/// Returns the field for the name.
fn item_fields(ui: &mut Ui, form: &mut ItemForm) -> egui::Response {
    ui.add(TextEdit::singleline(&mut form.qty).hint_text("1").desired_width(36.0));
    let name = ui.add(TextEdit::singleline(&mut form.name).hint_text("Item").desired_width(200.0));
    ui.add(TextEdit::singleline(&mut form.note).hint_text("Note").desired_width(150.0));
    name
}

fn primary(ui: &mut Ui, p: &Palette, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(text).color(p.accent_text)).fill(p.accent))
}

/// A button that stays visible on a raised card.
fn quiet(ui: &mut Ui, p: &Palette, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(text).color(p.text)).fill(p.chat))
}

/// One line of text, cut off with "…" at `width`.
fn line(ui: &Ui, x: f32, y: f32, width: f32, text: &str, size: f32, color: Color32) {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), FontId::proportional(size), color);
    job.wrap = TextWrapping::truncate_at_width(width.max(10.0));
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(pos2(x, y), galley, color);
}

fn ago(at: u64) -> String {
    let minutes = now_ms().saturating_sub(at) / 60_000;
    let (n, unit) = match minutes {
        0 => return "just now".into(),
        1..60 => (minutes, "minute"),
        60..1440 => (minutes / 60, "hour"),
        _ => (minutes / 1440, "day"),
    };
    format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
}
