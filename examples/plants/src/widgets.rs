//! Components of the app-look reference page, drawn with egui.

use crate::design::{self, design, regular, semibold};
use eframe::egui::{self, Align, Align2, Color32, CursorIcon, FontId, Galley, Layout, Margin, Painter, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Default,
    Primary,
    Danger,
    Chip(bool),
}

pub fn label(ui: &mut Ui, text: impl Into<String>, font: FontId, color: Color32) -> Response {
    ui.label(egui::RichText::new(text).font(font).color(color))
}

pub fn galley(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    ui.painter().layout_job(job)
}

fn focus(ui: &Ui, r: &Response, gap: f32) {
    if r.has_focus() {
        ui.painter().rect_stroke(r.rect.expand(gap), 6.0 + gap, Stroke::new(2.0, design().accent_text), if gap > 0.0 { StrokeKind::Outside } else { StrokeKind::Inside });
    }
}

fn info(r: &Response, kind: Role, text: &str) {
    let on = r.enabled();
    r.widget_info(|| WidgetInfo::labeled(kind, on, text));
}

/// Button of the given kind; `width` 0 = as wide as the text needs.
pub fn button_sized(ui: &mut Ui, kind: Kind, text: &str, width: f32, height: f32) -> Response {
    let d = design();
    let font = if matches!(kind, Kind::Primary | Kind::Danger) { semibold(design::BODY) } else { regular(design::BODY) };
    let color = match kind {
        Kind::Primary => d.primary_fg,
        Kind::Danger => design::DANGER_FG,
        _ => d.text_primary,
    };
    let g = galley(ui, text, font, color, f32::INFINITY);
    let (r, resp) = ui.allocate_exact_size(vec2(width.max(g.size().x + 24.0), height), Sense::click());
    let (hover, down) = (resp.hovered(), resp.is_pointer_button_down_on());
    let (fill, border) = match kind {
        Kind::Default if down => (d.nav_active_bg, d.accent_text),
        Kind::Default if hover => (d.card_border, d.text_primary),
        Kind::Default => (d.subtle_bg, d.text_muted),
        Kind::Primary if hover => (d.primary_hover_bg, d.primary_hover_bg),
        Kind::Primary => (d.primary_bg, d.primary_bg),
        Kind::Danger if hover => (design::DANGER_HOVER_BG, design::DANGER_HOVER_BG),
        Kind::Danger => (design::DANGER_BG, design::DANGER_BG),
        Kind::Chip(true) => (d.nav_active_bg, d.accent_text),
        Kind::Chip(false) => (if hover { d.nav_hover_bg } else { d.subtle_bg }, d.card_border),
    };
    ui.painter().rect(r, 6.0, fill, Stroke::new(1.0, border), StrokeKind::Inside);
    ui.painter().galley(r.center() - g.size() / 2.0, g, color);
    focus(ui, &resp, if matches!(kind, Kind::Primary | Kind::Danger) { 2.0 } else { 0.0 });
    info(&resp, Role::Button, text);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn button(ui: &mut Ui, kind: Kind, text: &str) -> Response {
    button_sized(ui, kind, text, 0.0, 30.0)
}

pub fn tab(ui: &mut Ui, active: bool, text: &str) -> Response {
    let d = design();
    let font = if active { semibold(design::BODY) } else { regular(design::BODY) };
    let g = galley(ui, text, font, Color32::PLACEHOLDER, f32::INFINITY);
    let (r, resp) = ui.allocate_exact_size(g.size() + vec2(8.0, 10.0), Sense::click());
    ui.painter().galley(r.min + vec2(4.0, 3.0), g, if active || resp.hovered() { d.text_primary } else { d.text_muted });
    if active {
        ui.painter().rect_filled(Rect::from_min_max(pos2(r.left() + 2.0, r.bottom() - 2.0), pos2(r.right() - 2.0, r.bottom())), 1.0, d.accent_text);
    }
    focus(ui, &resp, 0.0);
    info(&resp, Role::Tab, text);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Single-line field with fixed width; `error` turns the border red.
pub fn field(ui: &mut Ui, value: &mut String, hint: &str, width: f32, error: bool) -> Response {
    let d = design();
    ui.scope(|ui| {
        if error {
            let all = &mut ui.visuals_mut().widgets;
            for w in [&mut all.inactive, &mut all.hovered] {
                w.bg_stroke.color = d.bad;
            }
        }
        ui.add(egui::TextEdit::singleline(value).hint_text(hint).desired_width(width).margin(Margin::symmetric(12, 5)).min_size(vec2(width, 30.0)))
    })
    .inner
}

pub fn card<R>(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui) -> R) -> R {
    let d = design();
    let r = egui::Frame::new().fill(d.card_bg).stroke(Stroke::new(1.0, d.card_border)).corner_radius(8.0).inner_margin(Margin::symmetric(16, 14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        if !title.is_empty() {
            label(ui, title, semibold(design::CARD_TITLE), d.text_primary);
        }
        body(ui)
    });
    ui.add_space(10.0);
    r.inner
}

pub struct Metric {
    pub label: String,
    pub value: String,
    pub bar: Option<f32>,
    pub text: String,
    pub compare: String,
}

/// Metrics side by side, two columns when the content is narrow.
pub fn metrics(ui: &mut Ui, list: &[Metric]) {
    let d = design();
    let cols = if ui.available_width() < 632.0 { 2 } else { 3 };
    for part in list.chunks(cols) {
        let w = (ui.available_width() - 16.0 * (cols as f32 - 1.0)) / cols as f32;
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 124.0), Sense::hover());
        for (i, m) in part.iter().enumerate() {
            let r = Rect::from_min_size(pos2(row.left() + (w + 16.0) * i as f32, row.top()), vec2(w, 124.0));
            ui.painter().rect(r, 8.0, d.card_bg, Stroke::new(1.0, d.card_border), StrokeKind::Inside);
            // new_child leaves the cursor of the outer ui alone, scope_builder would move it.
            let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(vec2(17.0, 15.0))));
            {
                ui.spacing_mut().item_spacing.y = 1.0;
                label(ui, &m.label, regular(design::LABEL), d.text_muted);
                label(ui, &m.value, semibold(design::METRIC), d.text_primary);
                if let Some(x) = m.bar {
                    let (b, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
                    ui.painter().rect_filled(b, 3.0, d.bar_track);
                    ui.painter().rect_filled(b.with_max_x(b.left() + b.width() * x.clamp(0.0, 1.0)), 3.0, d.bar_fill);
                    ui.add_space(3.0);
                }
                label(ui, &m.text, regular(design::SMALL), d.text_primary);
                label(ui, &m.compare, regular(design::SMALL), d.text_muted);
            }
        }
        ui.add_space(10.0);
    }
}

