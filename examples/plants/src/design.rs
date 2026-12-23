//! The only place with colors and text sizes. Mapped from plugin/skills/ui/design.json, same role names.

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, vec2};
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Design {
    pub dark: bool,
    pub app_bg: Color32,
    pub sidebar_bg: Color32,
    pub card_bg: Color32,
    pub card_border: Color32,
    pub subtle_bg: Color32,
    pub nav_hover_bg: Color32,
    pub nav_active_bg: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub bar_track: Color32,
    pub bar_fill: Color32,
    pub good: Color32,
    pub bad: Color32,
    pub warn: Color32,
    pub accent_text: Color32,
    pub primary_bg: Color32,
    pub primary_hover_bg: Color32,
    pub primary_fg: Color32,
}

const fn rgb(h: u32) -> Color32 {
    Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
}

/// Graphite, Slate, Light.
pub static DESIGNS: [Design; 3] = [
    Design {
        dark: true,
        app_bg: rgb(0x171717), sidebar_bg: rgb(0x1D1D1D), card_bg: rgb(0x1D1D1D), card_border: rgb(0x2C2C2C),
        subtle_bg: rgb(0x262626), nav_hover_bg: rgb(0x232323), nav_active_bg: rgb(0x2B2B2B),
        text_primary: rgb(0xECECEA), text_muted: rgb(0x9C9C97), bar_track: rgb(0x2A2A2A), bar_fill: rgb(0xB9B9B4),
        good: rgb(0x7CC08A), bad: rgb(0xE08080), warn: rgb(0xD9B15E), accent_text: rgb(0xDDB07A),
        primary_bg: rgb(0xECECEA), primary_hover_bg: rgb(0xFFFFFF), primary_fg: rgb(0x171717),
    },
    Design {
        dark: true,
        app_bg: rgb(0x26282C), sidebar_bg: rgb(0x202226), card_bg: rgb(0x2B2D32), card_border: rgb(0x3A3D43),
        subtle_bg: rgb(0x33363C), nav_hover_bg: rgb(0x2D3035), nav_active_bg: rgb(0x34373D),
        text_primary: rgb(0xE4E6EA), text_muted: rgb(0xA6AAB2), bar_track: rgb(0x34373D), bar_fill: rgb(0x7D828B),
        good: rgb(0x7CC6A0), bad: rgb(0xE58A8A), warn: rgb(0xDDB868), accent_text: rgb(0x6FC3B2),
        primary_bg: rgb(0x5FB3A3), primary_hover_bg: rgb(0x72C2B3), primary_fg: rgb(0x10201D),
    },
    Design {
        dark: false,
        app_bg: rgb(0xFBFBFA), sidebar_bg: rgb(0xF3F3F1), card_bg: rgb(0xFFFFFF), card_border: rgb(0xE4E4E0),
        subtle_bg: rgb(0xEFEFEC), nav_hover_bg: rgb(0xECECE9), nav_active_bg: rgb(0xE5E5E1),
        text_primary: rgb(0x1C1C1A), text_muted: rgb(0x63635C), bar_track: rgb(0xE9E9E5), bar_fill: rgb(0x8A8A84),
        good: rgb(0x2B7441), bad: rgb(0xB83427), warn: rgb(0x8C5B0E), accent_text: rgb(0x8F5419),
        primary_bg: rgb(0x1C1C1A), primary_hover_bg: rgb(0x3A3A37), primary_fg: rgb(0xFBFBFA),
    },
];
pub const DANGER_BG: Color32 = rgb(0xC0392B);
pub const DANGER_HOVER_BG: Color32 = rgb(0xA93226);
pub const DANGER_FG: Color32 = rgb(0xFFFFFF);
pub const DATA: [Color32; 12] = [
    rgb(0x5A8BCA), rgb(0xA8832E), rgb(0x9977BE), rgb(0x7A9546), rgb(0xBB6C92), rgb(0x998A31),
    rgb(0x1898B7), rgb(0xC36C6D), rgb(0x7683CB), rgb(0x649958), rgb(0xAE70A9), rgb(0x8D8F37),
];

pub const SMALL: f32 = 12.0;
pub const LABEL: f32 = 13.0;
pub const BODY: f32 = 14.0;
pub const CARD_TITLE: f32 = 15.0;
pub const DIALOG_TITLE: f32 = 20.0;
pub const PAGE_TITLE: f32 = 22.0;
pub const METRIC: f32 = 26.0;

static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn design() -> &'static Design {
    &DESIGNS[CURRENT.load(Ordering::Relaxed)]
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 * t + y as f32 * (1.0 - t)).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

