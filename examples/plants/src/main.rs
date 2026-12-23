//! Plants: which plant needs water today? Sample app for the app-look skill.
//!
//! `--demo` starts with made-up data and saves nothing. `--shot FILE.png` also takes a picture and quits;
//! it can be combined with --design N, --page N, --size WxH, --lang en|de, --dialog add|delete, --collapsed.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod data;
mod design;
mod widgets;
mod window;

use chrono::{Datelike, NaiveDate};
use data::Data;
use design::{design, regular, semibold};
use eframe::egui::{self, Align, Align2, CentralPanel, Color32, CornerRadius, Frame, Layout, Margin, Panel, Rect, ScrollArea, Sense, Stroke, Ui, pos2, vec2};
use serde::{Deserialize, Serialize};
use widgets::{Icon, Kind, Metric};

const SCALES: [u32; 6] = [80, 90, 100, 110, 125, 150];

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Overview,
    Plants,
    Settings,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    data: Data,
    /// 0 = system, then Graphite, Slate, Light.
    design: usize,
    german: bool,
    scale: usize,
    collapsed: bool,
    default_days: String,
}

impl Default for Saved {
    fn default() -> Self {
        Self { data: Data::default(), design: 0, german: window::german(), scale: 2, collapsed: false, default_days: "7".into() }
    }
}

enum Dialog {
    Edit { id: Option<u32>, name: String, room: String, days: String, tried: bool, fresh: bool },
    Delete(u32),
}

struct App {
    s: Saved,
    page: Page,
    month: bool,
    search: String,
    dialog: Option<Dialog>,
    today: i32,
    logo: egui::TextureHandle,
    /// Design, system theme and window focus for which the title bar was set.
    title: Option<(usize, bool)>,
    demo: bool,
    shot: Option<String>,
    frames: u32,
}

/// Days from the field, if it is a sensible number.
fn days(text: &str) -> Option<i32> {
    text.trim().parse().ok().filter(|n| (1..=365).contains(n))
}

impl App {
    fn new(ctx: &egui::Context, storage: Option<&dyn eframe::Storage>, args: &[String]) -> Self {
        let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
        let has = |name: &str| args.iter().any(|a| a == name);
        let number = |name: &str| arg(name).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
        let demo = has("--demo") || has("--shot");
        let mut s: Saved = if demo { None } else { storage.and_then(|st| eframe::get_value(st, eframe::APP_KEY)) }.unwrap_or_default();
        s.scale = s.scale.min(SCALES.len() - 1);
        let mut today = chrono::Local::now().date_naive().num_days_from_ce();
        if demo {
            s.german = arg("--lang").as_deref() == Some("de");
            s.design = number("--design").min(3);
            s.collapsed = has("--collapsed");
            today = NaiveDate::from_ymd_opt(2026, 3, 26).map_or(today, |d| d.num_days_from_ce());
            s.data = Data::demo(today, s.german);
        }
        design::setup(ctx);
        let logo = ctx.load_texture("logo", window::icon(88), egui::TextureOptions::LINEAR);
        let mut app = Self { s, page: [Page::Overview, Page::Plants, Page::Settings][number("--page").min(2)], month: false, search: String::new(), dialog: None, today, logo, title: None, demo, shot: arg("--shot"), frames: 0 };
        match arg("--dialog").as_deref() {
            Some("add") => app.open_edit(None),
            Some("delete") => app.dialog = app.s.data.plants.first().map(|p| Dialog::Delete(p.id)),
            _ => {}
        }
        app.look(ctx);
        app
    }