/// Form row: label in a fixed column, control on the right.
pub fn row(ui: &mut Ui, text: &str, column: f32, control: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(vec2(column - 8.0, 30.0), Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_width(column - 8.0);
            ui.label(text);
        });
        control(ui);
    });
}

/// Slider with fixed steps; click, drag or arrow keys.
pub fn slider(ui: &mut Ui, index: &mut usize, count: usize, name: &str) -> bool {
    let d = design();
    let (r, resp) = ui.allocate_exact_size(vec2(260.0, 26.0), Sense::click_and_drag());
    let (left, right, last, old) = (r.left() + 9.0, r.right() - 9.0, count - 1, *index);
    if let Some(p) = resp.interact_pointer_pos() {
        *index = ((p.x - left) / (right - left) * last as f32).round().clamp(0.0, last as f32) as usize;
        resp.request_focus();
    }
    if resp.has_focus() {
        ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, egui::EventFilter { horizontal_arrows: true, ..Default::default() }));
        let (up, down) = ui.input(|i| (i.num_presses(egui::Key::ArrowRight), i.num_presses(egui::Key::ArrowLeft)));
        *index = (*index + up).min(last).saturating_sub(down);
    }
    let (y, x) = (r.center().y, left + (right - left) * *index as f32 / last as f32);
    let track = |to: f32| Rect::from_min_max(pos2(left, y - 3.0), pos2(to, y + 3.0));
    ui.painter().rect_filled(track(right), 3.0, d.bar_track);
    ui.painter().rect_filled(track(x), 3.0, d.accent_text);
    let ring = if resp.hovered() || resp.has_focus() { d.text_primary } else { d.accent_text };
    ui.painter().circle(pos2(x, y), 7.0, d.card_bg, Stroke::new(2.5, ring));
    info(&resp, Role::Slider, name);
    resp.on_hover_cursor(CursorIcon::PointingHand);
    *index != old
}

/// Drop-down list; true if the choice changed.
pub fn select(ui: &mut Ui, id: &str, width: f32, prefix: &str, index: &mut usize, names: &[&str]) -> bool {
    let old = *index;
    egui::ComboBox::from_id_salt(id).width(width).selected_text(format!("{prefix}{}", names[old])).show_ui(ui, |ui| {
        for (i, n) in names.iter().enumerate() {
            ui.selectable_value(index, i, *n);
        }
    });
    *index != old
}

