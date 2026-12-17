// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Reminders Check - paleta de cores, tipografia e estilo visual.

use std::sync::Arc;

use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    TextStyle, ThemePreference, Vec2, Visuals,
};

// ---------------------------------------------------------------------------
// Paleta (tema escuro)
// ---------------------------------------------------------------------------

pub const BG: Color32 = Color32::from_rgb(0x0B, 0x0D, 0x14);
pub const SIDEBAR: Color32 = Color32::from_rgb(0x0F, 0x12, 0x1C);
pub const SURFACE: Color32 = Color32::from_rgb(0x15, 0x19, 0x25);
pub const SURFACE_2: Color32 = Color32::from_rgb(0x1C, 0x22, 0x32);
pub const SURFACE_3: Color32 = Color32::from_rgb(0x26, 0x2E, 0x44);
pub const INPUT: Color32 = Color32::from_rgb(0x0D, 0x10, 0x19);
pub const BORDER: Color32 = Color32::from_rgb(0x22, 0x29, 0x3A);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x33, 0x3D, 0x57);

pub const TEXT: Color32 = Color32::from_rgb(0xF2, 0xF4, 0xFA);
pub const TEXT_SOFT: Color32 = Color32::from_rgb(0xC5, 0xCC, 0xDD);
pub const MUTED: Color32 = Color32::from_rgb(0x8E, 0x99, 0xB4);
pub const FAINT: Color32 = Color32::from_rgb(0x5F, 0x6A, 0x84);

pub const ACCENT: Color32 = Color32::from_rgb(0x7C, 0x5C, 0xFF);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x92, 0x78, 0xFF);
pub const ACCENT_PRESSED: Color32 = Color32::from_rgb(0x69, 0x4A, 0xEA);
pub const CYAN: Color32 = Color32::from_rgb(0x22, 0xD3, 0xEE);
pub const SUCCESS: Color32 = Color32::from_rgb(0x34, 0xD3, 0x99);
pub const SUCCESS_BRIGHT: Color32 = Color32::from_rgb(0x4A, 0xDE, 0x9A);
pub const WARNING: Color32 = Color32::from_rgb(0xFB, 0xBF, 0x24);
pub const DANGER: Color32 = Color32::from_rgb(0xF8, 0x71, 0x71);
pub const DANGER_BRIGHT: Color32 = Color32::from_rgb(0xFB, 0x8A, 0x8A);
pub const DANGER_SOLID: Color32 = Color32::from_rgb(0xEF, 0x44, 0x44);
pub const WHITE: Color32 = Color32::WHITE;

/// Cor com transparência (alfa não pré-multiplicado).
pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn accent_soft() -> Color32 {
    alpha(ACCENT, 40)
}

pub fn danger_soft() -> Color32 {
    alpha(DANGER, 32)
}

pub fn cyan_soft() -> Color32 {
    alpha(CYAN, 30)
}

/// Mistura duas cores (0.0 = `a`, 1.0 = `b`).
pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix =
        |x: u8, y: u8| -> u8 { (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

// ---------------------------------------------------------------------------
// Tipografia
// ---------------------------------------------------------------------------

pub fn family_regular() -> FontFamily {
    FontFamily::Proportional
}

pub fn family_medium() -> FontFamily {
    FontFamily::Name("inter-medium".into())
}

pub fn family_semibold() -> FontFamily {
    FontFamily::Name("inter-semibold".into())
}

pub fn family_bold() -> FontFamily {
    FontFamily::Name("inter-bold".into())
}

pub fn regular(size: f32) -> FontId {
    FontId::new(size, family_regular())
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, family_medium())
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, family_semibold())
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, family_bold())
}