    fn t(&self, en: &'static str, de: &'static str) -> &'static str {
        if self.s.german { de } else { en }
    }

    fn plants_text(&self, n: usize) -> String {
        format!("{n} {}", if n == 1 { self.t("plant", "Pflanze") } else { self.t("plants", "Pflanzen") })
    }

    fn date(&self, day: i32) -> String {
        NaiveDate::from_num_days_from_ce_opt(day).map_or("–".into(), |d| d.format(if self.s.german { "%d.%m.%Y" } else { "%b %-d, %Y" }).to_string())
    }

    /// Text and color for the next watering.
    fn due(&self, n: i32) -> (String, Color32) {
        let d = design();
        match n {
            0 => (self.t("today", "heute").into(), d.warn),
            1 => (self.t("tomorrow", "morgen").into(), d.good),
            -1 => (self.t("1 day overdue", "1 Tag überfällig").into(), d.bad),
            n if n < 0 => (if self.s.german { format!("{} Tage überfällig", -n) } else { format!("{} days overdue", -n) }, d.bad),
            n => (if self.s.german { format!("in {n} Tagen") } else { format!("in {n} days") }, d.good),
        }
    }

    /// Applies design and text size.
    fn look(&self, ctx: &egui::Context) {
        let index = match self.s.design {
            0 if ctx.system_theme() == Some(egui::Theme::Light) => 2,
            0 => 0,
            n => (n - 1).min(2),
        };
        design::apply(ctx, index);
        ctx.set_zoom_factor(SCALES[self.s.scale] as f32 / 100.0);
    }

    fn open_edit(&mut self, id: Option<u32>) {
        let p = self.s.data.plants.iter().find(|p| Some(p.id) == id);
        self.dialog = Some(Dialog::Edit {
            id,
            name: p.map_or(String::new(), |p| p.name.clone()),
            room: p.map_or(String::new(), |p| p.room.clone()),
            days: p.map_or(self.s.default_days.clone(), |p| p.every.to_string()),
            tried: false,
            fresh: true,
        });
    }

    fn design_names(&self) -> [&'static str; 4] {
        [self.t("System", "System"), self.t("Graphite", "Graphit"), self.t("Slate", "Schiefer"), self.t("Light", "Hell")]
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        let (d, narrow) = (design(), self.s.collapsed);
        let frame = Frame::new().fill(d.sidebar_bg).inner_margin(Margin::symmetric(12, 16));
        Panel::left("nav").resizable(false).show_separator_line(true).exact_size(if narrow { 64.0 } else { 224.0 }).frame(frame).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let height = std::mem::replace(&mut ui.spacing_mut().interact_size.y, 22.0);
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                ui.add(egui::Image::new(&self.logo).fit_to_exact_size(vec2(22.0, 22.0)));
                if !narrow {
                    widgets::label(ui, self.t("Plants", "Pflanzen"), semibold(design::BODY), d.text_primary);
                }
            });
            ui.spacing_mut().interact_size.y = height;
            ui.add_space(12.0);
            for (page, icon, text) in [
                (Page::Overview, Icon::Overview, self.t("Overview", "Übersicht")),
                (Page::Plants, Icon::Leaf, self.t("Plants", "Pflanzen")),
                (Page::Settings, Icon::Settings, self.t("Settings", "Einstellungen")),
            ] {
                if widgets::nav(ui, icon, text, design::BODY, 32.0, self.page == page, narrow).clicked() {
                    self.page = page;
                }
            }
            // The rooms get what is left above the controls at the bottom.
            let fit = ((ui.available_height() - 32.0 - 30.0 - 30.0 - 16.0 - 60.0) / 26.0).max(0.0) as usize;
            let rooms: Vec<_> = self.s.data.rooms.iter().enumerate().map(|(i, r)| (i, r.clone(), self.s.data.plants.iter().filter(|p| p.room == *r).count())).filter(|r| r.2 > 0).collect();
            if !narrow && !rooms.is_empty() && fit > 0 {
                ui.add_space(16.0);
                ui.spacing_mut().interact_size.y = 16.0;
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    widgets::label(ui, self.t("Rooms", "Räume"), regular(design::SMALL), d.text_muted);
                });
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, room, n) in rooms.iter().take(fit) {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
                    ui.painter().circle_filled(pos2(r.left() + 14.0, r.center().y), 4.0, design::DATA[i % 12]);
                    let g = widgets::galley(ui, room, regular(design::LABEL), d.text_primary, r.width() - 70.0);
                    ui.painter().galley(pos2(r.left() + 30.0, r.center().y - g.size().y / 2.0), g, d.text_primary);
                    ui.painter().text(pos2(r.right() - 10.0, r.center().y), Align2::RIGHT_CENTER, n, regular(design::LABEL), d.text_muted);
                }
            }
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                ui.spacing_mut().interact_size.y = height;
                ui.spacing_mut().item_spacing.y = 8.0;
                let (icon, text) = if narrow { (Icon::Expand, self.t("Expand", "Ausklappen")) } else { (Icon::Collapse, self.t("Collapse", "Einklappen")) };
                if widgets::nav(ui, icon, text, design::LABEL, 30.0, false, narrow).clicked() {
                    self.s.collapsed = !narrow;
                }
                if !narrow {
                    let names = self.design_names();
                    if widgets::select(ui, "design", ui.available_width(), "Design: ", &mut self.s.design, &names) {
                        self.look(ui.ctx());
                    }
                }
                let add = self.t("Add plant", "Pflanze anlegen");
                if widgets::button_sized(ui, Kind::Primary, if narrow { "+" } else { add }, ui.available_width(), 32.0).on_hover_text(add).clicked() {
                    self.open_edit(None);
                }
            });
        });
    }

    fn top_bar(&mut self, ui: &mut Ui) {
        let d = design();
        Panel::top("top").frame(Frame::new().fill(d.app_bg).inner_margin(Margin { left: 32, right: 24, top: 8, bottom: 8 })).show(ui, |ui| {
            ui.horizontal(|ui| {
                let hint = self.t("Search plants", "Pflanzen suchen");
                if widgets::field(ui, &mut self.search, hint, 260.0, false).changed() {
                    self.page = Page::Plants;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let n = self.s.data.plants.iter().filter(|p| p.due_in(self.today) <= 0).count();
                    if n > 0 {
                        ui.colored_label(d.warn, format!("● {} {}", self.plants_text(n), if n == 1 { self.t("needs water", "braucht Wasser") } else { self.t("need water", "brauchen Wasser") }));
                    } else if !self.s.data.plants.is_empty() {
                        ui.colored_label(d.text_muted, self.t("Everything watered", "Alles gegossen"));
                    }
                });
            });
        });
    }

    fn head(&self, ui: &mut Ui, title: &str, right: impl FnOnce(&mut Ui)) {
        ui.horizontal(|ui| {
            ui.set_min_height(30.0);
            widgets::label(ui, title, semibold(design::PAGE_TITLE), design().text_primary);
            ui.with_layout(Layout::right_to_left(Align::Center), right);
        });
        ui.add_space(6.0);
    }

    fn overview(&mut self, ui: &mut Ui) {
        let mut month = self.month;
        let (week, long) = (self.t("Week", "Woche"), self.t("Month", "Monat"));
        self.head(ui, self.t("Overview", "Übersicht"), |ui| {
            if widgets::tab(ui, month, long).clicked() {
                month = true;
            }
            if widgets::tab(ui, !month, week).clicked() {
                month = false;
            }
        });
        self.month = month;
        if self.s.data.plants.is_empty() {
            let hit = widgets::card(ui, "", |ui| widgets::empty(ui, self.t("No plants yet", "Noch keine Pflanzen"), Some(self.t("Add plant", "Pflanze anlegen"))));
            if hit {
                self.open_edit(None);
            }
            return;
        }
        let (data, today) = (&self.s.data, self.today);
        let span = if month { 30 } else { 7 };
        let mut due: Vec<_> = data.plants.iter().map(|p| (p.due_in(today), p.id, p.name.clone())).filter(|p| p.0 <= 0).collect();
        due.sort();
        let (all, fine) = (data.plants.len(), data.plants.len() - due.len());
        let (now, before) = (data.count(today - span + 1, today), data.count(today - 2 * span + 1, today - span));
        let rooms = data.rooms.iter().filter(|r| data.plants.iter().any(|p| p.room == **r)).count();
        let next = data.plants.iter().filter(|p| p.due_in(today) > 0).min_by_key(|p| p.due_in(today));
        let compare = match now as i64 - before as i64 {
            _ if month => self.t("in the last 30 days", "in den letzten 30 Tagen").into(),
            0 => self.t("unchanged vs. the 7 days before", "unverändert ggü. den 7 Tagen davor").into(),
            n if n > 0 => format!("▲ +{n} {}", self.t("vs. the 7 days before", "ggü. den 7 Tagen davor")),
            n => format!("▼ −{} {}", -n, self.t("vs. the 7 days before", "ggü. den 7 Tagen davor")),
        };
        widgets::metrics(ui, &[
            Metric { label: self.t("Well watered", "Versorgt").into(), value: format!("{fine} / {all}"), bar: Some(fine as f32 / all as f32), text: self.t("plants have enough water", "Pflanzen haben genug Wasser").into(), compare: format!("{rooms} {}", if rooms == 1 { self.t("room", "Raum") } else { self.t("rooms", "Räume") }) },
            Metric { label: self.t("Watered", "Gegossen").into(), value: format!("{now} ×"), bar: None, text: if month { String::new() } else { self.t("in the last 7 days", "in den letzten 7 Tagen").into() }, compare },
            Metric { label: self.t("Next", "Als Nächstes").into(), value: next.map_or("–".into(), |p| self.due(p.due_in(today)).0), bar: None, text: next.map_or(String::new(), |p| p.name.clone()), compare: next.map_or(String::new(), |p| p.room.clone()) },
        ]);
        let mut water = None;
        widgets::card(ui, self.t("Needs water", "Braucht Wasser"), |ui| {
            if due.is_empty() {
                widgets::empty(ui, self.t("Everything is watered for today", "Für heute ist alles gegossen"), None);
            }
            for (n, id, name) in &due {
                ui.horizontal(|ui| {
                    ui.set_height(30.0);
                    widgets::message(ui, *n < 0, &format!("{name}: {}", self.due(*n).0));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button(ui, Kind::Default, self.t("Watered", "Gegossen")).clicked() {
                            water = Some(*id);
                        }
                    });
                });
            }
        });
        self.chart(ui, span);
        if let Some(id) = water {
            self.s.data.water(id, today);
        }
    }

    /// Stacked bars: waterings per day and room.
    fn chart(&self, ui: &mut Ui, span: i32) {
        let (d, data) = (design(), &self.s.data);
        let first = self.today - span + 1;
        let per = |day: i32| -> Vec<usize> { data.rooms.iter().map(|r| data.waterings.iter().filter(|w| w.day == day && w.room == *r).count()).collect() };
        let bars: Vec<_> = (first..=self.today).map(per).collect();
        widgets::card(ui, "", |ui| {
            ui.horizontal_wrapped(|ui| {
                widgets::label(ui, self.t("Waterings", "Gegossen"), semibold(design::CARD_TITLE), d.text_primary);
                for (i, room) in data.rooms.iter().enumerate().filter(|(i, _)| bars.iter().any(|b| b[*i] > 0)) {
                    ui.add_space(6.0);
                    let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                    ui.painter().rect_filled(r, 3.0, design::DATA[i % 12]);
                    widgets::label(ui, room, regular(design::LABEL), d.text_muted);
                }
            });
            let (all, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 200.0), Sense::hover());
            let area = Rect::from_min_max(all.min + vec2(52.0, 8.0), all.max - vec2(4.0, 28.0));
            let most = bars.iter().map(|b| b.iter().sum::<usize>()).max().unwrap_or(0).max(1);
            let step = most.div_ceil(4);
            let top = most.div_ceil(step) * step;
            let y = |n: usize| area.bottom() - area.height() * n as f32 / top as f32;
            let p = ui.painter();
            for n in (0..=top).step_by(step) {
                p.hline(area.x_range(), y(n).round() + 0.5, Stroke::new(1.0, d.card_border));
                p.text(pos2(area.left() - 10.0, y(n)), Align2::RIGHT_CENTER, n, regular(design::SMALL), d.text_muted);
            }
            let slot = area.width() / span as f32;
            let half = (slot * 0.62).min(24.0) / 2.0;
            for (k, bar) in bars.iter().enumerate() {
                let (x, day) = (area.left() + slot * (k as f32 + 0.5), first + k as i32);
                let (mut sum, total) = (0, bar.iter().sum::<usize>());
                for (i, n) in bar.iter().enumerate().filter(|(_, n)| **n > 0) {
                    let gap = if sum > 0 { 2.0 } else { 0.0 };
                    let r = Rect::from_min_max(pos2(x - half, y(sum + n)), pos2(x + half, y(sum) - gap));
                    let round = if sum + n == total { CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 } } else { CornerRadius::ZERO };
                    p.rect_filled(r, round, design::DATA[i % 12]);
                    sum += n;
                }
                let Some(date) = NaiveDate::from_num_days_from_ce_opt(day) else { continue };
                let w = date.weekday().num_days_from_monday() as usize;
                let text = if span == 7 { self.t(["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][w], ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"][w]).to_string() } else { date.day().to_string() };
                if span == 7 || (self.today - day) % 2 == 0 {
                    p.text(pos2(x, area.bottom() + 6.0), Align2::CENTER_TOP, text, regular(design::SMALL), if day == self.today { d.accent_text } else { d.text_muted });
                }
            }
            if let Some(m) = resp.hover_pos().filter(|m| area.contains(*m)) {
                let k = (((m.x - area.left()) / slot) as usize).min(bars.len() - 1);
                resp.on_hover_ui_at_pointer(|ui| {
                    widgets::label(ui, self.date(first + k as i32), semibold(design::BODY), d.text_primary);
                    for (room, n) in data.rooms.iter().zip(&bars[k]).filter(|(_, n)| **n > 0) {
                        ui.horizontal(|ui| {
                            widgets::label(ui, room, regular(design::BODY), d.text_muted);
                            ui.label(n.to_string());
                        });
                    }
                    if bars[k].iter().all(|n| *n == 0) {
                        widgets::label(ui, self.t("Nothing watered", "Nichts gegossen"), regular(design::BODY), d.text_muted);
                    }
                });
            }
        });
    }

    fn plants(&mut self, ui: &mut Ui) {
        let (d, today) = (design(), self.today);
        self.head(ui, self.t("Plants", "Pflanzen"), |_| {});
        let find = self.search.trim().to_lowercase();
        let mut list: Vec<_> = self.s.data.plants.iter().filter(|p| p.name.to_lowercase().contains(&find) || p.room.to_lowercase().contains(&find)).cloned().collect();
        list.sort_by_key(|p| (p.due_in(today), p.name.to_lowercase()));
        let (mut edit, mut water, mut add, mut reset) = (None, None, false, false);
        widgets::card(ui, if find.is_empty() { self.t("All plants", "Alle Pflanzen") } else { self.t("Results", "Treffer") }, |ui| {
            if self.s.data.plants.is_empty() {
                add = widgets::empty(ui, self.t("No plants yet", "Noch keine Pflanzen"), Some(self.t("Add plant", "Pflanze anlegen")));
                return;
            }
            if list.is_empty() {
                reset = widgets::empty(ui, self.t("No plant matches the search", "Keine Pflanze passt zur Suche"), Some(self.t("Clear search", "Suche leeren")));
                return;
            }
            ui.spacing_mut().item_spacing.y = 0.0;
            let width = ui.available_width();
            let action = 112.0;
            // Name, room, interval (right-aligned), last, next
            let x = [0.0, 0.25, 0.46, 0.60, 0.80, 1.0].map(|f| 8.0 + f * (width - action - 8.0));
            let cell = |ui: &Ui, r: Rect, i: usize, text: &str, size: f32, color: Color32, indent: f32| {
                let g = widgets::galley(ui, text, regular(size), color, x[i + 1] - x[i] - 24.0 - indent);
                let left = if i == 2 { r.left() + x[3] - 24.0 - g.size().x } else { r.left() + x[i] + indent };
                ui.painter().galley(pos2(left, r.center().y - g.size().y / 2.0), g, color);
            };
            let (head, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
            for (i, text) in [self.t("Name", "Name"), self.t("Room", "Raum"), self.t("Interval", "Abstand"), self.t("Last watered", "Zuletzt"), self.t("Next", "Nächstes Mal")].into_iter().enumerate() {
                cell(ui, head, i, text, design::LABEL, d.text_muted, 0.0);
            }
            for p in &list {
                let (r, resp) = ui.allocate_exact_size(vec2(width, 38.0), Sense::click());
                if resp.contains_pointer() {
                    ui.painter().rect_filled(r, 0.0, d.nav_hover_bg);
                }
                ui.painter().hline(r.x_range(), r.top() + 0.5, Stroke::new(1.0, d.card_border));
                cell(ui, r, 0, &p.name, design::BODY, d.text_primary, 0.0);
                ui.painter().circle_filled(pos2(r.left() + x[1] + 4.0, r.center().y), 4.0, design::DATA[self.s.data.room_index(&p.room) % 12]);
                cell(ui, r, 1, &p.room, design::BODY, d.text_primary, 16.0);
                cell(ui, r, 2, &if p.every == 1 { self.t("1 day", "1 Tag").into() } else { format!("{} {}", p.every, self.t("days", "Tage")) }, design::BODY, d.text_primary, 0.0);
                cell(ui, r, 3, &p.last.map_or("–".into(), |l| self.date(l)), design::BODY, d.text_primary, 0.0);
                let (text, color) = self.due(p.due_in(today));
                cell(ui, r, 4, &text, design::BODY, color, 0.0);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &p.name));
                widgets::focus_row(ui, &resp);
                let at = Rect::from_min_max(pos2(r.right() - action, r.top() + 5.0), pos2(r.right() - 8.0, r.bottom() - 4.0));
                {
                    let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(at).layout(Layout::right_to_left(Align::Center)));
                    ui.add_enabled_ui(p.last != Some(today), |ui| {
                        if widgets::button_sized(ui, Kind::Default, self.t("Watered", "Gegossen"), 0.0, 28.0).on_disabled_hover_text(self.t("Already watered today", "Heute schon gegossen")).clicked() {
                            water = Some(p.id);
                        }
                    });
                }
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    edit = Some(p.id);
                }
            }
        });
        if let Some(id) = water {
            self.s.data.water(id, today);
        } else if edit.is_some() || add {
            self.open_edit(edit);
        } else if reset {
            self.search.clear();
        }
    }

    fn settings(&mut self, ui: &mut Ui) {
        let d = design();
        self.head(ui, self.t("Settings", "Einstellungen"), |_| {});
        let names = self.design_names();
        let (look, language, size) = (self.t("Appearance", "Darstellung"), self.t("Language", "Sprache"), self.t("Text size", "Schriftgröße"));
        widgets::card(ui, look, |ui| {
            let mut changed = false;
            widgets::row(ui, "Design", 262.0, |ui| changed |= widgets::select(ui, "design_page", 180.0, "", &mut self.s.design, &names));
            widgets::row(ui, language, 262.0, |ui| {
                let mut i = usize::from(self.s.german);
                widgets::select(ui, "language", 180.0, "", &mut i, &["English", "Deutsch"]);
                self.s.german = i == 1;
            });
            widgets::row(ui, size, 262.0, |ui| {
                changed |= widgets::slider(ui, &mut self.s.scale, SCALES.len(), size);
                widgets::label(ui, format!("{} %", SCALES[self.s.scale]), semibold(design::BODY), d.text_primary);
            });
            if changed {
                self.look(ui.ctx());
            }
        });
        let (title, every, hint, error) = (self.t("New plants", "Neue Pflanzen"), self.t("Water every (days)", "Gießen alle (Tage)"), self.t("e.g. 7", "z. B. 7"), self.t("Please enter 1 to 365", "Bitte 1 bis 365 eingeben"));
        widgets::card(ui, title, |ui| {
            widgets::row(ui, every, 262.0, |ui| {
                let bad = days(&self.s.default_days).is_none();
                widgets::field(ui, &mut self.s.default_days, "", 115.0, bad);
                widgets::label(ui, if bad { error } else { hint }, regular(design::BODY), if bad { d.bad } else { d.text_muted });
            });
        });
    }

    fn dialogs(&mut self, ui: &mut Ui) {
        let Some(mut dialog) = self.dialog.take() else { return };
        let d = design();
        let frame = Frame::new().fill(d.card_bg).stroke(Stroke::new(1.0, d.card_border)).corner_radius(8.0).inner_margin(14).shadow(ui.visuals().window_shadow);
        let scrim = Color32::from_black_alpha(if d.dark { 153 } else { 102 });
        let mut done = false;
        let mut next = None;
        egui::Modal::new(egui::Id::unique("dialog")).frame(frame).backdrop_color(scrim).show(ui.ctx(), |ui| {
            ui.set_width(420.0);
            match &mut dialog {
                Dialog::Edit { id, name, room, days: every, tried, fresh } => {
                    let title = if id.is_some() { self.t("Edit plant", "Pflanze bearbeiten") } else { self.t("Add plant", "Pflanze anlegen") };
                    ui.heading(title);
                    ui.add_space(4.0);
                    let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let mut confirm = false;
                    let need = self.t("Please fill in", "Bitte ausfüllen");
                    let mut line = |ui: &mut Ui, text: &str, value: &mut String, width: f32, error: Option<&str>, focus: bool| {
                        widgets::row(ui, text, 130.0, |ui| {
                            let r = widgets::field(ui, value, "", width, error.is_some());
                            if focus {
                                r.request_focus();
                            }
                            confirm |= r.lost_focus() && enter;
                            if let Some(e) = error {
                                ui.colored_label(d.bad, e);
                            }
                        });
                    };
                    let missing = |v: &str| (*tried && v.trim().is_empty()).then_some(need);
                    let (e_name, e_room) = (missing(name), missing(room));
                    let e_days = (*tried && days(every).is_none()).then_some(self.t("1 to 365", "1 bis 365"));
                    line(ui, self.t("Name", "Name"), name, if e_name.is_some() { 170.0 } else { 260.0 }, e_name, *fresh);
                    line(ui, self.t("Room", "Raum"), room, if e_room.is_some() { 170.0 } else { 260.0 }, e_room, false);
                    line(ui, self.t("Every (days)", "Alle (Tage)"), every, 115.0, e_days, false);
                    *fresh = false;
                    if !self.s.data.rooms.is_empty() {
                        widgets::row(ui, self.t("Known rooms", "Bekannte Räume"), 130.0, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for r in &self.s.data.rooms {
                                    if widgets::button(ui, Kind::Chip(r == room), r).clicked() {
                                        *room = r.clone();
                                    }
                                }
                            });
                        });
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        confirm |= widgets::button(ui, Kind::Primary, if id.is_some() { self.t("Save", "Speichern") } else { self.t("Add plant", "Pflanze anlegen") }).clicked();
                        if let Some(id) = id {
                            if widgets::button(ui, Kind::Default, self.t("Delete …", "Löschen …")).clicked() {
                                next = Some(Dialog::Delete(*id));
                            }
                        }
                        done |= widgets::button(ui, Kind::Default, self.t("Cancel", "Abbrechen")).clicked();
                    });
                    if confirm {
                        *tried = true;
                        if let (Some(n), false, false) = (days(every), name.trim().is_empty(), room.trim().is_empty()) {
                            self.s.data.put(*id, name.trim(), room.trim(), n);
                            done = true;
                        }
                    }
                }
                Dialog::Delete(id) => {
                    let name = self.s.data.plants.iter().find(|p| p.id == *id).map_or("", |p| &p.name);
                    ui.heading(self.t("Delete plant?", "Pflanze löschen?"));
                    ui.label(if self.s.german { format!("„{name}“ wird aus deiner Liste entfernt.") } else { format!("“{name}” will be removed from your list.") });
                    widgets::label(ui, self.t("This cannot be undone.", "Das kann nicht rückgängig gemacht werden."), regular(design::SMALL), d.text_muted);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if widgets::button(ui, Kind::Danger, self.t("Delete", "Löschen")).clicked() {
                            self.s.data.delete(*id);
                            done = true;
                        }
                        done |= widgets::button(ui, Kind::Default, self.t("Cancel", "Abbrechen")).clicked();
                    });
                }
            }
        });
        let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if next.is_some() {
            self.dialog = next;
        } else if !done && !escape {
            self.dialog = Some(dialog);
        }
    }

    fn draw(&mut self, ui: &mut Ui) {
        self.sidebar(ui);
        self.top_bar(ui);
        CentralPanel::default().frame(Frame::new().fill(design().app_bg).inner_margin(Margin { left: 32, right: 20, top: 26, bottom: 0 })).show(ui, |ui| {
            ScrollArea::vertical().id_salt(self.page as u8).auto_shrink(false).show(ui, |ui| {
                ui.set_width(ui.available_width() - 12.0);
                match self.page {
                    Page::Overview => self.overview(ui),
                    Page::Plants => self.plants(ui),
                    Page::Settings => self.settings(ui),
                }
                ui.add_space(2.0);
            });
        });
        self.dialogs(ui);
    }

    /// After a few frames, saves the window content as PNG and quits.
    fn take_shot(&mut self, ctx: &egui::Context) {
        self.frames += 1;
        ctx.request_repaint();
        if self.frames != 8 {
            return;
        }
        let (Some(path), again) = (self.shot.clone(), ctx.clone()) else { return };
        ctx.request_screenshot(move |image| {
            let bytes: Vec<u8> = image.pixels().iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect();
            let save = || -> Result<(), Box<dyn std::error::Error>> {
                let mut e = png::Encoder::new(std::fs::File::create(&path)?, image.resolution()[0] as u32, image.resolution()[1] as u32);
                e.set_color(png::ColorType::Rgb);
                Ok(e.write_header()?.write_image_data(&bytes)?)
            };
            if let Err(e) = save() {
                eprintln!("{e}");
            }
            again.send_viewport_cmd(egui::ViewportCommand::Close);
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.demo {
            self.today = chrono::Local::now().date_naive().num_days_from_ce();
            // Wake up now and then, so the list changes at midnight.
            ctx.request_repaint_after(std::time::Duration::from_secs(60));
        }
        // With "System" the design follows Windows; the title bar is set again whenever the window gets focus.
        let state = (self.s.design, ctx.system_theme() == Some(egui::Theme::Light));
        if self.title != Some(state) || ctx.input(|i| i.focused && i.events.iter().any(|e| matches!(e, egui::Event::WindowFocused(true)))) {
            self.look(&ctx);
            window::title_bar(frame, design().dark);
            self.title = Some(state);
        }
        self.draw(ui);
        if self.shot.is_some() {
            self.take_shot(&ctx);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if !self.demo {
            eframe::set_value(storage, eframe::APP_KEY, &self.s);
        }
    }

    fn auto_save_interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(5)
    }

    fn persist_egui_memory(&self) -> bool {
        false
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let shot = args.iter().any(|a| a == "--shot");
    let demo = shot || args.iter().any(|a| a == "--demo");
    let size = args.iter().position(|a| a == "--size").and_then(|i| args.get(i + 1)?.split_once('x')).and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?])).unwrap_or([1280.0, 860.0]);
    let logo = window::icon(64);
    let icon = egui::IconData { rgba: logo.pixels().iter().flat_map(|c| c.to_srgba_unmultiplied()).collect(), width: 64, height: 64 };
    let viewport = egui::ViewportBuilder::default().with_title("Plants").with_icon(icon).with_inner_size(size).with_min_inner_size([860.0, 560.0]).with_active(!shot);
    let options = eframe::NativeOptions { viewport, persist_window: !demo, ..Default::default() };
    let id = if demo { "app-look-plants-demo" } else { "app-look-plants" };
    eframe::run_native(id, options, Box::new(move |cc| {
        let app = App::new(&cc.egui_ctx, cc.storage, &args);
        // Before the first frame, so the title bar does not flash light.
        window::title_bar(cc, design().dark);
        Ok(Box::new(app))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers, PointerButton};

    struct Test {
        ctx: egui::Context,
        app: App,
    }

    impl Test {
        fn new(args: &[&str]) -> Self {
            let ctx = egui::Context::default();
            let args: Vec<_> = ["--demo", "--design", "1", "--lang", "en"].iter().chain(args).map(|a| a.to_string()).collect();
            let app = App::new(&ctx, None, &args);
            let mut t = Self { ctx, app };
            (0..3).for_each(|_| t.frame(vec![]));
            t
        }

        fn frame(&mut self, events: Vec<Event>) {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 860.0))), events, ..Default::default() };
            self.ctx.run_ui(input, |ui| self.app.draw(ui)).drop_without_applying_deltas();
        }

        fn key(&mut self, key: Key) {
            for pressed in [true, false] {
                self.frame(vec![Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }]);
            }
            self.frame(vec![]);
        }

        fn write(&mut self, text: &str) {
            self.frame(vec![Event::Text(text.into())]);
        }

        fn click(&mut self, x: f32, y: f32) {
            let pos = pos2(x, y);
            self.frame(vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                self.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]);
            }
            self.frame(vec![]);
        }
    }

    #[test]
    fn enter_checks_and_adds() {
        let mut t = Test::new(&["--dialog", "add"]);
        t.write("Fern");
        t.key(Key::Enter);
        assert_eq!(t.app.s.data.plants.len(), 8, "room is missing, so nothing is added");
        assert!(t.app.dialog.is_some());
        if let Some(Dialog::Edit { room, .. }) = &mut t.app.dialog {
            *room = "kitchen".into();
        }
        // Back into the name field, then confirm with Enter.
        t.click(700.0, 375.0);
        t.key(Key::Enter);
        assert!(t.app.dialog.is_none());
        let p = t.app.s.data.plants.last().unwrap();
        assert_eq!((p.name.as_str(), p.room.as_str(), p.every), ("Fern", "Kitchen", 7));
    }

    #[test]
    fn escape_cancels() {
        let mut t = Test::new(&["--dialog", "delete"]);
        t.key(Key::Escape);
        assert!(t.app.dialog.is_none());
        assert_eq!(t.app.s.data.plants.len(), 8);
    }

    #[test]
    fn buttons_work() {
        let mut t = Test::new(&["--dialog", "delete"]);
        t.click(465.0, 473.0);
        assert_eq!(t.app.s.data.plants.len(), 7, "deleted");
        t.click(110.0, 103.0);
        assert!(t.app.page == Page::Plants, "menu item");
        t.click(1185.0, 206.0);
        assert_eq!(t.app.s.data.plants.iter().find(|p| p.name == "Basil").unwrap().last, Some(t.app.today), "watered");
        t.click(400.0, 206.0);
        assert!(matches!(t.app.dialog, Some(Dialog::Edit { id: Some(_), .. })), "row opens the plant");
    }

    #[test]
    fn search_and_saving() {
        let mut t = Test::new(&[]);
        t.click(380.0, 23.0);
        t.write("mint");
        assert_eq!(t.app.search, "mint");
        assert!(t.app.page == Page::Plants);
        let text = serde_json::to_string(&t.app.s).unwrap();
        let again: Saved = serde_json::from_str(&text).unwrap();
        assert_eq!((again.data.plants.len(), again.design), (8, 1));
    }
}