/// Makes design `index` the current one.
pub fn apply(ctx: &egui::Context, index: usize) {
    CURRENT.store(index, Ordering::Relaxed);
    let d = design();
    let theme = if d.dark { egui::Theme::Dark } else { egui::Theme::Light };
    let mut v = theme.default_visuals();
    let shadow = |y, blur, a| Shadow { offset: [0, y], blur, spread: 0, color: Color32::from_black_alpha(a) };
    v.panel_fill = d.app_bg;
    v.window_fill = d.card_bg;
    v.window_stroke = Stroke::new(1.0, d.card_border);
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(6);
    v.window_shadow = shadow(4, 16, if d.dark { 110 } else { 40 });
    v.popup_shadow = shadow(2, 10, if d.dark { 90 } else { 30 });
    v.extreme_bg_color = d.app_bg;
    v.text_edit_bg_color = Some(d.app_bg);
    v.weak_text_color = Some(d.text_muted);
    v.selection.bg_fill = mix(d.accent_text, d.card_bg, if d.dark { 0.16 } else { 0.14 });
    v.selection.stroke = Stroke::new(2.0, d.accent_text);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, d.card_border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, d.text_primary);
    let w = &mut v.widgets;
    for (state, fill, border) in [
        (&mut w.inactive, d.subtle_bg, d.text_muted),
        (&mut w.hovered, d.card_border, d.text_primary),
        (&mut w.active, d.nav_active_bg, d.accent_text),
        (&mut w.open, d.card_border, d.text_primary),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, border);
        state.fg_stroke = Stroke::new(1.0, d.text_primary);
        state.corner_radius = CornerRadius::same(6);
        state.expansion = 0.0;
    }
    ctx.set_visuals_of(theme, v);
    ctx.set_theme(theme);
}

/// Segoe UI from Windows if present, otherwise the built-in font. Spacing and text styles.
pub fn setup(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    let mut bold = f.families[&FontFamily::Proportional].clone();
    if let Some(root) = std::env::var_os("SystemRoot") {
        let dir = std::path::Path::new(&root).join("Fonts");
        for (name, file) in [("regular", "segoeui.ttf"), ("semibold", "seguisb.ttf")] {
            let Ok(data) = std::fs::read(dir.join(file)) else { continue };
            f.font_data.insert(name.into(), std::sync::Arc::new(egui::FontData::from_owned(data)));
            bold.insert(0, name.into());
            if name == "regular" {
                f.families.entry(FontFamily::Proportional).or_default().insert(0, name.into());
            }
        }
    }
    f.families.insert(FontFamily::Name("semibold".into()), bold);
    ctx.set_fonts(f);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Small, regular(SMALL)),
            (TextStyle::Body, regular(BODY)),
            (TextStyle::Button, regular(BODY)),
            (TextStyle::Heading, semibold(DIALOG_TITLE)),
            (TextStyle::Monospace, FontId::monospace(LABEL)),
        ]
        .into();
        s.animation_time = 0.0;
        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.button_padding = vec2(12.0, 5.0);
        s.spacing.interact_size = vec2(40.0, 30.0);
        s.spacing.menu_margin = Margin::same(8);
        s.spacing.scroll = egui::style::ScrollStyle::thin();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The colors here are the ones in design.json.
    #[test]
    fn matches_design_json() {
        let j: serde_json::Value = serde_json::from_str(include_str!("../../../plugin/skills/ui/design.json")).unwrap();
        let hex = |c: Color32| format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b());
        for (d, key) in DESIGNS.iter().zip(["graphite", "slate", "light"]) {
            let c = &j["designs"][key]["colors"];
            for (role, color) in [
                ("app_bg", d.app_bg), ("sidebar_bg", d.sidebar_bg), ("card_bg", d.card_bg), ("card_border", d.card_border),
                ("subtle_bg", d.subtle_bg), ("nav_hover_bg", d.nav_hover_bg), ("nav_active_bg", d.nav_active_bg),
                ("text_primary", d.text_primary), ("text_muted", d.text_muted), ("bar_track", d.bar_track),
                ("bar_fill", d.bar_fill), ("good", d.good), ("bad", d.bad), ("warn", d.warn), ("accent_text", d.accent_text),
                ("primary_bg", d.primary_bg), ("primary_hover_bg", d.primary_hover_bg), ("primary_fg", d.primary_fg),
            ] {
                assert_eq!(c[role], hex(color), "{key} {role}");
            }
        }
        assert_eq!(j["data_colors"]["order"], serde_json::json!(DATA.map(hex)));
        for (key, size) in [("small", SMALL), ("label", LABEL), ("body", BODY), ("card_title", CARD_TITLE), ("dialog_title", DIALOG_TITLE), ("page_title", PAGE_TITLE), ("metric", METRIC)] {
            assert_eq!(j["font"][key].as_f64(), Some(size as f64), "{key}");
        }
    }
}