/// Aplica fontes (Inter + emojis do egui) e o tema escuro personalizado.
pub fn setup(ctx: &Context) {
    ctx.set_theme(ThemePreference::Dark);

    let mut fonts = FontDefinitions::default();
    let inter: [(&str, &'static [u8]); 4] = [
        (
            "inter-regular",
            include_bytes!("../assets/fonts/Inter-Regular.ttf"),
        ),
        (
            "inter-medium",
            include_bytes!("../assets/fonts/Inter-Medium.ttf"),
        ),
        (
            "inter-semibold",
            include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
        ),
        (
            "inter-bold",
            include_bytes!("../assets/fonts/Inter-Bold.ttf"),
        ),
    ];
    for (name, bytes) in inter {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }

    let fallback: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    if let Some(proportional) = fonts.families.get_mut(&FontFamily::Proportional) {
        let mut chain = vec![
            "inter-regular".to_owned(),
            "inter-medium".to_owned(),
            "inter-semibold".to_owned(),
            "inter-bold".to_owned(),
        ];
        chain.extend(fallback.iter().cloned());
        *proportional = chain;
    }

    for (family, name) in [
        ("inter-medium", "inter-medium"),
        ("inter-semibold", "inter-semibold"),
        ("inter-bold", "inter-bold"),
    ] {
        let mut chain = vec![name.to_owned(), "inter-regular".to_owned()];
        chain.extend(fallback.iter().cloned());
        fonts
            .families
            .insert(FontFamily::Name(family.into()), chain);
    }

    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 7.0);
        style.spacing.interact_size = Vec2::new(40.0, 34.0);
        style.spacing.window_margin = Margin::same(20);
        style.spacing.menu_margin = Margin::same(8);

        style.text_styles.insert(TextStyle::Body, regular(14.5));
        style.text_styles.insert(TextStyle::Button, semibold(14.0));
        style.text_styles.insert(TextStyle::Small, regular(12.0));
        style.text_styles.insert(TextStyle::Heading, semibold(22.0));
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        );

        let mut visuals = Visuals::dark();
        visuals.override_text_color = Some(TEXT);
        visuals.panel_fill = BG;
        visuals.window_fill = SURFACE;
        visuals.window_stroke = Stroke::new(1.0, BORDER);
        visuals.window_corner_radius = CornerRadius::same(18);
        visuals.menu_corner_radius = CornerRadius::same(12);
        visuals.extreme_bg_color = INPUT;
        visuals.faint_bg_color = SURFACE;
        visuals.hyperlink_color = CYAN;
        visuals.warn_fg_color = WARNING;
        visuals.error_fg_color = DANGER;
        visuals.selection.bg_fill = alpha(ACCENT, 96);
        visuals.selection.stroke = Stroke::new(1.0, ACCENT_HOVER);
        visuals.text_cursor.stroke = Stroke::new(2.0, ACCENT_HOVER);

        let radius = CornerRadius::same(10);
        visuals.widgets.noninteractive.bg_fill = SURFACE;
        visuals.widgets.noninteractive.weak_bg_fill = SURFACE;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
        visuals.widgets.noninteractive.corner_radius = radius;
        visuals.widgets.noninteractive.expansion = 0.0;

        visuals.widgets.inactive.bg_fill = SURFACE_2;
        visuals.widgets.inactive.weak_bg_fill = SURFACE_2;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
        visuals.widgets.inactive.corner_radius = radius;
        visuals.widgets.inactive.expansion = 0.0;

        visuals.widgets.hovered.bg_fill = SURFACE_3;
        visuals.widgets.hovered.weak_bg_fill = SURFACE_3;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, WHITE);
        visuals.widgets.hovered.corner_radius = radius;
        visuals.widgets.hovered.expansion = 0.0;

        visuals.widgets.active.bg_fill = Color32::from_rgb(0x31, 0x3B, 0x57);
        visuals.widgets.active.weak_bg_fill = Color32::from_rgb(0x31, 0x3B, 0x57);
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, WHITE);
        visuals.widgets.active.corner_radius = radius;
        visuals.widgets.active.expansion = 0.0;

        visuals.widgets.open.bg_fill = SURFACE_3;
        visuals.widgets.open.weak_bg_fill = SURFACE_3;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0, TEXT);
        visuals.widgets.open.corner_radius = radius;
        visuals.widgets.open.expansion = 0.0;

        style.visuals = visuals;
    });
}