/// Red circle (error) or yellow triangle (warning) with an exclamation mark, then the text.
pub fn message(ui: &mut Ui, error: bool, text: &str) {
    let d = design();
    let color = if error { d.bad } else { d.warn };
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
        let (p, c) = (ui.painter(), r.center());
        let dy = if error {
            p.circle_filled(c, 8.0, color);
            0.0
        } else {
            p.add(egui::Shape::convex_polygon(vec![c + vec2(0.0, -8.5), c + vec2(9.0, 7.0), c + vec2(-9.0, 7.0)], color, Stroke::NONE));
            1.5
        };
        p.line_segment([c + vec2(0.0, dy - 4.0), c + vec2(0.0, dy + 1.0)], Stroke::new(2.0, d.card_bg));
        p.circle_filled(c + vec2(0.0, dy + 3.8), 1.1, d.card_bg);
        ui.colored_label(color, text);
    });
}

/// Muted sentence with an optional button; true if the button was clicked.
pub fn empty(ui: &mut Ui, text: &str, action: Option<&str>) -> bool {
    ui.vertical_centered(|ui| {
        ui.add_space(26.0);
        label(ui, text, regular(design::BODY), design().text_muted);
        let hit = action.is_some_and(|a| button(ui, Kind::Default, a).clicked());
        ui.add_space(26.0);
        hit
    })
    .inner
}

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Overview,
    Leaf,
    Settings,
    Collapse,
    Expand,
}

pub fn icon(p: &Painter, r: Rect, icon: Icon, color: Color32) {
    let s = Stroke::new(1.7, color);
    let at = |x: f32, y: f32| pos2(r.left() + x * r.width(), r.top() + y * r.height());
    match icon {
        Icon::Overview => {
            for (x, y) in [(0.05, 0.05), (0.55, 0.05), (0.05, 0.55), (0.55, 0.55)] {
                p.rect_stroke(Rect::from_min_size(at(x, y), r.size() * 0.4), 2.0, s, StrokeKind::Inside);
            }
        }
        Icon::Leaf => {
            let half = |x: f32, y: f32| egui::epaint::QuadraticBezierShape::from_points_stroke([at(0.16, 0.84), at(x, y), at(0.94, 0.06)], false, Color32::TRANSPARENT, s);
            p.add(half(-0.02, 0.08));
            p.add(half(0.92, 0.98));
            p.line_segment([at(0.03, 0.97), at(0.55, 0.45)], s);
        }
        Icon::Settings => {
            for (y, x) in [(0.15, 0.68), (0.5, 0.3), (0.85, 0.58)] {
                let c = at(x, y);
                p.line_segment([at(0.05, y), pos2(c.x - 2.2, c.y)], s);
                p.line_segment([pos2(c.x + 2.2, c.y), at(0.95, y)], s);
                p.circle_stroke(c, 2.2, s);
            }
        }
        Icon::Collapse | Icon::Expand => {
            let k = if icon == Icon::Expand { 1.0 } else { -1.0 };
            for x in [-3.0, 3.0] {
                let c = r.center() + vec2(x, 0.0);
                p.line(vec![c + vec2(-3.0 * k, -6.0), c + vec2(3.0 * k, 0.0), c + vec2(-3.0 * k, 6.0)], s);
            }
        }
    }
}

/// Sidebar row with icon; text only when the sidebar is expanded.
pub fn nav(ui: &mut Ui, sign: Icon, text: &str, size: f32, height: f32, active: bool, narrow: bool) -> Response {
    let d = design();
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if active || resp.hovered() {
        ui.painter().rect_filled(r, 6.0, if active { d.nav_active_bg } else { d.nav_hover_bg });
    }
    let color = if active { d.text_primary } else { d.text_muted };
    icon(ui.painter(), Rect::from_center_size(pos2(r.left() + 19.0, r.center().y), vec2(18.0, 18.0)), sign, color);
    focus(ui, &resp, 0.0);
    info(&resp, Role::Button, text);
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if narrow {
        return resp.on_hover_text(text);
    }
    ui.painter().text(pos2(r.left() + 38.0, r.center().y), Align2::LEFT_CENTER, text, regular(size), color);
    resp
}

/// Focus ring for rows drawn elsewhere.
pub fn focus_row(ui: &Ui, r: &Response) {
    focus(ui, r, 0.0);
}
